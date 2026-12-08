# Spec Delta

## MODIFIED Requirements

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
