//! The article list: rows, empty state, and relative time formatting.

use iced::widget::{column, container, mouse_area, row, scrollable, text};
use iced::{Element, Fill, Length, Theme};

use crate::app::Message;
use crate::model::{ArticleId, ArticleRow};

/// Fixed row height, used to scroll the selection into view.
pub const ROW_HEIGHT: f32 = 30.0;
/// Height of the feed filter indicator shown above the list.
pub const HEADER_HEIGHT: f32 = 30.0;
pub const LIST_ID: &str = "article-list";

/// The feed filter indicator: filtered feed title and how to clear it.
pub struct FilterHeader<'a> {
    pub title: &'a str,
    pub clear_hint: String,
}

pub fn view<'a>(
    articles: &'a [ArticleRow],
    selected: Option<ArticleId>,
    header: Option<FilterHeader<'a>>,
    empty_hint: String,
    now: i64,
) -> Element<'a, Message> {
    let body: Element<'a, Message> = if articles.is_empty() {
        container(text(empty_hint).style(text::secondary)).center(Fill).into()
    } else {
        let rows = articles.iter().map(|a| row_view(a, Some(a.id) == selected, now));
        scrollable(column(rows).width(Fill))
            .id(LIST_ID)
            .height(Fill)
            .on_scroll(|viewport| Message::ListScrolled(viewport.absolute_offset().y))
            .into()
    };

    match header {
        None => body,
        Some(h) => {
            let bar = container(
                row![
                    text("Feed:").style(text::secondary),
                    text(h.title).wrapping(text::Wrapping::None),
                    iced::widget::space().width(Fill),
                    text(h.clear_hint).size(12).style(text::secondary),
                ]
                .spacing(8)
                .align_y(iced::Center),
            )
            .height(HEADER_HEIGHT)
            .width(Fill)
            .padding([0, 12])
            .align_y(iced::Center)
            .style(|theme: &Theme| {
                container::Style::default().background(theme.extended_palette().background.weak.color)
            });
            column![bar, body].into()
        }
    }
}

fn row_view(article: &ArticleRow, selected: bool, now: i64) -> Element<'_, Message> {
    let marker = text(if article.read { " " } else { "\u{25CF}" }).width(16).style(text::primary);
    let feed = text(&article.feed_title).width(160).wrapping(text::Wrapping::None);
    let title = container(text(&article.title).wrapping(text::Wrapping::None)).width(Fill).clip(true);
    let age = text(relative_time(now, article.sort_time)).width(56).align_x(iced::Right);

    let line = row![
        marker,
        container(dimmed(feed, article.read)).clip(true),
        title,
        dimmed(age, article.read)
    ]
        .spacing(12)
        .align_y(iced::Center);

    let id = article.id;
    let cell = container(line)
        .height(Length::Fixed(ROW_HEIGHT))
        .width(Fill)
        .padding([0, 12])
        .align_y(iced::Center)
        .style(move |theme: &Theme| {
            if selected {
                let p = theme.extended_palette();
                container::Style::default()
                    .background(p.background.strong.color)
                    .color(p.background.strong.text)
            } else {
                container::Style::default()
            }
        });

    mouse_area(cell)
        .on_press(Message::Clicked(id))
        .on_double_click(Message::DoubleClicked(id))
        .into()
}

fn dimmed(t: text::Text<'_>, read: bool) -> text::Text<'_> {
    if read { t.style(text::secondary) } else { t }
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
