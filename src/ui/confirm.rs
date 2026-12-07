//! Confirmation view for destructive actions.

use iced::widget::{button, column, row, space, text};
use iced::{Element, Fill};

use super::overlay;
use crate::app::Message;
use crate::model::FeedId;

#[derive(Debug, Clone)]
pub enum PendingAction {
    RemoveFeed { feed_id: FeedId, title: String },
}

pub fn view(action: &PendingAction) -> Element<'_, Message> {
    let (heading, detail, confirm_label) = match action {
        PendingAction::RemoveFeed { title, .. } => (
            format!("Remove feed \u{201C}{title}\u{201D}?"),
            "This deletes the feed and all of its articles.",
            "Remove",
        ),
    };

    overlay::card(
        column![
            text(heading).size(18),
            text(detail).style(text::secondary),
            row![
                space().width(Fill),
                button("Cancel").style(button::secondary).on_press(Message::CloseOverlay),
                button(confirm_label).style(button::danger).on_press(Message::ConfirmAccept),
            ]
            .spacing(8),
            text("Enter to confirm \u{00B7} Esc to cancel").size(12).style(text::secondary),
        ]
        .spacing(12),
    )
}
