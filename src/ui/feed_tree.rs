//! Selectable folder/feed tree used by the OPML import review and export
//! dialogs: tri-state folder checkboxes, per-feed status, keyboard cursor.

use iced::widget::{button, column, container, mouse_area, row, scrollable, space, text, tooltip};
use iced::{Border, Color, Element, Fill, Length, Theme};

use super::style;
use crate::app::Message;

#[derive(Debug, Clone, PartialEq)]
pub enum FeedStatus {
    /// Export rows: no status shown.
    Plain,
    Checking,
    Ok,
    Unreachable(String),
    NotAFeed,
    Invalid,
    AlreadySubscribed,
}

impl FeedStatus {
    pub fn selectable(&self) -> bool {
        !matches!(self, Self::Invalid | Self::AlreadySubscribed)
    }

    fn failed(&self) -> bool {
        matches!(self, Self::Unreachable(_) | Self::NotAFeed)
    }
}

#[derive(Debug, Clone)]
pub struct TreeFeed<K> {
    pub key: K,
    pub title: String,
    pub url: String,
    pub status: FeedStatus,
    pub selected: bool,
}

impl<K> TreeFeed<K> {
    /// A feed, selected by default when its status allows it.
    pub fn new(key: K, title: String, url: String, status: FeedStatus) -> Self {
        let selected = status.selectable() && !status.failed();
        Self { key, title, url, status, selected }
    }
}

#[derive(Debug)]
struct Group<K> {
    /// None: feeds without folder (listed first, without a header row).
    folder: Option<String>,
    feeds: Vec<TreeFeed<K>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Check {
    All,
    None,
    Partial,
}

/// A visible row: a folder header or a feed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Row {
    Folder(usize),
    Feed(usize, usize),
}

#[derive(Debug)]
pub struct FeedTree<K> {
    groups: Vec<Group<K>>,
    cursor: usize,
}

#[derive(Debug, Clone)]
pub enum TreeMsg {
    Move(isize),
    ToggleCursor,
    Toggle(Row),
    Confirm,
    Cancel,
}

impl<K: Clone + PartialEq> FeedTree<K> {
    /// Builds the tree from `(folder, feed)` pairs. Folders keep first-seen
    /// order; feeds without folder come first.
    pub fn new(items: impl IntoIterator<Item = (Option<String>, TreeFeed<K>)>) -> Self {
        let mut groups: Vec<Group<K>> = vec![Group { folder: None, feeds: Vec::new() }];
        for (folder, feed) in items {
            match groups.iter_mut().find(|g| g.folder == folder) {
                Some(g) => g.feeds.push(feed),
                None => groups.push(Group { folder, feeds: vec![feed] }),
            }
        }
        if groups[0].feeds.is_empty() {
            groups.remove(0);
        }
        Self { groups, cursor: 0 }
    }

    pub fn rows(&self) -> Vec<Row> {
        let mut rows = Vec::new();
        for (g, group) in self.groups.iter().enumerate() {
            if group.folder.is_some() {
                rows.push(Row::Folder(g));
            }
            rows.extend((0..group.feeds.len()).map(|f| Row::Feed(g, f)));
        }
        rows
    }

    pub fn folder_check(&self, g: usize) -> Check {
        let selectable: Vec<_> = self.groups[g].feeds.iter().filter(|f| f.status.selectable()).collect();
        let selected = selectable.iter().filter(|f| f.selected).count();
        match selected {
            0 => Check::None,
            n if n == selectable.len() => Check::All,
            _ => Check::Partial,
        }
    }

    pub fn toggle(&mut self, row: Row) {
        match row {
            Row::Feed(g, f) => {
                let feed = &mut self.groups[g].feeds[f];
                if feed.status.selectable() {
                    feed.selected = !feed.selected;
                }
            }
            Row::Folder(g) => {
                let select = self.folder_check(g) != Check::All;
                for feed in self.groups[g].feeds.iter_mut().filter(|f| f.status.selectable()) {
                    feed.selected = select;
                }
            }
        }
    }

    #[cfg(test)]
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    pub fn move_cursor(&mut self, delta: isize) {
        let last = self.rows().len().saturating_sub(1);
        self.cursor = self.cursor.saturating_add_signed(delta).min(last);
    }

    pub fn toggle_cursor(&mut self) {
        if let Some(row) = self.rows().get(self.cursor).copied() {
            self.toggle(row);
        }
    }

    pub fn selected_count(&self) -> usize {
        self.feeds().filter(|f| f.selected).count()
    }

    pub fn selectable_count(&self) -> usize {
        self.feeds().filter(|f| f.status.selectable()).count()
    }

    pub fn selected_keys(&self) -> Vec<K> {
        self.feeds().filter(|f| f.selected).map(|f| f.key.clone()).collect()
    }

    /// Updates a feed's status; a failed check deselects it (it stays selectable).
    pub fn set_status(&mut self, key: &K, status: FeedStatus) {
        if let Some(feed) = self.groups.iter_mut().flat_map(|g| g.feeds.iter_mut()).find(|f| &f.key == key) {
            if status.failed() {
                feed.selected = false;
            }
            feed.status = status;
        }
    }

    fn feeds(&self) -> impl Iterator<Item = &TreeFeed<K>> {
        self.groups.iter().flat_map(|g| g.feeds.iter())
    }

    /// Scroll offset keeping the cursor row visible in a list of `visible` rows.
    pub fn scroll_offset(&self, visible: usize) -> f32 {
        let bottom = (self.cursor + 1) as f32 * ROW_HEIGHT;
        (bottom - visible as f32 * ROW_HEIGHT).max(0.0)
    }
}

pub const LIST_ID: &str = "feed-tree";
pub const ROW_HEIGHT: f32 = 28.0;
const INDENT: f32 = 24.0;
const BOX: f32 = 14.0;

/// Tri-state checkbox drawn as a small rounded square.
fn check_box<'a>(check: Check, enabled: bool) -> Element<'a, Message> {
    let glyph = match check {
        Check::All => "\u{2713}",
        Check::Partial => "\u{2013}",
        Check::None => "",
    };
    container(text(glyph).size(10).line_height(1.0).center())
        .width(BOX)
        .height(BOX)
        .center_x(BOX)
        .center_y(BOX)
        .style(move |theme: &Theme| {
            let p = theme.extended_palette();
            let filled = check != Check::None;
            let alpha = if enabled { 1.0 } else { 0.35 };
            container::Style {
                background: filled.then(|| Color { a: alpha, ..p.primary.base.color }.into()),
                text_color: Some(p.primary.base.text),
                border: Border {
                    radius: 3.0.into(),
                    width: if filled { 0.0 } else { 1.0 },
                    color: style::text_alpha(theme, 0.45 * alpha),
                },
                ..container::Style::default()
            }
        })
        .into()
}

fn status_badge<'a>(status: &'a FeedStatus) -> Element<'a, Message> {
    let danger = |label: &'a str| {
        text(label).size(12).style(|t: &Theme| text::Style { color: Some(t.extended_palette().danger.base.color) })
    };
    let muted = |label: &'a str| text(label).size(12).style(|t: &Theme| text::Style { color: Some(style::text_alpha(t, 0.5)) });
    match status {
        FeedStatus::Plain => space().into(),
        FeedStatus::Checking => muted("checking\u{2026}").into(),
        FeedStatus::Ok => muted("\u{2713}").into(),
        FeedStatus::Invalid => danger("invalid").into(),
        FeedStatus::NotAFeed => danger("not a feed").into(),
        FeedStatus::AlreadySubscribed => muted("already subscribed").into(),
        FeedStatus::Unreachable(reason) => tooltip(
            danger("unreachable"),
            container(text(reason.as_str()).size(12)).padding([4, 8]).max_width(360).style(container::rounded_box),
            tooltip::Position::Left,
        )
        .into(),
    }
}

pub struct TreeView<'a, K> {
    pub tree: &'a FeedTree<K>,
    pub title: &'a str,
    /// e.g. "Import" → "Import 8 feeds".
    pub verb: &'a str,
    pub list_height: f32,
    pub on_msg: fn(TreeMsg) -> Message,
}

pub fn view<K: Clone + PartialEq>(v: TreeView<'_, K>) -> Element<'_, Message> {
    let tree = v.tree;
    let on_msg = v.on_msg;
    let rows = tree.rows();
    let items = rows.iter().enumerate().map(|(i, &row)| {
        let highlighted = i == tree.cursor;
        let line: Element<'_, Message> = match row {
            Row::Folder(g) => {
                let group = &tree.groups[g];
                let any_selectable = group.feeds.iter().any(|f| f.status.selectable());
                row![
                    check_box(tree.folder_check(g), any_selectable),
                    text(group.folder.as_deref().unwrap_or_default()).size(14),
                    text(format!("{}", group.feeds.len())).size(12).style(|t: &Theme| text::Style {
                        color: Some(style::text_alpha(t, 0.5))
                    }),
                ]
                .spacing(8)
                .align_y(iced::Center)
                .into()
            }
            Row::Feed(g, f) => {
                let feed = &tree.groups[g].feeds[f];
                let enabled = feed.status.selectable();
                let check = if feed.selected { Check::All } else { Check::None };
                let indent = if tree.groups[g].folder.is_some() { INDENT } else { 0.0 };
                let title_alpha = if enabled { 1.0 } else { 0.45 };
                row![
                    space().width(indent),
                    check_box(check, enabled),
                    container(text(feed.title.as_str()).size(14).wrapping(text::Wrapping::None).style(move |t: &Theme| {
                        text::Style { color: Some(style::text_alpha(t, title_alpha)) }
                    }))
                    .max_width(260)
                    .clip(true),
                    container(text(feed.url.as_str()).size(12).wrapping(text::Wrapping::None).style(|t: &Theme| {
                        text::Style { color: Some(style::text_alpha(t, 0.45)) }
                    }))
                    .width(Fill)
                    .clip(true),
                    status_badge(&feed.status),
                ]
                .spacing(8)
                .align_y(iced::Center)
                .into()
            }
        };
        let cell = container(line)
            .height(ROW_HEIGHT)
            .width(Fill)
            .padding([0, 10])
            .align_y(iced::Center)
            .style(move |theme: &Theme| container::Style {
                background: highlighted.then(|| theme.extended_palette().background.weak.color.into()),
                border: Border { radius: 6.0.into(), ..Border::default() },
                ..container::Style::default()
            });
        mouse_area(cell).on_press(on_msg(TreeMsg::Toggle(row))).into()
    });

    let list_height = (rows.len() as f32 * ROW_HEIGHT).min(v.list_height).max(ROW_HEIGHT);
    let list = scrollable(column(items).padding([0, 4]))
        .id(LIST_ID)
        .height(Length::Fixed(list_height))
        .direction(scrollable::Direction::Vertical(style::thin_scrollbar()))
        .style(style::scrollbar);

    let selected = tree.selected_count();
    let header = row![
        text(v.title).size(18),
        space().width(Fill),
        text(format!("{selected} of {} selected", tree.selectable_count())).size(12).style(|t: &Theme| {
            text::Style { color: Some(style::text_alpha(t, 0.55)) }
        }),
    ]
    .align_y(iced::Center);
    let noun = if selected == 1 { "feed" } else { "feeds" };
    let footer = row![
        text("Space toggles \u{00B7} Enter confirms \u{00B7} Esc cancels").size(12).style(|t: &Theme| text::Style {
            color: Some(style::text_alpha(t, 0.45))
        }),
        space().width(Fill),
        button("Cancel").style(button::secondary).on_press(on_msg(TreeMsg::Cancel)),
        button(text(format!("{} {selected} {noun}", v.verb)))
            .on_press_maybe((selected > 0).then(|| on_msg(TreeMsg::Confirm))),
    ]
    .spacing(8)
    .align_y(iced::Center);

    super::overlay::wide_card(column![header, list, footer].spacing(12))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(key: usize, status: FeedStatus) -> TreeFeed<usize> {
        TreeFeed::new(key, format!("Feed {key}"), format!("https://{key}.example/"), status)
    }

    fn tree() -> FeedTree<usize> {
        FeedTree::new([
            (Some("Rust".into()), f(0, FeedStatus::Checking)),
            (None, f(1, FeedStatus::Checking)),
            (Some("Rust".into()), f(2, FeedStatus::Checking)),
            (Some("Rust".into()), f(3, FeedStatus::AlreadySubscribed)),
            (Some("News".into()), f(4, FeedStatus::Invalid)),
        ])
    }

    #[test]
    fn layout_and_defaults() {
        let t = tree();
        // top-level feed first (no header), then folders in first-seen order
        assert_eq!(
            t.rows(),
            vec![Row::Feed(0, 0), Row::Folder(1), Row::Feed(1, 0), Row::Feed(1, 1), Row::Feed(1, 2), Row::Folder(2), Row::Feed(2, 0)]
        );
        assert_eq!(t.selected_keys(), vec![1, 0, 2]);
        assert_eq!(t.selectable_count(), 3);
        assert_eq!(t.folder_check(1), Check::All);
        assert_eq!(t.folder_check(2), Check::None); // only an invalid feed
    }

    #[test]
    fn folder_tri_state_and_toggle() {
        let mut t = tree();
        t.toggle(Row::Feed(1, 0));
        assert_eq!(t.folder_check(1), Check::Partial);
        t.toggle(Row::Folder(1)); // partial -> select all
        assert_eq!(t.folder_check(1), Check::All);
        t.toggle(Row::Folder(1)); // all -> none
        assert_eq!(t.folder_check(1), Check::None);
        assert_eq!(t.selected_count(), 1);
    }

    #[test]
    fn non_selectable_rows_ignore_toggles() {
        let mut t = tree();
        t.toggle(Row::Feed(1, 2)); // already subscribed
        t.toggle(Row::Feed(2, 0)); // invalid
        t.toggle(Row::Folder(2));
        assert_eq!(t.selected_keys(), vec![1, 0, 2]);
    }

    #[test]
    fn failed_check_deselects_but_stays_selectable() {
        let mut t = tree();
        t.set_status(&0, FeedStatus::Unreachable("timed out".into()));
        assert_eq!(t.selected_keys(), vec![1, 2]);
        t.toggle(Row::Feed(1, 0));
        assert_eq!(t.selected_keys(), vec![1, 0, 2]);
        t.set_status(&2, FeedStatus::Ok);
        assert!(t.selected_keys().contains(&2));
    }

    #[test]
    fn cursor_moves_clamped_and_toggles() {
        let mut t = tree();
        t.move_cursor(-3);
        assert_eq!(t.cursor(), 0);
        t.move_cursor(100);
        assert_eq!(t.cursor(), 6);
        t.move_cursor(-5); // Row::Folder(1)
        t.toggle_cursor();
        assert_eq!(t.folder_check(1), Check::None);
    }
}
