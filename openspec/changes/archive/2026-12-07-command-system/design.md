# Design

## Context

core-app (archived 2026-12-07) built the app around `Message`s with a hardcoded `App::key_to_message` and `App::overlay_key` in `src/app.rs`, constants `FETCH_INTERVAL_SECS` / `MAX_CONCURRENT` in `src/fetch/mod.rs`, and two overlays (`AddFeed`, `Confirm`) in `enum Overlay`. Keys arrive through `event::listen_with(on_event)`, which forwards Escape always and other keys only when no widget captured them. See proposal.md for motivation; the specs define behavior.

## Goals / Non-Goals

**Goals:**
- One place that defines commands. Palette, keymap and (later) the tray menu all dispatch through it.
- Config parsing that never prevents startup and reports every problem at once.
- A picker component written once and used for both the palette and the feed picker.

**Non-Goals:**
- Hot reload, key sequences (`gg`), context-dependent keymaps (bindings simply do not apply while an overlay is open).
- Commands with arguments or a scripting layer.

## Decisions

### D1. Commands as a `Command` enum plus a static table
```rust
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Command { ArticleNext, ArticlePrev, ..., AppQuit }

pub struct CommandInfo { pub command: Command, pub id: &'static str, pub title: &'static str }
pub const COMMANDS: &[CommandInfo] = &[ ... ];   // order = palette order when the query is empty
```
`Command::from_id(&str)` resolves config ids. `Message::Run(Command)` is the single entry point, and `App::run(Command) -> Task<Message>` maps each command onto the existing messages/logic (e.g. `ArticleOpen` → existing open path). Existing messages stay internal plumbing; the old `key_to_message` is deleted.
- *Alternative*: trait objects / closures per command. Rejected: an enum is exhaustive (the compiler flags unhandled commands), `Copy`, and trivially `Clone` for iced messages.
- A unit test asserts ids are unique and every enum variant appears exactly once in `COMMANDS`.

### D2. Config: serde structs with lenient, per-field validation
`src/config.rs` loads `directories::BaseDirs::config_dir()/iqraa/config.toml` (`%APPDATA%\iqraa\config.toml`). Parsing happens in two steps, so one bad value never discards the others:
1. `toml::from_str::<toml::Table>`. On syntax error: all defaults plus one problem with the line/column from the error.
2. Walk the table by hand: for each known key, convert and range-check, falling back to the default and recording a `ConfigProblem { key, message }`. Unknown keys are recorded as problems.
- `serde` derive with `#[serde(deny_unknown_fields)]` was rejected: it fails the whole file on the first problem, contradicting the spec.
- Output: `Config { fetch: FetchConfig { interval: Duration, max_concurrent: usize }, ui: UiConfig { theme: ThemeChoice }, keys: Vec<(String, String)> }` plus `Vec<ConfigProblem>`.
- Loaded synchronously in `main` before `iced::daemon` and passed into `App::new` along with `Db`.

### D3. Keymap: parsed chords → `HashMap<Chord, Command>`
```rust
#[derive(Hash, Eq, PartialEq)]
pub struct Chord { ctrl: bool, alt: bool, shift: bool, key: ChordKey }
enum ChordKey { Char(String), Named(Named) }   // Char normalization: see "Matching characters"
```
- Build: start from `DEFAULT_BINDINGS: &[(&str, Command)]`, then apply user entries in file order: `""` removes the chord, a known id inserts/replaces, and an unknown id or parse failure is recorded as a problem.
- **Matching characters**: from `KeyPressed`, use `modified_key` (all modifiers applied except Ctrl) for characters, so `G` and `?` match what the key produces. For `Char` chords, `shift` is implied by the character itself, so `"G"` and `"shift+g"` both normalize to `Char("G")` with `shift: false`. Ctrl/Alt chords on characters compare against the unshifted lowercase `key`, so `ctrl+p` works regardless of Shift (Ctrl+Shift+P stays distinct via the `shift` flag).
- Named keys map from config names (`enter`, `pagedown`, `f1`–`f12`, …) to `iced::keyboard::key::Named`. Named-key chords keep their `shift` flag.
- `on_event` forwards `(key, modified_key, modifiers)` in `Message::KeyPressed`. The app looks up a chord only when no overlay is open; overlays keep their own key handling (D5).
- The reverse map `Command → Vec<display string>` feeds the palette's binding column, showing the first chord in a canonical form ("Ctrl+P", "j").

### D4. Generic picker: `Picker<T>` state + `nucleo-matcher`
```rust
pub struct Picker<T> { query: String, items: Vec<PickerItem<T>>, matches: Vec<usize>, highlighted: usize }
pub struct PickerItem<T> { label: String, detail: String /* binding or unread count */, value: T }
```
- `set_query` re-scores with `nucleo_matcher::pattern::Pattern::parse(query, CaseMatching::Ignore, Normalization::Smart)` against `label`, then sorts by score descending, keeping the original order for ties. An empty query keeps the original order.
- `move_highlight(±1)` clamps; `selected() -> Option<&T>`.
- The view helper `picker::view(&Picker<T>, placeholder, empty_text, on_input, on_pick)` renders a text input plus at most about 12 visible rows (scrollable) inside the existing overlay card.
- Overlay keys: Up/Down, Ctrl+J/Ctrl+K and Enter. The text input captures character keys but not arrows/Ctrl combos, so these arrive via `on_event` as ignored events; Enter comes through `on_submit`.
- *Alternative*: hand-written subsequence scoring. Rejected: nucleo-matcher is small, well tested (helix), and handles scoring and Unicode properly.

### D5. Overlays
`enum Overlay { AddFeed(AddFeed), Confirm(PendingAction), Palette(Picker<Command>), FeedPicker(Picker<FeedId>), ConfigNotice(Vec<ConfigProblem>) }`.
- Palette `Enter`: take the highlighted `Command`, set `overlay = None`, then `self.run(cmd)`. That command may open another overlay.
- ConfigNotice: opened at boot when there are problems; lists `key: message` lines and closes on Escape.
- `Ctrl+P` while an overlay is open does nothing (bindings inactive, per spec).

### D6. Feed filter
- `App.filter: Option<FeedFilter { id: FeedId, title: String }>`, never persisted.
- `articles::list_newest(conn, limit, feed: Option<FeedId>)` adds `WHERE a.feed_id = ?` when filtered. An index on `articles(feed_id, read)` exists; add a migration v2 index `articles(feed_id, COALESCE(published_at, fetched_at) DESC)` so the filtered sort stays indexed.
- New query `feeds::list_with_unread(conn) -> Vec<FeedSummary { id, title, unread }>` (LEFT JOIN + `SUM(read = 0)`, ordered by `title COLLATE NOCASE`) backs the feed picker, loaded when the picker opens.
- The indicator is a one-line header (`Feed: <title>` + hint `F: all feeds`) rendered only when filtered. `scroll_into_view` subtracts its height from the viewport.
- On choose: set the filter, clear the selection, reset scroll to the top, reload the list. On `FeedRemoved` for the filtered feed, clear the filter.
- `feed.remove` target: `filter.map(|f| (f.id, f.title))` or else the selected article's feed.

### D7. Fetch settings from config
- `Fetcher::new(client, db, max_concurrent)`. `FETCH_INTERVAL_SECS` becomes the default in config; the app passes `config.fetch.interval.as_secs()` to `feeds::due`. `MAX_CONCURRENT` stays as the default constant.
- Existing fetch tests construct `Fetcher` with 4. Add a test with limit 2.

### D8. Theme
`.theme(App::theme)` on the daemon returns `Theme::Dark` or `Theme::Light` from config.

### D9. `app.open-config`
If the file is missing: create the directory, write `DEFAULT_CONFIG_TEMPLATE` (a `const &str` with every key commented out at its default, plus the default bindings table commented out and a header explaining restart-to-apply), then `open::that_detached(path)`. A test asserts that parsing the template (all commented out) yields defaults with no problems, and that the uncommented version parses to exactly the defaults, so the template can't drift from the code.

### D10. Module layout (additions)
```
src/commands.rs     Command, CommandInfo, COMMANDS, from_id
src/config.rs       Config, load(), problems, template, open
src/keymap.rs       Chord parsing, defaults, Keymap { lookup, display_for }
src/ui/picker.rs    Picker<T> + view helper
src/ui/notice.rs    config problem overlay
```

## Risks / Trade-offs

- [Keyboard-layout differences (e.g. German layout: `modified_key` for `/` or `?` differs)] → Character chords match what the key produces, which is what users expect when they type the chord. Named keys are layout-independent.
- [Ctrl+character `key` values may arrive as control characters on some platforms] → Compare against the logical `key`, which winit reports as the base character with Ctrl; covered by a unit test on the matching function with constructed events.
- [Palette and bindings both on `Ctrl+P` while a text input is focused elsewhere] → No other text inputs exist outside overlays, and bindings are disabled while an overlay is open.
- [Unknown-key reporting may annoy users who keep notes in the config] → TOML comments are free; only actual keys are reported.
- [Unread counts in the picker can be stale] → Computed fresh each time the picker opens.

## Migration Plan

- DB migration v2: add the filtered-sort index (additive, no data change).
- No config file exists yet for any user, so defaults reproduce core-app behavior exactly (same keys, 30 min, 4 concurrent, dark theme).

## Open Questions

- Should the palette remember the last query or most-recently-used commands? Deferrable; it does not change the structure.
