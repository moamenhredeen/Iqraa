# Proposal

## Why

The main window shows only the article list, so the user can't see at a glance how much is unread in the current view, whether feeds are up to date or failing, or where they are in the list. Results of simple actions (an import, a manual fetch while the window is focused) either interrupt with a modal notice or are not shown at all. A compact status bar at the bottom gives this context. Like Zed, both bars are visible surfaces that frame the content, rather than invisible strips.

## What Changes

- **Zed-style bars**: the title bar becomes a visible surface. It gets a background slightly different from the content, taken from the theme, and a 1 px border line toward the content. It is no longer invisible.
- Title bar left side, like Zed's project name and branch name: the account name "Local" followed by the view slot. The slot is styled like Zed's branch switcher: a borderless button showing "All feeds" or the filtered feed's title. Clicking it opens the feed picker, which gains an "All feeds" entry for clearing the filter. The filter chip and its "×" are removed. The centered "Iqraa" name is removed. "Local" is a static label until real accounts exist (a local account plus service-backed ones such as Inoreader or Feedly, in a later change).
- New status bar at the bottom of the main window, on the same surface as the title bar, with small muted text.
  - **Left**: counts for the current view ("12 unread · 340 articles") and the selected position ("14/340").
  - **Center**: short transient messages that disappear after a few seconds.
  - **Right**: fetch status and the command palette key hint ("Ctrl+P Commands").
- Fetch status shows "Fetching 3/12…" while a fetch runs, otherwise "Updated 5 min ago", plus "2 feeds failed" in the danger color when feeds are failing. Hovering the failed label shows which feeds fail and why.
- Transient messages:
  - Replace the success notices of OPML import and export ("8 feeds imported", "Exported 12 feeds").
  - Report a finished fetch cycle while the window is focused ("7 new articles"), when no toast is shown.
  - Report "No new articles" after a manual `feeds.fetch-all`.
  - Errors keep using notices.
- **BREAKING (visual)**: the "Fetching…" label moves from the title bar to the status bar. The feed filter stays in the title bar, as the view slot.
- New config key `ui.status_bar` (boolean, default `true`) hides the status bar. There is no command for it. When it is hidden, OPML success results fall back to notices.

## Capabilities

### New Capabilities
- `status-bar`: the bottom bar, its sections, fetch status, transient messages, and the config switch.

### Modified Capabilities
- `title-bar`: the invisible title bar becomes a visible Zed-style surface with a border, and the requirement is renamed to "Frameless main window with title bar". Title bar content changes to "Local" + view slot. The "Fetch indicator" requirement is removed (it moves to the status bar).
- `configuration`: adds `ui.status_bar` to the supported settings.
- `feed-filter`: the feed picker lists "All feeds" first, and picking it clears the filter. The filter indicator becomes the view slot.
- `opml`: import and export success is reported as a status bar message instead of a notice (a notice when the status bar is hidden).

## Impact

- **New** `src/ui/status_bar.rs`: the view.
- `src/app.rs`:
  - New state: view counts, fetch progress, failed feeds, last update, transient message with expiry.
  - `load_list` also loads view counts and fetch health.
  - Message expiry.
  - The list viewport height accounts for the bar.
  - OPML success paths change.
- `src/ui/title_bar.rs`: the fetching label is removed. The bar gets a surface background and a bottom border; the caption-button hover color moves to a stronger level so it stays visible on the new surface. The chip is replaced by the view-slot button.
- `src/ui/style.rs`: shared bar surface and border colors.
- `src/db/articles.rs`: new query for counts per view (total and unread, optional feed).
- `src/db/feeds.rs`: new query for fetch health (latest `last_fetched_at`, feeds with `last_error`).
- `src/config.rs`: parses and documents `ui.status_bar`, including in the default config template.
- No new dependencies and no schema migration: `last_error` and `last_fetched_at` already exist.
