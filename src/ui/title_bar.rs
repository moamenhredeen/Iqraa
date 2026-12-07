//! Invisible title bar for the frameless main window, plus edge resize zones.
//!
//! Window behavior is delegated to the OS: dragging starts the native move
//! loop, edges start the native resize loop, right-click opens the system menu.

use iced::mouse::Interaction;
use iced::widget::{button, column, container, mouse_area, row, space, text};
use iced::window::Direction;
use iced::{Color, Element, Fill, Font, Length, Theme};

use super::style;
use crate::app::Message;
use crate::commands::Command;

pub const HEIGHT: f32 = 32.0;
/// The bar itself; the remaining pixel is the border line below it.
const BAR_HEIGHT: f32 = HEIGHT - 1.0;
const BUTTON_WIDTH: f32 = 46.0;
const EDGE: f32 = 6.0;
/// The right edge is narrower: the list's thin scrollbar lives just inside it.
const EAST_EDGE: f32 = 2.0;
const CORNER: f32 = 10.0;
const CLOSE_HOVER: Color = Color::from_rgb8(0xC4, 0x2B, 0x1C);

#[derive(Debug, Clone, Copy)]
pub enum Caption {
    Minimize,
    Maximize,
    Restore,
    Close,
}

/// Caption glyphs: Windows icon fonts (same code points in both), plain text elsewhere.
fn glyph(caption: Caption) -> (&'static str, Font) {
    #[cfg(windows)]
    {
        let font = icon_font();
        let g = match caption {
            Caption::Minimize => "\u{E921}",
            Caption::Maximize => "\u{E922}",
            Caption::Restore => "\u{E923}",
            Caption::Close => "\u{E8BB}",
        };
        (g, font)
    }
    #[cfg(not(windows))]
    {
        let g = match caption {
            Caption::Minimize => "\u{2014}",
            Caption::Maximize => "\u{25A1}",
            Caption::Restore => "\u{2750}",
            Caption::Close => "\u{2715}",
        };
        (g, Font::DEFAULT)
    }
}

/// Segoe Fluent Icons (Windows 11), else Segoe MDL2 Assets (Windows 10).
#[cfg(windows)]
fn icon_font() -> Font {
    static FLUENT: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let fluent = *FLUENT.get_or_init(|| {
        let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
        std::path::Path::new(&windir).join("Fonts").join("SegoeIcons.ttf").exists()
    });
    Font::with_name(if fluent { "Segoe Fluent Icons" } else { "Segoe MDL2 Assets" })
}

fn caption_button(caption: Caption, message: Message) -> Element<'static, Message> {
    let (g, font) = glyph(caption);
    let is_close = matches!(caption, Caption::Close);
    button(container(text(g).font(font).size(10)).center(Fill))
        .width(BUTTON_WIDTH)
        .height(BAR_HEIGHT)
        .padding(0)
        .style(move |theme: &Theme, status| {
            let p = theme.extended_palette();
            let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
            // No background until hovered: the bar stays invisible.
            let (background, text_color) = match (hovered, is_close) {
                (true, true) => (Some(CLOSE_HOVER.into()), Color::WHITE),
                (true, false) => (Some(style::bar_hover(theme).into()), p.background.base.text),
                (false, _) => (None, muted(theme)),
            };
            button::Style { background, text_color, ..button::Style::default() }
        })
        .on_press(message)
        .into()
}

fn muted(theme: &Theme) -> Color {
    style::bar_muted(theme)
}

const SLOT_HEIGHT: f32 = 24.0;
const SLOT_MAX_WIDTH: f32 = 240.0;

/// The account shown before the view slot. Static until accounts exist
/// (local plus service-backed ones such as Inoreader or Feedly).
pub const ACCOUNT_NAME: &str = "Local";

/// The view slot, styled like Zed's branch switcher: borderless muted text
/// with a subtle rounded background on hover. Shows "All feeds" or the
/// filtered feed; clicking opens the feed picker.
fn view_slot(label: &str) -> Element<'_, Message> {
    let label = container(text(label).size(12).wrapping(text::Wrapping::None)).max_width(SLOT_MAX_WIDTH).clip(true);
    button(container(label).height(SLOT_HEIGHT).align_y(iced::Center))
        .padding([0, 10])
        .style(|theme: &Theme, status| {
            let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
            button::Style {
                background: hovered.then(|| style::bar_hover(theme).into()),
                text_color: if hovered { theme.extended_palette().background.base.text } else { muted(theme) },
                border: iced::border::rounded(4),
                ..button::Style::default()
            }
        })
        .on_press(Message::Run(Command::FeedGoTo))
        .into()
}

/// The title bar: a Zed-style surface with the account name and view slot on
/// the left (like Zed's project and branch), the drag area, the caption
/// buttons, and a 1 px border line below.
pub fn view(filter: Option<&str>, maximized: bool) -> Element<'_, Message> {
    // Left padding only: the gap to the slot stays its own 10 px text padding.
    let account = container(
        text(ACCOUNT_NAME).size(12).style(|t: &Theme| text::Style { color: Some(style::text_alpha(t, 0.85)) }),
    )
    .padding(iced::Padding { left: 10.0, ..iced::Padding::ZERO });
    let slot = view_slot(filter.unwrap_or("All feeds"));
    let content = row![account, slot, space().width(Fill)].height(Fill).align_y(iced::Center);

    // The slot captures its own clicks; the rest of the strip (incl. the
    // account name) is the drag area. 6 px strip padding + 10 px label padding
    // puts "Local" 16 px from the window edge.
    let drag_area = mouse_area(container(content).padding([0, 6]).height(Fill).width(Fill).align_y(iced::Center).clip(true))
        .on_press(Message::TitleBarPressed)
        .on_move(Message::TitleBarMoved)
        .on_release(Message::TitleBarReleased)
        .on_exit(Message::TitleBarExited)
        .on_double_click(Message::ToggleMaximize)
        .on_right_press(Message::ShowSystemMenu);

    let max_caption = if maximized { Caption::Restore } else { Caption::Maximize };

    let bar = row![
        drag_area,
        caption_button(Caption::Minimize, Message::MinimizeWindow),
        caption_button(max_caption, Message::ToggleMaximize),
        caption_button(Caption::Close, Message::CloseWindow),
    ]
    .height(BAR_HEIGHT);

    let surface = container(bar).width(Fill).style(style::bar);
    column![surface, style::bar_rule()].width(Fill).into()
}

fn zone(width: Length, height: Length, direction: Direction, interaction: Interaction) -> Element<'static, Message> {
    mouse_area(space().width(width).height(height))
        .interaction(interaction)
        .on_press(Message::ResizeWindow(direction))
        .into()
}

/// Transparent layer with resize zones along the edges and at the corners.
/// Only the zones capture input; the rest passes through.
pub fn resize_zones() -> Element<'static, Message> {
    use Direction::*;
    use Interaction::*;
    let (edge, corner) = (Length::Fixed(EDGE), Length::Fixed(CORNER));
    column![
        row![
            zone(corner, edge, NorthWest, ResizingDiagonallyDown),
            zone(Fill, edge, North, ResizingVertically),
            zone(corner, edge, NorthEast, ResizingDiagonallyUp),
        ],
        row![
            zone(edge, Fill, West, ResizingHorizontally),
            space().width(Fill).height(Fill),
            zone(Length::Fixed(EAST_EDGE), Fill, East, ResizingHorizontally),
        ]
        .height(Fill),
        row![
            zone(corner, edge, SouthWest, ResizingDiagonallyUp),
            zone(Fill, edge, South, ResizingVertically),
            zone(corner, edge, SouthEast, ResizingDiagonallyDown),
        ],
    ]
    .into()
}
