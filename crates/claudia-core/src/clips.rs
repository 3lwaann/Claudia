//! Rules for the clipboard history. Kept in memory only, never on disk.

use serde::Serialize;

pub const RECENT_LIMIT: usize = 30;
/// Longer than this, it is a file or a log, not something to keep here.
pub const MAX_LENGTH: usize = 50_000;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Clip {
    pub id: u64,
    pub text: String,
    /// Milliseconds since 1970.
    pub date: u64,
}

/// A copy worth listing: trimmed, not empty, not a whole file.
pub fn usable(raw: &str) -> Option<String> {
    let text = raw.trim();
    (!text.is_empty() && text.chars().count() <= MAX_LENGTH).then(|| text.to_string())
}

/// Newest first, the same text only once, at most RECENT_LIMIT.
pub fn push_recent(recent: &mut Vec<Clip>, clip: Clip) {
    recent.retain(|c| c.text != clip.text);
    recent.insert(0, clip);
    recent.truncate(RECENT_LIMIT);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clip(id: u64, text: &str) -> Clip {
        Clip { id, text: text.into(), date: id }
    }

    #[test]
    fn usable_trims_and_skips_empty() {
        assert_eq!(usable("  hi \n"), Some("hi".into()));
        assert_eq!(usable("   \n"), None);
    }

    #[test]
    fn usable_skips_very_long_text() {
        assert!(usable(&"a".repeat(MAX_LENGTH)).is_some());
        assert!(usable(&"a".repeat(MAX_LENGTH + 1)).is_none());
    }

    #[test]
    fn usable_counts_characters_not_bytes() {
        assert!(usable(&"é".repeat(MAX_LENGTH)).is_some());
    }

    #[test]
    fn push_recent_puts_newest_first_and_drops_duplicates() {
        let mut v = vec![];
        push_recent(&mut v, clip(1, "a"));
        push_recent(&mut v, clip(2, "b"));
        push_recent(&mut v, clip(3, "a"));
        assert_eq!(v.iter().map(|c| c.text.as_str()).collect::<Vec<_>>(), ["a", "b"]);
        assert_eq!(v[0].id, 3);
    }

    #[test]
    fn push_recent_keeps_at_most_the_limit() {
        let mut v = vec![];
        for i in 0..(RECENT_LIMIT as u64 + 5) {
            push_recent(&mut v, clip(i, &format!("t{i}")));
        }
        assert_eq!(v.len(), RECENT_LIMIT);
        assert_eq!(v[0].text, format!("t{}", RECENT_LIMIT as u64 + 4));
    }
}
