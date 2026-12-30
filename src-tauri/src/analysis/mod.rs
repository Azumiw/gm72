//! Tudo que transforma avaliações do motor em informação para o jogador.
//!
//! - `score`: os tipos de avaliação;
//! - `math`: as fórmulas (funções puras);
//! - `advice`: avaliações em ideias simples, para quem está começando;
//! - `runner`: percorre a partida pedindo avaliações ao motor;
//! - `view`: monta o que a interface mostra.

pub mod advice;
mod math;
mod runner;
mod score;
mod view;

use shakmaty::fen::Fen;
use shakmaty::{Chess, Color, EnPassantMode};

pub use math::{MoveClass, classify};
pub use runner::{Line, evaluate, evaluate_game, request_for};
pub use score::{EngineLine, PositionEvaluation, Score};
pub use view::{
    EvaluationView, GameView, MoveView, PositionView, describe_and_play, evaluation_view, game_accuracies,
    game_view, position_view,
};

/// Quanto quem jogou perdeu de chance de vitória, de 0 a 1.
pub fn loss(before: Score, after: Score, mover: Color) -> f64 {
    math::win_chance_loss(math::win_percent(before), math::win_percent(after), mover)
}

pub fn fen_of(position: &Chess) -> String {
    Fen::from_position(position, EnPassantMode::Legal).to_string()
}
