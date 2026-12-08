//! Application state, messages and update logic.
//!
//! Every user action is a [`Command`] run through [`App::run`]. Keys reach
//! commands through the configurable [`Keymap`]; the command palette lists
//! them all. Overlays (palette, feed picker, Add feed, confirmations, config
//! notice) handle their own keys.

use std::collections::HashSet;
use std::time::Duration;

use iced::keyboard::{self, Key, Modifiers, key::Named};
use iced::widget::{column, operation, stack};
use iced::{Element, Event, Size, Subscription, Task, Theme, event, time, window};

use crate::commands::{COMMANDS, Command};
use crate::config::{self, Config, ConfigProblem};
use crate::db::{Db, articles, feeds};
use crate::fetch::discover::{self, Checked};
use crate::fetch::{self, FetchReport, Fetcher};
use crate::keymap::{self, Keymap};
use crate::model::{self, ArticleId, ArticleRow, FeedId, FeedSummary, FeedToFetch};
use crate::shell::notify::{self, CycleId, Cycles};
use crate::shell::{self, ShellEvent, tray::Tray};
use crate::ui::add_feed::{self, AddFeed, AddFeedMsg, Stage};
use crate::ui::confirm::{self, PendingAction};
use crate::ui::list::{self, ROW_HEIGHT};
use crate::ui::{search_bar, status_bar, title_bar};
use crate::ui::notice::{self, Notice};
use crate::ui::picker::{self, Picker, PickerItem, PickerMsg};
use crate::ui::feed_tree::{self, FeedStatus, FeedTree, TreeFeed, TreeMsg};
use crate::opml;

const INITIAL_SIZE: Size = Size::new(960.0, 640.0);
const MIN_SIZE: Size = Size::new(480.0, 320.0);
const TICK: Duration = Duration::from_secs(60);
/// How long a transient status bar message stays.
const STATUS_MESSAGE_TIME: Duration = Duration::from_secs(4);

#[derive(Debug, Clone)]
pub struct ListData {
    /// The filter and search query this list was loaded for; stale loads are dropped.
    feed: Option<FeedId>,
    query: Option<String>,
    articles: Vec<ArticleRow>,
    feed_count: i64,
    unread_total: i64,
    counts: articles::ViewCounts,
    health: feeds::FetchHealth,
}

#[derive(Debug, Clone)]
pub enum Message {
    WindowOpened(window::Id),
    WindowClosed(window::Id),
    WindowResized(Size),
    WindowFocused(bool),
    MaximizedChanged(bool),
    TitleBarPressed,
    TitleBarMoved(iced::Point),
    TitleBarReleased,
    TitleBarExited,
    ToggleMaximize,
    MinimizeWindow,
    CloseWindow,
    ShowSystemMenu,
    ResizeWindow(window::Direction),
    ShowWindow,
    ListScrolled(f32),
    SearchChanged(String),
    SearchSubmitted,

    ArticlesLoaded(Result<ListData, String>),
    Tick,
    FeedsDue { cycle: CycleId, manual: bool, result: Result<Vec<FeedToFetch>, String> },
    HealthLoaded(Result<feeds::FetchHealth, String>),
    StatusExpired(u64),
    FeedFetched { cycle: CycleId, title: String, report: FetchReport },

    KeyPressed { key: Key, modified_key: Key, modifiers: Modifiers },
    Escape,
    Run(Command),
    Clicked(ArticleId),
    RowHovered(ArticleId),
    RowUnhovered(ArticleId),
    DoubleClicked(ArticleId),
    ReadSaved { id: ArticleId, previous: bool, result: Result<(), String> },

    AddFeed(AddFeedMsg),
    ConfirmAccept,
    FeedRemoved { feed_id: FeedId, result: Result<(), String> },
    CloseOverlay,

    Palette(PickerMsg),
    FeedsListed(Result<Vec<FeedSummary>, String>),
    FeedPicker(PickerMsg),
    ThemePicker(PickerMsg),

    /// `None`: the open dialog was cancelled.
    OpmlLoaded(Result<Option<LoadedOpml>, String>),
    OpmlChecked { session: u64, index: usize, status: FeedStatus },
    ImportTree(TreeMsg),
    OpmlImported(Result<usize, String>),
    ExportLoaded(Result<Vec<feeds::ExportRow>, String>),
    ExportTree(TreeMsg),
    OpmlExported(Result<Option<(usize, String)>, String>),
}

#[derive(Debug)]
enum Overlay {
    AddFeed(AddFeed),
    Confirm(PendingAction),
    Palette(Picker<Command>),
    /// `None` is the "All feeds" entry.
    FeedPicker(Picker<Option<FeedSummary>>),
    ThemePicker(Picker<Theme>),
    OpmlImport(ImportReview),
    OpmlExport(ExportSelection),
    Notice(Notice),
}

#[derive(Debug, Clone)]
struct FeedFilter {
    id: FeedId,
    title: String,
}

/// The open search bar.
#[derive(Debug, Default)]
struct Search {
    input: String,
    /// Whether the text field has keyboard focus (Down then moves to the results).
    focused: bool,
}

pub struct App {
    db: Db,
    fetcher: Fetcher,
    keymap: Keymap,
    theme: Theme,
    /// Theme before the theme picker opened (restored on cancel).
    theme_before: Option<Theme>,
    fetch_interval_secs: i64,
    notifications: bool,
    /// Keeps the tray icon alive (None on platforms without a tray).
    tray: Option<Tray>,
    window: Option<window::Id>,
    /// Whether the main window has keyboard focus (suppresses toasts).
    focused: bool,
    maximized: bool,
    /// Title bar press: `Some(None)` pressed, `Some(Some(p))` pressed with first pointer position.
    title_press: Option<Option<iced::Point>>,
    cycles: Cycles,
    unread_total: i64,
    articles: Vec<ArticleRow>,
    feed_count: i64,
    selected: Option<ArticleId>,
    hovered: Option<ArticleId>,
    filter: Option<FeedFilter>,
    in_flight: HashSet<FeedId>,
    overlay: Option<Overlay>,
    next_request: u64,
    /// Show the status bar (`ui.status_bar`).
    status_bar: bool,
    /// Counts of the current view and fetch health, for the status bar.
    view_counts: articles::ViewCounts,
    health: feeds::FetchHealth,
    /// Fetch progress since fetching last became busy; reset when idle.
    fetch_started: usize,
    fetch_done: usize,
    /// Transient status bar message with its id (for expiry).
    status_message: Option<(u64, String)>,
    /// A native file dialog is open (prevents opening a second one).
    dialog_pending: bool,
    window_height: f32,
    scroll_y: f32,
    /// Open search bar (`None` when closed).
    search: Option<Search>,
    /// Scroll the selection into view once the next list load arrives.
    reveal_selection: bool,
}

/// A parsed OPML file plus the already subscribed URLs.
type LoadedOpml = (Vec<opml::OpmlFeed>, std::collections::HashSet<String>);

/// OPML import review: the parsed feeds, their selection tree, and the
/// background checks (aborted when the review is dropped).
#[derive(Debug)]
struct ImportReview {
    session: u64,
    feeds: Vec<opml::OpmlFeed>,
    tree: FeedTree<usize>,
    _checks: Vec<iced::task::Handle>,
}

/// OPML export selection over all subscriptions.
#[derive(Debug)]
struct ExportSelection {
    rows: Vec<feeds::ExportRow>,
    tree: FeedTree<FeedId>,
}

/// Keys inside the import/export tree dialogs.
fn tree_key(key: &Key, picker_move: Option<isize>) -> Option<TreeMsg> {
    if let Some(delta) = picker_move {
        return Some(TreeMsg::Move(delta));
    }
    match key.as_ref() {
        Key::Character("j") => Some(TreeMsg::Move(1)),
        Key::Character("k") => Some(TreeMsg::Move(-1)),
        Key::Named(Named::Space) => Some(TreeMsg::ToggleCursor),
        Key::Named(Named::Enter) => Some(TreeMsg::Confirm),
        _ => None,
    }
}

/// Applies a navigation/toggle message to a tree; moving scrolls the cursor into view.
fn apply_tree_msg<K: Clone + PartialEq>(tree: &mut FeedTree<K>, msg: TreeMsg, visible_rows: usize) -> Task<Message> {
    match msg {
        TreeMsg::Move(delta) => {
            tree.move_cursor(delta);
            let y = tree.scroll_offset(visible_rows);
            operation::scroll_to(feed_tree::LIST_ID, operation::AbsoluteOffset { x: 0.0, y })
        }
        TreeMsg::ToggleCursor => {
            tree.toggle_cursor();
            Task::none()
        }
        TreeMsg::Toggle(row) => {
            tree.toggle(row);
            Task::none()
        }
        TreeMsg::Confirm | TreeMsg::Cancel => Task::none(),
    }
}

/// Result of a picker interaction.
enum PickerStep<T> {
    Nothing,
    Task(Task<Message>),
    Chosen(T),
}

fn picker_step<T: Clone>(picker: &mut Picker<T>, msg: PickerMsg) -> PickerStep<T> {
    match msg {
        PickerMsg::Query(q) => {
            picker.set_query(q);
            PickerStep::Task(operation::scroll_to(picker::LIST_ID, operation::AbsoluteOffset { x: 0.0, y: 0.0 }))
        }
        PickerMsg::Move(delta) => {
            picker.move_highlight(delta);
            let y = picker.scroll_offset();
            PickerStep::Task(operation::scroll_to(picker::LIST_ID, operation::AbsoluteOffset { x: 0.0, y }))
        }
        PickerMsg::Submit => picker.selected().cloned().map_or(PickerStep::Nothing, PickerStep::Chosen),
        PickerMsg::Pick(pos) => picker.at(pos).cloned().map_or(PickerStep::Nothing, PickerStep::Chosen),
    }
}

impl App {
    pub fn new(db: Db, config: Config, mut problems: Vec<ConfigProblem>) -> (Self, Task<Message>) {
        let (keymap, key_problems) = Keymap::build(&config.keys);
        problems.extend(key_problems);
        for p in &problems {
            tracing::warn!(key = %p.key, problem = %p.message, "config problem");
        }

        let fetcher = Fetcher::new(fetch::client(), db.clone(), config.max_concurrent);
        let (_, open) = window::open(window_settings());
        let app = Self {
            db,
            fetcher,
            keymap,
            theme: config.theme.clone(),
            theme_before: None,
            fetch_interval_secs: config.fetch_interval.as_secs() as i64,
            notifications: config.notifications,
            // Created here: boot runs on the main thread inside the event loop.
            tray: Tray::create(),
            window: None,
            focused: false,
            maximized: false,
            title_press: None,
            cycles: Cycles::default(),
            unread_total: 0,
            articles: Vec::new(),
            feed_count: 0,
            selected: None,
            hovered: None,
            filter: None,
            in_flight: HashSet::new(),
            overlay: (!problems.is_empty())
                .then(|| Overlay::Notice(Notice::config_problems(&problems, config_path_display()))),
            next_request: 0,
            status_bar: config.status_bar,
            view_counts: articles::ViewCounts::default(),
            health: feeds::FetchHealth::default(),
            fetch_started: 0,
            fetch_done: 0,
            status_message: None,
            dialog_pending: false,
            window_height: INITIAL_SIZE.height,
            scroll_y: 0.0,
            search: None,
            reveal_selection: false,
        };
        let boot = Task::batch([
            open.map(Message::WindowOpened),
            app.load_list(),
            // fetch due feeds right away, then on every tick
            Task::done(Message::Tick),
        ]);
        (app, boot)
    }

    pub fn title(&self, _window: window::Id) -> String {
        "Iqraa".into()
    }

    pub fn theme(&self, _window: window::Id) -> Theme {
        self.current_theme()
    }

    fn current_theme(&self) -> Theme {
        self.theme.clone()
    }

    pub fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            time::every(TICK).map(|_| Message::Tick),
            window::close_events().map(Message::WindowClosed),
            window::resize_events().map(|(_, size)| Message::WindowResized(size)),
            event::listen_with(on_event),
            Subscription::run(shell::events).map(|event| match event {
                ShellEvent::ShowWindow => Message::ShowWindow,
                ShellEvent::FetchAll => Message::Run(Command::FeedsFetchAll),
                ShellEvent::Quit => Message::Run(Command::AppQuit),
            }),
        ])
    }

    fn set_unread_total(&mut self, total: i64) {
        self.unread_total = total.max(0);
        if let Some(tray) = &self.tray {
            tray.set_tooltip(&notify::tooltip(self.unread_total));
        }
    }

    fn filter_id(&self) -> Option<FeedId> {
        self.filter.as_ref().map(|f| f.id)
    }

    /// The FTS query of the open search bar; `None` without words (no filtering).
    fn search_query(&self) -> Option<String> {
        self.search.as_ref().and_then(|s| articles::fts_query(&s.input))
    }

    fn load_list(&self) -> Task<Message> {
        let db = self.db.clone();
        let feed = self.filter_id();
        let query = self.search_query();
        Task::perform(
            async move {
                db.call(move |c| {
                    let (rows, counts) = match &query {
                        Some(q) => {
                            (articles::search(c, q, feed, articles::LIST_LIMIT)?, articles::search_counts(c, q, feed)?)
                        }
                        None => (articles::list_newest(c, articles::LIST_LIMIT, feed)?, articles::view_counts(c, feed)?),
                    };
                    Ok(ListData {
                        feed,
                        query,
                        articles: rows,
                        feed_count: feeds::count(c)?,
                        unread_total: articles::unread_count(c)?,
                        counts,
                        health: feeds::health(c)?,
                    })
                })
                .await
                .map_err(|e| e.to_string())
            },
            Message::ArticlesLoaded,
        )
    }

    fn selected_index(&self) -> Option<usize> {
        self.selected.and_then(|id| self.articles.iter().position(|a| a.id == id))
    }

    fn selected_article(&self) -> Option<&ArticleRow> {
        self.selected_index().map(|i| &self.articles[i])
    }

    /// Moves the selection by `delta` rows and scrolls it into view.
    fn move_selection(&mut self, delta: isize) -> Task<Message> {
        let index = match self.selected_index() {
            None => 0,
            Some(i) => i.saturating_add_signed(delta),
        };
        self.select_index(index)
    }

    /// Selects the row at `index` (clamped) and scrolls it into view.
    fn select_index(&mut self, index: usize) -> Task<Message> {
        if self.articles.is_empty() {
            return Task::none();
        }
        let index = index.min(self.articles.len() - 1);
        self.selected = Some(self.articles[index].id);
        self.scroll_into_view(index)
    }

    fn scroll_into_view(&mut self, index: usize) -> Task<Message> {
        let top = index as f32 * ROW_HEIGHT;
        let bottom = top + ROW_HEIGHT;
        let viewport = self.list_height();
        let target = if top < self.scroll_y {
            top
        } else if bottom > self.scroll_y + viewport {
            bottom - viewport
        } else {
            return Task::none();
        };
        self.scroll_y = target;
        self.drop_stale_hover();
        operation::scroll_to(list::LIST_ID, operation::AbsoluteOffset { x: 0.0, y: target })
    }

    /// Rows that scroll out of the built window are dropped without an
    /// `on_exit` (e.g. on a long jump), so the hover is cleared here once its
    /// row is no longer built. Rows still built update their hover themselves.
    fn drop_stale_hover(&mut self) {
        let built = list::visible_range(self.scroll_y, self.list_height(), self.articles.len());
        if let Some(id) = self.hovered
            && !self.articles[built].iter().any(|a| a.id == id)
        {
            self.hovered = None;
        }
    }

    /// Height of the article list area: the window minus the title, search and status bars.
    fn list_height(&self) -> f32 {
        let search = if self.search.is_some() { search_bar::HEIGHT } else { 0.0 };
        (self.window_height - title_bar::HEIGHT - search - self.status_bar_height()).max(0.0)
    }

    fn status_bar_height(&self) -> f32 {
        if self.status_bar { status_bar::HEIGHT } else { 0.0 }
    }

    /// Shows a transient status bar message; it expires after a few seconds
    /// unless a newer message replaced it. Dropped when the bar is hidden.
    fn show_status(&mut self, text: impl Into<String>) -> Task<Message> {
        if !self.status_bar {
            return Task::none();
        }
        self.next_request += 1;
        let id = self.next_request;
        self.status_message = Some((id, text.into()));
        Task::perform(tokio::time::sleep(STATUS_MESSAGE_TIME), move |_| Message::StatusExpired(id))
    }

    /// Reports a successful result: in the status bar, or as a notice when the
    /// bar is hidden.
    fn report_result(&mut self, title: &str, status: String, notice: String) -> Task<Message> {
        if self.status_bar {
            self.show_status(status)
        } else {
            self.overlay = Some(Overlay::Notice(Notice::message(title, notice)));
            Task::none()
        }
    }

    fn load_health(&self) -> Task<Message> {
        let db = self.db.clone();
        Task::perform(
            async move { db.call(|c| feeds::health(c)).await.map_err(|e| e.to_string()) },
            Message::HealthLoaded,
        )
    }

    /// Opens the search bar (or returns to it) with the field focused.
    fn start_search(&mut self) -> Task<Message> {
        let search = self.search.get_or_insert_with(Search::default);
        search.focused = true;
        Task::batch([operation::focus(search_bar::INPUT_ID), operation::move_cursor_to_end(search_bar::INPUT_ID)])
    }

    /// Leaves the search field for the results and selects the first one.
    fn submit_search(&mut self) -> Task<Message> {
        let Some(search) = &mut self.search else {
            return Task::none();
        };
        search.focused = false;
        let unfocus = iced::advanced::widget::operate(iced::advanced::widget::operation::focusable::unfocus());
        Task::batch([unfocus, self.select_index(0)])
    }

    /// Closes the search bar and shows the normal list again, keeping the
    /// selection (scrolled into view) when it is listed there.
    fn clear_search(&mut self) -> Task<Message> {
        let Some(search) = self.search.take() else {
            return Task::none();
        };
        self.reveal_selection = true;
        let unfocus = if search.focused {
            iced::advanced::widget::operate(iced::advanced::widget::operation::focusable::unfocus())
        } else {
            Task::none()
        };
        Task::batch([unfocus, self.load_list()])
    }

    fn scroll_to_top(&mut self) -> Task<Message> {
        self.scroll_y = 0.0;
        operation::scroll_to(list::LIST_ID, operation::AbsoluteOffset { x: 0.0, y: 0.0 })
    }

    /// Starts a fetch cycle: due feeds (or all feeds) fetched under one cycle id,
    /// so one toast can summarize them.
    fn fetch_due(&mut self, all: bool) -> Task<Message> {
        let cycle = self.cycles.begin();
        let db = self.db.clone();
        let interval = self.fetch_interval_secs;
        Task::perform(
            async move {
                let now = model::now();
                db.call(move |c| if all { feeds::all(c) } else { feeds::due(c, now, interval) })
                    .await
                    .map_err(|e| e.to_string())
            },
            move |result| Message::FeedsDue { cycle, manual: all, result },
        )
    }

    /// Opens the main window, or brings the existing one to the front.
    fn show_window(&mut self) -> Task<Message> {
        match self.window {
            Some(id) => Task::batch([window::minimize(id, false), window::gain_focus(id)]),
            None => {
                let (id, open) = window::open(window_settings());
                self.window = Some(id);
                self.scroll_y = 0.0;
                open.map(Message::WindowOpened)
            }
        }
    }

    fn set_read(&mut self, id: ArticleId, read: bool) -> Task<Message> {
        let Some(article) = self.articles.iter_mut().find(|a| a.id == id) else {
            return Task::none();
        };
        let previous = article.read;
        if previous == read {
            return Task::none();
        }
        article.read = read; // optimistic; reverted if the write fails
        let db = self.db.clone();
        Task::perform(
            async move {
                db.call(move |c| articles::set_read(c, id, read)).await.map_err(|e| e.to_string())
            },
            move |result| Message::ReadSaved { id, previous, result },
        )
    }

    fn open_article(&mut self, id: ArticleId) -> Task<Message> {
        let Some(url) = self.articles.iter().find(|a| a.id == id).and_then(|a| a.url.clone()) else {
            return Task::none();
        };
        if let Err(e) = open::that_detached(&url) {
            tracing::error!(%url, error = %e, "could not open browser");
            return Task::none();
        }
        self.set_read(id, true)
    }

    /// Runs a command. The single entry point for keys, palette (and tray later).
    fn run(&mut self, command: Command) -> Task<Message> {
        match command {
            Command::ArticleNext => self.move_selection(1),
            Command::ArticlePrev => self.move_selection(-1),
            Command::ArticleFirst => self.select_index(0),
            Command::ArticleLast => self.select_index(usize::MAX),
            Command::ArticleOpen => match self.selected {
                Some(id) => self.open_article(id),
                None => Task::none(),
            },
            Command::ArticleToggleRead => match self.selected_article() {
                Some(a) => {
                    let (id, read) = (a.id, !a.read);
                    self.set_read(id, read)
                }
                None => Task::none(),
            },
            Command::FeedAdd => {
                self.next_request += 1;
                self.overlay = Some(Overlay::AddFeed(AddFeed::new(self.next_request)));
                operation::focus(add_feed::INPUT_ID)
            }
            Command::FeedRemove => {
                // The filtered feed when filtering, else the selected article's feed.
                let target = self
                    .filter
                    .as_ref()
                    .map(|f| (f.id, f.title.clone()))
                    .or_else(|| self.selected_article().map(|a| (a.feed_id, a.feed_title.clone())));
                if let Some((feed_id, title)) = target {
                    self.overlay = Some(Overlay::Confirm(PendingAction::RemoveFeed { feed_id, title }));
                }
                Task::none()
            }
            Command::FeedGoTo => {
                let db = self.db.clone();
                Task::perform(
                    async move { db.call(|c| feeds::list_with_unread(c)).await.map_err(|e| e.to_string()) },
                    Message::FeedsListed,
                )
            }
            Command::SearchStart => self.start_search(),
            Command::SearchClear => self.clear_search(),
            Command::ViewAllFeeds => {
                if self.filter.take().is_none() {
                    return Task::none();
                }
                self.selected = None;
                Task::batch([self.scroll_to_top(), self.load_list()])
            }
            Command::FeedsFetchAll => self.fetch_due(true),
            Command::FeedsImportOpml => self.start_opml_import(),
            Command::FeedsExportOpml => self.start_opml_export(),
            Command::PaletteOpen => {
                let items = COMMANDS
                    .iter()
                    .map(|c| PickerItem {
                        label: c.title.to_owned(),
                        keys: self.keymap.chords_for(c.command),
                        detail: String::new(),
                        value: c.command,
                    })
                    .collect();
                self.overlay = Some(Overlay::Palette(Picker::new(items)));
                operation::focus(picker::INPUT_ID)
            }
            Command::UiSwitchTheme => {
                // Current theme first, then the others in their usual order.
                let current = self.theme.clone();
                let items = std::iter::once(current.clone())
                    .chain(Theme::ALL.iter().filter(|t| **t != current).cloned())
                    .map(|t| PickerItem {
                        label: t.to_string(),
                        keys: Vec::new(),
                        detail: if t == current { "current".into() } else { String::new() },
                        value: t,
                    })
                    .collect();
                self.theme_before = Some(current);
                self.overlay = Some(Overlay::ThemePicker(Picker::new(items)));
                operation::focus(picker::INPUT_ID)
            }
            Command::AppOpenConfig => {
                match config::open_in_editor() {
                    Ok(path) => tracing::info!(path = %path.display(), "opened config"),
                    Err(e) => tracing::error!(error = %e, "could not open config"),
                }
                Task::none()
            }
            Command::AppQuit => iced::exit(),
        }
    }

    /// Keys while an overlay is open (keys captured by text inputs never get here).
    fn overlay_key(&self, key: &Key, modifiers: Modifiers) -> Option<Message> {
        let enter = matches!(key.as_ref(), Key::Named(Named::Enter));
        let picker_move = match key.as_ref() {
            Key::Named(Named::ArrowDown) => Some(1),
            Key::Named(Named::ArrowUp) => Some(-1),
            Key::Character("j") if modifiers.control() => Some(1),
            Key::Character("k") if modifiers.control() => Some(-1),
            _ => None,
        };
        let picker_msg = || match picker_move {
            Some(d) => Some(PickerMsg::Move(d)),
            None if enter => Some(PickerMsg::Submit),
            None => None,
        };
        match self.overlay.as_ref()? {
            Overlay::Palette(_) => picker_msg().map(Message::Palette),
            Overlay::FeedPicker(_) => picker_msg().map(Message::FeedPicker),
            Overlay::ThemePicker(_) => picker_msg().map(Message::ThemePicker),
            Overlay::OpmlImport(_) => tree_key(key, picker_move).map(Message::ImportTree),
            Overlay::OpmlExport(_) => tree_key(key, picker_move).map(Message::ExportTree),
            Overlay::Notice(_) => None,
            Overlay::Confirm(_) if enter => Some(Message::ConfirmAccept),
            Overlay::Confirm(_) => None,
            Overlay::AddFeed(state) => match &state.stage {
                Stage::Input { .. } if enter => Some(Message::AddFeed(AddFeedMsg::Submit)),
                Stage::Confirm(_) if enter => Some(Message::AddFeed(AddFeedMsg::Subscribe)),
                Stage::Choose { selected, options } => match key.as_ref() {
                    Key::Named(Named::Enter) => Some(Message::AddFeed(AddFeedMsg::Pick(*selected))),
                    Key::Character("j") | Key::Named(Named::ArrowDown) => Some(Message::AddFeed(
                        AddFeedMsg::Highlight((selected + 1).min(options.len().saturating_sub(1))),
                    )),
                    Key::Character("k") | Key::Named(Named::ArrowUp) => {
                        Some(Message::AddFeed(AddFeedMsg::Highlight(selected.saturating_sub(1))))
                    }
                    _ => None,
                },
                _ => None,
            },
        }
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::WindowOpened(id) => {
                self.window = Some(id);
                window::gain_focus(id)
            }
            Message::WindowClosed(id) if Some(id) == self.window => {
                if !shell::CLOSE_TO_TRAY {
                    return iced::exit();
                }
                // Keep running in the tray. The window (and its renderer) is gone;
                // filter, selection and list stay for the next window.
                self.window = None;
                self.focused = false;
                self.close_overlay();
                Task::none()
            }
            Message::WindowClosed(_) => Task::none(),
            Message::WindowResized(size) => {
                self.window_height = size.height;
                // Maximize, restore, snap and Win+arrows all resize: refresh the state.
                match self.window {
                    Some(id) => window::is_maximized(id).map(Message::MaximizedChanged),
                    None => Task::none(),
                }
            }
            Message::WindowFocused(focused) => {
                self.focused = focused;
                Task::none()
            }
            Message::ShowWindow => self.show_window(),

            Message::MaximizedChanged(maximized) => {
                self.maximized = maximized;
                Task::none()
            }
            // Drag starts only after the pointer moved a few pixels with the button
            // held: starting the OS move loop on press would swallow double-clicks.
            Message::TitleBarPressed => {
                self.title_press = Some(None);
                Task::none()
            }
            Message::TitleBarMoved(p) => match self.title_press {
                Some(None) => {
                    self.title_press = Some(Some(p));
                    Task::none()
                }
                Some(Some(origin)) if origin.distance(p) >= DRAG_THRESHOLD => self.start_window_drag(),
                _ => Task::none(),
            },
            Message::TitleBarExited if self.title_press.is_some() => self.start_window_drag(),
            Message::TitleBarReleased | Message::TitleBarExited => {
                self.title_press = None;
                Task::none()
            }
            Message::ToggleMaximize => self.window.map_or_else(Task::none, window::toggle_maximize),
            Message::MinimizeWindow => {
                self.window.map_or_else(Task::none, |id| window::minimize(id, true))
            }
            // Same path as the OS close button: WindowClosed decides tray vs exit.
            Message::CloseWindow => self.window.map_or_else(Task::none, window::close),
            Message::ShowSystemMenu => self.window.map_or_else(Task::none, window::show_system_menu),
            Message::ResizeWindow(direction) => match self.window {
                Some(id) if !self.maximized => window::drag_resize(id, direction),
                _ => Task::none(),
            },
            Message::ListScrolled(y) => {
                self.scroll_y = y;
                self.drop_stale_hover();
                Task::none()
            }
            Message::SearchChanged(input) => {
                let Some(search) = &mut self.search else {
                    return Task::none();
                };
                search.input = input;
                search.focused = true;
                self.selected = None;
                Task::batch([self.scroll_to_top(), self.load_list()])
            }
            Message::SearchSubmitted => self.submit_search(),

            Message::ArticlesLoaded(Ok(data)) => {
                if data.feed != self.filter_id() || data.query != self.search_query() {
                    return Task::none(); // loaded for a filter or query that is no longer active
                }
                self.articles = data.articles;
                self.feed_count = data.feed_count;
                self.view_counts = data.counts;
                self.health = data.health;
                self.set_unread_total(data.unread_total);
                let index = self.selected_index();
                if index.is_none() {
                    self.selected = None;
                }
                match (std::mem::take(&mut self.reveal_selection), index) {
                    (true, Some(i)) => self.scroll_into_view(i),
                    _ => Task::none(),
                }
            }
            Message::ArticlesLoaded(Err(e)) => {
                tracing::error!(error = %e, "could not load articles");
                Task::none()
            }
            Message::HealthLoaded(Ok(health)) => {
                self.health = health;
                Task::none()
            }
            Message::HealthLoaded(Err(e)) => {
                tracing::error!(error = %e, "could not load fetch health");
                Task::none()
            }
            Message::StatusExpired(id) => {
                if self.status_message.as_ref().is_some_and(|(current, _)| *current == id) {
                    self.status_message = None;
                }
                Task::none()
            }

            Message::Tick => self.fetch_due(false),
            Message::FeedsDue { cycle, manual, result: Ok(feeds) } => {
                let tasks: Vec<_> = feeds
                    .into_iter()
                    .filter(|f| self.in_flight.insert(f.id))
                    .map(|f| {
                        let title = f.title.clone();
                        Task::perform(self.fetcher.clone().fetch_and_store(f), move |report| {
                            Message::FeedFetched { cycle, title: title.clone(), report }
                        })
                    })
                    .collect();
                self.cycles.started(cycle, tasks.len(), manual);
                self.fetch_started += tasks.len();
                tracing::debug!(cycle, starting = tasks.len(), in_flight = self.in_flight.len(), "fetch cycle");
                Task::batch(tasks)
            }
            Message::FeedsDue { result: Err(e), .. } => {
                tracing::error!(error = %e, "could not query due feeds");
                Task::none()
            }
            Message::FeedFetched { cycle, title, report } => {
                self.in_flight.remove(&report.feed_id);
                self.fetch_done += 1;
                tracing::debug!(cycle, feed = report.feed_id.0, result = ?report.result, "fetched");
                let new = *report.result.as_ref().unwrap_or(&0);
                let mut tasks = Vec::new();
                if let Some(done) = self.cycles.finished(cycle, &title, new) {
                    self.notify(&done.new);
                    if let Some((title, _)) = notify::summary(&done.new) {
                        // The toast is suppressed while focused: say it here instead.
                        if self.window.is_some() && self.focused {
                            tasks.push(self.show_status(title));
                        }
                    } else if done.manual {
                        tasks.push(self.show_status("No new articles"));
                    }
                }
                if self.in_flight.is_empty() {
                    self.fetch_started = 0;
                    self.fetch_done = 0;
                    tasks.push(self.load_health());
                }
                if new > 0 {
                    tasks.push(self.load_list());
                }
                Task::batch(tasks)
            }

            Message::KeyPressed { key, modified_key, modifiers } => {
                tracing::trace!(?key, ?modified_key, overlay = self.overlay.is_some(), "key");
                if self.overlay.is_some() {
                    return self.overlay_key(&key, modifiers).map_or_else(Task::none, |m| self.update(m));
                }
                // The search field does not capture Up/Down: Down moves to the
                // results, Up does nothing (instead of moving the selection).
                if self.search.as_ref().is_some_and(|s| s.focused) {
                    match key.as_ref() {
                        Key::Named(Named::ArrowDown) => return self.submit_search(),
                        Key::Named(Named::ArrowUp) => return Task::none(),
                        _ => {}
                    }
                }
                match keymap::chord_from_event(&key, &modified_key, modifiers)
                    .and_then(|chord| self.keymap.lookup(&chord))
                {
                    Some(command) => self.run(command),
                    None => Task::none(),
                }
            }
            Message::Escape => {
                if self.overlay.is_some() {
                    self.close_overlay();
                    return Task::none();
                }
                if self.search.is_some() {
                    return self.clear_search();
                }
                let escape = keymap::Chord {
                    ctrl: false,
                    alt: false,
                    shift: false,
                    key: keymap::ChordKey::Named(Named::Escape),
                };
                self.keymap.lookup(&escape).map_or_else(Task::none, |c| self.run(c))
            }
            Message::CloseOverlay => {
                self.close_overlay();
                Task::none()
            }
            Message::Run(command) => self.run(command),
            Message::Clicked(id) => {
                self.selected = Some(id);
                // A click outside the search field takes its focus.
                if let Some(search) = &mut self.search {
                    search.focused = false;
                }
                Task::none()
            }
            Message::RowHovered(id) => {
                self.hovered = Some(id);
                Task::none()
            }
            // Only clear if no other row was entered in the meantime.
            Message::RowUnhovered(id) => {
                if self.hovered == Some(id) {
                    self.hovered = None;
                }
                Task::none()
            }
            Message::DoubleClicked(id) => {
                self.selected = Some(id);
                if let Some(search) = &mut self.search {
                    search.focused = false;
                }
                self.open_article(id)
            }
            Message::ReadSaved { id, previous, result } => {
                match result {
                    // read -> unread adds one unread; unread -> read removes one
                    Ok(()) => {
                        let delta = if previous { 1 } else { -1 };
                        self.set_unread_total(self.unread_total + delta);
                        self.view_counts.unread = (self.view_counts.unread + delta).max(0);
                    }
                    Err(e) => {
                        tracing::error!(error = %e, "could not save read state");
                        if let Some(a) = self.articles.iter_mut().find(|a| a.id == id) {
                            a.read = previous;
                        }
                    }
                }
                Task::none()
            }

            Message::AddFeed(msg) => self.update_add_feed(msg),
            Message::ConfirmAccept => match self.overlay.take() {
                Some(Overlay::Confirm(PendingAction::RemoveFeed { feed_id, .. })) => {
                    let db = self.db.clone();
                    Task::perform(
                        async move { db.call(move |c| feeds::delete(c, feed_id)).await.map_err(|e| e.to_string()) },
                        move |result| Message::FeedRemoved { feed_id, result },
                    )
                }
                other => {
                    self.overlay = other;
                    Task::none()
                }
            },
            Message::FeedRemoved { feed_id, result } => {
                if let Err(e) = result {
                    tracing::error!(error = %e, "could not remove feed");
                } else if self.filter_id() == Some(feed_id) {
                    self.filter = None;
                    self.selected = None;
                    return Task::batch([self.scroll_to_top(), self.load_list()]);
                }
                self.load_list()
            }

            Message::Palette(msg) => {
                let Some(Overlay::Palette(picker)) = &mut self.overlay else {
                    return Task::none();
                };
                match picker_step(picker, msg) {
                    PickerStep::Nothing => Task::none(),
                    PickerStep::Task(task) => task,
                    PickerStep::Chosen(command) => {
                        self.overlay = None; // close first; the command may open its own view
                        Task::done(Message::Run(command))
                    }
                }
            }
            Message::FeedsListed(Ok(list)) => {
                if self.overlay.is_some() {
                    return Task::none(); // something else opened meanwhile
                }
                let unread_detail = |unread: i64| if unread > 0 { format!("{unread} unread") } else { String::new() };
                // "All feeds" first (clears the filter); omitted without feeds, so
                // the picker keeps its "No feeds" state.
                let all = (!list.is_empty()).then(|| PickerItem {
                    label: "All feeds".to_owned(),
                    keys: Vec::new(),
                    detail: unread_detail(self.unread_total),
                    value: None,
                });
                let items = all
                    .into_iter()
                    .chain(list.into_iter().map(|f| PickerItem {
                        label: f.title.clone(),
                        keys: Vec::new(),
                        detail: unread_detail(f.unread),
                        value: Some(f),
                    }))
                    .collect();
                self.overlay = Some(Overlay::FeedPicker(Picker::new(items)));
                operation::focus(picker::INPUT_ID)
            }
            Message::FeedsListed(Err(e)) => {
                tracing::error!(error = %e, "could not list feeds");
                Task::none()
            }
            Message::FeedPicker(msg) => {
                let Some(Overlay::FeedPicker(picker)) = &mut self.overlay else {
                    return Task::none();
                };
                match picker_step(picker, msg) {
                    PickerStep::Nothing => Task::none(),
                    PickerStep::Task(task) => task,
                    PickerStep::Chosen(None) => {
                        self.overlay = None;
                        self.run(Command::ViewAllFeeds)
                    }
                    PickerStep::Chosen(Some(feed)) => {
                        self.overlay = None;
                        self.filter = Some(FeedFilter { id: feed.id, title: feed.title });
                        self.selected = None;
                        Task::batch([self.scroll_to_top(), self.load_list()])
                    }
                }
            }
            Message::OpmlLoaded(result) => {
                self.dialog_pending = false;
                match result {
                    Ok(None) => Task::none(),
                    Ok(Some((feeds, subscribed))) => self.open_import_review(feeds, subscribed),
                    Err(e) => {
                        self.overlay = Some(Overlay::Notice(Notice::message("Import failed", e)));
                        Task::none()
                    }
                }
            }
            Message::OpmlChecked { session, index, status } => {
                if let Some(Overlay::OpmlImport(review)) = &mut self.overlay
                    && review.session == session
                {
                    review.tree.set_status(&index, status);
                }
                Task::none()
            }
            Message::ImportTree(msg) => self.update_tree(msg, true),
            Message::ExportTree(msg) => self.update_tree(msg, false),
            Message::OpmlImported(Ok(n)) => {
                let text = if n == 1 { "1 feed imported".to_owned() } else { format!("{n} feeds imported") };
                let report = self.report_result("Import finished", text.clone(), format!("{text}."));
                if n == 0 {
                    return report;
                }
                // New feeds were never fetched, so they are due right away.
                Task::batch([report, self.fetch_due(false), self.load_list()])
            }
            Message::OpmlImported(Err(e)) => {
                self.overlay = Some(Overlay::Notice(Notice::message("Import failed", e)));
                Task::none()
            }
            Message::ExportLoaded(Ok(rows)) => {
                if rows.is_empty() {
                    self.overlay = Some(Overlay::Notice(Notice::message("Nothing to export", "No feeds are subscribed.")));
                    return Task::none();
                }
                let items: Vec<_> = rows
                    .iter()
                    .map(|r| {
                        let title = r.title.clone().unwrap_or_else(|| r.url.clone());
                        (r.folder.clone(), TreeFeed::new(r.id, title, r.url.clone(), FeedStatus::Plain))
                    })
                    .collect();
                self.overlay = Some(Overlay::OpmlExport(ExportSelection { tree: FeedTree::new(items), rows }));
                Task::none()
            }
            Message::ExportLoaded(Err(e)) => {
                self.overlay = Some(Overlay::Notice(Notice::message("Export failed", e)));
                Task::none()
            }
            Message::OpmlExported(result) => {
                self.dialog_pending = false;
                match result {
                    Ok(None) => Task::none(),
                    Ok(Some((n, path))) => {
                        let feeds = if n == 1 { "1 feed".to_owned() } else { format!("{n} feeds") };
                        self.report_result("Export finished", format!("Exported {feeds}"), format!("Exported {feeds} to {path}"))
                    }
                    Err(e) => {
                        self.overlay = Some(Overlay::Notice(Notice::message("Export failed", e)));
                        Task::none()
                    }
                }
            }
            Message::ThemePicker(msg) => {
                let Some(Overlay::ThemePicker(picker)) = &mut self.overlay else {
                    return Task::none();
                };
                match picker_step(picker, msg) {
                    PickerStep::Nothing => Task::none(),
                    PickerStep::Task(task) => {
                        // Live preview of the highlighted theme.
                        if let Some(theme) = picker.selected().cloned() {
                            self.theme = theme;
                        }
                        task
                    }
                    PickerStep::Chosen(theme) => {
                        self.overlay = None;
                        self.theme_before = None;
                        self.theme = theme.clone();
                        if let Err(e) = config::save_theme(&theme.to_string()) {
                            tracing::warn!(error = %e, "could not save theme");
                            self.overlay = Some(Overlay::Notice(Notice::message(
                                "Theme not saved",
                                format!("{e}. The theme is used for this session only."),
                            )));
                        }
                        Task::none()
                    }
                }
            }
        }
    }

    /// Closes any overlay; cancelling the theme picker restores the previous theme.
    fn close_overlay(&mut self) {
        if let Some(previous) = self.theme_before.take() {
            self.theme = previous;
        }
        self.overlay = None;
    }

    fn update_add_feed(&mut self, msg: AddFeedMsg) -> Task<Message> {
        // Subscribing succeeded even if the view was closed meanwhile: refresh.
        let reload = matches!(msg, AddFeedMsg::Subscribed { result: Ok(_), .. });
        let Some(Overlay::AddFeed(state)) = &mut self.overlay else {
            return if reload { self.load_list() } else { Task::none() };
        };
        let request = state.request;
        let client = self.fetcher.client().clone();

        match msg {
            AddFeedMsg::Input(s) => {
                state.input = s;
                if let Stage::Input { error } = &mut state.stage {
                    *error = None;
                }
                Task::none()
            }
            AddFeedMsg::Submit => {
                if !matches!(state.stage, Stage::Input { .. }) || state.input.trim().is_empty() {
                    return Task::none();
                }
                state.stage = Stage::Checking;
                let input = state.input.clone();
                Task::perform(
                    async move { discover::check_input(&client, &input).await.map_err(|e| e.to_string()) },
                    move |result| Message::AddFeed(AddFeedMsg::Checked { request, result }),
                )
            }
            AddFeedMsg::Checked { request: r, .. } | AddFeedMsg::Subscribed { request: r, .. } if r != request => {
                if reload { self.load_list() } else { Task::none() }
            }
            AddFeedMsg::Checked { result, .. } => match result {
                Ok(Checked::Feed(candidate)) => {
                    state.stage = Stage::Confirm(candidate);
                    Task::none()
                }
                Ok(Checked::Choose(options)) => {
                    state.stage = Stage::Choose { options, selected: 0 };
                    Task::none()
                }
                Err(e) => {
                    state.stage = Stage::Input { error: Some(e) };
                    operation::focus(add_feed::INPUT_ID)
                }
            },
            AddFeedMsg::Highlight(i) => {
                if let Stage::Choose { selected, .. } = &mut state.stage {
                    *selected = i;
                }
                Task::none()
            }
            AddFeedMsg::Pick(i) => {
                let Stage::Choose { options, .. } = &state.stage else {
                    return Task::none();
                };
                let Some(url) = options.get(i).cloned() else {
                    return Task::none();
                };
                state.stage = Stage::Checking;
                Task::perform(
                    async move {
                        discover::check_feed(&client, url.as_str()).await.map(Checked::Feed).map_err(|e| e.to_string())
                    },
                    move |result| Message::AddFeed(AddFeedMsg::Checked { request, result }),
                )
            }
            AddFeedMsg::Subscribe => {
                let Stage::Confirm(candidate) = std::mem::replace(&mut state.stage, Stage::Saving) else {
                    return Task::none();
                };
                let db = self.db.clone();
                Task::perform(
                    async move {
                        let feed = feeds::NewFeed { url: candidate.url, meta: candidate.parsed.meta, folder: None };
                        let articles = candidate.parsed.articles;
                        db.call(move |c| feeds::subscribe(c, &feed, &articles, model::now()))
                            .await
                            .map_err(|e| e.to_string())
                    },
                    move |result| Message::AddFeed(AddFeedMsg::Subscribed { request, result }),
                )
            }
            AddFeedMsg::Subscribed { result, .. } => match result {
                Ok(_) => {
                    self.overlay = None;
                    self.load_list()
                }
                Err(e) => {
                    state.stage = Stage::Input { error: Some(e) };
                    operation::focus(add_feed::INPUT_ID)
                }
            },
        }
    }

    /// Shows the summary toast for a finished fetch cycle, unless disabled or the
    /// main window has focus (the list already shows the new articles).
    fn notify(&self, news: &[(String, usize)]) {
        let Some((title, body)) = notify::summary(news) else {
            return;
        };
        if !self.notifications || (self.window.is_some() && self.focused) {
            tracing::debug!(%title, "toast suppressed");
            return;
        }
        shell::toast::show(&title, &body);
    }

    /// "Press a to add a feed", or how to reach the command if it is unbound.
    fn hint_for(&self, command: Command, action: &str) -> String {
        let key = self.keymap.display_for(command);
        if key.is_empty() {
            let palette = self.keymap.display_for(Command::PaletteOpen);
            format!("Run \u{201C}{}\u{201D} from the command palette ({palette}) to {action}.", command.info().title)
        } else {
            format!("Press {key} to {action}.")
        }
    }

    pub fn view(&self, _window: window::Id) -> Element<'_, Message> {
        let now = model::now();
        let searching = self.search_query().is_some();
        let empty_hint = if self.feed_count == 0 {
            format!("No feeds yet. {}", self.hint_for(Command::FeedAdd, "add a feed"))
        } else if let Some(search) = self.search.as_ref().filter(|_| searching) {
            format!("No articles match \u{201C}{}\u{201D}.", search.input.trim())
        } else if self.filter.is_some() {
            "No articles in this feed.".to_owned()
        } else {
            format!("No articles yet. {}", self.hint_for(Command::FeedsFetchAll, "fetch now"))
        };
        let bar = title_bar::view(
            self.filter.as_ref().map(|f| f.title.as_str()),
            self.maximized,
        );
        let list = list::view(list::ListView {
            articles: &self.articles,
            selected: self.selected,
            hovered: self.hovered,
            show_feed: self.filter.is_none(),
            empty_hint,
            now,
            scroll_y: self.scroll_y,
            height: self.list_height(),
        });

        // The widget tree keeps the same shape whether an overlay is open or not:
        // iced rebuilds a subtree whose widget type changes, which would re-lay out
        // every article row each time an overlay opens or closes. Optional layers
        // are pushed onto a stack that is always there.
        // Overlays cover only the content below the bar, so window buttons stay usable.
        let mut content = stack![list];
        if let Some(overlay) = self.overlay_view() {
            content = content.push(overlay);
        }
        // Optional rows come after the content, so opening them keeps the list's place.
        let mut window_body = column![bar, content];
        if let Some(search) = &self.search {
            let matches = search_bar::matches_label(searching, self.view_counts.total, self.articles.len());
            window_body = window_body.push(search_bar::view(&search.input, matches));
        }
        if self.status_bar {
            window_body = window_body.push(status_bar::view(self.status_view(now)));
        }
        let mut window = stack![window_body];
        if !self.maximized {
            window = window.push(title_bar::resize_zones());
        }
        window.into()
    }

    fn status_view(&self, now: i64) -> status_bar::StatusView<'_> {
        let has_feeds = self.feed_count > 0;
        let listed = self.articles.len();
        let fetching = !self.in_flight.is_empty();
        let counted = if self.search_query().is_some() {
            status_bar::Counted::Matches
        } else {
            status_bar::Counted::Articles
        };
        status_bar::StatusView {
            counts: has_feeds.then(|| status_bar::counts_label(self.view_counts, listed, counted)),
            position: self.selected_index().map(|i| status_bar::position_label(i, listed)),
            message: self.status_message.as_ref().map(|(_, text)| text.as_str()),
            fetch: has_feeds.then(|| {
                let progress = fetching.then_some((self.fetch_done, self.fetch_started));
                status_bar::fetch_label(progress, self.health.last_success, now)
            }),
            failing: if has_feeds { &self.health.failing } else { &[] },
            palette_key: self.keymap.display_for(Command::PaletteOpen),
        }
    }

    fn overlay_view(&self) -> Option<Element<'_, Message>> {
        // Match highlights use the theme's accent color.
        let accent = self.current_theme().extended_palette().primary.base.color;
        Some(match self.overlay.as_ref()? {
            Overlay::AddFeed(state) => add_feed::view(state),
            Overlay::Confirm(action) => confirm::view(action),
            Overlay::Palette(p) => crate::ui::picker_card(picker::view(
                p,
                "Type a command\u{2026}",
                "No matching commands",
                accent,
                Message::Palette,
            )),
            Overlay::FeedPicker(p) => {
                crate::ui::picker_card(picker::view(p, "Go to feed\u{2026}", "No feeds", accent, Message::FeedPicker))
            }
            Overlay::ThemePicker(p) => {
                crate::ui::picker_card(picker::view(p, "Select theme\u{2026}", "No matching themes", accent, Message::ThemePicker))
            }
            Overlay::Notice(n) => notice::view(n),
            Overlay::OpmlImport(review) => feed_tree::view(feed_tree::TreeView {
                tree: &review.tree,
                title: "Import OPML",
                verb: "Import",
                list_height: self.tree_list_height(),
                on_msg: Message::ImportTree,
            }),
            Overlay::OpmlExport(export) => feed_tree::view(feed_tree::TreeView {
                tree: &export.tree,
                title: "Export OPML",
                verb: "Export",
                list_height: self.tree_list_height(),
                on_msg: Message::ExportTree,
            }),
        })
    }

    /// Height for the import/export tree list: about 70 % of the window minus
    /// the dialog's header, footer and padding.
    fn tree_list_height(&self) -> f32 {
        (self.window_height * 0.7 - 130.0).max(feed_tree::ROW_HEIGHT * 4.0)
    }

    // ---- OPML import / export ------------------------------------------

    /// Import: pick a file, parse it, and load the subscribed URLs to mark duplicates.
    fn start_opml_import(&mut self) -> Task<Message> {
        if self.dialog_pending {
            return Task::none();
        }
        self.dialog_pending = true;
        let db = self.db.clone();
        Task::perform(
            async move {
                let Some(file) = rfd::AsyncFileDialog::new()
                    .set_title("Import OPML")
                    .add_filter("OPML", &["opml", "xml"])
                    .add_filter("All files", &["*"])
                    .pick_file()
                    .await
                else {
                    return Ok(None); // cancelled
                };
                let bytes = tokio::fs::read(file.path()).await.map_err(|e| format!("Could not read the file: {e}"))?;
                let feeds = opml::parse(&String::from_utf8_lossy(&bytes)).map_err(|e| e.to_string())?;
                let subscribed = db.call(|c| feeds::subscribed_urls(c)).await.map_err(|e| e.to_string())?;
                Ok(Some((feeds, subscribed)))
            },
            Message::OpmlLoaded,
        )
    }

    /// Opens the review with statuses and starts the background checks.
    fn open_import_review(
        &mut self,
        parsed: Vec<opml::OpmlFeed>,
        subscribed: std::collections::HashSet<String>,
    ) -> Task<Message> {
        // List each URL once (first occurrence wins).
        let mut seen = HashSet::new();
        let feeds: Vec<_> = parsed.into_iter().filter(|f| seen.insert(f.url.trim().to_owned())).collect();
        if feeds.is_empty() {
            self.overlay = Some(Overlay::Notice(Notice::message("Nothing to import", "The file contains no feeds.")));
            return Task::none();
        }
        self.next_request += 1;
        let session = self.next_request;
        let mut checks = Vec::new();
        let mut handles = Vec::new();
        let items = feeds.iter().enumerate().map(|(i, f)| {
            let url = f.url.trim().to_owned();
            let status = if !opml::is_valid_feed_url(&url) {
                FeedStatus::Invalid
            } else if subscribed.contains(&url) {
                FeedStatus::AlreadySubscribed
            } else {
                let (task, handle) = Task::perform(self.fetcher.clone().check(url.clone()), move |result| {
                    let status = match result {
                        Ok(()) => FeedStatus::Ok,
                        Err(discover::CheckError::NotAFeed) => FeedStatus::NotAFeed,
                        Err(e) => FeedStatus::Unreachable(e.to_string()),
                    };
                    Message::OpmlChecked { session, index: i, status }
                })
                .abortable();
                checks.push(task);
                handles.push(handle.abort_on_drop());
                FeedStatus::Checking
            };
            let title = f.title.clone().unwrap_or_else(|| url.clone());
            (f.folder.clone(), TreeFeed::new(i, title, url, status))
        });
        let tree = FeedTree::new(items.collect::<Vec<_>>());
        self.overlay = Some(Overlay::OpmlImport(ImportReview { session, feeds, tree, _checks: handles }));
        Task::batch(checks)
    }

    /// Subscribes the selected feeds (closing the review aborts pending checks).
    fn confirm_import(&mut self) -> Task<Message> {
        let Some(Overlay::OpmlImport(review)) = self.overlay.take() else {
            return Task::none();
        };
        let selected: Vec<feeds::ImportFeed> = review
            .tree
            .selected_keys()
            .into_iter()
            .map(|i| {
                let f = &review.feeds[i];
                feeds::ImportFeed {
                    url: f.url.trim().to_owned(),
                    title: f.title.clone(),
                    site_url: f.site_url.clone(),
                    folder: f.folder.clone(),
                }
            })
            .collect();
        let db = self.db.clone();
        Task::perform(
            async move {
                db.call(move |c| feeds::import(c, &selected, model::now())).await.map_err(|e| e.to_string())
            },
            Message::OpmlImported,
        )
    }

    fn start_opml_export(&mut self) -> Task<Message> {
        let db = self.db.clone();
        Task::perform(
            async move { db.call(|c| feeds::list_for_export(c)).await.map_err(|e| e.to_string()) },
            Message::ExportLoaded,
        )
    }

    /// Asks where to save, then writes the selected feeds.
    fn confirm_export(&mut self) -> Task<Message> {
        let Some(Overlay::OpmlExport(export)) = self.overlay.take() else {
            return Task::none();
        };
        let keys = export.tree.selected_keys();
        let selected: Vec<opml::ExportFeed> = export
            .rows
            .into_iter()
            .filter(|r| keys.contains(&r.id))
            .map(|r| opml::ExportFeed { url: r.url, title: r.title, site_url: r.site_url, folder: r.folder })
            .collect();
        self.dialog_pending = true;
        Task::perform(
            async move {
                let Some(file) = rfd::AsyncFileDialog::new()
                    .set_title("Export OPML")
                    .set_file_name("iqraa-feeds.opml")
                    .add_filter("OPML", &["opml"])
                    .save_file()
                    .await
                else {
                    return Ok(None); // cancelled
                };
                let xml = opml::write(&selected, chrono::Utc::now());
                tokio::fs::write(file.path(), xml).await.map_err(|e| format!("Could not write the file: {e}"))?;
                Ok(Some((selected.len(), file.path().display().to_string())))
            },
            Message::OpmlExported,
        )
    }

    /// Tree keys and clicks for the import/export dialogs.
    fn update_tree(&mut self, msg: TreeMsg, import: bool) -> Task<Message> {
        let visible = (self.tree_list_height() / feed_tree::ROW_HEIGHT) as usize;
        match msg {
            TreeMsg::Confirm if import => self.confirm_import(),
            TreeMsg::Confirm => self.confirm_export(),
            TreeMsg::Cancel => {
                self.close_overlay();
                Task::none()
            }
            msg => match (&mut self.overlay, import) {
                (Some(Overlay::OpmlImport(review)), true) => apply_tree_msg(&mut review.tree, msg, visible),
                (Some(Overlay::OpmlExport(export)), false) => apply_tree_msg(&mut export.tree, msg, visible),
                _ => Task::none(),
            },
        }
    }

    /// Hands the pointer to the OS move loop (snapping, multi-monitor, DPI).
    fn start_window_drag(&mut self) -> Task<Message> {
        self.title_press = None;
        self.window.map_or_else(Task::none, window::drag)
    }
}

/// Pointer travel (px) with the button held before a title bar drag starts.
const DRAG_THRESHOLD: f32 = 4.0;

fn window_settings() -> window::Settings {
    window::Settings {
        size: INITIAL_SIZE,
        icon: shell::window_icon(),
        // Below this the title bar and list columns would overlap.
        min_size: Some(MIN_SIZE),
        // Frameless: the app draws its own title bar.
        decorations: false,
        #[cfg(windows)]
        platform_specific: window::settings::PlatformSpecific {
            undecorated_shadow: true,
            corner_preference: window::settings::platform::CornerPreference::Round,
            ..Default::default()
        },
        ..Default::default()
    }
}

fn config_path_display() -> &'static str {
    static PATH: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    PATH.get_or_init(|| config::path().map(|p| p.display().to_string()).unwrap_or_default())
}

/// Keyboard routing: Escape always reaches the app (text inputs capture it);
/// other keys only when no widget handled them.
fn on_event(event: Event, status: event::Status, _window: window::Id) -> Option<Message> {
    let (key, modified_key, modifiers) = match event {
        Event::Keyboard(keyboard::Event::KeyPressed { key, modified_key, modifiers, .. }) => {
            (key, modified_key, modifiers)
        }
        Event::Window(window::Event::Focused) => return Some(Message::WindowFocused(true)),
        Event::Window(window::Event::Unfocused) => return Some(Message::WindowFocused(false)),
        _ => return None,
    };
    if matches!(key, Key::Named(Named::Escape)) {
        return Some(Message::Escape);
    }
    (status == event::Status::Ignored).then_some(Message::KeyPressed { key, modified_key, modifiers })
}
