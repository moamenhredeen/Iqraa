//! Generic fuzzy picker: a text input over a filtered, highlighted list.
//! Used by the command palette and the feed picker.

use iced::widget::text::Span;
use iced::widget::{button, column, container, rich_text, row, rule, scrollable, space, span, text, text_input};
use iced::{Border, Color, Element, Fill, Font, Theme};
use nucleo_matcher::pattern::{CaseMatching, Normalization, Pattern};
use nucleo_matcher::{Matcher, Utf32Str};

use crate::app::Message;

pub const INPUT_ID: &str = "picker-input";
pub const LIST_ID: &str = "picker-list";
pub const ROW_HEIGHT: f32 = 30.0;
const VISIBLE_ROWS: usize = 12;
const LIST_PADDING: f32 = 6.0;

#[derive(Debug, Clone)]
pub struct PickerItem<T> {
    pub label: String,
    /// Key bindings, shown as chips on the right (command palette).
    pub keys: Vec<String>,
    /// Muted text on the right (e.g. unread count).
    pub detail: String,
    pub value: T,
}

#[derive(Debug)]
pub struct Picker<T> {
    query: String,
    items: Vec<PickerItem<T>>,
    /// `(index into items, matched char positions in the label)`, best match first.
    matches: Vec<(usize, Vec<u32>)>,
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
        let matches = (0..items.len()).map(|i| (i, Vec::new())).collect();
        Self { query: String::new(), items, matches, highlighted: 0 }
    }

    pub fn query(&self) -> &str {
        &self.query
    }

    /// Re-filters: fuzzy match on labels, best first, original order for ties.
    /// Keeps the matched character positions for highlighting.
    pub fn set_query(&mut self, query: String) {
        self.query = query;
        self.highlighted = 0;
        if self.query.trim().is_empty() {
            self.matches = (0..self.items.len()).map(|i| (i, Vec::new())).collect();
            return;
        }
        let pattern = Pattern::parse(&self.query, CaseMatching::Ignore, Normalization::Smart);
        let mut matcher = Matcher::new(nucleo_matcher::Config::DEFAULT);
        let mut buf = Vec::new();
        let mut scored: Vec<(usize, u32, Vec<u32>)> = self
            .items
            .iter()
            .enumerate()
            .filter_map(|(i, item)| {
                let mut indices = Vec::new();
                let score = pattern.indices(Utf32Str::new(&item.label, &mut buf), &mut matcher, &mut indices)?;
                indices.sort_unstable();
                indices.dedup();
                Some((i, score, indices))
            })
            .collect();
        scored.sort_by_key(|&(_, score, _)| std::cmp::Reverse(score)); // stable: ties keep order
        self.matches = scored.into_iter().map(|(i, _, indices)| (i, indices)).collect();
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
        self.matches.get(pos).map(|(i, _)| &self.items[*i].value)
    }

    pub fn selected(&self) -> Option<&T> {
        self.at(self.highlighted)
    }

    /// Visible items with their matched character positions.
    fn visible(&self) -> impl Iterator<Item = (&PickerItem<T>, &[u32])> {
        self.matches.iter().map(|(i, indices)| (&self.items[*i], indices.as_slice()))
    }

    /// Scroll offset that keeps the highlighted row in view.
    pub fn scroll_offset(&self) -> f32 {
        let bottom = (self.highlighted + 1) as f32 * ROW_HEIGHT;
        (bottom - VISIBLE_ROWS as f32 * ROW_HEIGHT).max(0.0)
    }
}

fn muted(theme: &Theme) -> Color {
    Color { a: 0.55, ..theme.extended_palette().background.base.text }
}

fn border_color(theme: &Theme) -> Color {
    theme.extended_palette().background.strong.color
}

/// Splits `label` into plain and matched runs; matched runs use the accent color.
fn highlighted_label<'a>(label: &'a str, matched: &[u32], accent: Color) -> Vec<Span<'a, (), Font>> {
    if matched.is_empty() {
        return vec![span(label)];
    }
    let mut spans = Vec::new();
    let mut run_start = 0;
    let mut run_matched = false;
    for (ci, (bi, _)) in label.char_indices().enumerate() {
        let is_match = matched.binary_search(&(ci as u32)).is_ok();
        if ci == 0 {
            run_matched = is_match;
        } else if is_match != run_matched {
            spans.push((run_start, bi, run_matched));
            run_start = bi;
            run_matched = is_match;
        }
    }
    spans.push((run_start, label.len(), run_matched));
    spans
        .into_iter()
        .map(|(a, b, m)| {
            let s = span(&label[a..b]);
            if m { s.color(accent) } else { s }
        })
        .collect()
}

/// A key binding chip, e.g. `Ctrl+P`.
fn key_chip(key: &str) -> Element<'_, Message> {
    container(text(key).size(11).style(|t: &Theme| text::Style { color: Some(muted(t)) }))
        .padding([1, 6])
        .style(|theme: &Theme| {
            container::Style::default()
                .background(theme.extended_palette().background.weak.color)
                .border(Border { radius: 4.0.into(), ..Border::default() })
        })
        .into()
}

pub fn view<'a, T>(
    picker: &'a Picker<T>,
    placeholder: &'a str,
    empty_text: &'a str,
    accent: Color,
    on_msg: impl Fn(PickerMsg) -> Message + Copy + 'a,
) -> Element<'a, Message> {
    // Borderless input, separated from the results by a thin divider.
    let input = text_input(placeholder, picker.query())
        .id(INPUT_ID)
        .size(15)
        .padding([12, 14])
        .on_input(move |q| on_msg(PickerMsg::Query(q)))
        .on_submit(on_msg(PickerMsg::Submit))
        .style(|theme: &Theme, _status| {
            let p = theme.extended_palette();
            text_input::Style {
                background: Color::TRANSPARENT.into(),
                border: Border::default(),
                icon: muted(theme),
                placeholder: muted(theme),
                value: p.background.base.text,
                selection: p.primary.weak.color,
            }
        });
    let divider = rule::horizontal(1).style(|theme: &Theme| rule::Style {
        color: border_color(theme),
        radius: 0.0.into(),
        fill_mode: rule::FillMode::Full,
        snap: true,
    });

    let body: Element<'a, Message> = if picker.matches.is_empty() {
        container(text(empty_text).size(13).style(|t: &Theme| text::Style { color: Some(muted(t)) }))
            .height(ROW_HEIGHT + 2.0 * LIST_PADDING)
            .align_y(iced::Center)
            .padding([0.0, LIST_PADDING + 10.0])
            .into()
    } else {
        let rows = picker.visible().enumerate().map(|(pos, (item, matched))| {
            let highlighted = pos == picker.highlighted;
            let label = rich_text(highlighted_label(&item.label, matched, accent))
                .size(14)
                .wrapping(text::Wrapping::None);
            // Fill the row height so content is vertically centered (a Shrink
            // row would sit at the top of the button, leaving extra space below).
            let mut line = row![label, space().width(Fill)].spacing(6).height(Fill).align_y(iced::Center);
            for key in &item.keys {
                line = line.push(key_chip(key));
            }
            if !item.detail.is_empty() {
                line = line.push(text(item.detail.as_str()).size(12).style(|t: &Theme| text::Style {
                    color: Some(muted(t)),
                }));
            }
            button(line)
                .width(Fill)
                .height(ROW_HEIGHT)
                .padding([0, 10])
                .style(move |theme: &Theme, status| {
                    let p = theme.extended_palette();
                    let background = match (highlighted, status) {
                        (true, _) => Some(p.background.weak.color.into()),
                        (false, button::Status::Hovered | button::Status::Pressed) => {
                            Some(Color { a: 0.5, ..p.background.weak.color }.into())
                        }
                        _ => None,
                    };
                    button::Style {
                        background,
                        text_color: p.background.base.text,
                        border: Border { radius: 6.0.into(), ..Border::default() },
                        ..button::Style::default()
                    }
                })
                .on_press(on_msg(PickerMsg::Pick(pos)))
                .into()
        });
        // Thin overlay scrollbar (hidden until hover/scroll) in the 6 px padding
        // gap at the right, so it never covers row content.
        scrollable(column(rows).padding(LIST_PADDING))
            .id(LIST_ID)
            .height(Fill)
            .direction(scrollable::Direction::Vertical(super::style::thin_scrollbar()))
            .style(super::style::scrollbar)
            .into()
    };

    // Fixed height from the total number of entries (not the filtered ones), so
    // the card does not change size while typing.
    let rows = picker.items.len().clamp(1, VISIBLE_ROWS);
    let list = container(body).height(rows as f32 * ROW_HEIGHT + 2.0 * LIST_PADDING);
    column![input, divider, list].into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picker(labels: &[&str]) -> Picker<usize> {
        Picker::new(
            labels
                .iter()
                .enumerate()
                .map(|(i, l)| PickerItem { label: l.to_string(), keys: Vec::new(), detail: String::new(), value: i })
                .collect(),
        )
    }

    fn shown(p: &Picker<usize>) -> Vec<&str> {
        p.visible().map(|(i, _)| i.label.as_str()).collect()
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

    #[test]
    fn match_indices_are_kept_for_highlighting() {
        let mut p = picker(TITLES);
        p.set_query("opbr".into());
        let (item, matched) = p.visible().next().unwrap();
        assert_eq!(item.label, "Open article in browser");
        // o, p (from "Open"), b, r (from "browser")
        let picked: String = matched.iter().map(|&i| item.label.chars().nth(i as usize).unwrap()).collect();
        assert_eq!(picked.to_lowercase(), "opbr");
        p.set_query(String::new());
        assert!(p.visible().all(|(_, m)| m.is_empty()));
    }

    #[test]
    fn label_spans_split_matched_runs() {
        let accent = Color::from_rgb(1.0, 0.0, 0.0);
        let spans = highlighted_label("Add feed", &[0, 1, 2], accent);
        let texts: Vec<_> = spans.iter().map(|s| s.text.as_ref().to_owned()).collect();
        assert_eq!(texts, vec!["Add", " feed"]);
        assert_eq!(spans[0].color, Some(accent));
        assert_eq!(spans[1].color, None);
        assert_eq!(highlighted_label("x", &[], accent).len(), 1);
    }
}
