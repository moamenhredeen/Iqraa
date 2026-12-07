//! Generic fuzzy picker: a text input over a filtered, highlighted list.
//! Used by the command palette and the feed picker.

use iced::widget::{button, column, container, row, scrollable, space, text, text_input};
use iced::{Element, Fill, Theme};
use nucleo_matcher::pattern::{CaseMatching, Normalization, Pattern};
use nucleo_matcher::{Matcher, Utf32Str};

use crate::app::Message;

pub const INPUT_ID: &str = "picker-input";
pub const LIST_ID: &str = "picker-list";
pub const ROW_HEIGHT: f32 = 32.0;
const VISIBLE_ROWS: usize = 12;

#[derive(Debug, Clone)]
pub struct PickerItem<T> {
    pub label: String,
    /// Right-aligned extra text (key binding, unread count).
    pub detail: String,
    pub value: T,
}

#[derive(Debug)]
pub struct Picker<T> {
    query: String,
    items: Vec<PickerItem<T>>,
    /// Indices into `items`, best match first.
    matches: Vec<usize>,
    highlighted: usize,
}

#[derive(Debug, Clone)]
pub enum PickerMsg {
    Query(String),
    Move(isize),
    Submit,
    Pick(usize),
}

impl<T> Picker<T> {
    pub fn new(items: Vec<PickerItem<T>>) -> Self {
        let matches = (0..items.len()).collect();
        Self { query: String::new(), items, matches, highlighted: 0 }
    }

    pub fn query(&self) -> &str {
        &self.query
    }

    /// Re-filters: fuzzy match on labels, best first, original order for ties.
    pub fn set_query(&mut self, query: String) {
        self.query = query;
        self.highlighted = 0;
        if self.query.trim().is_empty() {
            self.matches = (0..self.items.len()).collect();
            return;
        }
        let pattern = Pattern::parse(&self.query, CaseMatching::Ignore, Normalization::Smart);
        let mut matcher = Matcher::new(nucleo_matcher::Config::DEFAULT);
        let mut buf = Vec::new();
        let mut scored: Vec<(usize, u32)> = self
            .items
            .iter()
            .enumerate()
            .filter_map(|(i, item)| {
                pattern.score(Utf32Str::new(&item.label, &mut buf), &mut matcher).map(|s| (i, s))
            })
            .collect();
        scored.sort_by_key(|&(_, score)| std::cmp::Reverse(score)); // stable: ties keep order
        self.matches = scored.into_iter().map(|(i, _)| i).collect();
    }

    /// Moves the highlight, clamped to the list.
    pub fn move_highlight(&mut self, delta: isize) {
        if self.matches.is_empty() {
            return;
        }
        self.highlighted = self.highlighted.saturating_add_signed(delta).min(self.matches.len() - 1);
    }

    #[cfg(test)]
    pub fn highlighted(&self) -> usize {
        self.highlighted
    }

    /// The value at match position `pos` (as shown on screen).
    pub fn at(&self, pos: usize) -> Option<&T> {
        self.matches.get(pos).map(|&i| &self.items[i].value)
    }

    pub fn selected(&self) -> Option<&T> {
        self.at(self.highlighted)
    }

    fn visible(&self) -> impl Iterator<Item = &PickerItem<T>> {
        self.matches.iter().map(|&i| &self.items[i])
    }

    /// Scroll offset that keeps the highlighted row in view.
    pub fn scroll_offset(&self) -> f32 {
        let bottom = (self.highlighted + 1) as f32 * ROW_HEIGHT;
        (bottom - VISIBLE_ROWS as f32 * ROW_HEIGHT).max(0.0)
    }
}

pub fn view<'a, T>(
    picker: &'a Picker<T>,
    placeholder: &'a str,
    empty_text: &'a str,
    on_msg: impl Fn(PickerMsg) -> Message + Copy + 'a,
) -> Element<'a, Message> {
    let input = text_input(placeholder, picker.query())
        .id(INPUT_ID)
        .padding(8)
        .on_input(move |q| on_msg(PickerMsg::Query(q)))
        .on_submit(on_msg(PickerMsg::Submit));

    let body: Element<'a, Message> = if picker.matches.is_empty() {
        container(text(empty_text).style(text::secondary)).padding([8, 4]).into()
    } else {
        let rows = picker.visible().enumerate().map(|(pos, item)| {
            let highlighted = pos == picker.highlighted;
            let line = row![
                text(item.label.as_str()).wrapping(text::Wrapping::None),
                space().width(Fill),
                text(item.detail.as_str()).size(13).style(text::secondary),
            ]
            .spacing(12)
            .align_y(iced::Center);
            button(line)
                .width(Fill)
                .height(ROW_HEIGHT)
                .padding([4, 8])
                .style(move |theme: &Theme, status| {
                    if highlighted { button::primary(theme, status) } else { button::text(theme, status) }
                })
                .on_press(on_msg(PickerMsg::Pick(pos)))
                .into()
        });
        scrollable(column(rows))
            .id(LIST_ID)
            .height(Fill)
            .into()
    };

    // Fixed height from the total number of entries (not the filtered ones), so
    // the card does not shrink or move while typing.
    let rows = picker.items.len().clamp(1, VISIBLE_ROWS);
    let list = container(body).height(rows as f32 * ROW_HEIGHT);
    column![input, list].spacing(8).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picker(labels: &[&str]) -> Picker<usize> {
        Picker::new(
            labels
                .iter()
                .enumerate()
                .map(|(i, l)| PickerItem { label: l.to_string(), detail: String::new(), value: i })
                .collect(),
        )
    }

    fn shown(p: &Picker<usize>) -> Vec<&str> {
        p.visible().map(|i| i.label.as_str()).collect()
    }

    const TITLES: &[&str] = &[
        "Open article in browser",
        "Toggle read",
        "Next article",
        "Go to feed",
        "Add feed",
        "Remove feed",
        "Fetch all feeds now",
    ];

    #[test]
    fn fuzzy_match() {
        let mut p = picker(TITLES);
        p.set_query("opbr".into());
        assert_eq!(shown(&p), vec!["Open article in browser"]);
    }

    #[test]
    fn best_match_first() {
        let mut p = picker(TITLES);
        p.set_query("add".into());
        assert_eq!(shown(&p)[0], "Add feed");
    }

    #[test]
    fn no_match_and_reset() {
        let mut p = picker(TITLES);
        p.set_query("zzzz".into());
        assert!(shown(&p).is_empty());
        assert_eq!(p.selected(), None);
        p.set_query(String::new());
        assert_eq!(shown(&p), TITLES);
    }

    #[test]
    fn highlight_clamps_and_selects() {
        let mut p = picker(&["a", "b", "c"]);
        p.move_highlight(1);
        p.move_highlight(1);
        assert_eq!(p.selected(), Some(&2));
        p.move_highlight(5);
        assert_eq!(p.selected(), Some(&2));
        p.move_highlight(-10);
        assert_eq!(p.selected(), Some(&0));
    }

    #[test]
    fn query_resets_highlight() {
        let mut p = picker(&["alpha", "beta", "gamma"]);
        p.move_highlight(2);
        p.set_query("a".into());
        assert_eq!(p.highlighted(), 0);
    }
}
