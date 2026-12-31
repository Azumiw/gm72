//! Partidas analisadas, guardadas num banco SQLite na pasta de dados do app.
//!
//! São salvas as avaliações do motor, e não as classificações prontas: assim uma
//! mudança futura nos critérios vale também para as partidas antigas.

use std::path::Path;

use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;

use crate::analysis::{Line, PositionEvaluation, fen_of, game_accuracies};
use crate::database::{self, DatabaseError};
use crate::pgn::{self, Game};
use crate::player::Players;
use crate::settings::Quality;

/// Para mudar o esquema, acrescente um item; nunca altere os que já existem.
const MIGRATIONS: &[&str] = &["
    CREATE TABLE games (
        id             INTEGER PRIMARY KEY,
        game_key       TEXT NOT NULL UNIQUE,
        white          TEXT NOT NULL,
        black          TEXT NOT NULL,
        players_search TEXT NOT NULL,
        event          TEXT NOT NULL,
        date           TEXT NOT NULL,
        result         TEXT NOT NULL,
        white_accuracy REAL,
        black_accuracy REAL,
        quality        TEXT NOT NULL,
        analyzed_at    INTEGER NOT NULL,
        pgn            TEXT NOT NULL,
        evaluations    TEXT NOT NULL
    );
    CREATE INDEX games_by_date ON games (analyzed_at DESC, id DESC);
"];

#[derive(Debug)]
pub enum HistoryError {
    /// O banco foi criado por uma versão mais nova do gm72.
    NewerVersion,
    NotFound,
    Database(String),
}

impl From<DatabaseError> for HistoryError {
    fn from(error: DatabaseError) -> Self {
        match error {
            DatabaseError::NewerVersion => Self::NewerVersion,
            DatabaseError::Failed(detail) => Self::Database(detail),
        }
    }
}

impl From<rusqlite::Error> for HistoryError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Database(error.to_string())
    }
}

impl From<serde_json::Error> for HistoryError {
    fn from(error: serde_json::Error) -> Self {
        Self::Database(error.to_string())
    }
}

/// Uma linha da tela de histórico.
#[derive(Debug, Clone, Serialize)]
pub struct HistoryEntry {
    pub id: i64,
    pub white: String,
    pub black: String,
    pub event: String,
    pub date: String,
    pub result: String,
    pub white_accuracy: Option<f64>,
    pub black_accuracy: Option<f64>,
    pub quality: Quality,
    /// Segundos desde 1970, em UTC.
    pub analyzed_at: i64,
}

#[derive(Debug, Clone)]
pub struct SavedGame {
    pub id: i64,
    pub pgn: String,
    pub quality: Quality,
    pub evaluations: Vec<PositionEvaluation>,
}

pub struct History {
    connection: Connection,
}

impl History {
    pub fn open(path: &Path) -> Result<Self, HistoryError> {
        Self::prepare(Connection::open(path)?)
    }

    fn prepare(connection: Connection) -> Result<Self, HistoryError> {
        Ok(Self { connection: database::prepare(connection, MIGRATIONS)? })
    }

    /// Salva a análise. Se a partida já existir, a análise nova substitui a antiga.
    pub fn save(
        &self,
        game: &Game,
        quality: Quality,
        evaluations: &[PositionEvaluation],
        analyzed_at: i64,
    ) -> Result<i64, HistoryError> {
        let (accuracy, _) = game_accuracies(game, evaluations);
        let id = self.connection.query_row(
            "INSERT INTO games (game_key, white, black, players_search, event, date, result,
                                white_accuracy, black_accuracy, quality, analyzed_at, pgn, evaluations)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)
             ON CONFLICT (game_key) DO UPDATE SET
                white_accuracy = excluded.white_accuracy, black_accuracy = excluded.black_accuracy,
                quality = excluded.quality, analyzed_at = excluded.analyzed_at,
                event = excluded.event, pgn = excluded.pgn, evaluations = excluded.evaluations
             RETURNING id",
            params![
                game_key(game),
                game.tags.white,
                game.tags.black,
                format!("{}\n{}", game.tags.white, game.tags.black).to_lowercase(),
                game.tags.event,
                game.tags.date,
                game.tags.result,
                accuracy.white,
                accuracy.black,
                serde_json::to_string(&quality)?,
                analyzed_at,
                game.pgn,
                serde_json::to_string(evaluations)?,
            ],
            |row| row.get(0),
        )?;
        Ok(id)
    }

    /// Da análise mais recente para a mais antiga. `player` vazio lista tudo.
    pub fn list(&self, player: &str) -> Result<Vec<HistoryEntry>, HistoryError> {
        // instr() em vez de LIKE: "%" e "_" digitados na busca são só texto. A
        // coluna já está em minúsculas porque o SQLite não converte acentos.
        let mut statement = self.connection.prepare(
            "SELECT id, white, black, event, date, result, white_accuracy, black_accuracy, quality, analyzed_at
             FROM games WHERE ?1 = '' OR instr(players_search, ?1) > 0
             ORDER BY analyzed_at DESC, id DESC",
        )?;
        let entries = statement.query_map([player.trim().to_lowercase()], |row| {
            Ok(HistoryEntry {
                id: row.get(0)?,
                white: row.get(1)?,
                black: row.get(2)?,
                event: row.get(3)?,
                date: row.get(4)?,
                result: row.get(5)?,
                white_accuracy: row.get(6)?,
                black_accuracy: row.get(7)?,
                quality: serde_json::from_str(&row.get::<_, String>(8)?).unwrap_or_default(),
                analyzed_at: row.get(9)?,
            })
        })?;
        Ok(entries.collect::<Result<_, _>>()?)
    }

    /// Todas as partidas, da jogada há menos tempo à mais antiga, sem as análises.
    pub fn by_date_played(&self) -> Result<Vec<(i64, Players)>, HistoryError> {
        let mut statement =
            self.connection.prepare("SELECT id, white, black, date, analyzed_at, pgn FROM games")?;
        let mut found = statement
            .query_map([], |row| {
                let pgn = row.get_ref(5)?.as_str()?;
                // No mesmo dia, vale a hora do jogo, se o PGN a tiver. Um "??" conta como o começo do período.
                let when = (
                    row.get::<_, String>(3)?.replace('?', "0"),
                    pgn::tag_in(pgn, "UTCTime").to_owned(),
                    row.get::<_, i64>(4)?,
                );
                let site = pgn::tag_in(pgn, "Site").to_owned();
                Ok((when, row.get(0)?, Players { white: row.get(1)?, black: row.get(2)?, site }))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        found.sort_by(|(one, ..), (other, ..)| other.cmp(one));
        Ok(found.into_iter().map(|(_, id, players)| (id, players)).collect())
    }

    /// Os jogadores de cada partida, com o site.
    pub fn players(&self) -> Result<Vec<Players>, HistoryError> {
        let mut statement = self.connection.prepare("SELECT white, black, pgn FROM games")?;
        let found = statement.query_map([], |row| {
            Ok(Players {
                white: row.get(0)?,
                black: row.get(1)?,
                site: pgn::tag_in(row.get_ref(2)?.as_str()?, "Site").to_owned(),
            })
        })?;
        Ok(found.collect::<Result<_, _>>()?)
    }

    pub fn find(&self, game: &Game) -> Result<Option<SavedGame>, HistoryError> {
        let id = self
            .connection
            .query_row("SELECT id FROM games WHERE game_key = ?1", [game_key(game)], |row| row.get(0))
            .optional()?;
        id.map(|id| self.get(id)).transpose()
    }

    pub fn get(&self, id: i64) -> Result<SavedGame, HistoryError> {
        let (pgn, quality, evaluations) = self
            .connection
            .query_row("SELECT pgn, quality, evaluations FROM games WHERE id = ?1", [id], |row| {
                Ok((row.get(0)?, row.get::<_, String>(1)?, row.get::<_, String>(2)?))
            })
            .optional()?
            .ok_or(HistoryError::NotFound)?;
        Ok(SavedGame {
            id,
            pgn,
            quality: serde_json::from_str(&quality).unwrap_or_default(),
            evaluations: serde_json::from_str(&evaluations)?,
        })
    }

    pub fn delete(&self, id: i64) -> Result<(), HistoryError> {
        self.connection.execute("DELETE FROM games WHERE id = ?1", [id])?;
        Ok(())
    }
}

/// Identifica uma partida: mesma posição inicial, lances, jogadores, data e resultado.
fn game_key(game: &Game) -> String {
    let line = Line { start: game.start.clone(), moves: game.moves.clone() };
    [
        fen_of(&game.start),
        line.uci_moves().join(" "),
        game.tags.white.to_lowercase(),
        game.tags.black.to_lowercase(),
        game.tags.date.clone(),
        game.tags.result.clone(),
    ]
    .join("|")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::{EngineLine, Score};
    use crate::pgn::parse_game;

    fn game(white: &str) -> Game {
        parse_game(&format!("[White \"{white}\"]\n[Black \"Outro\"]\n\n1. e4 e5 1-0")).unwrap()
    }

    fn evaluations(cp: i32) -> Vec<PositionEvaluation> {
        let line = EngineLine { score: Score::Cp(cp), moves: vec!["e2e4".into()] };
        vec![PositionEvaluation { score: Score::Cp(cp), depth: 9, lines: vec![line] }; 3]
    }

    fn memory() -> History {
        History::prepare(Connection::open_in_memory().unwrap()).unwrap()
    }

    #[test]
    fn saves_lists_and_deletes() {
        let history = memory();
        let old = history.save(&game("João"), Quality::Fast, &evaluations(10), 100).unwrap();
        let new = history.save(&game("Ana_100%"), Quality::Normal, &evaluations(20), 200).unwrap();
        let ids = |search: &str| history.list(search).unwrap().iter().map(|e| e.id).collect::<Vec<_>>();
        assert_eq!(ids(""), [new, old]);
        assert_eq!(ids(" JOÃO "), [old]);
        assert_eq!(ids("%"), [new]);
        assert_eq!(ids("outro"), [new, old]);
        assert_eq!(history.get(new).unwrap().evaluations, evaluations(20));
        history.delete(old).unwrap();
        assert_eq!(ids(""), [new]);
        assert!(matches!(history.get(old), Err(HistoryError::NotFound)));
    }

    #[test]
    fn lists_players_with_the_site() {
        let history = memory();
        let pgn = "[Site \"https://lichess.org/abc\"]\n[White \"Ana\"]\n[Black \"Bia\"]\n\n1. e4 e5 1-0";
        history.save(&parse_game(pgn).unwrap(), Quality::Fast, &evaluations(1), 1).unwrap();
        history.save(&game("Caio"), Quality::Fast, &evaluations(1), 2).unwrap();
        let sites: Vec<_> = history.players().unwrap().into_iter().map(|players| players.site).collect();
        assert_eq!(sites, ["https://lichess.org/abc", ""]);
    }

    #[test]
    fn orders_by_when_the_game_was_played() {
        let history = memory();
        let save = |name: &str, date: &str, time: &str, analyzed_at: i64| {
            let pgn = format!("[White \"{name}\"]\n[Date \"{date}\"]\n[UTCTime \"{time}\"]\n\n1. e4 e5 1-0");
            history.save(&parse_game(&pgn).unwrap(), Quality::Fast, &evaluations(1), analyzed_at).unwrap()
        };
        let old = save("a", "2026.01.05", "10:00:00", 9);
        let late = save("b", "2026.02.05", "21:00:00", 1);
        let early = save("c", "2026.02.05", "08:00:00", 5);
        let unknown = save("d", "", "", 99);
        let ids: Vec<_> = history.by_date_played().unwrap().into_iter().map(|(id, _)| id).collect();
        assert_eq!(ids, [late, early, old, unknown]);
    }

    #[test]
    fn same_game_is_not_duplicated() {
        let history = memory();
        let first = history.save(&game("Ana"), Quality::Fast, &evaluations(10), 100).unwrap();
        let again = history.save(&game("ana"), Quality::Deep, &evaluations(30), 300).unwrap();
        assert_eq!(first, again);
        assert_eq!(history.list("").unwrap().len(), 1);
        let saved = history.find(&game("Ana")).unwrap().unwrap();
        assert_eq!(saved.quality, Quality::Deep);
        assert_eq!(saved.evaluations, evaluations(30));
        assert!(history.find(&game("Bia")).unwrap().is_none());
    }

    #[test]
    fn data_survives_reopening_and_newer_databases_are_refused() {
        let path = std::env::temp_dir().join(format!("gm72-history-{}.db", std::process::id()));
        let _ = std::fs::remove_file(&path);
        History::open(&path).unwrap().save(&game("Ana"), Quality::Fast, &evaluations(1), 1).unwrap();
        let reopened = History::open(&path).unwrap();
        assert_eq!(reopened.list("").unwrap().len(), 1);
        reopened.connection.pragma_update(None, "user_version", 999).unwrap();
        drop(reopened);
        assert!(matches!(History::open(&path), Err(HistoryError::NewerVersion)));
        std::fs::remove_file(path).unwrap();
    }
}
