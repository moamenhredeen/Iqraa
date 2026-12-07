# Design

## Context

Feeds live in SQLite (`feeds` table with a nullable `folder` column, reserved since core-app migration v1 and still unused). `feeds::subscribe` inserts one checked feed with its articles. The app has a config-only notice overlay (`Overlay::ConfigNotice`, `ui/notice.rs`). Commands dispatch through `App::run(Command)`. Background fetching is driven by `Message::Tick` → `feeds::due` (feeds with `last_fetched_at IS NULL` are due). See proposal.md for motivation, `specs/opml` for behavior.

## Goals / Non-Goals

**Goals:**
- Read real-world OPML leniently (other readers' exports vary), write clean OPML 2.0.
- The user reviews and selects exactly what is imported or exported, with every feed's reachability shown.
- All-or-nothing import, then normal background fetching for the new feeds.
- OPML logic and selection state as pure, unit-tested code; the file dialogs are the only OS-specific part.

**Non-Goals:**
- Updating folders/titles of already-subscribed feeds from the file; renaming in the dialog.
- Reusing check results to pre-store articles (imported feeds are fetched normally right after import).

## Decisions

### D1. Own OPML reader/writer on `quick-xml`
`quick-xml` is already compiled into the app (feed-rs, scraper). A small module avoids the `opml` crate, whose strict model rejects outlines without `text` (common in real exports).
- **Reader** (`opml::parse(&str) -> Result<Vec<OpmlFeed>, OpmlError>`): stream events. Keep a folder stack: an `<outline>` start without `xmlUrl` pushes its `title` or `text` (or "Untitled"); its end pops. An outline with `xmlUrl` yields `OpmlFeed { url, title: title.or(text), site_url: htmlUrl, folder: stack.join(" / ") or None }` (empty-element or start, children ignored). Attribute names match case-insensitively (`xmlUrl`/`xmlurl`), and values are unescaped. The document must have an `<opml>` root and a `<body>`, otherwise `OpmlError::NotOpml`; XML errors map to `OpmlError::Xml(msg)`.
- **Writer** (`opml::write(&[ExportFeed], created: DateTime) -> String`): `quick_xml::Writer` with indentation. `<opml version="2.0">`, head `<title>Iqraa feeds</title>` and `<dateCreated>` (RFC 822). Feeds with a folder are grouped under `<outline text="…" title="…">` in folder-name order (case-insensitive); feeds without one go directly under `body`. Feed outlines: `type="rss" text title xmlUrl [htmlUrl]`. The writer emits the joined folder name as one outline (it does not re-nest "Tech / Rust"), which round-trips to the same stored folder name.

### D2. Selection tree model (`ui/feed_tree.rs`, pure state)
```rust
pub struct FeedTree<K> { groups: Vec<Group<K>>, highlighted: Cursor }
pub struct Group<K> { folder: Option<String>, feeds: Vec<TreeFeed<K>> }   // None = top level, listed first
pub struct TreeFeed<K> { key: K, title: String, url: String, status: FeedStatus, selected: bool }
pub enum FeedStatus { Ok, Checking, Unreachable(String), NotAFeed, Invalid, AlreadySubscribed, Plain }
pub enum Check { All, None, Partial }
```
- `selectable()` is false for `Invalid` and `AlreadySubscribed`; those start unselected and toggling them is a no-op. Everything else starts selected. `set_status` with `Unreachable`/`NotAFeed` also deselects the feed (still selectable).
- `folder_check(group) -> Check` looks only at selectable feeds. Toggling a folder selects all of its selectable feeds unless all are already selected, in which case it deselects all.
- `Cursor` walks a flat list of rows (folder header, then its feeds); `move(±1)` clamps; `toggle()` acts on the highlighted row.
- `selected() -> Vec<&K>`, `selected_count()`, `set_status(key, status)`.
- Import uses `K = usize` (index into the parsed `OpmlFeed`s); export uses `K = FeedId` with `status = Plain`.
- Unit tests cover defaults, folder tri-state, toggling, non-selectable rows, cursor movement and counts.

### D3. Tree view
A shared `feed_tree::view(tree, title, confirm_label, on_msg)` inside a large centered card (680 × up to 70 % of the window height, dimmed backdrop like other dialogs):
- Header: title ("Import OPML" / "Export OPML") + "N of M selected".
- Scrollable rows (28 px, thin overlay scrollbar):
  - folder rows: tri-state box (✓ / – / empty), folder name, feed count;
  - feed rows: indented 24 px, box, title, URL (muted, clipped), status badge on the right.
- Status colors: danger (`palette.danger.base`) for *invalid*, *unreachable*, *not a feed*; muted for *already subscribed* and *checking…*; a muted ✓ for *ok*. Unreachable rows show the error in a tooltip on the badge.
- The highlighted row has the same subtle rounded background as pickers.
- Footer: Cancel and the confirm button ("Import 8 feeds" / "Export 12 feeds"), disabled when nothing is selected.
- The box is a small custom element (rounded square, accent fill when checked, ✓ or – glyph), so folders can show the partial state that iced's `checkbox` lacks.
- Keys (overlay key routing): Up/Down/`j`/`k` move, Space toggles, Enter confirms, Escape cancels.

### D4. Background checks
- `Fetcher::check(self, url) -> Result<(), String>` acquires the fetch semaphore (same limit as scheduled fetches) and runs `discover::check_feed`. `NotAFeed` maps to a not-a-feed status; network/HTTP errors map to unreachable with the message.
- When the review opens, one `Task` per selectable feed is batched, each mapping to `Message::OpmlChecked { session, index, status }`. The tasks are wrapped with `Task::abortable` and their handles kept. Confirming or cancelling aborts the pending ones, and `session` ignores late results.
- The duplicate check (`AlreadySubscribed`) runs before the dialog opens: one DB query for the subscribed URLs.

### D5. Import into the database
- `NewFeed` gains `folder: Option<String>` (`subscribe` stores it; Add-feed passes `None`).
- URL validity: trimmed; `http`/`https` scheme with a host (without adding a scheme, unlike Add feed). Duplicate URLs within the file are listed once (first occurrence kept).
- `feeds::import(conn, feeds: &[ImportFeed { url, title, site_url, folder }]) -> Result<usize, DbError>` inserts the selected feeds in one transaction with `INSERT ... ON CONFLICT(url) DO NOTHING` and `last_fetched_at = NULL` (due immediately), returning the number inserted.
- After success: `fetch_due(false)`, reload the list, and show a notice "8 feeds imported".

### D6. Export
- `feeds::list_for_export(conn) -> Vec<ExportFeed { id, url, title: Option<String>, site_url, folder }>` ordered by folder then title, case-insensitive; it builds the export tree.
- Confirm → `rfd::AsyncFileDialog::save_file()` (default `iqraa-feeds.opml`, filter OPML) → `opml::write(selected)` → `tokio::fs::write` → `Message::OpmlExported(Result<(usize, PathBuf), String>)` → notice.

### D7. File dialog for import
`rfd::AsyncFileDialog::pick_file()` with filters "OPML" (`opml`, `xml`) and "All files" (`*`), run as an iced `Task` (native `IFileOpenDialog` on Windows). Cancel → nothing. The read bytes go through `String::from_utf8_lossy` → `opml::parse`; on error a notice; otherwise the duplicate query, then the review overlay opens and the checks start. `App.dialog_pending` prevents opening a second file dialog while one is open.

### D8. General notice overlay
`Overlay::ConfigNotice(Vec<ConfigProblem>)` becomes `Overlay::Notice(Notice { title, lines: Vec<NoticeLine { label, detail }>, footer })`. Config problems map to it with the existing texts. OPML results use e.g. title "Import finished" and one line "8 feeds imported", or title "Import failed" plus the error. `ui/notice.rs` renders the generic struct with the same look.

### D9. Commands
`Command::FeedsImportOpml` ("feeds.import-opml", "Import OPML…") and `Command::FeedsExportOpml` ("feeds.export-opml", "Export OPML…"). No default key bindings: they are rare actions, reached through the palette.

## Risks / Trade-offs

- [Huge OPML files (hundreds of feeds)] → The checks are bounded by `fetch.max_concurrent` and run in the background; the user can import before they finish (pending checks are aborted). The import itself is one transaction.
- [Checks delay scheduled fetching while a big review is open] → They share the semaphore by design (spec: bounded concurrency). Scheduled fetches simply queue behind them.
- [Lenient parsing accepts odd files] → Only `xmlUrl` outlines become feeds; invalid URLs are shown and not selectable.
- [Exact-URL dedup misses `http` vs `https` or trailing-slash variants] → Accepted: those may be distinct feeds.
- [The file dialog appears behind the window when unparented] → Verified manually; if it happens, parent the dialog to the window's raw handle.

## Migration Plan

No schema change (the `folder` column already exists). New dependency: `rfd`.

## Open Questions

- Should the future sidebar show folders as groups? Deferred to the sidebar change; import already stores folders.
