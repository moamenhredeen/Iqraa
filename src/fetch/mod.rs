//! Feed fetching: HTTP with conditional requests, parsing, and the bounded
//! fetch pipeline that stores results.

pub mod discover;
#[cfg(test)]
mod test_server;

use std::sync::Arc;
use std::time::Duration;

use reqwest::header::{CONTENT_TYPE, ETAG, IF_MODIFIED_SINCE, IF_NONE_MATCH, LAST_MODIFIED};
use tokio::sync::Semaphore;

use crate::db::{Db, feeds};
use crate::model::{self, FeedId, FeedMeta, FeedToFetch, NewArticle};

/// Responses larger than this are rejected.
pub const MAX_BODY: usize = 10 * 1024 * 1024;

pub fn client() -> reqwest::Client {
    client_with(Duration::from_secs(10), Duration::from_secs(30))
}

pub fn client_with(connect: Duration, total: Duration) -> reqwest::Client {
    reqwest::Client::builder()
        .user_agent(concat!("Iqraa/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(connect)
        .timeout(total)
        .build()
        .expect("HTTP client configuration is valid")
}

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum FetchError {
    #[error("timed out")]
    Timeout,
    #[error("{0}")]
    Http(String),
    #[error("server returned HTTP {0}")]
    Status(u16),
    #[error("response larger than {} MB", MAX_BODY / 1024 / 1024)]
    TooLarge,
    #[error("not a valid feed: {0}")]
    Parse(String),
}

impl From<reqwest::Error> for FetchError {
    fn from(e: reqwest::Error) -> Self {
        if e.is_timeout() {
            return FetchError::Timeout;
        }
        // reqwest's top-level message is generic; include the cause chain.
        let mut msg = e.to_string();
        let mut source = std::error::Error::source(&e);
        while let Some(s) = source {
            msg.push_str(": ");
            msg.push_str(&s.to_string());
            source = s.source();
        }
        FetchError::Http(msg)
    }
}

/// A full HTTP response body plus what we need from its headers.
#[derive(Debug, Clone)]
pub struct Response {
    pub final_url: url::Url,
    pub content_type: Option<String>,
    pub body: Vec<u8>,
    pub etag: Option<String>,
    pub last_modified: Option<String>,
}

#[derive(Debug, Clone)]
pub enum Conditional {
    NotModified,
    Fresh(Response),
}

/// GET `url`, sending the given validators. Follows redirects; `final_url` is
/// where the content actually came from.
pub async fn get(
    client: &reqwest::Client,
    url: &str,
    etag: Option<&str>,
    last_modified: Option<&str>,
) -> Result<Conditional, FetchError> {
    get_capped(client, url, etag, last_modified, MAX_BODY).await
}

async fn get_capped(
    client: &reqwest::Client,
    url: &str,
    etag: Option<&str>,
    last_modified: Option<&str>,
    cap: usize,
) -> Result<Conditional, FetchError> {
    let mut req = client.get(url);
    if let Some(etag) = etag {
        req = req.header(IF_NONE_MATCH, etag);
    }
    if let Some(lm) = last_modified {
        req = req.header(IF_MODIFIED_SINCE, lm);
    }
    let mut resp = req.send().await?;

    let status = resp.status();
    if status == reqwest::StatusCode::NOT_MODIFIED {
        return Ok(Conditional::NotModified);
    }
    if !status.is_success() {
        return Err(FetchError::Status(status.as_u16()));
    }
    if resp.content_length().is_some_and(|len| len as usize > cap) {
        return Err(FetchError::TooLarge);
    }

    let header = |name| {
        resp.headers()
            .get(name)
            .and_then(|v: &reqwest::header::HeaderValue| v.to_str().ok())
            .map(str::to_owned)
    };
    let content_type = header(CONTENT_TYPE);
    let etag = header(ETAG);
    let last_modified = header(LAST_MODIFIED);
    let final_url = resp.url().clone();

    let mut body = Vec::new();
    while let Some(chunk) = resp.chunk().await? {
        if body.len() + chunk.len() > cap {
            return Err(FetchError::TooLarge);
        }
        body.extend_from_slice(&chunk);
    }

    Ok(Conditional::Fresh(Response { final_url, content_type, body, etag, last_modified }))
}

/// A parsed feed: feed-level metadata (title, site) and its entries.
#[derive(Debug, Clone)]
pub struct ParsedFeed {
    pub meta: FeedMeta,
    pub articles: Vec<NewArticle>,
}

/// Parses RSS, Atom or JSON Feed. Relative links resolve against `base_url`.
pub fn parse_feed(body: &[u8], base_url: &str) -> Result<ParsedFeed, FetchError> {
    let parser = feed_rs::parser::Builder::new()
        .base_uri(Some(base_url))
        // Leave missing ids empty; `guid_for` applies our own stable fallback
        // (feed-rs would otherwise fall back to a random UUID).
        .id_generator(|_, _, _| String::new())
        .build();
    let feed = parser.parse(body).map_err(|e| FetchError::Parse(e.to_string()))?;

    let title = feed.title.map(|t| t.content.trim().to_owned()).filter(|t| !t.is_empty());
    let site_url = feed
        .links
        .iter()
        .find(|l| l.rel.as_deref() != Some("self"))
        .map(|l| l.href.clone());

    let articles = feed
        .entries
        .into_iter()
        .map(|entry| {
            let title = entry
                .title
                .map(|t| t.content.trim().to_owned())
                .filter(|t| !t.is_empty());
            let url = entry
                .links
                .iter()
                .find(|l| matches!(l.rel.as_deref(), None | Some("alternate")))
                .or(entry.links.first())
                .map(|l| l.href.clone());
            let published_at = entry
                .published
                .as_ref()
                .or(entry.updated.as_ref())
                .map(|t| t.timestamp().as_second());
            let guid = guid_for(&entry.id, url.as_deref(), title.as_deref(), published_at);
            NewArticle {
                guid,
                title,
                url,
                author: entry.authors.first().and_then(|p| p.name.clone()),
                published_at,
            }
        })
        .collect();

    Ok(ParsedFeed { meta: FeedMeta { title, site_url, ..Default::default() }, articles })
}

/// Identity of an entry: feed-provided id, else its link, else a stable hash of
/// title and date.
fn guid_for(id: &str, link: Option<&str>, title: Option<&str>, published: Option<i64>) -> String {
    let id = id.trim();
    if !id.is_empty() {
        return id.to_owned();
    }
    if let Some(link) = link.filter(|l| !l.is_empty()) {
        return link.to_owned();
    }
    let mut key = String::from(title.unwrap_or(""));
    key.push('\u{1f}');
    if let Some(p) = published {
        key.push_str(&p.to_string());
    }
    format!("hash:{:016x}", fnv1a(key.as_bytes()))
}

/// FNV-1a 64: stable across builds and Rust versions (unlike `DefaultHasher`).
fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x100000001b3))
}

/// Result of fetching one feed: the number of new articles, or the error.
#[derive(Debug, Clone)]
pub struct FetchReport {
    pub feed_id: FeedId,
    pub result: Result<usize, String>,
}

/// Fetches feeds and stores results. Clones share one concurrency limit, so at
/// most `max_concurrent` requests are in flight across all callers.
#[derive(Clone)]
pub struct Fetcher {
    client: reqwest::Client,
    db: Db,
    limit: Arc<Semaphore>,
}

impl std::fmt::Debug for Fetcher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Fetcher")
    }
}

impl Fetcher {
    pub fn new(client: reqwest::Client, db: Db, max_concurrent: usize) -> Self {
        Self { client, db, limit: Arc::new(Semaphore::new(max_concurrent.max(1))) }
    }

    pub fn client(&self) -> &reqwest::Client {
        &self.client
    }

    /// Checks that `url` serves a feed (OPML import review). Shares the fetch
    /// concurrency limit with scheduled fetches.
    pub async fn check(self, url: String) -> Result<(), discover::CheckError> {
        let _permit = self.limit.acquire().await.expect("semaphore is never closed");
        discover::check_feed(&self.client, &url).await.map(|_| ())
    }

    /// Fetches one feed and records the outcome on it. Never fails: errors are
    /// stored on the feed and returned in the report.
    pub async fn fetch_and_store(self, feed: FeedToFetch) -> FetchReport {
        let response = {
            let _permit = self.limit.acquire().await.expect("semaphore is never closed");
            get(&self.client, &feed.url, feed.etag.as_deref(), feed.last_modified.as_deref())
                .await
        };
        let now = model::now();
        let id = feed.id;

        let outcome = match response {
            Ok(Conditional::NotModified) => Ok(None),
            Ok(Conditional::Fresh(resp)) => parse_feed(&resp.body, resp.final_url.as_str())
                .map(|parsed| {
                    let meta = FeedMeta {
                        etag: resp.etag,
                        last_modified: resp.last_modified,
                        ..parsed.meta
                    };
                    Some((meta, parsed.articles))
                }),
            Err(e) => Err(e),
        };

        let stored = match outcome {
            Ok(None) => self
                .db
                .call(move |c| feeds::record_not_modified(c, id, now).map(|()| 0))
                .await
                .map_err(|e| e.to_string()),
            Ok(Some((meta, articles))) => self
                .db
                .call(move |c| feeds::record_parsed(c, id, now, &meta, &articles))
                .await
                .map_err(|e| e.to_string()),
            Err(e) => {
                let msg = e.to_string();
                tracing::warn!(feed = %feed.url, error = %msg, "fetch failed");
                let record = msg.clone();
                if let Err(db_err) =
                    self.db.call(move |c| feeds::record_failure(c, id, now, &record)).await
                {
                    tracing::error!(error = %db_err, "could not record fetch failure");
                }
                Err(msg)
            }
        };

        FetchReport { feed_id: id, result: stored }
    }
}

#[cfg(test)]
mod tests {
    use super::test_server::{Reply, serve};
    use super::*;
    use crate::db::articles;

    const DEFAULT_CONCURRENT: usize = crate::config::DEFAULT_MAX_CONCURRENT as usize;

    const RSS: &str = r#"<?xml version="1.0"?>
<rss version="2.0"><channel>
  <title>Example RSS</title><link>https://example.com/</link>
  <item><title>First</title><link>https://example.com/1</link><guid>id-1</guid>
        <pubDate>Mon, 02 Jan 2023 10:00:00 GMT</pubDate></item>
  <item><title>No guid</title><link>/relative/2</link></item>
  <item><title>Bare</title><pubDate>Tue, 03 Jan 2023 10:00:00 GMT</pubDate></item>
</channel></rss>"#;

    const ATOM: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<feed xmlns="http://www.w3.org/2005/Atom">
  <title>Example Atom</title>
  <link href="https://atom.example/feed.xml" rel="self"/>
  <link href="https://atom.example/"/>
  <id>urn:feed</id><updated>2023-01-05T00:00:00Z</updated>
  <entry><title>Atom entry</title><id>urn:entry:1</id>
    <link href="https://atom.example/e1"/><updated>2023-01-04T12:00:00Z</updated>
    <author><name>Ada</name></author></entry>
</feed>"#;

    const JSON_FEED: &str = r#"{
  "version": "https://jsonfeed.org/version/1.1",
  "title": "Example JSON",
  "home_page_url": "https://json.example/",
  "items": [{"id": "j1", "url": "https://json.example/j1", "title": "Json item",
             "date_published": "2023-01-06T00:00:00Z"}]
}"#;

    #[test]
    fn parses_rss_with_guid_fallbacks() {
        let parsed = parse_feed(RSS.as_bytes(), "https://example.com/feed.xml").unwrap();
        assert_eq!(parsed.meta.title.as_deref(), Some("Example RSS"));
        assert_eq!(parsed.meta.site_url.as_deref(), Some("https://example.com/"));
        let a = &parsed.articles;
        assert_eq!(a.len(), 3);
        assert_eq!(a[0].guid, "id-1");
        assert_eq!(a[0].published_at, Some(1_672_653_600));
        // no guid -> link (resolved against the feed URL)
        assert_eq!(a[1].guid, "https://example.com/relative/2");
        assert_eq!(a[1].url.as_deref(), Some("https://example.com/relative/2"));
        assert_eq!(a[1].published_at, None);
        // no guid, no link -> stable hash of title + date
        assert!(a[2].guid.starts_with("hash:"));
        let again = parse_feed(RSS.as_bytes(), "https://example.com/feed.xml").unwrap();
        assert_eq!(again.articles[2].guid, a[2].guid);
    }

    #[test]
    fn parses_atom() {
        let parsed = parse_feed(ATOM.as_bytes(), "https://atom.example/feed.xml").unwrap();
        assert_eq!(parsed.meta.title.as_deref(), Some("Example Atom"));
        assert_eq!(parsed.meta.site_url.as_deref(), Some("https://atom.example/"));
        let e = &parsed.articles[0];
        assert_eq!(e.guid, "urn:entry:1");
        assert_eq!(e.author.as_deref(), Some("Ada"));
        assert_eq!(e.url.as_deref(), Some("https://atom.example/e1"));
        // no `published` -> `updated`
        assert_eq!(e.published_at, Some(1_672_833_600));
    }

    #[test]
    fn parses_json_feed() {
        let parsed = parse_feed(JSON_FEED.as_bytes(), "https://json.example/feed.json").unwrap();
        assert_eq!(parsed.meta.title.as_deref(), Some("Example JSON"));
        assert_eq!(parsed.articles[0].guid, "j1");
        assert_eq!(parsed.articles[0].title.as_deref(), Some("Json item"));
    }

    #[test]
    fn rejects_non_feed() {
        let err = parse_feed(b"<html><body>hi</body></html>", "https://x/").unwrap_err();
        assert!(matches!(err, FetchError::Parse(_)));
    }

    #[tokio::test]
    async fn ok_response_returns_body_and_validators() {
        let server = serve(|_| {
            Reply::ok(RSS)
                .header("ETag", "\"abc\"")
                .header("Last-Modified", "Mon, 02 Jan 2023 10:00:00 GMT")
        })
        .await;
        let Conditional::Fresh(resp) = get(&client(), &server.url("/feed"), None, None).await.unwrap()
        else {
            panic!("expected fresh response");
        };
        assert_eq!(resp.body, RSS.as_bytes());
        assert_eq!(resp.etag.as_deref(), Some("\"abc\""));
        assert!(resp.last_modified.is_some());
    }

    #[tokio::test]
    async fn sends_validators_and_handles_304() {
        let server = serve(|req| {
            if req.to_ascii_lowercase().contains("if-none-match: \"abc\"") {
                Reply::status(304)
            } else {
                Reply::ok(RSS)
            }
        })
        .await;
        let r = get(&client(), &server.url("/feed"), Some("\"abc\""), None).await.unwrap();
        assert!(matches!(r, Conditional::NotModified));
    }

    #[tokio::test]
    async fn server_error_is_reported() {
        let server = serve(|_| Reply::status(500)).await;
        let err = get(&client(), &server.url("/feed"), None, None).await.unwrap_err();
        assert_eq!(err, FetchError::Status(500));
    }

    #[tokio::test]
    async fn unresponsive_server_times_out() {
        let server = serve(|_| Reply::ok(RSS).delay(Duration::from_secs(5))).await;
        let client = client_with(Duration::from_millis(200), Duration::from_millis(300));
        let err = get(&client, &server.url("/feed"), None, None).await.unwrap_err();
        assert_eq!(err, FetchError::Timeout);
    }

    #[tokio::test]
    async fn oversized_body_is_rejected() {
        // declared too large
        let server = serve(|_| Reply::ok("x".repeat(2_000))).await;
        let err = get_capped(&client(), &server.url("/a"), None, None, 1_000).await.unwrap_err();
        assert_eq!(err, FetchError::TooLarge);
        // no Content-Length: cut off while streaming
        let server = serve(|_| Reply::ok("x".repeat(2_000)).without_length()).await;
        let err = get_capped(&client(), &server.url("/b"), None, None, 1_000).await.unwrap_err();
        assert_eq!(err, FetchError::TooLarge);
    }

    async fn db_with_feeds(urls: &[String]) -> (Db, Vec<FeedToFetch>) {
        let db = Db::open_in_memory().unwrap();
        let urls = urls.to_vec();
        db.call(move |c| {
            for url in &urls {
                feeds::subscribe(c, &feeds::NewFeed { url: url.clone(), meta: FeedMeta::default(), folder: None }, &[], 0)?;
            }
            Ok(())
        })
        .await
        .unwrap();
        let due = db.call(|c| feeds::due(c, 1_000_000, 1800)).await.unwrap();
        (db, due)
    }

    #[tokio::test]
    async fn pipeline_limits_concurrency_and_isolates_failures() {
        let server = serve(|req| {
            let reply = if req.starts_with("GET /broken") { Reply::status(500) } else { Reply::ok(RSS) };
            reply.delay(Duration::from_millis(150))
        })
        .await;
        let mut urls: Vec<String> = (0..9).map(|i| server.url(&format!("/ok{i}"))).collect();
        urls.push(server.url("/broken"));
        let (db, due) = db_with_feeds(&urls).await;
        assert_eq!(due.len(), 10);

        let fetcher = Fetcher::new(client(), db.clone(), DEFAULT_CONCURRENT);
        let reports = futures::future::join_all(
            due.into_iter().map(|f| fetcher.clone().fetch_and_store(f)),
        )
        .await;

        assert!(server.max_concurrent() <= DEFAULT_CONCURRENT, "max {}", server.max_concurrent());
        assert!(server.max_concurrent() >= 2, "requests should overlap");
        let failed: Vec<_> = reports.iter().filter(|r| r.result.is_err()).collect();
        assert_eq!(failed.len(), 1);
        assert_eq!(reports.iter().filter_map(|r| r.result.as_ref().ok()).sum::<usize>(), 9 * 3);

        let broken = failed[0].feed_id;
        let state = db.call(move |c| feeds::fetch_state(c, broken)).await.unwrap().unwrap();
        assert_eq!(state.0.as_deref(), Some("server returned HTTP 500"));
        assert_eq!(state.1, 1);
        assert!(state.2.is_some(), "failed feed still gets last_fetched_at");
        let rows = db.call(|c| articles::list_newest(c, 1000, None)).await.unwrap();
        assert_eq!(rows.len(), 27);
    }

    #[tokio::test]
    async fn refetch_does_not_duplicate() {
        let server = serve(|_| Reply::ok(RSS)).await;
        let (db, due) = db_with_feeds(&[server.url("/feed")]).await;
        let fetcher = Fetcher::new(client(), db.clone(), DEFAULT_CONCURRENT);
        let first = fetcher.clone().fetch_and_store(due[0].clone()).await;
        let second = fetcher.fetch_and_store(due[0].clone()).await;
        assert_eq!(first.result, Ok(3));
        assert_eq!(second.result, Ok(0));
    }

    #[tokio::test]
    async fn configured_concurrency_is_respected() {
        let server = serve(|_| Reply::ok(RSS).delay(Duration::from_millis(100))).await;
        let urls: Vec<String> = (0..10).map(|i| server.url(&format!("/f{i}"))).collect();
        let (db, due) = db_with_feeds(&urls).await;
        let fetcher = Fetcher::new(client(), db, 2);
        futures::future::join_all(due.into_iter().map(|f| fetcher.clone().fetch_and_store(f))).await;
        assert_eq!(server.max_concurrent(), 2);
    }
}
