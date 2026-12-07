# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: Frameless main window with invisible title bar`
- TO: `### Requirement: Frameless main window with title bar`

## MODIFIED Requirements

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

## REMOVED Requirements

### Requirement: Fetch indicator
**Reason**: Fetch progress moves to the status bar, which also shows the last update time and failing feeds.
**Migration**: See "Fetch status" in the `status-bar` capability. With `ui.status_bar = false` no fetch indicator is shown.
