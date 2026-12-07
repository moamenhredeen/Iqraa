//! Invisible title bar for the frameless main window, plus edge resize zones.
//!
//! Window behavior is delegated to the OS: dragging starts the native move
//! loop, edges start the native resize loop, right-click opens the system menu.

use iced::mouse::Interaction;
use iced::widget::{button, column, container, mouse_area, row, space, stack, text};
use iced::window::Direction;
use iced::{Color, Element, Fill, Font, Length, Theme};

use crate::app::Message;

pub const HEIGHT: f32 = 32.0;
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
        .height(HEIGHT)
        .padding(0)
        .style(move |theme: &Theme, status| {
            let p = theme.extended_palette();
            let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
            // No background until hovered: the bar stays invisible.
            let (background, text_color) = match (hovered, is_close) {
                (true, true) => (Some(CLOSE_HOVER.into()), Color::WHITE),
                (true, false) => (Some(p.background.weak.color.into()), p.background.base.text),
                (false, _) => (None, muted(theme)),
            };
            button::Style { background, text_color, ..button::Style::default() }
        })
        .on_press(message)
        .into()
}

/// Base text color at reduced strength: visible but quiet.
fn muted(theme: &Theme) -> Color {
    Color { a: 0.45, ..theme.extended_palette().background.base.text }
}

const CHIP_HEIGHT: f32 = 22.0;
const CHIP_MAX_TITLE: f32 = 240.0;

/// The active feed filter as a chip: rounded pill with the feed title and a
/// "×" that clears the filter.
fn filter_chip(feed: &str) -> Element<'_, Message> {
    let title = container(text(feed).size(12).wrapping(text::Wrapping::None)).max_width(CHIP_MAX_TITLE).clip(true);
    let clear = button(text("\u{00D7}").size(13).line_height(1.0))
        .padding([0, 4])
        .style(|theme: &Theme, status| {
            let base = theme.extended_palette().background.base.text;
            let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
            button::Style { text_color: if hovered { base } else { muted(theme) }, ..button::Style::default() }
        })
        .on_press(Message::Run(crate::commands::Command::ViewAllFeeds));

    container(row![title, clear].spacing(2).align_y(iced::Center))
        .height(CHIP_HEIGHT)
        .padding(iced::Padding { top: 0.0, bottom: 0.0, left: 10.0, right: 4.0 })
        .align_y(iced::Center)
        .style(|theme: &Theme| {
            let p = theme.extended_palette();
            container::Style::default()
                .background(p.background.weak.color)
                .color(p.background.weak.text)
                .border(iced::border::rounded(CHIP_HEIGHT / 2.0))
        })
        .into()
}

/// The invisible title bar: optional filter chip, fetch indicator, drag area,
/// caption buttons. It has no background or border of its own, so the window
/// looks frameless.
pub fn view(filter: Option<&str>, maximized: bool, fetching: bool) -> Element<'_, Message> {
    let left: Element<'_, Message> = match filter {
        Some(feed) => filter_chip(feed),
        None => space().into(),
    };
    let mut content = row![left, space().width(Fill)].height(Fill).align_y(iced::Center);
    if fetching {
        content = content.push(text("Fetching\u{2026}").size(11).style(|t: &Theme| text::Style { color: Some(muted(t)) }));
    }

    // The chip captures its own clicks; the rest of the strip is the drag area.
    // 8 px left padding: the chip lines up with the list's row highlight.
    let drag_area = mouse_area(container(content).padding([0, 8]).height(Fill).width(Fill).align_y(iced::Center).clip(true))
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
    .height(HEIGHT);

    // App name centered on the whole window width (own layer, so the caption
    // buttons do not push it off-center). It sits *under* the transparent bar row,
    // so the drag area and buttons always receive input.
    let name = container(text("Iqraa").size(12).style(|t: &Theme| text::Style { color: Some(muted(t)) }))
        .center_x(Fill)
        .height(HEIGHT)
        .align_y(iced::Center);

    stack![name, bar].width(Fill).into()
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
