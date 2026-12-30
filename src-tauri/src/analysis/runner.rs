//! Percorre uma partida pedindo ao motor a avaliação de cada posição.

use shakmaty::uci::UciMove;
use shakmaty::{CastlingMode, Chess, Move, Position};

use super::{PositionEvaluation, Score, fen_of};
use crate::engine::{CancelToken, Engine, EngineError, EngineOptions, SearchRequest};

/// Uma sequência de lances a partir de uma posição.
#[derive(Debug, Clone)]
pub struct Line {
    pub start: Chess,
    pub moves: Vec<Move>,
}

impl Line {
    /// Posição inicial seguida da posição depois de cada lance.
    pub fn positions(&self) -> Vec<Chess> {
        let mut position = self.start.clone();
        let mut positions = vec![position.clone()];
        for &played in &self.moves {
            position.play_unchecked(played);
            positions.push(position.clone());
        }
        positions
    }

    /// Lances em UCI, no formato que o Stockfish espera.
    pub fn uci_moves(&self) -> Vec<String> {
        self.moves
            .iter()
            .map(|&played| UciMove::from_move(played, CastlingMode::Standard).to_string())
            .collect()
    }
}

/// Avalia a última posição da linha.
pub fn evaluate(
    engine: &Engine,
    line: &Line,
    nodes: u64,
    options: EngineOptions,
    cancel: &CancelToken,
) -> Result<PositionEvaluation, EngineError> {
    let last = line.positions().pop().expect("há sempre a posição inicial");
    evaluate_at(engine, line, &last, line.moves.len(), nodes, options, cancel)
}

/// Avalia todas as posições, chamando `on_progress(prontas, total)` a cada uma.
pub fn evaluate_game(
    engine: &Engine,
    game: &Line,
    nodes: u64,
    options: EngineOptions,
    cancel: &CancelToken,
    mut on_progress: impl FnMut(usize, usize),
) -> Result<Vec<PositionEvaluation>, EngineError> {
    let positions = game.positions();
    let total = positions.len();
    let mut evaluations = Vec::with_capacity(total);
    // Do fim para o começo: o motor lembra o que já calculou, então ao chegar
    // num lance ele já sabe o que acontece depois. Medido: mais preciso pelo
    // mesmo tempo.
    for (ply, position) in positions.iter().enumerate().rev() {
        on_progress(evaluations.len(), total);
        evaluations.push(evaluate_at(engine, game, position, ply, nodes, options, cancel)?);
    }
    evaluations.reverse();
    on_progress(total, total);
    Ok(evaluations)
}

fn evaluate_at(
    engine: &Engine,
    line: &Line,
    position: &Chess,
    ply: usize,
    nodes: u64,
    options: EngineOptions,
    cancel: &CancelToken,
) -> Result<PositionEvaluation, EngineError> {
    if let Some(score) = Score::of_finished_game(position) {
        return Ok(PositionEvaluation { score, depth: 0, lines: Vec::new() });
    }
    engine.evaluate(&request_at(line, position, ply, nodes), options, cancel)
}

/// Os lances anteriores vão junto para o motor reconhecer empate por repetição.
fn request_at(line: &Line, position: &Chess, ply: usize, nodes: u64) -> SearchRequest {
    SearchRequest {
        start_fen: fen_of(&line.start),
        moves: line.uci_moves()[..ply].to_vec(),
        turn: position.turn(),
        nodes,
    }
}

/// O pedido ao motor para a última posição da linha.
pub fn request_for(line: &Line, nodes: u64) -> SearchRequest {
    let last = line.positions().pop().expect("há sempre a posição inicial");
    request_at(line, &last, line.moves.len(), nodes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::game_view;
    use crate::analysis::math::MoveClass;
    use crate::engine::find_executable;
    use crate::pgn::parse_game;

    /// Teste de ponta a ponta: PGN, Stockfish de verdade e cálculos.
    #[test]
    fn analyzes_a_real_game() {
        let game = parse_game(include_str!("../../../exemplos/partida-da-opera.pgn")).unwrap();
        let line = Line { start: game.start.clone(), moves: game.moves.clone() };
        let engine = Engine::new(find_executable());
        let options = EngineOptions { threads: 2, hash_mb: 64 };
        let mut progress = Vec::new();
        let evaluations =
            evaluate_game(&engine, &line, 100_000, options, &CancelToken::default(), |done, total| {
                progress.push((done, total));
            })
            .unwrap();

        assert_eq!(evaluations.len(), 34);
        assert_eq!(progress.first(), Some(&(0, 34)));
        assert_eq!(progress.last(), Some(&(34, 34)));
        assert_eq!(evaluations[33].score, Score::Checkmate { white_wins: true });
        // Antes de 16. Qb8+ o mate em 2 já existe, e Morphy joga exatamente ele.
        assert_eq!(evaluations[30].score, Score::Mate(2));
        assert_eq!(evaluations[30].lines[0].moves[0], "b3b8");

        let view = game_view(&game, &evaluations);
        assert_eq!(view.moves[30].class, Some(MoveClass::Best));
        assert_eq!(view.moves[32].class, Some(MoveClass::Best));
        let accuracy = view.summary.unwrap().game;
        assert!(accuracy.white.unwrap() > accuracy.black.unwrap());
    }
}
