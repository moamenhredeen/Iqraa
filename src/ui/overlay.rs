//! Shared look of overlay views.
//! - Dialogs: dimmed, input-blocking backdrop with a centered card.
//! - Pickers: floating card near the top, no dimming; clicking outside closes.

use iced::widget::{center, container, mouse_area, opaque, space, stack};
use iced::{Color, Element, Fill, Shadow, Theme, Vector};

use crate::app::Message;

/// Distance of picker cards from the top of the content area.
const PICKER_TOP: f32 = 64.0;
const PICKER_WIDTH: f32 = 560.0;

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

/// Wider centered card for list dialogs (OPML import/export).
pub fn wide_card<'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    opaque(center(styled_card(content).width(680)).style(backdrop))
}

/// Floating picker card near the top: rounded, bordered, soft shadow, no dim
/// backdrop. A click outside the card closes the picker and is swallowed.
pub fn picker_card<'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    // 1 px padding keeps content (and the flush scrollbar) inside the border.
    let card = container(content).width(PICKER_WIDTH).padding(1).style(|theme: &Theme| {
        let p = theme.extended_palette();
        container::Style::default()
            .background(p.background.base.color)
            .border(iced::border::rounded(8).color(p.background.strong.color).width(1))
            .shadow(Shadow {
                color: Color { a: 0.4, ..Color::BLACK },
                offset: Vector::new(0.0, 8.0),
                blur_radius: 24.0,
            })
    });

    // Transparent backdrop: catches clicks outside the card.
    let outside = mouse_area(space().width(Fill).height(Fill)).on_press(Message::CloseOverlay);
    let placed = container(opaque(card)).width(Fill).center_x(Fill).padding(iced::Padding::ZERO.top(PICKER_TOP));

    // `opaque` keeps every event inside the overlay (nothing reaches the list).
    opaque(stack![outside, placed])
}
