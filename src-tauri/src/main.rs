// Sem isto, a versão instalada abriria uma janela de console junto com o app.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    gm72_lib::run();
}
