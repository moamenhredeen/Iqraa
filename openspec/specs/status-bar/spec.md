# status-bar Specification

## Purpose
A quiet bar at the bottom of the main window that shows where the user is in the list, how much is unread, whether feeds are up to date or failing, and short feedback for completed actions, on the same Zed-style surface as the title bar.

## Requirements

### Requirement: Status bar placement and appearance
When enabled, the main window SHALL show a single-line status bar, about 30 px high, along its bottom edge, below the article list. In the style of the Zed editor, it SHALL be a visible surface matching the title bar: the same background color (slightly different from the content) and a 1 px border line between it and the content. Its text SHALL be small and muted. It SHALL have three sections: view counts on the left, a transient message in the center, and fetch status plus the palette key hint on the right. Overlays SHALL NOT cover the status bar. The article list SHALL end above the status bar, so no article row is hidden behind it.

#### Scenario: Visible by default
- **WHEN** the application starts without a `ui.status_bar` setting
- **THEN** the status bar is shown at the bottom of the main window, on the same surface color as the title bar and separated from the list by a thin border line

#### Scenario: Overlay open
- **WHEN** the command palette is open
- **THEN** the status bar stays visible and unchanged below it

#### Scenario: Last row reachable
- **WHEN** the user moves the selection to the last article
- **THEN** that article is scrolled fully into view above the status bar

### Requirement: View counts and position
The left section SHALL show the unread count and the article count of the current view (all feeds, or the filtered feed), e.g. "12 unread · 340 articles". When the view has more articles than the list shows, the count SHALL say so, e.g. "12 unread · 500 of 1234 articles".

While a search is active, the section SHALL instead show the unread count and the number of matches in the view, e.g. "2 unread · 37 matches". When there are more matches than the list shows, it SHALL say so, e.g. "500 of 812 matches".

When an article is selected, the section SHALL also show its 1-based position in the list and the number of listed articles, e.g. "14/340". The counts SHALL update when articles are marked read or unread, when new articles arrive, when the filter changes, and when the search query changes. With no feeds subscribed the section SHALL be empty.

#### Scenario: All feeds
- **WHEN** no filter is active and 340 articles are listed, 12 of them unread, and the 14th is selected
- **THEN** the left section shows "12 unread · 340 articles" and "14/340"

#### Scenario: Filtered
- **WHEN** the list is filtered to a feed with 20 articles, 3 unread
- **THEN** the left section shows "3 unread · 20 articles"

#### Scenario: Marking read
- **WHEN** the user toggles an unread article to read
- **THEN** the unread count drops by one

#### Scenario: More articles than listed
- **WHEN** the view has 1234 articles but the list shows the newest 500
- **THEN** the left section shows "500 of 1234 articles"

#### Scenario: Searching
- **WHEN** a search matches 37 articles of the view, 2 of them unread
- **THEN** the left section shows "2 unread · 37 matches"

### Requirement: Fetch status
The right section SHALL show the fetch status:
- While feeds are being fetched: progress as finished/started feeds, e.g. "Fetching 3/12…". Fetches started while others still run count into the same progress, which resets once all fetches have finished.
- Otherwise: the time since the most recent successful fetch of any feed, e.g. "Updated just now", "Updated 5 min ago", "Updated 2 h ago", "Updated 3 d ago"; "Never updated" when no feed has been fetched yet. The relative time SHALL refresh at least once a minute.
- When one or more feeds failed on their most recent fetch: additionally "1 feed failed" / "N feeds failed" in the theme's danger color. Hovering this label SHALL show the failing feeds with their error (at most 10, then "+N more"). The label SHALL disappear once those feeds fetch successfully again.

With no feeds subscribed, no fetch status SHALL be shown.

#### Scenario: Fetch running
- **WHEN** a fetch of 12 feeds is in progress and 3 have finished
- **THEN** the right section shows "Fetching 3/12…"

#### Scenario: Idle
- **WHEN** no fetch runs and the last successful fetch was 5 minutes ago
- **THEN** the right section shows "Updated 5 min ago"

#### Scenario: Failing feeds
- **WHEN** 2 feeds failed on their last fetch
- **THEN** "2 feeds failed" is shown in the danger color, and hovering it lists both feeds with their errors

#### Scenario: Failure persists across restart
- **WHEN** the application restarts while a feed's last fetch had failed
- **THEN** "1 feed failed" is shown before the next fetch

### Requirement: Palette key hint
The right section SHALL end with the key bound to `palette.open` followed by "Commands" (e.g. "Ctrl+P Commands"), using the current key bindings. When `palette.open` has no key binding, no hint SHALL be shown.

#### Scenario: Default binding
- **WHEN** `palette.open` is bound to Ctrl+P
- **THEN** the status bar shows "Ctrl+P Commands"

#### Scenario: Rebound
- **WHEN** the config binds `palette.open` to `ctrl+shift+p` instead
- **THEN** the status bar shows "Ctrl+Shift+P Commands"

### Requirement: Transient messages
The center section SHALL show short feedback messages for about 4 seconds, after which they disappear. A new message SHALL replace the current one and restart the time. Messages SHALL be shown for:
- A fetch cycle that stored new articles while the main window has focus (when no toast is shown): "7 new articles" / "1 new article".
- A `feeds.fetch-all` cycle that stored no new articles: "No new articles".
- A finished OPML import: "8 feeds imported" / "1 feed imported".
- A finished OPML export: "Exported 12 feeds".

Errors SHALL NOT be reported as transient messages; they keep using notices.

#### Scenario: Focused fetch
- **WHEN** a scheduled fetch stores 7 new articles while the window has focus
- **THEN** "7 new articles" appears in the status bar and disappears after about 4 seconds

#### Scenario: Manual fetch, nothing new
- **WHEN** the user runs `feeds.fetch-all` and no feed has new articles
- **THEN** "No new articles" appears in the status bar

#### Scenario: Scheduled fetch, nothing new
- **WHEN** a scheduled fetch stores no new articles
- **THEN** no message is shown

#### Scenario: Replaced
- **WHEN** a message is showing and another event produces a new message
- **THEN** only the new message is shown, for its full duration

### Requirement: Hiding the status bar
When `ui.status_bar` is `false`, the status bar SHALL NOT be shown and the article list SHALL use the full height below the title bar. Results that would be transient messages for OPML import and export SHALL then be shown as notices; the other transient messages SHALL be dropped.

#### Scenario: Hidden
- **WHEN** the config sets `ui.status_bar = false`
- **THEN** no status bar is shown and an OPML import reports its result in a notice
