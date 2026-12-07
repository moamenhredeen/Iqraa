# Spec Delta

## MODIFIED Requirements

### Requirement: Filter the list to one feed
Choosing a feed in the picker SHALL show only that feed's articles in the article list (same ordering and limit as the unfiltered list), clear the selection, and show the feed title in the title bar as the filter indicator. The filter SHALL stay active while new articles arrive and SHALL reset when the application restarts.

#### Scenario: Choose a feed
- **WHEN** the user chooses "Rust Blog" in the picker
- **THEN** the list shows only Rust Blog articles
- **AND** the title bar shows "Rust Blog" as the active filter

#### Scenario: New articles while filtered
- **WHEN** the list is filtered to one feed and a fetch adds articles to another feed
- **THEN** the filtered list does not show them

#### Scenario: Unfiltered view has no indicator
- **WHEN** no filter is active
- **THEN** the title bar shows no feed title and the list fills the area below the title bar
