//! gm72: analisador de partidas de xadrez.

mod analysis;
mod commands;
mod database;
mod engine;
mod history;
mod mistakes;
mod openings;
mod pgn;
mod play;
mod player;
mod progress;
mod settings;

use tauri::{Manager, RunEvent};

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let data_folder = app.path().app_data_dir()?;
            std::fs::create_dir_all(&data_folder)?;
            app.manage(commands::AppState::new(data_folder));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_settings,
            commands::save_settings,
            commands::nick_question,
            commands::repeated_nicks,
            commands::import_text,
            commands::import_file,
            commands::open_game,
            commands::analyze_game,
            commands::cancel_analysis,
            commands::try_move,
            commands::describe_line,
            commands::evaluate_line,
            commands::list_history,
            commands::costly_mistakes,
            commands::open_from_history,
            commands::delete_from_history,
            commands::openings::list_openings,
            commands::openings::open_lesson,
            commands::openings::study_position,
            commands::openings::training_reply,
            commands::openings::outside_reply,
            commands::openings::judge_move,
            commands::play::play_position,
            commands::play::opponent_move,
            commands::play::think_time,
            commands::play::out_of_time,
            commands::play::game_pgn,
            commands::progress::get_progress,
            commands::progress::get_warm_up,
            commands::progress::finish_lesson,
            commands::progress::save_training,
        ])
        .build(tauri::generate_context!())
        .expect("não foi possível iniciar o gm72")
        .run(|app, event| {
            if let RunEvent::Exit = event {
                app.state::<commands::AppState>().shut_down();
            }
        });
}
