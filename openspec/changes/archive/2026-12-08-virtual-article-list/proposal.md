# Proposal

## Why

The article list builds a widget for every listed row on every update. Each key press, hover or tick re-creates, compares and lays out up to 500 rows (about 1,500 text widgets), even though only about 30 are visible. This is noticeable lag, most of all in debug builds.

The list's scrollbar adds little in a keyboard-driven app. With up to 500 rows its thumb is too small to aim with, and the status bar already shows the selected position ("14/340").

## What Changes

- **Virtualized rendering:** the article list builds only the rows in the visible area plus a few rows of margin. Empty space above and below them keeps the scroll height right. The work per update no longer depends on the number of listed articles.
- **No scrollbar:** the article list has no scrollbar. Wheel and touchpad scrolling and keyboard navigation work as before. **BREAKING** (spec): the "Unobtrusive scrollbar" requirement is removed.
- **Unchanged:** the list still shows at most the 500 newest articles of the view. Reaching older articles will come through a separate search change.

## Capabilities

### New Capabilities
None.

### Modified Capabilities
- `article-list`: the "Unobtrusive scrollbar" requirement is replaced by scrolling without a scrollbar. A new requirement says rendering cost must not grow with the number of listed articles.

## Impact

- `src/ui/list.rs`: `view` takes the scroll offset and the list height and builds only the visible slice between two spacers, keyed by article id. The scrollbar is hidden.
- `src/app.rs`:
  - a `list_height()` helper shared by `view` and `scroll_into_view`;
  - the list view gets `scroll_y`;
  - `ListScrolled` clears a stale hover.
- No new dependencies, no database changes, and no change to commands, key bindings, or the status bar.
