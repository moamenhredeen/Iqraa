# search Specification

## Purpose
Lets the user find any stored article by typing a few words: the main article list narrows to the matching articles of the current view, including articles older than the 500 the list normally shows, and stays fully keyboard-driven.

## Requirements

### Requirement: Search bar
`search.start` SHALL open a single-line search bar at the bottom of the main window, between the article list and the status bar (at the very bottom when the status bar is hidden), and focus its text field.
- **Appearance:** the bar SHALL use the same surface, border line and small text as the status bar. It SHALL show a "/" glyph, the text field, the number of matches (e.g. "37 matches", "1 match", "No matches"), and the hint "Esc to clear".
- **Visibility:** the bar SHALL stay visible while a search is active, including while the focus is in the list. The article list SHALL end above it.
- **Running it again:** `search.start` while a search is active SHALL focus the field again and keep the query.

#### Scenario: Open search
- **WHEN** the user presses `/` in the article list
- **THEN** the search bar appears above the status bar with an empty, focused text field

#### Scenario: Back to the field
- **WHEN** a search for "rust" is active, the focus is in the list, and the user presses `/`
- **THEN** the field is focused again and still contains "rust"

### Requirement: Query matching
An article SHALL match when every word of the query matches the start of a word in the article's title, author or feed title. Words may match in any order and in different fields. Matching SHALL ignore case and diacritics. Punctuation in the query SHALL be treated as a word separator and SHALL NOT cause an error. A query without any words (empty or only spaces and punctuation) SHALL NOT filter the list.

#### Scenario: Words in any order
- **WHEN** the user searches for "survey rust"
- **THEN** "Rust 2024 survey results" matches

#### Scenario: Word prefix
- **WHEN** the user searches for "rust surv"
- **THEN** "Rust 2024 survey results" matches, and "Trust survey" does not (no word starts with "rust")

#### Scenario: Across fields
- **WHEN** the user searches for "rust release" and the feed "Rust Blog" has an article titled "Release notes"
- **THEN** that article matches

#### Scenario: Case and accents
- **WHEN** the user searches for "cafe"
- **THEN** an article titled "Café Culture" matches

#### Scenario: Special characters
- **WHEN** the user types `"c++" OR (` into the search field
- **THEN** no error is shown and articles containing the words "c" and "or" are listed

### Requirement: Search results
While a search with at least one word is active, the main article list SHALL show only the matching articles.
- **Scope:** articles of the current view (all feeds, or the filtered feed), taken from all stored articles, not only the 500 newest.
- **Order:** newest first, at most 500 results.
- **Rows:** the same row layout as the normal list.
- **Live update:** the results SHALL update while the user types, without needing Enter.
- **Selection:** a new query SHALL clear the selection and scroll the list to the top.
- **Empty result:** when nothing matches, the list SHALL show "No articles match "<query>"." in place of rows.

#### Scenario: Older article found
- **WHEN** 2,000 articles are stored and the user searches for a word that appears only in the 1,500th newest article's title
- **THEN** that article is listed

#### Scenario: Search within a feed
- **WHEN** the list is filtered to "Rust Blog" and the user searches for "release"
- **THEN** only Rust Blog articles matching "release" are listed

#### Scenario: Live results
- **WHEN** the user types "ru", then "rus"
- **THEN** the list updates after each keystroke

#### Scenario: Nothing matches
- **WHEN** the user searches for "zzzz" and no article matches
- **THEN** the list shows "No articles match "zzzz"." and the bar shows "No matches"

### Requirement: Search keys and focus
While the search field has focus, typed keys SHALL go into the field and SHALL NOT run key bindings.
- **Enter or Down:** moves the focus from the field to the list and selects the first result.
- **Result commands:** in the list, all article commands (`j`/`k`, `g`/`G`, Enter to open, `r` to toggle read, and others) SHALL work on the results as on the normal list.
- **Escape:** clears the search from the field or from the list, unless an overlay is open; then it closes the overlay first.
- **`search.clear`:** does the same as Escape.

#### Scenario: Navigate results
- **WHEN** the user types "rust" and presses Enter
- **THEN** the focus leaves the field, the first result is selected, and `j` selects the second result

#### Scenario: Open a result
- **WHEN** a result is selected and the user presses Enter
- **THEN** the article opens in the browser and is marked read, and the search stays active

#### Scenario: Typing does not run commands
- **WHEN** the search field has focus and the user types "jr"
- **THEN** the field contains "jr" and no article is moved or marked

### Requirement: Clearing the search
Clearing the search SHALL close the search bar and show the normal list of the current view again. The feed filter SHALL be unchanged. If the selected result is in the normal list it SHALL stay selected and be scrolled into view; otherwise nothing SHALL be selected.

#### Scenario: Escape returns to the list
- **WHEN** a search is active and the user presses Escape
- **THEN** the search bar disappears and the normal list is shown

#### Scenario: Selection kept
- **WHEN** the user selects a result that is among the 500 newest articles and presses Escape
- **THEN** that article stays selected in the normal list and is visible

#### Scenario: Filter unchanged
- **WHEN** the list is filtered to "Rust Blog", a search is active, and the user clears it
- **THEN** the list shows all Rust Blog articles again and the title bar still shows "Rust Blog"

### Requirement: Search stays current
While a search is active:
- New articles stored by a fetch that match the query SHALL appear in the results, without losing the selection.
- Changing the feed filter (`feed.go-to`, `view.all-feeds`) SHALL keep the query and show the matches in the new view.
- An article marked read or unread SHALL stay in the results with its new state.
- Title changes of feeds SHALL be reflected in matching by feed title.

#### Scenario: New matching article
- **WHEN** a search for "rust" is active and a fetch stores a new article titled "Rust 1.91 released"
- **THEN** it appears at the top of the results

#### Scenario: Switch feed while searching
- **WHEN** a search for "release" is active over all feeds and the user picks the feed "Rust Blog"
- **THEN** the list shows Rust Blog articles matching "release", and the search bar still contains "release"

#### Scenario: Mark read in results
- **WHEN** the user marks a result read with `r`
- **THEN** it stays in the results, shown as read
