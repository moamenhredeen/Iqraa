//! Plain data types shared by storage, fetching and UI.

/// Database id of a feed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FeedId(pub i64);

/// Database id of an article.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ArticleId(pub i64);

/// Current time as Unix seconds (UTC).
pub fn now() -> i64 {
    chrono::Utc::now().timestamp()
}

/// A feed that is due for fetching, with the validators of the last response.
#[derive(Debug, Clone)]
pub struct FeedToFetch {
    pub id: FeedId,
    pub url: String,
    pub etag: Option<String>,
    pub last_modified: Option<String>,
    /// Feed title (or URL when untitled), for notifications.
    pub title: String,
}

/// Feed-level metadata taken from a successful fetch.
#[derive(Debug, Clone, Default)]
pub struct FeedMeta {
    pub title: Option<String>,
    pub site_url: Option<String>,
    pub etag: Option<String>,
    pub last_modified: Option<String>,
}

/// An article parsed from a feed, not yet stored.
#[derive(Debug, Clone, PartialEq)]
pub struct NewArticle {
    pub guid: String,
    pub title: Option<String>,
    pub url: Option<String>,
    pub author: Option<String>,
    pub published_at: Option<i64>,
}

/// A row of the article list.
#[derive(Debug, Clone, PartialEq)]
pub struct ArticleRow {
    pub id: ArticleId,
    pub feed_id: FeedId,
    pub feed_title: String,
    pub title: String,
    pub url: Option<String>,
    /// `published_at`, falling back to `fetched_at`.
    pub sort_time: i64,
    pub read: bool,
}

/// A feed with its unread count (feed picker).
#[derive(Debug, Clone, PartialEq)]
pub struct FeedSummary {
    pub id: FeedId,
    pub title: String,
    pub unread: i64,
}
