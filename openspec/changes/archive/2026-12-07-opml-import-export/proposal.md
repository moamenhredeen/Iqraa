# Proposal

## Why

OPML is the standard format feed readers use to move subscriptions around. Without it, switching to Iqraa means re-adding every feed by hand, and there is no way to back up or move the feed list. Subscriptions live in SQLite (a core-app decision), so OPML is the portability promise made then: it lets you move from or to any other reader.

## What Changes

- **Import OPML…** command: opens the native Windows "Open" dialog (filtered to `*.opml` / `*.xml`), then a **review dialog** listing the file's folders and feeds as a tree with checkboxes, everything selected by default:
  - folder checkboxes select/deselect their feeds (partial state shown as a dash),
  - each feed is **checked in the background** (sharing the fetch concurrency limit): *unreachable* / *not a feed* are marked in the danger color and deselected (the user can re-check them); *invalid* URLs (danger) and *already subscribed* feeds (muted) are unchecked and not selectable,
  - keyboard: j/k or arrows, Space toggles, Enter imports, Escape cancels; importing is possible before all checks finish.
  Confirming subscribes exactly the selected feeds (keeping folders in the feed's folder field, for the future sidebar), fetches them right away, and a notice reports the count.
- **Export OPML…** command: opens an **export dialog** with the same tree of all subscriptions (all selected), then the native "Save" dialog (default name `iqraa-feeds.opml`), and writes the selected feeds as OPML 2.0 grouped by folder, with feed title, feed URL and site URL. A notice confirms the file and count.
- **Errors are shown, never silent**: an unreadable or invalid file, or a write failure, is reported in a notice. Nothing is half-imported (one transaction).
- Cancelling a dialog does nothing.
- The existing config-problem notice becomes a general notice overlay (title + lines) so import/export results use the same look.

## Capabilities

### New Capabilities
- `opml`: importing from an OPML file through a review dialog (tree with folder/feed checkboxes, background reachability checks, status marks, selected-only import with folders, background fetch) and exporting through a selection dialog to an OPML 2.0 file, including error reporting.

### Modified Capabilities
- `commands`: the command set gains `feeds.import-opml` ("Import OPML…") and `feeds.export-opml` ("Export OPML…").

## Impact

- **Code**: new `opml` module (parse outlines → feeds with folder; build document from feeds); new `ui/feed_tree.rs` (selectable folder/feed tree with tri-state folder checkboxes and status badges, shared by import review and export); `db::feeds` gains `import` (bulk insert of the selected feeds in one transaction) and `list_for_export`; `NewFeed` gains `folder`; `Fetcher` gains a `check` that shares its concurrency limit; `app.rs` runs the dialogs and checks as async tasks; `ui/notice.rs` is generalized (title + lines), used by config problems and OPML results.
- **Dependencies**: `rfd` (native file dialogs) and `quick-xml` (already in the tree via feed-rs) for a lenient OPML reader/writer.
- **Files**: reads the chosen OPML file; writes only the file the user picks in the Save dialog.
- **Non-goals**: syncing with remote services, importing read/starred state, merging folders of already-subscribed feeds, renaming feeds/folders in the review dialog, drag-and-drop import, a sidebar showing folders (extras).
