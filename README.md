<p align="center">
  <img src="assets/iqraa.png" width="96" alt="Iqraa icon">
</p>

<h1 align="center">Iqraa</h1>

<p align="center">A fast, keyboard-driven RSS reader for Windows.</p>

![Iqraa main window](docs/screenshots/main.png)

Iqraa keeps your feeds in one quiet list, newest first. Everything is a command, every command has a key, and the mouse is optional. It's written in Rust with [iced](https://iced.rs) and stores everything locally in SQLite.

## Features

- **One list for all feeds:** articles from every subscription, newest first, with unread markers and relative ages. Open in the browser with Enter; toggle read with `r`.
- **Keyboard first:** vim-style navigation (`j`/`k`, `g`/`G`), a fuzzy command palette (`Ctrl+P`), and key bindings you can change in the config file.
- **Search:** press `/` and type. The list narrows to matching articles from your whole history: words in any order, matched against title, author and feed, ignoring case and accents.
- **Feed filter:** jump to one feed with `f`, back to all feeds with `F`.
- **Background fetching:** feeds refresh on a schedule (every 30 minutes by default), with conditional requests and a Windows notification when new articles arrive.
- **OPML import and export:** review feeds before importing (folders, duplicates, unreachable feeds), and pick what to export.
- **Status bar:** unread and article counts, your position in the list, fetch progress or last update, and failing feeds with their errors.
- **Lives in the tray:** closing the window keeps Iqraa running in the system tray. Launching it again brings up the running instance.
- **Themes:** all built-in iced themes, switched live from the palette.
- **Fast with large lists:** only visible rows are drawn, and search uses an SQLite full-text index.

## Screenshots

| Search | Command palette |
|---|---|
| ![Search](docs/screenshots/search.png) | ![Command palette](docs/screenshots/palette.png) |

| Go to feed | Light theme |
|---|---|
| ![Feed picker](docs/screenshots/feed-picker.png) | ![Light theme](docs/screenshots/light.png) |

| OPML import |
|---|
| ![OPML import review](docs/screenshots/opml-import.png) |

## Keys

| Key | Command |
|---|---|
| `j` / `Down` | Next article |
| `k` / `Up` | Previous article |
| `g` / `Home` | First article |
| `G` / `End` | Last article |
| `Enter` | Open article in browser (marks it read) |
| `r` | Toggle read |
| `/` | Search articles (`Esc` clears) |
| `f` | Go to feed |
| `F` | Show all feeds |
| `a` | Add feed |
| `Delete` | Remove feed |
| `F5` | Fetch all feeds now |
| `Ctrl+P` | Command palette |
| `Ctrl+Q` | Quit |

Every command, including the ones without a key (OPML import/export, theme switching, opening the config file), is available from the command palette.

## Configuration

Settings live in `%APPDATA%\iqraa\config.toml`. Run **Open config file** from the command palette to create and open it. The generated file lists every setting commented out with its default:

```toml
[fetch]
interval_minutes = 30   # 5-1440
max_concurrent = 4      # 1-16

[ui]
theme = "Dark"          # any built-in iced theme, e.g. "Catppuccin Mocha"
status_bar = true

[notifications]
enabled = true

[keys]
"ctrl+shift+f" = "feed.go-to"   # chord = command id
"F" = ""                        # "" removes a default binding
```

Changes apply after a restart; the theme can also be switched live. Problems in the file are reported in the app, and the defaults are used for the affected settings.

Articles and subscriptions are stored in `%LOCALAPPDATA%\iqraa\`.

## Building

Requires a recent stable Rust toolchain (edition 2024).

```sh
cargo run             # debug build
cargo build --release # optimized binary in target/release/iqraa.exe
cargo test
```

Iqraa targets Windows. The tray icon, toasts and single-instance handling are Windows-only.

For notifications from development builds to show the Iqraa name and icon, register the app ID once for your user (no admin rights needed):

```powershell
scripts/dev-register.ps1     # undo with scripts/dev-unregister.ps1
```

## Development

Features are planned and specified with [OpenSpec](https://github.com/Fission-AI/OpenSpec). The current behavior is described in `openspec/specs/`, and finished changes with their proposals and designs are in `openspec/changes/archive/`.
