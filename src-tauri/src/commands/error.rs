//! Erros no formato da interface: um código, que vira texto traduzido, e dados.

use serde::Serialize;
use serde_json::{Value, json};

use crate::database::DatabaseError;
use crate::engine::EngineError;
use crate::history::HistoryError;
use crate::pgn::PgnError;

/// Exemplo: `{ "code": "illegal_move", "number": 3, "black": false, "text": "Bb6" }`.
#[derive(Debug, Clone, Serialize)]
#[serde(transparent)]
pub struct CommandError(Value);

impl CommandError {
    pub fn new(code: &str) -> Self {
        Self(json!({ "code": code }))
    }

    /// `detail` é a mensagem técnica do sistema, útil para pedir ajuda.
    pub fn with_detail(code: &str, detail: impl ToString) -> Self {
        Self(json!({ "code": code, "detail": detail.to_string() }))
    }
}

impl From<PgnError> for CommandError {
    fn from(error: PgnError) -> Self {
        serde_json::to_value(error).map_or_else(|_| Self::new("unexpected"), Self)
    }
}

impl From<EngineError> for CommandError {
    fn from(error: EngineError) -> Self {
        Self::new(match error {
            EngineError::Missing => "engine_missing",
            EngineError::CouldNotStart => "engine_could_not_start",
            EngineError::Died => "engine_died",
            EngineError::NotResponding => "engine_not_responding",
            EngineError::Cancelled => "cancelled",
        })
    }
}

/// O histórico tem o próprio erro; este é o do progresso nas aberturas.
impl From<DatabaseError> for CommandError {
    fn from(error: DatabaseError) -> Self {
        match error {
            DatabaseError::NewerVersion => Self::new("progress_newer_version"),
            DatabaseError::Failed(detail) => Self::with_detail("progress_failed", detail),
        }
    }
}

impl From<HistoryError> for CommandError {
    fn from(error: HistoryError) -> Self {
        match error {
            HistoryError::NewerVersion => Self::new("history_newer_version"),
            HistoryError::NotFound => Self::new("history_not_found"),
            HistoryError::Database(detail) => Self::with_detail("history_failed", detail),
        }
    }
}
