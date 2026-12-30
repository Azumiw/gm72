//! Comandos da aba Aberturas.

use serde::Serialize;
use shakmaty::Position;
use tauri::{AppHandle, Manager};

use super::{AppState, CommandResult, lock, read_line, run_in_background};
use crate::analysis::{self, EvaluationView, MoveView};
use crate::commands::error::CommandError;
use crate::openings::{self, ChapterSummary, LessonView, Level, Opening, Side, StudyView, Text, Verdict};
use crate::settings::Quality;

#[derive(Serialize)]
pub struct OpeningSummary {
    id: &'static str,
    name: &'static Text,
    /// Lances que definem a abertura, em UCI.
    start: &'static [String],
    white: Vec<ChapterSummary>,
    black: Vec<ChapterSummary>,
}

#[tauri::command(async)]
pub fn list_openings() -> Vec<OpeningSummary> {
    openings::openings()
        .iter()
        .map(|opening| OpeningSummary {
            id: &opening.id,
            name: &opening.name,
            start: &opening.start,
            white: openings::chapter_summaries(opening, Side::White),
            black: openings::chapter_summaries(opening, Side::Black),
        })
        .collect()
}

pub(super) fn find(id: &str) -> CommandResult<&'static Opening> {
    openings::find(id).ok_or_else(|| CommandError::new("invalid_line"))
}

#[tauri::command(async)]
pub fn open_lesson(opening: String, side: Side, chapter: String) -> CommandResult<LessonView> {
    openings::lesson(find(&opening)?, side, &chapter).ok_or_else(|| CommandError::new("invalid_line"))
}

/// Uma posição qualquer do estudo. Fora do material, vem sem texto.
#[tauri::command(async)]
pub fn study_position(opening: String, side: Side, moves: Vec<String>) -> CommandResult<StudyView> {
    openings::study(find(&opening)?, side, &moves).ok_or_else(|| CommandError::new("invalid_line"))
}

/// A resposta do adversário no Treinador. `None` quando a linha acabou.
#[tauri::command(async)]
pub fn training_reply(
    opening: String,
    side: Side,
    moves: Vec<String>,
    level: Level,
) -> CommandResult<Option<String>> {
    Ok(openings::reply(find(&opening)?, side, &moves, level))
}

/// A resposta do adversário quando a pessoa saiu do material. `None` quando já se
/// jogou o bastante ou a partida acabou.
#[tauri::command]
pub async fn outside_reply(
    app: AppHandle,
    moves: Vec<String>,
    level: Level,
) -> CommandResult<Option<String>> {
    let line = read_line(None, &moves)?;
    if !openings::replies_outside(moves.len()) {
        return Ok(None);
    }
    let cancel = app.state::<AppState>().engine.begin_job();
    run_in_background(move || {
        let state = app.state::<AppState>();
        let options = lock(&state.settings).engine_options(state.hardware);
        // O adversário não precisa ser perfeito: a qualidade rápida já basta.
        let evaluation = analysis::evaluate(&state.engine, &line, Quality::Fast.nodes(), options, &cancel)?;
        let position = line.positions().pop().expect("há sempre a posição inicial");
        Ok(openings::reply_outside(&evaluation, position.turn(), level))
    })
    .await
}

/// O que o Stockfish acha de um lance que não está no material.
#[derive(Serialize)]
pub struct Judgement {
    verdict: Verdict,
    /// Ruim demais para o treino seguir.
    redo: bool,
    /// A posição depois do lance.
    evaluation: EvaluationView,
    /// Resposta mais forte do outro lado.
    reply: Option<MoveView>,
    /// O que era melhor jogar, se o lance não foi bom.
    better: Option<MoveView>,
}

/// Julga o último lance de `moves`. Um pedido novo cancela o anterior.
#[tauri::command]
pub async fn judge_move(app: AppHandle, moves: Vec<String>) -> CommandResult<Judgement> {
    let after = read_line(None, &moves)?;
    let played = moves.last().cloned().ok_or_else(|| CommandError::new("invalid_line"))?;
    let before = read_line(None, &moves[..moves.len() - 1])?;
    let cancel = app.state::<AppState>().engine.begin_job();
    run_in_background(move || {
        let state = app.state::<AppState>();
        let settings = lock(&state.settings).clone();
        let options = settings.engine_options(state.hardware);
        let evaluate =
            |line| analysis::evaluate(&state.engine, line, settings.quality.nodes(), options, &cancel);
        let (value_before, value_after) = (evaluate(&before)?, evaluate(&after)?);

        let last = |line: &analysis::Line| line.positions().pop().expect("há sempre a posição inicial");
        let (position_before, position_after) = (last(&before), last(&after));
        let first_move = |position, value| {
            let view = analysis::evaluation_view(position, value);
            view.lines.into_iter().next().and_then(|line| line.moves.into_iter().next())
        };
        let best = first_move(&position_before, &value_before);
        let loss = if best.as_ref().is_some_and(|best| best.uci == played) {
            0.0
        } else {
            analysis::loss(value_before.score, value_after.score, position_before.turn())
        };
        let verdict = Verdict::from_loss(loss);
        Ok(Judgement {
            verdict,
            redo: Verdict::must_redo(loss),
            reply: first_move(&position_after, &value_after),
            better: best.filter(|_| verdict != Verdict::Good),
            evaluation: analysis::evaluation_view(&position_after, &value_after),
        })
    })
    .await
}
