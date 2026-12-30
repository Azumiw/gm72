//! O processo do Stockfish: abrir, configurar, pesquisar e encerrar.

use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::{Duration, Instant};

use super::uci::SearchCollector;
use super::{CancelToken, EngineError, EngineOptions, Mode, SearchRequest};
use crate::analysis::PositionEvaluation;

/// A primeira abertura pode ser lenta: o antivírus examina os 100 MB do arquivo.
const START_TIMEOUT: Duration = Duration::from_secs(60);
const REPLY_TIMEOUT: Duration = Duration::from_secs(20);
/// De quanto em quanto tempo verificar se a análise foi cancelada.
const POLL_INTERVAL: Duration = Duration::from_millis(30);

pub struct EngineProcess {
    child: Child,
    stdin: ChildStdin,
    /// Linhas lidas por uma thread própria, para poder esperar com tempo limite.
    lines: Receiver<String>,
    configured: Option<EngineOptions>,
    mode: Option<Mode>,
    #[cfg(windows)]
    _job: Option<windows_job::KillOnCloseJob>,
}

impl EngineProcess {
    pub fn start(executable: &Path) -> Result<Self, EngineError> {
        if !executable.exists() {
            return Err(EngineError::Missing);
        }
        let mut command = Command::new(executable);
        command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            use windows_sys::Win32::System::Threading::{BELOW_NORMAL_PRIORITY_CLASS, CREATE_NO_WINDOW};
            // Prioridade menor para o PC continuar fluido durante a análise.
            command.creation_flags(CREATE_NO_WINDOW | BELOW_NORMAL_PRIORITY_CLASS);
        }
        let mut child = command.spawn().map_err(|_| EngineError::CouldNotStart)?;
        #[cfg(windows)]
        let job = windows_job::KillOnCloseJob::containing(&child);

        let stdin = child.stdin.take().expect("stdin foi pedido acima");
        let stdout = child.stdout.take().expect("stdout foi pedido acima");
        let (sender, lines) = channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                if sender.send(line).is_err() {
                    break;
                }
            }
        });

        let mut process = Self {
            child,
            stdin,
            lines,
            configured: None,
            mode: None,
            #[cfg(windows)]
            _job: job,
        };
        process.send("uci")?;
        process.wait_for("uciok", START_TIMEOUT).map_err(|_| EngineError::CouldNotStart)?;
        Ok(process)
    }

    /// Envia threads e memória só quando mudam, porque isso limpa o que o motor lembra.
    pub fn configure(&mut self, options: EngineOptions) -> Result<(), EngineError> {
        if self.configured == Some(options) {
            return Ok(());
        }
        self.send(&format!("setoption name Threads value {}", options.threads))?;
        self.send(&format!("setoption name Hash value {}", options.hash_mb))?;
        self.synchronize()?;
        self.configured = Some(options);
        Ok(())
    }

    /// Quantos lances comparar e com que força. Também só é enviado quando muda.
    fn set_mode(&mut self, mode: Mode) -> Result<(), EngineError> {
        if self.mode == Some(mode) {
            return Ok(());
        }
        self.send(&format!("setoption name MultiPV value {}", mode.lines))?;
        self.send(&format!("setoption name UCI_LimitStrength value {}", mode.elo.is_some()))?;
        if let Some(elo) = mode.elo {
            self.send(&format!("setoption name UCI_Elo value {elo}"))?;
        }
        self.mode = Some(mode);
        Ok(())
    }

    /// Avalia a posição, comparando os `lines` melhores lances.
    pub fn evaluate(
        &mut self,
        request: &SearchRequest,
        lines: u32,
        cancel: &CancelToken,
    ) -> Result<PositionEvaluation, EngineError> {
        self.set_mode(Mode { lines, elo: None })?;
        let (found, _) = self.search(request, cancel)?;
        found.finish(request.turn).ok_or(EngineError::NotResponding)
    }

    /// O lance que o Stockfish joga com a força limitada, em UCI.
    pub fn play(
        &mut self,
        request: &SearchRequest,
        elo: u32,
        cancel: &CancelToken,
    ) -> Result<String, EngineError> {
        self.set_mode(Mode { lines: 1, elo: Some(elo) })?;
        self.search(request, cancel).map(|(_, chosen)| chosen)
    }

    /// Devolve tudo que o motor informou e o lance que ele escolheu.
    fn search(
        &mut self,
        request: &SearchRequest,
        cancel: &CancelToken,
    ) -> Result<(SearchCollector, String), EngineError> {
        let mut position = format!("position fen {}", request.start_fen);
        if !request.moves.is_empty() {
            position.push_str(" moves ");
            position.push_str(&request.moves.join(" "));
        }
        self.send(&position)?;
        self.send(&format!("go nodes {}", request.nodes))?;

        let mut collector = SearchCollector::default();
        let mut last_sign_of_life = Instant::now();
        let mut asked_if_alive = false;
        loop {
            match self.lines.recv_timeout(POLL_INTERVAL) {
                Ok(line) => {
                    last_sign_of_life = Instant::now();
                    asked_if_alive = false;
                    if let Some(chosen) = line.strip_prefix("bestmove ") {
                        let chosen = chosen.split_whitespace().next().unwrap_or_default();
                        return Ok((collector, chosen.to_owned()));
                    }
                    collector.read(&line);
                }
                Err(RecvTimeoutError::Disconnected) => return Err(EngineError::Died),
                Err(RecvTimeoutError::Timeout) => {}
            }
            if cancel.is_cancelled() {
                self.send("stop")?;
                // Consome o "bestmove" da busca cancelada para ele não ser
                // confundido com a resposta do próximo pedido.
                self.wait_for("bestmove", REPLY_TIMEOUT)?;
                return Err(EngineError::Cancelled);
            }
            // Silêncio pode ser só uma posição difícil num PC lento. O UCI
            // obriga o motor a responder "isready" mesmo enquanto pensa.
            if last_sign_of_life.elapsed() > REPLY_TIMEOUT {
                if asked_if_alive {
                    return Err(EngineError::NotResponding);
                }
                self.send("isready")?;
                asked_if_alive = true;
                last_sign_of_life = Instant::now();
            }
        }
    }

    fn synchronize(&mut self) -> Result<(), EngineError> {
        self.send("isready")?;
        self.wait_for("readyok", START_TIMEOUT)
    }

    fn send(&mut self, command: &str) -> Result<(), EngineError> {
        writeln!(self.stdin, "{command}").and_then(|()| self.stdin.flush()).map_err(|_| EngineError::Died)
    }

    fn wait_for(&mut self, prefix: &str, timeout: Duration) -> Result<(), EngineError> {
        let deadline = Instant::now() + timeout;
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            match self.lines.recv_timeout(remaining) {
                Ok(line) if line.starts_with(prefix) => return Ok(()),
                Ok(_) => {}
                Err(RecvTimeoutError::Timeout) => return Err(EngineError::NotResponding),
                Err(RecvTimeoutError::Disconnected) => return Err(EngineError::Died),
            }
        }
    }

    #[cfg(test)]
    pub fn id(&self) -> u32 {
        self.child.id()
    }

    #[cfg(test)]
    pub fn kill_for_test(&mut self) {
        self.child.kill().unwrap();
        self.child.wait().unwrap();
    }
}

impl Drop for EngineProcess {
    fn drop(&mut self) {
        // O motor não tem nada para salvar, então encerrar direto é seguro e imediato.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// O `Drop` acima não roda se o gm72 for encerrado à força. Um "job" do Windows
/// cobre esse caso: quando o gm72 some, o sistema encerra o Stockfish junto.
#[cfg(windows)]
mod windows_job {
    use std::mem::size_of;
    use std::os::windows::io::AsRawHandle;
    use std::process::Child;
    use std::ptr::null;

    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation, SetInformationJobObject,
    };

    pub struct KillOnCloseJob(HANDLE);

    // SAFETY: o identificador é só um número válido em qualquer thread do processo.
    unsafe impl Send for KillOnCloseJob {}

    impl KillOnCloseJob {
        /// Devolve `None` se o Windows recusar; o motor funciona mesmo assim.
        pub fn containing(child: &Child) -> Option<Self> {
            // SAFETY: os ponteiros apontam para valores vivos durante as chamadas,
            // o tamanho informado é o do próprio tipo e o job é fechado no Drop.
            unsafe {
                let handle = CreateJobObjectW(null(), null());
                if handle.is_null() {
                    return None;
                }
                let job = Self(handle);
                let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
                limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
                let configured = SetInformationJobObject(
                    handle,
                    JobObjectExtendedLimitInformation,
                    (&raw const limits).cast(),
                    size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                );
                let assigned = AssignProcessToJobObject(handle, child.as_raw_handle());
                (configured != 0 && assigned != 0).then_some(job)
            }
        }
    }

    impl Drop for KillOnCloseJob {
        fn drop(&mut self) {
            // SAFETY: o identificador foi criado em `containing` e só é fechado aqui.
            unsafe { CloseHandle(self.0) };
        }
    }
}
