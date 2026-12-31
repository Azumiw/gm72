//! Comandos da partida contra o Stockfish.

use serde::Serialize;
use tauri::{AppHandle, Manager};

use super::{AppState, CommandResult, read_line, run_in_background};
use crate::analysis::{self, MoveView, PositionView};
use crate::openings::Side;
use crate::play::{self, Clock, End, Material, Strength};

/// A partida como está no tabuleiro.
#[derive(Serialize)]
pub struct PlayView {
    moves: Vec<MoveView>,
    position: PositionView,
    material: Material,
    end: Option<End>,
}

#[tauri::command(async)]
pub fn play_position(moves: Vec<String>) -> CommandResult<PlayView> {
    let line = read_line(None, &moves)?;
    let mut position = line.start.clone();
    let moves: Vec<_> =
        line.moves.iter().map(|&played| analysis::describe_and_play(&mut position, played)).collect();
    Ok(PlayView {
        material: play::material_of(&position, &moves),
        moves,
        position: analysis::position_view(&position, None),
        end: play::end_of(&line),
    })
}

/// O lance do adversário, em UCI. Um pedido novo cancela o anterior.
#[tauri::command]
pub async fn opponent_move(app: AppHandle, moves: Vec<String>, strength: Strength) -> CommandResult<String> {
    let line = read_line(None, &moves)?;
    let cancel = app.state::<AppState>().opponent.begin_job();
    run_in_background(move || {
        Ok(play::choose_move(&app.state::<AppState>().opponent, &line, strength, &cancel)?)
    })
    .await
}

/// Quanto o adversário pensa antes do próximo lance, em milissegundos. `left` é o que ele tem.
#[tauri::command(async)]
pub fn think_time(moves: Vec<String>, left: u32, clock: Clock) -> CommandResult<u32> {
    Ok(play::think_time(&read_line(None, &moves)?, left, clock))
}

/// O fim da partida quando o tempo de `loser` acaba.
#[tauri::command(async)]
pub fn out_of_time(moves: Vec<String>, loser: Side) -> CommandResult<End> {
    Ok(play::out_of_time(&read_line(None, &moves)?, loser))
}

/// A partida terminada em PGN, para abrir na análise.
#[tauri::command(async)]
pub fn game_pgn(
    moves: Vec<String>,
    end: End,
    clock: Option<Clock>,
    white: String,
    black: String,
    date: String,
) -> CommandResult<String> {
    Ok(play::to_pgn(&read_line(None, &moves)?, end, clock, &white, &black, &date))
}
