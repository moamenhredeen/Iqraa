# Proposal

## Why

Iqraa is meant to be driven entirely from the keyboard and configured through a file, with no settings UI. core-app shipped fixed, hardcoded keys and constants (fetch every 30 minutes, 4 feeds at a time). This change adds the command layer that every later feature hangs off (tray menu, sidebar, extras): one registry of commands, reachable from a command palette, from configurable key bindings, and from a TOML config file.

## What Changes

- **Command registry**: every user action becomes a named command with a stable id (e.g. `article.open`, `feed.add`) and a title. Commands take no arguments: they act on the current selection or current view, and commands that need input open their own view (as Add feed already does).
- **Command palette** (default `Ctrl+P`): an overlay that lists all commands with their current key binding, narrows them with fuzzy matching on the title, and runs the chosen one.
- **Feed picker and feed filter**: a `feed.go-to` command opens a fuzzy picker over subscribed feeds (with unread counts). Choosing a feed filters the article list to that feed and shows a small indicator. `view.all-feeds` clears the filter. The palette and the feed picker share one generic picker component.
- **Configuration file** `%APPDATA%\iqraa\config.toml` with `[fetch]` (interval, max concurrent), `[ui]` (theme) and `[keys]` (key bindings). It is optional, and missing values use defaults. It is read once at startup; changes need a restart. An `app.open-config` command opens it in the default editor, creating a commented default file first if none exists.
- **Config problems are visible**: invalid TOML or invalid values fall back to defaults, and a notice overlay at startup lists each problem.
- **Configurable key bindings** with vim-ish defaults (j/k, g/G, Enter, r, a, f, F, Delete, F5, Ctrl+P, Ctrl+Q). User bindings override defaults per key, and a binding to `""` unbinds that key. This replaces core-app's hardcoded keymap. **BREAKING** (behavior): keys are now defined by the keymap; the defaults keep all core-app keys.
- **Remove feed** acts on the filtered feed when a filter is active, otherwise on the selected article's feed.
- New commands with default bindings: `article.first` (`g`), `article.last` (`G`), `feed.go-to` (`f`), `view.all-feeds` (`F`), `palette.open` (`Ctrl+P`), `app.open-config`, `app.quit` (`Ctrl+Q`).

## Capabilities

### New Capabilities
- `commands`: the set of commands (id, title, behavior when not applicable) and the command palette overlay (listing, fuzzy filtering, running).
- `keybindings`: key-to-command mapping, default bindings, user overrides and unbinding from config, chord syntax, and when bindings are active.
- `configuration`: config file location, sections and defaults, validation and the startup problem notice, restart-to-apply, and the `app.open-config` command.
- `feed-filter`: feed picker overlay and filtering the article list to one feed, the filter indicator, and clearing the filter.

### Modified Capabilities
- `article-list`: list content respects the active feed filter, including its empty state. Navigation, open and toggle-read move from fixed keys to commands with default bindings. The "Temporary key bindings" requirement is removed (superseded by `keybindings`).
- `feed-fetching`: the fetch interval and the maximum number of concurrent fetches come from configuration (defaults 30 minutes and 4).
- `feed-subscriptions`: Remove feed targets the filtered feed when a filter is active.

## Impact

- **Code**: new `commands` module (registry and dispatch), `config` module (load, validate, defaults, open), `keymap` module (chord parsing and matching), and `ui/picker.rs` (generic fuzzy picker); `app.rs` replaces `key_to_message` with keymap lookup and gains the palette, feed picker, filter state and config notice overlays. `db::articles::list_newest` gains an optional feed filter, and there is a new query for feeds with unread counts. The fetcher takes the interval and concurrency from config.
- **Dependencies**: `toml` + `serde` (config), `nucleo-matcher` (fuzzy matching).
- **Files**: reads `%APPDATA%\iqraa\config.toml`; writes it only when `app.open-config` runs and the file does not exist.
- **Non-goals**: hot reload of config, a settings UI, multi-key sequences (`gg`), an "unread only" filter, per-feed fetch intervals, tray menu (windows-shell), sidebar (extras).
