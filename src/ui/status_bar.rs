//! Zed-style status bar: view counts and position on the left, a transient
//! message in the center, fetch status and the palette key hint on the right.

use iced::widget::{column, container, row, space, text, tooltip};
use iced::{Element, Fill, Theme};

use super::style;
use crate::app::Message;
use crate::db::articles::ViewCounts;

/// Total height, including the 1 px border line on top.
pub const HEIGHT: f32 = 30.0;
const BAR_HEIGHT: f32 = HEIGHT - 1.0;
const TEXT_SIZE: u32 = 12;
/// Failing feeds listed in the tooltip before "+N more".
const TOOLTIP_FEEDS: usize = 10;

fn plural(n: i64, one: &str, many: &str) -> String {
    if n == 1 { format!("1 {one}") } else { format!("{n} {many}") }
}

/// What the counts are counting: the view's articles, or search matches.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Counted {
    Articles,
    Matches,
}

/// "12 unread · 340 articles", or "12 unread · 500 of 1234 articles" when the
/// list shows fewer articles than the view has; "2 unread · 37 matches" while
/// searching.
pub fn counts_label(counts: ViewCounts, listed: usize, counted: Counted) -> String {
    let (one, many) = match counted {
        Counted::Articles => ("article", "articles"),
        Counted::Matches => ("match", "matches"),
    };
    let listed = listed as i64;
    let items = if counts.total > listed {
        format!("{listed} of {} {many}", counts.total)
    } else {
        plural(counts.total, one, many)
    };
    format!("{} unread \u{00B7} {items}", counts.unread)
}

/// "14/340" for the selected index (0-based) among `listed` articles.
pub fn position_label(selected: usize, listed: usize) -> String {
    format!("{}/{listed}", selected + 1)
}

/// "Updated 5 min ago" and friends; "Never updated" without a successful fetch.
pub fn updated_label(last_success: Option<i64>, now: i64) -> String {
    let Some(at) = last_success else {
        return "Never updated".into();
    };
    let secs = (now - at).max(0);
    match secs {
        s if s < 60 => "Updated just now".into(),
        s if s < 3600 => format!("Updated {} min ago", s / 60),
        s if s < 86_400 => format!("Updated {} h ago", s / 3600),
        s => format!("Updated {} d ago", s / 86_400),
    }
}

/// "Fetching 3/12…" while fetching, otherwise the last-update label.
pub fn fetch_label(progress: Option<(usize, usize)>, last_success: Option<i64>, now: i64) -> String {
    match progress {
        Some((done, started)) => format!("Fetching {done}/{started}\u{2026}"),
        None => updated_label(last_success, now),
    }
}

/// "1 feed failed" / "N feeds failed".
pub fn failed_label(n: usize) -> String {
    format!("{} failed", plural(n as i64, "feed", "feeds"))
}

/// One "Title: error" line per failing feed, at most 10, then "+N more".
pub fn failed_tooltip(failing: &[(String, String)]) -> String {
    let mut lines: Vec<String> =
        failing.iter().take(TOOLTIP_FEEDS).map(|(title, error)| format!("{title}: {error}")).collect();
    if failing.len() > TOOLTIP_FEEDS {
        lines.push(format!("+{} more", failing.len() - TOOLTIP_FEEDS));
    }
    lines.join("\n")
}

/// What the status bar shows; every label is already formatted.
pub struct StatusView<'a> {
    /// Counts of the current view (None with no feeds).
    pub counts: Option<String>,
    /// Selected position ("14/340").
    pub position: Option<String>,
    pub message: Option<&'a str>,
    /// Fetch progress or last update (None with no feeds).
    pub fetch: Option<String>,
    /// Feeds whose last fetch failed: (title, error).
    pub failing: &'a [(String, String)],
    /// Display of the `palette.open` key; empty hides the hint.
    pub palette_key: String,
}

fn muted<'a>(label: impl text::IntoFragment<'a>) -> text::Text<'a, Theme> {
    text(label).size(TEXT_SIZE).style(|t: &Theme| text::Style { color: Some(style::bar_muted(t)) })
}

pub fn view(status: StatusView<'_>) -> Element<'_, Message> {
    let mut left = row![].spacing(16).align_y(iced::Center);
    if let Some(counts) = status.counts {
        left = left.push(muted(counts));
    }
    if let Some(position) = status.position {
        left = left.push(muted(position));
    }

    let center: Element<'_, Message> = match status.message {
        Some(message) => text(message)
            .size(TEXT_SIZE)
            .style(|t: &Theme| text::Style { color: Some(style::text_alpha(t, 0.85)) })
            .into(),
        None => space().into(),
    };

    let mut right = row![].spacing(16).align_y(iced::Center);
    if !status.failing.is_empty() {
        let label = text(failed_label(status.failing.len()))
            .size(TEXT_SIZE)
            .style(|t: &Theme| text::Style { color: Some(t.extended_palette().danger.base.color) });
        let details = container(text(failed_tooltip(status.failing)).size(12))
            .padding([4, 8])
            .max_width(480)
            .style(container::rounded_box);
        right = right.push(tooltip(label, details, tooltip::Position::Top));
    }
    if let Some(fetch) = status.fetch {
        right = right.push(muted(fetch));
    }
    if !status.palette_key.is_empty() {
        let key = text(status.palette_key)
            .size(TEXT_SIZE)
            .style(|t: &Theme| text::Style { color: Some(style::text_alpha(t, 0.75)) });
        right = right.push(row![key, muted("Commands")].spacing(6));
    }

    let bar = container(
        row![left, space().width(Fill), center, space().width(Fill), right]
            .height(BAR_HEIGHT)
            .align_y(iced::Center),
    )
    .padding([0, 12])
    .width(Fill)
    .style(style::bar);
    column![style::bar_rule(), bar].width(Fill).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts() {
        assert_eq!(counts_label(ViewCounts { total: 340, unread: 12 }, 340, Counted::Articles), "12 unread \u{00B7} 340 articles");
        assert_eq!(counts_label(ViewCounts { total: 20, unread: 3 }, 20, Counted::Articles), "3 unread \u{00B7} 20 articles");
        assert_eq!(counts_label(ViewCounts { total: 1, unread: 0 }, 1, Counted::Articles), "0 unread \u{00B7} 1 article");
        assert_eq!(
            counts_label(ViewCounts { total: 1234, unread: 12 }, 500, Counted::Articles),
            "12 unread \u{00B7} 500 of 1234 articles"
        );
        assert_eq!(position_label(13, 340), "14/340");
        // While searching.
        let m = Counted::Matches;
        assert_eq!(counts_label(ViewCounts { total: 37, unread: 2 }, 37, m), "2 unread \u{00B7} 37 matches");
        assert_eq!(counts_label(ViewCounts { total: 1, unread: 1 }, 1, m), "1 unread \u{00B7} 1 match");
        assert_eq!(counts_label(ViewCounts { total: 812, unread: 9 }, 500, m), "9 unread \u{00B7} 500 of 812 matches");
    }

    #[test]
    fn updated() {
        let now = 1_000_000;
        assert_eq!(updated_label(None, now), "Never updated");
        assert_eq!(updated_label(Some(now - 10), now), "Updated just now");
        assert_eq!(updated_label(Some(now + 10), now), "Updated just now"); // clock skew
        assert_eq!(updated_label(Some(now - 5 * 60), now), "Updated 5 min ago");
        assert_eq!(updated_label(Some(now - 2 * 3600 - 59), now), "Updated 2 h ago");
        assert_eq!(updated_label(Some(now - 3 * 86_400), now), "Updated 3 d ago");
    }

    #[test]
    fn fetch() {
        assert_eq!(fetch_label(Some((3, 12)), None, 0), "Fetching 3/12\u{2026}");
        assert_eq!(fetch_label(None, Some(0), 300), "Updated 5 min ago");
        assert_eq!(failed_label(1), "1 feed failed");
        assert_eq!(failed_label(2), "2 feeds failed");
    }

    #[test]
    fn tooltip_limits_feeds() {
        let one = vec![("HN".to_owned(), "timeout".to_owned())];
        assert_eq!(failed_tooltip(&one), "HN: timeout");
        let many: Vec<_> = (0..13).map(|i| (format!("F{i}"), "e".to_owned())).collect();
        let tip = failed_tooltip(&many);
        assert_eq!(tip.lines().count(), 11);
        assert!(tip.starts_with("F0: e\n"));
        assert!(tip.ends_with("F9: e\n+3 more"));
    }
}
