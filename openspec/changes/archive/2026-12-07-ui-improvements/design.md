# Design

## Context

The main window uses `window_settings()` in `src/app.rs` (size and icon) with the native frame. The feed filter indicator is a `FilterHeader` row (`HEADER_HEIGHT` = 30) rendered by `ui/list.rs` above the list. `App::view` returns `stack![list, overlay]`, and `scroll_into_view` subtracts the header height when filtered. iced 0.14 provides `window::Settings.decorations`, Windows `PlatformSpecific { undecorated_shadow, corner_preference }`, and the tasks `window::drag`, `drag_resize(Direction)`, `toggle_maximize`, `minimize`, `is_maximized` and `show_system_menu`. See proposal.md for motivation and specs for behavior.

## Goals / Non-Goals

**Goals:**
- Every window action delegates to the OS (move/resize loops, system menu), so behavior matches the native frame.
- One slim bar: title, filter indicator and caption buttons; the list gets the rest of the window.

**Non-Goals:**
- Snap-layouts flyout on hovering maximize (needs `WM_NCHITTEST`/`HTMAXBUTTON`, not reachable through iced).
- Custom bar on secondary windows (there are none).

## Decisions

### D1. Frameless window settings
```rust
window::Settings {
    decorations: false,
    platform_specific: PlatformSpecific { undecorated_shadow: true, corner_preference: CornerPreference::Round, ..Default::default() },
    ..
}
```
The `platform_specific` part is set only under `cfg(windows)`. Other platforms get `decorations: false` with no shadow, which is acceptable as Windows is the focus.

### D2. Layout
`view = column![title_bar::view(..), stack![list, overlay_if_any]]`, wrapped in a resize-zone layer (D5). Overlays now cover only the area under the bar, so the caption buttons stay usable while a dialog is open. The top-anchored picker offset (80 px) stays relative to the content area.

### D3. Title bar view (`ui/title_bar.rs`)
- Height `TITLE_BAR_HEIGHT = 32.0`. **Invisible**: no background of its own (the content background shows through), no border or separator. Only the caption glyphs and the optional filter text are drawn, in a muted color (base text at about 45 % alpha).
- Center: `"Iqraa"` in small muted text, centered on the full window width. It's a separate `stack` layer over the bar row, so the caption buttons don't shift it; text does not capture input, so dragging still works under it.
- Left: empty, or while filtered a **chip**: a rounded pill (radius = half its height, about 22 px tall) with a `background.weak` fill, the feed title (12 px) and a small "×" button that sends `Run(ViewAllFeeds)`. No key hint. The title is clipped (max width about 240 px), never wrapped. The chip captures clicks; the rest of the strip remains the drag area.
- Right: three 46×32 caption buttons (Windows' standard caption button width) with glyphs from **Segoe Fluent Icons** (fallback **Segoe MDL2 Assets**): minimize `\u{E921}`, maximize `\u{E922}`, restore `\u{E923}`, close `\u{E8BB}`. Both fonts ship with Windows and are loaded by family name. No button background until hovered. Hover: `background.weak` with full-strength glyph for minimize/maximize, `#C42B1C` with white glyph for close.
- The drag area is everything left of the buttons, a `mouse_area` (D4).

### D4. Drag vs double-click
`window::drag` starts the OS move loop immediately. Starting it on *press* would swallow the second click of a double-click. So the bar's `mouse_area`:
- `on_press` → remember the press position (`TitleBarPressed(Point)`),
- `on_move(p)` while pressed and moved ≥ 4 px → `window::drag(id)` and clear the pressed state,
- `on_release` → clear the pressed state,
- `on_double_click` → `window::toggle_maximize(id)`,
- `on_right_press` → `window::show_system_menu(id)`.
The OS move loop then handles snapping, multi-monitor and DPI changes natively.

### D5. Resize zones
While not maximized, a `stack` layer adds 6 px `mouse_area`s along the four edges and 10×10 px corners, each with the matching `mouse::Interaction` (`ResizingHorizontally`, `ResizingVertically`, `ResizingDiagonallyDown/Up`) and `on_press` → `window::drag_resize(id, Direction::…)`. The layer is transparent and only the zones capture input. Zones are omitted while maximized.

### D6. Maximized state
`App.maximized: bool`. It is refreshed with `window::is_maximized(id)` after `WindowResized` (which fires on maximize, restore, snap and Win+arrow), and drives the maximize/restore glyph and the resize zones. It resets to `false` on window open.

### D7. List header removal
Delete `FilterHeader` and `HEADER_HEIGHT` from `ui/list.rs`. `scroll_into_view` uses `window_height - TITLE_BAR_HEIGHT` as the viewport (the list never has a header now). `list::view` loses the `header` parameter.

### D8. Verification-only concerns
- Maximized frameless windows covering the taskbar: winit sizes maximized undecorated windows to the monitor work area. Verified manually (task). If it fails, the fallback is to avoid OS maximize and size the window to the work area ourselves (`GetMonitorInfo`).
- Alt+Space: handled by the default window procedure when the window has a system menu. Verified manually. If it fails, the fallback is binding Alt+Space to `show_system_menu`.

### D9. Picker look (palette, feed picker)
- **Placement**: `overlay::picker_card` replaces `card_top`. It is a full-size transparent `mouse_area` (on press → `CloseOverlay`, closing on outside click and swallowing the click) with the card on top, centered horizontally, 64 px from the top of the content area. No dim backdrop. The card swallows its own clicks (`opaque`), so clicks inside never reach the backdrop.
- **Card**: width 560, `background.base` fill, 1 px `background.strong` border, radius 8, shadow (black at about 40 % alpha, offset y 8, blur 24), padding 0.
- **Input**: `text_input` with a transparent background and no border, size 15, padding [12, 14]; then a 1 px `rule::horizontal` in the border color.
- **Rows**: 30 px. Each row is a `button` with radius 6 inside a list padded by 6 px. Highlighted: `background.weak`; hover: `background.weak` at half alpha; otherwise transparent.
- **Match highlighting**: `Picker::set_query` stores per-item match char indices from `Pattern::indices` (sorted, deduplicated). The label renders as `rich_text` spans split into matched (accent `palette.primary.base.color`) and plain runs. With an empty query, the label is plain text.
- **Right side**: `PickerItem` gets `keys: Vec<String>` (palette: chords from `Keymap::chords_for`, each rendered as a chip: size 11, padding [1, 6], radius 4, `background.weak` fill, muted text) and `detail: String` (feed picker: "3 unread", muted).
- Visible rows and the fixed list height stay as before (at most 12 rows; height from the total item count) so the card does not change size while typing.

### D10. Article rows
- `list::view` gets `show_feed: bool` (false while filtered) and `hovered: Option<ArticleId>`. Rows are inset: an outer padding of 8 px left/right, and the row itself has 10 px inner padding, so row text starts 18 px from the window edge. The title bar's chip starts at 8 px with 10 px inner padding, so both line up.
- Hover uses `mouse_area::on_enter/on_exit` → `Message::RowHovered(Option<ArticleId>)` (a `button` would capture the press and break the existing double-click handling).
- Colors: unread title = `background.base.text`; read title = base text at 50 % alpha; feed and age 13 px at 55 % (read: 40 %). Selected: `background.weak`, radius 6; hover: `background.weak` at 50 %.

### D11. Overlay scrollbars
One `scrollbar_style(theme, status)` shared by the list and pickers: built on `scrollable::default`, rail background removed, scroller `base.text` at 0 % alpha when `Active`, 25 % when `Hovered`, 40 % when dragged; radius 2. Scrollbar 4 px wide with a 2 px margin, floating (not embedded). Rows are inset 8 px from the right edge (D10), so the bar sits in the gap. The east resize zone narrows to 2 px so it doesn't sit on the bar.

### D12. Minimum size and fetch indicator
- `window::Settings.min_size = Some(Size::new(480.0, 320.0))`.
- `title_bar::view` gets `fetching: bool` (`!in_flight.is_empty()`) and shows a 11 px muted "Fetching…" before the caption buttons.

### D13. Themes
- Config `ui.theme`: string matched case-insensitively against `Theme::ALL` display names (also accepting names without spaces, e.g. `"tokyonight"`); unknown names are a problem listing the valid names. `Config.theme: Theme` (default `Theme::Dark`) replaces `ThemeChoice`.
- `App.theme: Theme` (current) and, while the theme picker is open, `App.theme_before: Option<Theme>`. `current_theme()` returns `App.theme`, so preview simply sets it.
- Theme picker: `Overlay::ThemePicker(Picker<Theme>)` with items from `Theme::ALL` (the current theme moved to the front). A picker `Move`/`Query` previews the newly highlighted theme. Choosing keeps it, clears `theme_before` and saves. `Escape`/`CloseOverlay` restore `theme_before`.
- Saving (`config::save_theme(name)`): read the file (or the default template if missing), parse with `toml_edit::DocumentMut` (keeps comments and formatting), set `doc["ui"]["theme"] = name`, write back. A parse error returns `Err` → the session keeps the theme, the file is untouched, and a `ConfigNotice` with one problem explains it.
- Command `Command::UiSwitchTheme` (`ui.switch-theme`, "Switch theme"), no default binding.

## Risks / Trade-offs

- [Caption glyph fonts missing (very old Windows, non-Windows)] → Fall back to plain text glyphs (`—`, `□`, `✕`) when not on Windows. On Windows 10+, MDL2 Assets is always present.
- [Resize zones overlap list content at the window edges] → Zones are 6 px wide; the list already has 12 px horizontal padding inside rows.
- [Double-click detection timing differs from native] → It uses iced's double-click detection, which follows typical OS timing. It's the only thing in the bar not delegated to Windows.

## Migration Plan

No data or config changes. Visual change only. The filter hint moves from above the list into the title bar.
