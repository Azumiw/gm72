//! O relógio da partida: quanto o adversário pensa e o que acontece quando o tempo acaba.
//!
//! Quem conta o tempo é a tela, que é onde os lances aparecem.

use std::hash::{BuildHasher, RandomState};

use serde::{Deserialize, Serialize};
use shakmaty::{Color, Position};

use super::{End, EndReason, side_of};
use crate::analysis::Line;
use crate::openings::Side;

/// O ritmo da partida, em segundos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Clock {
    pub initial: u32,
    /// Quanto se ganha a cada lance.
    pub increment: u32,
}

/// Em quantos lances o adversário divide o tempo que tem.
const MOVES_AHEAD: f64 = 28.0;
/// Os primeiros lances de cada lado saem mais depressa, como os de quem já os conhece.
const OPENING_MOVES: usize = 6;
/// Esperar mais do que isto por um lance seria só chato.
const LONGEST_THINK: f64 = 25_000.0;

/// Quanto o adversário pensa neste lance, em milissegundos.
///
/// É um tempo imitado, e não o que o computador levou: assim um PC lento não o
/// faz perder. Como uma pessoa, ele se apressa com pouco tempo, mas nunca joga na
/// hora, então pode ficar sem tempo numa partida longa.
pub fn think_time(line: &Line, left: u32, clock: Clock) -> u32 {
    think_time_with(line, left, clock, RandomState::new().hash_one(0) as f64 / u64::MAX as f64)
}

/// `roll` vai de 0 a 1.
fn think_time_with(line: &Line, left: u32, clock: Clock, roll: f64) -> u32 {
    let positions = line.positions();
    let last = positions.last().expect("há sempre a posição inicial");
    let easy = line.moves.len() / 2 < OPENING_MOVES
        || last.legal_moves().len() <= 2
        || line.moves.last().is_some_and(|played| played.is_capture());
    let usual = f64::from(left) / MOVES_AHEAD + f64::from(clock.increment) * 800.0;
    // Na maior parte das vezes pensa pouco; de vez em quando, bem mais. A média é 1.
    let variation = 0.4 + 1.8 * roll * roll;
    let spent = usual * variation * if easy { 0.35 } else { 1.0 };
    // O mínimo de quem precisa ver o lance e mover a peça.
    spent.clamp(500.0 + 900.0 * roll, LONGEST_THINK) as u32
}

/// O fim da partida quando o tempo de `loser` acaba: derrota, ou empate se o
/// outro lado não tem com que dar mate.
pub fn out_of_time(line: &Line, loser: Side) -> End {
    let positions = line.positions();
    let last = positions.last().expect("há sempre a posição inicial");
    let winner = if loser == Side::White { Color::Black } else { Color::White };
    End {
        reason: EndReason::Time,
        winner: (!last.has_insufficient_material(winner)).then(|| side_of(winner)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play::tests::line;
    use shakmaty::fen::Fen;
    use shakmaty::{CastlingMode, Chess};

    const BLITZ: Clock = Clock { initial: 180, increment: 0 };

    #[test]
    fn spends_like_a_person() {
        let quiet = line(&"g1f3 g8f6 f3g1 f6g8 ".repeat(4));
        let half = |left, clock| think_time_with(&quiet, left, clock, 0.5);
        assert!(half(180_000, BLITZ) > half(60_000, BLITZ));
        assert!(half(60_000, BLITZ) > half(5_000, BLITZ));
        assert!(half(60_000, Clock { initial: 180, increment: 2 }) > half(60_000, BLITZ));
        assert!(think_time_with(&line("e2e4"), 180_000, BLITZ, 0.5) < half(180_000, BLITZ));
        for roll in [0.0, 0.5, 1.0] {
            let spent = think_time_with(&quiet, 3_600_000, BLITZ, roll);
            assert!((500..=25_000).contains(&spent), "{spent}");
        }
    }

    #[test]
    fn a_long_game_uses_up_the_time() {
        let quiet = line(&"g1f3 g8f6 f3g1 f6g8 ".repeat(4));
        let mut left = 180_000;
        let mut moves = 0;
        loop {
            // Um acaso fixo, espalhado de 0 a 1.
            let spent = think_time_with(&quiet, left, BLITZ, f64::from(moves * 37 % 101) / 100.0);
            if spent >= left {
                break;
            }
            left -= spent;
            moves += 1;
        }
        assert!((60..120).contains(&moves), "{moves}");
    }

    #[test]
    fn running_out_of_time_loses_or_draws() {
        let start = |fen: &str| Line {
            start: fen.parse::<Fen>().unwrap().into_position::<Chess>(CastlingMode::Standard).unwrap(),
            moves: Vec::new(),
        };
        let lost = End { reason: EndReason::Time, winner: Some(Side::Black) };
        assert_eq!(out_of_time(&line("e2e4 e7e5"), Side::White), lost);
        // O rei sozinho não dá mate; quem tem a torre, sim.
        let rook = start("4k3/8/8/8/8/8/8/R3K3 w - - 0 1");
        assert_eq!(out_of_time(&rook, Side::White).winner, None);
        assert_eq!(out_of_time(&rook, Side::Black).winner, Some(Side::White));
    }
}
