//! Browsing history with frecency ranking.
//!
//! Ranking follows the model used by Firefox: a page's usefulness is
//! `freshness_weight * ln(1 + visit_count)`, so a page opened every day beats a
//! page opened once, but a page opened once five minutes ago still outranks a
//! page opened once last month.
//!
//! All matches are additionally ordered by *where* the query matched: the host
//! beats the rest of the URL, and the URL beats the title. That is what makes
//! typing `example` in the address bar suggest `example.com` before a blog post
//! that merely mentions it in its title.

use serde::{Deserialize, Serialize};
use url::Url;

const HOUR: u64 = 3_600;
const DAY: u64 = 24 * HOUR;

/// One page in the history.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryEntry {
    url: String,
    title: String,
    host: String,
    visit_count: u32,
    last_visit: u64,
}

impl HistoryEntry {
    /// Full URL of the visited page.
    pub fn url(&self) -> &str {
        &self.url
    }

    /// Page title (may be empty if the page never set one).
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Lowercased host, e.g. `example.com`; empty for hostless URLs.
    pub fn host(&self) -> &str {
        &self.host
    }

    /// How many times the page was visited.
    pub fn visit_count(&self) -> u32 {
        self.visit_count
    }

    /// Unix timestamp (seconds) of the most recent visit.
    pub fn last_visit(&self) -> u64 {
        self.last_visit
    }

    /// Frecency score: freshness bucket times `ln(1 + visits)`.
    pub fn score(&self, now: u64) -> f64 {
        freshness_weight(self.last_visit, now) * f64::from(self.visit_count + 1).ln()
    }
}

fn freshness_weight(last_visit: u64, now: u64) -> f64 {
    let age = now.saturating_sub(last_visit);
    if age < 4 * HOUR {
        100.0
    } else if age < DAY {
        80.0
    } else if age < 7 * DAY {
        60.0
    } else if age < 30 * DAY {
        40.0
    } else if age < 90 * DAY {
        20.0
    } else {
        10.0
    }
}

fn host_of(url: &str) -> String {
    Url::parse(url)
        .ok()
        .and_then(|parsed| parsed.host_str().map(str::to_ascii_lowercase))
        .unwrap_or_default()
}

/// One entry in the shape it is saved to disk.
///
/// The host is deliberately **not** stored: it is derived from the URL, so a
/// file written by an older version (or edited by hand) can never make host
/// ranking disagree with the URL it matches on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryRecord {
    /// Full URL of the visited page.
    pub url: String,
    /// Page title; empty when the page never set one.
    #[serde(default)]
    pub title: String,
    /// How many times the page was visited. Zero is read as one.
    #[serde(default = "one_visit")]
    pub visit_count: u32,
    /// Unix timestamp (seconds) of the most recent visit.
    #[serde(default)]
    pub last_visit: u64,
}

fn one_visit() -> u32 {
    1
}

/// The browsing history.
#[derive(Debug, Clone)]
pub struct History {
    entries: Vec<HistoryEntry>,
    max_entries: usize,
}

impl Default for History {
    fn default() -> Self {
        History::new()
    }
}

impl History {
    /// Default cap on stored entries.
    pub const DEFAULT_MAX_ENTRIES: usize = 10_000;

    /// Creates an empty history with the default cap.
    pub fn new() -> Self {
        History {
            entries: Vec::new(),
            max_entries: Self::DEFAULT_MAX_ENTRIES,
        }
    }

    /// Overrides the cap on stored entries.
    pub fn with_max_entries(mut self, max_entries: usize) -> Self {
        self.max_entries = max_entries;
        self.enforce_cap();
        self
    }

    /// Number of stored pages.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// `true` when nothing has been recorded.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// All entries, oldest first.
    pub fn entries(&self) -> &[HistoryEntry] {
        &self.entries
    }

    /// Records a visit, merging with an existing entry for the same URL.
    ///
    /// `now` is a Unix timestamp in seconds; passing it in keeps the ranking
    /// deterministic and testable.
    pub fn record(&mut self, url: &str, title: &str, now: u64) {
        self.upsert(url, title, 1, now);
    }

    /// Snapshot of the history in the shape it is persisted in.
    pub fn records(&self) -> Vec<HistoryRecord> {
        self.entries
            .iter()
            .map(|entry| HistoryRecord {
                url: entry.url.clone(),
                title: entry.title.clone(),
                visit_count: entry.visit_count,
                last_visit: entry.last_visit,
            })
            .collect()
    }

    /// Rebuilds a history from a saved snapshot.
    ///
    /// Hosts are recomputed from the URLs and repeated URLs are merged the same
    /// way [`History::record`] merges them, so a stale or hand-edited file
    /// degrades into "some visits are merged" instead of "the ranking lies".
    pub fn from_records(records: impl IntoIterator<Item = HistoryRecord>) -> Self {
        let mut history = History::new();
        for record in records {
            if record.url.trim().is_empty() {
                continue;
            }
            history.upsert(
                &record.url,
                &record.title,
                record.visit_count.max(1),
                record.last_visit,
            );
        }
        history
    }

    /// Merges one visit (or a batch of them, when loading a snapshot) into the
    /// entry for `url`.
    fn upsert(&mut self, url: &str, title: &str, visits: u32, last_visit: u64) {
        if url.trim().is_empty() {
            return;
        }
        if let Some(entry) = self.entries.iter_mut().find(|entry| entry.url == url) {
            entry.visit_count = entry.visit_count.saturating_add(visits);
            entry.last_visit = entry.last_visit.max(last_visit);
            if !title.is_empty() {
                entry.title = title.to_string();
            }
            return;
        }
        self.entries.push(HistoryEntry {
            url: url.to_string(),
            title: title.to_string(),
            host: host_of(url),
            visit_count: visits,
            last_visit,
        });
        self.enforce_cap();
    }

    /// Forgets a single page.
    pub fn remove(&mut self, url: &str) -> bool {
        let before = self.entries.len();
        self.entries.retain(|entry| entry.url != url);
        self.entries.len() != before
    }

    /// Forgets everything.
    pub fn clear(&mut self) {
        self.entries.clear();
    }

    /// Looks up the entry for an exact URL.
    pub fn get(&self, url: &str) -> Option<&HistoryEntry> {
        self.entries.iter().find(|entry| entry.url == url)
    }

    /// Ranked omnibox suggestions for `query`.
    ///
    /// Ordering is: match location (host, then URL, then title), then frecency,
    /// then recency, then URL alphabetically — the last two exist so that the
    /// result is stable no matter how the entries were inserted.
    pub fn search(&self, query: &str, now: u64, limit: usize) -> Vec<&HistoryEntry> {
        let needle = query.trim().to_lowercase();
        if needle.is_empty() || limit == 0 {
            return Vec::new();
        }
        let mut matches: Vec<(u8, f64, &HistoryEntry)> = self
            .entries
            .iter()
            .filter_map(|entry| {
                match_tier(entry, &needle).map(|tier| (tier, entry.score(now), entry))
            })
            .collect();
        matches.sort_by(|left, right| {
            left.0
                .cmp(&right.0)
                .then_with(|| {
                    right
                        .1
                        .partial_cmp(&left.1)
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
                .then_with(|| right.2.last_visit.cmp(&left.2.last_visit))
                .then_with(|| left.2.url.cmp(&right.2.url))
        });
        matches
            .into_iter()
            .take(limit)
            .map(|(_, _, entry)| entry)
            .collect()
    }

    fn enforce_cap(&mut self) {
        while self.entries.len() > self.max_entries {
            let oldest = self
                .entries
                .iter()
                .enumerate()
                .min_by_key(|item| item.1.last_visit)
                .map(|item| item.0);
            match oldest {
                Some(index) => {
                    self.entries.remove(index);
                }
                None => return,
            }
        }
    }
}

/// 0 = host match, 1 = URL match, 2 = title match.
fn match_tier(entry: &HistoryEntry, needle: &str) -> Option<u8> {
    if entry.host.contains(needle) {
        Some(0)
    } else if entry.url.to_lowercase().contains(needle) {
        Some(1)
    } else if entry.title.to_lowercase().contains(needle) {
        Some(2)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: u64 = 1_700_000_000;

    fn urls(entries: &[&HistoryEntry]) -> Vec<String> {
        entries.iter().map(|entry| entry.url.clone()).collect()
    }

    #[test]
    fn recording_a_visit_stores_url_host_and_title() {
        let mut history = History::new();
        assert!(history.is_empty());
        history.record("https://example.com/a", "Example A", NOW);
        assert_eq!(history.len(), 1);
        let entry = history.get("https://example.com/a").expect("entry");
        assert_eq!(entry.host(), "example.com");
        assert_eq!(entry.title(), "Example A");
        assert_eq!(entry.visit_count(), 1);
        assert_eq!(entry.last_visit(), NOW);
    }

    #[test]
    fn repeated_visits_merge_into_one_entry() {
        let mut history = History::new();
        history.record("https://example.com", "Example", NOW - 100);
        history.record("https://example.com", "", NOW);
        assert_eq!(history.len(), 1);
        let entry = history.get("https://example.com").expect("entry");
        assert_eq!(entry.visit_count(), 2);
        assert_eq!(entry.last_visit(), NOW, "the newest timestamp wins");
        assert_eq!(entry.title(), "Example", "an empty title never overwrites");
    }

    #[test]
    fn empty_urls_are_ignored() {
        let mut history = History::new();
        history.record("", "Title", NOW);
        history.record("   ", "Title", NOW);
        assert!(history.is_empty());
    }

    #[test]
    fn host_matches_outrank_url_matches_outrank_title_matches() {
        let mut history = History::new();
        // The title match is by far the most recent and most visited, and must
        // still lose against the host match.
        history.record("https://blog.test/example.com/notes", "Notes", NOW);
        history.record("https://third.test/x", "all about example.com", NOW);
        history.record("https://example.com/", "Example", NOW - 400 * DAY);

        let results = history.search("example.com", NOW, 10);
        assert_eq!(
            urls(&results),
            vec![
                "https://example.com/".to_string(),
                "https://blog.test/example.com/notes".to_string(),
                "https://third.test/x".to_string(),
            ]
        );
    }

    #[test]
    fn more_visits_rank_higher_at_equal_freshness() {
        let mut history = History::new();
        history.record("https://a.test/rare", "Rare", NOW);
        for _ in 0..5 {
            history.record("https://a.test/frequent", "Frequent", NOW);
        }
        let results = history.search("a.test", NOW, 10);
        assert_eq!(
            results.first().map(|entry| entry.url()),
            Some("https://a.test/frequent")
        );
    }

    #[test]
    fn fresher_pages_rank_higher_at_equal_visits() {
        let mut history = History::new();
        history.record("https://a.test/old", "Old", NOW - 200 * DAY);
        history.record("https://a.test/new", "New", NOW);
        let results = history.search("a.test", NOW, 10);
        assert_eq!(
            results.first().map(|entry| entry.url()),
            Some("https://a.test/new")
        );
    }

    #[test]
    fn search_is_case_insensitive_and_ignores_surrounding_space() {
        let mut history = History::new();
        history.record("https://Example.com/Path", "Rust Book", NOW);
        let results = history.search("  example.COM  ", NOW, 10);
        assert_eq!(results.len(), 1);
        let by_title = history.search("RUST book", NOW, 10);
        assert_eq!(by_title.len(), 1);
    }

    #[test]
    fn empty_queries_and_zero_limits_return_nothing() {
        let mut history = History::new();
        history.record("https://example.com", "Example", NOW);
        assert!(history.search("", NOW, 10).is_empty());
        assert!(history.search("   ", NOW, 10).is_empty());
        assert!(history.search("example", NOW, 0).is_empty());
        assert!(history.search("nothing-matches", NOW, 10).is_empty());
    }

    #[test]
    fn limit_is_respected() {
        let mut history = History::new();
        for index in 0..10 {
            history.record(&format!("https://example.com/{index}"), "Example", NOW);
        }
        assert_eq!(history.search("example", NOW, 3).len(), 3);
        assert_eq!(history.search("example", NOW, 100).len(), 10);
    }

    #[test]
    fn ties_are_broken_deterministically_by_url() {
        let mut history = History::new();
        history.record("https://example.com/b", "B", NOW);
        history.record("https://example.com/a", "A", NOW);
        let results = history.search("example", NOW, 10);
        assert_eq!(
            urls(&results),
            vec![
                "https://example.com/a".to_string(),
                "https://example.com/b".to_string()
            ]
        );
    }

    #[test]
    fn oldest_entries_are_evicted_first() {
        let mut history = History::new().with_max_entries(2);
        history.record("https://a.test/old", "Old", NOW - 5000);
        history.record("https://a.test/mid", "Mid", NOW - 4000);
        history.record("https://a.test/new", "New", NOW);
        assert_eq!(history.len(), 2);
        assert!(history.get("https://a.test/old").is_none());
        assert!(history.get("https://a.test/new").is_some());
    }

    #[test]
    fn snapshots_round_trip_through_records() {
        let mut history = History::new();
        history.record("https://a.test/x", "First", NOW - 10);
        history.record("https://a.test/x", "Second", NOW);
        history.record("https://b.test/", "B", NOW);

        let restored = History::from_records(history.records());

        assert_eq!(restored.len(), 2);
        let entry = restored.get("https://a.test/x").expect("entry");
        assert_eq!(entry.visit_count(), 2);
        assert_eq!(entry.title(), "Second");
        assert_eq!(entry.host(), "a.test");
        assert_eq!(entry.last_visit(), NOW);
        assert_eq!(restored.search("a.test", NOW, 10).len(), 1);
    }

    #[test]
    fn snapshots_recompute_the_host_and_merge_duplicates() {
        // A hand-edited file has no host field, may repeat a URL and may claim
        // zero visits; none of that is allowed to break the ranking.
        let restored = History::from_records(vec![
            HistoryRecord {
                url: "https://Example.COM/a".to_string(),
                title: "First".to_string(),
                visit_count: 2,
                last_visit: NOW - 100,
            },
            HistoryRecord {
                url: "https://Example.COM/a".to_string(),
                title: String::new(),
                visit_count: 3,
                last_visit: NOW,
            },
            HistoryRecord {
                url: "   ".to_string(),
                title: "junk".to_string(),
                visit_count: 5,
                last_visit: NOW,
            },
            HistoryRecord {
                url: "https://b.test/".to_string(),
                title: "B".to_string(),
                visit_count: 0,
                last_visit: NOW,
            },
        ]);

        assert_eq!(
            restored.len(),
            2,
            "the blank URL is dropped, the duplicate merged"
        );
        let entry = restored.get("https://Example.COM/a").expect("entry");
        assert_eq!(entry.host(), "example.com");
        assert_eq!(entry.visit_count(), 5);
        assert_eq!(entry.last_visit(), NOW);
        assert_eq!(entry.title(), "First", "an empty title never overwrites");
        assert_eq!(
            restored
                .get("https://b.test/")
                .map(HistoryEntry::visit_count),
            Some(1),
            "a zero visit count is read as one visit"
        );
    }

    #[test]
    fn snapshots_survive_json() {
        let mut history = History::new();
        history.record("https://a.test/x", "A & <B>", NOW);

        let json = serde_json::to_string(&history.records()).expect("serialise");
        let records: Vec<HistoryRecord> = serde_json::from_str(&json).expect("deserialise");
        let restored = History::from_records(records);

        let entry = restored.get("https://a.test/x").expect("entry");
        assert_eq!(entry.title(), "A & <B>");
        assert_eq!(entry.visit_count(), 1);
    }

    #[test]
    fn snapshots_are_capped() {
        let records: Vec<HistoryRecord> = (0..20)
            .map(|index| HistoryRecord {
                url: format!("https://a.test/{index}"),
                title: String::new(),
                visit_count: 1,
                last_visit: NOW - index as u64,
            })
            .collect();
        let restored = History::from_records(records).with_max_entries(5);
        assert_eq!(restored.len(), 5);
    }

    #[test]
    fn entries_can_be_removed_and_cleared() {
        let mut history = History::new();
        history.record("https://a.test", "A", NOW);
        history.record("https://b.test", "B", NOW);
        assert!(history.remove("https://a.test"));
        assert!(!history.remove("https://a.test"));
        assert_eq!(history.len(), 1);
        history.clear();
        assert!(history.is_empty());
        assert_eq!(history.entries().len(), 0);
    }
}
