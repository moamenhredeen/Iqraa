//! The article list: rows, empty state, and relative time formatting.

use iced::widget::{column, container, mouse_area, row, scrollable, text};
use iced::{Border, Color, Element, Fill, Length, Theme};

use super::style;
use crate::app::Message;
use crate::model::{ArticleId, ArticleRow};

/// Fixed row height, used to scroll the selection into view.
pub const ROW_HEIGHT: f32 = 30.0;
pub const LIST_ID: &str = "article-list";

/// Rows are inset from the window edges by this much; the gap on the right
/// holds the thin overlay scrollbar. Together with `ROW_PADDING`, row text
/// starts where the title bar chip's text starts.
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
}

/// The article list (the filter indicator lives in the title bar).
pub fn view(list: ListView<'_>) -> Element<'_, Message> {
    if list.articles.is_empty() {
        return container(text(list.empty_hint).style(text::secondary)).center(Fill).into();
    }
    let rows = list.articles.iter().map(|a| {
        row_view(a, Some(a.id) == list.selected, Some(a.id) == list.hovered, list.show_feed, list.now)
    });
    scrollable(column(rows).width(Fill).padding([0.0, ROW_INSET]))
        .id(LIST_ID)
        .height(Fill)
        .direction(scrollable::Direction::Vertical(style::thin_scrollbar()))
        .style(style::scrollbar)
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
    use super::relative_time;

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
