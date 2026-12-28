//! Tipos de avaliação. Aqui tudo já está do ponto de vista das BRANCAS; o
//! ponto de vista de quem joga, usado pelo UCI, só existe dentro de `engine`.

use serde::{Deserialize, Serialize};
use shakmaty::{Chess, Color, Position};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum Score {
    /// Centipeões: +100 é a vantagem de um peão para as brancas.
    Cp(i32),
    /// Mate forçado em N lances: positivo se as brancas dão o mate.
    Mate(i32),
    /// Xeque-mate já no tabuleiro.
    Checkmate { white_wins: bool },
    /// Empate já no tabuleiro (afogado ou material insuficiente).
    Draw,
}

impl Score {
    /// Converte o que o motor disse sobre quem joga para o lado das brancas.
    pub fn for_white(self, turn: Color) -> Self {
        match (self, turn) {
            (Score::Cp(value), Color::Black) => Score::Cp(-value),
            (Score::Mate(value), Color::Black) => Score::Mate(-value),
            (score, _) => score,
        }
    }

    /// Resultado de uma posição em que o jogo já acabou, sem precisar do motor.
    pub fn of_finished_game(position: &Chess) -> Option<Self> {
        if position.is_checkmate() {
            Some(Score::Checkmate {
                // Quem está na vez levou o mate.
                white_wins: position.turn() == Color::Black,
            })
        } else if position.is_stalemate() || position.is_insufficient_material() {
            Some(Score::Draw)
        } else {
            None
        }
    }
}

/// Uma das melhores continuações, com lances em UCI (ex.: "g1f3").
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EngineLine {
    pub score: Score,
    pub moves: Vec<String>,
}

/// Tudo que se sabe de uma posição. É isto que fica salvo no histórico.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PositionEvaluation {
    pub score: Score,
    pub depth: u32,
    pub lines: Vec<EngineLine>,
}
