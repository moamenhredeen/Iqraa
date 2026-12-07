# opml Specification

## Purpose

Moves subscriptions in and out of Iqraa using OPML, the standard feed-list format, with a review step so the user decides exactly which folders and feeds are imported or exported.

## Requirements

### Requirement: Import file selection
The `feeds.import-opml` command SHALL open the operating system's file-open dialog filtered to OPML files (`*.opml`, `*.xml`, with an "All files" option). Cancelling the dialog SHALL change nothing. If the chosen file cannot be read or is not valid OPML, a notice SHALL explain the error and no review dialog SHALL open.

#### Scenario: Cancel dialog
- **WHEN** the user cancels the open dialog
- **THEN** no subscriptions change and nothing else is shown

#### Scenario: Invalid file
- **WHEN** the user picks a file that is not OPML
- **THEN** a notice explains that the file could not be read as OPML

### Requirement: Import review dialog
After a valid file is chosen, an import review dialog SHALL list the file's folders and feeds as a tree: folders (outlines without `xmlUrl`, nested names joined with " / ") with their feeds indented below, and feeds directly under `body` without a folder. Each feed row SHALL show its title (from `title`, else `text`, else the URL) and its URL in muted text. Every importable feed SHALL be selected by default; feeds whose check fails are deselected when the result arrives. The dialog SHALL show how many feeds are selected.

#### Scenario: Review opens with everything selected
- **WHEN** the user picks an OPML file with 2 folders and 10 importable feeds
- **THEN** the review dialog shows both folders with their feeds, all checked, and "10 selected"

### Requirement: Selecting folders and feeds
Each feed SHALL have a checkbox. Each folder SHALL have a checkbox that selects or deselects all importable feeds in it; it SHALL show as checked when all of them are selected, unchecked when none are, and as partially selected (a dash) otherwise. The dialog SHALL be usable with the keyboard: Up/Down (or `j`/`k`) move the highlight, Space toggles the highlighted folder or feed, Enter confirms, Escape cancels.

#### Scenario: Uncheck a feed
- **WHEN** the user unchecks one feed in folder "Rust" that has 3 feeds
- **THEN** that feed is not selected and the "Rust" folder shows as partially selected

#### Scenario: Uncheck a folder
- **WHEN** the user unchecks the "Rust" folder
- **THEN** all its feeds are deselected and the selected count drops accordingly

#### Scenario: Keyboard toggle
- **WHEN** the user highlights a feed with Down and presses Space
- **THEN** the feed's checkbox toggles

### Requirement: Feed status in the review
Each feed in the import review SHALL show a status:
- **invalid**: the URL is not an http(s) URL. Shown in the danger color, unchecked and not selectable.
- **already subscribed**: shown muted, unchecked and not selectable.
- **checking…**: while the feed is being checked.
- **unreachable** or **not a feed**: when the check fails (network/HTTP error, or the response is not a feed). Shown in the danger color with the reason on hover. The feed is deselected when the result arrives; the user can still select it again.
- **ok**: the check succeeded.

Feeds SHALL be checked in the background as soon as the dialog opens, sharing the normal fetch concurrency limit. The user SHALL be able to import before all checks have finished.

#### Scenario: Unreachable feed marked
- **WHEN** a feed's server cannot be reached during the check
- **THEN** its row shows "unreachable" in the danger color and it becomes unselected
- **AND** the user can still check it to import it anyway

#### Scenario: Invalid URL
- **WHEN** an outline's `xmlUrl` is `ftp://example.com/feed`
- **THEN** its row shows "invalid" in the danger color and cannot be selected

#### Scenario: Already subscribed
- **WHEN** a feed in the file is already subscribed
- **THEN** its row shows "already subscribed", unchecked and not selectable

#### Scenario: Import while checking
- **WHEN** some feeds are still "checking…" and the user presses Enter
- **THEN** the import proceeds with the selected feeds and the remaining checks are cancelled

### Requirement: Import selected feeds
Confirming the review SHALL subscribe exactly the selected feeds, all together (all or nothing), keeping each feed's folder and site URL (`htmlUrl`). Newly imported feeds SHALL be fetched in the background right away. The status bar SHALL then report how many feeds were imported as a transient message (a notice when the status bar is hidden). Cancelling the review SHALL change nothing.

#### Scenario: Import selection
- **WHEN** 10 feeds are listed, 2 are unchecked and the user confirms
- **THEN** 8 feeds are subscribed with their folders and the status bar shows "8 feeds imported"

#### Scenario: Import result without status bar
- **WHEN** `ui.status_bar` is `false` and an import adds 8 feeds
- **THEN** a notice reports "8 feeds imported"

#### Scenario: Folder kept
- **WHEN** an imported feed was nested under "Tech" and "Rust" in the file
- **THEN** its stored folder is "Tech / Rust"

#### Scenario: Cancel review
- **WHEN** the user presses Escape in the review dialog
- **THEN** no subscriptions change

#### Scenario: Articles arrive after import
- **WHEN** an import adds feeds
- **THEN** their articles start appearing in the list shortly afterwards

### Requirement: Export selection dialog
The `feeds.export-opml` command SHALL open an export dialog listing all subscriptions as a tree grouped by folder (same tree, checkbox and keyboard behavior as the import review), with everything selected by default and the selected count shown. Confirming SHALL open the operating system's file-save dialog (default name `iqraa-feeds.opml`); cancelling either dialog SHALL write nothing.

#### Scenario: Deselect before export
- **WHEN** the user unchecks the folder "Work" in the export dialog and confirms
- **THEN** the save dialog opens and the written file contains no feeds from "Work"

#### Scenario: Nothing selected
- **WHEN** every feed is unchecked
- **THEN** the export cannot be confirmed

### Requirement: Export file format
The written file SHALL be an OPML 2.0 document with head title "Iqraa feeds". Selected feeds with a folder SHALL be grouped under one outline per folder name, and selected feeds without one SHALL be direct children of `body`. Each feed outline SHALL have `type="rss"`, `text` and `title` set to the feed title (or URL when untitled), `xmlUrl`, and `htmlUrl` when the site URL is known. The status bar SHALL confirm the number of exported feeds as a transient message (a notice that also names the file when the status bar is hidden). A write failure SHALL be reported in a notice.

#### Scenario: Export structure
- **WHEN** the user exports 12 feeds, 5 of them in folder "Rust"
- **THEN** the file contains one "Rust" outline with 5 feeds and 7 feeds directly under `body`
- **AND** the status bar shows "Exported 12 feeds"

#### Scenario: Round trip
- **WHEN** the user exports all feeds, removes them, and imports the exported file with everything selected
- **THEN** the same feeds with the same folders are subscribed again

#### Scenario: Write failure
- **WHEN** the chosen location cannot be written
- **THEN** a notice explains the error
