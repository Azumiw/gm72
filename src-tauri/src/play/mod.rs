//! A partida contra o Stockfish que continua uma aula ou um treino.
//!
//! - `opponent`: escolhe os lances do adversário em cada nível;
//! - este arquivo: diz quando a partida acabou e a escreve em PGN.

mod opponent;

use serde::{Deserialize, Serialize};
use shakmaty::san::SanPlus;
use shakmaty::{Chess, Color, Position};

use crate::analysis::Line;
use crate::openings::Side;
pub use opponent::{Strength, choose_move};

/// Por que a partida acabou.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EndReason {
    Checkmate,
    Stalemate,
    /// Não sobraram peças para dar mate.
    Material,
    /// A mesma posição pela terceira vez.
    Repetition,
    /// 50 lances de cada lado sem captura nem movimento de peão.
    FiftyMoves,
    Resignation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct End {
    pub reason: EndReason,
    /// `None` é empate.
    pub winner: Option<Side>,
}

fn side_of(color: Color) -> Side {
    if color == Color::White { Side::White } else { Side::Black }
}

/// O fim da partida depois do último lance da linha, se ela acabou.
///
/// Num torneio os empates por repetição e por 50 lances precisam ser pedidos;
/// aqui são automáticos, para ninguém ficar preso num jogo que não anda.
pub fn end_of(line: &Line) -> Option<End> {
    let positions = line.positions();
    let last = positions.last().expect("há sempre a posição inicial");
    let draw = |reason| Some(End { reason, winner: None });
    if last.is_checkmate() {
        return Some(End { reason: EndReason::Checkmate, winner: Some(side_of(!last.turn())) });
    }
    if last.is_stalemate() {
        return draw(EndReason::Stalemate);
    }
    if last.is_insufficient_material() {
        return draw(EndReason::Material);
    }
    if positions.iter().filter(|position| same_position(position, last)).count() >= 3 {
        return draw(EndReason::Repetition);
    }
    if last.halfmoves() >= 100 {
        return draw(EndReason::FiftyMoves);
    }
    None
}

/// As mesmas peças, a mesma vez e os mesmos direitos. Os contadores do FEN não valem.
fn same_position(one: &Chess, other: &Chess) -> bool {
    let without_counters = |position: &Chess| {
        let fen = crate::analysis::fen_of(position);
        fen.split(' ').take(4).collect::<Vec<_>>().join(" ")
    };
    without_counters(one) == without_counters(other)
}

/// Escreve a partida em PGN, para a análise abri-la como qualquer outra.
pub fn to_pgn(line: &Line, end: End, white: &str, black: &str, date: &str) -> String {
    let result = match end.winner {
        Some(Side::White) => "1-0",
        Some(Side::Black) => "0-1",
        None => "1/2-1/2",
    };
    let mut pgn = String::new();
    for (name, value) in [("White", white), ("Black", black), ("Date", date), ("Result", result)] {
        let value = value.replace('\\', "\\\\").replace('"', "\\\"");
        pgn.push_str(&format!("[{name} \"{value}\"]\n"));
    }
    pgn.push('\n');
    let mut position = line.start.clone();
    for &played in &line.moves {
        if position.turn() == Color::White {
            pgn.push_str(&format!("{}. ", position.fullmoves()));
        }
        let san = SanPlus::from_move_and_play_unchecked(&mut position, played);
        pgn.push_str(&format!("{san} "));
    }
    pgn.push_str(result);
    pgn
}

#[cfg(test)]
mod tests {
    use shakmaty::uci::UciMove;

    use super::*;
    use crate::pgn::parse_game;

    fn line(moves: &str) -> Line {
        let mut position = Chess::default();
        let moves = moves
            .split_whitespace()
            .map(|text| {
                let played = text.parse::<UciMove>().unwrap().to_move(&position).unwrap();
                position.play_unchecked(played);
                played
            })
            .collect();
        Line { start: Chess::default(), moves }
    }

    #[test]
    fn recognizes_the_end_of_the_game() {
        assert_eq!(end_of(&line("e2e4 d7d5")), None);
        let mate = End { reason: EndReason::Checkmate, winner: Some(Side::Black) };
        assert_eq!(end_of(&line("f2f3 e7e5 g2g4 d8h4")), Some(mate));

        let once = "g1f3 g8f6 f3g1 f6g8 ";
        assert_eq!(end_of(&line(once)), None);
        let draw = End { reason: EndReason::Repetition, winner: None };
        assert_eq!(end_of(&line(&once.repeat(2))), Some(draw));

        // O afogamento mais curto que se conhece.
        let stalemate =
            "e2e3 a7a5 d1h5 a8a6 h5a5 h7h5 h2h4 a6h6 a5c7 f7f6 c7d7 e8f7 d7b7 d8d3 b7b8 d3h7 b8c8 f7g6 c8e6";
        assert_eq!(end_of(&line(stalemate)).unwrap().reason, EndReason::Stalemate);
    }

    #[test]
    fn the_analysis_can_read_the_written_game() {
        let played = line("e2e4 d7d5 e4d5 d8d5 b1c3 d5a5");
        let end = End { reason: EndReason::Resignation, winner: Some(Side::White) };
        let game = parse_game(&to_pgn(&played, end, "Stockfish \"fraco\"", "Você", "2026.12.30")).unwrap();
        assert_eq!(game.moves, played.moves);
        assert_eq!(
            [&game.tags.white, &game.tags.black, &game.tags.date, &game.tags.result],
            ["Stockfish \"fraco\"", "Você", "2026.12.30", "1-0"]
        );
    }
}
