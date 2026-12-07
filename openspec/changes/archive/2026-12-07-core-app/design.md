# Design

## Context

Greenfield: the repository holds only a placeholder `src/main.rs` and an empty `Cargo.toml` (edition 2024). See proposal.md for motivation and the v1 roadmap. Constraints from the roadmap that shape this design:

- Later changes add a tray (windows-shell), a command registry and palette (command-system), and a sidebar and OPML (extras). Core must not block them: the app is a daemon from day one, all user actions go through `Message`s, and the overlay layer is generic.
- Windows is the primary target, so networking must respect the Windows certificate store and system proxy (corporate networks).
- "Lightweight" is a product goal: idle CPU near zero, small dependency surface where it costs nothing.

## Goals / Non-Goals

**Goals:**
- A single-process app with three concurrent concerns (UI, fetching, database) that never block each other.
- Fetching that stays correct across laptop sleep/hibernate and is polite to servers (conditional GET, bounded concurrency).
- A state and message structure the command-system change can wrap without rewriting: every action is already a `Message` variant.

**Non-Goals:**
- Virtualized rendering of very large lists. The list loads a bounded window of newest articles instead.
- Feed URL migration on HTTP 301, per-feed fetch intervals, and backoff tuning beyond a simple error count.
- Configurability: intervals, limits and keys are constants in this change. The TOML config arrives with command-system.

## Decisions

### D1. iced 0.14 with `iced::daemon`; closing the last window exits (for now)
`iced::daemon` decouples the app's lifetime from windows. That is required later, when the tray keeps the process alive with no window and so frees renderer memory. In this change there is no tray, so a windowless process would be unreachable. On close of the last window the app therefore exits. windows-shell changes this single branch.
- *Alternative*: `iced::application` now, migrate later. Rejected because the migration touches the app entry point, window handling and subscriptions.

### D2. Async stack: iced `tokio` executor + `reqwest`
iced features: `tokio` (plus defaults). HTTP: `reqwest` 0.13 with defaults (rustls with `rustls-platform-verifier`, which uses the Windows certificate store; `system-proxy`) plus `gzip`. The client has explicit timeouts (connect ~10 s, total ~30 s) and an `Iqraa/<version>` User-Agent.
- *Alternative B*: default `thread-pool` executor + `ureq`. Rejected: that executor has no timers (`iced::time` is empty), and blocking calls fill the pool, which is sized to the CPU count.
- *Alternative B'*: `smol` executor + `ureq`. Rejected: smol's global executor runs on a single thread by default, so every blocking call must be wrapped in `smol::unblock` (a rule the compiler cannot check). ureq's defaults also ignore the Windows certificate store and proxy unless you enable `platform-verifier` and `win-system-proxy`, and blocking requests cannot be cancelled. The weight saved (estimated 1–3 MB of binary) is small next to iced/wgpu and the shared TLS stack.

### D3. SQLite via `rusqlite` (bundled) on one dedicated DB thread
One `std::thread` owns the only `rusqlite::Connection`. Callers send a request (a closure or request enum) with a `tokio::sync::oneshot` reply over a channel. A thin async `Db` handle wraps this so UI code calls `db.list_articles().await` inside `Task::perform`.
- Pragmas on open: `journal_mode=WAL`, `foreign_keys=ON`, `synchronous=NORMAL`.
- One writer means no "database is locked" errors. WAL keeps reads cheap. One thread is plenty at this data volume.
- Fetch results for one feed are written in **one transaction** (upsert feed metadata + insert new articles).
- *Alternative*: `sqlx`. Rejected: its SQLite driver is itself a worker thread behind channels. It adds a heavy dependency tree and build-time friction (`DATABASE_URL` / offline query data), and exposes fewer SQLite features (FTS5, hooks) that later search may need.
- *Alternative*: `spawn_blocking` + connection pool. Workable, but it allows concurrent writers and their lock errors for no benefit.

### D4. Schema and migrations
Migrations are an ordered list of SQL scripts. `PRAGMA user_version` stores the applied count, and pending scripts run in a transaction on startup. Schema v1:

```
feeds(id PK, url TEXT UNIQUE NOT NULL, title TEXT, site_url TEXT,
      folder TEXT NULL,                       -- reserved for extras
      etag TEXT, last_modified TEXT,
      last_fetched_at INTEGER, last_error TEXT, error_count INTEGER DEFAULT 0,
      created_at INTEGER NOT NULL)

articles(id PK, feed_id INTEGER NOT NULL REFERENCES feeds ON DELETE CASCADE,
         guid TEXT NOT NULL, title TEXT, url TEXT, author TEXT,
         published_at INTEGER, fetched_at INTEGER NOT NULL,
         read INTEGER NOT NULL DEFAULT 0,
         UNIQUE(feed_id, guid))

INDEX articles_sort ON articles(COALESCE(published_at, fetched_at) DESC)
INDEX articles_unread ON articles(feed_id, read)
```

Timestamps are Unix seconds (UTC). `ON DELETE CASCADE` makes "remove feed" a single statement. Starred, retention and folder usage come in later migrations.

Data location: `%LOCALAPPDATA%\iqraa\iqraa.db`, resolved with `directories::BaseDirs::data_local_dir().join("iqraa")` so the path matches the proposal exactly (`ProjectDirs` would add a `\data` suffix).

### D5. Fetch scheduling: wall-clock tick
`iced::time::every(60 s)` produces `Message::Tick`. On each tick, and once at startup, select the feeds where `last_fetched_at IS NULL OR now - last_fetched_at >= 30 min` and are not already in flight. Comparing stored wall-clock timestamps keeps scheduling correct after sleep or hibernate, and survives restarts without fetching everything again.
- *Alternative*: `time::every(30 min)`. Rejected: monotonic timers drift or skip across sleep, and restart behaviour is wrong.

### D6. Fetch pipeline
```
due feeds --> stream::iter(..).buffer_unordered(4) --> per feed:
   GET url (If-None-Match: etag, If-Modified-Since: last_modified)
     304          -> touch last_fetched_at, clear error
     2xx          -> feed_rs::parser::parse(bytes)
                       ok  -> map entries -> DB tx: update feed meta + etag/lm,
                              INSERT OR IGNORE articles, clear error
                       err -> record error
     error/4xx/5xx -> record last_error, error_count += 1, set last_fetched_at
--> Message::FeedFetched{feed_id, result} --> on new articles: reload list
```
- `last_fetched_at` is set on failure too, so a broken feed is retried on the normal interval instead of every minute.
- **Guid fallback chain**: entry id, then first link href, then a hash of (title + published). Some feeds omit or change ids, and `UNIQUE(feed_id, guid)` with `INSERT OR IGNORE` handles deduplication.
- **Published date**: entry `published`, else `updated`, else NULL (sorted by `fetched_at`).
- One feed's failure never stops the others.

### D7. App state and messages
```
struct App {
    db: Db, http: reqwest::Client,
    window: Option<window::Id>,
    articles: Vec<ArticleRow>,   // newest first, bounded (see D8)
    selected: Option<usize>,
    in_flight: HashSet<FeedId>,
    overlay: Overlay,
}

enum Overlay { None, AddFeed(AddFeedState), Confirm(PendingAction) }
```
Every user action is a `Message` variant (`SelectNext`, `SelectPrev`, `OpenSelected`, `ToggleRead`, `ShowAddFeed`, `RequestRemoveFeed`, ...). Keys map to these messages through one function (`fn key_to_message(key, &App) -> Option<Message>`). command-system later replaces that function with the registry and TOML keymap; the messages stay.

Keyboard routing: when an overlay is open, keys go to the overlay (Esc closes it; text inputs keep their focus). Otherwise keys go to the list. The view is `stack![main_list, overlay_view]`, and the overlay renders a dimmed backdrop plus a centered card.

### D8. Article list rendering
iced has no virtualized list widget, so load at most **500 newest articles** into memory and render them in a `scrollable` `column`. Scrolling keeps the selected row visible (scroll to the row's offset; rows have a fixed height, so the offset is `index * row_h`). Larger history and filters come later via SQL (`LIMIT/OFFSET` or keyset pagination).
- Row: unread marker, feed title, article title (one line, ellipsis), relative time (`chrono`).
- **Open** (Enter / double-click): `open::that(url)` and mark read. The UI updates immediately, then the DB write follows. On DB failure, revert the row and log.

### D9. Add-feed flow
```
Input --Enter--> Checking --fetch(url)-->
   body parses as feed        -> Confirm(title, url)      --Enter--> Insert
   body is HTML               -> discover <link rel="alternate"
                                 type in {rss+xml, atom+xml, feed+json}>
                                 (hrefs resolved against the page URL, deduped)
        0 found               -> Error("no feed found")   (stay, editable)
        1 found               -> fetch it -> Confirm
        n found               -> Choose(list) --select--> fetch -> Confirm
   network/HTTP error         -> Error(msg)               (stay, editable)
Insert: url UNIQUE conflict   -> Error("already subscribed")
After insert: store the parsed articles right away (no waiting for the next tick).
```
- Input without a scheme gets `https://` added.
- HTML parsing: `scraper`. Discovery only reads `<head>` link elements; there is no crawling.
- Esc cancels at any step. An in-flight check's result is ignored if the overlay was closed (tagged with a request id).

### D10. Remove feed
`RequestRemoveFeed` uses the selected article's feed (there is no sidebar yet) and opens `Overlay::Confirm(RemoveFeed{id, title})`. On confirm: `DELETE FROM feeds WHERE id = ?` (cascade), then reload the list.

### D11. Temporary keymap (replaced by command-system)
`j`/`Down` next, `k`/`Up` previous, `Enter` open, `r` toggle read, `a` add feed, `Delete` remove feed of the selected article, `F5` fetch all now (ignores the interval). Hardcoded in `key_to_message`.

### D12. Module layout
```
src/
  main.rs            entry: paths, db open + migrate, iced::daemon
  app.rs             App, Message, update, subscription
  ui/{list.rs, overlay.rs, add_feed.rs, confirm.rs}
  db/{mod.rs (Db handle + thread), migrations.rs, feeds.rs, articles.rs}
  fetch/{mod.rs (scheduler + pipeline), discover.rs}
  model.rs           Feed, ArticleRow, ids
```

## Risks / Trade-offs

- [wgpu renderer idle RAM (~80–150 MB) conflicts with "lightweight"] → Measure early. The daemon lets windows-shell drop the window when it goes to the tray; the `tiny-skia` fallback stays available.
- [aws-lc-rs (rustls' default crypto provider) can complicate builds on Windows] → Verify the first `cargo build` on the dev machine. If it fails, switch reqwest to `rustls-no-provider` + the `ring` provider.
- [Malformed or huge feeds] → feed-rs errors are recorded per feed. Cap the response body (e.g. 10 MB) before parsing.
- [Feeds with unstable ids create duplicates] → The guid fallback chain reduces this. Remaining duplicates are accepted for v1.
- [500-article cap hides older items] → Acceptable for an unread-focused reader. Pagination comes with filters.
- [iced 0.x API churn] → Pin `iced = "0.14"`. Keep iced-specific code in `ui/` and `app.rs` only.
- [DB thread is a single point of serialization] → Writes are small and batched per feed. If it becomes a problem, add a read-only connection for list queries (WAL allows it).

## Measurements (task 6.2)

Release build, Windows 11, 20 logical cores, window open, idle about 25 s after the startup fetch, measured over the next 30 s (2026-12-07):

| Metric | Value |
|---|---|
| Binary size (release) | 22.1 MB |
| Working set | 206.6 MB |
| Private bytes | 246.4 MB |
| GPU memory (dedicated / shared) | 43.8 MB / 77.4 MB |
| Threads | 53 |
| CPU while idle | 78 ms over 30 s (about 0.01 %) |

Takeaways for later changes:
- CPU at idle is effectively zero. Memory is dominated by the wgpu renderer, which confirms the Risk above. windows-shell should close the window when sending the app to the tray, so this memory is freed. If memory with the window open matters, compare the `tiny-skia` renderer.
- Thread count is high because tokio's multi-threaded runtime starts one worker per core. Consider a custom iced executor with a small fixed worker count; the app needs only a few.

## Migration Plan

Greenfield, so there is no deploy or rollback. Schema v1 is applied on first run through `user_version`. Every later change adds migrations and never edits a shipped one.

## Open Questions

- Should a permanent redirect (301/308) update the stored feed URL? Deferred: requires following redirects manually to tell permanent from temporary.
- User-Agent contact info (URL to the project page) once a public repo or homepage exists.
