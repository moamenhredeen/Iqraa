# Tasks

## 1. Visible range

- [x] 1.1 Add a pure `visible_range(scroll_y, height, len) -> Range<usize>` to `ui/list.rs` with `OVERSCAN = 10` (D1). Verify with unit tests: top, middle, end, empty list, a list shorter than the window, and a negative or overshooting `scroll_y`.

## 2. Windowed list

- [x] 2.1 Change `list::view` to take `scroll_y` and `height` and render a top spacer, a `keyed_column` of the visible rows keyed by article id, and a bottom spacer (D1, D2). Hide the scrollbar with `Scrollbar::hidden()` and drop the scrollbar style (D4). Verify with `cargo build`.
- [x] 2.2 Add `App::list_height()` (D3), use it in `scroll_into_view` and to pass the height to `list::view`, and drop a stale hover once its row leaves the built range (D5). Verify manually with a full list (500 rows):
  - wheel scrolling, fast touchpad flicks, `j`/`k`, `g`/`G` show rows everywhere with no gaps;
  - the selection stays in view, and the last row ends above the status bar;
  - hover, click and double click work;
  - no scrollbar appears on hover or while scrolling.

## 3. Verification

- [x] 3.1 Responsiveness: with 500 listed articles in a debug build, holding `j`, hovering rows and opening the command palette and feed picker feel as quick as with a short list. Filter changes, new articles arriving, and the empty states still behave as before.
- [x] 3.2 Check every scenario in `specs/article-list`
- [x] 3.3 `cargo clippy --all-targets -- -D warnings` and `cargo test` pass
