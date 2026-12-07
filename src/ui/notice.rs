//! Startup notice listing configuration problems.

use iced::widget::{column, scrollable, text};
use iced::Element;

use super::overlay;
use crate::app::Message;
use crate::config::ConfigProblem;

pub fn view<'a>(problems: &'a [ConfigProblem], path: &'a str) -> Element<'a, Message> {
    let lines = problems.iter().map(|p| {
        column![text(p.key.as_str()).size(14), text(p.message.as_str()).size(13).style(text::secondary)]
            .spacing(2)
            .into()
    });
    overlay::card(
        column![
            text("Config problems").size(20),
            text(format!("Defaults are used for these settings. File: {path}")).size(13).style(text::secondary),
            scrollable(column(lines).spacing(10)).height(iced::Length::Shrink),
            text("Esc to close \u{00B7} changes apply after a restart").size(12).style(text::secondary),
        ]
        .spacing(12),
    )
}
