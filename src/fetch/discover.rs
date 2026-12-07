//! Checking a user-entered URL for the Add feed flow: direct feed, or feed
//! autodiscovery from an HTML page's `<link rel="alternate">` elements.

use url::Url;

use super::{Conditional, FetchError, ParsedFeed, get, parse_feed};

const FEED_TYPES: &[&str] =
    &["application/rss+xml", "application/atom+xml", "application/feed+json"];

/// Feed URLs advertised by an HTML page, resolved against `base`, deduplicated,
/// in document order.
pub fn discover(html: &str, base: &Url) -> Vec<Url> {
    let document = scraper::Html::parse_document(html);
    let selector = scraper::Selector::parse("link[rel][href][type]").expect("valid selector");
    let mut found: Vec<Url> = Vec::new();
    for link in document.select(&selector) {
        let attr = |name| link.value().attr(name).unwrap_or("");
        let is_alternate =
            attr("rel").split_ascii_whitespace().any(|r| r.eq_ignore_ascii_case("alternate"));
        let mime = attr("type").split(';').next().unwrap_or("").trim().to_ascii_lowercase();
        if !is_alternate || !FEED_TYPES.contains(&mime.as_str()) {
            continue;
        }
        if let Ok(url) = base.join(attr("href").trim())
            && !found.contains(&url)
        {
            found.push(url);
        }
    }
    found
}

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum CheckError {
    #[error("invalid URL")]
    InvalidUrl,
    #[error("no feed found on this page")]
    NoFeedFound,
    #[error("this address is not a feed")]
    NotAFeed,
    #[error(transparent)]
    Fetch(#[from] FetchError),
}

/// A feed ready to subscribe to.
#[derive(Debug, Clone)]
pub struct Candidate {
    /// URL the feed was actually served from (after redirects).
    pub url: String,
    pub parsed: ParsedFeed,
}

impl Candidate {
    pub fn title(&self) -> &str {
        self.parsed.meta.title.as_deref().unwrap_or(&self.url)
    }
}

#[derive(Debug, Clone)]
pub enum Checked {
    Feed(Candidate),
    /// The page advertises several feeds; the user picks one.
    Choose(Vec<Url>),
}

/// Turns user input into an http(s) URL, adding `https://` when no scheme is given.
pub fn normalize(input: &str) -> Result<Url, CheckError> {
    let input = input.trim();
    if input.is_empty() {
        return Err(CheckError::InvalidUrl);
    }
    let with_scheme =
        if input.contains("://") { input.to_owned() } else { format!("https://{input}") };
    let url = Url::parse(&with_scheme).map_err(|_| CheckError::InvalidUrl)?;
    match url.scheme() {
        "http" | "https" if url.host().is_some() => Ok(url),
        _ => Err(CheckError::InvalidUrl),
    }
}

async fn fetch_fresh(client: &reqwest::Client, url: &str) -> Result<super::Response, CheckError> {
    match get(client, url, None, None).await? {
        Conditional::Fresh(resp) => Ok(resp),
        // Cannot happen without validators; treat as an unusable answer.
        Conditional::NotModified => Err(CheckError::NotAFeed),
    }
}

fn candidate(resp: super::Response, parsed: ParsedFeed) -> Candidate {
    let mut parsed = parsed;
    parsed.meta.etag = resp.etag;
    parsed.meta.last_modified = resp.last_modified;
    Candidate { url: resp.final_url.to_string(), parsed }
}

fn looks_like_html(resp: &super::Response) -> bool {
    if resp.content_type.as_deref().is_some_and(|ct| ct.to_ascii_lowercase().contains("html")) {
        return true;
    }
    let head = String::from_utf8_lossy(&resp.body[..resp.body.len().min(512)]).to_ascii_lowercase();
    let head = head.trim_start();
    head.starts_with("<!doctype html") || head.starts_with("<html")
}

/// Checks what the user entered: a feed, or a page advertising feeds.
pub async fn check_input(client: &reqwest::Client, input: &str) -> Result<Checked, CheckError> {
    let url = normalize(input)?;
    let resp = fetch_fresh(client, url.as_str()).await?;

    if let Ok(parsed) = parse_feed(&resp.body, resp.final_url.as_str()) {
        return Ok(Checked::Feed(candidate(resp, parsed)));
    }
    if !looks_like_html(&resp) {
        return Err(CheckError::NotAFeed);
    }

    let mut found = discover(&String::from_utf8_lossy(&resp.body), &resp.final_url);
    match found.len() {
        0 => Err(CheckError::NoFeedFound),
        1 => check_feed(client, found.remove(0).as_str()).await.map(Checked::Feed),
        _ => Ok(Checked::Choose(found)),
    }
}

/// Checks a URL that must itself be a feed (no further discovery).
pub async fn check_feed(client: &reqwest::Client, url: &str) -> Result<Candidate, CheckError> {
    let resp = fetch_fresh(client, url).await?;
    match parse_feed(&resp.body, resp.final_url.as_str()) {
        Ok(parsed) => Ok(candidate(resp, parsed)),
        Err(_) => Err(CheckError::NotAFeed),
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_server::{Reply, serve};
    use super::*;
    use crate::fetch::client;

    fn base() -> Url {
        Url::parse("https://blog.example/posts/").unwrap()
    }

    #[test]
    fn finds_no_feeds() {
        let html = r#"<html><head><link rel="stylesheet" href="s.css" type="text/css"></head></html>"#;
        assert!(discover(html, &base()).is_empty());
    }

    #[test]
    fn finds_one_feed_and_resolves_relative_href() {
        let html = r#"<html><head>
            <link rel="alternate" type="application/rss+xml" href="/feed.xml" title="RSS">
        </head><body></body></html>"#;
        assert_eq!(discover(html, &base()), vec![Url::parse("https://blog.example/feed.xml").unwrap()]);
    }

    #[test]
    fn finds_several_feeds_deduplicated() {
        let html = r#"<html><head>
            <link rel="alternate" type="application/rss+xml" href="https://blog.example/rss">
            <link rel="Alternate" type="application/atom+xml; charset=utf-8" href="atom.xml">
            <link rel="alternate" type="application/feed+json" href="/feed.json">
            <link rel="alternate" type="application/rss+xml" href="https://blog.example/rss">
            <link rel="alternate" type="text/html" hreflang="de" href="/de/">
        </head></html>"#;
        let found: Vec<String> = discover(html, &base()).into_iter().map(String::from).collect();
        assert_eq!(
            found,
            vec![
                "https://blog.example/rss",
                "https://blog.example/posts/atom.xml",
                "https://blog.example/feed.json"
            ]
        );
    }

    #[test]
    fn normalize_adds_scheme_and_rejects_garbage() {
        assert_eq!(normalize("example.com/feed.xml").unwrap().as_str(), "https://example.com/feed.xml");
        assert_eq!(normalize(" http://x.org ").unwrap().as_str(), "http://x.org/");
        assert_eq!(normalize(""), Err(CheckError::InvalidUrl));
        assert_eq!(normalize("ftp://x.org/feed"), Err(CheckError::InvalidUrl));
    }

    const RSS: &str = r#"<rss version="2.0"><channel><title>T</title>
        <item><title>a</title><link>https://x/a</link></item></channel></rss>"#;

    #[tokio::test]
    async fn check_input_direct_feed() {
        let server = serve(|_| Reply::ok(RSS).content_type("application/rss+xml")).await;
        let Checked::Feed(c) = check_input(&client(), &server.url("/feed")).await.unwrap() else {
            panic!("expected feed");
        };
        assert_eq!(c.title(), "T");
        assert_eq!(c.parsed.articles.len(), 1);
    }

    #[tokio::test]
    async fn check_input_discovers_single_feed() {
        let server = serve(|req| {
            if req.starts_with("GET /feed") {
                Reply::ok(RSS)
            } else {
                Reply::ok(r#"<!DOCTYPE html><html><head><link rel="alternate" type="application/rss+xml" href="/feed"></head></html>"#)
                    .content_type("text/html")
            }
        })
        .await;
        let Checked::Feed(c) = check_input(&client(), &server.url("/")).await.unwrap() else {
            panic!("expected feed");
        };
        assert_eq!(c.url, server.url("/feed"));
    }

    #[tokio::test]
    async fn check_input_offers_choice() {
        let server = serve(|_| {
            Reply::ok(r#"<html><head>
                <link rel="alternate" type="application/rss+xml" href="/a">
                <link rel="alternate" type="application/atom+xml" href="/b"></head></html>"#)
            .content_type("text/html")
        })
        .await;
        let Checked::Choose(urls) = check_input(&client(), &server.url("/")).await.unwrap() else {
            panic!("expected choice");
        };
        assert_eq!(urls.len(), 2);
    }

    #[tokio::test]
    async fn check_input_errors() {
        let server = serve(|req| {
            if req.starts_with("GET /page") {
                Reply::ok("<html><head></head></html>").content_type("text/html")
            } else if req.starts_with("GET /png") {
                Reply::ok("\u{89}PNG").content_type("image/png")
            } else {
                Reply::status(404)
            }
        })
        .await;
        let c = client();
        assert_eq!(check_input(&c, &server.url("/page")).await.unwrap_err(), CheckError::NoFeedFound);
        assert_eq!(check_input(&c, &server.url("/png")).await.unwrap_err(), CheckError::NotAFeed);
        assert_eq!(
            check_input(&c, &server.url("/missing")).await.unwrap_err(),
            CheckError::Fetch(FetchError::Status(404))
        );
    }
}

/// Smoke test against real sites (network): `cargo test -- --ignored`.
#[cfg(test)]
mod network {
    use super::*;
    use crate::fetch::client;

    #[tokio::test]
    #[ignore = "needs network"]
    async fn real_sites() {
        let c = client();
        // direct feed
        let Checked::Feed(f) = check_input(&c, "https://blog.rust-lang.org/feed.xml").await.unwrap() else {
            panic!("expected a feed");
        };
        assert!(!f.parsed.articles.is_empty());
        println!("direct: {} ({} articles)", f.title(), f.parsed.articles.len());
        // site URL without scheme -> autodiscovery
        match check_input(&c, "this-week-in-rust.org").await.unwrap() {
            Checked::Feed(f) => println!("discovered: {} -> {}", f.title(), f.url),
            Checked::Choose(urls) => println!("choose among: {urls:?}"),
        }
    }
}
