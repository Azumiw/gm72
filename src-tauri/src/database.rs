//! O que o histórico e o progresso têm em comum: abrir um banco SQLite e
//! atualizar o formato dele.

use rusqlite::Connection;

#[derive(Debug)]
pub enum DatabaseError {
    /// O banco foi criado por uma versão mais nova do gm72.
    NewerVersion,
    Failed(String),
}

impl From<rusqlite::Error> for DatabaseError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Failed(error.to_string())
    }
}

/// Cada item de `migrations` leva o banco para a versão seguinte, guardada em
/// `user_version`. Para mudar o esquema, acrescente um item; nunca altere os que
/// já existem.
pub fn prepare(mut connection: Connection, migrations: &[&str]) -> Result<Connection, DatabaseError> {
    // Se dois gm72 estiverem abertos, um espera o outro terminar de gravar.
    connection.busy_timeout(std::time::Duration::from_secs(5))?;
    let version: usize =
        connection.query_row("PRAGMA user_version", [], |row| row.get::<_, i64>(0))? as usize;
    if version > migrations.len() {
        return Err(DatabaseError::NewerVersion);
    }
    for (index, migration) in migrations.iter().enumerate().skip(version) {
        // Tudo ou nada: uma falha no meio não deixa o banco pela metade.
        let transaction = connection.transaction()?;
        transaction.execute_batch(migration)?;
        transaction.pragma_update(None, "user_version", (index + 1) as i64)?;
        transaction.commit()?;
    }
    Ok(connection)
}
