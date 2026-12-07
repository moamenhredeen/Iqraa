//! General notice overlay: a title, labelled lines and a footer hint.
//! Used for config problems and OPML import/export results.

use iced::widget::{column, scrollable, text};
use iced::Element;

use super::overlay;
use crate::app::Message;
use crate::config::ConfigProblem;

#[derive(Debug, Clone)]
pub struct NoticeLine {
    /// Optional bold-ish first line (e.g. the config key).
    pub label: Option<String>,
    pub detail: String,
}

#[derive(Debug, Clone)]
pub struct Notice {
    pub title: String,
    pub intro: Option<String>,
    pub lines: Vec<NoticeLine>,
    pub footer: String,
}

impl Notice {
    /// A simple notice with one line of text.
    pub fn message(title: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            intro: None,
            lines: vec![NoticeLine { label: None, detail: detail.into() }],
            footer: "Esc to close".into(),
        }
    }

    /// Startup notice listing configuration problems.
    pub fn config_problems(problems: &[ConfigProblem], path: &str) -> Self {
        Self {
            title: "Config problems".into(),
            intro: Some(format!("Defaults are used for these settings. File: {path}")),
            lines: problems
                .iter()
                .map(|p| NoticeLine { label: Some(p.key.clone()), detail: p.message.clone() })
                .collect(),
            footer: "Esc to close \u{00B7} changes apply after a restart".into(),
        }
    }
}

pub fn view(notice: &Notice) -> Element<'_, Message> {
    let lines = notice.lines.iter().map(|l| {
        let mut line = column![].spacing(2);
        if let Some(label) = &l.label {
            line = line.push(text(label.as_str()).size(14));
            line = line.push(text(l.detail.as_str()).size(13).style(text::secondary));
        } else {
            line = line.push(text(l.detail.as_str()).size(14));
        }
        line.into()
    });
    let mut content = column![text(notice.title.as_str()).size(20)].spacing(12);
    if let Some(intro) = &notice.intro {
        content = content.push(text(intro.as_str()).size(13).style(text::secondary));
    }
    content = content
        .push(scrollable(column(lines).spacing(10)).height(iced::Length::Shrink))
        .push(text(notice.footer.as_str()).size(12).style(text::secondary));
    overlay::card(content)
}
