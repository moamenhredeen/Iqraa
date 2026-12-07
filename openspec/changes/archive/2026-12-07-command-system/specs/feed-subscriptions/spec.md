# Spec Delta

## MODIFIED Requirements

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
