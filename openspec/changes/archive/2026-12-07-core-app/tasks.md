# Tasks

## 1. Project setup

- [x] 1.1 Rename the package to `iqraa` (lowercase) in `Cargo.toml` and add dependencies: `iced` 0.14 (feature `tokio`), `tokio`, `reqwest` 0.13 (+`gzip`), `feed-rs`, `rusqlite` (`bundled`), `scraper`, `url`, `chrono`, `directories`, `open`, `futures`, `thiserror`/`anyhow`, `tracing` + `tracing-subscriber`; verify `cargo build` succeeds on Windows (if `aws-lc-rs` fails to build, switch reqwest to `rustls-no-provider` + `ring` per design Risks)
- [x] 1.2 Create the module skeleton from design D12 (`app`, `model`, `ui/*`, `db/*`, `fetch/*`) with empty stubs; verify `cargo build` and `cargo clippy` pass

## 2. Storage

- [x] 2.1 Implement the DB thread and async `Db` handle (request channel + oneshot replies, WAL/foreign_keys/synchronous pragmas); verify with a unit test that runs a query through the handle against an in-memory database
- [x] 2.2 Implement `user_version` migrations with schema v1 from design D4; verify with tests that a fresh DB migrates to v1 and that migrating twice is a no-op
- [x] 2.3 Resolve the data path `%LOCALAPPDATA%\iqraa\iqraa.db` (create the directory if missing); verify by running the binary once and checking the file exists
- [x] 2.4 Implement feed queries (insert with unique-URL conflict error, delete with cascade, list due feeds, update fetch metadata/validators/error state); verify with unit tests including cascade delete of articles
- [x] 2.5 Implement article queries (insert-or-ignore by `(feed_id, guid)`, list 500 newest with feed title, set read); verify with unit tests for dedup, read-state preservation on re-insert, ordering with NULL published dates, and the 500 limit

## 3. Fetching

- [x] 3.1 Build the shared HTTP client (timeouts ~10 s connect / ~30 s total, `Iqraa/<version>` User-Agent, gzip) and a `fetch_feed` function sending If-None-Match / If-Modified-Since and returning NotModified / Parsed / Error, with a 10 MB body cap; verify with tests against a local mock HTTP server covering 200, 304, 500, timeout and oversized body
- [x] 3.2 Map parsed entries to articles (guid fallback chain: id, link, hash of title + date; published, then updated, then NULL); verify with unit tests over sample RSS, Atom and JSON Feed fixtures
- [x] 3.3 Implement the fetch pipeline (`buffer_unordered(4)`, one DB transaction per feed, error recording with `error_count`, `last_fetched_at` set on failure too); verify with a test that 10 feeds never exceed 4 concurrent requests and one failing feed does not block the others
- [x] 3.4 Implement scheduling: fetch due feeds on startup, `time::every(60s)` tick selecting feeds due by wall-clock (30 min), skip feeds in flight, plus a "fetch all now" path; verify with unit tests of the due-selection query and manually by watching logs over two ticks

## 4. App shell and article list

- [x] 4.1 Implement `main`/`app` with `iced::daemon`: open storage and migrate (show the error and exit on failure), open the main window, exit when the last window closes; verify by launching and closing the app
- [x] 4.2 Render the article list (unread marker, feed title, title with ellipsis, relative time, empty-state hint) from `Db`; verify visually with a few subscribed feeds
- [x] 4.3 Implement selection and navigation (`j`/Down, `k`/Up, first press selects the first row, clamp at the ends, scroll to keep the selection visible; keep the selection by article id across list reloads); verify by navigating past the visible area and while a fetch adds articles
- [x] 4.4 Implement open (Enter and double-click: open the link in the browser, mark read immediately with revert on DB failure; no-op without a link) and the `r` toggle; verify manually that read state survives a restart
- [x] 4.5 Wire fetch results into the app: reload the list when new articles arrive and track in-flight feeds; `F5` fetches all now; verify new articles appear without a restart

## 5. Overlays

- [x] 5.1 Implement the overlay layer (`stack!` with dimmed backdrop and centered card, at most one overlay, keyboard routed to the overlay, Esc closes, results tagged with a request id and discarded after close); verify that list keys do nothing while an overlay is open
- [x] 5.2 Implement feed autodiscovery (parse `<link rel="alternate">` with RSS/Atom/JSON Feed types, resolve relative hrefs, dedupe); verify with unit tests over sample HTML pages with 0, 1 and several feeds
- [x] 5.3 Implement the Add feed view (`a` opens it with focused input; add `https://` when no scheme; checking state; direct feed, then confirm with title; HTML, then autodiscovery with 0/1/n handling and a chooser; errors keep the view open; an "already subscribed" error; on confirm, insert the feed and store its articles at once); verify each path manually against real sites and one non-feed URL
- [x] 5.4 Implement the Confirm view and Remove feed (Delete uses the selected article's feed, no-op without a selection; confirm cascades the delete and reloads the list; cancel changes nothing); verify manually that the feed's articles disappear and stay gone after restart

## 6. Verification

- [x] 6.1 End-to-end check against the specs: fresh start (no data directory), add 3 feeds (one by site URL), let a scheduled tick run, restart within 30 min (no refetch), remove a feed; verify every scenario in `specs/` behaves as written
- [x] 6.2 Measure idle RAM and CPU with the window open after fetching (Task Manager) and record the numbers in the change for the windows-shell and daemon work; verify the numbers are written down
- [x] 6.3 `cargo clippy -- -D warnings` and `cargo test` pass; verify both commands exit cleanly
