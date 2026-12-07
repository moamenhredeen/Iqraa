# single-instance Specification

## Purpose

Ensures only one Iqraa process runs per user session, so the local database has a single owner, and makes launching Iqraa again bring up the running one.

## Requirements

### Requirement: One instance per user session
On Windows, when Iqraa is started while another Iqraa process of the same user session is running, the new process SHALL ask the running one to show its main window, and then exit without opening the database or showing any window of its own.

#### Scenario: Launch while in tray
- **WHEN** Iqraa runs with its window closed and the user starts Iqraa again
- **THEN** the running instance opens its main window
- **AND** the second process exits

#### Scenario: Launch while window open
- **WHEN** Iqraa runs with its window open behind other windows and the user starts Iqraa again
- **THEN** the existing window comes to the front and gets focus
- **AND** no second tray icon appears

#### Scenario: Start after quit
- **WHEN** the previous instance has quit (or crashed) and the user starts Iqraa
- **THEN** it starts normally as the only instance
