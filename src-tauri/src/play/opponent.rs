//! Os lances do adversário em cada nível.
//!
//! O Stockfish sabe jogar mais fraco, mas só até 1320 na escala dele, o que ainda
//! é forte para quem está começando. O nível Iniciante é nosso: compara todos os
//! lances e sorteia, com os melhores saindo mais vezes.

use std::hash::{BuildHasher, RandomState};

use serde::Deserialize;
use shakmaty::{Color, Position};

use crate::analysis::{self, Line, PositionEvaluation, Score};
use crate::engine::{CancelToken, Engine, EngineError, EngineOptions};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Strength {
    Beginner,
    Intermediate,
    Hard,
}

/// O bastante para o Stockfish limitado, que já erra de propósito.
const LIMITED_NODES: u64 = 50_000;
/// Pouco, para o Iniciante também não enxergar longe.
const BEGINNER_NODES: u64 = 8_000;
/// Quantos centipeões um lance precisa perder para sair 2,7 vezes menos.
const BEGINNER_SPREAD: f64 = 180.0;
/// Nunca perde mais do que isto num lance: erra, mas não entrega a dama do nada.
const BEGINNER_WORST: i32 = 350;
/// Com a partida decidida, diferenças acima disto não querem dizer nada.
const DECIDED: i32 = 1_500;

impl Strength {
    /// Na escala do Stockfish.
    fn elo(self) -> Option<u32> {
        match self {
            Strength::Beginner => None,
            Strength::Intermediate => Some(1600),
            Strength::Hard => Some(2000),
        }
    }
}

/// O lance do adversário na última posição da linha, em UCI. A partida não pode ter acabado.
pub fn choose_move(
    engine: &Engine,
    line: &Line,
    strength: Strength,
    options: EngineOptions,
    cancel: &CancelToken,
) -> Result<String, EngineError> {
    if let Some(elo) = strength.elo() {
        return engine.play(&analysis::request_for(line, LIMITED_NODES), elo, options, cancel);
    }
    play_as_beginner(engine, line, BEGINNER_SPREAD, options, cancel)
}

fn play_as_beginner(
    engine: &Engine,
    line: &Line,
    spread: f64,
    options: EngineOptions,
    cancel: &CancelToken,
) -> Result<String, EngineError> {
    let evaluation =
        engine.evaluate_every_move(&analysis::request_for(line, BEGINNER_NODES), options, cancel)?;
    let mover = line.positions().pop().expect("há sempre a posição inicial").turn();
    // O acaso da biblioteca padrão basta para variar a partida.
    let roll = RandomState::new().hash_one(0) as f64 / u64::MAX as f64;
    pick(&evaluation, mover, spread, roll).ok_or(EngineError::NotResponding)
}

/// `roll` vai de 0 a 1. Cada lance ocupa um pedaço, menor quanto mais ele perde.
fn pick(evaluation: &PositionEvaluation, mover: Color, spread: f64, roll: f64) -> Option<String> {
    let best = value(evaluation.lines.first()?.score, mover);
    let choices: Vec<(f64, &String)> = evaluation
        .lines
        .iter()
        .filter_map(|line| {
            let lost = (best - value(line.score, mover)).max(0);
            let weight = (-f64::from(lost) / spread).exp();
            (lost <= BEGINNER_WORST).then_some((weight, line.moves.first()?))
        })
        .collect();
    let mut left = roll * choices.iter().map(|(weight, _)| weight).sum::<f64>();
    let chosen = choices.iter().find(|(weight, _)| {
        left -= weight;
        left < 0.0
    });
    // Pode sobrar um resto de arredondamento.
    chosen.or(choices.first()).map(|(_, uci)| (*uci).clone())
}

/// Quanto a posição vale para quem joga, em centipeões.
fn value(score: Score, mover: Color) -> i32 {
    let for_white = match score {
        Score::Cp(cp) => cp.clamp(-DECIDED, DECIDED),
        // Um mate curto vale bem mais que um longo: o Iniciante também precisa acabar a partida.
        Score::Mate(moves) => moves.signum() * (DECIDED + 1_000 / moves.abs().max(1)),
        Score::Checkmate { white_wins } => (if white_wins { 1 } else { -1 }) * (DECIDED + 1_000),
        Score::Draw => 0,
    };
    if mover == Color::White { for_white } else { -for_white }
}

#[cfg(test)]
mod tests {
    use shakmaty::Chess;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::{Duration, Instant};

    use shakmaty::uci::UciMove;

    use super::*;
    use crate::analysis::EngineLine;
    use crate::engine::find_executable;
    use crate::openings::Side;
    use crate::play::end_of;

    fn evaluation(lines: &[(Score, &str)]) -> PositionEvaluation {
        let lines: Vec<_> =
            lines.iter().map(|&(score, uci)| EngineLine { score, moves: vec![uci.into()] }).collect();
        PositionEvaluation { score: lines[0].score, depth: 5, lines }
    }

    #[test]
    fn a_beginner_errs_but_never_too_much() {
        // Pretas jogam: quanto maior a nota, pior para elas.
        let found = evaluation(&[(Score::Cp(0), "a7a6"), (Score::Cp(150), "b7b6"), (Score::Cp(900), "d8h4")]);
        let draws: Vec<_> = (0..100)
            .map(|step| pick(&found, Color::Black, BEGINNER_SPREAD, f64::from(step) / 100.0).unwrap())
            .collect();
        let times = |uci: &str| draws.iter().filter(|drawn| *drawn == uci).count();
        assert!(times("a7a6") > times("b7b6") && times("b7b6") > 0);
        assert_eq!(times("d8h4"), 0);
        assert!(pick(&found, Color::Black, BEGINNER_SPREAD, 1.0).is_some());
    }

    #[test]
    fn a_beginner_sees_a_mate_in_one() {
        let found =
            evaluation(&[(Score::Mate(1), "a1a8"), (Score::Mate(4), "a1a7"), (Score::Cp(900), "e1e2")]);
        for step in 0..=10 {
            assert_eq!(pick(&found, Color::White, BEGINNER_SPREAD, f64::from(step) / 10.0).unwrap(), "a1a8");
        }
    }

    /// Mede a força do Iniciante em partidas de verdade. Só roda quando pedido:
    /// `cargo test measures_the_beginner -- --ignored --nocapture`
    #[test]
    #[ignore = "mede a força, leva cerca de um minuto"]
    fn measures_the_beginner() {
        const OPTIONS: EngineOptions = EngineOptions { threads: 1, hash_mb: 16 };
        let spreads: Vec<f64> = std::env::var("SPREADS")
            .map(|list| list.split(',').map(|spread| spread.parse().unwrap()).collect())
            .unwrap_or(vec![BEGINNER_SPREAD]);
        let deadline = Instant::now() + Duration::from_secs(45);
        let next = AtomicUsize::new(0);
        // Por ajuste: pontos, partidas e lances.
        let totals = Mutex::new(vec![(0.0, 0, 0); spreads.len()]);
        std::thread::scope(|scope| {
            for _ in 0..8 {
                scope.spawn(|| {
                    let engine = Engine::new(find_executable());
                    let token = CancelToken::default();
                    while Instant::now() < deadline {
                        let game = next.fetch_add(1, Ordering::Relaxed);
                        let which = game % spreads.len();
                        let beginner =
                            if (game / spreads.len()).is_multiple_of(2) { Side::White } else { Side::Black };
                        let mut line = Line { start: Chess::default(), moves: Vec::new() };
                        let end = loop {
                            if let Some(end) = end_of(&line) {
                                break end;
                            }
                            let position = line.positions().pop().unwrap();
                            let uci = if (position.turn() == Color::White) == (beginner == Side::White) {
                                play_as_beginner(&engine, &line, spreads[which], OPTIONS, &token)
                            } else {
                                engine.play(
                                    &analysis::request_for(&line, LIMITED_NODES),
                                    1320,
                                    OPTIONS,
                                    &token,
                                )
                            };
                            let uci: UciMove = uci.unwrap().parse().unwrap();
                            line.moves.push(uci.to_move(&position).unwrap());
                        };
                        let points = end.winner.map_or(0.5, |winner| f64::from(u8::from(winner == beginner)));
                        let mut totals = totals.lock().unwrap();
                        totals[which].0 += points;
                        totals[which].1 += 1;
                        totals[which].2 += line.moves.len() / 2;
                    }
                });
            }
        });
        for (spread, (points, games, moves)) in spreads.iter().zip(totals.into_inner().unwrap()) {
            let share = points / f64::from(games);
            let difference = -400.0 * (1.0 / share - 1.0).log10();
            println!(
                "{spread}: {points} de {games} contra 1320 ({:.0}%, {difference:+.0}), {} lances por partida",
                share * 100.0,
                moves / games as usize
            );
        }
    }
}
