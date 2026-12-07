# system-tray Specification

## Purpose

Keeps Iqraa reachable and running in the Windows system tray while no window is open, and defines how the main window is opened, closed and how the application quits.

## Requirements

### Requirement: Tray icon
On Windows, the application SHALL show an Iqraa icon in the system tray for as long as it runs, whether or not the main window is open.

#### Scenario: Icon at startup
- **WHEN** the application starts
- **THEN** the Iqraa tray icon appears

#### Scenario: Icon removed on quit
- **WHEN** the application quits
- **THEN** the tray icon disappears

### Requirement: Tray actions
A left click on the tray icon SHALL open the main window (or bring it to the front if already open). The tray icon's context menu SHALL offer *Open Iqraa* (same as left click), *Fetch all now* (runs `feeds.fetch-all`), and *Quit* (runs `app.quit`).

#### Scenario: Left click while in tray
- **WHEN** the window is closed and the user left-clicks the tray icon
- **THEN** the main window opens

#### Scenario: Left click while open
- **WHEN** the window is open behind other windows and the user left-clicks the tray icon
- **THEN** the main window comes to the front and gets focus

#### Scenario: Fetch from tray
- **WHEN** the user chooses *Fetch all now* in the tray menu
- **THEN** all feeds not already being fetched are fetched, without opening the window

#### Scenario: Quit from tray
- **WHEN** the user chooses *Quit* in the tray menu
- **THEN** the application exits

### Requirement: Unread tooltip
The tray icon's tooltip SHALL show the total number of unread articles across all feeds ("Iqraa — 42 unread", or "Iqraa" when there are none). It SHALL update after fetches store new articles, after read state changes, and after feeds are added or removed.

#### Scenario: After fetch
- **WHEN** a fetch stores 3 new articles and 10 were unread before
- **THEN** the tooltip reads "Iqraa — 13 unread"

#### Scenario: Nothing unread
- **WHEN** every article is read
- **THEN** the tooltip reads "Iqraa"

### Requirement: Close to tray
On Windows, closing the main window SHALL keep the application running in the tray: scheduled fetching continues and the window's resources are released. Reopening SHALL show a new main window with the same feed filter as before. The application SHALL exit only through `app.quit` (default Ctrl+Q, or tray *Quit*).

#### Scenario: Close window
- **WHEN** the user closes the main window
- **THEN** the window disappears, the process keeps running and the tray icon remains

#### Scenario: Fetching continues
- **WHEN** the window is closed and a feed becomes due
- **THEN** the feed is fetched on schedule

#### Scenario: Reopen keeps filter
- **WHEN** the list was filtered to "Rust Blog", the window was closed, and the user opens it from the tray
- **THEN** the reopened window shows the list filtered to "Rust Blog"

#### Scenario: Quit with keyboard
- **WHEN** the window is open and the user presses Ctrl+Q
- **THEN** the application exits and the tray icon disappears
