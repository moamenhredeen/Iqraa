# Design

## Context

- **Rendering:** `ui/list.rs` renders `scrollable(column(rows))` with one `mouse_area(container(row))` per listed article, at most `LIST_LIMIT = 500`. Every row is exactly `ROW_HEIGHT` (30 px). The scrollable uses `style::thin_scrollbar()` and `style::scrollbar`. The pickers and the feed tree use them too, and keep them.
- **Scrolling:** `scroll_y` is tracked from `ListScrolled(y)` and from `scroll_into_view`, which computes the visible height as `window_height - title_bar::HEIGHT - status_bar_height()`.
- **Hover:** `RowHovered` and `RowUnhovered` from each row's `mouse_area` maintain `hovered`.
- **iced 0.14.2:**
  - It has no virtual list widget.
  - `keyed_column` matches children by key.
  - `scrollable::Scrollbar::hidden()` keeps scrolling without drawing a scrollbar.

## Goals / Non-Goals

**Goals:**
- Per-update work proportional to the visible rows (about 30), not the listed rows (up to 500).
- Keep existing behavior: selection by id, scroll-into-view, hover, click and double click, and the empty states.
- No scrollbar on the article list.

**Non-Goals:**
- Paging or removing the 500 cap. Older articles will be reached through search, a separate change.
- Variable row heights.
- Changing the scrollbars of the pickers or the feed tree.

## Decisions

### D1. Manual windowing in `list::view`

`view` gets `scroll_y` and the list height, computes the visible range with a pure function, and renders:

```
first = floor(scroll_y / ROW_HEIGHT) - OVERSCAN        (clamped to >= 0)
last  = ceil((scroll_y + height) / ROW_HEIGHT) + OVERSCAN  (clamped to len)
column![ space(first * ROW_HEIGHT),
         keyed_column(rows[first..last] keyed by article id),
         space((len - last) * ROW_HEIGHT) ]
```

- **Overscan:** `OVERSCAN = 10` rows on each side covers the frame between a scroll event and the rebuilt view, and fast wheel or touchpad flicks.
- **Content height:** the content is still `len * ROW_HEIGHT` tall, so `scroll_into_view` math and the scroll range are unchanged.
- **Alternatives:**
  - `lazy` per row: still builds and lays out every row on each update.
  - A custom `Widget` that lays out only visible children: cleaner, but much more code than slicing a fixed-height list.

### D2. `keyed_column` keyed by `ArticleId`

As the window slides, a plain `column` matches children by position, so every visible row gets new content on each scroll step. Its text is then re-shaped, and the hover state of its `mouse_area` belongs to a different article. With keys:
- a row keeps its widget state while it stays in the window, and only rows entering the window are shaped;
- the same holds when a reload inserts new articles at the top.

### D3. List height from the window

The visible height is `window_height - title_bar::HEIGHT - status_bar_height()`, the formula `scroll_into_view` already uses. It moves into one `list_height()` helper used by both `scroll_into_view` and `view`. `on_scroll` fires only on scroll events, so a height taken from it would be stale after a resize or after toggling the status bar.

### D4. Hidden scrollbar

The article list's scrollable uses `Direction::Vertical(Scrollbar::hidden())` and drops the `style::scrollbar` style. The rows keep their `ROW_INSET` padding on both sides, so the gap that used to hold the scrollbar on the right is now symmetric with the left. `style::thin_scrollbar` and `style::scrollbar` stay for the pickers and the feed tree.

### D5. Hover across a sliding window

`mouse_area` re-checks its hover whenever the cursor or its own bounds change, so rows that are still built update their hover while the list scrolls under a still cursor; clearing the hover on every scroll would wrongly drop it. A row that leaves the built window (beyond the overscan, e.g. on a long jump with `G`) is dropped without an `on_exit`, though, and its id could later light up the row again. So after `ListScrolled` and `scroll_into_view`, `drop_stale_hover` clears `hovered` only when its row is no longer in the built range.

## Risks / Trade-offs

- **Window and offset drift:** the rendered window is only as fresh as `scroll_y`. → `scroll_y` is set from `ListScrolled` and, before the scroll task runs, from `scroll_into_view`, so the next view after any scroll renders the right range. The 10-row overscan absorbs one frame of lag.
- **No visible scroll position for wheel scrolling:** the status bar position follows the selection, not the viewport. → Accepted by the spec change; the list is keyboard-first.
- **Scroll operations still work with a hidden scrollbar.** `operation::scroll_to` acts on scrollable state, not on the scrollbar. → Checked by the manual verification in tasks 2.2 and 3.1.
