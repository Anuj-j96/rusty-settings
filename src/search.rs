use crate::catalog::Catalog;
use crate::model::Setting;

/// Small ranked fuzzy search over title / keywords / category / id.
/// No search-engine crate: the catalog is tiny, this runs in microseconds.
///
/// People do not search in Windows' words. They type "close lid",
/// "stop apps tracking me" or "shut laptop cover", so the search speaks
/// user first: stopwords are dropped, every term expands through a
/// synonym table, small typos still match, and `related` suggests the
/// closest settings when a query matches little or nothing.
pub fn search<'a>(catalog: &'a Catalog, query: &str) -> Vec<&'a Setting> {
    let terms = query_terms(query);
    if terms.is_empty() {
        return catalog.settings.iter().collect();
    }
    let q = query.trim().to_lowercase();
    let mut scored: Vec<(i64, usize, &Setting)> = catalog
        .settings
        .iter()
        .enumerate()
        .filter_map(|(i, s)| score(s, &q, &terms, true).map(|sc| (sc, i, s)))
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    scored.into_iter().map(|(_, _, s)| s).collect()
}

/// Closest settings for a query, even when not every word matches
/// (OR semantics). The UI shows these as "Related - you might mean"
/// under thin or empty results, so a search never dead-ends.
pub fn related<'a>(catalog: &'a Catalog, query: &str, limit: usize) -> Vec<&'a Setting> {
    let terms = query_terms(query);
    if terms.is_empty() {
        return Vec::new();
    }
    let q = query.trim().to_lowercase();
    let mut scored: Vec<(i64, usize, &Setting)> = catalog
        .settings
        .iter()
        .enumerate()
        .filter_map(|(i, s)| score(s, &q, &terms, false).map(|sc| (sc, i, s)))
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    scored.into_iter().take(limit).map(|(_, _, s)| s).collect()
}

/// Words that carry no setting meaning: "how do I stop apps tracking
/// me" searches for stop + apps + tracking.
const STOPWORDS: &[&str] = &[
    "a", "an", "the", "to", "of", "for", "in", "on", "my", "me", "i", "how", "do", "does", "can",
    "please", "is", "it", "and", "or", "with", "when", "make", "set", "setting", "settings",
    "windows", "option", "options",
];

fn query_terms(query: &str) -> Vec<String> {
    let terms: Vec<String> = query
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric() && c != '-')
        .filter(|t| !t.is_empty() && !STOPWORDS.contains(t))
        .map(str::to_string)
        .collect();
    if terms.is_empty() && !query.trim().is_empty() {
        // A query of only stopwords ("windows settings") still searches.
        return query
            .to_lowercase()
            .split_whitespace()
            .map(str::to_string)
            .collect();
    }
    terms
}

/// User word -> catalog words. Each group is mutual: any word in the
/// group also matches the others, at a lower score than an exact hit.
const SYNONYMS: &[&[&str]] = &[
    &[
        "lid",
        "cover",
        "close",
        "shut",
        "laptop",
        "sleep",
        "hibernate",
        "awake",
    ],
    &["dark", "night", "black", "theme", "appearance", "light"],
    &[
        "wifi", "wi-fi", "wireless", "internet", "network", "ssid", "hotspot",
    ],
    &[
        "bluetooth",
        "pair",
        "pairing",
        "headphones",
        "earbuds",
        "airpods",
    ],
    &[
        "volume",
        "sound",
        "audio",
        "speaker",
        "speakers",
        "headphones",
        "mute",
    ],
    &["mic", "microphone", "voice", "recording"],
    &["camera", "webcam", "video"],
    &["brightness", "display", "screen", "monitor", "dim"],
    &[
        "privacy",
        "tracking",
        "track",
        "ads",
        "advertising",
        "telemetry",
        "copilot",
        "recall",
    ],
    &[
        "stop", "disable", "block", "off", "prevent", "remove", "hide",
    ],
    &[
        "battery",
        "power",
        "sleep",
        "hibernate",
        "saver",
        "charge",
        "charging",
    ],
    &["taskbar", "dock", "tray", "clock"],
    &["start", "menu", "launcher", "search"],
    &[
        "explorer",
        "files",
        "file",
        "folder",
        "extensions",
        "hidden",
    ],
    &[
        "notification",
        "notifications",
        "alerts",
        "focus",
        "disturb",
        "banner",
    ],
    &[
        "mouse", "cursor", "pointer", "scroll", "touchpad", "trackpad",
    ],
    &["keyboard", "typing", "autocorrect", "keys", "shortcut"],
    &["update", "updates", "upgrade", "patch"],
    &[
        "app",
        "apps",
        "application",
        "applications",
        "program",
        "programs",
    ],
    &["clipboard", "copy", "paste", "history"],
    &["lock", "password", "pin", "signin", "sign-in", "login"],
    &["game", "gaming", "fps", "xbox"],
    &[
        "accessibility",
        "magnifier",
        "narrator",
        "contrast",
        "captions",
    ],
    &[
        "transparent",
        "transparency",
        "acrylic",
        "mica",
        "blur",
        "glass",
    ],
    &["wallpaper", "background", "desktop", "icons"],
    &["screenshot", "screenshots", "capture", "snip"],
    &[
        "performance",
        "fast",
        "speed",
        "lag",
        "animations",
        "effects",
    ],
    &["location", "gps", "maps"],
    &["language", "region", "locale"],
    &["storage", "disk", "space", "cleanup", "clean"],
];

fn expansions(term: &str) -> Vec<&str> {
    let mut out = vec![term];
    for group in SYNONYMS {
        if group.contains(&term) {
            for word in *group {
                if !out.contains(word) {
                    out.push(word);
                }
            }
        }
    }
    out
}

fn score(s: &Setting, q: &str, terms: &[String], all_terms: bool) -> Option<i64> {
    let title = s.title.to_lowercase();
    let id = s.id.to_lowercase();
    let category = s.category.to_lowercase();
    let keywords: Vec<String> = s.keywords.iter().map(|k| k.to_lowercase()).collect();
    let description = s.description.to_lowercase();

    let mut total: i64 = 0;
    // Whole-query bonuses.
    if title == q {
        total += 1000;
    } else if title.starts_with(q) {
        total += 500;
    } else if title.contains(q) {
        total += 300;
    }
    if keywords.iter().any(|k| k == q) {
        total += 400;
    }
    // Every term must match somewhere (AND semantics) for `search`,
    // scored by best field; `related` keeps partial matches.
    let mut matched = 0usize;
    for term in terms {
        let best = term_score(term, &title, &id, &category, &keywords, &description);
        if best == 0 {
            if all_terms {
                return None;
            }
        } else {
            matched += 1;
            total += best;
        }
    }
    if matched == 0 {
        return None;
    }
    // A related hit matching more of the query outranks one strong word.
    if !all_terms {
        total += (matched as i64) * 150;
    }
    Some(total)
}

fn term_score(
    term: &str,
    title: &str,
    id: &str,
    category: &str,
    keywords: &[String],
    description: &str,
) -> i64 {
    let mut best = field_score(term, title, id, category, keywords, description);
    if best >= 90 {
        return best;
    }
    // Synonym hits count, but never outrank the word the user typed.
    for alt in expansions(term).into_iter().skip(1) {
        best = best.max(field_score(alt, title, id, category, keywords, description) * 7 / 10);
    }
    if best == 0 {
        // Typo tolerance: "bluetoth", "brightnes", "notifcations".
        let words = title
            .split(|c: char| !c.is_alphanumeric())
            .chain(keywords.iter().flat_map(|k| k.split_whitespace()));
        if words.into_iter().any(|w| near(term, w)) {
            best = 45;
        } else if is_subsequence(term, title) {
            best = 10;
        }
    }
    best
}

fn field_score(
    term: &str,
    title: &str,
    id: &str,
    category: &str,
    keywords: &[String],
    description: &str,
) -> i64 {
    let mut best = 0i64;
    if title.contains(term) {
        best = best.max(100);
    }
    if keywords.iter().any(|k| k == term) {
        best = best.max(90);
    } else if keywords.iter().any(|k| k.contains(term)) {
        best = best.max(60);
    }
    if id.contains(term) {
        best = best.max(50);
    }
    if category.contains(term) {
        best = best.max(40);
    }
    if description.contains(term) {
        best = best.max(20);
    }
    best
}

/// Edit distance 1 (2 for long words): one typo still finds the setting.
fn near(a: &str, b: &str) -> bool {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    if a.len() < 4 || b.len() < 4 {
        return false;
    }
    let limit = if a.len() >= 8 { 2 } else { 1 };
    if a.len().abs_diff(b.len()) > limit {
        return false;
    }
    // Bounded Levenshtein: catalog words are short, this stays cheap.
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut cur = vec![i + 1];
        for (j, cb) in b.iter().enumerate() {
            cur.push(
                (prev[j] + usize::from(ca != cb))
                    .min(prev[j + 1] + 1)
                    .min(cur[j] + 1),
            );
        }
        if cur.iter().min().copied().unwrap_or(usize::MAX) > limit {
            return false;
        }
        prev = cur;
    }
    prev[b.len()] <= limit
}

/// Fuzzy fallback: all chars of `needle` appear in order in `haystack`.
fn is_subsequence(needle: &str, haystack: &str) -> bool {
    let mut chars = haystack.chars();
    needle.chars().all(|c| chars.any(|h| h == c))
}
