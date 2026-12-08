# Tasks

## 1. Index and queries

- [x] 1.1 Add migration v3 (D1): `articles_fts` FTS5 table with `unicode61 remove_diacritics 2`, a backfill, and the insert/delete/update triggers, plus the feed-title trigger with its `WHEN` clause. Verify with migration tests:
  - fresh and upgraded databases (v2 with rows) reach the latest version with an index that has one row per article;
  - inserting, retitling and deleting articles, and removing a feed (cascade), keep the index in sync;
  - updating a feed title updates `feed`, and re-setting the same title does not touch the index rows (check `total_changes`).
- [x] 1.2 Add `fts_query(input) -> Option<String>` (D2). Verify with unit tests: plain words, mixed case, punctuation and quotes, `OR`/`NOT`/`NEAR`, `(`, `*`, `:`, only spaces or punctuation (`None`), and non-ASCII words.
- [x] 1.3 Add `articles::search(conn, query, feed, limit)` and `articles::search_counts(conn, query, feed)` (D3). Verify with unit tests:
  - words in any order and across title, author and feed;
  - prefix ("surv"), with "Trust" not matching "rust";
  - accents ("cafe" matches "Café");
  - feed scope;
  - newest-first order and the limit;
  - counts with unread;
  - a query built from hostile input runs without error.

## 2. Commands and keys

- [x] 2.1 Add `Command::SearchStart` (`search.start`, "Search articles") and `Command::SearchClear` (`search.clear`, "Clear search"), and the default binding `/`. Verify with the commands exhaustiveness test and a keymap test that `/` resolves to `search.start` (checking how `/` is reported as a key on Windows).

## 3. Search bar and app wiring

- [x] 3.1 Create `ui/search_bar.rs` (D7) with `HEIGHT`, `SEARCH_INPUT_ID` and `view`. Verify with `cargo build`.
- [x] 3.2 Add the `Search` state and messages (`SearchChanged`, `SearchSubmitted`) and the `search.start` / `search.clear` handlers (D4–D6):
  - `load_list` uses the query, and `ListData` carries it for the staleness check;
  - the Escape order, Down/Enter from the field, `focused` resets on row clicks;
  - `clear_search` with `reveal_selection`.

  Verify with `cargo build`, then manually: `/`, typing filters live, Enter or Down goes to the results, `j`/`k`/`r`/Enter work, `/` refocuses with the query, and Escape clears and keeps the selection.
- [x] 3.3 Layout (D7): put the search bar row between the content and the status bar, include it in `list_height()`, and show the empty-result hint. Verify manually: the last result row sits above the search bar, the status bar stays below, and with `ui.status_bar = false` the search bar is at the bottom.

## 4. Status bar

- [x] 4.1 Add the "matches" noun to `counts_label` and the search bar's match label (D8). Verify with unit tests for "2 unread · 37 matches", "1 match", "500 of 812 matches" and "No matches".

## 5. Verification

- [x] 5.1 Manual:
  - search over all feeds and within a filtered feed;
  - switching feed while searching keeps the query;
  - a fetch adds a matching article to the results;
  - searching finds an article older than the newest 500;
  - hostile input (`"c++" OR (`) shows no error;
  - the command palette entries "Search articles" and "Clear search" work.
- [x] 5.2 Check every scenario in `specs/` (search, article-list, commands, keybindings, status-bar)
- [x] 5.3 `cargo clippy --all-targets -- -D warnings` and `cargo test` pass
