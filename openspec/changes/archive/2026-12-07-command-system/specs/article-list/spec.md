# Spec Delta

## MODIFIED Requirements

### Requirement: Article list content and order
The main view SHALL show articles from all subscribed feeds, or only from the filtered feed while a feed filter is active, newest first by published date (falling back to fetch time), limited to the 500 newest. Each row SHALL show the unread state, the feed title, the article title and the article's age relative to now.

#### Scenario: Mixed feeds
- **WHEN** two feeds have articles published at different times and no filter is active
- **THEN** the list interleaves them, newest first

#### Scenario: Empty state
- **WHEN** no feeds are subscribed
- **THEN** the list shows a hint how to add a feed

#### Scenario: Empty filtered feed
- **WHEN** the list is filtered to a feed that has no articles
- **THEN** the list shows that this feed has no articles

#### Scenario: More than 500 articles
- **WHEN** more than 500 articles are stored
- **THEN** only the 500 newest are shown

#### Scenario: New articles arrive
- **WHEN** a background fetch stores new articles
- **THEN** the list updates to include them without losing the current selection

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

## REMOVED Requirements

### Requirement: Temporary key bindings
**Reason**: Superseded by configurable key bindings and the command set.
**Migration**: The same keys stay bound by default (`a` → `feed.add`, Delete → `feed.remove`, F5 → `feeds.fetch-all`); see the `keybindings` and `commands` capabilities.
