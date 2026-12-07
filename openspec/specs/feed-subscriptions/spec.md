# feed-subscriptions Specification

## Purpose

Covers subscribing to feeds (including discovering a feed from a website URL) and unsubscribing, with subscriptions stored persistently in the local database.

## Requirements

### Requirement: Add feed view
The user SHALL be able to open an Add feed view from the article list, enter a URL, and subscribe after the URL has been checked.

#### Scenario: Open Add feed
- **WHEN** the user triggers the Add feed action from the article list
- **THEN** the Add feed view opens with an empty, focused URL input

#### Scenario: URL without scheme
- **WHEN** the user submits `example.com/feed.xml`
- **THEN** the URL is checked as `https://example.com/feed.xml`

### Requirement: Direct feed URL
When the submitted URL returns a valid RSS, Atom or JSON Feed document, the view SHALL show the feed's title and subscribe when the user confirms.

#### Scenario: Valid feed URL
- **WHEN** the user submits a URL that returns a valid feed
- **THEN** the view shows the feed title for confirmation
- **AND** confirming adds the subscription and closes the view

#### Scenario: Articles available immediately
- **WHEN** a feed has been added
- **THEN** its current articles appear in the article list without waiting for the next scheduled fetch

### Requirement: Feed autodiscovery
When the submitted URL returns an HTML page, the system SHALL look for feeds advertised in the page's alternate links (RSS, Atom, JSON Feed), resolving relative links against the page URL.

#### Scenario: One feed advertised
- **WHEN** the submitted page advertises exactly one feed
- **THEN** that feed is checked and shown for confirmation

#### Scenario: Several feeds advertised
- **WHEN** the submitted page advertises more than one feed
- **THEN** the view lists them and the user chooses one
- **AND** the chosen feed is checked and shown for confirmation

#### Scenario: No feed advertised
- **WHEN** the submitted page advertises no feeds
- **THEN** the view shows "no feed found" and stays open with the URL editable

### Requirement: Add feed errors
Errors while checking a URL SHALL be shown in the Add feed view, which SHALL stay open so the user can correct the input.

#### Scenario: Network or HTTP error
- **WHEN** the URL cannot be reached or returns an error status
- **THEN** the view shows the error and keeps the entered URL

#### Scenario: Not a feed
- **WHEN** the URL returns content that is neither a valid feed nor an HTML page
- **THEN** the view shows that the content is not a feed

#### Scenario: Already subscribed
- **WHEN** the user confirms a feed whose URL is already subscribed
- **THEN** the view shows "already subscribed" and no duplicate subscription is created

### Requirement: Remove feed with confirmation
The user SHALL be able to remove a feed with the `feed.remove` command (default Delete). The target SHALL be the filtered feed while a feed filter is active, and otherwise the feed of the selected article. Removal SHALL require confirmation and SHALL delete the feed and all its articles.

#### Scenario: Confirm removal
- **WHEN** no filter is active and the user runs `feed.remove` with an article selected
- **THEN** a confirmation view names the selected article's feed
- **AND** confirming deletes the feed and its articles and removes them from the list

#### Scenario: Remove the filtered feed
- **WHEN** the list is filtered to a feed and the user runs `feed.remove`
- **THEN** the confirmation view names the filtered feed, even if no article is selected
- **AND** confirming deletes it and clears the filter

#### Scenario: Cancel removal
- **WHEN** the confirmation view is open and the user cancels
- **THEN** the feed and its articles remain unchanged

#### Scenario: Nothing selected
- **WHEN** no filter is active and the user runs `feed.remove` with no article selected
- **THEN** nothing happens

### Requirement: Subscriptions persist
Subscriptions SHALL be stored in the local database and survive application restarts.

#### Scenario: Restart keeps feeds
- **WHEN** the user adds a feed and restarts the application
- **THEN** the feed is still subscribed and its articles are shown
