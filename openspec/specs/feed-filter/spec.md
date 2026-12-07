# feed-filter Specification

## Purpose

Lets the user narrow the article list to a single feed by picking it from a fuzzy-searchable list, and return to all feeds, without a sidebar.

## Requirements

### Requirement: Feed picker
`feed.go-to` SHALL open a feed picker overlay listing all subscribed feeds by title, sorted by title, each with its number of unread articles.
- **"All feeds" entry:** when at least one feed is subscribed, it SHALL be listed first; choosing it clears the filter.
- **Search:** typing SHALL narrow the list by fuzzy match on the title (including "All feeds"), best matches first.
- **Keys:** Up/Down and `Ctrl+J`/`Ctrl+K` move the highlight, Enter or a click chooses, Escape closes without changing the view.

#### Scenario: Open picker
- **WHEN** the user presses `f` with three feeds subscribed
- **THEN** the picker lists "All feeds" followed by the three feeds with their unread counts, and the text input is focused

#### Scenario: Fuzzy search
- **WHEN** the user types `twir` and a feed "This Week in Rust" exists
- **THEN** "This Week in Rust" is listed first

#### Scenario: No feeds
- **WHEN** no feeds are subscribed and the user runs `feed.go-to`
- **THEN** the picker shows "No feeds" and Enter does nothing

### Requirement: Filter the list to one feed
Choosing a feed in the picker SHALL:
- show only that feed's articles in the article list, with the same ordering and limit as the unfiltered list;
- clear the selection;
- show the feed title in the title bar's view slot instead of "All feeds".

The filter SHALL stay active while new articles arrive and SHALL reset when the application restarts.

#### Scenario: Choose a feed
- **WHEN** the user chooses "Rust Blog" in the picker
- **THEN** the list shows only Rust Blog articles
- **AND** the title bar's view slot shows "Rust Blog"

#### Scenario: New articles while filtered
- **WHEN** the list is filtered to one feed and a fetch adds articles to another feed
- **THEN** the filtered list does not show them

#### Scenario: Unfiltered view has no indicator
- **WHEN** no filter is active
- **THEN** the title bar shows no feed title; its view slot shows "All feeds"

### Requirement: Clear the filter
`view.all-feeds`, or choosing "All feeds" in the feed picker, SHALL clear the filter and show articles from all feeds again. If the filtered feed is removed, the filter SHALL be cleared automatically.

#### Scenario: Show all feeds
- **WHEN** the list is filtered and the user presses `F`
- **THEN** articles from all feeds are shown and the view slot shows "All feeds"

#### Scenario: All feeds from the picker
- **WHEN** the list is filtered and the user picks "All feeds" in the feed picker
- **THEN** articles from all feeds are shown and the view slot shows "All feeds"

#### Scenario: No filter active
- **WHEN** no filter is active and `view.all-feeds` runs
- **THEN** nothing changes
