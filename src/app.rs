//! Application state, messages and update logic.
//!
//! Every user action is a [`Message`]. Keys reach messages through
//! [`App::key_to_message`] (temporary fixed keymap, replaced by the command
//! system later).

use std::collections::HashSet;
use std::time::Duration;

use iced::keyboard::{self, Key, key::Named};
use iced::widget::{operation, stack};
use iced::{Element, Event, Size, Subscription, Task, event, time, window};

use crate::db::{Db, articles, feeds};
use crate::fetch::discover::{self, Checked};
use crate::fetch::{self, FETCH_INTERVAL_SECS, FetchReport, Fetcher};
use crate::model::{self, ArticleId, ArticleRow, FeedToFetch};
use crate::ui::add_feed::{self, AddFeed, AddFeedMsg, Stage};
use crate::ui::confirm::{self, PendingAction};
use crate::ui::list::{self, ROW_HEIGHT};

const INITIAL_SIZE: Size = Size::new(960.0, 640.0);
const TICK: Duration = Duration::from_secs(60);

#[derive(Debug, Clone)]
pub struct ListData {
    articles: Vec<ArticleRow>,
    feed_count: i64,
}

#[derive(Debug, Clone)]
pub enum Message {
    WindowOpened(window::Id),
    WindowClosed(window::Id),
    WindowResized(Size),
    ListScrolled(f32),

    ArticlesLoaded(Result<ListData, String>),
    Tick,
    FetchAll,
    FeedsDue(Result<Vec<FeedToFetch>, String>),
    FeedFetched(FetchReport),

    KeyPressed(Key),
    Escape,
    SelectNext,
    SelectPrev,
    Clicked(ArticleId),
    DoubleClicked(ArticleId),
    OpenSelected,
    ToggleRead,
    ReadSaved { id: ArticleId, previous: bool, result: Result<(), String> },

    ShowAddFeed,
    AddFeed(AddFeedMsg),
    RequestRemoveFeed,
    ConfirmAccept,
    FeedRemoved(Result<(), String>),
    CloseOverlay,
}

#[derive(Debug)]
enum Overlay {
    AddFeed(AddFeed),
    Confirm(PendingAction),
}

pub struct App {
    db: Db,
    fetcher: Fetcher,
    window: Option<window::Id>,
    articles: Vec<ArticleRow>,
    feed_count: i64,
    selected: Option<ArticleId>,
    in_flight: HashSet<model::FeedId>,
    overlay: Option<Overlay>,
    next_request: u64,
    window_height: f32,
    scroll_y: f32,
}

impl App {
    pub fn new(db: Db) -> (Self, Task<Message>) {
        let fetcher = Fetcher::new(fetch::client(), db.clone());
        let (_, open) = window::open(window::Settings { size: INITIAL_SIZE, ..Default::default() });
        let app = Self {
            db,
            fetcher,
            window: None,
            articles: Vec::new(),
            feed_count: 0,
            selected: None,
            in_flight: HashSet::new(),
            overlay: None,
            next_request: 0,
            window_height: INITIAL_SIZE.height,
            scroll_y: 0.0,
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

    pub fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            time::every(TICK).map(|_| Message::Tick),
            window::close_events().map(Message::WindowClosed),
            window::resize_events().map(|(_, size)| Message::WindowResized(size)),
            event::listen_with(on_event),
        ])
    }

    fn load_list(&self) -> Task<Message> {
        let db = self.db.clone();
        Task::perform(
            async move {
                db.call(|c| {
                    Ok(ListData {
                        articles: articles::list_newest(c, articles::LIST_LIMIT)?,
                        feed_count: feeds::count(c)?,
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
        if self.articles.is_empty() {
            return Task::none();
        }
        let last = self.articles.len() - 1;
        let index = match self.selected_index() {
            None => 0,
            Some(i) => i.saturating_add_signed(delta).min(last),
        };
        self.selected = Some(self.articles[index].id);
        self.scroll_into_view(index)
    }

    fn scroll_into_view(&mut self, index: usize) -> Task<Message> {
        let top = index as f32 * ROW_HEIGHT;
        let bottom = top + ROW_HEIGHT;
        let viewport = self.window_height;
        let target = if top < self.scroll_y {
            top
        } else if bottom > self.scroll_y + viewport {
            bottom - viewport
        } else {
            return Task::none();
        };
        self.scroll_y = target;
        operation::scroll_to(list::LIST_ID, operation::AbsoluteOffset { x: 0.0, y: target })
    }

    fn fetch_due(&self, all: bool) -> Task<Message> {
        let db = self.db.clone();
        Task::perform(
            async move {
                let now = model::now();
                db.call(move |c| if all { feeds::all(c) } else { feeds::due(c, now, FETCH_INTERVAL_SECS) })
                    .await
                    .map_err(|e| e.to_string())
            },
            Message::FeedsDue,
        )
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

    /// Temporary fixed keymap for the article list (no overlay open).
    fn key_to_message(&self, key: &Key) -> Option<Message> {
        match key.as_ref() {
            Key::Character("j") | Key::Named(Named::ArrowDown) => Some(Message::SelectNext),
            Key::Character("k") | Key::Named(Named::ArrowUp) => Some(Message::SelectPrev),
            Key::Named(Named::Enter) => Some(Message::OpenSelected),
            Key::Character("r") => Some(Message::ToggleRead),
            Key::Character("a") => Some(Message::ShowAddFeed),
            Key::Named(Named::Delete) => Some(Message::RequestRemoveFeed),
            Key::Named(Named::F5) => Some(Message::FetchAll),
            _ => None,
        }
    }

    /// Keys while an overlay is open (text input keys never get here).
    fn overlay_key(&self, key: &Key) -> Option<Message> {
        let enter = matches!(key.as_ref(), Key::Named(Named::Enter));
        match self.overlay.as_ref()? {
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
                Task::none()
            }
            // No tray yet: closing the window ends the application.
            Message::WindowClosed(id) if Some(id) == self.window => iced::exit(),
            Message::WindowClosed(_) => Task::none(),
            Message::WindowResized(size) => {
                self.window_height = size.height;
                Task::none()
            }
            Message::ListScrolled(y) => {
                self.scroll_y = y;
                Task::none()
            }

            Message::ArticlesLoaded(Ok(data)) => {
                self.articles = data.articles;
                self.feed_count = data.feed_count;
                if self.selected_index().is_none() {
                    self.selected = None;
                }
                Task::none()
            }
            Message::ArticlesLoaded(Err(e)) => {
                tracing::error!(error = %e, "could not load articles");
                Task::none()
            }

            Message::Tick => self.fetch_due(false),
            Message::FetchAll => self.fetch_due(true),
            Message::FeedsDue(Ok(feeds)) => {
                let tasks: Vec<_> = feeds
                    .into_iter()
                    .filter(|f| self.in_flight.insert(f.id))
                    .map(|f| Task::perform(self.fetcher.clone().fetch_and_store(f), Message::FeedFetched))
                    .collect();
                tracing::debug!(starting = tasks.len(), in_flight = self.in_flight.len(), "fetch tick");
                Task::batch(tasks)
            }
            Message::FeedsDue(Err(e)) => {
                tracing::error!(error = %e, "could not query due feeds");
                Task::none()
            }
            Message::FeedFetched(report) => {
                self.in_flight.remove(&report.feed_id);
                tracing::debug!(feed = report.feed_id.0, result = ?report.result, "fetched");
                match report.result {
                    Ok(0) | Err(_) => Task::none(),
                    Ok(_) => self.load_list(),
                }
            }

            Message::KeyPressed(key) => {
                tracing::trace!(?key, overlay = self.overlay.is_some(), "key");
                let next = if self.overlay.is_some() { self.overlay_key(&key) } else { self.key_to_message(&key) };
                next.map_or_else(Task::none, |m| self.update(m))
            }
            Message::Escape | Message::CloseOverlay => {
                self.overlay = None;
                Task::none()
            }
            Message::SelectNext => self.move_selection(1),
            Message::SelectPrev => self.move_selection(-1),
            Message::Clicked(id) => {
                self.selected = Some(id);
                Task::none()
            }
            Message::DoubleClicked(id) => {
                self.selected = Some(id);
                self.open_article(id)
            }
            Message::OpenSelected => match self.selected {
                Some(id) => self.open_article(id),
                None => Task::none(),
            },
            Message::ToggleRead => match self.selected_article() {
                Some(a) => {
                    let (id, read) = (a.id, !a.read);
                    self.set_read(id, read)
                }
                None => Task::none(),
            },
            Message::ReadSaved { id, previous, result } => {
                if let Err(e) = result {
                    tracing::error!(error = %e, "could not save read state");
                    if let Some(a) = self.articles.iter_mut().find(|a| a.id == id) {
                        a.read = previous;
                    }
                }
                Task::none()
            }

            Message::ShowAddFeed => {
                self.next_request += 1;
                self.overlay = Some(Overlay::AddFeed(AddFeed::new(self.next_request)));
                operation::focus(add_feed::INPUT_ID)
            }
            Message::AddFeed(msg) => self.update_add_feed(msg),
            Message::RequestRemoveFeed => {
                if let Some(a) = self.selected_article() {
                    self.overlay = Some(Overlay::Confirm(PendingAction::RemoveFeed {
                        feed_id: a.feed_id,
                        title: a.feed_title.clone(),
                    }));
                }
                Task::none()
            }
            Message::ConfirmAccept => match self.overlay.take() {
                Some(Overlay::Confirm(PendingAction::RemoveFeed { feed_id, .. })) => {
                    let db = self.db.clone();
                    Task::perform(
                        async move { db.call(move |c| feeds::delete(c, feed_id)).await.map_err(|e| e.to_string()) },
                        Message::FeedRemoved,
                    )
                }
                other => {
                    self.overlay = other;
                    Task::none()
                }
            },
            Message::FeedRemoved(result) => {
                if let Err(e) = result {
                    tracing::error!(error = %e, "could not remove feed");
                }
                self.load_list()
            }
        }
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
                        let feed = feeds::NewFeed { url: candidate.url, meta: candidate.parsed.meta };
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

    pub fn view(&self, _window: window::Id) -> Element<'_, Message> {
        let now = model::now();
        let main = list::view(&self.articles, self.selected, self.feed_count, now);
        match &self.overlay {
            None => main,
            Some(Overlay::AddFeed(state)) => stack![main, add_feed::view(state)].into(),
            Some(Overlay::Confirm(action)) => stack![main, confirm::view(action)].into(),
        }
    }
}

/// Keyboard routing: Escape always reaches the app (text inputs capture it);
/// other keys only when no widget handled them.
fn on_event(event: Event, status: event::Status, _window: window::Id) -> Option<Message> {
    let Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) = event else {
        return None;
    };
    if matches!(key, Key::Named(Named::Escape)) {
        return Some(Message::Escape);
    }
    (status == event::Status::Ignored).then_some(Message::KeyPressed(key))
}
