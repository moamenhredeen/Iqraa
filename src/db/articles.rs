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

/// The newest `limit` articles, newest first: across all feeds, or of one feed.
pub fn list_newest(
    conn: &Connection,
    limit: usize,
    feed: Option<FeedId>,
) -> Result<Vec<ArticleRow>, DbError> {
    const SELECT: &str = "SELECT a.id, a.feed_id, COALESCE(f.title, f.url), COALESCE(a.title, '(untitled)'),
                a.url, COALESCE(a.published_at, a.fetched_at), a.read
         FROM articles a JOIN feeds f ON f.id = a.feed_id";
    const ORDER: &str = "ORDER BY COALESCE(a.published_at, a.fetched_at) DESC, a.id DESC LIMIT ?1";
    // Two statements rather than `?2 IS NULL OR ...`, so each can use its index.
    let (mut stmt, feed_id) = match feed {
        None => (conn.prepare_cached(&format!("{SELECT} {ORDER}"))?, None),
        Some(id) => (conn.prepare_cached(&format!("{SELECT} WHERE a.feed_id = ?2 {ORDER}"))?, Some(id.0)),
    };
    let map_row = |r: &rusqlite::Row<'_>| {
        Ok(ArticleRow {
            id: ArticleId(r.get(0)?),
            feed_id: FeedId(r.get(1)?),
            feed_title: r.get(2)?,
            title: r.get(3)?,
            url: r.get(4)?,
            sort_time: r.get(5)?,
            read: r.get(6)?,
        })
    };
    let rows = match feed_id {
        None => stmt.query_map(params![limit as i64], map_row)?.collect::<Result<_, _>>()?,
        Some(id) => stmt.query_map(params![limit as i64, id], map_row)?.collect::<Result<_, _>>()?,
    };
    Ok(rows)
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
}
