//! The article list: rows, empty state, and relative time formatting.

use std::ops::Range;

use iced::widget::{column, container, keyed_column, mouse_area, row, scrollable, space, text};
use iced::{Border, Color, Element, Fill, Length, Theme};

use super::style;
use crate::app::Message;
use crate::model::{ArticleId, ArticleRow};

/// Fixed row height, used to scroll the selection into view.
pub const ROW_HEIGHT: f32 = 30.0;
pub const LIST_ID: &str = "article-list";

/// Rows are inset from the window edges by this much on both sides.
pub const ROW_INSET: f32 = 8.0;
const ROW_PADDING: f32 = 10.0;
/// Width of the date column.
const AGE_WIDTH: f32 = 76.0;
const FEED_WIDTH: f32 = 160.0;

/// What the list needs to know besides the articles.
pub struct ListView<'a> {
    pub articles: &'a [ArticleRow],
    pub selected: Option<ArticleId>,
    pub hovered: Option<ArticleId>,
    /// False while a feed filter is active (every row would repeat the feed).
    pub show_feed: bool,
    pub empty_hint: String,
    pub now: i64,
    /// Scroll offset of the list, in pixels.
    pub scroll_y: f32,
    /// Height of the visible list area, in pixels.
    pub height: f32,
}

/// Rows built beyond each edge of the visible area, so fast scrolling never
/// shows a gap before the view catches up.
const OVERSCAN: usize = 10;

/// Indices of the rows to build: the rows visible at `scroll_y` in an area
/// `height` pixels tall, plus `OVERSCAN` rows on each side, within `0..len`.
pub fn visible_range(scroll_y: f32, height: f32, len: usize) -> Range<usize> {
    let scroll_y = scroll_y.max(0.0);
    let first = (scroll_y / ROW_HEIGHT).floor() as usize;
    let last = ((scroll_y + height.max(0.0)) / ROW_HEIGHT).ceil() as usize;
    let first = first.saturating_sub(OVERSCAN).min(len);
    let last = last.saturating_add(OVERSCAN).min(len);
    first..last.max(first)
}

/// The article list (the filter indicator lives in the title bar).
///
/// Only the rows around the visible area are built; spacers above and below
/// keep the full scroll height. Rows are keyed by article id, so a row keeps its
/// laid-out text and hover state while it stays in the window.
pub fn view(list: ListView<'_>) -> Element<'_, Message> {
    if list.articles.is_empty() {
        return container(text(list.empty_hint).style(text::secondary)).center(Fill).into();
    }
    let len = list.articles.len();
    let range = visible_range(list.scroll_y, list.height, len);
    let rows = keyed_column(list.articles[range.clone()].iter().map(|a| {
        let row = row_view(a, Some(a.id) == list.selected, Some(a.id) == list.hovered, list.show_feed, list.now);
        (a.id, row)
    }))
    .width(Fill);
    let content = column![
        space().height(range.start as f32 * ROW_HEIGHT),
        rows,
        space().height((len - range.end) as f32 * ROW_HEIGHT),
    ]
    .width(Fill)
    .padding([0.0, ROW_INSET]);
    scrollable(content)
        .id(LIST_ID)
        .height(Fill)
        .direction(scrollable::Direction::Vertical(scrollable::Scrollbar::hidden()))
        .on_scroll(|viewport| Message::ListScrolled(viewport.absolute_offset().y))
        .into()
}

fn row_view(article: &ArticleRow, selected: bool, hovered: bool, show_feed: bool, now: i64) -> Element<'_, Message> {
    let read = article.read;
    // Secondary text (feed, date): smaller and muted, more so when read.
    let secondary = move |t: &Theme| text::Style { color: Some(style::text_alpha(t, if read { 0.4 } else { 0.55 })) };

    let marker = text(if read { "" } else { "\u{25CF}" }).size(9).width(14).style(text::primary);
    let title = container(text(&article.title).size(14).wrapping(text::Wrapping::None).style(move |t: &Theme| {
        text::Style { color: Some(style::text_alpha(t, if read { 0.5 } else { 1.0 })) }
    }))
    .width(Fill)
    .clip(true);
    // Wide enough for the longest format ("Sep 2025"); never wraps into the next row.
    let age = text(relative_time(now, article.sort_time))
        .size(13)
        .width(AGE_WIDTH)
        .align_x(iced::Right)
        .wrapping(text::Wrapping::None)
        .style(secondary);

    let mut line = row![marker].spacing(12).height(Fill).align_y(iced::Center);
    if show_feed {
        let feed = text(&article.feed_title).size(13).wrapping(text::Wrapping::None).style(secondary);
        line = line.push(container(feed).width(FEED_WIDTH).clip(true));
    }
    let line = line.push(title).push(age);

    let id = article.id;
    let cell = container(line)
        .height(Length::Fixed(ROW_HEIGHT))
        .width(Fill)
        .padding([0.0, ROW_PADDING])
        .style(move |theme: &Theme| {
            let weak = theme.extended_palette().background.weak.color;
            let background = if selected {
                Some(weak)
            } else if hovered {
                Some(Color { a: 0.5, ..weak })
            } else {
                None
            };
            container::Style {
                background: background.map(Into::into),
                border: Border { radius: 6.0.into(), ..Border::default() },
                ..container::Style::default()
            }
        });

    mouse_area(cell)
        .on_press(Message::Clicked(id))
        .on_double_click(Message::DoubleClicked(id))
        .on_enter(Message::RowHovered(id))
        .on_exit(Message::RowUnhovered(id))
        .into()
}

/// Compact age of `t` relative to `now` (Unix seconds): `now`, `5m`, `3h`,
/// `2d`, then a date.
pub fn relative_time(now: i64, t: i64) -> String {
    let d = (now - t).max(0);
    match d {
        0..60 => "now".into(),
        60..3_600 => format!("{}m", d / 60),
        3_600..86_400 => format!("{}h", d / 3_600),
        86_400..604_800 => format!("{}d", d / 86_400),
        _ => {
            use chrono::{Datelike, Local, TimeZone};
            let (Some(then), Some(today)) = (Local.timestamp_opt(t, 0).single(), Local.timestamp_opt(now, 0).single())
            else {
                return String::new();
            };
            if then.year() == today.year() {
                then.format("%b %-d").to_string()
            } else {
                then.format("%b %Y").to_string()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{OVERSCAN, ROW_HEIGHT, relative_time, visible_range};

    #[test]
    fn visible_range_windows() {
        let h = 10.0 * ROW_HEIGHT; // ten rows visible
        // Top: no rows above, overscan below.
        assert_eq!(visible_range(0.0, h, 500), 0..10 + OVERSCAN);
        // Middle: overscan on both sides; a partly visible row counts.
        assert_eq!(visible_range(100.0 * ROW_HEIGHT, h, 500), 100 - OVERSCAN..110 + OVERSCAN);
        assert_eq!(visible_range(100.5 * ROW_HEIGHT, h, 500), 100 - OVERSCAN..111 + OVERSCAN);
        // End: clamped to the list.
        assert_eq!(visible_range(490.0 * ROW_HEIGHT, h, 500), 490 - OVERSCAN..500);
        // Empty list and a list shorter than the window.
        assert_eq!(visible_range(0.0, h, 0), 0..0);
        assert_eq!(visible_range(0.0, h, 3), 0..3);
        // Negative (overscroll) and overshooting offsets stay in bounds.
        assert_eq!(visible_range(-50.0, h, 500), 0..10 + OVERSCAN);
        assert_eq!(visible_range(1000.0 * ROW_HEIGHT, h, 500), 500..500);
    }

    #[test]
    fn relative_time_buckets() {
        let now = 1_700_000_000;
        assert_eq!(relative_time(now, now), "now");
        assert_eq!(relative_time(now, now + 30), "now"); // future clamps
        assert_eq!(relative_time(now, now - 5 * 60), "5m");
        assert_eq!(relative_time(now, now - 3 * 3600), "3h");
        assert_eq!(relative_time(now, now - 2 * 86_400), "2d");
        assert!(!relative_time(now, now - 30 * 86_400).is_empty());
    }
}
