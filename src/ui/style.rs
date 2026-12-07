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

// Zed-style bars: title bar and status bar share one surface, a step away from
// the content background (lighter in dark themes, darker in light ones), with a
// 1 px border line toward the content.

/// Shared background of the title bar and status bar.
pub fn bar_surface(theme: &Theme) -> Color {
    theme.extended_palette().background.weaker.color
}

/// The 1 px line between a bar and the content.
pub fn bar_border(theme: &Theme) -> Color {
    theme.extended_palette().background.strong.color
}

/// Hover background of buttons on a bar.
pub fn bar_hover(theme: &Theme) -> Color {
    theme.extended_palette().background.neutral.color
}

/// Muted text on a bar.
pub fn bar_muted(theme: &Theme) -> Color {
    text_alpha(theme, 0.55)
}

/// A bar surface container style.
pub fn bar(theme: &Theme) -> iced::widget::container::Style {
    iced::widget::container::Style::default().background(bar_surface(theme))
}

/// A 1 px horizontal border line in the bar border color.
pub fn bar_rule<'a, M: 'a>() -> iced::Element<'a, M> {
    iced::widget::container(iced::widget::space())
        .width(iced::Fill)
        .height(1)
        .style(|t: &Theme| iced::widget::container::Style::default().background(bar_border(t)))
        .into()
}
