# Design

## Context

Today `App` (in `src/app.rs`) calls `iced::exit()` on `WindowClosed`, runs fetches per `FeedsDue` batch with `in_flight` dedup, and has no notion of focus or cycles. `iced::daemon` was chosen in core-app (design D1) precisely so the process can live without windows. Measurements (core-app design, task 6.2): about 207 MB working set and about 120 MB GPU memory with the window open, close to 0 % CPU idle. See proposal.md for scope; specs for behavior.

## Goals / Non-Goals

**Goals:**
- No window means no renderer memory. The tray, fetching and toasts work without any window.
- OS integration code isolated in one `shell` module behind `cfg(windows)`, talking to the app only through messages.
- Toast logic (cycles, summary text, suppression) is plain Rust that can be unit tested without Windows APIs.

**Non-Goals:**
- Installer, autostart, COM toast activator (click after exit), per-article toast actions.
- Linux/macOS tray (other platforms keep exit-on-close).

## Decisions

### D1. One shell event channel into iced
```rust
pub enum ShellEvent { ShowWindow, FetchAll, Quit }
static CHANNEL: OnceLock<(UnboundedSender<ShellEvent>, Mutex<Option<UnboundedReceiver<ShellEvent>>>)>;
pub fn sender() -> UnboundedSender<ShellEvent>;
pub fn events() -> impl Stream<Item = ShellEvent>; // takes the receiver once
```
The tray click/menu handlers, the toast `on_activated` callback and the single-instance watcher thread all just `send`. The app subscribes with `Subscription::run(shell::events)`, which iced keeps alive with a stable identity. `FetchAll`/`Quit` map to `Message::Run(Command::FeedsFetchAll / AppQuit)`, so the tray goes through the command registry (core design intent). `ShowWindow` maps to `Message::ShowWindow`.
- *Alternative*: polling `TrayIconEvent::receiver()` in a timer. Rejected: adds latency or wakeups; the handler + channel wakes iced only when something happens.

### D2. Window lifecycle
- `App.window: Option<window::Id>` plus `App.focused: bool` (from `window::events()` `Focused` / `Unfocused`).
- `ShowWindow`: if `Some(id)`, run `window::minimize(id, false)` then `window::gain_focus(id)`. Otherwise `window::open(settings)` (same size, with icon) and reset `scroll_y` to 0.
- `WindowClosed(id)` on Windows: `window = None`, `focused = false`, drop the overlay (views belong to the window). Keep `filter`, `selected` and the article list. On other platforms: `iced::exit()` as before.
- Fetch scheduling, cycles and tooltip updates do not depend on `window`; `view` is only called for open windows.
- Startup still opens the window (start-hidden is a non-goal).
- Whether closing the last window frees wgpu memory is verified by measurement (task). If the device stays alive, the fallback is documented in Risks.

### D3. Tray icon (`shell/tray.rs`, `tray-icon` 0.28)
- Created in `App::new` (boot runs on the main thread inside the winit loop, which pumps the Win32 messages the tray needs). The `TrayIcon` handle is stored in `App` (dropping it removes the icon; iced daemon state needs no `Send`).
- Menu (`tray_icon::menu`): `Open Iqraa`, `Fetch all now`, separator, `Quit`, with fixed `MenuId`s. `with_menu_on_left_click(false)`; a left-button `Click` with `button_state == Up` sends `ShowWindow`.
- Icon: `Icon::from_rgba` from an embedded 32×32 RGBA file (`include_bytes!("../assets/iqraa-32.rgba")`). The same bytes give the window icon (`iced::window::icon::from_rgba`), so no image decoder is needed.
- Tooltip: `set_tooltip(format_tooltip(unread))` whenever the unread total changes (D4).

### D4. Unread total
- New query `articles::unread_count(conn) -> i64`. `ListData` gains `unread_total` (one extra `COUNT` on each list load, which happens after fetches with new articles, subscribe and remove).
- Read toggles adjust `unread_total` locally by ±1 when the write succeeds (`ReadSaved Ok`), so no reload is needed.
- `format_tooltip(0) = "Iqraa"`, otherwise `"Iqraa — {n} unread"`. Unit tested.

### D5. Fetch cycles for toasts
- `FeedToFetch` gains `title: String` (`COALESCE(title, url)` in `feeds::due` / `feeds::all`).
- `Message::FeedsDue { cycle: CycleId, result }` and `Message::FeedFetched { cycle, report }`. Each `Tick` / `FetchAll` allocates a new `CycleId`.
- `App.cycles: HashMap<CycleId, Cycle>` where `Cycle { pending: usize, new: Vec<(String, usize)> }`. Created on `FeedsDue` with `pending =` the number of fetches actually started (after `in_flight` dedup). If that is 0, no cycle is stored. Each `FeedFetched` decrements `pending` and records `Ok(n > 0)`. At 0 the cycle is removed and `notify::summary(&cycle.new)` decides the toast.
- `notify::summary(new: &[(String, usize)]) -> Option<(String, String)>`: the title is the total with singular/plural, the body is sorted by count desc then title, at most 3 names, then "+N more". Returns `None` when the total is 0. Unit tested against the spec examples.
- Show only if `config.notifications_enabled && !(window.is_some() && focused)`.

### D6. Toasts (`shell/toast.rs`, `tauri-winrt-notification` 0.8)
`Toast::new(AUMID).title(t).text1(body).on_activated(|_| { sender().send(ShowWindow) }).show()`. `show()` is a short synchronous COM call, made inline from `update`. An error is logged as a warning, never shown to the user. `AUMID = "Iqraa.Reader"`.

### D7. App identity
- `main` calls `SetCurrentProcessExplicitAppUserModelID("Iqraa.Reader")` (`windows-sys`, `Win32_UI_Shell`) before creating any window or tray.
- `scripts/dev-register.ps1`: creates `HKCU:\Software\Classes\AppUserModelId\Iqraa.Reader` with `DisplayName = "Iqraa"` and `IconUri =` the absolute path of `assets\iqraa.png`, and prints what it wrote. `scripts/dev-unregister.ps1`: removes that key only (`-ErrorAction SilentlyContinue` if absent). Neither needs admin rights.

### D8. Single instance (`shell/instance.rs`, `windows-sys`)
In `main`, **before** config/DB:
1. `CreateMutexW(null, FALSE, "Local\\Iqraa.Reader.Instance")`. If `GetLastError() == ERROR_ALREADY_EXISTS`, this is a second instance:
   - `AllowSetForegroundWindow(ASFW_ANY)` (the new process has foreground rights because the user just launched it; this passes them on so the running instance may raise its window),
   - `OpenEventW(EVENT_MODIFY_STATE, FALSE, "Local\\Iqraa.Reader.Show")`, retrying up to about 1 s (the first instance may still be starting), then `SetEvent`, and exit with code 0.
2. Otherwise this is the primary instance: create the auto-reset event, keep both handles for the whole process, and spawn a watcher thread that loops on `WaitForSingleObject(event, INFINITE)` and sends `ShowWindow`.
- `Local\` scopes it to the user session. The OS releases the mutex on crash, so "start after crash" works.
- *Alternative*: a local socket (`interprocess`) for cross-platform support. Rejected for now: Windows is the only platform with tray behavior, and named kernel objects need no extra crate beyond `windows-sys`.

### D9. Icon assets
- `scripts/make-icons.ps1` (ImageMagick `magick`) renders the Iqraa icon (rounded square, accent color, white glyph) from `assets/iqraa.svg` into `assets/iqraa.png` (256), `assets/iqraa.ico` (16/24/32/48/64/256) and `assets/iqraa-32.rgba` (raw RGBA). The generated files are committed, so builds don't need ImageMagick.
- `build.rs`: on Windows targets, `winresource::WindowsResource::new().set_icon("assets/iqraa.ico").compile()` embeds the exe icon (Explorer, taskbar, Alt+Tab).

### D10. Platform gating
`mod shell` has `#[cfg(windows)]` implementations and no-op stubs otherwise (`tray::create() -> Option<Tray>` returns `None`, `toast::show` does nothing, `instance::claim()` always returns primary). `app.rs` holds no `cfg` except the close-behavior branch (`shell::CLOSE_TO_TRAY: bool`).

### D11. Config
`notifications.enabled` (bool, default true), parsed like other settings. A non-boolean value is a problem that keeps the default. Added to `default_template()` (the template tests keep it in sync).

## Risks / Trade-offs

- [Closing the last window may not free the wgpu device in iced 0.14] → Measure working set and GPU memory before and after close-to-tray (task). If memory stays high, record it and plan a follow-up (e.g. the `tiny-skia` renderer) instead of blocking this change.
- [Windows foreground lock prevents `gain_focus` from raising the window when triggered by single-instance/toast] → `AllowSetForegroundWindow(ASFW_ANY)` in the second instance. A toast click grants foreground rights to the activated app. Worst case Windows flashes the taskbar button instead.
- [Toasts silently missing when the AUMID is not registered (dev builds)] → `dev-register.ps1`, a warning log on `show()` errors, and the README note in the script header.
- [Tray/menu callbacks run on the main thread inside the winit loop] → Handlers only send on an unbounded channel; there is no blocking work there.
- [A second launch during the first instance's startup] → OpenEvent retry loop; if it still fails, the second instance exits silently (the first one is clearly starting).

## Measurements (task 3.2)

Release build, Windows 11, 20 logical cores, after the startup fetch (2026-12-07). The window was closed with `WM_CLOSE`, and it was reopened through a second launch (single-instance handover).

| State | Working set | Private | GPU dedicated | GPU shared | Threads |
|---|---|---|---|---|---|
| Window open | 246.2 MB | 265.2 MB | 43.8 MB | 77.4 MB | 55 |
| 30 s after close to tray | 132.7 MB | 83.8 MB | 1.7 MB | 3.9 MB | 33 |
| Reopened | 264.1 MB | 283.9 MB | 46.2 MB | 75.4 MB | 55 |

Closing the window releases the wgpu renderer: GPU memory drops by about 115 MB and private bytes by about 180 MB. The Risk above did not materialize. The remaining working set in the tray is mostly shared DLL pages (counted as working set until Windows trims them), not private memory. Reopening restores the open-window footprint.

## Migration Plan

No data changes. Behavior change: closing the window no longer exits. Quit with Ctrl+Q or the tray. Developers run `scripts/dev-register.ps1` once to see toasts attributed to Iqraa.

## Open Questions

- The exact icon artwork can be refined later without changing anything else (assets are regenerated by script).
