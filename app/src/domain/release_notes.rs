//! Which release notes the Updates page shows. The notes come with
//! the release index, newest version first, in English.

pub use grkit_core::release_index::VersionNotes;
use grkit_core::release_index::semver;

use super::{CameraModel, version_at_least};

/// Items shown before "Show All".
pub const FOLDED_ITEMS: usize = 3;

/// The items of `version`, empty when the index has none.
pub fn items_of(notes: &[VersionNotes], version: &str) -> Vec<String> {
    notes
        .iter()
        .find(|n| n.version == version)
        .map(|n| n.items.clone())
        .unwrap_or_default()
}

/// The items of every version after `installed` up to `version`, newest
/// version first; of `version` alone when the installed one is unknown.
pub fn items_since(notes: &[VersionNotes], installed: &str, version: &str) -> Vec<String> {
    if installed.is_empty() {
        return items_of(notes, version);
    }
    history(notes)
        .into_iter()
        .filter(|n| version_at_least(version, &n.version))
        .filter(|n| !version_at_least(installed, &n.version))
        .flat_map(|n| n.items)
        .collect()
}

/// `items` with those that name only other cameras after the rest, so that
/// the folded notes show what `model` gets. None is left out: an item can
/// name one camera for a part of its change.
pub fn own_items_first(mut items: Vec<String>, model: CameraModel) -> Vec<String> {
    items.sort_by_key(|item| names_only_others(item, model));
    items
}

/// Whether `item` names cameras and none is of the generation of `model`.
fn names_only_others(item: &str, model: CameraModel) -> bool {
    let words: Vec<&str> = item
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect();
    let mut named = words
        .windows(2)
        .filter(|pair| pair[0] == "GR")
        .filter_map(|pair| match pair[1] {
            "III" | "IIIx" => Some(false),
            "IV" => Some(true),
            _ => None,
        })
        .peekable();
    named.peek().is_some() && named.all(|gr4| gr4 != (model == CameraModel::Gr4))
}

/// Every version with notes, newest first.
pub fn history(notes: &[VersionNotes]) -> Vec<VersionNotes> {
    let mut all: Vec<VersionNotes> = notes
        .iter()
        .filter(|n| !n.items.is_empty())
        .cloned()
        .collect();
    all.sort_by_key(|n| std::cmp::Reverse(semver(&n.version)));
    all
}

/// The first `limit` items, and whether some are left out.
pub fn fold(items: &[String], limit: usize) -> (&[String], bool) {
    (&items[..items.len().min(limit)], items.len() > limit)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn notes(version: &str, count: usize) -> VersionNotes {
        VersionNotes {
            version: version.into(),
            items: (0..count).map(|i| format!("{version} #{i}")).collect(),
        }
    }

    #[test]
    fn history_is_newest_first_without_empty_versions() {
        let all = [
            notes("1.6.2", 1),
            notes("1.7.0", 1),
            notes("1.6.10", 1),
            notes("1.6.9", 0),
        ];
        let versions: Vec<_> = history(&all).into_iter().map(|n| n.version).collect();
        assert_eq!(versions, ["1.7.0", "1.6.10", "1.6.2"]);
        assert_eq!(items_of(&all, "1.6.2"), ["1.6.2 #0"]);
        assert!(items_of(&all, "1.5.0").is_empty());
    }

    #[test]
    fn an_update_lists_every_version_after_the_installed_one() {
        let all = [notes("1.8.0", 1), notes("1.8.1", 2), notes("1.7.5", 1)];
        assert_eq!(
            items_since(&all, "1.7.5", "1.8.1"),
            ["1.8.1 #0", "1.8.1 #1", "1.8.0 #0"]
        );
        assert_eq!(items_since(&all, "1.7.5", "1.8.0"), ["1.8.0 #0"]);
        assert_eq!(items_since(&all, "", "1.8.0"), ["1.8.0 #0"]);
    }

    #[test]
    fn items_of_other_cameras_come_last() {
        let items: Vec<String> = [
            "Flash on GR IV adds a row.",
            "Recipes in ADJ.",
            "Flash on GR III and GR IIIx adds a row.",
            "Snap on GR IIIx and GR IV.",
        ]
        .map(String::from)
        .into();
        let order = |model| {
            own_items_first(items.clone(), model)
                .iter()
                .map(|item| items.iter().position(|i| i == item).unwrap())
                .collect::<Vec<_>>()
        };
        assert_eq!(order(CameraModel::Gr3), [1, 2, 3, 0]);
        assert_eq!(order(CameraModel::Gr3x), [1, 2, 3, 0]);
        assert_eq!(order(CameraModel::Gr4), [0, 1, 3, 2]);
    }

    #[test]
    fn fold_keeps_the_first_items() {
        let items = notes("1.7.0", 5).items;
        assert_eq!(fold(&items, FOLDED_ITEMS), (&items[..3], true));
        assert_eq!(fold(&items[..3], FOLDED_ITEMS), (&items[..3], false));
    }
}
