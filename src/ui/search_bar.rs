//! Search bar: a single line above the status bar with the query field, the
//! number of matches and the Escape hint. Same surface as the status bar.

use iced::widget::{column, container, row, space, text, text_input};
use iced::{Border, Color, Element, Fill, Theme};

use super::style;
use crate::app::Message;

/// Total height, including the 1 px border line on top.
pub const HEIGHT: f32 = 30.0;
const BAR_HEIGHT: f32 = HEIGHT - 1.0;
const TEXT_SIZE: u32 = 12;
pub const INPUT_ID: &str = "search-input";

/// "No matches", "1 match", "37 matches", or "500 of 812 matches" when the
/// list shows fewer than all matches. Empty without a query.
pub fn matches_label(has_query: bool, total: i64, listed: usize) -> String {
    let listed = listed as i64;
    match total {
        _ if !has_query => String::new(),
        0 => "No matches".into(),
        1 => "1 match".into(),
        n if n > listed => format!("{listed} of {n} matches"),
        n => format!("{n} matches"),
    }
}

fn muted<'a>(label: impl text::IntoFragment<'a>) -> text::Text<'a, Theme> {
    text(label).size(TEXT_SIZE).style(|t: &Theme| text::Style { color: Some(style::bar_muted(t)) })
}

pub fn view<'a>(input: &'a str, matches: String) -> Element<'a, Message> {
    let field = text_input("Search articles", input)
        .id(INPUT_ID)
        .size(TEXT_SIZE)
        .padding(0)
        .on_input(Message::SearchChanged)
        .on_submit(Message::SearchSubmitted)
        .style(|theme: &Theme, _status| {
            let p = theme.extended_palette();
            text_input::Style {
                background: Color::TRANSPARENT.into(),
                border: Border::default(),
                icon: style::bar_muted(theme),
                placeholder: style::bar_muted(theme),
                value: p.background.base.text,
                selection: p.primary.weak.color,
            }
        });

    let bar = container(
        row![muted("/"), field, muted(matches), space().width(24), muted("Esc to clear")]
            .spacing(10)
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
    use super::matches_label;

    #[test]
    fn match_labels() {
        assert_eq!(matches_label(false, 0, 0), "");
        assert_eq!(matches_label(true, 0, 0), "No matches");
        assert_eq!(matches_label(true, 1, 1), "1 match");
        assert_eq!(matches_label(true, 37, 37), "37 matches");
        assert_eq!(matches_label(true, 812, 500), "500 of 812 matches");
    }
}
