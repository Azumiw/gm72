//! Conversa com o Stockfish, que roda como um programa separado.
//!
//! - `process`: abre, vigia e encerra o programa;
//! - `uci`: entende as linhas que ele escreve;
//! - este arquivo: mantém um único processo, o reabre se ele falhar e o
//!   encerra quando fica sem uso.

mod process;
mod uci;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::time::{Duration, Instant};

use shakmaty::Color;

use crate::analysis::PositionEvaluation;
use process::EngineProcess;

/// Quantos lances sugerir por posição na análise.
const SUGGESTIONS: u32 = 3;
/// Mais do que o maior número de lances possíveis numa posição.
const EVERY_MOVE: u32 = 256;
/// Avaliações guardadas na sessão. Cada uma ocupa cerca de 1 KB.
const CACHE_LIMIT: usize = 20_000;
/// Parado, o Stockfish ainda ocupa centenas de MB. Depois deste tempo sem uso ele
/// é encerrado; abrir de novo leva menos de meio segundo.
const IDLE_LIMIT: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EngineOptions {
    pub threads: u32,
    pub hash_mb: u32,
}

/// O que analisar. O limite é por nós, então PCs lentos levam mais tempo,
/// mas chegam a uma qualidade parecida.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SearchRequest {
    pub start_fen: String,
    pub moves: Vec<String>,
    pub turn: Color,
    pub nodes: u64,
}

/// Como o motor deve procurar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Mode {
    lines: u32,
    /// Força limitada, na escala do Stockfish. `None` é a força total.
    elo: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineError {
    /// O executável não está na pasta do app.
    Missing,
    CouldNotStart,
    Died,
    NotResponding,
    Cancelled,
}

/// Avisa uma análise em andamento que o resultado não interessa mais.
#[derive(Debug, Clone, Default)]
pub struct CancelToken(Arc<AtomicBool>);

impl CancelToken {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Relaxed);
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

/// O lugar do único processo do motor.
#[derive(Default)]
struct Slot {
    process: Option<EngineProcess>,
    last_used: Option<Instant>,
    /// Se já há uma thread esperando para encerrar o motor sem uso.
    watched: bool,
}

pub struct Engine {
    executable: PathBuf,
    idle_limit: Duration,
    process: Arc<Mutex<Slot>>,
    current_job: Mutex<CancelToken>,
    cache: Mutex<HashMap<SearchRequest, PositionEvaluation>>,
}

/// Um pânico em outra thread não deve inutilizar o motor até reiniciar o app.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Engine {
    pub fn new(executable: PathBuf) -> Self {
        Self {
            executable,
            idle_limit: IDLE_LIMIT,
            process: Arc::default(),
            current_job: Mutex::default(),
            cache: Mutex::default(),
        }
    }

    /// Começa um trabalho novo, cancelando o anterior: só o último pedido importa.
    pub fn begin_job(&self) -> CancelToken {
        let mut current = lock(&self.current_job);
        current.cancel();
        *current = CancelToken::default();
        current.clone()
    }

    pub fn cancel_current_job(&self) {
        lock(&self.current_job).cancel();
    }

    /// Avalia uma posição.
    pub fn evaluate(
        &self,
        request: &SearchRequest,
        options: EngineOptions,
        cancel: &CancelToken,
    ) -> Result<PositionEvaluation, EngineError> {
        if !cancel.is_cancelled()
            && let Some(known) = lock(&self.cache).get(request)
        {
            return Ok(known.clone());
        }
        let result = self.run(options, cancel, |process| process.evaluate(request, SUGGESTIONS, cancel));
        if let Ok(evaluation) = &result {
            let mut cache = lock(&self.cache);
            if cache.len() >= CACHE_LIMIT {
                cache.clear();
            }
            cache.insert(request.clone(), evaluation.clone());
        }
        result
    }

    /// Compara todos os lances possíveis. Não fica guardado: ocuparia muita memória.
    pub fn evaluate_every_move(
        &self,
        request: &SearchRequest,
        options: EngineOptions,
        cancel: &CancelToken,
    ) -> Result<PositionEvaluation, EngineError> {
        self.run(options, cancel, |process| process.evaluate(request, EVERY_MOVE, cancel))
    }

    /// O lance do Stockfish com a força limitada, de 1320 a 3190. Varia a cada pedido.
    pub fn play(
        &self,
        request: &SearchRequest,
        elo: u32,
        options: EngineOptions,
        cancel: &CancelToken,
    ) -> Result<String, EngineError> {
        self.run(options, cancel, |process| process.play(request, elo, cancel))
    }

    /// Faz um pedido ao motor. Se ele falhar, abre outro e tenta mais uma vez.
    fn run<T>(
        &self,
        options: EngineOptions,
        cancel: &CancelToken,
        action: impl Fn(&mut EngineProcess) -> Result<T, EngineError>,
    ) -> Result<T, EngineError> {
        if cancel.is_cancelled() {
            return Err(EngineError::Cancelled);
        }
        let mut slot = lock(&self.process);
        let mut result = self.run_once(&mut slot, options, &action);
        if matches!(result, Err(EngineError::Died | EngineError::NotResponding)) {
            result = self.run_once(&mut slot, options, &action);
        }
        slot.last_used = Some(Instant::now());
        if slot.process.is_some() && !slot.watched {
            slot.watched = true;
            let (process, limit) = (Arc::downgrade(&self.process), self.idle_limit);
            std::thread::spawn(move || stop_when_idle(&process, limit));
        }
        result
    }

    fn run_once<T>(
        &self,
        slot: &mut Slot,
        options: EngineOptions,
        action: impl Fn(&mut EngineProcess) -> Result<T, EngineError>,
    ) -> Result<T, EngineError> {
        let mut process = match slot.process.take() {
            Some(process) => process,
            None => EngineProcess::start(&self.executable)?,
        };
        let result = process.configure(options).and_then(|()| action(&mut process));
        // Depois de uma falha o processo é descartado (e encerrado) aqui.
        if matches!(result, Ok(_) | Err(EngineError::Cancelled)) {
            slot.process = Some(process);
        }
        result
    }

    /// Encerra o motor. Chamado ao fechar o app.
    pub fn shut_down(&self) {
        self.cancel_current_job();
        lock(&self.process).process.take();
    }
}

/// Espera o motor ficar `limit` sem uso e o encerra. Durante uma busca o cadeado
/// está ocupado, então ela nunca é interrompida. A referência é fraca para esta
/// espera não manter o motor aberto depois que o `Engine` deixa de existir.
fn stop_when_idle(slot: &Weak<Mutex<Slot>>, limit: Duration) {
    let mut wait = limit;
    loop {
        std::thread::sleep(wait);
        let Some(slot) = slot.upgrade() else { return };
        let mut slot = lock(&slot);
        let idle = slot.last_used.map_or(limit, |last_used| last_used.elapsed());
        if slot.process.is_none() || idle >= limit {
            slot.process = None;
            slot.watched = false;
            return;
        }
        wait = limit - idle;
    }
}

/// Procura o Stockfish ao lado do executável do app, onde o instalador o coloca.
pub fn find_executable() -> PathBuf {
    let name = format!("stockfish{}", std::env::consts::EXE_SUFFIX);
    let current = std::env::current_exe().unwrap_or_default();
    let beside_app = current.parent().unwrap_or(Path::new("")).join(&name);
    if cfg!(debug_assertions) && !beside_app.exists() {
        // Os testes rodam em subpastas de target/debug: procura nas pastas acima.
        let above = current.ancestors().map(|folder| folder.join(&name)).find(|path| path.exists());
        return above.unwrap_or(beside_app);
    }
    beside_app
}

#[cfg(test)]
mod tests {
    use shakmaty::fen::Fen;
    use shakmaty::{CastlingMode, Chess, Position};

    use super::*;
    use crate::analysis::Score;

    const OPTIONS: EngineOptions = EngineOptions { threads: 2, hash_mb: 16 };
    const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

    fn engine() -> Engine {
        let executable = find_executable();
        assert!(executable.exists(), "Stockfish ausente: rode \"npm run stockfish\"");
        Engine::new(executable)
    }

    fn request(fen: &str, nodes: u64) -> SearchRequest {
        let position: Chess = fen.parse::<Fen>().unwrap().into_position(CastlingMode::Standard).unwrap();
        SearchRequest { start_fen: fen.into(), moves: vec![], turn: position.turn(), nodes }
    }

    fn process_id(engine: &Engine) -> u32 {
        lock(&engine.process).process.as_ref().unwrap().id()
    }

    fn is_running(id: u32) -> bool {
        let mut system = sysinfo::System::new().unwrap();
        let pid = sysinfo::Pid::from_u32(id);
        system.refresh_processes(sysinfo::ProcessesToUpdate::Some(&[pid]), true);
        system.process(pid).is_some()
    }

    #[test]
    fn returns_three_lines() {
        let engine = engine();
        let result = engine.evaluate(&request(START, 100_000), OPTIONS, &CancelToken::default()).unwrap();
        assert_eq!(result.lines.len(), 3);
        assert_eq!(result.score, result.lines[0].score);
        assert!(result.depth > 5);
        assert!(matches!(result.score, Score::Cp(cp) if cp.abs() < 100));
    }

    /// O jogador limitado e a análise usam o mesmo processo: um não pode afetar o outro.
    #[test]
    fn a_weak_player_does_not_weaken_the_analysis() {
        let engine = engine();
        let token = CancelToken::default();
        let start = request(START, 20_000);
        let legal = |uci: &str| {
            let moves = Chess::default().legal_moves();
            moves.iter().any(|m| m.to_uci(CastlingMode::Standard).to_string() == uci)
        };
        assert!(legal(&engine.play(&start, 1320, OPTIONS, &token).unwrap()));
        assert_eq!(engine.evaluate_every_move(&start, OPTIONS, &token).unwrap().lines.len(), 20);
        let mate = "6k1/5ppp/8/8/8/8/8/R3K3 w - - 0 1";
        let result = engine.evaluate(&request(mate, 50_000), OPTIONS, &token).unwrap();
        assert_eq!((result.score, result.lines.len()), (Score::Mate(1), 3));
    }

    #[test]
    fn scores_are_from_whites_side() {
        let engine = engine();
        let token = CancelToken::default();
        // Pretas jogam e têm uma dama a mais: a avaliação precisa ser negativa.
        let black_up = "3qk3/8/8/8/8/8/4P3/4K3 b - - 0 1";
        let result = engine.evaluate(&request(black_up, 50_000), OPTIONS, &token).unwrap();
        assert!(
            matches!(result.score, Score::Cp(cp) if cp < -300)
                || matches!(result.score, Score::Mate(m) if m < 0)
        );
        // Brancas dão mate em 1.
        let mate = "6k1/5ppp/8/8/8/8/8/R3K3 w - - 0 1";
        let result = engine.evaluate(&request(mate, 50_000), OPTIONS, &token).unwrap();
        assert_eq!(result.score, Score::Mate(1));
        assert_eq!(result.lines[0].moves[0], "a1a8");
    }

    #[test]
    fn cancelling_is_fast_and_keeps_the_engine_usable() {
        let engine = Arc::new(engine());
        let token = CancelToken::default();
        let search = {
            let (engine, token) = (engine.clone(), token.clone());
            std::thread::spawn(move || engine.evaluate(&request(START, 50_000_000_000), OPTIONS, &token))
        };
        std::thread::sleep(Duration::from_secs(2));
        let started = Instant::now();
        token.cancel();
        assert_eq!(search.join().unwrap(), Err(EngineError::Cancelled));
        assert!(started.elapsed() < Duration::from_secs(2));
        let id = process_id(&engine);

        // A resposta seguinte não pode vir misturada com a da busca cancelada.
        let mate = "6k1/5ppp/8/8/8/8/8/R3K3 w - - 0 1";
        let result = engine.evaluate(&request(mate, 50_000), OPTIONS, &CancelToken::default()).unwrap();
        assert_eq!(result.score, Score::Mate(1));
        assert_eq!(process_id(&engine), id, "o processo deve ser reaproveitado");

        engine.shut_down();
        assert!(!is_running(id), "o Stockfish continuou aberto");
    }

    #[test]
    fn restarts_after_the_engine_dies() {
        let engine = engine();
        let token = CancelToken::default();
        engine.evaluate(&request(START, 10_000), OPTIONS, &token).unwrap();
        let first = process_id(&engine);
        lock(&engine.process).process.as_mut().unwrap().kill_for_test();
        engine.evaluate(&request(START, 20_000), OPTIONS, &token).unwrap();
        assert_ne!(process_id(&engine), first);
    }

    #[test]
    fn stops_the_engine_when_idle_and_starts_it_again() {
        let mut engine = engine();
        engine.idle_limit = Duration::from_secs(1);
        let token = CancelToken::default();

        // Uma busca mais longa que o limite não pode ser interrompida no meio.
        let started = Instant::now();
        engine.evaluate(&request(START, 3_000_000), OPTIONS, &token).unwrap();
        assert!(started.elapsed() > engine.idle_limit, "a busca foi curta demais para este teste");
        let first = process_id(&engine);

        // Usar o motor adia o desligamento.
        for nodes in 1..=4 {
            std::thread::sleep(Duration::from_millis(500));
            engine.evaluate(&request(START, 1_000 * nodes), OPTIONS, &token).unwrap();
        }
        assert_eq!(process_id(&engine), first, "o motor foi desligado durante o uso");

        std::thread::sleep(Duration::from_millis(2_500));
        assert!(!is_running(first), "o Stockfish continuou aberto sem uso");

        // O próximo pedido abre outro, que também é desligado.
        engine.evaluate(&request(START, 20_000), OPTIONS, &token).unwrap();
        let second = process_id(&engine);
        std::thread::sleep(Duration::from_millis(2_500));
        assert!(!is_running(second), "o segundo Stockfish continuou aberto sem uso");
    }

    #[test]
    fn missing_or_wrong_executable_is_an_error() {
        let token = CancelToken::default();
        let missing = Engine::new("nao-existe.exe".into());
        assert_eq!(missing.evaluate(&request(START, 1), OPTIONS, &token), Err(EngineError::Missing));
        let not_a_program = Engine::new(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml").into());
        assert_eq!(
            not_a_program.evaluate(&request(START, 1), OPTIONS, &token),
            Err(EngineError::CouldNotStart)
        );
    }

    #[test]
    fn a_new_job_cancels_the_previous_one() {
        let engine = Engine::new("nao-importa".into());
        let first = engine.begin_job();
        let second = engine.begin_job();
        assert!(first.is_cancelled());
        assert!(!second.is_cancelled());
    }
}
