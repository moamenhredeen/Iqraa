//! Key chords and the key → command map.

use std::collections::HashMap;

use iced::keyboard::{Key, Modifiers, key::Named};

use crate::commands::Command;
use crate::config::ConfigProblem;

pub const DEFAULT_BINDINGS: &[(&str, Command)] = &[
    ("j", Command::ArticleNext),
    ("down", Command::ArticleNext),
    ("k", Command::ArticlePrev),
    ("up", Command::ArticlePrev),
    ("g", Command::ArticleFirst),
    ("home", Command::ArticleFirst),
    ("G", Command::ArticleLast),
    ("end", Command::ArticleLast),
    ("enter", Command::ArticleOpen),
    ("r", Command::ArticleToggleRead),
    ("a", Command::FeedAdd),
    ("delete", Command::FeedRemove),
    ("f", Command::FeedGoTo),
    ("F", Command::ViewAllFeeds),
    ("/", Command::SearchStart),
    ("f5", Command::FeedsFetchAll),
    ("ctrl+p", Command::PaletteOpen),
    ("ctrl+q", Command::AppQuit),
];

const NAMED: &[(&str, Named, &str)] = &[
    ("enter", Named::Enter, "Enter"),
    ("escape", Named::Escape, "Esc"),
    ("space", Named::Space, "Space"),
    ("tab", Named::Tab, "Tab"),
    ("backspace", Named::Backspace, "Backspace"),
    ("delete", Named::Delete, "Delete"),
    ("insert", Named::Insert, "Insert"),
    ("home", Named::Home, "Home"),
    ("end", Named::End, "End"),
    ("pageup", Named::PageUp, "PageUp"),
    ("pagedown", Named::PageDown, "PageDown"),
    ("up", Named::ArrowUp, "Up"),
    ("down", Named::ArrowDown, "Down"),
    ("left", Named::ArrowLeft, "Left"),
    ("right", Named::ArrowRight, "Right"),
    ("f1", Named::F1, "F1"),
    ("f2", Named::F2, "F2"),
    ("f3", Named::F3, "F3"),
    ("f4", Named::F4, "F4"),
    ("f5", Named::F5, "F5"),
    ("f6", Named::F6, "F6"),
    ("f7", Named::F7, "F7"),
    ("f8", Named::F8, "F8"),
    ("f9", Named::F9, "F9"),
    ("f10", Named::F10, "F10"),
    ("f11", Named::F11, "F11"),
    ("f12", Named::F12, "F12"),
];

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ChordKey {
    Char(String),
    Named(Named),
}

/// A key plus modifiers. Plain characters carry no `shift` flag: they match the
/// character the key produces (`G` is Shift+g). Characters with Ctrl/Alt are
/// stored lowercase (case-insensitive) with an explicit `shift` flag.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Chord {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub key: ChordKey,
}

/// Parses `ctrl+shift+f`, `G`, `F5`, `pagedown`, `+`, `ctrl++` ...
pub fn parse_chord(text: &str) -> Result<Chord, String> {
    let text = text.trim();
    let (mods, key) = if text == "+" {
        ("", "+")
    } else if let Some(prefix) = text.strip_suffix("++") {
        (prefix, "+")
    } else {
        match text.rsplit_once('+') {
            Some((m, k)) => (m, k),
            None => ("", text),
        }
    };
    if key.is_empty() {
        return Err("missing key after \"+\"".into());
    }

    let (mut ctrl, mut alt, mut shift) = (false, false, false);
    for m in mods.split('+').filter(|m| !m.is_empty()) {
        match m.to_ascii_lowercase().as_str() {
            "ctrl" | "control" => ctrl = true,
            "alt" => alt = true,
            "shift" => shift = true,
            other => return Err(format!("unknown modifier \"{other}\"")),
        }
    }

    let mut chars = key.chars();
    let (first, rest) = (chars.next(), chars.next());
    let key = match (first, rest) {
        (Some(c), None) => {
            if ctrl || alt {
                // Letter case is ignored with Ctrl/Alt ("Ctrl+P" = ctrl+p); Shift must be explicit.
                ChordKey::Char(c.to_lowercase().collect())
            } else if shift {
                if !c.is_alphabetic() {
                    return Err(format!("write the character Shift produces instead of \"shift+{c}\""));
                }
                shift = false;
                ChordKey::Char(c.to_uppercase().collect())
            } else {
                ChordKey::Char(c.to_string())
            }
        }
        _ => {
            let lower = key.to_ascii_lowercase();
            let named = NAMED
                .iter()
                .find(|(name, ..)| *name == lower)
                .map(|(_, n, _)| *n)
                .ok_or_else(|| format!("unknown key \"{key}\""))?;
            ChordKey::Named(named)
        }
    };
    Ok(Chord { ctrl, alt, shift, key })
}

/// The chord for a key press. `key` is the logical key without Shift applied,
/// `modified_key` has every modifier but Ctrl applied.
pub fn chord_from_event(key: &Key, modified_key: &Key, mods: Modifiers) -> Option<Chord> {
    let (ctrl, alt) = (mods.control(), mods.alt());
    match key.as_ref() {
        Key::Named(Named::Shift | Named::Control | Named::Alt | Named::Super | Named::Meta) => None,
        Key::Named(n) => Some(Chord { ctrl, alt, shift: mods.shift(), key: ChordKey::Named(n) }),
        Key::Character(c) if ctrl || alt => {
            Some(Chord { ctrl, alt, shift: mods.shift(), key: ChordKey::Char(c.to_lowercase()) })
        }
        Key::Character(_) => match modified_key.as_ref() {
            Key::Character(m) => Some(Chord { ctrl, alt, shift: false, key: ChordKey::Char(m.to_owned()) }),
            _ => None,
        },
        Key::Unidentified => None,
    }
}

impl Chord {
    /// Canonical display: `Ctrl+P`, `j`, `G`, `Enter`, `Shift+F5`.
    pub fn display(&self) -> String {
        let mut s = String::new();
        if self.ctrl {
            s.push_str("Ctrl+");
        }
        if self.alt {
            s.push_str("Alt+");
        }
        if self.shift {
            s.push_str("Shift+");
        }
        match &self.key {
            ChordKey::Char(c) if self.ctrl || self.alt => s.push_str(&c.to_uppercase()),
            ChordKey::Char(c) => s.push_str(c),
            ChordKey::Named(n) => {
                s.push_str(NAMED.iter().find(|(_, m, _)| m == n).map_or("?", |(.., label)| label))
            }
        }
        s
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Keymap {
    map: HashMap<Chord, Command>,
    /// Display order per command: user bindings first (file order), then defaults.
    order: Vec<Chord>,
}

impl Keymap {
    /// Defaults overlaid with user entries `(chord, command id)`; `""` unbinds.
    pub fn build(user: &[(String, String)]) -> (Self, Vec<ConfigProblem>) {
        let mut problems = Vec::new();
        let mut map = HashMap::new();
        let mut defaults = Vec::new();
        for (chord, command) in DEFAULT_BINDINGS {
            let chord = parse_chord(chord).expect("default chords are valid");
            map.insert(chord.clone(), *command);
            defaults.push(chord);
        }

        let mut user_order = Vec::new();
        for (text, id) in user {
            let key = format!("keys.\"{text}\"");
            let chord = match parse_chord(text) {
                Ok(c) => c,
                Err(e) => {
                    problems.push(ConfigProblem { key, message: e });
                    continue;
                }
            };
            if id.is_empty() {
                map.remove(&chord);
                continue;
            }
            match Command::from_id(id) {
                Some(command) => {
                    map.insert(chord.clone(), command);
                    user_order.push(chord);
                }
                None => problems.push(ConfigProblem { key, message: format!("unknown command \"{id}\"") }),
            }
        }

        let mut order = user_order;
        let defaults: Vec<_> = defaults.into_iter().filter(|c| !order.contains(c)).collect();
        order.extend(defaults);
        (Self { map, order }, problems)
    }

    /// Same chord-to-command map (display order ignored).
    #[cfg(test)]
    pub fn same_bindings(&self, other: &Self) -> bool {
        self.map == other.map
    }

    pub fn lookup(&self, chord: &Chord) -> Option<Command> {
        self.map.get(chord).copied()
    }

    /// Display strings of all chords bound to `command`, e.g. `["j", "Down"]`.
    pub fn chords_for(&self, command: Command) -> Vec<String> {
        self.order.iter().filter(|c| self.map.get(*c) == Some(&command)).map(Chord::display).collect()
    }

    /// All chords bound to `command`, e.g. `"j / Down"`.
    pub fn display_for(&self, command: Command) -> String {
        self.chords_for(command).join(" / ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(entries: &[(&str, &str)]) -> Vec<(String, String)> {
        entries.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
    }

    fn press(text: &str, modified: &str, mods: Modifiers) -> Option<Chord> {
        chord_from_event(&Key::Character(text.into()), &Key::Character(modified.into()), mods)
    }

    #[test]
    fn parses_chords() {
        assert_eq!(parse_chord("j").unwrap().key, ChordKey::Char("j".into()));
        assert_eq!(parse_chord("G"), parse_chord("shift+g"));
        assert_eq!(parse_chord("Ctrl+P"), parse_chord("ctrl+p"));
        let c = parse_chord("ctrl+shift+F").unwrap();
        assert!(c.ctrl && c.shift);
        assert_eq!(c.key, ChordKey::Char("f".into()));
        assert_eq!(parse_chord("PageDown").unwrap().key, ChordKey::Named(Named::PageDown));
        assert_eq!(parse_chord("F12").unwrap().key, ChordKey::Named(Named::F12));
        assert_eq!(parse_chord("ctrl++").unwrap().key, ChordKey::Char("+".into()));
        assert!(parse_chord("ctrl+").is_err());
        assert!(parse_chord("hyper+x").is_err());
        assert!(parse_chord("banana").is_err());
        assert!(parse_chord("shift+1").is_err());
    }

    #[test]
    fn defaults_without_config() {
        let (km, p) = Keymap::build(&[]);
        assert!(p.is_empty());
        assert_eq!(km.lookup(&parse_chord("j").unwrap()), Some(Command::ArticleNext));
        assert_eq!(km.lookup(&parse_chord("ctrl+p").unwrap()), Some(Command::PaletteOpen));
        assert_eq!(km.display_for(Command::ArticleNext), "j / Down");
        assert_eq!(km.chords_for(Command::ArticleNext), vec!["j".to_string(), "Down".to_string()]);
        assert_eq!(km.display_for(Command::AppOpenConfig), "");
    }

    #[test]
    fn rebind_keeps_default_chord() {
        let (km, p) = Keymap::build(&keys(&[("o", "article.open")]));
        assert!(p.is_empty());
        assert_eq!(km.lookup(&parse_chord("o").unwrap()), Some(Command::ArticleOpen));
        assert_eq!(km.lookup(&parse_chord("enter").unwrap()), Some(Command::ArticleOpen));
        assert_eq!(km.display_for(Command::ArticleOpen), "o / Enter");
    }

    #[test]
    fn override_default_chord() {
        let (km, _) = Keymap::build(&keys(&[("r", "feeds.fetch-all")]));
        assert_eq!(km.lookup(&parse_chord("r").unwrap()), Some(Command::FeedsFetchAll));
        assert_eq!(km.display_for(Command::ArticleToggleRead), "");
    }

    #[test]
    fn unbind() {
        let (km, p) = Keymap::build(&keys(&[("Delete", "")]));
        assert!(p.is_empty());
        assert_eq!(km.lookup(&parse_chord("delete").unwrap()), None);
    }

    #[test]
    fn invalid_entries_are_reported_and_skipped() {
        let (km, p) = Keymap::build(&keys(&[("x", "article.explode"), ("ctrl+", "palette.open")]));
        assert_eq!(km.lookup(&parse_chord("x").unwrap()), None);
        assert_eq!(p.len(), 2);
        assert!(p[0].message.contains("article.explode"));
        assert_eq!(p[1].key, "keys.\"ctrl+\"");
        // defaults intact
        assert_eq!(km.lookup(&parse_chord("ctrl+p").unwrap()), Some(Command::PaletteOpen));
    }

    #[test]
    fn matches_events() {
        let (km, _) = Keymap::build(&keys(&[("ctrl+shift+f", "feed.go-to")]));
        let none = Modifiers::empty();
        // Shift+g produces "G"
        assert_eq!(km.lookup(&press("g", "G", Modifiers::SHIFT).unwrap()), Some(Command::ArticleLast));
        assert_eq!(km.lookup(&press("g", "g", none).unwrap()), Some(Command::ArticleFirst));
        // Ctrl chords use the unshifted key
        assert_eq!(km.lookup(&press("p", "p", Modifiers::CTRL).unwrap()), Some(Command::PaletteOpen));
        assert_eq!(
            km.lookup(&press("f", "F", Modifiers::CTRL | Modifiers::SHIFT).unwrap()),
            Some(Command::FeedGoTo)
        );
        // "/" on a US layout, and as Shift+7 on a German layout
        assert_eq!(km.lookup(&press("/", "/", none).unwrap()), Some(Command::SearchStart));
        assert_eq!(km.lookup(&press("7", "/", Modifiers::SHIFT).unwrap()), Some(Command::SearchStart));
        // Named keys
        let down = chord_from_event(&Key::Named(Named::ArrowDown), &Key::Named(Named::ArrowDown), none).unwrap();
        assert_eq!(km.lookup(&down), Some(Command::ArticleNext));
        // Bare modifier presses are not chords
        assert!(chord_from_event(&Key::Named(Named::Shift), &Key::Named(Named::Shift), Modifiers::SHIFT).is_none());
    }

    #[test]
    fn display() {
        assert_eq!(parse_chord("ctrl+p").unwrap().display(), "Ctrl+P");
        assert_eq!(parse_chord("G").unwrap().display(), "G");
        assert_eq!(parse_chord("shift+f5").unwrap().display(), "Shift+F5");
    }
}
