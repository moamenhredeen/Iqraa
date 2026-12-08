# Spec Delta

## MODIFIED Requirements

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
