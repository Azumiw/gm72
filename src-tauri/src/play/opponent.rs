//! Os lances do adversário em cada nível.
//!
//! O Stockfish sabe jogar mais fraco, mas só até 1320 na escala dele, o que ainda
//! é forte para quem está começando. Os dois níveis mais fracos são nossos: comparam
//! todos os lances e sorteiam, com os melhores saindo mais vezes.

use std::hash::{BuildHasher, RandomState};

use serde::{Deserialize, Serialize};
use shakmaty::{Color, Position};

use crate::analysis::{self, Line, PositionEvaluation, Score};
use crate::engine::{CancelToken, Engine, EngineError, EngineOptions};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Strength {
    #[default]
    Newcomer,
    Beginner,
    Intermediate,
    Hard,
}

/// As partidas têm um Stockfish só delas, para a análise não as fazer esperar.
/// Ele examina poucas posições, então um núcleo e pouca memória bastam.
pub const ENGINE_OPTIONS: EngineOptions = EngineOptions { threads: 1, hash_mb: 16 };

/// O bastante para o Stockfish limitado, que já erra de propósito.
const LIMITED_NODES: u64 = 50_000;
/// Pouco, para os níveis que sorteiam também não enxergarem longe.
const DRAWN_NODES: u64 = 8_000;

/// Como um nível que sorteia os lances erra.
#[derive(Debug, Clone, Copy)]
struct Habits {
    /// Quantos centipeões um lance precisa perder para sair 2,7 vezes menos.
    spread: f64,
    /// Nunca perde mais do que isto num lance.
    worst: i32,
}

/// Entrega peças, até uma torre, como quem está aprendendo.
const NEWCOMER: Habits = Habits { spread: 270.0, worst: 700 };
/// Erra, mas quase não entrega peças de graça.
const BEGINNER: Habits = Habits { spread: 180.0, worst: 350 };
/// Com a partida decidida, diferenças acima disto não querem dizer nada.
const DECIDED: i32 = 1_500;

impl Strength {
    /// Na escala do Stockfish. `None` para os níveis que são nossos.
    fn elo(self) -> Option<u32> {
        match self {
            Strength::Newcomer | Strength::Beginner => None,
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
    cancel: &CancelToken,
) -> Result<String, EngineError> {
    if let Some(elo) = strength.elo() {
        return engine.play(&analysis::request_for(line, LIMITED_NODES), elo, ENGINE_OPTIONS, cancel);
    }
    let habits = if strength == Strength::Newcomer { NEWCOMER } else { BEGINNER };
    draw_move(engine, line, habits, cancel)
}

fn draw_move(
    engine: &Engine,
    line: &Line,
    habits: Habits,
    cancel: &CancelToken,
) -> Result<String, EngineError> {
    let evaluation =
        engine.evaluate_every_move(&analysis::request_for(line, DRAWN_NODES), ENGINE_OPTIONS, cancel)?;
    let mover = line.positions().pop().expect("há sempre a posição inicial").turn();
    // O acaso da biblioteca padrão basta para variar a partida.
    let roll = RandomState::new().hash_one(0) as f64 / u64::MAX as f64;
    pick(&evaluation, mover, habits, roll).ok_or(EngineError::NotResponding)
}

/// `roll` vai de 0 a 1. Cada lance ocupa um pedaço, menor quanto mais ele perde.
fn pick(evaluation: &PositionEvaluation, mover: Color, habits: Habits, roll: f64) -> Option<String> {
    let best = value(evaluation.lines.first()?.score, mover);
    let choices: Vec<(f64, &String)> = evaluation
        .lines
        .iter()
        .filter_map(|line| {
            let lost = (best - value(line.score, mover)).max(0);
            let weight = (-f64::from(lost) / habits.spread).exp();
            (lost <= habits.worst).then_some((weight, line.moves.first()?))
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
        // Um mate curto vale bem mais que um longo: quem sorteia também precisa acabar a partida.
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
            .map(|step| pick(&found, Color::Black, BEGINNER, f64::from(step) / 100.0).unwrap())
            .collect();
        let times = |uci: &str| draws.iter().filter(|drawn| *drawn == uci).count();
        assert!(times("a7a6") > times("b7b6") && times("b7b6") > 0);
        assert_eq!(times("d8h4"), 0);
        assert!(pick(&found, Color::Black, BEGINNER, 1.0).is_some());
    }

    #[test]
    fn a_newcomer_gives_pieces_away_more_often() {
        let found =
            evaluation(&[(Score::Cp(0), "a2a3"), (Score::Cp(-320), "b1c3"), (Score::Cp(-600), "d1h5")]);
        let times = |habits: Habits, uci: &str| {
            (0..100)
                .filter(|&step| pick(&found, Color::White, habits, f64::from(step) / 100.0).unwrap() == uci)
                .count()
        };
        assert!(times(NEWCOMER, "b1c3") > times(BEGINNER, "b1c3"));
        assert!(times(NEWCOMER, "d1h5") > 0 && times(BEGINNER, "d1h5") == 0);
    }

    #[test]
    fn a_beginner_sees_a_mate_in_one() {
        let found =
            evaluation(&[(Score::Mate(1), "a1a8"), (Score::Mate(4), "a1a7"), (Score::Cp(900), "e1e2")]);
        for step in 0..=10 {
            assert_eq!(pick(&found, Color::White, BEGINNER, f64::from(step) / 10.0).unwrap(), "a1a8");
        }
    }

    /// Mede os níveis que sorteiam em partidas de verdade. Só roda quando pedido:
    /// `cargo test measures_the_drawn -- --ignored --nocapture`
    /// `NEWCOMERS="270:700,320:950"` experimenta outros ajustes (sorteio:pior).
    #[test]
    #[ignore = "mede a força, leva cerca de um minuto"]
    fn measures_the_drawn_levels() {
        let tried: Vec<Habits> = std::env::var("NEWCOMERS").map_or(vec![NEWCOMER], |list| {
            list.split(',')
                .map(|habits| {
                    let (spread, worst) = habits.split_once(':').unwrap();
                    Habits { spread: spread.parse().unwrap(), worst: worst.parse().unwrap() }
                })
                .collect()
        });
        let deadline = Instant::now() + Duration::from_secs(45);
        let next = AtomicUsize::new(0);
        // Por ajuste: pontos contra o Iniciante, partidas e lances.
        let totals = Mutex::new(vec![(0.0, 0, 0); tried.len()]);
        std::thread::scope(|scope| {
            for _ in 0..8 {
                scope.spawn(|| {
                    let engine = Engine::new(find_executable());
                    let token = CancelToken::default();
                    while Instant::now() < deadline {
                        let game = next.fetch_add(1, Ordering::Relaxed);
                        let which = game % tried.len();
                        let newcomer =
                            if (game / tried.len()).is_multiple_of(2) { Side::White } else { Side::Black };
                        let mut line = Line { start: Chess::default(), moves: Vec::new() };
                        let end = loop {
                            if let Some(end) = end_of(&line) {
                                break end;
                            }
                            let position = line.positions().pop().unwrap();
                            let their_turn = (position.turn() == Color::White) == (newcomer == Side::White);
                            let habits = if their_turn { tried[which] } else { BEGINNER };
                            let uci = draw_move(&engine, &line, habits, &token);
                            let uci: UciMove = uci.unwrap().parse().unwrap();
                            line.moves.push(uci.to_move(&position).unwrap());
                        };
                        let points = end.winner.map_or(0.5, |winner| f64::from(u8::from(winner == newcomer)));
                        let mut totals = totals.lock().unwrap();
                        totals[which].0 += points;
                        totals[which].1 += 1;
                        totals[which].2 += line.moves.len() / 2;
                    }
                });
            }
        });
        for (habits, (points, games, moves)) in tried.iter().zip(totals.into_inner().unwrap()) {
            let share = points / f64::from(games);
            println!(
                "{habits:?}: {points} de {games} contra o Iniciante ({:.0}%), {} lances por partida",
                share * 100.0,
                moves / games as usize
            );
        }
    }
}
