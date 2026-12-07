# themes Specification

## Purpose

Lets the user pick the color theme from a list of built-in themes, preview it live, and keep the choice across restarts.

## Requirements

### Requirement: Theme picker
The `ui.switch-theme` command SHALL open a picker listing all built-in themes by name (e.g. "Dark", "Light", "Catppuccin Mocha", "Tokyo Night", "Nord"), with the current theme highlighted first. Moving the highlight SHALL preview the highlighted theme immediately on the whole window.

#### Scenario: Open theme picker
- **WHEN** the user runs "Switch theme" from the command palette
- **THEN** a picker lists the built-in themes with the current one highlighted

#### Scenario: Live preview
- **WHEN** the user moves the highlight to "Nord"
- **THEN** the window is shown in the Nord theme while the picker stays open

### Requirement: Apply or cancel a theme
Choosing a theme (Enter or click) SHALL apply it and save it as `ui.theme` in the config file, keeping all other content of the file (comments, other settings). If no config file exists, it SHALL be created from the commented default template first. Closing the picker without choosing (Escape or click outside) SHALL restore the theme that was active before the picker opened.

#### Scenario: Choose and persist
- **WHEN** the user chooses "Tokyo Night" and later restarts Iqraa
- **THEN** Iqraa starts with the Tokyo Night theme
- **AND** the config file contains `theme = "Tokyo Night"` under `[ui]`, with its other content unchanged

#### Scenario: Cancel restores
- **WHEN** the user previews "Light" and presses Escape
- **THEN** the previous theme is shown again and the config file is unchanged

#### Scenario: Config file cannot be updated
- **WHEN** the config file contains invalid TOML and the user chooses a theme
- **THEN** the theme is applied for this session, the file is left unchanged, and a notice explains that the theme could not be saved
