# Spec Delta

## MODIFIED Requirements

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
