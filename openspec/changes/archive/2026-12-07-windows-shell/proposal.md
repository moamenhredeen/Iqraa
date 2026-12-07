# Proposal

## Why

A feed reader is useful when it keeps watching feeds in the background and says when something new arrives. Today Iqraa exits when its window closes, so it only fetches while you look at it. The window also holds about 200 MB of renderer memory while open (measured in core-app). This change makes Iqraa a proper Windows background app. It lives in the system tray, notifies about new articles, and holds no window (and no renderer memory) until you open it.

## What Changes

- **Tray icon** with the Iqraa icon. A left click opens the window. The right-click menu has *Open Iqraa*, *Fetch all now* and *Quit*. The tooltip shows the total number of unread articles ("Iqraa — 42 unread") and refreshes after fetches and read-state changes.
- **Closing the window keeps Iqraa running** in the tray. The window is destroyed, not hidden, so its renderer memory is freed. Fetching continues on schedule. Reopening creates a fresh window and keeps the feed filter. `app.quit` (Ctrl+Q, tray *Quit*) is the only way to exit. **BREAKING** (behavior): closing the window no longer exits.
- **Summary toast per fetch cycle**: when a fetch cycle (startup, scheduled tick, or "fetch all") stores new articles, one Windows toast says e.g. "7 new articles" with a per-feed breakdown ("Rust Blog 3, HN 4"). Clicking it opens the window. There is no toast when nothing is new, or when the Iqraa window has focus. A new `notifications.enabled` setting (default `true`) turns toasts off.
- **App identity for toasts**: the process uses the AppUserModelID `Iqraa.Reader`. For development without an installer, `scripts/dev-register.ps1` / `scripts/dev-unregister.ps1` add/remove the HKCU registration (display name + icon) Windows needs to show toasts as "Iqraa".
- **Single instance**: starting Iqraa while it already runs brings up the existing window (opening it if it is in the tray) and the new process exits, so two processes never share the database.
- **App icon** embedded in the executable (Explorer, taskbar, tray).
- Tray, toasts and single instance are Windows-only. On other platforms the app keeps today's behavior (closing the window exits).

## Capabilities

### New Capabilities
- `system-tray`: tray icon, left-click and menu actions, unread tooltip, and the window lifecycle (close to tray, reopen, quit).
- `notifications`: when a summary toast is shown, its content, click behavior, suppression rules and the enable setting. Also the app identity and dev registration scripts.
- `single-instance`: detecting a running instance and handing over to it.

### Modified Capabilities
- `app-shell`: "Closing the main window exits the application" is replaced. On Windows, closing the window keeps the app running in the tray; elsewhere it still exits.
- `configuration`: adds the `notifications.enabled` setting to the supported settings.

## Impact

- **Code**: new `shell` module (`tray.rs`, `toast.rs`, `instance.rs`, plus a shared event channel that feeds an iced `Subscription`); `main.rs` checks single instance before opening the DB and sets the AUMID; `app.rs` gains window lifecycle (open/close/reopen, focus tracking), fetch-cycle accounting for toasts, and unread-count refresh; `FeedToFetch` gains the feed title; new query `articles::unread_count`.
- **Dependencies** (Windows-only): `tray-icon`, `tauri-winrt-notification`, `windows-sys` (mutex/event, AUMID), and the `winresource` build dependency (embeds the icon).
- **Assets/scripts**: `assets/iqraa.ico`, `assets/iqraa.png`, `build.rs`, `scripts/dev-register.ps1`, `scripts/dev-unregister.ps1`.
- **System**: the dev script writes `HKCU\Software\Classes\AppUserModelId\Iqraa.Reader`, and only when run by the user. The app itself writes no registry keys.
- **Non-goals**: installer, autostart at login, start hidden, per-feed notification opt-in, toast click opening a specific article, click-to-open after the app has exited (needs a COM activator), reducing tokio threads.
