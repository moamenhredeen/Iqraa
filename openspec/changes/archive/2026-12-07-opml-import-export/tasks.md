# Tasks

## 1. OPML format

- [x] 1.1 Add `rfd` and a direct `quick-xml` dependency (same version as already in the tree); verify `cargo build`
- [x] 1.2 Implement `opml::parse` (folder stack, `title`/`text` fallback, `htmlUrl`, case-insensitive attributes, `NotOpml`/`Xml` errors); verify with unit tests: flat feeds, nested folders "Tech / Rust", outline with only `title`, entities unescaped, non-OPML XML rejected, broken XML rejected
- [x] 1.3 Implement `opml::write` (OPML 2.0, head title + dateCreated, folder grouping sorted, feed attributes, escaping); verify with unit tests: structure for mixed folder/no-folder feeds, special characters escaped, and parse(write(x)) round-trips url/title/site/folder

## 2. Selection tree

- [x] 2.1 Implement the `FeedTree<K>` model (groups, statuses, selectable rules, folder tri-state, toggle, cursor, counts, `set_status` deselecting failed checks, `selected`); verify with unit tests for defaults, tri-state, folder toggle, non-selectable rows, failed check deselects, cursor clamping and counts
- [x] 2.2 Implement the tree view (card, header count, folder/feed rows with custom tri-state box, indented feeds, muted URL, status badges with danger color and tooltip, highlight, footer buttons disabled at 0) and key routing (Up/Down/j/k, Space, Enter, Escape); verify visually with an OPML containing folders, top-level feeds, an invalid URL and an already-subscribed feed

## 3. Storage

- [x] 3.1 Add `folder` to `NewFeed` (Add feed passes `None`), `feeds::import` (selected feeds in one transaction, `ON CONFLICT DO NOTHING`, `last_fetched_at` NULL, returns inserted count) and a subscribed-URL query; verify with unit tests: folder stored, conflicts not counted, imported feeds are due, all-or-nothing on error
- [x] 3.2 Add `feeds::list_for_export` (ordered by folder, title); verify with a unit test

## 4. App flows

- [x] 4.1 Generalize the notice overlay (`Overlay::Notice` with title/lines/footer) and move config problems onto it; verify existing tests and a manual check with a bad config
- [x] 4.2 Add `Fetcher::check` (shares the semaphore) and the import flow: rfd open dialog (cancel = no-op, pending guard) → parse (error notice) → mark invalid/already subscribed → review overlay → abortable background checks updating statuses (session id) → confirm imports selected, aborts checks, fetches due, reloads, notice / Escape cancels; verify manually incl. an unreachable feed marked red and deselected (re-checkable), and importing before checks finish
- [x] 4.3 Add the export flow: export overlay from `list_for_export` (all selected) → confirm → rfd save dialog (cancel = no-op) → write selected → notice; write errors → notice; verify manually: deselect a folder, check the file, round trip by re-importing
- [x] 4.4 Add commands `feeds.import-opml` / `feeds.export-opml` (no default keys); verify they appear in the palette and the commands unit tests pass

## 5. Verification

- [x] 5.1 Check every scenario in `specs/` (file selection, review tree, selection and keyboard, statuses, import selected, export selection, export format, round trip, write failure)
- [x] 5.2 `cargo clippy --all-targets -- -D warnings` and `cargo test` pass
