use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU32, Ordering};

/// Compact shared note model used by both Rust UI experiments.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Note {
    pub id: String,
    pub title: String,
    pub body: String,
    pub category: String,
    pub updated_at: i64,
    pub pinned: bool,
}

impl Note {
    pub fn new(title: impl Into<String>, category: impl Into<String>) -> Self {
        Self {
            id: new_id(),
            title: title.into(),
            body: String::new(),
            category: category.into(),
            updated_at: now_ms(),
            pinned: false,
        }
    }
}

pub fn now_ms() -> i64 {
    #[cfg(target_arch = "wasm32")]
    {
        js_sys::Date::now() as i64
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as i64
    }
}

/// Unique, opaque note id: `<time-ms hex>-<random hex>-<counter hex>`.
///
/// This replaces the `uuid` crate: `uuid` v4 does not build on
/// `wasm32-unknown-unknown` without extra features and pulls in `getrandom`,
/// which costs binary size. Ids only need to be unique inside one browser's
/// LocalStorage, and existing stored ids (UUID strings) stay valid.
pub fn new_id() -> String {
    static COUNTER: AtomicU32 = AtomicU32::new(0);
    let seq = COUNTER.fetch_add(1, Ordering::Relaxed);

    #[cfg(target_arch = "wasm32")]
    let rand = (js_sys::Math::random() * 4_294_967_296.0) as u32;
    #[cfg(not(target_arch = "wasm32"))]
    let rand = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .subsec_nanos();

    format!("{:x}-{:08x}-{:x}", now_ms(), rand, seq)
}

/// Case-insensitive substring test that does not allocate for ASCII queries.
/// `needle_lower` must already be lowercased.
pub fn contains_ci(haystack: &str, needle_lower: &str) -> bool {
    if needle_lower.is_empty() {
        return true;
    }
    if needle_lower.is_ascii() {
        // Bytes of a multi-byte UTF-8 char are all >= 0x80, so they can never
        // equal an ASCII needle byte: a byte-wise window match is exact.
        let n = needle_lower.as_bytes();
        haystack
            .as_bytes()
            .windows(n.len())
            .any(|w| w.eq_ignore_ascii_case(n))
    } else {
        haystack.to_lowercase().contains(needle_lower)
    }
}

/// One-pass case-insensitive filtering. Returns indices into `notes` so
/// callers never clone note contents. The query is lowercased once and the
/// notes are searched without allocating (for ASCII queries).
pub fn matching_indices(notes: &[Note], query: &str, category: &str) -> Vec<usize> {
    let q = query.trim().to_lowercase();
    notes
        .iter()
        .enumerate()
        .filter_map(|(i, n)| {
            let category_ok = category == "All notes" || n.category == category;
            let text_ok = q.is_empty() || contains_ci(&n.title, &q) || contains_ci(&n.body, &q);
            (category_ok && text_ok).then_some(i)
        })
        .collect()
}

/// Matching notes in display order: pinned first, then most recently edited.
/// O(n log n) in the number of matches (the old UI re-scanned the whole list
/// for every comparison, which was O(n^2)).
pub fn visible_indices(notes: &[Note], query: &str, category: &str) -> Vec<usize> {
    let mut idx = matching_indices(notes, query, category);
    idx.sort_by(|&a, &b| {
        let (a, b) = (&notes[a], &notes[b]);
        b.pinned
            .cmp(&a.pinned)
            .then_with(|| b.updated_at.cmp(&a.updated_at))
    });
    idx
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(title: &str, body: &str, cat: &str, at: i64, pinned: bool) -> Note {
        Note {
            id: new_id(),
            title: title.into(),
            body: body.into(),
            category: cat.into(),
            updated_at: at,
            pinned,
        }
    }

    #[test]
    fn ids_are_unique() {
        let ids: std::collections::HashSet<_> = (0..10_000).map(|_| new_id()).collect();
        assert_eq!(ids.len(), 10_000);
    }

    #[test]
    fn contains_ci_ascii_and_unicode() {
        assert!(contains_ci("Hello World", "lo wo"));
        assert!(!contains_ci("Hello", "xyz"));
        assert!(contains_ci("anything", ""));
        assert!(!contains_ci("ab", "abc"));
        assert!(contains_ci("Crème Brûlée", "brûlée"));
        assert!(contains_ci("日本語ノート", "ノート"));
        // ASCII needle must not false-match inside multi-byte chars.
        assert!(!contains_ci("日本語", "a"));
    }

    #[test]
    fn filters_by_category_and_text() {
        let n = vec![
            note("Alpha", "first body", "Work", 1, false),
            note("Beta", "SECOND body", "Personal", 2, false),
        ];
        assert_eq!(matching_indices(&n, "", "All notes"), vec![0, 1]);
        assert_eq!(matching_indices(&n, "second", "All notes"), vec![1]);
        assert_eq!(matching_indices(&n, "  ALPHA ", "Work"), vec![0]);
        assert!(matching_indices(&n, "alpha", "Personal").is_empty());
    }

    #[test]
    fn pinned_first_then_recent() {
        let n = vec![
            note("old", "", "Work", 1, false),
            note("new", "", "Work", 9, false),
            note("pin", "", "Work", 5, true),
        ];
        assert_eq!(visible_indices(&n, "", "All notes"), vec![2, 1, 0]);
    }
}
