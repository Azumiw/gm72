//! Ponte entre a interface e o Rust: cada função `#[tauri::command]` pode ser
//! chamada pela tela. Aqui só se combinam os outros módulos.

mod error;
pub mod openings;
pub mod play;
pub mod progress;

use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use shakmaty::fen::Fen;
use shakmaty::uci::UciMove;
use shakmaty::{CastlingMode, Chess, Move, Position, Role, Square};
use tauri::ipc::Channel;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;

use crate::analysis::{self, EvaluationView, GameView, Line, MoveView, PositionView};
use crate::database::DatabaseError;
use crate::engine::{self, Engine};
use crate::history::{History, HistoryEntry, HistoryError, SavedGame};
use crate::mistakes::{self, Overview, RECENT_GAMES};
use crate::openings::Side;
use crate::pgn::{self, GameSummary, Tags};
use crate::player::{NickQuestion, Players, Site, most_repeated, side_against_the_app};
use crate::progress::Progress as OpeningProgress;
use crate::settings::{Hardware, Language, MIN_HASH_MB, Quality, Settings, language_for_locale};
use error::CommandError;

type CommandResult<T> = Result<T, CommandError>;

/// Arquivos maiores que isto não são partidas avulsas, são bases de dados.
const MAX_FILE_BYTES: u64 = 20 * 1024 * 1024;

/// O que o app mantém enquanto está aberto.
pub struct AppState {
    engine: Engine,
    /// O Stockfish das partidas, separado para jogar durante uma análise.
    opponent: Engine,
    hardware: Hardware,
    settings: Mutex<Settings>,
    settings_path: PathBuf,
    history: Mutex<Option<History>>,
    history_path: PathBuf,
    progress: Mutex<Option<OpeningProgress>>,
    progress_path: PathBuf,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl AppState {
    pub fn new(data_folder: PathBuf) -> Self {
        let settings_path = data_folder.join("settings.json");
        Self {
            engine: Engine::new(engine::find_executable()),
            opponent: Engine::new(engine::find_executable()),
            hardware: Hardware::detect(),
            settings: Mutex::new(Settings::load(&settings_path)),
            settings_path,
            history: Mutex::new(None),
            history_path: data_folder.join("history.db"),
            progress: Mutex::new(None),
            progress_path: data_folder.join("progress.db"),
        }
    }

    pub fn shut_down(&self) {
        self.engine.shut_down();
        self.opponent.shut_down();
    }

    /// Abre o banco só quando precisa. Se falhar, tenta de novo na próxima vez,
    /// e o resto do app continua funcionando.
    fn with_history<T>(&self, action: impl FnOnce(&History) -> Result<T, HistoryError>) -> CommandResult<T> {
        let mut slot = lock(&self.history);
        let history = match slot.take() {
            Some(history) => history,
            None => History::open(&self.history_path)?,
        };
        let result = action(&history);
        *slot = Some(history);
        Ok(result?)
    }

    /// Como `with_history`, para o banco do progresso nas aberturas.
    fn with_progress<T>(
        &self,
        action: impl FnOnce(&mut OpeningProgress) -> Result<T, DatabaseError>,
    ) -> CommandResult<T> {
        let mut slot = lock(&self.progress);
        let mut progress = match slot.take() {
            Some(progress) => progress,
            None => OpeningProgress::open(&self.progress_path)?,
        };
        let result = action(&mut progress);
        *slot = Some(progress);
        Ok(result?)
    }
}

// ---------- Configurações ----------

#[derive(Serialize)]
pub struct SettingsView {
    settings: Settings,
    hardware: Hardware,
    min_hash_mb: u32,
    /// Idioma usado quando a preferência é "automático".
    system_language: Language,
}

fn settings_view(state: &AppState) -> SettingsView {
    SettingsView {
        settings: lock(&state.settings).clone(),
        hardware: state.hardware,
        min_hash_mb: MIN_HASH_MB,
        system_language: language_for_locale(sys_locale::get_locale().as_deref()),
    }
}

#[tauri::command(async)]
pub fn get_settings(state: State<'_, AppState>) -> SettingsView {
    settings_view(&state)
}

#[tauri::command(async)]
pub fn save_settings(state: State<'_, AppState>, mut settings: Settings) -> CommandResult<SettingsView> {
    settings.player.tidy(&lock(&state.settings).player);
    settings
        .save(&state.settings_path)
        .map_err(|error| CommandError::with_detail("settings_not_saved", error))?;
    *lock(&state.settings) = settings;
    Ok(settings_view(&state))
}

// ---------- Nick ----------

fn players_of(tags: &Tags) -> Players {
    Players { white: tags.white.clone(), black: tags.black.clone(), site: tags.site.clone() }
}

/// O lado do usuário na partida, se o app souber quem ele é.
fn your_side(state: &AppState, tags: &Tags) -> Option<Side> {
    lock(&state.settings).player.side_in(&players_of(tags))
}

/// Se a tela deve perguntar quem é o usuário nesta partida do histórico.
#[tauri::command(async)]
pub fn nick_question(state: State<'_, AppState>, id: i64) -> CommandResult<Option<NickQuestion>> {
    let player = lock(&state.settings).player.clone();
    state.with_history(|history| {
        let Ok(game) = pgn::parse_game(&history.get(id)?.pgn) else { return Ok(None) };
        let current = players_of(&game.tags);
        Ok(player.question(&current, &history.players()?))
    })
}

#[derive(Serialize)]
pub struct RepeatedNicks {
    chesscom: Option<String>,
    lichess: Option<String>,
}

/// Os nicks que se repetem no histórico, para a janela da primeira vez.
#[tauri::command(async)]
pub fn repeated_nicks(state: State<'_, AppState>) -> CommandResult<RepeatedNicks> {
    let analyzed = state.with_history(|history| history.players())?;
    Ok(RepeatedNicks {
        chesscom: most_repeated(Site::Chesscom, &analyzed),
        lichess: most_repeated(Site::Lichess, &analyzed),
    })
}

// ---------- Importação ----------

#[tauri::command(async)]
pub fn import_text(text: String) -> CommandResult<Vec<GameSummary>> {
    Ok(pgn::summarize_games(&text)?)
}

/// Mostra a janela de abrir arquivo. Devolve `None` se o usuário desistir.
#[tauri::command(async)]
pub fn import_file(app: AppHandle, filter_name: String) -> CommandResult<Option<Vec<GameSummary>>> {
    let Some(chosen) = app.dialog().file().add_filter(filter_name, &["pgn", "txt"]).blocking_pick_file()
    else {
        return Ok(None);
    };
    let read = || -> std::io::Result<Option<Vec<u8>>> {
        let path = chosen.into_path().map_err(std::io::Error::other)?;
        if std::fs::metadata(&path)?.len() > MAX_FILE_BYTES {
            return Ok(None);
        }
        std::fs::read(path).map(Some)
    };
    let bytes = read()
        .map_err(|error| CommandError::with_detail("file_not_read", error))?
        .ok_or_else(|| CommandError::new("file_too_large"))?;
    import_text(decode_text(bytes)).map(Some)
}

/// PGN antigo costuma vir em Latin-1, em que cada byte é um caractere.
fn decode_text(bytes: Vec<u8>) -> String {
    String::from_utf8(bytes)
        .unwrap_or_else(|error| error.as_bytes().iter().map(|&byte| byte as char).collect())
}

// ---------- Análise da partida ----------

#[derive(Serialize)]
pub struct OpenedGame {
    game: GameView,
    history_id: Option<i64>,
    quality: Option<Quality>,
    /// O lado do usuário, se ele é um dos jogadores.
    you: Option<Side>,
    /// A análise deu certo, mas não pôde ser salva no histórico.
    warning: Option<CommandError>,
}

#[derive(Clone, Serialize)]
pub struct Progress {
    done: usize,
    total: usize,
}

fn opened_from_history(state: &AppState, saved: &SavedGame) -> CommandResult<OpenedGame> {
    let game = pgn::parse_game(&saved.pgn)?;
    Ok(OpenedGame {
        game: analysis::game_view(&game, &saved.evaluations),
        history_id: Some(saved.id),
        quality: Some(saved.quality),
        you: your_side(state, &game.tags),
        warning: None,
    })
}

/// Abre uma partida: com a análise, se já estiver no histórico, ou só os lances.
#[tauri::command(async)]
pub fn open_game(state: State<'_, AppState>, pgn: String) -> CommandResult<OpenedGame> {
    let game = pgn::parse_game(&pgn)?;
    match state.with_history(|history| history.find(&game)) {
        Ok(Some(saved)) => opened_from_history(&state, &saved),
        // Um problema no histórico não impede de ver e analisar a partida.
        Ok(None) | Err(_) => Ok(OpenedGame {
            game: analysis::game_view(&game, &[]),
            history_id: None,
            quality: None,
            you: your_side(&state, &game.tags),
            warning: None,
        }),
    }
}

/// Analisa a partida inteira e salva no histórico.
#[tauri::command]
pub async fn analyze_game(
    app: AppHandle,
    pgn: String,
    quality: Option<Quality>,
    on_progress: Channel<Progress>,
) -> CommandResult<OpenedGame> {
    run_in_background(move || {
        let state = app.state::<AppState>();
        let game = pgn::parse_game(&pgn)?;
        let settings = lock(&state.settings).clone();
        let quality = quality.unwrap_or(settings.quality);
        let line = Line { start: game.start.clone(), moves: game.moves.clone() };
        let cancel = state.engine.begin_job();
        let evaluations = analysis::evaluate_game(
            &state.engine,
            &line,
            quality.nodes(),
            settings.engine_options(state.hardware),
            &cancel,
            |done, total| {
                // Só falha se a janela já fechou; nesse caso não há quem avisar.
                let _ = on_progress.send(Progress { done, total });
            },
        )?;
        let saved = state.with_history(|history| history.save(&game, quality, &evaluations, now()));
        let (history_id, warning) = match saved {
            Ok(id) => (Some(id), None),
            Err(error) => (None, Some(error)),
        };
        Ok(OpenedGame {
            game: analysis::game_view(&game, &evaluations),
            history_id,
            quality: Some(quality),
            you: your_side(&state, &game.tags),
            warning,
        })
    })
    .await
}

#[tauri::command(async)]
pub fn cancel_analysis(state: State<'_, AppState>) {
    state.engine.cancel_current_job();
}

fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_secs() as i64)
}

/// O motor pode levar minutos: roda numa thread própria para não travar a janela.
async fn run_in_background<T: Send + 'static>(
    work: impl FnOnce() -> CommandResult<T> + Send + 'static,
) -> CommandResult<T> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .unwrap_or_else(|error| Err(CommandError::with_detail("unexpected", error)))
}

// ---------- Linha de teste ----------

/// Resultado de mover uma peça no tabuleiro.
#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TriedMove {
    Illegal,
    /// O peão chegou ao fim: a interface precisa perguntar por qual peça trocar.
    PromotionNeeded,
    Played {
        uci: String,
    },
}

/// Lances de teste e as posições correspondentes (uma a mais que os lances).
#[derive(Debug, Serialize)]
pub struct LineView {
    moves: Vec<MoveView>,
    positions: Vec<PositionView>,
}

/// Refaz no Rust a sequência que a interface está mostrando.
fn read_line(start_fen: Option<&str>, uci_moves: &[String]) -> CommandResult<Line> {
    let invalid = || CommandError::new("invalid_line");
    let start: Chess = match start_fen {
        None => Chess::default(),
        Some(fen) => fen
            .parse::<Fen>()
            .map_err(|_| invalid())?
            .into_position(CastlingMode::Standard)
            .map_err(|_| invalid())?,
    };
    let mut position = start.clone();
    let mut moves: Vec<Move> = Vec::with_capacity(uci_moves.len());
    for text in uci_moves {
        let uci: UciMove = text.parse().map_err(|_| invalid())?;
        let played = uci.to_move(&position).map_err(|_| invalid())?;
        position.play_unchecked(played);
        moves.push(played);
    }
    Ok(Line { start, moves })
}

#[tauri::command(async)]
pub fn try_move(
    start_fen: Option<String>,
    moves: Vec<String>,
    from: String,
    to: String,
    promotion: Option<char>,
) -> CommandResult<TriedMove> {
    let line = read_line(start_fen.as_deref(), &moves)?;
    let position = line.positions().pop().expect("há sempre a posição inicial");
    Ok(find_move(&position, &from, &to, promotion))
}

fn find_move(position: &Chess, from: &str, to: &str, promotion: Option<char>) -> TriedMove {
    let (Ok(from), Ok(to)) = (from.parse::<Square>(), to.parse::<Square>()) else {
        return TriedMove::Illegal;
    };
    let candidate = UciMove::Normal { from, to, promotion: promotion.and_then(Role::from_char) };
    if let Ok(played) = candidate.to_move(position) {
        return TriedMove::Played { uci: UciMove::from_move(played, CastlingMode::Standard).to_string() };
    }
    let with_queen = UciMove::Normal { from, to, promotion: Some(Role::Queen) };
    if promotion.is_none() && with_queen.to_move(position).is_ok() {
        TriedMove::PromotionNeeded
    } else {
        TriedMove::Illegal
    }
}

/// Descreve os lances de teste a partir da posição `base` da sequência.
#[tauri::command(async)]
pub fn describe_line(start_fen: Option<String>, moves: Vec<String>, base: usize) -> CommandResult<LineView> {
    let line = read_line(start_fen.as_deref(), &moves)?;
    let positions = line.positions();
    let base = base.min(line.moves.len());
    Ok(LineView {
        moves: line.moves[base..]
            .iter()
            .zip(&positions[base..])
            .map(|(&played, before)| analysis::describe_and_play(&mut before.clone(), played))
            .collect(),
        positions: positions[base..].iter().map(|position| analysis::position_view(position, None)).collect(),
    })
}

/// Avalia a posição de teste. Um pedido novo cancela o anterior.
#[tauri::command]
pub async fn evaluate_line(
    app: AppHandle,
    start_fen: Option<String>,
    moves: Vec<String>,
) -> CommandResult<EvaluationView> {
    let line = read_line(start_fen.as_deref(), &moves)?;
    // Registrado antes de ir para outra thread, para valer a ordem dos pedidos.
    let cancel = app.state::<AppState>().engine.begin_job();
    run_in_background(move || {
        let state = app.state::<AppState>();
        let settings = lock(&state.settings).clone();
        let options = settings.engine_options(state.hardware);
        let evaluation =
            analysis::evaluate(&state.engine, &line, settings.quality.nodes(), options, &cancel)?;
        let position = line.positions().pop().expect("há sempre a posição inicial");
        Ok(analysis::evaluation_view(&position, &evaluation))
    })
    .await
}

// ---------- Histórico ----------

#[tauri::command(async)]
pub fn list_history(state: State<'_, AppState>, player: String) -> CommandResult<Vec<HistoryEntry>> {
    state.with_history(|history| history.list(&player))
}

/// O que mais custou pontos ao usuário nas partidas mais recentes dele.
#[tauri::command(async)]
pub fn costly_mistakes(state: State<'_, AppState>) -> CommandResult<Overview> {
    let settings = lock(&state.settings).clone();
    let player = settings.player;
    if !player.has_nick() && !settings.count_app_games {
        return Ok(if player.never { Overview::Off } else { Overview::NeedsNick });
    }
    state.with_history(|history| {
        let games = history
            .by_date_played()?
            .into_iter()
            .filter(|(_, players)| settings.count_app_games || side_against_the_app(players).is_none())
            .filter_map(|(id, players)| Some((id, player.side_in(&players)?)))
            // Uma partida com dados estranhos é só ignorada, e a seguinte entra no lugar.
            .filter_map(|(id, side)| mistakes::in_game(&history.get(id).ok()?, side))
            .take(RECENT_GAMES)
            .collect();
        Ok(mistakes::overview(games))
    })
}

#[tauri::command(async)]
pub fn open_from_history(state: State<'_, AppState>, id: i64) -> CommandResult<OpenedGame> {
    let saved = state.with_history(|history| history.get(id))?;
    opened_from_history(&state, &saved)
}

#[tauri::command(async)]
pub fn delete_from_history(state: State<'_, AppState>, id: i64) -> CommandResult<()> {
    state.with_history(|history| history.delete(id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn promotion_asks_for_the_piece() {
        let line = read_line(Some("8/P6k/8/8/8/8/8/4K3 w - - 0 1"), &[]).unwrap();
        assert!(matches!(find_move(&line.start, "a7", "a8", None), TriedMove::PromotionNeeded));
        assert!(
            matches!(find_move(&line.start, "a7", "a8", Some('n')), TriedMove::Played { uci } if uci == "a7a8n")
        );
        assert!(matches!(find_move(&line.start, "a7", "a6", None), TriedMove::Illegal));
        assert!(matches!(find_move(&line.start, "e1", "e2", None), TriedMove::Played { .. }));
    }

    #[test]
    fn describes_only_the_test_moves() {
        let moves = ["e2e4", "e7e5", "g1f3"].map(String::from).to_vec();
        let view = describe_line(None, moves.clone(), 1).unwrap();
        assert_eq!(view.moves.iter().map(|m| m.san.as_str()).collect::<Vec<_>>(), ["e5", "Nf3"]);
        assert_eq!(view.positions.len(), 3);
        assert!(describe_line(None, vec!["e2e5".into()], 0).is_err());
    }

    #[test]
    fn old_files_in_latin1_are_readable() {
        assert_eq!(decode_text(b"Jo\xe3o".to_vec()), "João");
        assert_eq!(decode_text("João".as_bytes().to_vec()), "João");
    }
}
