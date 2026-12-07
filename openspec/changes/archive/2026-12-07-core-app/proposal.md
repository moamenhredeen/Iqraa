# Proposal

## Why

Windows lacks a lightweight, fast, keyboard-driven RSS/Atom reader. Iqraa aims to fill that gap: a minimal Rust + iced app with local SQLite storage, a command palette, and native Windows integration (tray, toasts). This first change builds the core everything else depends on: the app shell, feed storage, background fetching, and the article list.

### v1 roadmap (context; only `core-app` is in scope here)

1. **core-app** (this change): daemon app shell, SQLite storage, feed fetching, article list, open in browser, overlay layer, Add-feed view with autodiscovery, remove feed with confirmation.
2. **command-system**: command registry (commands are verbs with no arguments, acting on the current selection), generic fuzzy `Picker<T>` (command palette, feed picker), TOML config (`%APPDATA%\iqraa\config.toml`) and TOML keymap (vim-ish defaults).
3. **windows-shell**: tray icon and menu, one summary toast per fetch cycle, unread count in the tray tooltip, dev AUMID registration via HKCU scripts (installer later).
4. **extras**: toggleable flat feed sidebar (hidden by default), starred articles, OPML import/export, retention (read articles kept 90 days, starred kept forever).

## What Changes

- New Rust binary built on **iced 0.14** using `iced::daemon`, so later changes can keep the process running with no window. Until the tray exists (windows-shell), closing the last window exits the app.
- **SQLite** database (`rusqlite`, bundled) at `%LOCALAPPDATA%\iqraa\iqraa.db` with versioned schema migrations. Tables: `feeds` (url, title, site_url, nullable `folder` reserved for later, etag, last_modified, last_fetched_at, error state) and `articles` (feed_id, guid unique per feed, title, url, author, published_at, fetched_at, read).
- **Background fetching**: fetch all feeds on startup and then every 30 minutes, with at most 4 requests in parallel. Uses conditional GET (ETag / If-Modified-Since). Parses RSS/Atom with `feed-rs`, deduplicates articles by guid, and records per-feed errors without stopping other feeds.
- **Article list** as the main and only view: newest first across all feeds, showing feed name, title, relative time and read state. Selection moves with hardcoded keys (j/k, arrows); command-system makes them configurable later.
- **Open article**: Enter opens the article URL in the default browser and marks it read. There is also a toggle read/unread action.
- **Overlay layer**: at most one modal view at a time over the list; Esc closes it. Hosts:
  - **Add feed view**: URL input, then fetch. A direct feed shows its title for confirmation. An HTML page triggers autodiscovery via `<link rel="alternate">`: one match is used, several let the user choose, none or an error shows a message and keeps the view open.
  - **Confirm view**: confirms destructive actions. The first user is **Remove feed**, which deletes the feed and its articles.
- Temporary hardcoded keys open Add feed and Remove feed (for the selected article's feed) until command-system lands.

## Capabilities

### New Capabilities
- `app-shell`: application lifecycle (daemon architecture, window open/close behavior) and the overlay layer (single modal view, Esc to close).
- `feed-subscriptions`: adding feeds (URL validation, feed autodiscovery, choosing among several discovered feeds, error handling) and removing feeds with confirmation; subscriptions persist in SQLite.
- `feed-fetching`: scheduled background fetching, conditional requests, parsing, article deduplication, per-feed error recording.
- `article-list`: main list content and ordering, selection and keyboard navigation, open in browser, read/unread state.

### Modified Capabilities
<!-- None: no existing specs. -->

## Impact

- **Code**: replaces the placeholder `src/main.rs` with the app; new modules for storage, fetching, UI and overlays.
- **Dependencies**: `iced` 0.14, `rusqlite` (bundled), `reqwest`, `feed-rs`, `tokio`, `directories`, `open` (launch the browser), an HTML parser for autodiscovery (e.g. `scraper`), `chrono`.
- **System**: creates `%LOCALAPPDATA%\iqraa\` on first run. No registry changes or installer in this change.
- **Non-goals**: tray, notifications, TOML config, command palette, sidebar, starred, OPML, retention, in-app article reading (all planned for later changes, see roadmap).
