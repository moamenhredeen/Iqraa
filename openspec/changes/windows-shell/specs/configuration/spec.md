# Spec Delta

## MODIFIED Requirements

### Requirement: Config file location and format
The application SHALL read its configuration from `config.toml` in the user's roaming config directory (`%APPDATA%\iqraa\config.toml` on Windows). The file is optional. Supported settings:

| key | type | default | allowed |
|---|---|---|---|
| `fetch.interval_minutes` | integer | 30 | 5 – 1440 |
| `fetch.max_concurrent` | integer | 4 | 1 – 16 |
| `ui.theme` | string | `"dark"` | `"dark"`, `"light"` |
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

#### Scenario: Notifications off
- **WHEN** the config sets `notifications.enabled = false`
- **THEN** no new-article toasts are shown

#### Scenario: Wrong type for notifications
- **WHEN** the config sets `notifications.enabled = "no"`
- **THEN** notifications stay enabled and the startup notice reports that `notifications.enabled` must be `true` or `false`
