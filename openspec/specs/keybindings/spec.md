# keybindings Specification

## Purpose

Maps keyboard keys to commands, with vim-ish defaults that users can override or remove in the config file, so every command can be bound to the key the user prefers.

## Requirements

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

### Requirement: Bindings are active only without an overlay
Key bindings SHALL apply only while no overlay is open and no text input has focus. Inside overlays, each overlay defines its own keys, and Escape closes the overlay.

#### Scenario: Typing in a view
- **WHEN** the Add feed view is open and the user types `j`
- **THEN** `j` is entered into the URL field and the article selection does not change

### Requirement: User bindings from config
The `[keys]` table of the config file SHALL map key chords to command ids. A user entry SHALL replace the default binding of that chord, and binding a chord to the empty string SHALL remove it. Default bindings for other chords SHALL stay active. Several chords MAY run the same command.

#### Scenario: Rebind
- **WHEN** the config contains `"o" = "article.open"`
- **THEN** pressing `o` opens the selected article
- **AND** `Enter` still opens it too (default kept)

#### Scenario: Override a default chord
- **WHEN** the config contains `"r" = "feeds.fetch-all"`
- **THEN** pressing `r` fetches all feeds and no longer toggles read state

#### Scenario: Unbind
- **WHEN** the config contains `"Delete" = ""`
- **THEN** pressing Delete does nothing

### Requirement: Chord syntax
A chord SHALL be written as optional modifiers `ctrl`, `alt`, `shift` joined with `+` to a key. The key SHALL be a single character, or a named key (`enter`, `escape`, `space`, `tab`, `backspace`, `delete`, `insert`, `home`, `end`, `pageup`, `pagedown`, `up`, `down`, `left`, `right`, `f1`–`f12`). Modifier and named-key names SHALL be case-insensitive. A single character SHALL match the character the key produces, so `G` means Shift+g.

#### Scenario: Modifier chord
- **WHEN** the config contains `"Ctrl+Shift+F" = "feed.go-to"`
- **THEN** pressing Ctrl+Shift+F opens the feed picker

#### Scenario: Uppercase character
- **WHEN** the user presses Shift+g with default bindings
- **THEN** `article.last` runs

### Requirement: Invalid bindings
A binding whose chord cannot be parsed, or whose command id does not exist, SHALL be ignored and reported as a config problem. All other bindings SHALL stay active.

#### Scenario: Unknown command
- **WHEN** the config contains `"x" = "article.explode"`
- **THEN** pressing `x` does nothing
- **AND** the startup notice reports the unknown command `article.explode`

#### Scenario: Unparsable chord
- **WHEN** the config contains `"ctrl+" = "palette.open"`
- **THEN** the binding is ignored and reported as a config problem
