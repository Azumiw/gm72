//! O que a pessoa já estudou nas aberturas: aulas vistas e treinos terminados.
//!
//! Fica num banco próprio, separado do histórico de partidas. É salva cada
//! resposta, e não só o total: assim dá para saber o que rever, e uma mudança
//! nas contas vale também para os treinos antigos.

use std::collections::HashMap;
use std::path::Path;

use rusqlite::{Connection, params};
use serde::Serialize;

use crate::database::{self, DatabaseError};
use crate::openings::{Level, Side};

const MIGRATIONS: &[&str] = &["
    CREATE TABLE lessons (
        opening     TEXT NOT NULL,
        side        TEXT NOT NULL,
        chapter     TEXT NOT NULL,
        finished_at INTEGER NOT NULL,
        PRIMARY KEY (opening, side, chapter)
    );
    CREATE TABLE trainings (
        id          INTEGER PRIMARY KEY,
        opening     TEXT NOT NULL,
        side        TEXT NOT NULL,
        level       TEXT NOT NULL,
        review      INTEGER NOT NULL,
        finished_at INTEGER NOT NULL
    );
    CREATE TABLE answers (
        id          INTEGER PRIMARY KEY,
        training    INTEGER NOT NULL REFERENCES trainings (id),
        position    TEXT NOT NULL,
        line        TEXT NOT NULL,
        first_try   INTEGER NOT NULL
    );
    CREATE INDEX answers_by_training ON answers (training);
"];

/// Quantos treinos o gráfico mostra.
const CHART_TRAININGS: usize = 20;
/// Com menos treinos que isto, a comparação seria só sorte.
const MIN_TO_COMPARE: usize = 4;
/// No máximo, quantos treinos entram em cada lado da comparação.
const MAX_COMPARED: usize = 5;
/// Diferenças menores que esta contam como "igual".
const NOTICEABLE: f64 = 0.05;
/// Acertos de primeira seguidos para uma posição sair da lista de revisão.
const HITS_TO_LEARN: usize = 2;

/// Uma resposta da pessoa num treino.
#[derive(Debug, Clone)]
pub struct Answer {
    /// Identifica a posição, seja qual for a ordem dos lances até ela.
    pub position: String,
    /// Lances até a posição em que a pessoa jogou, em UCI.
    pub line: Vec<String>,
    /// Acertou sem errar antes e sem pedir dica.
    pub first_try: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TrainingResult {
    /// Segundos desde 1970, em UTC.
    pub finished_at: i64,
    pub hits: usize,
    pub total: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    Up,
    Steady,
    Down,
}

/// O começo comparado com agora. As partes vão de 0 a 1.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Trend {
    pub before: f64,
    pub now: f64,
    /// Quantos treinos há em cada lado.
    pub compared: usize,
    pub direction: Direction,
}

/// Uma posição em que a pessoa ainda erra.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Weakness {
    pub line: Vec<String>,
    pub missed: usize,
    pub seen: usize,
}

pub struct Progress {
    connection: Connection,
}

impl Progress {
    pub fn open(path: &Path) -> Result<Self, DatabaseError> {
        Self::prepare(Connection::open(path)?)
    }

    fn prepare(connection: Connection) -> Result<Self, DatabaseError> {
        Ok(Self { connection: database::prepare(connection, MIGRATIONS)? })
    }

    pub fn finish_lesson(
        &self,
        opening: &str,
        side: Side,
        chapter: &str,
        finished_at: i64,
    ) -> Result<(), DatabaseError> {
        self.connection.execute(
            "INSERT INTO lessons (opening, side, chapter, finished_at) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (opening, side, chapter) DO UPDATE SET finished_at = excluded.finished_at",
            params![opening, side.name(), chapter, finished_at],
        )?;
        Ok(())
    }

    /// Capítulos que a pessoa viu até o fim.
    pub fn finished_lessons(&self, opening: &str, side: Side) -> Result<Vec<String>, DatabaseError> {
        let mut statement =
            self.connection.prepare("SELECT chapter FROM lessons WHERE opening = ?1 AND side = ?2")?;
        let chapters = statement.query_map([opening, side.name()], |row| row.get(0))?;
        Ok(chapters.collect::<Result<_, _>>()?)
    }

    /// Os capítulos vistos, começando pelo que a pessoa viu há mais tempo.
    pub fn lessons_by_age(&self, opening: &str, side: Side) -> Result<Vec<String>, DatabaseError> {
        let mut statement = self.connection.prepare(
            "SELECT chapter FROM lessons WHERE opening = ?1 AND side = ?2 ORDER BY finished_at, rowid",
        )?;
        let chapters = statement.query_map([opening, side.name()], |row| row.get(0))?;
        Ok(chapters.collect::<Result<_, _>>()?)
    }

    /// Quando a pessoa terminou uma aula ou um treino pela última vez.
    pub fn last_studied(&self, opening: &str, side: Side) -> Result<Option<i64>, DatabaseError> {
        Ok(self.connection.query_row(
            "SELECT max(finished_at) FROM (
                 SELECT finished_at FROM lessons WHERE opening = ?1 AND side = ?2
                 UNION ALL SELECT finished_at FROM trainings WHERE opening = ?1 AND side = ?2)",
            [opening, side.name()],
            |row| row.get(0),
        )?)
    }

    /// `review` marca o treino de uma posição só, aberto pela lista de revisão.
    pub fn save_training(
        &mut self,
        opening: &str,
        side: Side,
        level: Level,
        review: bool,
        answers: &[Answer],
        finished_at: i64,
    ) -> Result<(), DatabaseError> {
        // Tudo ou nada: um treino sem parte das respostas estragaria as contas.
        let transaction = self.connection.transaction()?;
        transaction.execute(
            "INSERT INTO trainings (opening, side, level, review, finished_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![opening, side.name(), level.name(), review, finished_at],
        )?;
        let training = transaction.last_insert_rowid();
        for answer in answers {
            transaction.execute(
                "INSERT INTO answers (training, position, line, first_try) VALUES (?1, ?2, ?3, ?4)",
                params![training, answer.position, answer.line.join(" "), answer.first_try],
            )?;
        }
        transaction.commit()?;
        Ok(())
    }

    /// Os treinos completos, do mais antigo para o mais novo. As revisões ficam
    /// de fora: elas só têm posições difíceis e fariam a evolução parecer pior.
    pub fn trainings(&self, opening: &str, side: Side) -> Result<Vec<TrainingResult>, DatabaseError> {
        let mut statement = self.connection.prepare(
            "SELECT finished_at, sum(first_try), count(*)
             FROM trainings JOIN answers ON answers.training = trainings.id
             WHERE opening = ?1 AND side = ?2 AND NOT review
             GROUP BY trainings.id ORDER BY trainings.id",
        )?;
        let trainings = statement.query_map([opening, side.name()], |row| {
            Ok(TrainingResult {
                finished_at: row.get(0)?,
                hits: row.get::<_, i64>(1)? as usize,
                total: row.get::<_, i64>(2)? as usize,
            })
        })?;
        Ok(trainings.collect::<Result<_, _>>()?)
    }

    /// Posições erradas e ainda não aprendidas, das mais erradas para as menos.
    pub fn weaknesses(&self, opening: &str, side: Side) -> Result<Vec<Weakness>, DatabaseError> {
        let mut statement = self.connection.prepare(
            "SELECT position, line, first_try
             FROM trainings JOIN answers ON answers.training = trainings.id
             WHERE opening = ?1 AND side = ?2 ORDER BY answers.id",
        )?;
        let answers = statement.query_map([opening, side.name()], |row| {
            Ok(Answer {
                position: row.get(0)?,
                line: row.get::<_, String>(1)?.split_whitespace().map(str::to_owned).collect(),
                first_try: row.get(2)?,
            })
        })?;
        Ok(find_weaknesses(&answers.collect::<Result<Vec<_>, _>>()?))
    }
}

/// `answers` vem da mais antiga para a mais nova.
fn find_weaknesses(answers: &[Answer]) -> Vec<Weakness> {
    struct Record {
        weakness: Weakness,
        /// Acertos de primeira desde o último erro.
        streak: usize,
        latest: usize,
    }
    let mut records: HashMap<&str, Record> = HashMap::new();
    for (index, answer) in answers.iter().enumerate() {
        let record = records.entry(&answer.position).or_insert_with(|| Record {
            weakness: Weakness { line: Vec::new(), missed: 0, seen: 0 },
            streak: 0,
            latest: 0,
        });
        record.weakness.seen += 1;
        record.weakness.line.clone_from(&answer.line);
        record.latest = index;
        if answer.first_try {
            record.streak += 1;
        } else {
            record.weakness.missed += 1;
            record.streak = 0;
        }
    }
    let mut pending: Vec<Record> = records
        .into_values()
        .filter(|record| record.weakness.missed > 0 && record.streak < HITS_TO_LEARN)
        .collect();
    pending.sort_by_key(|record| std::cmp::Reverse((record.weakness.missed, record.latest)));
    pending.into_iter().map(|record| record.weakness).collect()
}

/// Compara os primeiros treinos com os últimos. `None` enquanto há poucos.
pub fn trend(trainings: &[TrainingResult]) -> Option<Trend> {
    if trainings.len() < MIN_TO_COMPARE {
        return None;
    }
    // No máximo metade em cada lado, para nenhum treino contar nos dois.
    let compared = (trainings.len() / 2).min(MAX_COMPARED);
    let share = |part: &[TrainingResult]| {
        let (hits, total) = part.iter().fold((0, 0), |sum, one| (sum.0 + one.hits, sum.1 + one.total));
        hits as f64 / total.max(1) as f64
    };
    let before = share(&trainings[..compared]);
    let now = share(&trainings[trainings.len() - compared..]);
    let direction = match now - before {
        change if change >= NOTICEABLE => Direction::Up,
        change if change <= -NOTICEABLE => Direction::Down,
        _ => Direction::Steady,
    };
    Some(Trend { before, now, compared, direction })
}

/// Quantos treinos faltam para haver comparação.
pub fn missing_to_compare(trainings: &[TrainingResult]) -> usize {
    MIN_TO_COMPARE.saturating_sub(trainings.len())
}

/// Os treinos que cabem no gráfico.
pub fn latest(trainings: &[TrainingResult]) -> &[TrainingResult] {
    &trainings[trainings.len().saturating_sub(CHART_TRAININGS)..]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn memory() -> Progress {
        Progress::prepare(Connection::open_in_memory().unwrap()).unwrap()
    }

    fn answer(position: &str, first_try: bool) -> Answer {
        Answer { position: position.into(), line: vec!["e2e4".into(), position.into()], first_try }
    }

    fn result(hits: usize, total: usize) -> TrainingResult {
        TrainingResult { finished_at: 0, hits, total }
    }

    #[test]
    fn keeps_lessons_and_trainings_apart_by_side() {
        let mut progress = memory();
        progress.finish_lesson("x", Side::Black, "um", 1).unwrap();
        progress.finish_lesson("x", Side::Black, "um", 2).unwrap();
        assert_eq!(progress.finished_lessons("x", Side::Black).unwrap(), ["um"]);
        assert!(progress.finished_lessons("x", Side::White).unwrap().is_empty());

        let answers = [answer("a", true), answer("b", false), answer("c", true)];
        progress.save_training("x", Side::Black, Level::Beginner, false, &answers, 50).unwrap();
        let expected = TrainingResult { finished_at: 50, hits: 2, total: 3 };
        assert_eq!(progress.trainings("x", Side::Black).unwrap(), [expected]);
        assert!(progress.trainings("x", Side::White).unwrap().is_empty());
        assert!(progress.trainings("y", Side::Black).unwrap().is_empty());
    }

    #[test]
    fn a_review_teaches_but_does_not_enter_the_chart() {
        let mut progress = memory();
        let mut save = |review, first_try| {
            let answers = [answer("a", first_try)];
            progress.save_training("x", Side::White, Level::Intermediate, review, &answers, 1).unwrap();
            (
                progress.trainings("x", Side::White).unwrap().len(),
                progress.weaknesses("x", Side::White).unwrap().len(),
            )
        };
        assert_eq!(save(false, false), (1, 1));
        assert_eq!(save(true, true), (1, 1), "um acerto só ainda pode ser sorte");
        assert_eq!(save(true, true), (1, 0));
        assert_eq!(save(false, false), (2, 1), "errar de novo devolve a posição à lista");
    }

    #[test]
    fn the_most_missed_positions_come_first() {
        let history = [("a", false), ("b", false), ("c", true), ("b", false), ("b", true), ("d", false)];
        let answers: Vec<Answer> = history.iter().map(|(position, hit)| answer(position, *hit)).collect();
        let found = find_weaknesses(&answers);
        let summary: Vec<_> =
            found.iter().map(|weak| (weak.line[1].as_str(), weak.missed, weak.seen)).collect();
        assert_eq!(summary, [("b", 2, 3), ("d", 1, 1), ("a", 1, 1)]);
    }

    #[test]
    fn compares_the_beginning_with_now() {
        assert_eq!(trend(&[result(1, 5), result(2, 5), result(5, 5)]), None);
        assert_eq!(missing_to_compare(&[result(1, 5)]), 3);

        let improving = [result(1, 5), result(2, 5), result(0, 5), result(4, 5), result(5, 5)];
        let found = trend(&improving).unwrap();
        assert_eq!((found.before, found.now, found.compared), (0.3, 0.9, 2));
        assert_eq!(found.direction, Direction::Up);

        let mut many = vec![result(5, 5); 12];
        assert_eq!(trend(&many).unwrap().compared, 5);
        assert_eq!(trend(&many).unwrap().direction, Direction::Steady);
        many.extend([result(3, 5), result(3, 5)]);
        assert_eq!(trend(&many).unwrap().direction, Direction::Down);
        assert_eq!(latest(&vec![result(1, 1); 30]).len(), CHART_TRAININGS);
        assert_eq!(latest(&many).len(), 14);
    }

    #[test]
    fn data_survives_reopening_and_newer_databases_are_refused() {
        let path = std::env::temp_dir().join(format!("gm72-progress-{}.db", std::process::id()));
        let _ = std::fs::remove_file(&path);
        Progress::open(&path).unwrap().finish_lesson("x", Side::White, "um", 1).unwrap();
        let reopened = Progress::open(&path).unwrap();
        assert_eq!(reopened.finished_lessons("x", Side::White).unwrap(), ["um"]);
        reopened.connection.pragma_update(None, "user_version", 999).unwrap();
        drop(reopened);
        assert!(matches!(Progress::open(&path), Err(DatabaseError::NewerVersion)));
        std::fs::remove_file(path).unwrap();
    }
}
