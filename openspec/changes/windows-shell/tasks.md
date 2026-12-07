# Tasks

## 1. Setup and assets

- [x] 1.1 Add Windows-only dependencies `tray-icon`, `tauri-winrt-notification`, `windows-sys` (features for threading/mutex/events, `Win32_UI_Shell`, `Win32_UI_WindowsAndMessaging`, `Win32_Foundation`) and build dependency `winresource`; verify `cargo build` succeeds
- [x] 1.2 Create `assets/iqraa.svg` and `scripts/make-icons.ps1` (ImageMagick) generating `assets/iqraa.png`, `assets/iqraa.ico` and `assets/iqraa-32.rgba`; run it and commit the outputs; verify the files exist and `iqraa-32.rgba` is exactly 4096 bytes
- [x] 1.3 Add `build.rs` embedding `assets/iqraa.ico` via `winresource` on Windows; set the window icon from `iqraa-32.rgba`; verify the built exe shows the icon in Explorer and the window/taskbar show it at runtime

## 2. Shell plumbing

- [x] 2.1 Create the `shell` module with the `ShellEvent` channel (`sender()`, `events()` stream taken once) and non-Windows stubs; subscribe in `App::subscription` mapping `ShowWindow` → `Message::ShowWindow`, `FetchAll`/`Quit` → `Message::Run(..)`; verify with a unit test that events sent before and after subscribing are received in order
- [x] 2.2 Add `notifications.enabled` to config parsing and `default_template()`; verify with tests: default true, `false` parses, `"no"` reports a problem and keeps true, and the template tests still pass

## 3. Window lifecycle

- [x] 3.1 Implement `Message::ShowWindow` (focus + unminimize existing window, or open a new one with icon and reset scroll), focus tracking via window events, and close-to-tray on Windows (clear `window`/`focused`/overlay, keep filter and list; exit on other platforms); verify manually: close → process keeps running and fetches on schedule (debug log); reopen from tray shows the same filter
- [x] 3.2 Measure working set and GPU memory of the release build with the window open, then 30 s after closing to the tray; record both in design.md; verify numbers are written down

## 4. Tray

- [x] 4.1 Implement `shell/tray.rs`: create the tray icon in `App::new` with RGBA icon, menu (Open Iqraa, Fetch all now, Quit), left-click → `ShowWindow`, menu → events; keep the handle in `App`; verify manually each action incl. Quit removing the icon
- [x] 4.2 Add `articles::unread_count`, `unread_total` in `ListData`, local ±1 updates on `ReadSaved Ok`, and `format_tooltip`; update the tray tooltip on change; verify with unit tests (`unread_count`, `format_tooltip(0)` = "Iqraa", `format_tooltip(42)` = "Iqraa — 42 unread") and manually by hovering after a fetch and after toggling read

## 5. Notifications

- [x] 5.1 Add `title` to `FeedToFetch` (`feeds::due`/`all`), cycle ids on `FeedsDue`/`FeedFetched`, and `App.cycles` accounting (pending count after dedup, per-feed new counts, finish at 0); verify with unit tests of the cycle bookkeeping including overlapping cycles and a cycle where every fetch is deduplicated
- [x] 5.2 Implement `notify::summary` (title singular/plural, body sorted by count desc then title, max 3 + "+N more", `None` when 0); verify with unit tests for the spec examples ("7 new articles" / "HN 4, Rust Blog 3", five feeds → "+2 more", "1 new article")
- [x] 5.3 Implement `shell/toast.rs` (AUMID `Iqraa.Reader`, title/body, `on_activated` → `ShowWindow`, log on error) and the show rule (enabled and not (window open and focused)); verify manually: toast appears with window closed, not while focused, not when disabled in config; clicking it opens the window
- [x] 5.4 Call `SetCurrentProcessExplicitAppUserModelID("Iqraa.Reader")` in `main`; add `scripts/dev-register.ps1` and `scripts/dev-unregister.ps1` (HKCU `AppUserModelId\Iqraa.Reader`, DisplayName, IconUri); verify the user runs register → toast shows "Iqraa" with icon; unregister removes only that key

## 6. Single instance

- [x] 6.1 Implement `shell/instance.rs` (named mutex + auto-reset event, `AllowSetForegroundWindow`, OpenEvent retry, watcher thread → `ShowWindow`) and call it first in `main`; verify manually: second launch while in tray opens the window and exits; while open brings it to front; no second tray icon; start after quit works

## 7. Verification

- [x] 7.1 End-to-end check against all delta specs (tray actions, tooltip, close/reopen with filter, Ctrl+Q, toast rules, single instance, `notifications.enabled = false`); verify each scenario in `specs/`
- [x] 7.2 `cargo clippy --all-targets -- -D warnings` and `cargo test` pass; verify both exit cleanly
