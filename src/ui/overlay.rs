//! Shared look of overlay views: a dimmed, input-blocking backdrop with a card,
//! either centered (dialogs) or anchored near the top (pickers, so the input
//! stays put while the result list changes).

use iced::widget::{center, container, opaque};
use iced::{Color, Element, Fill, Theme};

use crate::app::Message;

/// Distance of top-anchored cards from the top of the window.
const TOP_OFFSET: f32 = 80.0;

fn styled_card<'a>(content: impl Into<Element<'a, Message>>) -> container::Container<'a, Message> {
    container(content).width(520).padding(20).style(|theme: &Theme| {
        let p = theme.extended_palette();
        container::Style::default()
            .background(p.background.base.color)
            .border(iced::border::rounded(8).color(p.background.strong.color).width(1))
    })
}

fn backdrop(_: &Theme) -> container::Style {
    container::Style::default().background(Color { a: 0.6, ..Color::BLACK })
}

/// Centered card (dialogs, confirmations, notices).
pub fn card<'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    opaque(center(styled_card(content)).style(backdrop))
}

/// Card anchored near the top, horizontally centered (pickers).
pub fn card_top<'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    opaque(
        container(styled_card(content))
            .width(Fill)
            .height(Fill)
            .center_x(Fill)
            .padding(iced::Padding::ZERO.top(TOP_OFFSET))
            .style(backdrop),
    )
}
