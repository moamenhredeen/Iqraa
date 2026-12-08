//! Article queries. All functions are synchronous and run on the database thread.

use rusqlite::{Connection, params};

use super::DbError;
use crate::model::{ArticleId, ArticleRow, FeedId, NewArticle};

/// Maximum number of articles shown in the list.
pub const LIST_LIMIT: usize = 500;

/// Inserts articles that are not stored yet (by `(feed_id, guid)`). Existing
/// articles, including their read state, are left untouched. Returns the number
/// of newly inserted articles.
pub fn insert_many(
    conn: &Connection,
    feed_id: FeedId,
    articles: &[NewArticle],
    now: i64,
) -> Result<usize, DbError> {
    let mut stmt = conn.prepare_cached(
        "INSERT OR IGNORE INTO articles (feed_id, guid, title, url, author, published_at, fetched_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
    )?;
    let mut inserted = 0;
    for a in articles {
        inserted += stmt.execute(params![
            feed_id.0,
            a.guid,
            a.title,
            a.url,
            a.author,
            a.published_at,
            now
        ])?;
    }
    Ok(inserted)
}

const ROW_COLUMNS: &str = "a.id, a.feed_id, COALESCE(f.title, f.url), COALESCE(a.title, '(untitled)'),
    a.url, COALESCE(a.published_at, a.fetched_at), a.read";
const NEWEST_FIRST: &str = "ORDER BY COALESCE(a.published_at, a.fetched_at) DESC, a.id DESC";

fn map_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<ArticleRow> {
    Ok(ArticleRow {
        id: ArticleId(r.get(0)?),
        feed_id: FeedId(r.get(1)?),
        feed_title: r.get(2)?,
        title: r.get(3)?,
        url: r.get(4)?,
        sort_time: r.get(5)?,
        read: r.get(6)?,
    })
}

/// The newest `limit` articles, newest first: across all feeds, or of one feed.
pub fn list_newest(
    conn: &Connection,
    limit: usize,
    feed: Option<FeedId>,
) -> Result<Vec<ArticleRow>, DbError> {
    let base = format!("SELECT {ROW_COLUMNS} FROM articles a JOIN feeds f ON f.id = a.feed_id");
    // Two statements rather than `?2 IS NULL OR ...`, so each can use its index.
    let rows = match feed {
        None => conn
            .prepare_cached(&format!("{base} {NEWEST_FIRST} LIMIT ?1"))?
            .query_map(params![limit as i64], map_row)?
            .collect::<Result<_, _>>()?,
        Some(id) => conn
            .prepare_cached(&format!("{base} WHERE a.feed_id = ?2 {NEWEST_FIRST} LIMIT ?1"))?
            .query_map(params![limit as i64, id.0], map_row)?
            .collect::<Result<_, _>>()?,
    };
    Ok(rows)
}

/// Turns user input into an FTS5 query: every word must match a word prefix.
///
/// Input is split on everything that is not alphanumeric and each word is
/// quoted, so operators (`OR`, `NOT`, `NEAR`), parentheses, column filters
/// and stray quotes are plain words and can never form FTS syntax.
/// Returns `None` when the input has no words (no filtering).
pub fn fts_query(input: &str) -> Option<String> {
    let words: Vec<String> =
        input.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(|w| format!("\"{w}\"*")).collect();
    (!words.is_empty()).then(|| words.join(" "))
}

/// Articles matching an FTS query (from [`fts_query`]), newest first: across
/// all feeds, or of one feed.
pub fn search(
    conn: &Connection,
    query: &str,
    feed: Option<FeedId>,
    limit: usize,
) -> Result<Vec<ArticleRow>, DbError> {
    let base = format!(
        "SELECT {ROW_COLUMNS} FROM articles_fts
         JOIN articles a ON a.id = articles_fts.rowid JOIN feeds f ON f.id = a.feed_id
         WHERE articles_fts MATCH ?1"
    );
    let rows = match feed {
        None => conn
            .prepare_cached(&format!("{base} {NEWEST_FIRST} LIMIT ?2"))?
            .query_map(params![query, limit as i64], map_row)?
            .collect::<Result<_, _>>()?,
        Some(id) => conn
            .prepare_cached(&format!("{base} AND a.feed_id = ?3 {NEWEST_FIRST} LIMIT ?2"))?
            .query_map(params![query, limit as i64, id.0], map_row)?
            .collect::<Result<_, _>>()?,
    };
    Ok(rows)
}

/// Match and unread-match counts of an FTS query in one view.
pub fn search_counts(conn: &Connection, query: &str, feed: Option<FeedId>) -> Result<ViewCounts, DbError> {
    const SQL: &str = "SELECT COUNT(*), COALESCE(SUM(a.read = 0), 0)
         FROM articles_fts JOIN articles a ON a.id = articles_fts.rowid
         WHERE articles_fts MATCH ?1";
    let map = |r: &rusqlite::Row<'_>| Ok(ViewCounts { total: r.get(0)?, unread: r.get(1)? });
    Ok(match feed {
        None => conn.prepare_cached(SQL)?.query_row(params![query], map)?,
        Some(id) => conn.prepare_cached(&format!("{SQL} AND a.feed_id = ?2"))?.query_row(params![query, id.0], map)?,
    })
}

/// Unread articles across all feeds.
pub fn unread_count(conn: &Connection) -> Result<i64, DbError> {
    Ok(conn.query_row("SELECT COUNT(*) FROM articles WHERE read = 0", [], |r| r.get(0))?)
}

/// Article and unread counts of one view: all feeds, or one feed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ViewCounts {
    pub total: i64,
    pub unread: i64,
}

pub fn view_counts(conn: &Connection, feed: Option<FeedId>) -> Result<ViewCounts, DbError> {
    const SQL: &str = "SELECT COUNT(*), COALESCE(SUM(read = 0), 0) FROM articles";
    let map = |r: &rusqlite::Row<'_>| Ok(ViewCounts { total: r.get(0)?, unread: r.get(1)? });
    Ok(match feed {
        None => conn.prepare_cached(SQL)?.query_row([], map)?,
        Some(id) => conn.prepare_cached(&format!("{SQL} WHERE feed_id = ?1"))?.query_row(params![id.0], map)?,
    })
}

pub fn set_read(conn: &Connection, id: ArticleId, read: bool) -> Result<(), DbError> {
    conn.execute("UPDATE articles SET read = ?2 WHERE id = ?1", params![id.0, read])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::feeds::{self, tests::*};

    #[test]
    fn duplicates_are_ignored() {
        let mut c = conn();
        let id = feeds::subscribe(&mut c, &new_feed("https://a"), &[article("x", Some(1))], 0).unwrap();
        let n = insert_many(&c, id, &[article("x", Some(1)), article("y", Some(2))], 5).unwrap();
        assert_eq!(n, 1);
        assert_eq!(list_newest(&c, LIST_LIMIT, None).unwrap().len(), 2);
    }

    #[test]
    fn same_guid_in_different_feeds_is_kept() {
        let mut c = conn();
        feeds::subscribe(&mut c, &new_feed("https://a"), &[article("x", Some(1))], 0).unwrap();
        feeds::subscribe(&mut c, &new_feed("https://b"), &[article("x", Some(1))], 0).unwrap();
        assert_eq!(list_newest(&c, LIST_LIMIT, None).unwrap().len(), 2);
    }

    #[test]
    fn read_state_survives_reinsert() {
        let mut c = conn();
        let id = feeds::subscribe(&mut c, &new_feed("https://a"), &[article("x", Some(1))], 0).unwrap();
        let row = &list_newest(&c, LIST_LIMIT, None).unwrap()[0];
        set_read(&c, row.id, true).unwrap();
        insert_many(&c, id, &[article("x", Some(1))], 9).unwrap();
        let rows = list_newest(&c, LIST_LIMIT, None).unwrap();
        assert_eq!(rows.len(), 1);
        assert!(rows[0].read);
    }

    #[test]
    fn ordering_falls_back_to_fetch_time() {
        let mut c = conn();
        let a = feeds::subscribe(&mut c, &new_feed("https://a"), &[], 0).unwrap();
        let b = feeds::subscribe(&mut c, &new_feed("https://b"), &[], 0).unwrap();
        insert_many(&c, a, &[article("old", Some(100))], 150).unwrap();
        insert_many(&c, b, &[article("undated", None)], 200).unwrap(); // sorts as 200
        insert_many(&c, a, &[article("new", Some(300))], 150).unwrap();
        let titles: Vec<_> =
            list_newest(&c, LIST_LIMIT, None).unwrap().into_iter().map(|r| r.title).collect();
        assert_eq!(titles, vec!["Title new", "Title undated", "Title old"]);
    }

    #[test]
    fn list_is_limited_to_newest() {
        let mut c = conn();
        let id = feeds::subscribe(&mut c, &new_feed("https://a"), &[], 0).unwrap();
        let many: Vec<_> = (0..LIST_LIMIT as i64 + 20)
            .map(|i| article(&i.to_string(), Some(i)))
            .collect();
        insert_many(&c, id, &many, 0).unwrap();
        let rows = list_newest(&c, LIST_LIMIT, None).unwrap();
        assert_eq!(rows.len(), LIST_LIMIT);
        assert_eq!(rows[0].sort_time, LIST_LIMIT as i64 + 19);
        assert_eq!(rows.last().unwrap().sort_time, 20);
    }

    #[test]
    fn list_includes_feed_title_and_untitled_fallback() {
        let mut c = conn();
        let mut untitled = article("u", Some(1));
        untitled.title = None;
        feeds::subscribe(&mut c, &new_feed("https://a"), &[untitled], 0).unwrap();
        let row = &list_newest(&c, LIST_LIMIT, None).unwrap()[0];
        assert_eq!(row.feed_title, "Feed https://a");
        assert_eq!(row.title, "(untitled)");
        assert!(!row.read);
    }

    #[test]
    fn filtered_list_contains_only_that_feed() {
        let mut c = conn();
        let a = feeds::subscribe(&mut c, &new_feed("https://a"), &[], 0).unwrap();
        let b = feeds::subscribe(&mut c, &new_feed("https://b"), &[], 0).unwrap();
        insert_many(&c, a, &[article("a1", Some(1)), article("a2", Some(3))], 0).unwrap();
        insert_many(&c, b, &[article("b1", Some(2))], 0).unwrap();
        let rows = list_newest(&c, LIST_LIMIT, Some(a)).unwrap();
        let titles: Vec<_> = rows.iter().map(|r| r.title.as_str()).collect();
        assert_eq!(titles, vec!["Title a2", "Title a1"]);
        assert!(rows.iter().all(|r| r.feed_id == a));
        assert_eq!(list_newest(&c, 1, Some(a)).unwrap().len(), 1);
        assert_eq!(list_newest(&c, LIST_LIMIT, None).unwrap().len(), 3);
    }

    #[test]
    fn unread_count_across_feeds() {
        let mut c = conn();
        feeds::subscribe(&mut c, &new_feed("https://a"), &[article("1", None), article("2", None)], 0).unwrap();
        feeds::subscribe(&mut c, &new_feed("https://b"), &[article("3", None)], 0).unwrap();
        assert_eq!(unread_count(&c).unwrap(), 3);
        let row = list_newest(&c, LIST_LIMIT, None).unwrap().remove(0);
        set_read(&c, row.id, true).unwrap();
        assert_eq!(unread_count(&c).unwrap(), 2);
    }

    #[test]
    fn view_counts_per_view() {
        let mut c = conn();
        let a = feeds::subscribe(&mut c, &new_feed("https://a"), &[article("1", Some(1)), article("2", Some(2))], 0)
            .unwrap();
        feeds::subscribe(&mut c, &new_feed("https://b"), &[article("3", Some(3))], 0).unwrap();
        assert_eq!(view_counts(&c, None).unwrap(), ViewCounts { total: 3, unread: 3 });
        assert_eq!(view_counts(&c, Some(a)).unwrap(), ViewCounts { total: 2, unread: 2 });
        let row = list_newest(&c, LIST_LIMIT, Some(a)).unwrap().remove(0);
        set_read(&c, row.id, true).unwrap();
        assert_eq!(view_counts(&c, Some(a)).unwrap(), ViewCounts { total: 2, unread: 1 });
        assert_eq!(view_counts(&c, None).unwrap(), ViewCounts { total: 3, unread: 2 });
        assert_eq!(view_counts(&c, Some(FeedId(999))).unwrap(), ViewCounts::default());
    }

    #[test]
    fn fts_query_quotes_every_word() {
        assert_eq!(fts_query("rust"), Some("\"rust\"*".into()));
        assert_eq!(fts_query("Rust  Survey"), Some("\"Rust\"* \"Survey\"*".into()));
        // Operators, parentheses, quotes, column filters and stars become plain words.
        assert_eq!(fts_query("\"c++\" OR ("), Some("\"c\"* \"OR\"*".into()));
        assert_eq!(fts_query("NOT a NEAR b"), Some("\"NOT\"* \"a\"* \"NEAR\"* \"b\"*".into()));
        assert_eq!(fts_query("title:foo* bar^"), Some("\"title\"* \"foo\"* \"bar\"*".into()));
        assert_eq!(fts_query("Café über"), Some("\"Café\"* \"über\"*".into()));
        // No words: no filtering.
        assert_eq!(fts_query(""), None);
        assert_eq!(fts_query("   "), None);
        assert_eq!(fts_query("\"()*:-"), None);
    }

    fn titled(guid: &str, title: &str, author: Option<&str>, at: i64) -> NewArticle {
        NewArticle { title: Some(title.into()), author: author.map(Into::into), ..article(guid, Some(at)) }
    }

    fn found(c: &Connection, input: &str, feed: Option<FeedId>) -> Vec<String> {
        let query = fts_query(input).unwrap();
        search(c, &query, feed, LIST_LIMIT).unwrap().into_iter().map(|r| r.title).collect()
    }

    #[test]
    fn search_matches_word_prefixes_in_any_field() {
        let mut c = conn();
        let mut blog = new_feed("https://blog");
        blog.meta.title = Some("Rust Blog".into());
        let a = feeds::subscribe(
            &mut c,
            &blog,
            &[titled("1", "Release notes", None, 1), titled("2", "Rust 2024 survey results", Some("Ann Lee"), 2)],
            0,
        )
        .unwrap();
        feeds::subscribe(
            &mut c,
            &new_feed("https://other"),
            &[titled("3", "Trust survey", None, 3), titled("4", "Café Culture", None, 4)],
            0,
        )
        .unwrap();

        // Any order, newest first.
        assert_eq!(found(&c, "survey rust", None), vec!["Rust 2024 survey results"]);
        // Prefixes; "rust" is not a prefix of "Trust".
        assert_eq!(found(&c, "rust surv", None), vec!["Rust 2024 survey results"]);
        assert_eq!(found(&c, "surv", None), vec!["Trust survey", "Rust 2024 survey results"]);
        // Across fields: feed title and author.
        assert_eq!(found(&c, "rust release", None), vec!["Release notes"]);
        assert_eq!(found(&c, "ann", None), vec!["Rust 2024 survey results"]);
        // Case and accents.
        assert_eq!(found(&c, "CAFE", None), vec!["Café Culture"]);
        // Feed scope.
        assert_eq!(found(&c, "survey", Some(a)), vec!["Rust 2024 survey results"]);
        // Hostile input runs without error.
        assert_eq!(found(&c, "\"c++\" OR (", None), Vec::<String>::new());
        // Limit keeps the newest.
        let query = fts_query("survey").unwrap();
        assert_eq!(search(&c, &query, None, 1).unwrap()[0].title, "Trust survey");
    }

    #[test]
    fn search_counts_per_view() {
        let mut c = conn();
        let a = feeds::subscribe(&mut c, &new_feed("https://a"), &[titled("1", "rust one", None, 1)], 0).unwrap();
        feeds::subscribe(&mut c, &new_feed("https://b"), &[titled("2", "rust two", None, 2), titled("3", "go", None, 3)], 0)
            .unwrap();
        let q = fts_query("rust").unwrap();
        assert_eq!(search_counts(&c, &q, None).unwrap(), ViewCounts { total: 2, unread: 2 });
        let row = search(&c, &q, Some(a), LIST_LIMIT).unwrap().remove(0);
        set_read(&c, row.id, true).unwrap();
        assert_eq!(search_counts(&c, &q, None).unwrap(), ViewCounts { total: 2, unread: 1 });
        assert_eq!(search_counts(&c, &q, Some(a)).unwrap(), ViewCounts { total: 1, unread: 0 });
    }
}
