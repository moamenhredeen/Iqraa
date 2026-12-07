# Tasks

## 1. Setup

- [x] 1.1 Add dependencies `toml`, `serde` (derive) and `nucleo-matcher`; verify `cargo build` succeeds

## 2. Commands

- [x] 2.1 Create `src/commands.rs` with the `Command` enum, the `COMMANDS` table (id + title for all 14 commands from the `commands` spec) and `Command::from_id`; verify with unit tests that ids are unique, every variant appears exactly once, and `from_id` round-trips
- [x] 2.2 Add `Message::Run(Command)` and `App::run(Command)` mapping every command onto existing behavior (navigation, open, toggle read, add feed, remove feed, fetch all) plus the new `article.first`/`article.last` and `app.quit`; delete `key_to_message`; verify `cargo build` and that j/k/Enter/r/a/Delete/F5 still work through a temporary default-only lookup

## 3. Configuration

- [x] 3.1 Implement `src/config.rs`: path (`config_dir()/iqraa/config.toml`), two-step lenient parse (syntax error → defaults + one problem with line; per-key type/range checks; unknown keys reported), `Config` + `Vec<ConfigProblem>`; verify with unit tests for missing file, partial config, syntax error, out-of-range `max_concurrent = 0`, wrong type, unknown key `ui.font`
- [x] 3.2 Add `DEFAULT_CONFIG_TEMPLATE` and `app.open-config` (create the commented template if missing, then open it in the default app); verify with tests that the template as written parses to defaults with no problems and its uncommented form parses to exactly the defaults
- [x] 3.3 Load config in `main` before the daemon starts and pass it to `App::new`; apply `ui.theme` through `.theme(...)`; verify manually that `ui.theme = "light"` switches the theme after restart

## 4. Keybindings

- [x] 4.1 Implement `src/keymap.rs`: chord parsing (modifiers, single characters, named keys incl. f1–f12, case-insensitive names), `DEFAULT_BINDINGS` per the `keybindings` spec, applying user entries (override, `""` unbinds, unknown id or bad chord → problem); verify with unit tests for each spec scenario (rebind, override default chord, unbind, unknown command, `ctrl+`)
- [x] 4.2 Implement event matching (`modified_key` for plain characters so `G` matches Shift+g; logical `key` + modifiers for Ctrl/Alt chords; named keys with their shift flag) and the reverse map used for display ("Ctrl+P", "j"); verify with unit tests on constructed key events, including `G`, `ctrl+p`, `ctrl+shift+f`, `Down`
- [x] 4.3 Route `KeyPressed` through the keymap when no overlay is open (forward `key`, `modified_key`, `modifiers` from `on_event`), and surface keymap problems together with config problems; verify manually that a rebinding in config.toml works after restart

## 5. Picker and palette

- [x] 5.1 Implement `ui/picker.rs`: `Picker<T>` with nucleo-matcher scoring (best first, stable for ties, empty query keeps original order), clamped highlight, `selected()`, plus the view helper (input, scrollable rows with detail column, empty text); verify with unit tests: `opbr` matches "Open article in browser", `add` ranks "Add feed" first, no match yields empty
- [x] 5.2 Add the palette overlay (`palette.open`, entries = `COMMANDS` with binding display; Up/Down and Ctrl+J/K move; Enter/click closes the palette and then runs the command; Escape cancels; "No matching commands"); verify manually: Ctrl+P → type `add` → Enter opens Add feed

## 6. Feed filter

- [x] 6.1 Add migration v2 (index `articles(feed_id, COALESCE(published_at, fetched_at) DESC)`), the `feed` parameter on `articles::list_newest`, and `feeds::list_with_unread`; verify with unit tests: filtered list only contains that feed and keeps the order and limit; unread counts are correct; migrating a v1 database reaches v2
- [x] 6.2 Add the feed picker overlay (`feed.go-to`, feeds sorted by title with unread counts, fuzzy search, "No feeds") and filter state: choosing sets the filter, clears the selection, scrolls to top, reloads; `view.all-feeds` clears; indicator header shown only while filtered (and accounted for in scroll-into-view); empty-filtered-feed message; verify manually with two feeds
- [x] 6.3 Make `feed.remove` target the filtered feed when filtered (works without a selection) and clear the filter after the filtered feed is removed; verify manually both paths (filtered and unfiltered)

## 7. Fetch settings

- [x] 7.1 Pass `fetch.max_concurrent` to `Fetcher::new` and `fetch.interval_minutes` to the due query; verify with a new pipeline test using limit 2 (max in flight ≤ 2) and a `due` test with a 60-minute interval (45 min not due, 61 min due)

## 8. Config notice and verification

- [x] 8.1 Add the ConfigNotice overlay shown at startup when there are config or keymap problems (lists `key: message`, Escape closes); verify manually with a config containing a syntax error, then with `fetch.max_concurrent = 0` and `"x" = "article.explode"`
- [x] 8.2 End-to-end check against all delta specs: no config (defaults identical to core-app), partial config, rebinding, palette, feed filter + remove filtered feed, `app.open-config` on a missing file; verify each scenario in `specs/` behaves as written
- [x] 8.3 `cargo clippy --all-targets -- -D warnings` and `cargo test` pass; verify both exit cleanly
