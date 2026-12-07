# Proposal

## Why

Iqraa aims for a minimal UI where the article list is the whole main view. The native Windows title bar takes space without matching the app's theme, and the feed filter adds a second bar above the list. A custom title bar in the app's own colors can carry the window controls and the filter indicator in one slim line. Moving, snapping and resizing still use the native Windows mechanics (window move/resize loops are delegated to the OS).

## What Changes

- **No native frame**: the main window is created without OS decorations. On Windows it keeps the system shadow and rounded corners.
- **Invisible title bar** (about 32 px) at the top of the main window: same background as the content, no border or separator, so the window looks as if it had no title bar:
  - center: "Iqraa" in small muted text,
  - left: empty, or the active feed filter as a chip ("Rust Blog ×", click × to clear), no shortcut hint,
  - right: minimize, maximize/restore and close buttons. Close keeps today's behavior (close to tray on Windows).
- **Native window behavior through the bar**: drag to move (including edge snapping and Win+arrow keys, all handled by Windows), double-click to maximize/restore, right-click to open the system window menu.
- **Edge resizing**: thin resize zones along the window edges and corners while not maximized.
- **Feed filter indicator moves into the title bar**: the separate "Feed: …" header above the list is removed, so the list always fills the area below the bar.
- **Explicitly out of scope**: the Windows 11 snap-layouts flyout on hovering the maximize button (Win+Z still works).
- **Picker polish (command palette, feed picker)**, styled after modern editor command palettes:
  - floating card near the top with rounded corners, a soft shadow and a thin border; the window behind is **not** dimmed, and clicking outside the card closes it,
  - borderless input with a thin divider between input and results,
  - compact rows; the highlighted row gets a subtle rounded background,
  - characters matching the query are highlighted in the accent color,
  - key bindings shown right-aligned as small key chips (palette); unread counts as muted text (feed picker).
- **List polish**: feed column hidden while filtered; unread titles bright, read titles muted; smaller muted feed/date text; selected row as a subtle rounded inset highlight and hover highlight (matching the pickers); left edges of title bar chip and list text aligned.
- **Unobtrusive scrollbars** (list and pickers): thin, visible only on hover/scroll, never covering content.
- **Minimum window size** 480 × 320.
- **Fetch indicator**: muted "Fetching…" in the title bar while fetches run.
- **Themes**: `ui.theme` accepts any of iced's built-in themes by name (Catppuccin, Tokyo Night, Nord, Gruvbox, …). A new `ui.switch-theme` command opens a theme picker with live preview; choosing saves `ui.theme` to the config file (format-preserving), Escape restores the previous theme.

## Capabilities

### New Capabilities
- `title-bar`: the custom title bar's content, window controls, move/maximize/system-menu interactions, edge resizing, and the requirement that maximized windows respect the taskbar.
- `themes`: theme picker with live preview, apply/cancel, and saving the choice to the config file.
- `pickers`: shared look and behavior of picker overlays (command palette, feed picker): placement, no backdrop dimming, dismiss on outside click, match highlighting, key binding chips.

### Modified Capabilities
- `feed-filter`: the filter indicator is shown in the title bar instead of above the list.
- `article-list`: feed column hidden while filtered; row appearance (read/unread contrast, selection and hover); unobtrusive scrollbar.
- `commands`: adds `ui.switch-theme`.
- `configuration`: `ui.theme` accepts any built-in theme name.
- `app-shell`: minimum window size.

## Impact

- **Code (pickers)**: `ui/picker.rs` stores match indices and renders rows with highlighted spans and key chips; `ui/overlay.rs` gains a non-dimmed, click-outside-to-close variant for pickers; `PickerItem` gets separate `keys` and `detail` fields.
- **Code**: new `ui/title_bar.rs` (bar view, caption buttons, resize zones); `app.rs` view layout (`column![title_bar, stack![list, overlay]]`), window settings (`decorations: false`, Windows shadow/corners), `maximized` state tracking, and messages for drag/maximize/minimize/system menu/resize; `ui/list.rs` loses the filter header (`FilterHeader`, `HEADER_HEIGHT`); scroll-into-view uses the bar height instead.
- **Dependencies**: `toml_edit` (format-preserving update of `ui.theme`). Caption glyphs use the system "Segoe Fluent Icons" font on Windows 11 (fallback "Segoe MDL2 Assets" on Windows 10).
- **Behavior**: Alt+F4, Win+arrows, Win+Z and taskbar actions are unchanged. Overlays (palette, dialogs) cover only the area below the bar, so the window controls stay usable.
