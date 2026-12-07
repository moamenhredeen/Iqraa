//! Schema migrations tracked with `PRAGMA user_version`.
//!
//! Each entry is applied once, in order, inside its own transaction. Never edit
//! a shipped migration; append a new one instead.

use rusqlite::Connection;

const MIGRATIONS: &[&str] = &[
    // v1: feeds and articles
    r#"
    CREATE TABLE feeds (
        id              INTEGER PRIMARY KEY,
        url             TEXT NOT NULL UNIQUE,
        title           TEXT,
        site_url        TEXT,
        folder          TEXT,
        etag            TEXT,
        last_modified   TEXT,
        last_fetched_at INTEGER,
        last_error      TEXT,
        error_count     INTEGER NOT NULL DEFAULT 0,
        created_at      INTEGER NOT NULL
    );

    CREATE TABLE articles (
        id           INTEGER PRIMARY KEY,
        feed_id      INTEGER NOT NULL REFERENCES feeds(id) ON DELETE CASCADE,
        guid         TEXT NOT NULL,
        title        TEXT,
        url          TEXT,
        author       TEXT,
        published_at INTEGER,
        fetched_at   INTEGER NOT NULL,
        read         INTEGER NOT NULL DEFAULT 0,
        UNIQUE(feed_id, guid)
    );

    CREATE INDEX articles_sort ON articles(COALESCE(published_at, fetched_at) DESC);
    CREATE INDEX articles_unread ON articles(feed_id, read);
    "#,
    // v2: keep the per-feed (filtered) list sorted by index
    r#"
    CREATE INDEX articles_feed_sort ON articles(feed_id, COALESCE(published_at, fetched_at) DESC);
    "#,
];

/// Schema version after all migrations are applied.
#[cfg(test)]
pub const LATEST: i64 = MIGRATIONS.len() as i64;

/// Applies all pending migrations.
pub fn migrate(conn: &mut Connection) -> rusqlite::Result<()> {
    let current: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    for (index, sql) in MIGRATIONS.iter().enumerate().skip(current as usize) {
        let tx = conn.transaction()?;
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", index as i64 + 1)?;
        tx.commit()?;
        tracing::info!(version = index + 1, "applied migration");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn version(conn: &Connection) -> i64 {
        conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap()
    }

    #[test]
    fn fresh_database_migrates_to_latest() {
        let mut conn = Connection::open_in_memory().unwrap();
        assert_eq!(version(&conn), 0);
        migrate(&mut conn).unwrap();
        assert_eq!(version(&conn), LATEST);
        let tables: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name IN ('feeds','articles')",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(tables, 2);
    }

    #[test]
    fn v1_database_upgrades_to_latest() {
        let mut conn = Connection::open_in_memory().unwrap();
        let tx = conn.transaction().unwrap();
        tx.execute_batch(MIGRATIONS[0]).unwrap();
        tx.pragma_update(None, "user_version", 1).unwrap();
        tx.commit().unwrap();
        migrate(&mut conn).unwrap();
        assert_eq!(version(&conn), LATEST);
        let index: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type='index' AND name='articles_feed_sort'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(index, 1);
    }

    #[test]
    fn migrating_twice_is_a_no_op() {
        let mut conn = Connection::open_in_memory().unwrap();
        migrate(&mut conn).unwrap();
        migrate(&mut conn).unwrap();
        assert_eq!(version(&conn), LATEST);
    }
}
