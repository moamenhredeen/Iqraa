# article-list Specification

## Purpose

Defines the main view of Iqraa: a single list of articles from all subscribed feeds, keyboard navigation, opening articles in the browser, and read/unread state.

## Requirements

### Requirement: Article list content and order
The main view SHALL show articles from all subscribed feeds, or only from the filtered feed while a feed filter is active, newest first by published date (falling back to fetch time), limited to the 500 newest.
- **Search:** while a search is active, the list SHALL show the matching articles of that view instead (see the `search` capability).
- **Row content:** each row SHALL show the unread state, the article title and the article's age relative to now, and, while no feed filter is active, the feed title.
- **Filtered rows:** while a filter is active the feed title column SHALL be hidden (every row would repeat the same feed) and the article title SHALL use the freed space.

#### Scenario: Mixed feeds
- **WHEN** two feeds have articles published at different times and no filter is active
- **THEN** the list interleaves them, newest first, each row naming its feed

#### Scenario: Filtered rows omit the feed
- **WHEN** the list is filtered to "Rust Blog"
- **THEN** rows show no feed title column

#### Scenario: Empty state
- **WHEN** no feeds are subscribed
- **THEN** the list shows a hint how to add a feed

#### Scenario: Empty filtered feed
- **WHEN** the list is filtered to a feed that has no articles
- **THEN** the list shows that this feed has no articles

#### Scenario: More than 500 articles
- **WHEN** more than 500 articles are stored and no search is active
- **THEN** only the 500 newest are shown

#### Scenario: New articles arrive
- **WHEN** a background fetch stores new articles
- **THEN** the list updates to include them without losing the current selection

#### Scenario: Search replaces the list
- **WHEN** a search for "rust" is active
- **THEN** the list shows only articles matching "rust", in the same row layout

### Requirement: Keyboard navigation
The user SHALL be able to move the selection with the `article.next` and `article.prev` commands (default `j`/Down and `k`/Up). The selected row SHALL stay visible by scrolling the list as needed.

#### Scenario: Move down
- **WHEN** an article is selected and the user runs `article.next` (default `j`)
- **THEN** the next article becomes selected

#### Scenario: First key press
- **WHEN** nothing is selected and the user runs `article.next` or `article.prev`
- **THEN** the first article becomes selected

#### Scenario: Boundaries
- **WHEN** the last article is selected and the user runs `article.next`
- **THEN** the selection stays on the last article

#### Scenario: Scroll follows selection
- **WHEN** the selection moves to a row outside the visible area
- **THEN** the list scrolls so the selected row is visible

### Requirement: Open article in browser
Opening an article (the `article.open` command, default Enter, or double-clicking a row) SHALL open the article's link in the system default browser and mark the article read.

#### Scenario: Open selected
- **WHEN** an unread article is selected and the user runs `article.open` (default Enter)
- **THEN** its link opens in the default browser
- **AND** the article shows as read

#### Scenario: Article without link
- **WHEN** the selected article has no link and the user runs `article.open`
- **THEN** no browser opens and the article state is unchanged

### Requirement: Toggle read state
The user SHALL be able to toggle the selected article between read and unread with the `article.toggle-read` command (default `r`). Read state SHALL persist across restarts.

#### Scenario: Mark unread
- **WHEN** a read article is selected and the user runs `article.toggle-read` (default `r`)
- **THEN** the article shows as unread

#### Scenario: Persistence
- **WHEN** the user marks an article read and restarts the application
- **THEN** the article is still shown as read

### Requirement: Row appearance
Unread article titles SHALL be shown in full-strength text and read article titles clearly muted. Feed titles and ages SHALL use smaller, muted text. The selected row SHALL have a subtle rounded background inset from the window edges, and other rows SHALL show a lighter background while hovered. Long titles SHALL be clipped to one line.

#### Scenario: Read versus unread
- **WHEN** one article is read and the next is unread
- **THEN** the unread title is visibly brighter than the read one

#### Scenario: Hover
- **WHEN** the pointer moves over a row that is not selected
- **THEN** that row shows a light background

### Requirement: Scrolling without a scrollbar
The article list SHALL NOT show a scrollbar, neither on hover nor while scrolling. The list SHALL still scroll with the mouse wheel and the touchpad. Keyboard navigation SHALL keep the selected row visible as before. Rows SHALL use the full width between the window's side insets.

#### Scenario: Hovering a long list
- **WHEN** the pointer is over a list that is longer than the window
- **THEN** no scrollbar is shown

#### Scenario: Wheel scrolling
- **WHEN** the user turns the mouse wheel over a list that is longer than the window
- **THEN** the list scrolls, and the selection does not change

### Requirement: Responsive long lists
Scrolling, moving the selection, hovering rows and opening overlays SHALL respond as quickly with a full list of 500 articles as with a few. The work done per update SHALL depend on the number of visible rows, not on the number of listed articles. Scrolling SHALL NOT show blank areas where rows should be.

#### Scenario: Full list
- **WHEN** the list shows 500 articles
- **THEN** moving the selection with `j` and `k`, hovering rows and opening the command palette respond without a noticeable delay, as they do with 20 articles

#### Scenario: Fast scrolling
- **WHEN** the user scrolls quickly through the list with the mouse wheel or touchpad
- **THEN** every visible part of the list shows rows, with no empty gaps
