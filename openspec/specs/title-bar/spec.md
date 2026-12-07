# title-bar Specification

## Purpose

Replaces the operating system's window frame with a Zed-style title bar: a visible surface that still behaves like a native title bar and shows the account and the current view.

## Requirements

### Requirement: Frameless main window with title bar
The main window SHALL have no operating-system title bar or frame. Its own title bar, about 32 px high, SHALL span the top of the window. In the style of the Zed editor, the title bar SHALL be visible as a separate surface: a background slightly different from the content (lighter in dark themes, darker in light themes, derived from the current theme) and a 1 px border line between it and the content. The status bar SHALL use the same surface color and border color. On Windows the window SHALL keep the system drop shadow and rounded corners.

#### Scenario: Window appearance
- **WHEN** the main window opens
- **THEN** it shows no native title bar
- **AND** the top bar has a slightly different background from the article list, separated from it by a thin border line

#### Scenario: Follows the theme
- **WHEN** the user switches from a dark to a light theme
- **THEN** the title bar's surface and border colors change with the theme and stay distinguishable from the content

### Requirement: Title bar content
Like a project and branch name in Zed, the left side of the title bar SHALL show the account name, followed by the current view.
- **Account name:** "Local", the only account. It is static until accounts exist, and clicking it does nothing.
- **View slot:** styled like Zed's branch switcher. It SHALL be a borderless button with muted text, getting a subtle rounded background only on hover.
  - It SHALL show "All feeds" without a feed filter, or the filtered feed's title, truncated when long.
  - It SHALL have no "×" and no pill background.
  - Clicking it SHALL open the feed picker, as with `feed.go-to`. The filter is cleared by picking "All feeds" there, or with `view.all-feeds`.
- **Window buttons:** minimize, maximize/restore and close SHALL be on the right, drawn as small muted glyphs without a button background until hovered. The maximize button SHALL show a restore symbol while the window is maximized.

No application name and no key hint SHALL be shown.

#### Scenario: Unfiltered
- **WHEN** no feed filter is active
- **THEN** the title bar shows "Local" followed by "All feeds" on the left, and the three muted window buttons on the right

#### Scenario: Filtered
- **WHEN** the list is filtered to "Rust Blog"
- **THEN** the title bar shows "Local" followed by "Rust Blog" in the same borderless style as "All feeds", without a "×" or any shortcut hint

#### Scenario: Clear from chip
- **WHEN** the list is filtered and the user clicks the view slot (which replaces the former chip) and picks "All feeds"
- **THEN** the filter is cleared, as with `view.all-feeds`, and the slot shows "All feeds"

#### Scenario: Open feed picker from the slot
- **WHEN** the user clicks the view slot
- **THEN** the feed picker opens

### Requirement: Window buttons
The minimize button SHALL minimize the window. The maximize button SHALL maximize the window, or restore it when maximized. The close button SHALL behave like closing a native window (on Windows, Iqraa keeps running in the tray). Buttons SHALL show a hover state; the close button's hover state SHALL be red.

#### Scenario: Minimize
- **WHEN** the user clicks the minimize button
- **THEN** the window is minimized to the taskbar

#### Scenario: Maximize and restore
- **WHEN** the user clicks the maximize button and then the restore button
- **THEN** the window is maximized and then restored to its previous size and position

#### Scenario: Close
- **WHEN** the user clicks the close button on Windows
- **THEN** the window closes and Iqraa keeps running in the tray

### Requirement: Native move and window menu
Dragging the title bar (outside the buttons) SHALL move the window using the operating system's own move behavior, including snapping to screen edges. Double-clicking the title bar SHALL toggle maximize. Right-clicking the title bar SHALL open the system window menu.

#### Scenario: Drag to move
- **WHEN** the user drags the title bar
- **THEN** the window follows the pointer

#### Scenario: Snap to screen edge
- **WHEN** the user drags the title bar to the left screen edge on Windows
- **THEN** the window snaps to the left half of the screen

#### Scenario: Double-click
- **WHEN** the user double-clicks the title bar of a restored window
- **THEN** the window is maximized

#### Scenario: System menu
- **WHEN** the user right-clicks the title bar
- **THEN** the system window menu (Restore, Move, Size, Minimize, Maximize, Close) opens

### Requirement: Edge resizing
While the window is not maximized, dragging within a few pixels of any window edge or corner SHALL resize the window in that direction, using the operating system's resize behavior, and the pointer SHALL show the matching resize cursor.

#### Scenario: Resize from corner
- **WHEN** the user drags the bottom-right corner
- **THEN** the window grows or shrinks in both directions

#### Scenario: No resizing when maximized
- **WHEN** the window is maximized
- **THEN** the edges do not resize the window

### Requirement: Maximized window respects the taskbar
A maximized window SHALL fill the monitor's work area without covering the Windows taskbar.

#### Scenario: Maximize with taskbar visible
- **WHEN** the user maximizes the window on a monitor with a visible taskbar
- **THEN** the taskbar remains visible and usable

### Requirement: Keyboard window management
Standard Windows keyboard window management SHALL keep working: Alt+F4 closes the window, Win+arrow keys snap/maximize/minimize it, and Alt+Space opens the system window menu.

#### Scenario: Alt+Space
- **WHEN** the window has focus and the user presses Alt+Space
- **THEN** the system window menu opens

#### Scenario: Win+Up
- **WHEN** the window has focus and the user presses Win+Up
- **THEN** the window is maximized
