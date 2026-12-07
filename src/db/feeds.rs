//! Feed (subscription) queries. All functions are synchronous and run on the
//! database thread via [`super::Db::call`].

use rusqlite::{Connection, params};

use super::{DbError, articles};
use crate::model::{FeedId, FeedMeta, FeedSummary, FeedToFetch, NewArticle};

/// A feed to subscribe to, as checked by the Add feed flow.
#[derive(Debug, Clone)]
pub struct NewFeed {
    pub url: String,
    pub meta: FeedMeta,
    /// Folder name (from OPML import); `None` for feeds added by URL.
    pub folder: Option<String>,
}

fn map_unique(e: rusqlite::Error) -> DbError {
    match &e {
        rusqlite::Error::SqliteFailure(f, _)
            if f.extended_code == rusqlite::ffi::SQLITE_CONSTRAINT_UNIQUE =>
        {
            DbError::DuplicateFeed
        }
        _ => DbError::Sqlite(e),
    }
}

/// Inserts a feed together with its current articles in one transaction.
/// The feed counts as fetched `now`, so the scheduler does not refetch it at once.
pub fn subscribe(
    conn: &mut Connection,
    feed: &NewFeed,
    articles: &[NewArticle],
    now: i64,
) -> Result<FeedId, DbError> {
    let tx = conn.transaction()?;
    tx.execute(
        "INSERT INTO feeds (url, title, site_url, folder, etag, last_modified, last_fetched_at, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7)",
        params![
            feed.url,
            feed.meta.title,
            feed.meta.site_url,
            feed.folder,
            feed.meta.etag,
            feed.meta.last_modified,
            now
        ],
    )
    .map_err(map_unique)?;
    let id = FeedId(tx.last_insert_rowid());
    articles::insert_many(&tx, id, articles, now)?;
    tx.commit()?;
    Ok(id)
}

/// A feed selected in the OPML import review.
#[derive(Debug, Clone, PartialEq)]
pub struct ImportFeed {
    pub url: String,
    pub title: Option<String>,
    pub site_url: Option<String>,
    pub folder: Option<String>,
}

/// Subscribes to the given feeds in one transaction (all or nothing). Feeds
/// whose URL is already subscribed are skipped. New feeds have never been
/// fetched, so they are due immediately. Returns the number inserted.
pub fn import(conn: &mut Connection, feeds: &[ImportFeed], now: i64) -> Result<usize, DbError> {
    let tx = conn.transaction()?;
    let mut inserted = 0;
    {
        let mut stmt = tx.prepare(
            "INSERT INTO feeds (url, title, site_url, folder, created_at) VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(url) DO NOTHING",
        )?;
        for f in feeds {
            inserted += stmt.execute(params![f.url, f.title, f.site_url, f.folder, now])?;
        }
    }
    tx.commit()?;
    Ok(inserted)
}

/// All subscribed feed URLs (to mark "already subscribed" in the import review).
pub fn subscribed_urls(conn: &Connection) -> Result<std::collections::HashSet<String>, DbError> {
    let mut stmt = conn.prepare("SELECT url FROM feeds")?;
    let urls = stmt.query_map([], |r| r.get(0))?;
    Ok(urls.collect::<Result<_, _>>()?)
}

/// A subscription for the OPML export dialog.
#[derive(Debug, Clone, PartialEq)]
pub struct ExportRow {
    pub id: FeedId,
    pub url: String,
    pub title: Option<String>,
    pub site_url: Option<String>,
    pub folder: Option<String>,
}

/// All subscriptions, ordered by folder (feeds without folder first) and title.
pub fn list_for_export(conn: &Connection) -> Result<Vec<ExportRow>, DbError> {
    let mut stmt = conn.prepare(
        "SELECT id, url, title, site_url, folder FROM feeds
         ORDER BY folder IS NOT NULL, folder COLLATE NOCASE, COALESCE(title, url) COLLATE NOCASE",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(ExportRow { id: FeedId(r.get(0)?), url: r.get(1)?, title: r.get(2)?, site_url: r.get(3)?, folder: r.get(4)? })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Deletes a feed; its articles go with it (ON DELETE CASCADE).
pub fn delete(conn: &Connection, id: FeedId) -> Result<(), DbError> {
    conn.execute("DELETE FROM feeds WHERE id = ?1", [id.0])?;
    Ok(())
}

pub fn count(conn: &Connection) -> Result<i64, DbError> {
    Ok(conn.query_row("SELECT COUNT(*) FROM feeds", [], |r| r.get(0))?)
}

fn to_fetch(row: &rusqlite::Row<'_>) -> rusqlite::Result<FeedToFetch> {
    Ok(FeedToFetch {
        id: FeedId(row.get(0)?),
        url: row.get(1)?,
        etag: row.get(2)?,
        last_modified: row.get(3)?,
        title: row.get(4)?,
    })
}

/// Feeds never fetched, or last fetched at least `interval_secs` before `now`.
pub fn due(conn: &Connection, now: i64, interval_secs: i64) -> Result<Vec<FeedToFetch>, DbError> {
    let mut stmt = conn.prepare(
        "SELECT id, url, etag, last_modified, COALESCE(title, url) FROM feeds
         WHERE last_fetched_at IS NULL OR ?1 - last_fetched_at >= ?2
         ORDER BY id",
    )?;
    let rows = stmt.query_map(params![now, interval_secs], to_fetch)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Every subscribed feed (manual "fetch all now").
pub fn all(conn: &Connection) -> Result<Vec<FeedToFetch>, DbError> {
    let mut stmt = conn.prepare("SELECT id, url, etag, last_modified, COALESCE(title, url) FROM feeds ORDER BY id")?;
    let rows = stmt.query_map([], to_fetch)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Stores a successful fetch: feed metadata, validators and new articles, in one
/// transaction. Clears any recorded error. Returns the number of new articles.
pub fn record_parsed(
    conn: &mut Connection,
    id: FeedId,
    now: i64,
    meta: &FeedMeta,
    articles: &[NewArticle],
) -> Result<usize, DbError> {
    let tx = conn.transaction()?;
    let updated = tx.execute(
        "UPDATE feeds SET
            title = COALESCE(?2, title),
            site_url = COALESCE(?3, site_url),
            etag = ?4,
            last_modified = ?5,
            last_fetched_at = ?6,
            last_error = NULL,
            error_count = 0
         WHERE id = ?1",
        params![id.0, meta.title, meta.site_url, meta.etag, meta.last_modified, now],
    )?;
    // The feed may have been removed while its fetch was in flight.
    let inserted = if updated == 0 {
        0
    } else {
        articles::insert_many(&tx, id, articles, now)?
    };
    tx.commit()?;
    Ok(inserted)
}

/// "Not modified": counts as a successful fetch with no new articles.
pub fn record_not_modified(conn: &Connection, id: FeedId, now: i64) -> Result<(), DbError> {
    conn.execute(
        "UPDATE feeds SET last_fetched_at = ?2, last_error = NULL, error_count = 0 WHERE id = ?1",
        params![id.0, now],
    )?;
    Ok(())
}

/// Records a failed fetch. The feed is retried at its normal interval.
pub fn record_failure(conn: &Connection, id: FeedId, now: i64, error: &str) -> Result<(), DbError> {
    conn.execute(
        "UPDATE feeds SET last_fetched_at = ?2, last_error = ?3, error_count = error_count + 1
         WHERE id = ?1",
        params![id.0, now, error],
    )?;
    Ok(())
}

/// Fetch health for the status bar.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FetchHealth {
    /// Latest fetch time of feeds whose last fetch succeeded.
    pub last_success: Option<i64>,
    /// Feeds whose last fetch failed: (title, error), sorted by title.
    pub failing: Vec<(String, String)>,
}

pub fn health(conn: &Connection) -> Result<FetchHealth, DbError> {
    let last_success =
        conn.query_row("SELECT MAX(last_fetched_at) FROM feeds WHERE last_error IS NULL", [], |r| r.get(0))?;
    let mut stmt = conn.prepare_cached(
        "SELECT COALESCE(title, url) AS name, last_error FROM feeds
         WHERE last_error IS NOT NULL ORDER BY name COLLATE NOCASE, id",
    )?;
    let failing = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Result<_, _>>()?;
    Ok(FetchHealth { last_success, failing })
}

/// All feeds with their unread counts, sorted by title (case-insensitive).
pub fn list_with_unread(conn: &Connection) -> Result<Vec<FeedSummary>, DbError> {
    let mut stmt = conn.prepare_cached(
        "SELECT f.id, COALESCE(f.title, f.url) AS name, COALESCE(SUM(a.read = 0), 0)
         FROM feeds f LEFT JOIN articles a ON a.feed_id = f.id
         GROUP BY f.id
         ORDER BY name COLLATE NOCASE, f.id",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(FeedSummary { id: FeedId(r.get(0)?), title: r.get(1)?, unread: r.get(2)? })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}
/// Fetch state of a feed: (last_error, error_count, last_fetched_at).
#[cfg(test)]
pub type FetchState = (Option<String>, i64, Option<i64>);

#[cfg(test)]
pub fn fetch_state(
    conn: &Connection,
    id: FeedId,
) -> Result<Option<FetchState>, DbError> {
    use rusqlite::OptionalExtension;
    Ok(conn
        .query_row(
            "SELECT last_error, error_count, last_fetched_at FROM feeds WHERE id = ?1",
            [id.0],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()?)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::db::migrations;

    pub fn conn() -> Connection {
        let mut c = Connection::open_in_memory().unwrap();
        c.execute_batch("PRAGMA foreign_keys = ON").unwrap();
        migrations::migrate(&mut c).unwrap();
        c
    }

    pub fn new_feed(url: &str) -> NewFeed {
        NewFeed {
            url: url.into(),
            meta: FeedMeta { title: Some(format!("Feed {url}")), ..Default::default() },
            folder: None,
        }
    }

    pub fn article(guid: &str, published_at: Option<i64>) -> NewArticle {
        NewArticle {
            guid: guid.into(),
            title: Some(format!("Title {guid}")),
            url: Some(format!("https://example.com/{guid}")),
            author: None,
            published_at,
        }
    }

    #[test]
    fn duplicate_url_is_rejected() {
        let mut c = conn();
        subscribe(&mut c, &new_feed("https://a.example/feed"), &[], 0).unwrap();
        let err = subscribe(&mut c, &new_feed("https://a.example/feed"), &[], 0).unwrap_err();
        assert!(matches!(err, DbError::DuplicateFeed));
        assert_eq!(count(&c).unwrap(), 1);
    }

    #[test]
    fn delete_cascades_to_articles() {
        let mut c = conn();
        let a = subscribe(&mut c, &new_feed("https://a"), &[article("1", None), article("2", None)], 0).unwrap();
        let b = subscribe(&mut c, &new_feed("https://b"), &[article("1", None)], 0).unwrap();
        delete(&c, a).unwrap();
        let remaining: Vec<i64> = c
            .prepare("SELECT feed_id FROM articles")
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(remaining, vec![b.0]);
        assert_eq!(count(&c).unwrap(), 1);
    }

    #[test]
    fn due_respects_interval_and_never_fetched() {
        let mut c = conn();
        let fresh = subscribe(&mut c, &new_feed("https://fresh"), &[], 1_000).unwrap();
        let stale = subscribe(&mut c, &new_feed("https://stale"), &[], 1_000).unwrap();
        c.execute("UPDATE feeds SET last_fetched_at = NULL WHERE id = ?1", [stale.0]).unwrap();
        let due_ids: Vec<_> = due(&c, 1_000 + 60, 1800).unwrap().into_iter().map(|f| f.id).collect();
        assert_eq!(due_ids, vec![stale]);
        let due_ids: Vec<_> = due(&c, 1_000 + 1800, 1800).unwrap().into_iter().map(|f| f.id).collect();
        assert_eq!(due_ids, vec![fresh, stale]);
    }

    #[test]
    fn failure_then_success_resets_error() {
        let mut c = conn();
        let id = subscribe(&mut c, &new_feed("https://x"), &[], 0).unwrap();
        record_failure(&c, id, 10, "boom").unwrap();
        record_failure(&c, id, 20, "boom again").unwrap();
        assert_eq!(fetch_state(&c, id).unwrap(), Some((Some("boom again".into()), 2, Some(20))));
        let meta = FeedMeta { etag: Some("\"v2\"".into()), ..Default::default() };
        let n = record_parsed(&mut c, id, 30, &meta, &[article("n", None)]).unwrap();
        assert_eq!(n, 1);
        assert_eq!(fetch_state(&c, id).unwrap(), Some((None, 0, Some(30))));
        let etag: Option<String> =
            c.query_row("SELECT etag FROM feeds WHERE id = ?1", [id.0], |r| r.get(0)).unwrap();
        assert_eq!(etag.as_deref(), Some("\"v2\""));
    }

    #[test]
    fn not_modified_clears_error() {
        let mut c = conn();
        let id = subscribe(&mut c, &new_feed("https://x"), &[], 0).unwrap();
        record_failure(&c, id, 10, "boom").unwrap();
        record_not_modified(&c, id, 40).unwrap();
        assert_eq!(fetch_state(&c, id).unwrap(), Some((None, 0, Some(40))));
    }

    #[test]
    fn parsed_result_for_removed_feed_is_ignored() {
        let mut c = conn();
        let id = subscribe(&mut c, &new_feed("https://x"), &[], 0).unwrap();
        delete(&c, id).unwrap();
        let n = record_parsed(&mut c, id, 5, &FeedMeta::default(), &[article("a", None)]).unwrap();
        assert_eq!(n, 0);
    }

    #[test]
    fn list_with_unread_counts_and_sorts() {
        let mut c = conn();
        let mut zeta = new_feed("https://z");
        zeta.meta.title = Some("zeta".into());
        let mut alpha = new_feed("https://a");
        alpha.meta.title = Some("Alpha".into());
        let z = subscribe(&mut c, &zeta, &[article("1", None), article("2", None)], 0).unwrap();
        let a = subscribe(&mut c, &alpha, &[], 0).unwrap();
        c.execute("UPDATE articles SET read = 1 WHERE guid = '1'", []).unwrap();
        let list = list_with_unread(&c).unwrap();
        assert_eq!(
            list,
            vec![
                FeedSummary { id: a, title: "Alpha".into(), unread: 0 },
                FeedSummary { id: z, title: "zeta".into(), unread: 1 },
            ]
        );
    }

    #[test]
    fn due_with_sixty_minute_interval() {
        let mut c = conn();
        let recent = subscribe(&mut c, &new_feed("https://recent"), &[], 10_000 - 45 * 60).unwrap();
        let old = subscribe(&mut c, &new_feed("https://old"), &[], 10_000 - 61 * 60).unwrap();
        let ids: Vec<_> = due(&c, 10_000, 60 * 60).unwrap().into_iter().map(|f| f.id).collect();
        assert_eq!(ids, vec![old]);
        assert!(!ids.contains(&recent));
    }

    fn import_feed(url: &str, folder: Option<&str>) -> ImportFeed {
        ImportFeed { url: url.into(), title: Some(format!("T {url}")), site_url: None, folder: folder.map(Into::into) }
    }

    #[test]
    fn import_stores_folder_skips_existing_and_is_due() {
        let mut c = conn();
        subscribe(&mut c, &new_feed("https://old"), &[], 100).unwrap();
        let n = import(
            &mut c,
            &[import_feed("https://a", Some("Tech / Rust")), import_feed("https://old", None), import_feed("https://b", None)],
            200,
        )
        .unwrap();
        assert_eq!(n, 2);
        let folder: Option<String> =
            c.query_row("SELECT folder FROM feeds WHERE url = 'https://a'", [], |r| r.get(0)).unwrap();
        assert_eq!(folder.as_deref(), Some("Tech / Rust"));
        // the existing feed is untouched
        let title: Option<String> =
            c.query_row("SELECT title FROM feeds WHERE url = 'https://old'", [], |r| r.get(0)).unwrap();
        assert_eq!(title.as_deref(), Some("Feed https://old"));
        // imported feeds were never fetched: due right away
        let due: Vec<_> = due(&c, 200, 1800).unwrap().into_iter().map(|f| f.url).collect();
        assert_eq!(due, vec!["https://a".to_string(), "https://b".to_string()]);
        assert!(subscribed_urls(&c).unwrap().contains("https://b"));
    }

    #[test]
    fn import_is_all_or_nothing() {
        let mut c = conn();
        c.execute_batch("CREATE TRIGGER fail BEFORE INSERT ON feeds WHEN NEW.url = 'https://bad' BEGIN SELECT RAISE(ABORT, 'boom'); END;")
            .unwrap();
        assert!(import(&mut c, &[import_feed("https://a", None), import_feed("https://bad", None)], 0).is_err());
        assert_eq!(count(&c).unwrap(), 0);
    }

    #[test]
    fn export_list_order() {
        let mut c = conn();
        import(
            &mut c,
            &[
                ImportFeed { url: "https://z".into(), title: Some("zeta".into()), site_url: None, folder: Some("rust".into()) },
                ImportFeed { url: "https://t".into(), title: Some("Top".into()), site_url: None, folder: None },
                ImportFeed { url: "https://a".into(), title: Some("alpha".into()), site_url: Some("https://a/site".into()), folder: Some("Apps".into()) },
                ImportFeed { url: "https://b".into(), title: Some("Beta".into()), site_url: None, folder: Some("rust".into()) },
            ],
            0,
        )
        .unwrap();
        let urls: Vec<_> = list_for_export(&c).unwrap().into_iter().map(|r| r.url).collect();
        assert_eq!(urls, vec!["https://t", "https://a", "https://b", "https://z"]);
    }

    #[test]
    fn health_tracks_failures_and_last_success() {
        let mut c = conn();
        assert_eq!(health(&c).unwrap(), FetchHealth::default());
        let a = subscribe(&mut c, &new_feed("https://a"), &[], 10).unwrap();
        let b = subscribe(&mut c, &new_feed("https://b"), &[], 20).unwrap();
        assert_eq!(health(&c).unwrap(), FetchHealth { last_success: Some(20), failing: vec![] });

        // A failure is newer but does not count as an update, and is listed.
        record_failure(&c, b, 30, "timeout").unwrap();
        let h = health(&c).unwrap();
        assert_eq!(h.last_success, Some(10));
        assert_eq!(h.failing, vec![("Feed https://b".to_owned(), "timeout".to_owned())]);

        // Recovery clears it.
        record_not_modified(&c, b, 40).unwrap();
        assert_eq!(health(&c).unwrap(), FetchHealth { last_success: Some(40), failing: vec![] });

        // Only failing feeds: no last success.
        record_failure(&c, a, 50, "x").unwrap();
        record_failure(&c, b, 50, "y").unwrap();
        let h = health(&c).unwrap();
        assert_eq!(h.last_success, None);
        assert_eq!(h.failing.len(), 2);
    }
}
