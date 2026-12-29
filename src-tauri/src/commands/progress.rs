//! Comandos do progresso nas aberturas.

use serde::{Deserialize, Serialize};
use tauri::State;

use super::openings::find;
use super::{AppState, CommandResult, now};
use crate::analysis::MoveView;
use crate::commands::error::CommandError;
use crate::openings::{self, Level, Opening, Side, Text};
use crate::progress::{self, Answer, TrainingResult, Trend, Weakness};

/// Quantas posições sugerir de cada vez: uma lista longa desanima.
const REVIEW_LIMIT: usize = 5;

#[derive(Serialize)]
pub struct ProgressView {
    /// Capítulos vistos até o fim.
    lessons: Vec<String>,
    training_count: usize,
    /// Os últimos treinos, do mais antigo para o mais novo.
    trainings: Vec<TrainingResult>,
    trend: Option<Trend>,
    missing_to_compare: usize,
    review: Vec<ReviewItem>,
}

/// Uma posição para rever. A resposta certa não vai junto: é o que se pergunta.
#[derive(Serialize)]
pub struct ReviewItem {
    line: Vec<String>,
    /// O lance do adversário que leva à posição.
    #[serde(rename = "move")]
    played: MoveView,
    name: Option<Text>,
    missed: usize,
    seen: usize,
}

/// Um lance da pessoa no treino.
#[derive(Deserialize)]
pub struct AnswerInput {
    /// Lances até a posição em que ela jogou, em UCI.
    line: Vec<String>,
    first_try: bool,
}

#[tauri::command(async)]
pub fn get_progress(state: State<'_, AppState>, opening: String, side: Side) -> CommandResult<ProgressView> {
    let material = find(&opening)?;
    state.with_progress(|progress| {
        let trainings = progress.trainings(&opening, side)?;
        let weaknesses = progress.weaknesses(&opening, side)?;
        Ok(ProgressView {
            lessons: progress.finished_lessons(&opening, side)?,
            training_count: trainings.len(),
            trend: progress::trend(&trainings),
            missing_to_compare: progress::missing_to_compare(&trainings),
            trainings: progress::latest(&trainings).to_vec(),
            review: weaknesses
                .into_iter()
                .filter_map(|weakness| review_item(material, side, weakness))
                .take(REVIEW_LIMIT)
                .collect(),
        })
    })
}

/// `None` se uma versão nova do material não ensina mais esta posição.
fn review_item(opening: &Opening, side: Side, weakness: Weakness) -> Option<ReviewItem> {
    let mut view = openings::study(opening, side, &weakness.line)?;
    view.next.first().filter(|choice| choice.mine)?;
    Some(ReviewItem {
        played: view.moves.pop()?,
        name: view.name,
        line: weakness.line,
        missed: weakness.missed,
        seen: weakness.seen,
    })
}

#[tauri::command(async)]
pub fn finish_lesson(
    state: State<'_, AppState>,
    opening: String,
    side: Side,
    chapter: String,
) -> CommandResult<()> {
    find(&opening)?;
    state.with_progress(|progress| progress.finish_lesson(&opening, side, &chapter, now()))
}

#[tauri::command(async)]
pub fn save_training(
    state: State<'_, AppState>,
    opening: String,
    side: Side,
    level: Level,
    review: bool,
    answers: Vec<AnswerInput>,
) -> CommandResult<()> {
    find(&opening)?;
    let answers = answers
        .into_iter()
        .map(|AnswerInput { line, first_try }| {
            let position = openings::position_key(&line).ok_or_else(|| CommandError::new("invalid_line"))?;
            Ok(Answer { position, line, first_try })
        })
        .collect::<CommandResult<Vec<_>>>()?;
    state.with_progress(|progress| progress.save_training(&opening, side, level, review, &answers, now()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn weakness(line: &str) -> Weakness {
        Weakness { line: line.split(' ').map(str::to_owned).collect(), missed: 2, seen: 3 }
    }

    #[test]
    fn a_review_item_shows_the_opponents_move() {
        let opening = &openings::openings()[0];
        let item = review_item(opening, Side::Black, weakness("e2e4 d7d5 e4d5")).unwrap();
        assert_eq!((item.played.uci.as_str(), item.missed, item.seen), ("e4d5", 2, 3));
        // Vez do adversário, posição fora do material e lance impossível.
        for line in ["e2e4 d7d5", "e2e4 d7d5 h2h4 h7h5", "e2e4 e2e4"] {
            assert!(review_item(opening, Side::Black, weakness(line)).is_none(), "{line}");
        }
    }
}
