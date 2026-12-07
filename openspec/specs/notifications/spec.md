# notifications Specification

## Purpose

Tells the user about new articles with one Windows toast per fetch cycle, without becoming noisy, and lets them turn toasts off.

## Requirements

### Requirement: Summary toast per fetch cycle
A fetch cycle is the set of feeds fetched together by one trigger: startup, a scheduled check, or `feeds.fetch-all`. When every fetch of a cycle has finished and the cycle stored at least one new article, the application SHALL show one Windows toast. Its title SHALL give the total (e.g. "7 new articles", "1 new article") and its body the per-feed counts, largest first, at most three feeds and then "+N more" (e.g. "HN 4, Rust Blog 3").

#### Scenario: New articles in two feeds
- **WHEN** a scheduled check fetches 5 feeds and stores 4 new articles in "HN" and 3 in "Rust Blog"
- **THEN** one toast appears with title "7 new articles" and body "HN 4, Rust Blog 3"

#### Scenario: Many feeds
- **WHEN** a cycle stores new articles in 5 feeds
- **THEN** the body names the three feeds with the most new articles followed by "+2 more"

#### Scenario: Nothing new
- **WHEN** a cycle finishes without new articles (including all-failed or not-modified fetches)
- **THEN** no toast is shown

#### Scenario: Overlapping cycles
- **WHEN** a manual "fetch all" starts while a scheduled cycle is still running
- **THEN** each cycle shows at most one toast covering only the feeds it fetched

### Requirement: Toast suppression
No toast SHALL be shown while the Iqraa main window has keyboard focus, because the list already shows the new articles. Toasts SHALL also not be shown when `notifications.enabled` is `false`.

#### Scenario: Window focused
- **WHEN** a cycle stores new articles while the Iqraa window has focus
- **THEN** no toast is shown and the list updates

#### Scenario: Window open but in background
- **WHEN** a cycle stores new articles while the Iqraa window is open but another application has focus
- **THEN** the toast is shown

#### Scenario: Disabled in config
- **WHEN** the config sets `notifications.enabled = false`
- **THEN** no toasts are shown, and the tray tooltip still updates

### Requirement: Toast click opens Iqraa
Clicking a toast while Iqraa is running SHALL open the main window (or bring it to the front).

#### Scenario: Click toast while in tray
- **WHEN** the window is closed and the user clicks a new-articles toast
- **THEN** the main window opens showing the article list

### Requirement: App identity
The application SHALL identify itself to Windows with the AppUserModelID `Iqraa.Reader`, so toasts and taskbar entries are attributed to Iqraa. For development without an installer, the repository SHALL provide `scripts/dev-register.ps1` (registers `Iqraa.Reader` under the current user with display name "Iqraa" and the Iqraa icon, no admin rights) and `scripts/dev-unregister.ps1` (removes exactly that registration).

#### Scenario: Registered for development
- **WHEN** the developer has run `scripts/dev-register.ps1` and a toast is shown
- **THEN** the toast shows "Iqraa" and the Iqraa icon as its source

#### Scenario: Unregister
- **WHEN** the developer runs `scripts/dev-unregister.ps1`
- **THEN** the registration is removed and nothing else in the registry changes
