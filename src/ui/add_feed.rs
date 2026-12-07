//! Add feed view: URL input, check, choose among discovered feeds, confirm.

use iced::widget::{button, column, container, row, space, text, text_input};
use iced::{Element, Fill, Theme};
use url::Url;

use super::overlay;
use crate::app::Message;
use crate::fetch::discover::{Candidate, Checked};
use crate::model::FeedId;

pub const INPUT_ID: &str = "add-feed-url";

#[derive(Debug)]
pub struct AddFeed {
    /// Tags background results so late answers for a closed view are dropped.
    pub request: u64,
    pub input: String,
    pub stage: Stage,
}

#[derive(Debug)]
pub enum Stage {
    Input { error: Option<String> },
    Checking,
    Choose { options: Vec<Url>, selected: usize },
    Confirm(Candidate),
    Saving,
}

#[derive(Debug, Clone)]
pub enum AddFeedMsg {
    Input(String),
    Submit,
    Checked { request: u64, result: Result<Checked, String> },
    Highlight(usize),
    Pick(usize),
    Subscribe,
    Subscribed { request: u64, result: Result<FeedId, String> },
}

impl AddFeed {
    pub fn new(request: u64) -> Self {
        Self { request, input: String::new(), stage: Stage::Input { error: None } }
    }
}

pub fn view(state: &AddFeed) -> Element<'_, Message> {
    let msg = |m| Message::AddFeed(m);
    let input = text_input("https://example.com/feed.xml", &state.input).id(INPUT_ID).padding(8);
    let input = match state.stage {
        Stage::Input { .. } => input
            .on_input(move |s| msg(AddFeedMsg::Input(s)))
            .on_submit(msg(AddFeedMsg::Submit)),
        _ => input,
    };

    let body: Element<'_, Message> = match &state.stage {
        Stage::Input { error } => column![
            input,
            text(error.clone().unwrap_or_default()).style(text::danger),
            hint("Enter to check \u{00B7} Esc to cancel"),
        ]
        .spacing(10)
        .into(),
        Stage::Checking => column![input, text("Checking\u{2026}").style(text::secondary)].spacing(10).into(),
        Stage::Saving => column![input, text("Subscribing\u{2026}").style(text::secondary)].spacing(10).into(),
        Stage::Choose { options, selected } => {
            let items = options.iter().enumerate().map(|(i, url)| {
                let is_selected = i == *selected;
                button(text(url.as_str()).wrapping(text::Wrapping::None))
                    .width(Fill)
                    .style(move |theme: &Theme, status| {
                        if is_selected { button::primary(theme, status) } else { button::text(theme, status) }
                    })
                    .on_press(msg(AddFeedMsg::Pick(i)))
                    .into()
            });
            column![
                input,
                text("This page offers several feeds. Choose one:"),
                column(items).spacing(2),
                hint("j/k to move \u{00B7} Enter to choose \u{00B7} Esc to cancel"),
            ]
            .spacing(10)
            .into()
        }
        Stage::Confirm(candidate) => column![
            text(candidate.title().to_owned()).size(18),
            text(candidate.url.clone()).size(12).style(text::secondary),
            text(format!("{} articles", candidate.parsed.articles.len())).style(text::secondary),
            row![
                space().width(Fill),
                button("Cancel").style(button::secondary).on_press(Message::CloseOverlay),
                button("Subscribe").on_press(msg(AddFeedMsg::Subscribe)),
            ]
            .spacing(8),
            hint("Enter to subscribe \u{00B7} Esc to cancel"),
        ]
        .spacing(10)
        .into(),
    };

    overlay::card(column![text("Add feed").size(20), container(body)].spacing(14))
}

fn hint(s: &str) -> text::Text<'_> {
    text(s).size(12).style(text::secondary)
}
