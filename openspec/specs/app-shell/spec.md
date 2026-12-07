# app-shell Specification

## Purpose

Defines the application lifecycle (startup, local data location, window close behavior) and the overlay layer that hosts modal views such as Add feed and confirmations.

## Requirements

### Requirement: Startup initializes local storage
On startup the application SHALL create its data directory (`%LOCALAPPDATA%\iqraa\` on Windows) and database if missing, apply any pending schema migrations, and then open the main window showing the article list.

#### Scenario: First run
- **WHEN** the application starts and no data directory exists
- **THEN** the data directory and an empty database are created
- **AND** the main window opens with an empty article list

#### Scenario: Subsequent run
- **WHEN** the application starts and a database from a previous run exists
- **THEN** existing feeds and articles are preserved
- **AND** the main window opens showing the stored articles

#### Scenario: Storage cannot be opened
- **WHEN** the data directory or database cannot be created or opened
- **THEN** the application reports the error and exits without corrupting existing data

### Requirement: Single modal overlay
The application SHALL show at most one overlay view at a time above the article list. While an overlay is open, keyboard input SHALL go to the overlay and not to the article list.

#### Scenario: Overlay captures keyboard
- **WHEN** an overlay is open and the user presses a list navigation key
- **THEN** the article selection does not change

#### Scenario: Opening an overlay replaces nothing underneath
- **WHEN** an overlay is open
- **THEN** the article list remains visible behind it and keeps its selection

### Requirement: Escape closes the overlay
Pressing Escape while an overlay is open SHALL close it without applying its pending action.

#### Scenario: Cancel with Escape
- **WHEN** an overlay is open and the user presses Escape
- **THEN** the overlay closes
- **AND** no data is changed by that overlay

#### Scenario: Late result after cancel
- **WHEN** an overlay started a background operation and the user closed the overlay before it finished
- **THEN** the operation's result is discarded and no overlay reopens

### Requirement: Closing the main window
On Windows, closing the main window SHALL keep the application running in the system tray (see `system-tray`). On platforms without tray integration, closing the main window SHALL exit the application.

#### Scenario: Close on Windows
- **WHEN** the user closes the main window on Windows
- **THEN** the application keeps running in the tray

#### Scenario: Close elsewhere
- **WHEN** the user closes the main window on a platform without tray integration
- **THEN** the application process exits

### Requirement: Minimum window size
The main window SHALL NOT be resizable below 480 × 320 px, so the title bar and list columns never overlap.

#### Scenario: Resize too small
- **WHEN** the user drags the window edge to make it narrower than 480 px
- **THEN** the window stops shrinking at 480 px
