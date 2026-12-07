# Spec Delta

## MODIFIED Requirements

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
