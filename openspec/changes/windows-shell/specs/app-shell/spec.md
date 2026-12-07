# Spec Delta

## ADDED Requirements

### Requirement: Closing the main window
On Windows, closing the main window SHALL keep the application running in the system tray (see `system-tray`). On platforms without tray integration, closing the main window SHALL exit the application.

#### Scenario: Close on Windows
- **WHEN** the user closes the main window on Windows
- **THEN** the application keeps running in the tray

#### Scenario: Close elsewhere
- **WHEN** the user closes the main window on a platform without tray integration
- **THEN** the application process exits

## REMOVED Requirements

### Requirement: Closing the main window exits the application
**Reason**: Iqraa now keeps running in the system tray on Windows when its window closes.
**Migration**: Quit with `app.quit` (Ctrl+Q) or the tray menu's *Quit*; see the `system-tray` capability and the new "Closing the main window" requirement.
