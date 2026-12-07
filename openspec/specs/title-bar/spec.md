# title-bar Specification

## Purpose

Replaces the operating system's window frame with an invisible title bar area that still behaves like a native title bar, so the window looks clean, as if it had no title bar at all.

## Requirements

### Requirement: Frameless main window with invisible title bar
The main window SHALL have no operating-system title bar or frame. A title bar area about 32 px high SHALL span the top of the window. It SHALL be visually indistinguishable from the content below: same background as the content, no border, separator or shadow line. On Windows the window SHALL keep the system drop shadow and rounded corners.

#### Scenario: Window appearance
- **WHEN** the main window opens
- **THEN** it shows no native title bar
- **AND** the top area has the same background as the article list, with no visible edge between them

### Requirement: Title bar content
The title bar area SHALL show the application name "Iqraa" in small muted text, centered horizontally on the window. Minimize, maximize/restore and close buttons SHALL be on the right, drawn as small muted glyphs without a button background until hovered. The maximize button SHALL show a restore symbol while the window is maximized. While a feed filter is active, the area SHALL show the filtered feed's title as a chip on the left: a small rounded pill with a subtle background and a "×" that clears the filter when clicked. No key hint SHALL be shown. Without a filter, the left side SHALL be empty.

#### Scenario: Unfiltered
- **WHEN** no feed filter is active
- **THEN** the top area shows "Iqraa" centered and the three muted window buttons on the right

#### Scenario: Filtered
- **WHEN** the list is filtered to "Rust Blog"
- **THEN** the top area also shows a "Rust Blog" chip on the left, without any shortcut hint

#### Scenario: Clear from chip
- **WHEN** the user clicks the chip's "×"
- **THEN** the filter is cleared, as with `view.all-feeds`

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

### Requirement: Fetch indicator
While any feed is being fetched, the title bar SHALL show a small muted "Fetching…" label next to the window buttons; it SHALL disappear when all fetches have finished.

#### Scenario: Fetch running
- **WHEN** a fetch cycle is in progress
- **THEN** "Fetching…" is shown in the title bar

#### Scenario: Idle
- **WHEN** no feed is being fetched
- **THEN** no fetch label is shown
