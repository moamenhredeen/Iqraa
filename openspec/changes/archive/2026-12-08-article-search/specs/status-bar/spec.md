# Spec Delta

## MODIFIED Requirements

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
