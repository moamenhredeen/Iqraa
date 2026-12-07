//! Shared look of overlay views: a dimmed, input-blocking backdrop with a
//! centered card.

use iced::widget::{center, container, opaque};
use iced::{Color, Element, Theme};

use crate::app::Message;

pub fn card<'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    let card = container(content).width(520).padding(20).style(|theme: &Theme| {
        let p = theme.extended_palette();
        container::Style::default()
            .background(p.background.base.color)
            .border(iced::border::rounded(8).color(p.background.strong.color).width(1))
    });

    opaque(center(card).style(|_| {
        container::Style::default().background(Color { a: 0.6, ..Color::BLACK })
    }))
}
