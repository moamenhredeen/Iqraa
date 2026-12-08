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
    // v3: full-text search over article title, author and feed title
    // (rowid = articles.id), kept current by triggers.
    r#"
    CREATE VIRTUAL TABLE articles_fts USING fts5(
        title, author, feed,
        tokenize = 'unicode61 remove_diacritics 2'
    );

    INSERT INTO articles_fts(rowid, title, author, feed)
        SELECT a.id, a.title, a.author, COALESCE(f.title, f.url)
        FROM articles a JOIN feeds f ON f.id = a.feed_id;

    CREATE TRIGGER articles_fts_insert AFTER INSERT ON articles BEGIN
        INSERT INTO articles_fts(rowid, title, author, feed)
        VALUES (new.id, new.title, new.author,
                (SELECT COALESCE(title, url) FROM feeds WHERE id = new.feed_id));
    END;

    CREATE TRIGGER articles_fts_delete AFTER DELETE ON articles BEGIN
        DELETE FROM articles_fts WHERE rowid = old.id;
    END;

    CREATE TRIGGER articles_fts_update AFTER UPDATE OF title, author ON articles BEGIN
        UPDATE articles_fts SET title = new.title, author = new.author WHERE rowid = new.id;
    END;

    -- Every fetch re-sets the feed title; only an actual change touches the index.
    CREATE TRIGGER feeds_fts_title AFTER UPDATE OF title, url ON feeds
    WHEN old.title IS NOT new.title OR old.url IS NOT new.url BEGIN
        UPDATE articles_fts SET feed = COALESCE(new.title, new.url)
        WHERE rowid IN (SELECT id FROM articles WHERE feed_id = new.id);
    END;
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

    fn fts_rows(conn: &Connection) -> Vec<(i64, Option<String>, Option<String>, String)> {
        let mut stmt = conn.prepare("SELECT rowid, title, author, feed FROM articles_fts ORDER BY rowid").unwrap();
        stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    }

    #[test]
    fn v2_database_with_articles_gets_search_index() {
        let mut conn = Connection::open_in_memory().unwrap();
        let tx = conn.transaction().unwrap();
        tx.execute_batch(MIGRATIONS[0]).unwrap();
        tx.execute_batch(MIGRATIONS[1]).unwrap();
        tx.pragma_update(None, "user_version", 2).unwrap();
        tx.execute_batch(
            "INSERT INTO feeds (id, url, title, created_at) VALUES (1, 'https://a', 'Rust Blog', 0), (2, 'https://b', NULL, 0);
             INSERT INTO articles (id, feed_id, guid, title, author, fetched_at)
                 VALUES (10, 1, 'x', 'Release notes', 'Ann', 0), (11, 2, 'y', NULL, NULL, 0);",
        )
        .unwrap();
        tx.commit().unwrap();
        migrate(&mut conn).unwrap();
        assert_eq!(version(&conn), LATEST);
        assert_eq!(
            fts_rows(&conn),
            vec![
                (10, Some("Release notes".into()), Some("Ann".into()), "Rust Blog".into()),
                (11, None, None, "https://b".into()),
            ]
        );
    }

    #[test]
    fn search_index_follows_changes() {
        let mut conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("PRAGMA foreign_keys = ON").unwrap();
        migrate(&mut conn).unwrap();
        conn.execute_batch(
            "INSERT INTO feeds (id, url, title, created_at) VALUES (1, 'https://a', 'Old', 0), (2, 'https://b', 'B', 0);
             INSERT INTO articles (id, feed_id, guid, title, fetched_at)
                 VALUES (10, 1, 'x', 'First', 0), (11, 1, 'y', 'Second', 0), (20, 2, 'z', 'Other', 0);",
        )
        .unwrap();
        assert_eq!(fts_rows(&conn).len(), 3);

        // Article title and author changes.
        conn.execute("UPDATE articles SET title = 'Renamed', author = 'Bo' WHERE id = 10", []).unwrap();
        assert_eq!(fts_rows(&conn)[0], (10, Some("Renamed".into()), Some("Bo".into()), "Old".into()));

        // Re-setting the same feed title leaves the index rows alone.
        let before = conn.total_changes();
        conn.execute("UPDATE feeds SET title = 'Old' WHERE id = 1", []).unwrap();
        assert_eq!(conn.total_changes() - before, 1, "only the feed row changes");

        // An actual feed title change reaches all its articles.
        conn.execute("UPDATE feeds SET title = 'New' WHERE id = 1", []).unwrap();
        let rows = fts_rows(&conn);
        assert_eq!((rows[0].3.as_str(), rows[1].3.as_str(), rows[2].3.as_str()), ("New", "New", "B"));

        // Deleting an article, and removing a feed (cascade).
        conn.execute("DELETE FROM articles WHERE id = 11", []).unwrap();
        conn.execute("DELETE FROM feeds WHERE id = 2", []).unwrap();
        assert_eq!(fts_rows(&conn).iter().map(|r| r.0).collect::<Vec<_>>(), vec![10]);
    }

    #[test]
    fn migrating_twice_is_a_no_op() {
        let mut conn = Connection::open_in_memory().unwrap();
        migrate(&mut conn).unwrap();
        migrate(&mut conn).unwrap();
        assert_eq!(version(&conn), LATEST);
    }
}
