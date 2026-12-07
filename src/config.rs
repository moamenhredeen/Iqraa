//! User configuration from `%APPDATA%\iqraa\config.toml`.
//!
//! Parsing is lenient: a syntax error yields all defaults, and each invalid or
//! unknown setting falls back to its default on its own. Every problem is
//! collected and shown to the user at startup. The file is read once; changes
//! apply after a restart.

use std::path::PathBuf;
use std::time::Duration;

use toml::{Table, Value};

use crate::keymap;

pub const DEFAULT_INTERVAL_MINUTES: i64 = 30;
pub const INTERVAL_RANGE: std::ops::RangeInclusive<i64> = 5..=1440;
pub const DEFAULT_MAX_CONCURRENT: i64 = 4;
pub const CONCURRENT_RANGE: std::ops::RangeInclusive<i64> = 1..=16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeChoice {
    Dark,
    Light,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub fetch_interval: Duration,
    pub max_concurrent: usize,
    pub theme: ThemeChoice,
    /// Show a toast when a fetch cycle finds new articles.
    pub notifications: bool,
    /// `[keys]` entries (chord, command id) as written; validated by the keymap.
    pub keys: Vec<(String, String)>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            fetch_interval: Duration::from_secs(DEFAULT_INTERVAL_MINUTES as u64 * 60),
            max_concurrent: DEFAULT_MAX_CONCURRENT as usize,
            theme: ThemeChoice::Dark,
            notifications: true,
            keys: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ConfigProblem {
    pub key: String,
    pub message: String,
}

fn problem(key: impl Into<String>, message: impl Into<String>) -> ConfigProblem {
    ConfigProblem { key: key.into(), message: message.into() }
}

/// `%APPDATA%\iqraa\config.toml` on Windows (platform equivalent elsewhere).
pub fn path() -> Option<PathBuf> {
    directories::BaseDirs::new().map(|d| d.config_dir().join("iqraa").join("config.toml"))
}

/// Reads and parses the config file. A missing file is not a problem.
pub fn load() -> (Config, Vec<ConfigProblem>) {
    let Some(path) = path() else {
        return (Config::default(), Vec::new());
    };
    match std::fs::read_to_string(&path) {
        Ok(text) => parse(&text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => (Config::default(), Vec::new()),
        Err(e) => (Config::default(), vec![problem("config.toml", format!("cannot read file: {e}"))]),
    }
}

/// Parses config text, falling back to defaults per setting.
pub fn parse(text: &str) -> (Config, Vec<ConfigProblem>) {
    let mut config = Config::default();
    let mut problems = Vec::new();

    let table = match text.parse::<Table>() {
        Ok(t) => t,
        Err(e) => {
            problems.push(problem("config.toml", e.to_string().trim_end()));
            return (config, problems);
        }
    };

    for (section, value) in &table {
        match section.as_str() {
            "fetch" => with_table(section, value, &mut problems, |key, value, problems| match key {
                "interval_minutes" => {
                    if let Some(m) = int_in_range("fetch.interval_minutes", value, INTERVAL_RANGE, problems) {
                        config.fetch_interval = Duration::from_secs(m as u64 * 60);
                    }
                }
                "max_concurrent" => {
                    if let Some(n) = int_in_range("fetch.max_concurrent", value, CONCURRENT_RANGE, problems) {
                        config.max_concurrent = n as usize;
                    }
                }
                other => problems.push(problem(format!("fetch.{other}"), "unknown setting")),
            }),
            "ui" => with_table(section, value, &mut problems, |key, value, problems| match key {
                "theme" => match value.as_str() {
                    Some("dark") => config.theme = ThemeChoice::Dark,
                    Some("light") => config.theme = ThemeChoice::Light,
                    _ => problems.push(problem("ui.theme", "must be \"dark\" or \"light\"")),
                },
                other => problems.push(problem(format!("ui.{other}"), "unknown setting")),
            }),
            "notifications" => with_table(section, value, &mut problems, |key, value, problems| match key {
                "enabled" => match value.as_bool() {
                    Some(b) => config.notifications = b,
                    None => problems.push(problem("notifications.enabled", "must be true or false")),
                },
                other => problems.push(problem(format!("notifications.{other}"), "unknown setting")),
            }),
            "keys" => with_table(section, value, &mut problems, |chord, value, problems| match value.as_str() {
                Some(id) => config.keys.push((chord.to_owned(), id.to_owned())),
                None => problems.push(problem(
                    format!("keys.\"{chord}\""),
                    "must be a command id string (or \"\" to unbind)",
                )),
            }),
            other => problems.push(problem(other, "unknown setting")),
        }
    }

    (config, problems)
}

fn with_table(
    section: &str,
    value: &Value,
    problems: &mut Vec<ConfigProblem>,
    mut each: impl FnMut(&str, &Value, &mut Vec<ConfigProblem>),
) {
    match value.as_table() {
        Some(table) => {
            for (key, value) in table {
                each(key, value, problems);
            }
        }
        None => problems.push(problem(section, "must be a table, e.g. [section]")),
    }
}

fn int_in_range(
    key: &str,
    value: &Value,
    range: std::ops::RangeInclusive<i64>,
    problems: &mut Vec<ConfigProblem>,
) -> Option<i64> {
    match value.as_integer() {
        Some(n) if range.contains(&n) => Some(n),
        _ => {
            problems.push(problem(
                key,
                format!("must be a whole number between {} and {}", range.start(), range.end()),
            ));
            None
        }
    }
}

/// A config file with every setting present, commented out, at its default.
/// Lines starting with `##` are explanations; lines starting with `# ` are
/// settings that can be uncommented.
pub fn default_template() -> String {
    let mut s = String::from(
        "## Iqraa configuration.\n\
         ## Every setting is optional and shown commented out with its default.\n\
         ## Remove the leading \"# \" to change a setting. Changes apply after a restart.\n\
         \n\
         # [fetch]\n",
    );
    s.push_str(&format!(
        "## Minutes between fetches of each feed ({}-{}).\n# interval_minutes = {DEFAULT_INTERVAL_MINUTES}\n",
        INTERVAL_RANGE.start(),
        INTERVAL_RANGE.end()
    ));
    s.push_str(&format!(
        "## Feeds fetched at the same time ({}-{}).\n# max_concurrent = {DEFAULT_MAX_CONCURRENT}\n\n",
        CONCURRENT_RANGE.start(),
        CONCURRENT_RANGE.end()
    ));
    s.push_str("# [ui]\n## \"dark\" or \"light\".\n# theme = \"dark\"\n\n");
    s.push_str("# [notifications]\n## Show a toast when a fetch finds new articles.\n# enabled = true\n\n");
    s.push_str(
        "# [keys]\n\
         ## Key chord = command id. Entries replace the default for that key;\n\
         ## \"\" unbinds it. Modifiers: ctrl, alt, shift (e.g. \"ctrl+shift+f\").\n\
         ## Named keys: enter, escape, space, tab, backspace, delete, insert, home,\n\
         ## end, pageup, pagedown, up, down, left, right, f1-f12.\n\
         ## Default bindings:\n",
    );
    for (chord, command) in keymap::DEFAULT_BINDINGS {
        s.push_str(&format!("# \"{chord}\" = \"{}\"\n", command.info().id));
    }
    s.push_str("## Commands without a default key:\n");
    for info in crate::commands::COMMANDS {
        if !keymap::DEFAULT_BINDINGS.iter().any(|(_, c)| *c == info.command) {
            s.push_str(&format!("## \"\" = \"{}\"  ({})\n", info.id, info.title));
        }
    }
    s
}

/// Opens the config file in the default application, creating it from the
/// commented template first if it does not exist.
pub fn open_in_editor() -> Result<PathBuf, String> {
    let path = path().ok_or("no config directory")?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    match std::fs::OpenOptions::new().write(true).create_new(true).open(&path) {
        Ok(mut file) => {
            use std::io::Write;
            file.write_all(default_template().as_bytes()).map_err(|e| e.to_string())?;
        }
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(e) => return Err(e.to_string()),
    }
    open::that_detached(&path).map_err(|e| e.to_string())?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_file_is_defaults() {
        assert_eq!(parse(""), (Config::default(), vec![]));
    }

    #[test]
    fn partial_config_keeps_other_defaults() {
        let (c, p) = parse("[fetch]\ninterval_minutes = 60\n");
        assert!(p.is_empty());
        assert_eq!(c.fetch_interval, Duration::from_secs(3600));
        assert_eq!(c.max_concurrent, 4);
        assert_eq!(c.theme, ThemeChoice::Dark);
    }

    #[test]
    fn full_config() {
        let (c, p) = parse(
            "[fetch]\ninterval_minutes = 15\nmax_concurrent = 2\n[ui]\ntheme = \"light\"\n[keys]\n\"o\" = \"article.open\"\n",
        );
        assert!(p.is_empty(), "{p:?}");
        assert_eq!(c.max_concurrent, 2);
        assert_eq!(c.theme, ThemeChoice::Light);
        assert_eq!(c.keys, vec![("o".into(), "article.open".into())]);
    }

    #[test]
    fn syntax_error_gives_defaults_and_line() {
        let (c, p) = parse("[fetch]\ninterval_minutes = = 3\n");
        assert_eq!(c, Config::default());
        assert_eq!(p.len(), 1);
        assert_eq!(p[0].key, "config.toml");
        assert!(p[0].message.contains("line 2"), "{}", p[0].message);
    }

    #[test]
    fn out_of_range_falls_back_per_setting() {
        let (c, p) = parse("[fetch]\nmax_concurrent = 0\ninterval_minutes = 60\n");
        assert_eq!(c.max_concurrent, 4);
        assert_eq!(c.fetch_interval, Duration::from_secs(3600));
        assert_eq!(p, vec![problem("fetch.max_concurrent", "must be a whole number between 1 and 16")]);
    }

    #[test]
    fn wrong_types_and_unknown_keys_are_reported() {
        let (c, p) = parse(
            "colour = 1\n[fetch]\ninterval_minutes = \"soon\"\n[ui]\ntheme = \"pink\"\nfont = \"Comic Sans\"\n[keys]\n\"x\" = 3\n",
        );
        assert_eq!(c, Config::default());
        let keys: Vec<_> = p.iter().map(|p| p.key.as_str()).collect();
        // tables iterate in key order
        assert_eq!(keys, vec!["colour", "fetch.interval_minutes", "keys.\"x\"", "ui.font", "ui.theme"]);
    }

    #[test]
    fn notifications_setting() {
        assert!(parse("").0.notifications);
        let (c, p) = parse("[notifications]\nenabled = false\n");
        assert!(!c.notifications);
        assert!(p.is_empty());
        let (c, p) = parse("[notifications]\nenabled = \"no\"\n");
        assert!(c.notifications);
        assert_eq!(p, vec![problem("notifications.enabled", "must be true or false")]);
    }

    #[test]
    fn section_must_be_table() {
        let (_, p) = parse("fetch = 3\n");
        assert_eq!(p[0].key, "fetch");
    }

    #[test]
    fn template_as_written_is_defaults() {
        assert_eq!(parse(&default_template()), (Config::default(), vec![]));
    }

    #[test]
    fn template_uncommented_is_defaults() {
        let uncommented: String = default_template()
            .lines()
            .map(|l| l.strip_prefix("# ").unwrap_or(l))
            .collect::<Vec<_>>()
            .join("\n");
        let (c, p) = parse(&uncommented);
        assert!(p.is_empty(), "{p:?}");
        assert_eq!(Config { keys: Vec::new(), ..c.clone() }, Config::default());
        // The uncommented key table reproduces exactly the default keymap.
        let (from_template, kp) = keymap::Keymap::build(&c.keys);
        assert!(kp.is_empty(), "{kp:?}");
        assert!(from_template.same_bindings(&keymap::Keymap::build(&[]).0));
    }
}
