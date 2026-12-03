//! Film Looks on the camera (`/v1/looks`) and in the official catalog.
//!
//! Kept free of NSH so unit tests run without an engine. The camera list
//! (`camera`) has the shapes of the wire contract (`grkit_protocol::looks`);
//! the catalog (`catalog`) has the shapes of the site
//! (`site::CATALOG_SCHEMA`). `naming` names and identifies imported Looks.

mod camera;
mod catalog;
mod naming;

pub use camera::{
    CoverGroup, Look, LookChange, LookError, LooksSnapshot, MoveOff, Removal, RemovalPlace,
    USES_NAMED, move_shown, parse_looks, use_labels,
};
pub use catalog::{Catalog, CatalogLook, parse_catalog};
/// The longest effect ID, and the longest Look name that the camera menu
/// shows.
pub use grkit_core::effects::{ID_MAX, NAME_MAX};
pub use grkit_protocol::looks::{LookEdit, LookSource, LookUse, PendingChange};
pub use naming::{import_id, name_from_file, valid_name};

/// The ID prefix of Looks imported on a phone; no catalog ID starts with it.
pub const IMPORT_PREFIX: &str = "lut-";

/// The film family of a catalog Look, in the order the catalog lists them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LookGroup {
    Negative,
    Slide,
    Cinema,
    Instant,
    Mono,
}

impl LookGroup {
    pub const ORDER: [LookGroup; 5] = [
        LookGroup::Negative,
        LookGroup::Slide,
        LookGroup::Cinema,
        LookGroup::Instant,
        LookGroup::Mono,
    ];

    /// String key of the group's label (`strings.rs`).
    pub fn label_key(self) -> &'static str {
        match self {
            LookGroup::Negative => "looks.group.negative",
            LookGroup::Slide => "looks.group.slide",
            LookGroup::Cinema => "looks.group.cinema",
            LookGroup::Instant => "looks.group.instant",
            LookGroup::Mono => "looks.filter.mono",
        }
    }

    pub fn monochrome(self) -> bool {
        self == LookGroup::Mono
    }

    /// The group that the site's catalog names (`effectGroups.ts`).
    fn from_site(name: &str) -> Option<Self> {
        match name {
            "negative" => Some(LookGroup::Negative),
            "slide" => Some(LookGroup::Slide),
            "cinema" => Some(LookGroup::Cinema),
            "instant" => Some(LookGroup::Instant),
            "mono" => Some(LookGroup::Mono),
            _ => None,
        }
    }
}

/// The catalog filter of the All Looks list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LookFilter {
    All,
    Color,
    Mono,
}

impl LookFilter {
    pub fn accepts(self, group: LookGroup) -> bool {
        match self {
            LookFilter::All => true,
            LookFilter::Color => !group.monochrome(),
            LookFilter::Mono => group.monochrome(),
        }
    }
}

/// Groups of the official Looks (the site's `effectGroups.ts`), for a
/// catalog entry without its group and for a Look on the camera.
const GROUPS: &[(&str, LookGroup)] = &[
    ("aerocolor-iv-v1", LookGroup::Negative),
    ("c200-premier-v1", LookGroup::Negative),
    ("ektar-100-edge-v1", LookGroup::Negative),
    ("fuji-160c-v1", LookGroup::Negative),
    ("gold-200-premier-v1", LookGroup::Negative),
    ("portra-160-endura-v1", LookGroup::Negative),
    ("portra-160-vc-v1", LookGroup::Negative),
    ("portra-400-endura-v1", LookGroup::Negative),
    ("portra-800-endura-v1", LookGroup::Negative),
    ("portra-800-push1-v1", LookGroup::Negative),
    ("portra-800-push2-v1", LookGroup::Negative),
    ("pro-400h-crystal-v1", LookGroup::Negative),
    ("ultramax-400-ultra-v1", LookGroup::Negative),
    ("vista-200-v1", LookGroup::Negative),
    ("xtra-400-crystal-v1", LookGroup::Negative),
    ("astia-100f-v1", LookGroup::Slide),
    ("ektachrome-e100-v1", LookGroup::Slide),
    ("kodachrome-64-v1", LookGroup::Slide),
    ("precisa-100-v1", LookGroup::Slide),
    ("provia-100f-v1", LookGroup::Slide),
    ("velvia-100-v1", LookGroup::Slide),
    ("eterna-500t-3523xd-v1", LookGroup::Cinema),
    ("verita-200d-2383-v1", LookGroup::Cinema),
    ("vision3-200t-2393-v1", LookGroup::Cinema),
    ("vision3-250d-2383-v1", LookGroup::Cinema),
    ("vision3-50d-2383-v1", LookGroup::Cinema),
    ("vision3-500t-supra-v1", LookGroup::Cinema),
    ("instax-v1", LookGroup::Instant),
    ("delta-100-v1", LookGroup::Mono),
    ("double-x-5222-mono-v1", LookGroup::Mono),
    ("hp5-plus-400-mono-v1", LookGroup::Mono),
    ("neopan-acros-100-v1", LookGroup::Mono),
    ("red-filter-mono-v1", LookGroup::Mono),
    ("t-max-400-v1", LookGroup::Mono),
    ("trix-400-mono-v1", LookGroup::Mono),
    ("xp2-super-v1", LookGroup::Mono),
];

/// The group of a Look. An unknown ID falls back to color negative or B&W.
pub fn group_of(id: &str, monochrome: bool) -> LookGroup {
    GROUPS
        .iter()
        .find(|(known, _)| *known == id)
        .map(|(_, group)| *group)
        .unwrap_or(if monochrome {
            LookGroup::Mono
        } else {
            LookGroup::Negative
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_fall_back_by_monochrome() {
        assert_eq!(group_of("velvia-100-v1", false), LookGroup::Slide);
        assert_eq!(group_of("lut-x", true), LookGroup::Mono);
        assert_eq!(group_of("lut-x", false), LookGroup::Negative);
        assert!(LookFilter::Color.accepts(LookGroup::Cinema));
        assert!(!LookFilter::Color.accepts(LookGroup::Mono));
    }
}
