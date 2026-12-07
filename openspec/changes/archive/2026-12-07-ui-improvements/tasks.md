# Tasks

## 1. Frameless window

- [x] 1.1 Set `decorations: false` in `window_settings()` and, on Windows, `undecorated_shadow: true` and rounded corners; verify `cargo build` and that the window opens without the native title bar, with shadow and rounded corners

## 2. Title bar

- [x] 2.1 Create `ui/title_bar.rs` with the 32 px bar view (title, filter title + clear hint, caption buttons with Segoe Fluent Icons / MDL2 glyphs and text fallback off Windows, hover styles incl. red close) and place it above the content in `App::view` so overlays cover only the content area; verify visually unfiltered and filtered
- [x] 2.2 Wire caption buttons: minimize, maximize/restore (glyph from `maximized`), close (existing close-to-tray path); track `maximized` via `window::is_maximized` after resizes; verify manually each button and the restore glyph after Win+Up
- [x] 2.3 Implement drag-to-move with the 4 px threshold, double-click toggle maximize, right-click system menu; verify manually: drag, snap to left edge, double-click maximize/restore, right-click menu

## 3. Resizing

- [x] 3.1 Add the resize-zone layer (6 px edges, 10 px corners, resize cursors, `drag_resize` per direction), hidden while maximized; verify manually resizing from all four edges and a corner, and that edges do nothing when maximized

## 4. Filter indicator

- [x] 4.1 Remove `FilterHeader`/`HEADER_HEIGHT` from `ui/list.rs`, drop the header parameter, and make `scroll_into_view` use the title bar height; verify with `cargo test` and manually that selection scrolling still keeps the row visible at the bottom edge, filtered and unfiltered

## 5. Verification

- [x] 5.1 Check the remaining title-bar scenarios: maximized window does not cover the taskbar, Alt+Space opens the system menu, Alt+F4 closes to tray, Win+arrows work; record any fallback needed per design D8; verify each scenario in `specs/` behaves as written
- [x] 5.2 `cargo clippy --all-targets -- -D warnings` and `cargo test` pass; verify both exit cleanly

## 6. Picker look

- [x] 6.1 Store match indices in `Picker::set_query` (`Pattern::indices`) and split `PickerItem` detail into `keys` and `detail`; add `Keymap::chords_for`; verify with unit tests that `opbr` yields the matched indices of "Open article in browser" and that `chords_for(ArticleNext)` is `["j", "Down"]`
- [x] 6.2 Restyle the picker per design D9 (floating card with shadow, borderless input + divider, compact rounded rows, accent match spans, key chips, muted detail) and add `overlay::picker_card` (no dim, click outside closes and is swallowed); verify visually in palette and feed picker, and that clicking the list beside the palette closes it without selecting an article

## 7. List polish

- [x] 7.1 Implement D10 (feed column hidden while filtered, read/unread colors, smaller muted feed/date, inset rounded selection, hover via `RowHovered`, aligned left edges); verify visually filtered/unfiltered and hover
- [x] 7.2 Implement D11 overlay scrollbars for list and pickers (hidden until hover/scroll, 4 px, in the row gap) and narrow the east resize zone; verify visually that the bar never covers text and that dragging it scrolls
- [x] 7.3 Set the 480 × 320 minimum window size and add the title bar "Fetching…" indicator; verify the window stops shrinking and the label shows during F5

## 8. Themes

- [x] 8.1 Replace `ThemeChoice` with `Theme` in config (case-insensitive names from `Theme::ALL`, problem listing valid names); verify with unit tests: "catppuccin mocha", "Tokyo Night", "tokyonight", "light" parse; "Pink" reports a problem and keeps Dark; template tests still pass
- [x] 8.2 Add `config::save_theme` with `toml_edit` (preserve content, create from template if missing, error on invalid TOML); verify with unit tests on a temp file: comments kept, `[ui]` created or updated, invalid file untouched
- [x] 8.3 Add `ui.switch-theme` command and theme picker overlay (current first, live preview on highlight, Enter saves, Escape/click outside restores, save errors shown as notice); verify manually incl. restart keeps the chosen theme
