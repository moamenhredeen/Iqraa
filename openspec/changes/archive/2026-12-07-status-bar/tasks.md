# Tasks

## 1. Data

- [x] 1.1 Add `articles::view_counts(conn, feed) -> ViewCounts { total, unread }`; verify with unit tests for all feeds, one feed, and counts that change after `set_read`
- [x] 1.2 Add `feeds::health(conn) -> FetchHealth { last_success, failing }` (`last_success` = max `last_fetched_at` of feeds without `last_error`; failing feeds ordered by title); verify with unit tests: no feeds, all ok, a failed feed excluded from `last_success` and listed, recovery clears it

## 2. Config

- [x] 2.1 Parse `ui.status_bar` (bool, default `true`; a wrong type adds a problem and keeps the default) and add `# status_bar = true` to the template's `[ui]` section; verify with unit tests (false, wrong type) and the existing template tests

## 3. Bar surfaces and status bar view

- [x] 3.0 Add `bar_surface` / `bar_border` / `bar_hover` / `bar_muted` to `ui/style.rs` and restyle the title bar (D10): `weaker` surface, a 1 px bottom rule, the chip on `strong`, caption hover on `neutral`. Verify visually in Dark, Light and two more built-in themes: the bar is distinguishable from the list, the border is visible but quiet, and the chip and the hovered buttons stay readable.

- [x] 3.0b Title bar left side (D11, D12): remove the centered "Iqraa" and show "Local" + the view slot, a Zed-branch-style ghost button with "All feeds" or the feed title, no chip and no "×", opening the feed picker. Add "All feeds" as the first picker entry (D12), which clears the filter. Verify manually: both states look the same apart from the text, clicking opens Go to feed, picking "All feeds" clears the filter, and dragging from "Local" moves the window.
- [x] 3.1 Create `ui/status_bar.rs` with pure label functions `counts_label`, `updated_label`, `fetch_label` and `failed_tooltip` (singular/plural, "of N" when truncated, the 10-line limit with "+N more"); verify with unit tests covering every spec example string
- [x] 3.2 Implement `status_bar::view(StatusView)`:
  - 30 px row on the bar surface with a 1 px top border (D10), muted size-12 text, 12 px horizontal padding;
  - sections left / center / right;
  - danger-colored failure label with a tooltip;
  - palette hint hidden when unbound.

  Verify with `cargo build`.

## 4. App integration

- [x] 4.1 Place the bar as the third row outside the overlay stack (omitted when disabled), and include its height in the `scroll_into_view` viewport. Verify manually that the bar is visible with an overlay open, and that moving to the last article keeps the row fully above the bar.
- [x] 4.2 Wire the counts. Load `view_counts` and `health` in `load_list`, and adjust the view's unread count optimistically on toggle read (reverting on failure). Verify manually: counts for all feeds and for a filtered feed, toggling read, and position "N/M" following the selection.
- [x] 4.3 Wire the fetch status:
  - `fetch_started` / `fetch_done` counters that reset when idle;
  - a `HealthLoaded` reload after the fetches finish;
  - remove the title bar's fetch label and its `fetching` parameter.

  Verify manually: "Fetching x/y…" during fetch-all, "Updated just now" afterwards, a failing feed shown in red with a tooltip, still shown after a restart, and no "Fetching…" in the title bar.
- [x] 4.4 Add transient messages: `show_status` with an id and a 4 s expiry, and `StatusExpired`. In `Cycles`, track a `manual` flag per cycle and return it from `finished`. Show "N new articles" for focused cycles with news, and "No new articles" for manual cycles without news. Verify with a `Cycles` unit test for the flag, and manually: F5 with nothing new shows "No new articles" for about 4 s, and a newer message replaces it.
- [x] 4.5 Report OPML import and export success through the status bar, with a notice fallback when the bar is hidden. Errors stay as notices. Verify manually: import and export show the status messages, and with `ui.status_bar = false` the bar is gone, the list uses the full height and import/export show notices.

## 5. Verification

- [x] 5.1 Check every scenario in `specs/` (status-bar, title-bar surface + rename + removal, configuration, opml)
- [x] 5.2 `cargo clippy --all-targets -- -D warnings` and `cargo test` pass
- [x] 5.3 At archive: update the `title-bar` main spec Purpose (it still says "invisible title bar") to describe the visible Zed-style title bar
