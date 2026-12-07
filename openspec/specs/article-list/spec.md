# article-list Specification

## Purpose

Defines the main view of Iqraa: a single list of articles from all subscribed feeds, keyboard navigation, opening articles in the browser, and read/unread state.

## Requirements

### Requirement: Article list content and order
The main view SHALL show articles from all subscribed feeds, newest first by published date (falling back to fetch time), limited to the 500 newest. Each row SHALL show the unread state, the feed title, the article title and the article's age relative to now.

#### Scenario: Mixed feeds
- **WHEN** two feeds have articles published at different times
- **THEN** the list interleaves them, newest first

#### Scenario: Empty state
- **WHEN** no feeds are subscribed
- **THEN** the list shows a hint how to add a feed

#### Scenario: More than 500 articles
- **WHEN** more than 500 articles are stored
- **THEN** only the 500 newest are shown

#### Scenario: New articles arrive
- **WHEN** a background fetch stores new articles
- **THEN** the list updates to include them without losing the current selection

### Requirement: Keyboard navigation
The user SHALL be able to move the selection with `j`/Down (next) and `k`/Up (previous). The selected row SHALL stay visible by scrolling the list as needed.

#### Scenario: Move down
- **WHEN** an article is selected and the user presses `j`
- **THEN** the next article becomes selected

#### Scenario: First key press
- **WHEN** nothing is selected and the user presses `j` or `k`
- **THEN** the first article becomes selected

#### Scenario: Boundaries
- **WHEN** the last article is selected and the user presses `j`
- **THEN** the selection stays on the last article

#### Scenario: Scroll follows selection
- **WHEN** the selection moves to a row outside the visible area
- **THEN** the list scrolls so the selected row is visible

### Requirement: Open article in browser
Opening an article (Enter on the selected row, or double-clicking a row) SHALL open the article's link in the system default browser and mark the article read.

#### Scenario: Open selected
- **WHEN** an unread article is selected and the user presses Enter
- **THEN** its link opens in the default browser
- **AND** the article shows as read

#### Scenario: Article without link
- **WHEN** the selected article has no link and the user presses Enter
- **THEN** no browser opens and the article state is unchanged

### Requirement: Toggle read state
The user SHALL be able to toggle the selected article between read and unread with `r`. Read state SHALL persist across restarts.

#### Scenario: Mark unread
- **WHEN** a read article is selected and the user presses `r`
- **THEN** the article shows as unread

#### Scenario: Persistence
- **WHEN** the user marks an article read and restarts the application
- **THEN** the article is still shown as read

### Requirement: Temporary key bindings
Until configurable key bindings exist, the article list SHALL provide fixed keys: `a` opens Add feed, Delete starts Remove feed for the selected article's feed, and F5 fetches all feeds now.

#### Scenario: Add feed key
- **WHEN** no overlay is open and the user presses `a`
- **THEN** the Add feed view opens

#### Scenario: Fetch now key
- **WHEN** no overlay is open and the user presses F5
- **THEN** all feeds not already being fetched are fetched
