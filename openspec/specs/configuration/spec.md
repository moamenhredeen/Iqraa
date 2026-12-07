# configuration Specification

## Purpose

Lets users customize Iqraa through a single optional TOML file instead of a settings UI, with safe defaults and visible reporting of mistakes.

## Requirements

### Requirement: Config file location and format
The application SHALL read its configuration from `config.toml` in the user's roaming config directory (`%APPDATA%\iqraa\config.toml` on Windows). The file is optional. Supported settings:

| key | type | default | allowed |
|---|---|---|---|
| `fetch.interval_minutes` | integer | 30 | 5 – 1440 |
| `fetch.max_concurrent` | integer | 4 | 1 – 16 |
| `ui.theme` | string | `"Dark"` | name of a built-in theme, case-insensitive (e.g. `"Dark"`, `"Light"`, `"Catppuccin Mocha"`, `"Tokyo Night"`) |
| `ui.status_bar` | boolean | `true` | `true`, `false` |
| `notifications.enabled` | boolean | `true` | `true`, `false` |
| `keys` | table of chord → command id | see keybindings | see keybindings |

#### Scenario: No config file
- **WHEN** no config file exists
- **THEN** the application starts with all defaults and shows no notice

#### Scenario: Partial config
- **WHEN** the config file only sets `fetch.interval_minutes = 60`
- **THEN** feeds are fetched every 60 minutes and every other setting keeps its default

#### Scenario: Light theme
- **WHEN** the config sets `ui.theme = "light"`
- **THEN** the application uses the light theme

#### Scenario: Named theme
- **WHEN** the config sets `ui.theme = "catppuccin mocha"`
- **THEN** the application uses the Catppuccin Mocha theme

#### Scenario: Unknown theme
- **WHEN** the config sets `ui.theme = "Pink"`
- **THEN** the default theme is used and the startup notice lists the available theme names

#### Scenario: Notifications off
- **WHEN** the config sets `notifications.enabled = false`
- **THEN** no new-article toasts are shown

#### Scenario: Wrong type for notifications
- **WHEN** the config sets `notifications.enabled = "no"`
- **THEN** notifications stay enabled and the startup notice reports that `notifications.enabled` must be `true` or `false`

#### Scenario: Status bar off
- **WHEN** the config sets `ui.status_bar = false`
- **THEN** the main window shows no status bar

#### Scenario: Wrong type for status bar
- **WHEN** the config sets `ui.status_bar = "off"`
- **THEN** the status bar is shown and the startup notice reports that `ui.status_bar` must be `true` or `false`

### Requirement: Config is read at startup
The configuration SHALL be read once at startup. Changes to the file SHALL take effect after the application restarts.

#### Scenario: Edit while running
- **WHEN** the user edits the config file while the application runs
- **THEN** behavior does not change until the application is restarted

### Requirement: Invalid configuration falls back to defaults
If the file is not valid TOML, the application SHALL use all defaults. If an individual setting has the wrong type, is out of range, or is unknown, that setting SHALL use its default (unknown settings are ignored) and all other settings SHALL apply. Every problem SHALL be listed in a notice overlay shown at startup, which the user dismisses with Escape.

#### Scenario: Syntax error
- **WHEN** the config file contains invalid TOML
- **THEN** the application starts with all defaults
- **AND** a notice shows the parse error with its line

#### Scenario: Out-of-range value
- **WHEN** the config sets `fetch.max_concurrent = 0`
- **THEN** at most 4 feeds are fetched at a time
- **AND** the notice reports that `fetch.max_concurrent` must be between 1 and 16

#### Scenario: Unknown setting
- **WHEN** the config contains `ui.font = "Comic Sans"`
- **THEN** the setting is ignored and reported in the notice

#### Scenario: Dismiss notice
- **WHEN** the startup notice is shown and the user presses Escape
- **THEN** the notice closes and the article list is usable

### Requirement: Open config command
`app.open-config` SHALL open the config file in the system's default application for `.toml` files. If the file does not exist, it SHALL first be created with every setting present, commented out, and set to its default, together with the default key bindings and a short explanation.

#### Scenario: First open
- **WHEN** no config file exists and the user runs `app.open-config`
- **THEN** a commented default config file is created and opened
- **AND** because all settings are commented out, behavior after restart is unchanged

#### Scenario: Existing file
- **WHEN** a config file exists and the user runs `app.open-config`
- **THEN** the existing file is opened unchanged
