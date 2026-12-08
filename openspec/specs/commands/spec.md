# commands Specification

## Purpose

Defines the named commands through which every user action runs, and the command palette that lists, filters and runs them, so the whole app can be driven from one keyboard entry point.

## Requirements

### Requirement: Command set
Every user action SHALL be available as a command with a stable id and a human-readable title. Commands SHALL take no arguments: they act on the current selection or view, or open a view that collects input. The command set SHALL include at least:

| id | title |
|---|---|
| `article.next` | Next article |
| `article.prev` | Previous article |
| `article.first` | First article |
| `article.last` | Last article |
| `article.open` | Open article in browser |
| `article.toggle-read` | Toggle read |
| `feed.add` | Add feed |
| `feed.remove` | Remove feed |
| `feed.go-to` | Go to feed |
| `view.all-feeds` | Show all feeds |
| `search.start` | Search articles |
| `search.clear` | Clear search |
| `feeds.fetch-all` | Fetch all feeds now |
| `feeds.import-opml` | Import OPML… |
| `feeds.export-opml` | Export OPML… |
| `palette.open` | Command palette |
| `ui.switch-theme` | Switch theme |
| `app.open-config` | Open config file |
| `app.quit` | Quit |

#### Scenario: Same behavior from every entry point
- **WHEN** a command is triggered by its key binding or from the command palette
- **THEN** it has the same effect in both cases

#### Scenario: Command not applicable
- **WHEN** a command that needs a selection (e.g. `article.open`) runs with nothing selected
- **THEN** nothing happens and no error is shown

#### Scenario: Quit
- **WHEN** `app.quit` runs
- **THEN** the application exits

#### Scenario: First and last
- **WHEN** `article.last` runs on a non-empty list
- **THEN** the last article becomes selected and is scrolled into view

#### Scenario: Search from the palette
- **WHEN** the user runs "Search articles" from the command palette
- **THEN** the palette closes and the search bar opens with its field focused

### Requirement: Command palette
`palette.open` SHALL open the command palette overlay. The palette SHALL list all commands by title together with their current key binding, if any, with the text input focused.

#### Scenario: Open palette
- **WHEN** no overlay is open and the user presses `Ctrl+P`
- **THEN** the palette opens listing every command with its binding
- **AND** the first entry is highlighted

#### Scenario: Binding shown reflects config
- **WHEN** the user has rebound `article.open` to `o`
- **THEN** the palette shows `o` next to "Open article in browser"

### Requirement: Fuzzy filtering
Typing in the palette SHALL narrow the list to commands whose title matches the typed text as a fuzzy (in-order, not necessarily contiguous) match, best matches first. Clearing the text SHALL show all commands again.

#### Scenario: Fuzzy match
- **WHEN** the user types `opbr`
- **THEN** "Open article in browser" is listed

#### Scenario: Best match first
- **WHEN** the user types `add`
- **THEN** "Add feed" is the first entry

#### Scenario: No match
- **WHEN** the typed text matches no command
- **THEN** the palette shows "No matching commands" and Enter does nothing

### Requirement: Palette navigation and running
In the palette, Up/Down and `Ctrl+J`/`Ctrl+K` SHALL move the highlight, Enter or a click SHALL run the highlighted command, and Escape SHALL close the palette without running anything. The palette SHALL close before the chosen command runs, so commands that open a view replace it.

#### Scenario: Run highlighted command
- **WHEN** the user highlights "Add feed" and presses Enter
- **THEN** the palette closes and the Add feed view opens

#### Scenario: Navigate with keys
- **WHEN** the palette shows several entries and the user presses Down twice
- **THEN** the third entry is highlighted

#### Scenario: Cancel
- **WHEN** the palette is open and the user presses Escape
- **THEN** the palette closes and no command runs
