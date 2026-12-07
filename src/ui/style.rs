//! Shared styles.

use iced::widget::scrollable::{self, Status};
use iced::{Border, Color, Theme};

/// Thin overlay scrollbar: invisible until the pointer is over the scrollable
/// (or it is being dragged/scrolled), never a visible rail.
pub fn scrollbar(theme: &Theme, status: Status) -> scrollable::Style {
    let mut style = scrollable::default(theme, status);
    let text = theme.extended_palette().background.base.text;
    let alpha = match status {
        Status::Active { .. } => 0.0,
        Status::Hovered { is_vertical_scrollbar_hovered: true, .. } => 0.4,
        Status::Hovered { .. } => 0.25,
        Status::Dragged { .. } => 0.45,
    };
    for rail in [&mut style.vertical_rail, &mut style.horizontal_rail] {
        rail.background = None;
        rail.border = Border::default();
        rail.scroller.background = Color { a: alpha, ..text }.into();
        rail.scroller.border = Border { radius: 2.0.into(), ..Border::default() };
    }
    style
}

/// Thin floating scrollbar geometry: 4 px wide, 2 px from the edge.
pub fn thin_scrollbar() -> scrollable::Scrollbar {
    scrollable::Scrollbar::new().width(4).scroller_width(4).margin(2)
}

/// Base text at the given strength.
pub fn text_alpha(theme: &Theme, alpha: f32) -> Color {
    Color { a: alpha, ..theme.extended_palette().background.base.text }
}
