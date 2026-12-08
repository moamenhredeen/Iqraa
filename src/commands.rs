//! Named commands: the single entry point for every user action.
//!
//! Commands take no arguments. They act on the current selection or view, or
//! open a view that collects input. Key bindings, the command palette and
//! (later) the tray menu all dispatch through [`Command`].

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Command {
    ArticleNext,
    ArticlePrev,
    ArticleFirst,
    ArticleLast,
    ArticleOpen,
    ArticleToggleRead,
    FeedAdd,
    FeedRemove,
    FeedGoTo,
    ViewAllFeeds,
    SearchStart,
    SearchClear,
    FeedsFetchAll,
    FeedsImportOpml,
    FeedsExportOpml,
    PaletteOpen,
    UiSwitchTheme,
    AppOpenConfig,
    AppQuit,
}

pub struct CommandInfo {
    pub command: Command,
    pub id: &'static str,
    pub title: &'static str,
}

const fn info(command: Command, id: &'static str, title: &'static str) -> CommandInfo {
    CommandInfo { command, id, title }
}

/// All commands, in palette order (when the query is empty).
pub const COMMANDS: &[CommandInfo] = &[
    info(Command::ArticleOpen, "article.open", "Open article in browser"),
    info(Command::ArticleToggleRead, "article.toggle-read", "Toggle read"),
    info(Command::ArticleNext, "article.next", "Next article"),
    info(Command::ArticlePrev, "article.prev", "Previous article"),
    info(Command::ArticleFirst, "article.first", "First article"),
    info(Command::ArticleLast, "article.last", "Last article"),
    info(Command::FeedGoTo, "feed.go-to", "Go to feed"),
    info(Command::ViewAllFeeds, "view.all-feeds", "Show all feeds"),
    info(Command::SearchStart, "search.start", "Search articles"),
    info(Command::SearchClear, "search.clear", "Clear search"),
    info(Command::FeedAdd, "feed.add", "Add feed"),
    info(Command::FeedRemove, "feed.remove", "Remove feed"),
    info(Command::FeedsFetchAll, "feeds.fetch-all", "Fetch all feeds now"),
    info(Command::FeedsImportOpml, "feeds.import-opml", "Import OPML…"),
    info(Command::FeedsExportOpml, "feeds.export-opml", "Export OPML…"),
    info(Command::PaletteOpen, "palette.open", "Command palette"),
    info(Command::UiSwitchTheme, "ui.switch-theme", "Switch theme"),
    info(Command::AppOpenConfig, "app.open-config", "Open config file"),
    info(Command::AppQuit, "app.quit", "Quit"),
];

impl Command {
    pub fn from_id(id: &str) -> Option<Self> {
        COMMANDS.iter().find(|c| c.id == id).map(|c| c.command)
    }

    pub fn info(self) -> &'static CommandInfo {
        COMMANDS.iter().find(|c| c.command == self).expect("every command is in COMMANDS")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn ids_and_titles_are_unique() {
        let ids: HashSet<_> = COMMANDS.iter().map(|c| c.id).collect();
        let titles: HashSet<_> = COMMANDS.iter().map(|c| c.title).collect();
        assert_eq!(ids.len(), COMMANDS.len());
        assert_eq!(titles.len(), COMMANDS.len());
    }

    #[test]
    fn every_variant_listed_exactly_once() {
        // Exhaustive match: adding a variant without listing it fails to compile here.
        let all = [
            Command::ArticleNext,
            Command::ArticlePrev,
            Command::ArticleFirst,
            Command::ArticleLast,
            Command::ArticleOpen,
            Command::ArticleToggleRead,
            Command::FeedAdd,
            Command::FeedRemove,
            Command::FeedGoTo,
            Command::ViewAllFeeds,
            Command::SearchStart,
            Command::SearchClear,
            Command::FeedsFetchAll,
            Command::FeedsImportOpml,
            Command::FeedsExportOpml,
            Command::PaletteOpen,
            Command::UiSwitchTheme,
            Command::AppOpenConfig,
            Command::AppQuit,
        ];
        for c in all {
            match c {
                Command::ArticleNext
                | Command::ArticlePrev
                | Command::ArticleFirst
                | Command::ArticleLast
                | Command::ArticleOpen
                | Command::ArticleToggleRead
                | Command::FeedAdd
                | Command::FeedRemove
                | Command::FeedGoTo
                | Command::ViewAllFeeds
                | Command::SearchStart
                | Command::SearchClear
                | Command::FeedsFetchAll
                | Command::FeedsImportOpml
                | Command::FeedsExportOpml
                | Command::PaletteOpen
                | Command::UiSwitchTheme
                | Command::AppOpenConfig
                | Command::AppQuit => {}
            }
            assert_eq!(COMMANDS.iter().filter(|i| i.command == c).count(), 1, "{c:?}");
        }
        assert_eq!(COMMANDS.len(), all.len());
    }

    #[test]
    fn from_id_round_trips() {
        for c in COMMANDS {
            assert_eq!(Command::from_id(c.id), Some(c.command));
            assert_eq!(c.command.info().id, c.id);
        }
        assert_eq!(Command::from_id("article.explode"), None);
    }
}
