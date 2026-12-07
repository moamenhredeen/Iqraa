# Design

## Context

The main window is `column![title_bar, content]`. Overlays are stacked only over `content`, and resize zones are stacked over the whole window. `title_bar::view(filter, maximized, fetching)` draws the "Fetching…" label from `!self.in_flight.is_empty()`.

The list's keyboard scrolling computes its viewport as `window_height - title_bar::HEIGHT`. `load_list` loads three things in one `Db::call`: the newest 500 articles (`LIST_LIMIT`), `feed_count` and the global `unread_total` (used for the tray tooltip).

Fetch cycles are tracked by `notify::Cycles`, which collects per-feed new-article counts and returns them when a cycle's last fetch finishes. `App::notify` suppresses the toast while the window has focus. The `feeds` table already stores `last_fetched_at` (set on both success and failure), `last_error` (cleared on success) and `error_count`.

A 60 s `Tick` subscription drives scheduled fetches and re-renders the view. tokio has the `time` feature. See proposal.md for motivation and `specs/status-bar` for behavior.

## Goals / Non-Goals

**Goals:**
- Zed-style framing: title bar and status bar as visible surfaces derived from the current theme (works for all built-in themes, light and dark), and no extra queries per frame.
- Counts that stay exact for the current view even when the list is truncated to 500 rows.
- Fetch health that persists across restarts (taken from the DB, not kept only in memory).
- The formatting logic is pure and unit-tested.

**Non-Goals:**
- Clickable status items (e.g. clicking "2 feeds failed" to open a list). Only the hover tooltip.
- A command or keyboard toggle for the bar (config only, by user decision).
- Replacing error notices or the startup config notice.

## Decisions

### D1. Layout: a third row outside the overlay stack
`view()` becomes `column![title_bar, content, status_bar]`, where `content` is `stack![list, overlay]` as before. The status bar sits outside the overlay stack, so overlays never cover it. It is omitted entirely when `ui.status_bar = false`.

`status_bar::HEIGHT = 30.0` (content 29 px + 1 px top border). Surface and border come from D10. Text is size 12 in the shared muted color; the failure label uses `palette.danger.base.color`. Horizontal padding is 12 px.

Sections are `row![left, space(Fill), center, space(Fill), right]`. With equal fill spaces, the center message stays roughly centered between the left and right sections; exact window-centering is not needed. The bottom resize zone (6 px) overlaps the bar's lower edge. That is fine: the text is vertically centered and the bar has no interactive parts except the tooltip.

The list viewport used by `scroll_into_view` becomes `window_height - title_bar::HEIGHT - status_height()`, where `status_height()` is 0 when the bar is hidden.

### D2. View counts from the DB, position from the loaded list
New `articles::view_counts(conn, feed: Option<FeedId>) -> ViewCounts { total, unread }`: two `COUNT(*)` queries over the existing indexes. It runs inside `load_list`'s `Db::call`, so a stale load (filter changed meanwhile) is dropped together with its counts.
- **Toggling read:** `ViewCounts.unread` is adjusted optimistically alongside `unread_total`, and reverted with it on failure.
- **Total:** when `total > articles.len()`, the label reads "N unread · {len} of {total} articles".
- **Position:** the selected article's index in `self.articles` plus one, followed by `/len`.

### D3. Fetch health from the DB
New `feeds::health(conn) -> FetchHealth`:
- `last_success`: `MAX(last_fetched_at) WHERE last_error IS NULL`. A failing fetch also sets `last_fetched_at`, so filtering on `last_error IS NULL` keeps the value meaning "the last time something actually updated".
- `failing`: `Vec<(title, error)>` for feeds with `last_error IS NOT NULL`, ordered by title.

`health` is loaded in `load_list`, and also after every finished fetch cycle. Today `load_list` runs only when new articles arrive, so a cycle that ends without new articles (but possibly with new failures) would leave the label stale. A separate lightweight `HealthLoaded` message avoids reloading 500 rows. Startup's first `load_list` provides the state from before the restart.

### D4. Fetch progress: counters reset when idle
`fetch_started: usize` and `fetch_done: usize` live on `App`.
- **`FeedsDue`:** adds the number of fetches it actually starts to `fetch_started`.
- **`FeedFetched`:** increments `fetch_done`.
- **Reset:** when `in_flight` becomes empty, both reset to 0 and the health reload is triggered.
- **Display:** "Fetching {done}/{started}…" while `in_flight` is non-empty.

Overlapping cycles (a tick during fetch-all) thus merge into one progress, as the spec requires. Per-cycle new-article accounting stays in `Cycles`.

### D5. Relative "Updated …" time is computed in `view`
`status_bar::updated_label(last_success, now)` is a pure function:
- < 60 s: "just now"
- < 60 min: "N min ago"
- < 24 h: "N h ago"
- otherwise: "N d ago"
- `None`: "Never updated"

`view` already calls `model::now()`, and the 60 s `Tick` causes a re-render, which meets "refresh at least once a minute" without a new subscription.

### D6. Transient messages: id + one-shot sleep
`status_message: Option<(u64, String)>`. `show_status(text)` stores a new id from `next_request` and returns `Task::perform(tokio::time::sleep(4 s), move |_| Message::StatusExpired(id))`. `StatusExpired(id)` clears the message only if the id still matches, so a newer message keeps its full duration. When the bar is hidden, `show_status` does nothing.

Sources:
- **Fetch cycle finished:**
  - `Cycles` gets a `manual: bool` per cycle (set from `fetch_due(all)`). `finished` returns the news plus that flag.
  - If the news total is > 0 and the toast was suppressed because the window has focus: show "N new articles". The text comes from the same total as `notify::summary`'s title.
  - If the total is 0 and the cycle is manual: show "No new articles".
  - With the window unfocused, the toast is the feedback. A message set then would usually have expired by the time the user looks, so none is shown.
- **OPML import/export success:** `report_result(title, text)` calls `show_status(text)` when the bar is shown, otherwise opens the existing `Notice::message(title, text)`.
  - Export: the notice keeps the path ("Exported 12 feeds to C:\…"); the status bar text is "Exported 12 feeds".
  - Import with 0 feeds still reports "0 feeds imported".
- **Errors:** unchanged (notices).

### D7. `status_bar::view` takes a plain struct
```rust
pub struct StatusView<'a> {
    pub counts: Option<CountsLabel>,     // None when no feeds
    pub message: Option<&'a str>,
    pub fetch: Option<FetchLabel<'a>>,   // None when no feeds
    pub palette_key: String,             // empty = no hint
}
```
The label strings are produced by pure functions in `status_bar.rs`, which are unit-tested:
- `counts_label(counts, listed, position)`
- `fetch_label(in_flight, done, started, health, now)`
- `failed_tooltip(&failing)`: at most 10 lines "Title: error", then "+N more".

The failure label is wrapped in `tooltip(…, Position::Top)` with the same container style as the OPML status tooltips.

### D8. Config `ui.status_bar`
`Config { status_bar: bool }`, default `true`. Parsed in the `[ui]` section with the same lenient bool handling as `notifications.enabled`, so a wrong type adds a problem and keeps the default. The config template gains a commented line under `[ui]`: `# status_bar = true`. The existing template tests ("as written is defaults", "uncommented is defaults") cover it. The setting is read at startup only, like every other config key.

### D9. Title bar loses the fetch label
`title_bar::view(filter, maximized)`: the `fetching` parameter and label are removed. The right side of the title bar is then only the drag area and window buttons.

### D10. Zed-style bar surfaces from the theme palette
Zed draws its title bar and status bar on a shared surface color (`title_bar.background` = `status_bar.background`) that is a step away from the editor background, with a 1 px `border` line toward the content. Iqraa supports all of iced's built-in themes, so no per-theme colors are hard-coded. Everything is derived from iced 0.14's extended palette, whose `background` levels `weakest`…`strongest` deviate from `base` toward the text color: lighter in dark themes, darker in light themes, exactly like Zed.

New helpers in `ui/style.rs`:
- `bar_surface(theme) = background.weaker`: the shared bar background, a subtle step from the list.
- `bar_border(theme) = background.strong`: the 1 px separator line.
- `bar_hover(theme) = background.neutral`: hover background for caption buttons.
- `bar_muted(theme)`: the current muted text (base text at alpha 0.45, moved out of `title_bar.rs`), used by both bars.

Layout:
- **Title bar:** a container with `bar_surface` and a 1 px bottom border, drawn as a 1 px `bar_border` rule below the 31 px bar. iced containers cannot draw a single-side border, so the rule is a separate 1 px-high container. The total stays `title_bar::HEIGHT = 32`.
- **Status bar:** mirrors this, with a 1 px rule on top and 25 px of content.

The former filter chip is removed (see D11). Its stronger background level is no longer needed.

Caption-button hover uses `bar_hover`. The red close hover is unchanged.

The exact palette levels are tuned visually during apply. If a level reads too strong or too weak across the built-in themes, adjusting it is a one-line change in `style.rs`. Overlays (palette, pickers, notices) keep their own styling; the dim backdrop of wide cards still covers only the content between the bars.

## Risks / Trade-offs

- **Two `COUNT(*)` queries per list load:** these are cheap at personal-reader scale (thousands of rows, indexed by feed), and `load_list` runs only on filter change, new articles and startup.
- **The bar takes 30 px from the list:** this is the cost of the feature, and users who prefer the space can set `ui.status_bar = false`.
- **Focus-dependent fetch message:** a cycle that finishes while the window is unfocused shows neither a toast-free message nor a stale one. This is acceptable: the toast covers that case.
- **Losing the path in export feedback:** the status bar text drops the file path to stay short. The user chose the location seconds earlier in the save dialog.

### D11. Title bar left side: account name + view slot
The centered "Iqraa" name is removed. The left side of the drag area becomes `row!["Local", view_slot]`, like Zed's project name and branch name:
- **"Local":** size 12 in the base text color at alpha 0.85, slightly stronger than the muted bar text, like Zed's project name. It is plain text inside the drag area, so dragging from it moves the window. Accounts don't exist yet. The label is a constant (`title_bar::ACCOUNT_NAME`), to be replaced when an accounts change introduces local and service-backed accounts (e.g. Inoreader, Feedly).
- **View slot, unfiltered:** "All feeds" as a ghost button, with muted text and the `bar_hover` background on hover, sending `Message::Run(Command::FeedGoTo)`.
- **View slot, filtered:** the same ghost button showing the feed title, truncated at 240 px. There is no pill and no "×", as in Zed's branch button. Clearing goes through the picker's "All feeds" entry or `view.all-feeds`.

The buttons capture their own clicks, so the rest of the strip stays the drag area.

### D12. "All feeds" entry in the feed picker
The feed picker's value type becomes `Option<FeedSummary>`, where `None` is "All feeds". It is prepended to the list only when at least one feed exists, which keeps the "No feeds" empty state.
- **Choosing `None`:** runs the same path as `view.all-feeds`.
- **Choosing a feed:** sets the filter as before.
- **Unread detail:** the entry shows the total unread count, which the app already has as `unread_total`.

It takes part in fuzzy matching like any other item, so typing "all" finds it.
