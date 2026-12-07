# Spec Delta

## MODIFIED Requirements

### Requirement: Article list content and order
The main view SHALL show articles from all subscribed feeds, or only from the filtered feed while a feed filter is active, newest first by published date (falling back to fetch time), limited to the 500 newest. Each row SHALL show the unread state, the article title and the article's age relative to now, and, while no feed filter is active, the feed title. While a filter is active the feed title column SHALL be hidden (every row would repeat the same feed) and the article title SHALL use the freed space.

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
- **WHEN** more than 500 articles are stored
- **THEN** only the 500 newest are shown

#### Scenario: New articles arrive
- **WHEN** a background fetch stores new articles
- **THEN** the list updates to include them without losing the current selection

## ADDED Requirements

### Requirement: Row appearance
Unread article titles SHALL be shown in full-strength text and read article titles clearly muted. Feed titles and ages SHALL use smaller, muted text. The selected row SHALL have a subtle rounded background inset from the window edges, and other rows SHALL show a lighter background while hovered. Long titles SHALL be clipped to one line.

#### Scenario: Read versus unread
- **WHEN** one article is read and the next is unread
- **THEN** the unread title is visibly brighter than the read one

#### Scenario: Hover
- **WHEN** the pointer moves over a row that is not selected
- **THEN** that row shows a light background

### Requirement: Unobtrusive scrollbar
The article list's scrollbar SHALL be thin and SHALL only be visible while the pointer is over the list or the list is being scrolled. It SHALL NOT cover row content.

#### Scenario: Idle list
- **WHEN** the pointer is outside the list
- **THEN** no scrollbar is visible

#### Scenario: Hover shows scrollbar
- **WHEN** the pointer is over a list that is longer than the window
- **THEN** a thin scrollbar appears at the right edge, in the gap beside the rows
