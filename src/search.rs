use crate::catalog::Catalog;
use crate::model::Setting;

/// Small ranked fuzzy search over title / keywords / category / id.
/// No search-engine crate: the catalog is tiny, this runs in microseconds.
pub fn search<'a>(catalog: &'a Catalog, query: &str) -> Vec<&'a Setting> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return catalog.settings.iter().collect();
    }
    let terms: Vec<&str> = q.split_whitespace().collect();
    let mut scored: Vec<(i64, usize, &Setting)> = catalog
        .settings
        .iter()
        .enumerate()
        .filter_map(|(i, s)| score(s, &q, &terms).map(|sc| (sc, i, s)))
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    scored.into_iter().map(|(_, _, s)| s).collect()
}

fn score(s: &Setting, q: &str, terms: &[&str]) -> Option<i64> {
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
    // Every term must match somewhere (AND semantics), scored by best field.
    for term in terms {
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
        if best == 0 && is_subsequence(term, &title) {
            best = 10;
        }
        if best == 0 {
            return None;
        }
        total += best;
    }
    Some(total)
}

/// Fuzzy fallback: all chars of `needle` appear in order in `haystack`.
fn is_subsequence(needle: &str, haystack: &str) -> bool {
    let mut chars = haystack.chars();
    needle.chars().all(|c| chars.any(|h| h == c))
}
