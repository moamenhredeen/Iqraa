# Spec Delta

## MODIFIED Requirements

### Requirement: Default key bindings
Without user configuration, the following bindings SHALL be active:

| key | command |
|---|---|
| `j`, `Down` | `article.next` |
| `k`, `Up` | `article.prev` |
| `g`, `Home` | `article.first` |
| `G`, `End` | `article.last` |
| `Enter` | `article.open` |
| `r` | `article.toggle-read` |
| `a` | `feed.add` |
| `Delete` | `feed.remove` |
| `f` | `feed.go-to` |
| `F` | `view.all-feeds` |
| `/` | `search.start` |
| `F5` | `feeds.fetch-all` |
| `Ctrl+P` | `palette.open` |
| `Ctrl+Q` | `app.quit` |

#### Scenario: Default binding
- **WHEN** there is no config file and the user presses `j` in the article list
- **THEN** `article.next` runs

#### Scenario: Unbound command
- **WHEN** a command has no binding (e.g. `app.open-config` by default)
- **THEN** it is still available from the command palette

#### Scenario: Slash starts search
- **WHEN** there is no config file and the user presses `/` in the article list
- **THEN** `search.start` runs
