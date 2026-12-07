//! Platform-independent notification logic: fetch-cycle bookkeeping, toast
//! summary text and the tray tooltip.

use std::collections::HashMap;

pub type CycleId = u64;

#[derive(Debug, Default)]
struct Cycle {
    pending: usize,
    new: Vec<(String, usize)>,
}

/// Tracks fetch cycles (one per trigger) until all their fetches finish.
#[derive(Debug, Default)]
pub struct Cycles {
    next: CycleId,
    open: HashMap<CycleId, Cycle>,
}

impl Cycles {
    /// Allocates an id for a new trigger (tick, fetch-all).
    pub fn begin(&mut self) -> CycleId {
        self.next += 1;
        self.next
    }

    /// Records how many fetches the cycle actually started (after dedup).
    pub fn started(&mut self, id: CycleId, fetches: usize) {
        if fetches > 0 {
            self.open.insert(id, Cycle { pending: fetches, new: Vec::new() });
        }
    }

    /// Records one finished fetch. Returns the cycle's per-feed new-article
    /// counts once its last fetch finished.
    pub fn finished(&mut self, id: CycleId, feed_title: &str, new_articles: usize) -> Option<Vec<(String, usize)>> {
        let cycle = self.open.get_mut(&id)?;
        if new_articles > 0 {
            cycle.new.push((feed_title.to_owned(), new_articles));
        }
        cycle.pending -= 1;
        if cycle.pending > 0 {
            return None;
        }
        self.open.remove(&id).map(|c| c.new)
    }
}

/// Toast (title, body) for a finished cycle, or `None` if nothing is new.
pub fn summary(new: &[(String, usize)]) -> Option<(String, String)> {
    let total: usize = new.iter().map(|(_, n)| n).sum();
    if total == 0 {
        return None;
    }
    let title = if total == 1 { "1 new article".to_owned() } else { format!("{total} new articles") };
    let mut feeds: Vec<_> = new.iter().filter(|(_, n)| *n > 0).collect();
    feeds.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let mut body = feeds.iter().take(3).map(|(t, n)| format!("{t} {n}")).collect::<Vec<_>>().join(", ");
    if feeds.len() > 3 {
        body.push_str(&format!(" +{} more", feeds.len() - 3));
    }
    Some((title, body))
}

/// Tray tooltip for the total unread count.
pub fn tooltip(unread: i64) -> String {
    if unread > 0 { format!("Iqraa \u{2014} {unread} unread") } else { "Iqraa".to_owned() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(items: &[(&str, usize)]) -> Vec<(String, usize)> {
        items.iter().map(|(t, n)| (t.to_string(), *n)).collect()
    }

    #[test]
    fn summary_examples() {
        assert_eq!(
            summary(&s(&[("Rust Blog", 3), ("HN", 4)])),
            Some(("7 new articles".into(), "HN 4, Rust Blog 3".into()))
        );
        assert_eq!(summary(&s(&[("One", 1)])), Some(("1 new article".into(), "One 1".into())));
        assert_eq!(summary(&[]), None);
        let (_, body) = summary(&s(&[("a", 1), ("b", 5), ("c", 2), ("d", 2), ("e", 9)])).unwrap();
        assert_eq!(body, "e 9, b 5, c 2 +2 more");
    }

    #[test]
    fn tooltip_text() {
        assert_eq!(tooltip(0), "Iqraa");
        assert_eq!(tooltip(42), "Iqraa \u{2014} 42 unread");
    }

    #[test]
    fn cycle_completes_after_last_fetch() {
        let mut c = Cycles::default();
        let id = c.begin();
        c.started(id, 3);
        assert_eq!(c.finished(id, "A", 2), None);
        assert_eq!(c.finished(id, "B", 0), None);
        assert_eq!(c.finished(id, "C", 1), Some(s(&[("A", 2), ("C", 1)])));
        // late or unknown reports are ignored
        assert_eq!(c.finished(id, "D", 1), None);
    }

    #[test]
    fn overlapping_cycles_are_separate() {
        let mut c = Cycles::default();
        let tick = c.begin();
        let manual = c.begin();
        c.started(tick, 2);
        c.started(manual, 1);
        assert_eq!(c.finished(tick, "A", 1), None);
        assert_eq!(c.finished(manual, "B", 4), Some(s(&[("B", 4)])));
        assert_eq!(c.finished(tick, "C", 0), Some(s(&[("A", 1)])));
    }

    #[test]
    fn fully_deduplicated_cycle_is_not_tracked() {
        let mut c = Cycles::default();
        let id = c.begin();
        c.started(id, 0);
        assert_eq!(c.finished(id, "A", 3), None);
    }
}
