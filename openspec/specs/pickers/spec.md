# pickers Specification

## Purpose

Defines the shared look and behavior of picker overlays (command palette, feed picker): a light, floating search card that is quick to scan and quick to dismiss.

## Requirements

### Requirement: Floating picker card
Pickers SHALL appear as a card about 560 px wide, horizontally centered near the top of the content area, with rounded corners, a thin border and a soft drop shadow. The content behind a picker SHALL NOT be dimmed. The card's height SHALL NOT change while the user types.

#### Scenario: Open palette
- **WHEN** the user opens the command palette
- **THEN** a floating card appears near the top and the article list behind it stays fully visible and undimmed

### Requirement: Dismiss on outside click
Clicking anywhere outside a picker card SHALL close the picker without choosing anything. The click SHALL NOT also act on what is underneath (e.g. it does not select an article).

#### Scenario: Click outside
- **WHEN** the palette is open and the user clicks on the article list beside it
- **THEN** the palette closes and the article selection does not change

### Requirement: Picker input and rows
The query input SHALL have no box of its own and SHALL be separated from the results by a thin divider. Result rows SHALL be compact. The highlighted row SHALL have a subtle rounded background, and other rows SHALL show a lighter background on hover. The results scrollbar SHALL be thin, visible only while the pointer is over the results or they are being scrolled, and SHALL NOT cover row content.

#### Scenario: Highlight follows keys
- **WHEN** the user presses Down in a picker
- **THEN** the subtle background moves to the next row

### Requirement: Match highlighting
While a query is entered, the characters of each result that match the query SHALL be shown in the theme's accent color.

#### Scenario: Highlighted characters
- **WHEN** the user types `opbr` in the command palette
- **THEN** in "Open article in browser" the matched letters are shown in the accent color

### Requirement: Key bindings and details
The command palette SHALL show each command's key bindings right-aligned as small key chips (one chip per binding). The feed picker SHALL show the unread count right-aligned as muted text.

#### Scenario: Key chips
- **WHEN** the palette lists "Next article" with default bindings
- **THEN** the row shows the chips "j" and "Down" on the right

#### Scenario: Unread count
- **WHEN** the feed picker lists a feed with 3 unread articles
- **THEN** the row shows "3 unread" in muted text on the right
