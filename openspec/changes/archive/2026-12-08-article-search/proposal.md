# Proposal

## Why

The article list shows only the 500 newest articles of the view. There is no way to find an older article, or a specific one among many, other than scrolling. Iqraa is keyboard-driven, so the natural way to reach anything is to type: `/` plus a few words should narrow the list to the matching articles from the whole database.

## What Changes

- **Search command:** a new `search.start` command (default `/`) opens a search bar at the bottom of the window, above the status bar, with the cursor in a text field.
- **Live filtering:** as the user types, the main article list shows only articles matching the query, newest first, from all stored articles of the current view (the filtered feed, or all feeds). Older articles beyond the 500-row list become reachable this way.
- **Matching:** each typed word must match the start of a word in the article title, author or feed title, in any order. Matching ignores case and accents.
- **Keys:**
  - Enter or Down moves from the field to the results, where `j`/`k`, Enter, `r` and the other article commands work as usual.
  - `/` returns to the field with the query kept.
  - Escape clears the search and returns to the normal list, keeping the selected article when it is listed there.
- **Status bar:** while searching, the counts read "2 unread · 37 matches".
- **Commands:** `search.start` (Search articles, `/`) and `search.clear` (Clear search, no default key; Escape does it).
- **Storage:** a full-text index over article title, author and feed title, built once by a database migration and kept current automatically.

## Capabilities

### New Capabilities
- `search`: the search bar, query matching, the filtered result list, keys, and how search combines with the feed filter, new articles and the empty state.

### Modified Capabilities
- `article-list`: while a search is active, the list shows the matching articles instead of the whole view.
- `commands`: the command set gains `search.start` and `search.clear`.
- `keybindings`: `/` is bound to `search.start` by default.
- `status-bar`: the counts show matches while a search is active.

## Impact

- `src/db/migrations.rs`: a v3 migration creates an FTS5 table over article title, author and feed title, with triggers on `articles` and `feeds` and a backfill of existing rows. FTS5 is already compiled into the bundled SQLite.
- `src/db/articles.rs`: a search query for the list rows and the match counts, with tests. Query-to-FTS conversion escapes user input.
- `src/ui/search_bar.rs` (new): the search bar view.
- `src/app.rs`:
  - search state (query, focus);
  - `load_list` uses the search query when one is active;
  - Escape and Enter handling;
  - reruns the search after fetches and filter changes;
  - layout row for the search bar;
  - `scroll_into_view` height.
- `src/commands.rs`, `src/keymap.rs`: the two new commands and the `/` binding.
- `src/ui/status_bar.rs`: a "matches" counts label.
- `Cargo.toml`: enable iced's `advanced` feature (for unfocusing the search field). No new dependencies.
