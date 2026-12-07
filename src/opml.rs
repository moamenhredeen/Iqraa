//! Lenient OPML reader and OPML 2.0 writer (on `quick-xml`).
//!
//! Reading accepts what real-world readers export: outlines with only `title`
//! or only `text`, any attribute case, arbitrary nesting. Folders are outlines
//! without `xmlUrl`; nested folder names are joined with " / ".

use quick_xml::events::{BytesDecl, BytesEnd, BytesStart, BytesText, Event};
use quick_xml::{Reader, Writer};

/// A feed found in an OPML file.
#[derive(Debug, Clone, PartialEq)]
pub struct OpmlFeed {
    pub url: String,
    pub title: Option<String>,
    pub site_url: Option<String>,
    pub folder: Option<String>,
}

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum OpmlError {
    #[error("the file is not an OPML document")]
    NotOpml,
    #[error("the file is not valid XML: {0}")]
    Xml(String),
}

/// Folder separator for nested folders.
pub const FOLDER_SEPARATOR: &str = " / ";

/// Outline attributes we care about, matched case-insensitively.
#[derive(Default)]
struct Attrs {
    xml_url: Option<String>,
    html_url: Option<String>,
    title: Option<String>,
    text: Option<String>,
}

fn non_empty(s: String) -> Option<String> {
    let t = s.trim();
    (!t.is_empty()).then(|| t.to_owned())
}

fn read_attrs(e: &BytesStart<'_>) -> Result<Attrs, OpmlError> {
    let mut attrs = Attrs::default();
    for attr in e.attributes() {
        let attr = attr.map_err(|err| OpmlError::Xml(err.to_string()))?;
        let key = attr.key.local_name().as_ref().to_ascii_lowercase();
        let value = attr
            .normalized_value(quick_xml::XmlVersion::Implicit1_0)
            .map_err(|err| OpmlError::Xml(err.to_string()))?
            .into_owned();
        match key.as_str() {
            "xmlurl" => attrs.xml_url = non_empty(value),
            "htmlurl" => attrs.html_url = non_empty(value),
            "title" => attrs.title = non_empty(value),
            "text" => attrs.text = non_empty(value),
            _ => {}
        }
    }
    Ok(attrs)
}

/// Parses an OPML document into its feeds, in document order.
pub fn parse(xml: &str) -> Result<Vec<OpmlFeed>, OpmlError> {
    let mut reader = Reader::from_str(xml);
    let mut feeds = Vec::new();
    // One entry per open <outline>: Some(name) for folders, None for feed outlines
    // (whose children are ignored but still need balanced popping).
    let mut stack: Vec<Option<String>> = Vec::new();
    let (mut saw_opml, mut saw_body) = (false, false);

    loop {
        let event = reader.read_event().map_err(|e| OpmlError::Xml(e.to_string()))?;
        let (start, empty) = match &event {
            Event::Start(e) => (Some(e), false),
            Event::Empty(e) => (Some(e), true),
            Event::End(e) => {
                if e.local_name().as_ref().eq_ignore_ascii_case("outline") {
                    stack.pop();
                }
                continue;
            }
            Event::Eof => break,
            _ => continue,
        };
        let Some(e) = start else { continue };
        let name = e.local_name();
        let name = name.as_ref();
        if name.eq_ignore_ascii_case("opml") {
            saw_opml = true;
        } else if name.eq_ignore_ascii_case("body") {
            saw_body = true;
        } else if name.eq_ignore_ascii_case("outline") {
            let attrs = read_attrs(e)?;
            match attrs.xml_url {
                Some(url) => {
                    let folders: Vec<&str> = stack.iter().flatten().map(String::as_str).collect();
                    feeds.push(OpmlFeed {
                        url,
                        title: attrs.title.or(attrs.text),
                        site_url: attrs.html_url,
                        folder: (!folders.is_empty()).then(|| folders.join(FOLDER_SEPARATOR)),
                    });
                    if !empty {
                        stack.push(None);
                    }
                }
                None if !empty => stack.push(Some(attrs.title.or(attrs.text).unwrap_or_else(|| "Untitled".into()))),
                None => {} // empty folder
            }
        }
    }

    if !saw_opml || !saw_body {
        return Err(OpmlError::NotOpml);
    }
    Ok(feeds)
}

/// Whether an OPML feed URL can be subscribed: http(s) with a host.
pub fn is_valid_feed_url(url: &str) -> bool {
    url::Url::parse(url.trim()).is_ok_and(|u| matches!(u.scheme(), "http" | "https") && u.host().is_some())
}

/// A feed to export.
#[derive(Debug, Clone, PartialEq)]
pub struct ExportFeed {
    pub url: String,
    pub title: Option<String>,
    pub site_url: Option<String>,
    pub folder: Option<String>,
}

fn feed_outline(f: &ExportFeed) -> BytesStart<'_> {
    let title = f.title.as_deref().unwrap_or(&f.url);
    let mut e = BytesStart::new("outline");
    e.push_attribute(("type", "rss"));
    e.push_attribute(("text", title));
    e.push_attribute(("title", title));
    e.push_attribute(("xmlUrl", f.url.as_str()));
    if let Some(site) = &f.site_url {
        e.push_attribute(("htmlUrl", site.as_str()));
    }
    e
}

/// Writes an OPML 2.0 document. Feeds with a folder are grouped under one
/// outline per folder (sorted case-insensitively), after the top-level feeds.
pub fn write(feeds: &[ExportFeed], created: chrono::DateTime<chrono::Utc>) -> String {
    let mut w = Writer::new_with_indent(Vec::new(), b' ', 2);
    // Writing into a Vec cannot fail.
    let mut put = |event: Event<'_>| w.write_event(event).expect("write to memory");

    put(Event::Decl(BytesDecl::new("1.0", Some("UTF-8"), None)));
    let mut opml = BytesStart::new("opml");
    opml.push_attribute(("version", "2.0"));
    put(Event::Start(opml));
    put(Event::Start(BytesStart::new("head")));
    put(Event::Start(BytesStart::new("title")));
    put(Event::Text(BytesText::new("Iqraa feeds")));
    put(Event::End(BytesEnd::new("title")));
    put(Event::Start(BytesStart::new("dateCreated")));
    put(Event::Text(BytesText::new(&created.to_rfc2822())));
    put(Event::End(BytesEnd::new("dateCreated")));
    put(Event::End(BytesEnd::new("head")));
    put(Event::Start(BytesStart::new("body")));

    for f in feeds.iter().filter(|f| f.folder.is_none()) {
        put(Event::Empty(feed_outline(f)));
    }
    let mut folders: Vec<&str> = feeds.iter().filter_map(|f| f.folder.as_deref()).collect();
    folders.sort_by_key(|f| f.to_lowercase());
    folders.dedup();
    for folder in folders {
        let mut e = BytesStart::new("outline");
        e.push_attribute(("text", folder));
        e.push_attribute(("title", folder));
        put(Event::Start(e));
        for f in feeds.iter().filter(|f| f.folder.as_deref() == Some(folder)) {
            put(Event::Empty(feed_outline(f)));
        }
        put(Event::End(BytesEnd::new("outline")));
    }

    put(Event::End(BytesEnd::new("body")));
    put(Event::End(BytesEnd::new("opml")));
    String::from_utf8(w.into_inner()).expect("quick-xml writes UTF-8")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feed(url: &str, title: Option<&str>, folder: Option<&str>) -> OpmlFeed {
        OpmlFeed { url: url.into(), title: title.map(Into::into), site_url: None, folder: folder.map(Into::into) }
    }

    #[test]
    fn parses_flat_and_nested() {
        let xml = r#"<?xml version="1.0"?>
<opml version="2.0"><head><title>x</title></head><body>
  <outline type="rss" text="Top" xmlUrl="https://top.example/feed" htmlUrl="https://top.example/"/>
  <outline text="Tech">
    <outline text="Rust">
      <outline text="Rust Blog" xmlUrl="https://blog.rust-lang.org/feed.xml"/>
    </outline>
    <outline title="Only title" xmlUrl="https://t.example/rss"/>
  </outline>
  <outline text="Empty folder"/>
</body></opml>"#;
        let feeds = parse(xml).unwrap();
        assert_eq!(
            feeds,
            vec![
                OpmlFeed {
                    url: "https://top.example/feed".into(),
                    title: Some("Top".into()),
                    site_url: Some("https://top.example/".into()),
                    folder: None
                },
                feed("https://blog.rust-lang.org/feed.xml", Some("Rust Blog"), Some("Tech / Rust")),
                feed("https://t.example/rss", Some("Only title"), Some("Tech")),
            ]
        );
    }

    #[test]
    fn attributes_case_insensitive_and_unescaped() {
        let xml = r#"<opml><body><outline TEXT="A &amp; B" XMLURL="https://x.example/?a=1&amp;b=2"/></body></opml>"#;
        let feeds = parse(xml).unwrap();
        assert_eq!(feeds[0].title.as_deref(), Some("A & B"));
        assert_eq!(feeds[0].url, "https://x.example/?a=1&b=2");
    }

    #[test]
    fn feed_outline_children_do_not_become_folders() {
        let xml = r#"<opml><body><outline text="F" xmlUrl="https://f.example/"><outline text="x"/></outline>
            <outline text="G" xmlUrl="https://g.example/"/></body></opml>"#;
        let feeds = parse(xml).unwrap();
        assert_eq!(feeds[1].folder, None);
    }

    #[test]
    fn feed_url_validity() {
        assert!(is_valid_feed_url("https://x.example/feed"));
        assert!(is_valid_feed_url(" http://x.example "));
        assert!(!is_valid_feed_url("ftp://x.example/feed"));
        assert!(!is_valid_feed_url("not a url"));
        assert!(!is_valid_feed_url("https://"));
    }

    #[test]
    fn rejects_non_opml_and_broken_xml() {
        assert_eq!(parse("<rss><channel/></rss>"), Err(OpmlError::NotOpml));
        assert_eq!(parse("just text"), Err(OpmlError::NotOpml));
        assert!(matches!(parse("<opml><body><outline></body></opml>"), Err(OpmlError::Xml(_))));
    }

    fn export(url: &str, title: Option<&str>, site: Option<&str>, folder: Option<&str>) -> ExportFeed {
        ExportFeed {
            url: url.into(),
            title: title.map(Into::into),
            site_url: site.map(Into::into),
            folder: folder.map(Into::into),
        }
    }

    #[test]
    fn writes_grouped_document() {
        let feeds = vec![
            export("https://b.example/", Some("B"), None, Some("rust")),
            export("https://top.example/", Some("Top <1>"), Some("https://top.example/site"), None),
            export("https://a.example/", None, None, Some("Apps")),
        ];
        let xml = write(&feeds, chrono::DateTime::from_timestamp(0, 0).unwrap());
        assert!(xml.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>"));
        assert!(xml.contains("<opml version=\"2.0\">"));
        assert!(xml.contains("<title>Iqraa feeds</title>"));
        assert!(xml.contains("Top &lt;1&gt;"));
        // top-level first, then folders sorted case-insensitively ("Apps" before "rust")
        let top = xml.find("top.example").unwrap();
        let apps = xml.find("text=\"Apps\"").unwrap();
        let rust = xml.find("text=\"rust\"").unwrap();
        assert!(top < apps && apps < rust);
        // untitled feed uses its URL as title
        assert!(xml.contains("title=\"https://a.example/\""));
    }

    #[test]
    fn round_trip() {
        let feeds = vec![
            export("https://top.example/", Some("Top & co"), Some("https://top.example/site"), None),
            export("https://b.example/", Some("B"), None, Some("Tech / Rust")),
        ];
        let parsed = parse(&write(&feeds, chrono::Utc::now())).unwrap();
        let back: Vec<_> = parsed
            .into_iter()
            .map(|f| export(&f.url, f.title.as_deref(), f.site_url.as_deref(), f.folder.as_deref()))
            .collect();
        assert_eq!(back, feeds);
    }
}
