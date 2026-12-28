//! Monta os dados prontos para a interface, que não conhece as regras do xadrez.

use std::collections::BTreeMap;

use serde::Serialize;
use shakmaty::san::{SanPlus, Suffix};
use shakmaty::uci::UciMove;
use shakmaty::{CastlingMode, CastlingSide, Chess, Color, Position, Role};

use super::advice::{self, Comparison, Situation};
use super::math::{self, Accuracies, MoveClass};
use super::{EngineLine, Line, PositionEvaluation, Score, fen_of};
use crate::pgn::{Game, Tags};

/// Lances de cada lado que contam como abertura.
const OPENING_MOVES_PER_SIDE: usize = 5;

#[derive(Debug, Clone, Serialize)]
pub struct MoveView {
    pub san: String,
    pub uci: String,
    pub from: String,
    pub to: String,
    pub number: u32,
    pub black: bool,
    // Os campos abaixo servem para dizer o lance em palavras.
    pub piece: &'static str,
    pub captured: Option<&'static str>,
    pub promotion: Option<&'static str>,
    pub castling: Option<&'static str>,
    pub check: bool,
    pub mate: bool,
    /// Outra peça do mesmo tipo também poderia ir para a mesma casa.
    pub ambiguous: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct LineView {
    pub score: Score,
    pub comparison: Comparison,
    pub moves: Vec<MoveView>,
}

#[derive(Debug, Clone, Serialize)]
pub struct EvaluationView {
    pub score: Score,
    /// Chance de vitória das brancas, para a barra e o gráfico.
    pub white_win_percent: f64,
    pub situation: Situation,
    pub depth: u32,
    pub lines: Vec<LineView>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PositionView {
    pub fen: String,
    pub turn: &'static str,
    pub check: bool,
    /// Para cada casa de origem, as casas aonde a peça pode ir.
    pub destinations: BTreeMap<String, Vec<String>>,
    pub evaluation: Option<EvaluationView>,
}

#[derive(Debug, Clone, Serialize)]
pub struct GameMoveView {
    #[serde(flatten)]
    pub played: MoveView,
    pub class: Option<MoveClass>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ClassCounts {
    pub best: u32,
    pub excellent: u32,
    pub good: u32,
    pub inaccuracy: u32,
    pub mistake: u32,
    pub blunder: u32,
}

impl ClassCounts {
    fn add(&mut self, class: MoveClass) {
        *match class {
            MoveClass::Best => &mut self.best,
            MoveClass::Excellent => &mut self.excellent,
            MoveClass::Good => &mut self.good,
            MoveClass::Inaccuracy => &mut self.inaccuracy,
            MoveClass::Mistake => &mut self.mistake,
            MoveClass::Blunder => &mut self.blunder,
        } += 1;
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Summary {
    pub game: Accuracies,
    pub opening: Accuracies,
    /// Posição (índice) em que a abertura termina e a avaliação nela: mostra
    /// quem saiu da abertura em vantagem.
    pub opening_end_ply: usize,
    pub opening_end_score: Score,
    pub white_counts: ClassCounts,
    pub black_counts: ClassCounts,
}

#[derive(Debug, Clone, Serialize)]
pub struct GameView {
    pub tags: Tags,
    pub pgn: String,
    pub start_fen: Option<String>,
    pub positions: Vec<PositionView>,
    pub moves: Vec<GameMoveView>,
    pub summary: Option<Summary>,
}

pub fn position_view(position: &Chess, evaluation: Option<&PositionEvaluation>) -> PositionView {
    let mut destinations: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for legal_move in position.legal_moves() {
        let (from, to) = squares(&UciMove::from_standard(legal_move).to_string());
        let targets = destinations.entry(from).or_default();
        // Cada promoção gera quatro lances com o mesmo destino.
        if !targets.contains(&to) {
            targets.push(to);
        }
    }
    PositionView {
        fen: fen_of(position),
        turn: if position.turn() == Color::White { "white" } else { "black" },
        check: position.is_check(),
        destinations,
        evaluation: evaluation.map(|evaluation| evaluation_view(position, evaluation)),
    }
}

pub fn evaluation_view(position: &Chess, evaluation: &PositionEvaluation) -> EvaluationView {
    // As primeiras versões podiam salvar o mesmo lance em duas linhas.
    let mut lines: Vec<&EngineLine> = Vec::with_capacity(evaluation.lines.len());
    for line in &evaluation.lines {
        if lines.iter().all(|shown| shown.moves.first() != line.moves.first()) {
            lines.push(line);
        }
    }
    let scores: Vec<Score> = lines.iter().map(|line| line.score).collect();
    let comparisons = advice::compare_lines(&scores, position.turn(), position.legal_moves().len());
    EvaluationView {
        score: evaluation.score,
        situation: advice::situation(evaluation.score),
        white_win_percent: math::win_percent(evaluation.score),
        depth: evaluation.depth,
        lines: lines
            .into_iter()
            .zip(comparisons)
            .map(|(line, comparison)| LineView {
                score: line.score,
                comparison,
                moves: describe_uci_moves(position, &line.moves),
            })
            .collect(),
    }
}

/// Joga os lances para poder escrevê-los em notação de xadrez, com a numeração.
fn describe_uci_moves(position: &Chess, uci_moves: &[String]) -> Vec<MoveView> {
    let mut position = position.clone();
    let mut described = Vec::with_capacity(uci_moves.len());
    for text in uci_moves {
        let Some(played) = text.parse::<UciMove>().ok().and_then(|uci| uci.to_move(&position).ok()) else {
            break;
        };
        described.push(describe_and_play(&mut position, played));
    }
    described
}

pub fn describe_and_play(position: &mut Chess, played: shakmaty::Move) -> MoveView {
    let uci = UciMove::from_move(played, CastlingMode::Standard).to_string();
    let (from, to) = squares(&uci);
    let number = position.fullmoves().get();
    let black = position.turn() == Color::Black;
    let ambiguous = position.legal_moves().iter().any(|other| {
        other.role() == played.role() && other.to() == played.to() && other.from() != played.from()
    });
    let san = SanPlus::from_move_and_play_unchecked(position, played);
    MoveView {
        uci,
        from,
        to,
        number,
        black,
        piece: role_name(played.role()),
        captured: played.capture().map(role_name),
        promotion: played.promotion().map(role_name),
        castling: played.castling_side().map(|side| match side {
            CastlingSide::KingSide => "short",
            CastlingSide::QueenSide => "long",
        }),
        check: san.suffix.is_some(),
        mate: san.suffix == Some(Suffix::Checkmate),
        ambiguous,
        san: san.to_string(),
    }
}

fn role_name(role: Role) -> &'static str {
    match role {
        Role::Pawn => "pawn",
        Role::Knight => "knight",
        Role::Bishop => "bishop",
        Role::Rook => "rook",
        Role::Queen => "queen",
        Role::King => "king",
    }
}

fn squares(uci: &str) -> (String, String) {
    (uci[0..2].to_owned(), uci[2..4].to_owned())
}

/// `evaluations` vazio monta a partida ainda sem análise.
pub fn game_view(game: &Game, evaluations: &[PositionEvaluation]) -> GameView {
    let line = Line { start: game.start.clone(), moves: game.moves.clone() };
    let positions = line.positions();
    let analyzed = evaluations.len() == positions.len();

    let mut moves = Vec::with_capacity(game.moves.len());
    let mut white_counts = ClassCounts::default();
    let mut black_counts = ClassCounts::default();
    for (ply, &played) in game.moves.iter().enumerate() {
        let mut position = positions[ply].clone();
        let mover = position.turn();
        let described = describe_and_play(&mut position, played);
        let class = analyzed.then(|| {
            let (before, after) = (&evaluations[ply], &evaluations[ply + 1]);
            let loss =
                math::win_chance_loss(math::win_percent(before.score), math::win_percent(after.score), mover);
            let first_choice = before.lines.first().and_then(|line| line.moves.first());
            math::classify(first_choice == Some(&described.uci), loss)
        });
        if let Some(class) = class {
            match mover {
                Color::White => white_counts.add(class),
                Color::Black => black_counts.add(class),
            }
        }
        moves.push(GameMoveView { played: described, class });
    }

    let summary = analyzed.then(|| {
        let (game_accuracy, opening) = game_accuracies(game, evaluations);
        let opening_end_ply = opening_end(game);
        Summary {
            game: game_accuracy,
            opening,
            opening_end_ply,
            opening_end_score: evaluations[opening_end_ply].score,
            white_counts,
            black_counts,
        }
    });

    GameView {
        tags: game.tags.clone(),
        pgn: game.pgn.clone(),
        start_fen: game.start_fen.clone(),
        positions: positions
            .iter()
            .enumerate()
            .map(|(ply, position)| position_view(position, evaluations.get(ply).filter(|_| analyzed)))
            .collect(),
        moves,
        summary,
    }
}

fn opening_end(game: &Game) -> usize {
    game.moves.len().min(OPENING_MOVES_PER_SIDE * 2)
}

/// Precisão da partida inteira e da abertura.
pub fn game_accuracies(game: &Game, evaluations: &[PositionEvaluation]) -> (Accuracies, Accuracies) {
    let mut win_percents: Vec<f64> =
        evaluations.iter().map(|evaluation| math::win_percent(evaluation.score)).collect();
    // O valor fixo do Lichess só faz sentido na posição inicial normal.
    if game.start_fen.is_none()
        && let Some(first) = win_percents.first_mut()
    {
        *first = math::win_percent_from_cp(math::INITIAL_POSITION_CP);
    }
    let first_mover = game.start.turn();
    let opening_positions = (opening_end(game) + 1).min(win_percents.len());
    (
        math::game_accuracy(&win_percents, first_mover),
        math::game_accuracy(&win_percents[..opening_positions], first_mover),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pgn::parse_game;

    fn evaluation(cp: i32, best: &str) -> PositionEvaluation {
        PositionEvaluation {
            score: Score::Cp(cp),
            depth: 10,
            lines: vec![EngineLine { score: Score::Cp(cp), moves: vec![best.to_owned()] }],
        }
    }

    #[test]
    fn classifies_moves_of_both_sides() {
        let game = parse_game("1. e4 f6 2. d4 g5 *").unwrap();
        let view = game_view(
            &game,
            &[
                evaluation(30, "e2e4"),
                evaluation(30, "e7e5"),
                evaluation(100, "d2d4"),
                evaluation(100, "e7e6"),
                evaluation(600, "d1h5"),
            ],
        );
        let classes: Vec<_> = view.moves.iter().map(|m| m.class.unwrap()).collect();
        assert_eq!(classes, [MoveClass::Best, MoveClass::Inaccuracy, MoveClass::Best, MoveClass::Blunder]);
        let summary = view.summary.unwrap();
        assert_eq!(summary.white_counts.best, 2);
        assert_eq!(summary.black_counts.blunder, 1);
        assert_eq!(summary.opening_end_ply, 4);
        // Com menos de 5 lances, abertura e partida são o mesmo trecho.
        assert_eq!(summary.opening, summary.game);
    }

    #[test]
    fn game_without_analysis_has_no_classes() {
        let view = game_view(&parse_game("1. e4 e5 *").unwrap(), &[]);
        assert_eq!(view.positions.len(), 3);
        assert!(view.summary.is_none());
        assert!(view.moves.iter().all(|m| m.class.is_none()));
    }

    #[test]
    fn promotion_and_castling_destinations() {
        let game = parse_game("[FEN \"8/P5k1/8/8/8/8/8/4K2R w K - 0 1\"]\n\n1. O-O *").unwrap();
        let view = position_view(&game.start, None);
        assert_eq!(view.destinations["a7"], ["a8"]);
        assert!(view.destinations["e1"].contains(&"g1".to_owned()));
    }

    #[test]
    fn engine_lines_are_written_with_move_numbers() {
        let moves = describe_uci_moves(&Chess::default(), &["e2e4".into(), "e7e5".into(), "zzz".into()]);
        assert_eq!(moves.len(), 2);
        assert_eq!((moves[1].san.as_str(), moves[1].number, moves[1].black), ("e5", 1, true));
    }

    /// Joga os lances a partir de `fen` e devolve a descrição do último.
    fn last_move(fen: &str, uci_moves: &[&str]) -> MoveView {
        let position =
            fen.parse::<shakmaty::fen::Fen>().unwrap().into_position(CastlingMode::Standard).unwrap();
        let moves: Vec<String> = uci_moves.iter().map(|&text| text.to_owned()).collect();
        describe_uci_moves(&position, &moves).pop().unwrap()
    }

    #[test]
    fn moves_carry_what_is_needed_to_say_them_in_words() {
        const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
        let knight = last_move(START, &["g1f3"]);
        assert_eq!(
            (knight.piece, knight.captured, knight.check, knight.ambiguous),
            ("knight", None, false, false)
        );

        let mate = last_move(START, &["e2e4", "e7e5", "f1c4", "b8c6", "d1h5", "g8f6", "h5f7"]);
        assert_eq!((mate.piece, mate.captured, mate.check, mate.mate), ("queen", Some("pawn"), true, true));

        let en_passant = last_move("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1", &["e5d6"]);
        assert_eq!((en_passant.piece, en_passant.captured), ("pawn", Some("pawn")));

        let promotion = last_move("8/P5k1/8/8/8/8/8/4K3 w - - 0 1", &["a7a8n"]);
        assert_eq!((promotion.piece, promotion.promotion), ("pawn", Some("knight")));
    }

    #[test]
    fn castling_is_told_apart_from_a_king_move() {
        const BOTH: &str = "4k3/8/8/8/8/8/8/R3K2R w KQ - 0 1";
        assert_eq!(last_move(BOTH, &["e1g1"]).castling, Some("short"));
        assert_eq!(last_move(BOTH, &["e1c1"]).castling, Some("long"));
        assert_eq!(last_move(BOTH, &["e1f1"]).castling, None);
    }

    #[test]
    fn says_when_two_pieces_could_make_the_move() {
        const KNIGHTS: &str = "4k3/8/8/8/8/5N2/8/1N2K3 w - - 0 1";
        assert!(last_move(KNIGHTS, &["b1d2"]).ambiguous);
        assert!(!last_move(KNIGHTS, &["b1c3"]).ambiguous);
    }

    /// Análises salvas pelas primeiras versões podem ter o mesmo lance em duas linhas.
    #[test]
    fn repeated_suggestions_are_shown_once() {
        let mut saved = evaluation(30, "e2e4");
        saved.lines.push(EngineLine { score: Score::Cp(20), moves: vec!["d2d4".into(), "d7d5".into()] });
        saved.lines.push(EngineLine { score: Score::Cp(10), moves: vec!["d2d4".into(), "g8f6".into()] });
        let view = evaluation_view(&Chess::default(), &saved);
        let first_moves: Vec<_> = view.lines.iter().map(|line| line.moves[0].uci.as_str()).collect();
        assert_eq!(first_moves, ["e2e4", "d2d4"]);
    }
}
