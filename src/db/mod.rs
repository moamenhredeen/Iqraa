//! SQLite storage.
//!
//! A single dedicated thread owns the only connection (one writer, no lock
//! contention). [`Db`] is a cheap, cloneable async handle that sends closures
//! to that thread and awaits their results.

pub mod articles;
pub mod feeds;
mod migrations;

use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::thread;

use rusqlite::Connection;
use tokio::sync::oneshot;

#[derive(Debug, thiserror::Error)]
pub enum DbError {
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
    #[error("already subscribed")]
    DuplicateFeed,
    #[error("database thread is not running")]
    Closed,
}

type Job = Box<dyn FnOnce(&mut Connection) + Send>;

#[derive(Clone)]
pub struct Db {
    jobs: mpsc::Sender<Job>,
}

impl std::fmt::Debug for Db {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Db")
    }
}

impl Db {
    /// Opens (creating if needed) the database file and applies migrations.
    pub fn open(path: &Path) -> Result<Self, DbError> {
        let path = path.to_owned();
        Self::spawn(move || Connection::open(path))
    }

    /// Opens a private in-memory database (tests).
    #[cfg(test)]
    pub fn open_in_memory() -> Result<Self, DbError> {
        Self::spawn(Connection::open_in_memory)
    }

    fn spawn(
        open: impl FnOnce() -> rusqlite::Result<Connection> + Send + 'static,
    ) -> Result<Self, DbError> {
        let (jobs, rx) = mpsc::channel::<Job>();
        let (ready_tx, ready_rx) = mpsc::sync_channel::<Result<(), DbError>>(1);

        thread::Builder::new()
            .name("iqraa-db".into())
            .spawn(move || {
                let mut conn = match open().and_then(|mut c| {
                    configure(&c)?;
                    migrations::migrate(&mut c)?;
                    Ok(c)
                }) {
                    Ok(conn) => {
                        let _ = ready_tx.send(Ok(()));
                        conn
                    }
                    Err(e) => {
                        let _ = ready_tx.send(Err(e.into()));
                        return;
                    }
                };
                for job in rx {
                    job(&mut conn);
                }
            })
            .map_err(|_| DbError::Closed)?;

        ready_rx.recv().map_err(|_| DbError::Closed)??;
        Ok(Self { jobs })
    }

    /// Runs `f` on the database thread and returns its result.
    pub async fn call<T, F>(&self, f: F) -> Result<T, DbError>
    where
        T: Send + 'static,
        F: FnOnce(&mut Connection) -> Result<T, DbError> + Send + 'static,
    {
        let (tx, rx) = oneshot::channel();
        self.jobs
            .send(Box::new(move |conn| {
                let _ = tx.send(f(conn));
            }))
            .map_err(|_| DbError::Closed)?;
        rx.await.map_err(|_| DbError::Closed)?
    }
}

fn configure(conn: &Connection) -> rusqlite::Result<()> {
    // journal_mode returns a row, so it cannot go through execute_batch.
    conn.query_row("PRAGMA journal_mode = WAL", [], |_| Ok(()))?;
    conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA synchronous = NORMAL;")
}

/// `%LOCALAPPDATA%\iqraa` on Windows (platform equivalent elsewhere).
pub fn data_dir() -> Option<PathBuf> {
    directories::BaseDirs::new().map(|d| d.data_local_dir().join("iqraa"))
}

/// Creates the data directory if missing and returns the database path.
pub fn prepare_db_path() -> std::io::Result<PathBuf> {
    let dir = data_dir().ok_or_else(|| {
        std::io::Error::new(std::io::ErrorKind::NotFound, "no local data directory")
    })?;
    std::fs::create_dir_all(&dir)?;
    Ok(dir.join("iqraa.db"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn query_runs_on_db_thread() {
        let db = Db::open_in_memory().unwrap();
        let (n, thread_name) = db
            .call(|c| {
                let n: i64 = c.query_row("SELECT 40 + 2", [], |r| r.get(0))?;
                Ok((n, thread::current().name().map(str::to_owned)))
            })
            .await
            .unwrap();
        assert_eq!(n, 42);
        assert_eq!(thread_name.as_deref(), Some("iqraa-db"));
    }

    #[tokio::test]
    async fn foreign_keys_are_enabled() {
        let db = Db::open_in_memory().unwrap();
        let fk: i64 = db
            .call(|c| Ok(c.query_row("PRAGMA foreign_keys", [], |r| r.get(0))?))
            .await
            .unwrap();
        assert_eq!(fk, 1);
    }

    #[test]
    fn open_failure_is_reported() {
        let dir = std::env::temp_dir().join("iqraa-test-missing-dir-xyz");
        let _ = std::fs::remove_dir_all(&dir);
        let err = Db::open(&dir.join("nested").join("db.sqlite")).unwrap_err();
        assert!(matches!(err, DbError::Sqlite(_)));
    }
}
