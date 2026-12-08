# Design

## Context

- **Stored data:** per article, only `title`, `author`, `url`, dates and `read` are kept (no content). The feed title comes from `feeds.title`, falling back to the URL. `record_parsed` rewrites `feeds.title` on every successful fetch, usually with the same value.
- **Loading the list:** `App::load_list` loads the list rows (`list_newest`, 500), the feed count, the unread total, the view counts and the fetch health in one `db.call`. `ArticlesLoaded` drops results for a filter that is no longer active and keeps the selection when the selected article is still listed.
- **Keys:**
  - `on_event` sends `KeyPressed` only when no widget captured the key. A focused `text_input` captures typed characters but not Up or Down.
  - Escape always arrives as `Message::Escape`, which closes an overlay first.
- **Layout:** `App::view` uses `column![title_bar, stack![list, overlay?], status_bar?]`, with the outer stack for the resize zones. The list virtualizes rows using `list_height()`.
- **SQLite:** the bundled build has FTS5 enabled (`-DSQLITE_ENABLE_FTS5`).

## Goals / Non-Goals

**Goals:**
- Word-prefix search over all stored articles of the view, fast at 100k+ articles.
- Reuse the main list, the row layout and all article commands for results.
- Keep the widget tree stable for the list, so opening search doesn't re-lay out rows that stay visible.

**Non-Goals:**
- Searching article content (not stored).
- Search syntax (phrases, OR, NOT, field filters). Highlighting matches in rows.
- Search history, saved searches, ranking by relevance.

## Decisions

### D1. FTS5 table maintained by triggers (migration v3)

```sql
CREATE VIRTUAL TABLE articles_fts USING fts5(
    title, author, feed,
    tokenize = 'unicode61 remove_diacritics 2'
);
-- rowid = articles.id
INSERT INTO articles_fts(rowid, title, author, feed)
    SELECT a.id, a.title, a.author, COALESCE(f.title, f.url)
    FROM articles a JOIN feeds f ON f.id = a.feed_id;
CREATE TRIGGER articles_fts_insert AFTER INSERT ON articles BEGIN
    INSERT INTO articles_fts(rowid, title, author, feed)
    VALUES (new.id, new.title, new.author,
            (SELECT COALESCE(title, url) FROM feeds WHERE id = new.feed_id));
END;
CREATE TRIGGER articles_fts_delete AFTER DELETE ON articles BEGIN
    DELETE FROM articles_fts WHERE rowid = old.id;
END;
CREATE TRIGGER articles_fts_update AFTER UPDATE OF title, author ON articles BEGIN
    UPDATE articles_fts SET title = new.title, author = new.author WHERE rowid = new.id;
END;
CREATE TRIGGER feeds_fts_title AFTER UPDATE OF title, url ON feeds
WHEN old.title IS NOT new.title OR old.url IS NOT new.url BEGIN
    UPDATE articles_fts SET feed = COALESCE(new.title, new.url)
    WHERE rowid IN (SELECT id FROM articles WHERE feed_id = new.id);
END;
```

- **Feed title updates:** the `WHEN` clause matters, because every fetch rewrites `feeds.title`. Without it, every fetch would rewrite the index rows of every article of that feed.
- **Feed removal:** `ON DELETE CASCADE` deletes fire the `articles` delete trigger, since SQLite runs triggers for foreign-key actions.
- **Tokenizer:** `remove_diacritics 2` makes "cafe" match "Café".
- **Content storage:** a normal FTS5 table keeps a copy of the indexed text (titles are short; roughly the size of `articles.title`). That's simpler and less fragile than an external-content table with `content=articles`, which can't index the feed title from another table.
- **Alternatives:**
  - `LIKE '%…%'` with no index: a full scan, substring rather than word-prefix, and no accent folding.
  - Fuzzy matching in memory: needs all titles loaded and ranks old and new articles together.

### D2. Query conversion

`fts_query(input) -> Option<String>`:
1. Split the input on every character that is not alphanumeric.
2. Drop empty parts.
3. Wrap each word in double quotes (doubled quotes are impossible after the split) and append `*` for prefix matching.
4. Join the words with spaces (implicit AND).

No words gives `None`: no filtering. Example: `"c++" OR (` becomes `"c"* "OR"*`. Quoting makes `OR`, `NOT`, `NEAR` and column filters plain words, so user input can never form FTS syntax or raise an error.

### D3. Search query and counts

`articles::search(conn, query, feed, limit) -> Vec<ArticleRow>` runs `list_newest`'s select joined with `articles_fts`:

```sql
... FROM articles_fts JOIN articles a ON a.id = articles_fts.rowid JOIN feeds f ...
WHERE articles_fts MATCH ?1 [AND a.feed_id = ?2]
ORDER BY COALESCE(a.published_at, a.fetched_at) DESC, a.id DESC LIMIT ?
```

`articles::search_counts(conn, query, feed) -> ViewCounts` returns the matches and the unread matches. `load_list` takes `Option<String>` (the converted query). It returns rows and counts from search when the query is set, and from the normal queries otherwise. Feed count, unread total and health are loaded as before.

### D4. App state and staleness

```rust
struct Search { input: String, focused: bool }
search: Option<Search>   // None = search bar closed
```

- **What `load_list` reads:** `self.search.as_ref().and_then(|s| fts_query(&s.input))`.
- **Stale results:** `ListData` carries the query it was loaded for. `ArticlesLoaded` drops results whose `(feed, query)` differs from the current one, extending today's feed check. Because each keystroke changes the query, out-of-order results are discarded with no request ids.
- **No debounce:** FTS5 prefix queries on an indexed table take a few milliseconds, so each `SearchChanged(text)` starts a `load_list` directly.

### D5. Focus and keys

- **`search.start`:**
  - creates `Search` if absent;
  - sets `focused = true`;
  - returns `operation::focus(SEARCH_INPUT_ID)` plus `move_cursor_to_end`.
- **Typing:** `SearchChanged(text)`:
  - sets the input;
  - clears the selection;
  - resets `scroll_y` and scrolls to the top;
  - starts `load_list`.
- **Enter in the field:** `on_submit` sends `SearchSubmitted`, which:
  - sets `focused = false`;
  - unfocuses the input (`iced::advanced::widget::operate(operation::focusable::unfocus())`, since there is no runtime helper; this needs iced's `advanced` cargo feature, which only exposes existing APIs);
  - selects index 0 when results exist.
- **Down in the field:** the field doesn't capture Up/Down, so the key arrives as `KeyPressed`. When `search.focused`, Down is handled like Enter and Up is ignored, before the keymap lookup.
- **Escape:** order in `Message::Escape`: overlay open closes the overlay; otherwise an active search clears the search; otherwise the keymap lookup runs (as today).
- **`search.clear`:** runs the same clear path.
- **Stale focus flag:** a click on a row (`Clicked`, `DoubleClicked`) sets `focused = false`, because the input loses focus on outside clicks. The flag can still go stale if the user clicks into the field manually; then Down runs `article.next` and focus stays in the field, which is harmless. `/` re-syncs it.

### D6. Clearing

`clear_search`:
1. Set `search = None`.
2. Set `reveal_selection = true`.
3. Start `load_list`.

When `ArticlesLoaded` arrives with `reveal_selection` set, the selection is kept if the article is listed (existing logic) and `scroll_into_view` runs for it. Otherwise the list stays at the top. If the input had focus, it is unfocused.

### D7. Search bar view and layout

`ui/search_bar.rs`:
- `view(input, matches_label, focused) -> Element`;
- 30 px tall, 1 px top rule, `style::bar` surface, matching the status bar;
- a muted "/" glyph, a borderless `text_input` (id `SEARCH_INPUT_ID`, size 12, transparent background), a muted match label, and "Esc to clear" on the right.

Layout: `column![title_bar, stack![list, overlay?], search_bar?, status_bar?]`.
- **Stable list subtree:** the list stack keeps index 1, so opening search doesn't rebuild the list. Only the status bar's subtree, which comes after the search bar, gets rebuilt.
- **List height:** `list_height()` also subtracts `search_bar::HEIGHT` when search is open, so virtualization and `scroll_into_view` stay right.
- **Empty hint:** "No articles match "<input>"." while searching with words and no results.

### D8. Status bar and match labels

- **Status bar counts:** `counts_label` gains a noun parameter ("articles" or "matches", singular "match"). `status_view` passes "matches" while a search with words is active.
- **Search bar match label:** "No matches", "1 match" or "N matches", from the same counts. It shows nothing while the query has no words.

### D9. Refreshes while searching

All existing `load_list` callers automatically include the active query: fetch completion, filter changes, imports and feed removal. A filter change keeps `search` and re-runs it in the new view. Read toggles are optimistic and don't reload, so a toggled result stays in the list.

## Risks / Trade-offs

- **Migration time on large databases:** the backfill indexes every article once, about a second for 100k rows on first start after the update. → It runs once, inside the migration transaction.
- **Index size:** the FTS copy of title, author and feed adds roughly the size of those columns again. → Acceptable for an RSS database.
- **Tokenizer and splitter mismatch:** D2 splits on non-alphanumeric characters, while `unicode61` has its own rules (e.g. for some symbols and CJK). → Mismatches only make a query stricter or looser, never invalid. CJK prefix search is limited, acceptable for now.
- **Stale `focused` flag** (D5). → Harmless fallback, and corrected by clicks and `/`.
- **Result limit:** at most 500 results, the newest matches. → The status bar shows "500 of N matches"; refining the query narrows it.
