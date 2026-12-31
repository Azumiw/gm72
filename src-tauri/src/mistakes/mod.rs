//! O que mais custou pontos ao usuário nas últimas partidas dele.
//!
//! - `detect`: o tipo de cada erro;
//! - este arquivo: junta as partidas e escolhe o que mostrar.
//!
//! Conta o que aconteceu, sem dizer que é "a fraqueza" de alguém: em testes com
//! partidas reais, poucas partidas não bastam para prever as próximas.

mod detect;

use serde::Serialize;
use shakmaty::{Color, Position};

use crate::analysis::{Line, MoveView, describe_and_play};
use crate::history::SavedGame;
use crate::openings::Side;
use crate::pgn;
pub use detect::Kind;
use detect::mistake;

/// Quantas partidas, das mais recentes, entram no resumo.
pub const RECENT_GAMES: usize = 20;
/// Com menos que isto, qualquer conclusão seria acaso.
const ENOUGH_GAMES: usize = 10;
/// Em quantas partidas um erro precisa aparecer para dizer que se repete.
const REPEATED: usize = 3;
/// O segundo também aparece se custou pelo menos esta parte do primeiro.
const ALMOST_THE_SAME: f64 = 0.8;

/// Os erros explicados de uma partida.
pub struct GameMistakes {
    id: i64,
    opponent: String,
    date: String,
    found: Vec<Found>,
}

struct Found {
    kind: Kind,
    loss: f64,
    /// A posição antes do erro, contando a inicial como 0.
    ply: usize,
    played: MoveView,
}

#[derive(Debug, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Overview {
    /// O app não sabe quem é o usuário.
    NeedsNick,
    /// Ele não quer usar nick.
    Off,
    FewGames {
        missing: usize,
    },
    NothingRepeated,
    Found {
        /// Quantas partidas foram olhadas.
        games: usize,
        /// Um, ou dois que custaram quase o mesmo.
        kinds: Vec<Repeated>,
        /// Do mais caro ao mais barato.
        moves: Vec<CostlyMove>,
    },
}

#[derive(Debug, Serialize)]
pub struct Repeated {
    pub kind: Kind,
    /// Em quantas partidas apareceu.
    pub games: usize,
}

#[derive(Debug, Serialize)]
pub struct CostlyMove {
    pub game: i64,
    pub ply: usize,
    pub kind: Kind,
    pub opponent: String,
    pub date: String,
    pub played: MoveView,
}

/// Os erros da pessoa numa partida. `None` se ela não serve: não começa da posição
/// normal, ou a análise salva está incompleta ou estranha.
pub fn in_game(saved: &SavedGame, side: Side) -> Option<GameMistakes> {
    let game = pgn::parse_game(&saved.pgn).ok()?;
    let line = Line { start: game.start.clone(), moves: game.moves.clone() };
    let positions = line.positions();
    if game.start_fen.is_some() || positions.len() != saved.evaluations.len() {
        return None;
    }
    let mut found = Vec::new();
    for (ply, &played) in line.moves.iter().enumerate() {
        let before = &positions[ply];
        if (before.turn() == Color::White) != (side == Side::White) {
            continue;
        }
        let error = mistake(before, played, &saved.evaluations[ply], &saved.evaluations[ply + 1]).ok()?;
        if let Some(error) = error
            && let Some(kind) = error.kind.filter(|kind| kind.is_reliable())
        {
            let played = describe_and_play(&mut before.clone(), played);
            found.push(Found { kind, loss: error.loss, ply, played });
        }
    }
    let opponent = if side == Side::White { game.tags.black } else { game.tags.white };
    Some(GameMistakes { id: saved.id, opponent, date: game.tags.date, found })
}

/// O que mostrar, a partir das partidas mais recentes da pessoa.
pub fn overview(games: Vec<GameMistakes>) -> Overview {
    if games.len() < ENOUGH_GAMES {
        return Overview::FewGames { missing: ENOUGH_GAMES - games.len() };
    }
    let kinds = costliest(&games);
    if kinds.is_empty() {
        return Overview::NothingRepeated;
    }
    let count = games.len();
    let mut moves: Vec<(f64, CostlyMove)> = Vec::new();
    for GameMistakes { id, opponent, date, found } in games {
        for Found { kind, loss, ply, played } in found {
            if kinds.iter().any(|repeated| repeated.kind == kind) {
                let (opponent, date) = (opponent.clone(), date.clone());
                moves.push((loss, CostlyMove { game: id, ply, kind, opponent, date, played }));
            }
        }
    }
    moves.sort_by(|(one, _), (other, _)| other.total_cmp(one));
    Overview::Found { games: count, kinds, moves: moves.into_iter().map(|(_, costly)| costly).collect() }
}

/// O tipo que mais custou entre os que se repetem, e o segundo se ficou perto.
fn costliest(games: &[GameMistakes]) -> Vec<Repeated> {
    let mut totals: Vec<(f64, Repeated)> = Vec::new();
    for game in games {
        let mut seen = Vec::new();
        for Found { kind, loss, .. } in &game.found {
            let index = totals.iter().position(|(_, total)| total.kind == *kind).unwrap_or_else(|| {
                totals.push((0.0, Repeated { kind: *kind, games: 0 }));
                totals.len() - 1
            });
            totals[index].0 += loss;
            if !seen.contains(kind) {
                seen.push(*kind);
                totals[index].1.games += 1;
            }
        }
    }
    totals.retain(|(_, total)| total.games >= REPEATED);
    totals.sort_by(|(one, _), (other, _)| other.total_cmp(one));
    let most = totals.first().map_or(0.0, |(cost, _)| *cost);
    totals
        .into_iter()
        .take(2)
        .filter(|(cost, _)| *cost > most * ALMOST_THE_SAME || *cost == most)
        .map(|(_, total)| total)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::{EngineLine, PositionEvaluation, Score};
    use crate::settings::Quality;

    /// Uma partida com os erros pedidos: tipo e custo.
    fn game(found: &[(Kind, f64)]) -> GameMistakes {
        let played =
            describe_and_play(&mut shakmaty::Chess::default(), shakmaty::Chess::default().legal_moves()[0]);
        GameMistakes {
            id: 1,
            opponent: "x".into(),
            date: String::new(),
            found: found
                .iter()
                .map(|&(kind, loss)| Found { kind, loss, ply: 0, played: played.clone() })
                .collect(),
        }
    }

    /// 10 partidas: as dadas e o resto sem erros.
    fn ten(mut games: Vec<GameMistakes>) -> Vec<GameMistakes> {
        games.resize_with(10, || game(&[]));
        games
    }

    fn kinds(overview: &Overview) -> Vec<(Kind, usize)> {
        let Overview::Found { kinds, .. } = overview else { panic!("{overview:?}") };
        kinds.iter().map(|repeated| (repeated.kind, repeated.games)).collect()
    }

    #[test]
    fn waits_for_enough_games() {
        let games = (0..7).map(|_| game(&[(Kind::HungPiece, 50.0)])).collect();
        assert!(matches!(overview(games), Overview::FewGames { missing: 3 }));
    }

    #[test]
    fn only_counts_what_repeats() {
        let twice = (0..2).map(|_| game(&[(Kind::HungPiece, 50.0)])).collect();
        assert!(matches!(overview(ten(twice)), Overview::NothingRepeated));
        // Três vezes na mesma partida não é se repetir.
        let once = vec![game(&[(Kind::HungPiece, 50.0); 3])];
        assert!(matches!(overview(ten(once)), Overview::NothingRepeated));
    }

    #[test]
    fn shows_the_costliest_and_counts_games() {
        let games = (0..3)
            .map(|index| {
                game(&[
                    (Kind::HungPiece, 20.0 + f64::from(index)),
                    (Kind::HungPiece, 40.0),
                    (Kind::MissedCapture, 15.0),
                ])
            })
            .collect();
        let found = overview(ten(games));
        assert_eq!(kinds(&found), [(Kind::HungPiece, 3)]);
        let Overview::Found { games, moves, .. } = found else { unreachable!() };
        assert_eq!((games, moves.len()), (10, 6));
    }

    #[test]
    fn shows_two_when_they_cost_almost_the_same() {
        let with = |other: f64| {
            let games = (0..3).map(|_| game(&[(Kind::HungPiece, 50.0), (Kind::MissedCapture, other)]));
            kinds(&overview(ten(games.collect()))).len()
        };
        assert_eq!([with(41.0), with(40.0), with(20.0)], [2, 1, 1]);
    }

    #[test]
    fn looks_only_at_the_moves_of_the_person() {
        // As pretas entregam a dama em e5, e as brancas não a capturam.
        let evaluation = |cp: i32, uci: &str| PositionEvaluation {
            score: Score::Cp(cp),
            depth: 1,
            lines: vec![EngineLine { score: Score::Cp(cp), moves: uci.split(' ').map(Into::into).collect() }],
        };
        let mut saved = SavedGame {
            id: 7,
            pgn: "[White \"Ana\"]\n[Black \"Bia\"]\n\n1. e4 e5 2. Nf3 Qg5 3. a3 a6 *".into(),
            quality: Quality::Fast,
            evaluations: vec![
                evaluation(30, "e2e4"),
                evaluation(30, "e7e5"),
                evaluation(30, "g1f3"),
                evaluation(30, "b8c6"),
                evaluation(900, "f3g5 a7a6 a2a3"),
                evaluation(0, "g5g6"),
                evaluation(0, "b1c3"),
            ],
        };
        let found = |saved: &SavedGame, side| {
            let game = in_game(saved, side)?;
            Some((game.opponent, game.found.iter().map(|found| (found.kind, found.ply)).collect::<Vec<_>>()))
        };
        assert_eq!(found(&saved, Side::White), Some(("Bia".into(), vec![(Kind::MissedCapture, 4)])));
        assert_eq!(found(&saved, Side::Black), Some(("Ana".into(), vec![(Kind::HungPiece, 3)])));

        // Análise incompleta ou com um lance impossível: a partida fica de fora.
        saved.evaluations[4] = evaluation(900, "f3f7");
        assert_eq!(found(&saved, Side::White), None);
        saved.evaluations.pop();
        assert_eq!(found(&saved, Side::Black), None);
    }
}
