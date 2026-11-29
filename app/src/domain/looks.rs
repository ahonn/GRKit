//! Film Looks on the camera (`/v1/looks`) and in the official catalog.
//!
//! Kept free of NSH so unit tests run without an engine. The camera list
//! has the shapes of the wire contract (`grkit_protocol::looks`); the
//! catalog has the shapes of the site (`site::CATALOG_SCHEMA`).

use std::collections::BTreeSet;

use grkit_core::cover::{Cover, Film, Scheme};
/// The longest effect ID, and the longest Look name that the camera menu
/// shows.
pub use grkit_core::effects::{ID_MAX, NAME_MAX};
use grkit_protocol::looks as wire;
pub use grkit_protocol::looks::{LookEdit, LookSource, LookUse, PendingChange};
use serde::Deserialize;

use super::service::{ProblemCode, ServiceError, problem_detail};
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
            LookGroup::Mono => "looks.group.mono",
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
    ("portra-160-vc-v1", LookGroup::Negative),
    ("portra-400-endura-v1", LookGroup::Negative),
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
    ("vision3-250d-2383-v1", LookGroup::Cinema),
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

/// One Look on the card, with its runtime state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Look {
    pub id: String,
    pub name: String,
    pub content_hash: String,
    /// Shown in the camera menu.
    pub enabled: bool,
    /// Position in the camera menu, from 0.
    pub position: usize,
    pub source: LookSource,
    /// Loaded by the runtime (at most `max_loaded` are).
    pub loaded: bool,
    /// The Look in use.
    pub selected: bool,
    /// The number of recipes and mode-dial sets that use the Look.
    pub used_by: usize,
    /// Where the first of them are, as the camera names them.
    pub uses: Vec<LookUse>,
    /// The change that waits for the next start of the camera.
    pub pending: Option<PendingChange>,
    /// What the phone changed since the camera started, which names the
    /// pending change.
    pub edits: Vec<LookEdit>,
    /// The cover that draws the icon of the file, when the camera knows it.
    pub cover: Option<Cover>,
    /// For a built-in Look, the cover that the scheme of the card gives it.
    pub default_cover: Option<Cover>,
    /// On the card only: the camera does not load it.
    pub stored: bool,
}

/// How many uses the message that blocks a delete names.
pub const USES_NAMED: usize = 3;

/// What blocks the delete of `look`: the names of its uses, at most
/// `USES_NAMED`, and how many more there are. `recipe` and `dial` turn a
/// recipe name or a dial mode into its label.
pub fn use_labels(
    look: &Look,
    recipe: impl Fn(&str) -> String,
    dial: impl Fn(u32) -> String,
) -> (Vec<String>, usize) {
    let named: Vec<String> = look
        .uses
        .iter()
        .filter_map(|use_| match use_ {
            LookUse::Recipe { name, number, .. } => Some(recipe(&match name {
                Some(name) => name.clone(),
                None if *number > 0 => format!("{} {number}", look.name),
                None => look.name.clone(),
            })),
            LookUse::Dial { mode } => Some(dial(*mode)),
            LookUse::Unknown => None,
        })
        .take(USES_NAMED)
        .collect();
    let more = look.used_by.saturating_sub(named.len());
    (named, more)
}

/// A group of built-in Looks whose covers reset together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoverGroup {
    Color,
    Mono,
}

impl CoverGroup {
    /// The id of the API.
    pub fn id(self) -> &'static str {
        match self {
            CoverGroup::Color => "color",
            CoverGroup::Mono => "mono",
        }
    }
}

/// What deleting a Look takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Removal {
    /// Recipes or dial modes use it: it cannot go.
    Blocked,
    Delete {
        /// Where it leaves from, which the question names.
        from: RemovalPlace,
        /// The Look in use: the camera switches to Off with it.
        active_off: bool,
        /// Of an imported Look, whether the phone keeps a copy of it; a
        /// copy can be saved first. `None` for a built-in Look.
        phone_copy: Option<bool>,
    },
}

/// Where a deleted Look leaves from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RemovalPlace {
    /// It is the Look in use.
    InUse,
    /// The card only: it is off the camera.
    Card,
    /// The camera.
    Camera,
}

/// What moving a Look off the camera, to the card only, takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveOff {
    /// Nothing uses it: it moves at once.
    Now,
    /// Ask first: recipes or dial modes use it (`used`), or it is the Look
    /// in use, which the camera then switches to Off (`active_off`).
    Ask { used: bool, active_off: bool },
}

impl Look {
    /// What deleting it takes; `phone_copy`: the phone keeps its file.
    pub fn removal(&self, phone_copy: bool) -> Removal {
        if self.used_by != 0 {
            return Removal::Blocked;
        }
        let from = if self.selected {
            RemovalPlace::InUse
        } else if self.stored {
            RemovalPlace::Card
        } else {
            RemovalPlace::Camera
        };
        Removal::Delete {
            from,
            active_off: self.selected,
            phone_copy: crate::domain::share::is_imported(&self.id).then_some(phone_copy),
        }
    }

    /// What moving it to the card only takes.
    pub fn move_off(&self) -> MoveOff {
        if self.used_by == 0 && !self.selected {
            MoveOff::Now
        } else {
            MoveOff::Ask {
                used: self.used_by != 0,
                active_off: self.selected,
            }
        }
    }

    /// Phone-made and official Looks change their name and cover. The
    /// camera refuses changes to a Look of unknown source.
    pub fn editable(&self) -> bool {
        self.source != LookSource::Unknown
    }

    /// The cover the phone shows: the camera's, else the default cover of
    /// the name.
    pub fn shown_cover(&self) -> Cover {
        self.cover
            .clone()
            .unwrap_or_else(|| Cover::for_name(&self.name))
    }

    /// The group of a built-in Look: a native look is a color Look.
    pub fn cover_group(&self) -> CoverGroup {
        match self.source == LookSource::Official && group_of(&self.id, false).monochrome() {
            true => CoverGroup::Mono,
            false => CoverGroup::Color,
        }
    }

    /// A built-in Look with a cover that is neither of the variants of its
    /// base cover. The default cover is one of them; base covers have no
    /// colors, so the default cover without colors is the base cover.
    pub fn individual_cover(&self) -> bool {
        let (Some(cover), Some(default)) = (&self.cover, &self.default_cover) else {
            return false;
        };
        let base = match default {
            Cover::Film(film) => Cover::Film(Film {
                colors: None,
                ..film.clone()
            }),
            label => label.clone(),
        };
        base.variant_of(cover).is_none()
    }

    /// The camera lists the Look, so it can show or hide it at once.
    pub fn listed(&self) -> bool {
        self.pending != Some(PendingChange::Add)
    }
}

/// The camera's Looks, in camera menu order, and the Looks on the card only.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LooksSnapshot {
    pub looks: Vec<Look>,
    /// The Looks on the card only, by name.
    pub stored: Vec<Look>,
    /// The most Looks that the camera holds, or None for a camera that keeps
    /// no Looks on the card only.
    pub max_camera: Option<usize>,
    pub loaded: usize,
    pub max_loaded: usize,
    pub max_listed: usize,
    pub boot_id: String,
    pub card_id: String,
    /// The color scheme of the covers of the official Looks on the card.
    pub official_covers: Scheme,
}

impl LooksSnapshot {
    /// Give each Look that came without a cover the cover that `catalog`
    /// gives its ID. A card without the signed release statement, such as
    /// one that a site package made, names no built-in Look, so the camera
    /// sends no cover for them.
    pub fn with_catalog_covers(mut self, catalog: impl Fn(&str) -> Option<Cover>) -> Self {
        for look in self.looks.iter_mut().chain(&mut self.stored) {
            if look.cover.is_none() {
                look.cover = catalog(&look.id);
            }
        }
        self
    }

    pub fn get(&self, id: &str) -> Option<&Look> {
        self.looks
            .iter()
            .chain(&self.stored)
            .find(|look| look.id == id)
    }

    /// The camera takes no more Looks: a new one stays on the card only.
    pub fn camera_full(&self) -> bool {
        self.max_camera.is_some_and(|max| self.looks.len() >= max)
    }

    /// How many more Looks the camera takes, when it keeps Looks on the
    /// card only.
    pub fn camera_room(&self) -> Option<usize> {
        self.max_camera
            .map(|max| max.saturating_sub(self.looks.len()))
    }

    pub fn ids(&self) -> Vec<String> {
        self.looks.iter().map(|look| look.id.clone()).collect()
    }

    /// Whether the card has a built-in Look of the color scheme.
    pub fn has_built_in(&self) -> bool {
        self.looks.iter().any(|look| look.default_cover.is_some())
    }

    /// Whether a built-in Look of `group` has an individual cover.
    pub fn has_individual_covers(&self, group: CoverGroup) -> bool {
        self.looks
            .iter()
            .any(|look| look.cover_group() == group && look.individual_cover())
    }

    /// Room for one more enabled Look.
    pub fn has_room(&self) -> bool {
        self.room_problem().is_none()
    }

    /// Why one more Look does not fit: the card holds `max_listed` Looks,
    /// the camera menu shows `max_loaded`. A camera that keeps Looks on the
    /// card only takes each new Look there when it is full.
    pub fn room_problem(&self) -> Option<LookError> {
        if self.max_camera.is_some() {
            None
        } else if self.card_full() {
            Some(LookError::CardFull)
        } else if self.loaded >= self.max_loaded {
            Some(LookError::NoRoom)
        } else {
            None
        }
    }

    /// The card holds as many Looks as the camera lists.
    pub fn card_full(&self) -> bool {
        self.max_camera.is_none() && self.looks.len() >= self.max_listed
    }
}

/// Parse a `GET /v1/looks` body.
pub fn parse_looks(body: &[u8]) -> Result<LooksSnapshot, String> {
    let wire: wire::LookList = serde_json::from_slice(body).map_err(|e| e.to_string())?;
    let look = |look: wire::Look, stored: bool| {
        let (configuration, runtime) = (look.configuration, look.runtime);
        Look {
            id: configuration.id,
            name: configuration.name,
            content_hash: configuration.content_hash,
            enabled: configuration.enabled,
            position: look.position,
            source: runtime.source,
            loaded: runtime.loaded,
            selected: runtime.selected,
            used_by: runtime.used_by,
            uses: runtime.uses,
            pending: runtime.pending,
            edits: runtime.edits,
            // A cover this app cannot read shows as the default one.
            cover: configuration
                .cover
                .and_then(|cover| Cover::from_json(&cover).ok()),
            default_cover: configuration
                .default_cover
                .and_then(|cover| Cover::from_json(&cover).ok()),
            stored,
        }
    };
    let mut looks: Vec<Look> = wire.looks.into_iter().map(|l| look(l, false)).collect();
    looks.sort_by_key(|look| look.position);
    let limits = wire.limits;
    Ok(LooksSnapshot {
        looks,
        stored: wire.stored.into_iter().map(|l| look(l, true)).collect(),
        // Each Look on the camera loads, so the camera takes as many as it
        // both lists and loads.
        max_camera: limits
            .stored_looks
            .map(|_| limits.listed_looks.min(limits.loaded_looks)),
        loaded: wire.counts.loaded,
        max_loaded: limits.loaded_looks,
        max_listed: limits.listed_looks,
        boot_id: wire.boot_id,
        card_id: wire.card_id,
        // A camera before schemes, or an unknown scheme, has gray covers.
        official_covers: wire
            .official_covers
            .as_deref()
            .and_then(Scheme::parse)
            .unwrap_or_default(),
    })
}

/// A change to the camera's Looks, as the phone asks for it. Each one names
/// the camera start that the phone read the Looks in.
#[derive(Clone, Debug, PartialEq)]
pub enum LookChange {
    /// Show or hide a Look in the camera menu.
    Enabled { id: String, enabled: bool },
    /// Make a Look the camera's Film Look, as choosing it in ADJ does.
    Apply { id: String },
    /// Rename an imported Look.
    Rename { id: String, name: String },
    /// Remove a Look. `active_off` switches the camera to Off when it is in
    /// use.
    Delete { id: String, active_off: bool },
    /// Move a Look to the card only (`to_card`), or back to the camera.
    Place {
        id: String,
        to_card: bool,
        active_off: bool,
    },
    /// The complete menu order, by ID.
    Order(Vec<String>),
    /// Add a Look, replace the content of an imported one, or give a Look
    /// another cover. `cover` must draw the icon of `grf`.
    Content {
        id: String,
        grf: Vec<u8>,
        cover: Option<Cover>,
    },
}

/// Why a Looks request failed, in terms the UI explains.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LookError {
    /// The phone lost the camera network.
    ConnectionLost,
    /// The card or runtime is not ready yet.
    NotReady,
    /// The camera shows a GRKit page, which keeps its rows while it shows.
    CameraBusy,
    /// The camera lists the Look only after it starts again.
    RestartRequired,
    /// Only a Look that the camera menu shows can be its Film Look.
    LookOff,
    /// Recipes or dial sets use the Look.
    InUse,
    /// Deleting the Look in use needs the camera to switch to Off.
    ActiveLook,
    /// Official Looks keep their content.
    OfficialReadOnly,
    /// The camera menu shows as many Looks as it can.
    NoRoom,
    /// Another Look has the code of this one, so a recipe of one would
    /// apply the other.
    CodeTaken,
    /// The card holds as many Looks as the camera lists.
    CardFull,
    /// A software update waits on the camera.
    UpdatePending,
    /// Another change is running.
    Busy,
    /// The camera did not answer in time and can still make the change.
    Late,
    /// The Looks on the camera differ from the ones the phone read, as
    /// after a restart of the camera.
    Changed,
    InvalidName,
    NotFound,
    /// The GRKit on the camera has no such request yet: an older build.
    GrkitOld,
    /// The cover list of the card cannot be read or is full: nothing changed.
    CoverLibrary,
    /// The Look file changed, but its cover was not saved.
    CoverNotSaved,
    /// The file is not a LUT or preset the phone can convert.
    ImportFailed(String),
    Service(String),
}

impl LookError {
    /// String keys of the title and body (`strings.rs`).
    pub fn keys(&self) -> (&'static str, &'static str) {
        match self {
            LookError::ConnectionLost => ("looks.error.lost_title", "looks.error.lost_body"),
            LookError::NotReady => ("looks.error.not_ready_title", "looks.error.not_ready_body"),
            LookError::CameraBusy => ("looks.error.camera_title", "looks.error.camera_body"),
            LookError::RestartRequired => ("looks.error.restart_title", "looks.error.restart_body"),
            LookError::LookOff => ("looks.error.off_title", "looks.error.off_body"),
            LookError::InUse => ("looks.error.in_use_title", "looks.error.in_use_body"),
            LookError::ActiveLook => ("looks.error.active_title", "looks.error.active_body"),
            LookError::OfficialReadOnly => {
                ("looks.error.official_title", "looks.error.official_body")
            }
            LookError::NoRoom => ("looks.error.full_title", "looks.error.full_body"),
            LookError::CodeTaken => ("looks.error.code_title", "looks.error.code_body"),
            LookError::CardFull => ("looks.error.card_full_title", "looks.error.card_full_body"),
            LookError::UpdatePending => ("looks.error.pending_title", "looks.error.pending_body"),
            LookError::Busy => ("looks.error.busy_title", "looks.error.busy_body"),
            LookError::Late => ("looks.error.late_title", "looks.error.late_body"),
            LookError::Changed => ("looks.error.changed_title", "looks.error.changed_body"),
            LookError::InvalidName => ("looks.error.name_title", "looks.error.name_body"),
            LookError::NotFound => ("looks.error.gone_title", "looks.error.gone_body"),
            LookError::GrkitOld => ("looks.error.grkit_old_title", "looks.error.grkit_old_body"),
            LookError::CoverLibrary => ("looks.error.cover_title", "looks.error.cover_list_body"),
            LookError::CoverNotSaved => ("looks.error.cover_title", "looks.error.cover_saved_body"),
            LookError::ImportFailed(_) => ("looks.error.import_title", "looks.error.import_body"),
            LookError::Service(_) => ("looks.error.service_title", "looks.error.service_body"),
        }
    }
}

impl From<ServiceError> for LookError {
    fn from(error: ServiceError) -> Self {
        let problem = match error {
            ServiceError::Transport(_) => return LookError::ConnectionLost,
            ServiceError::Decode(detail) => return LookError::Service(detail),
            ServiceError::Problem(problem) => problem,
        };
        match problem.code {
            ProblemCode::DependencyInUse => LookError::InUse,
            ProblemCode::ActiveLook => LookError::ActiveLook,
            ProblemCode::OfficialLookReadOnly => LookError::OfficialReadOnly,
            ProblemCode::LookCapacity => LookError::NoRoom,
            ProblemCode::EffectCodeCollision => LookError::CodeTaken,
            ProblemCode::SoftwarePending => LookError::UpdatePending,
            ProblemCode::CameraBusy => LookError::CameraBusy,
            ProblemCode::RestartRequired => LookError::RestartRequired,
            ProblemCode::LookOff => LookError::LookOff,
            ProblemCode::RuntimeBusy => LookError::Busy,
            ProblemCode::RuntimeLate => LookError::Late,
            // The camera's list moved under the request: read it again.
            ProblemCode::ContextChanged | ProblemCode::RuntimeChanged => LookError::Changed,
            ProblemCode::InvalidName => LookError::InvalidName,
            ProblemCode::LookNotFound => LookError::NotFound,
            // The route itself is missing, not the Look.
            ProblemCode::NotFound => LookError::GrkitOld,
            ProblemCode::CoverLibraryUnavailable => LookError::CoverLibrary,
            ProblemCode::CoverNotSaved => LookError::CoverNotSaved,
            ProblemCode::CardUnavailable
            | ProblemCode::RuntimeUnavailable
            | ProblemCode::RuntimeProtocolUnsupported => LookError::NotReady,
            _ => match problem.status {
                404 => LookError::NotFound,
                503 => LookError::NotReady,
                _ => LookError::Service(problem_detail(&problem)),
            },
        }
    }
}

/// A Look name the camera accepts: 1 to 16 printable ASCII characters
/// without spaces at either end.
pub fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= NAME_MAX
        && name == name.trim()
        && name.bytes().all(|b| (0x20..=0x7e).contains(&b))
}

/// Words of LUT file names that name an encoding or a format, not the look.
fn technical(word: &str) -> bool {
    let w = word.to_ascii_lowercase();
    let w = w.trim_matches(|c: char| !c.is_ascii_alphanumeric());
    matches!(
        w,
        "flog"
            | "f-log"
            | "flog2"
            | "f-log2"
            | "flog2c"
            | "vlog"
            | "v-log"
            | "slog"
            | "slog2"
            | "slog3"
            | "s-log3"
            | "logc"
            | "logc3"
            | "logc4"
            | "log"
            | "to"
            | "bt709"
            | "bt.709"
            | "rec709"
            | "rec.709"
            | "709"
            | "srgb"
            | "p3"
            | "displayp3"
            | "d65"
            | "lut"
            | "luts"
            | "cube"
            | "xmp"
    ) || (w.ends_with("grid") && w[..w.len() - 4].bytes().all(|b| b.is_ascii_digit()))
}

/// A Look name from a file name: the stem without technical words, cut to the
/// whole words that fit 16 characters.
pub fn name_from_file(file: &str) -> String {
    let stem = file.rsplit_once('.').map_or(file, |(stem, _)| stem);
    let words: Vec<String> = stem
        .split(|c: char| c == '_' || c.is_whitespace() || !(c.is_ascii_graphic()))
        .filter(|w| !w.is_empty())
        .map(str::to_owned)
        .collect();
    let kept: Vec<&String> = words.iter().filter(|w| !technical(w)).collect();
    let chosen: Vec<&String> = if kept.is_empty() {
        words.iter().collect()
    } else {
        kept
    };
    let mut text = String::new();
    for word in chosen {
        let next = if text.is_empty() {
            word.clone()
        } else {
            format!("{text} {word}")
        };
        if next.len() > NAME_MAX {
            if text.is_empty() {
                text = word.chars().take(NAME_MAX).collect();
            }
            break;
        }
        text = next;
    }
    let text = text.trim().to_owned();
    if valid_name(&text) {
        text
    } else {
        "Imported Look".into()
    }
}

/// A new Look ID for `name`: `lut-` and the lowercase letters and digits of
/// the name, with a number when the ID is taken. The ID also needs a code of
/// its own (`grkit_core::recipes::effect_code`), apart from the codes of
/// `taken` and of the unlockable looks, and out of the native page of GR IV:
/// recipes name a Look by its code, and the camera service refuses such an ID.
pub fn import_id(name: &str, taken: &BTreeSet<String>) -> String {
    let mut slug = String::new();
    for c in name.to_ascii_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            slug.push(c);
        } else if !slug.ends_with('-') {
            slug.push('-');
        }
    }
    let slug = slug.trim_matches('-');
    let slug = if slug.is_empty() { "look" } else { slug };
    let mut base: String = format!("{IMPORT_PREFIX}{slug}")
        .chars()
        .take(ID_MAX - 3)
        .collect();
    while base.ends_with('-') {
        base.pop();
    }
    let code = grkit_core::recipes::effect_code;
    let unlockable = grkit_core::gr4_looks::LOOKS
        .iter()
        .map(|look| look.effect_id)
        .chain(grkit_core::gr2_looks::TARGETS.iter().map(|(id, _)| *id));
    let codes: BTreeSet<u16> = taken
        .iter()
        .map(String::as_str)
        .chain(unlockable)
        .map(code)
        .collect();
    let free =
        |id: &str| !taken.contains(id) && !codes.contains(&code(id)) && code(id) >> 8 != 0x01;
    let mut id = base.clone();
    let mut number = 2;
    while !free(&id) {
        id = format!("{base}-{number}");
        number += 1;
    }
    id
}

/// The menu order after the shown Look at `from` moves to `to`, both counted
/// among the shown Looks. `looks` is the menu order with each Look's shown
/// state; hidden Looks keep their places.
pub fn move_shown<'a>(
    looks: impl IntoIterator<Item = (&'a str, bool)> + Clone,
    from: usize,
    to: usize,
) -> Vec<String> {
    let mut shown: Vec<&str> = looks
        .clone()
        .into_iter()
        .filter_map(|(id, on)| on.then_some(id))
        .collect();
    super::move_item(&mut shown, from, to);
    let mut shown = shown.into_iter();
    looks
        .into_iter()
        .map(|(id, on)| match on {
            true => shown.next().unwrap_or(id).to_owned(),
            false => id.to_owned(),
        })
        .collect()
}

/// One official Look of the site catalog for a firmware target.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct CatalogLook {
    pub id: String,
    pub name: String,
    pub monochrome: bool,
    /// File name under `effects/<target>/`.
    pub file: String,
    pub sha256: String,
    /// The cover JSON of the Look file, when the Look has a film cover.
    #[serde(default)]
    pub cover: Option<serde_json::Value>,
    /// The Look's preview table under `effects/<target>/`, for the sample
    /// photo (`domain::look_preview`).
    #[serde(default)]
    pub preview: Option<String>,
    /// The film group as the catalog names it ([`CatalogLook::group`]).
    #[serde(default)]
    pub group: Option<String>,
}

impl CatalogLook {
    /// The film group: the catalog's, else the one the app knows for the
    /// ID ([`group_of`]).
    pub fn group(&self) -> LookGroup {
        self.group
            .as_deref()
            .and_then(LookGroup::from_site)
            .unwrap_or_else(|| group_of(&self.id, self.monochrome))
    }

    /// The cover of the catalog, when this app can read it.
    pub fn film_cover(&self) -> Option<Cover> {
        self.cover
            .as_ref()
            .and_then(|cover| Cover::from_json(cover).ok())
    }

    /// The cover the phone shows: the catalog's, else the default one.
    pub fn shown_cover(&self) -> Cover {
        self.film_cover()
            .unwrap_or_else(|| Cover::for_name(&self.name))
    }
}

/// The site catalog of one firmware target.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Catalog {
    pub target: String,
    /// The camera's base gamma: imports fit to it.
    pub base_gamma: Vec<u16>,
    #[serde(rename = "effects")]
    pub looks: Vec<CatalogLook>,
}

/// Parse `effects/<target>/catalog.json`.
pub fn parse_catalog(bytes: &[u8]) -> Result<Catalog, String> {
    #[derive(Deserialize)]
    struct Schema {
        schema: String,
    }
    let schema: Schema = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    if schema.schema != grkit_core::site::CATALOG_SCHEMA {
        return Err(format!("Unsupported catalog schema: {}", schema.schema));
    }
    let catalog: Catalog = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    if catalog.base_gamma.len() != 256 {
        return Err("Catalog base gamma must have 256 values".into());
    }
    for look in &catalog.looks {
        let valid_file = look.file.len() == 12
            && look.file.ends_with(".GRF")
            && look.file[..8].bytes().all(|b| b.is_ascii_hexdigit());
        if !grkit_core::effects::valid_id(&look.id) || !valid_file {
            return Err(format!("Invalid catalog entry: {}", look.id));
        }
    }
    Ok(catalog)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIST: &str = r#"{"looks":[
        {"id":"trix-400-mono-v1","name":"Tri-X 400","contentHash":"b","enabled":true,"position":1,
         "runtime":{"id":"trix-400-mono-v1","source":"official","loaded":true,"selected":false,"usedBy":0,"pending":"update"},
         "cover":{"template":"stack","brand":"Kodak","name":"TRI-X"}},
        {"id":"portra-400-endura-v1","name":"Portra 400","contentHash":"a","enabled":true,"position":0,
         "runtime":{"id":"portra-400-endura-v1","source":"official","loaded":true,"selected":true,"usedBy":1,"pending":null},"cover":null}],
        "counts":{"listed":2,"loaded":2},"limits":{"listedLooks":64,"loadedLooks":40},
        "bootId":"boot","cardId":"card"}"#;

    #[test]
    fn a_look_that_recipes_use_stays_and_the_look_in_use_goes_with_off() {
        let snapshot = parse_looks(LIST.as_bytes()).unwrap();
        let mut in_use = snapshot.get("portra-400-endura-v1").unwrap().clone();
        assert_eq!(in_use.removal(false), Removal::Blocked);
        assert_eq!(
            in_use.move_off(),
            MoveOff::Ask {
                used: true,
                active_off: true
            }
        );
        in_use.used_by = 0;
        assert_eq!(
            in_use.removal(false),
            Removal::Delete {
                from: RemovalPlace::InUse,
                active_off: true,
                phone_copy: None,
            }
        );
        let mut imported = snapshot.get("trix-400-mono-v1").unwrap().clone();
        imported.id = "lut-kodak-gold".into();
        imported.stored = true;
        assert_eq!(imported.move_off(), MoveOff::Now);
        assert_eq!(
            imported.removal(true),
            Removal::Delete {
                from: RemovalPlace::Card,
                active_off: false,
                phone_copy: Some(true),
            }
        );
    }

    #[test]
    fn a_look_of_a_later_grkit_stays_listed() {
        let body = LIST
            .replacen("\"source\":\"official\"", "\"source\":\"later\"", 1)
            .replacen("\"pending\":\"update\"", "\"pending\":\"later\"", 1);
        let snapshot = parse_looks(body.as_bytes()).unwrap();
        let look = snapshot.get("trix-400-mono-v1").unwrap();
        assert_eq!((look.source, look.pending), (LookSource::Unknown, None));
    }

    #[test]
    fn parses_the_service_list_in_menu_order() {
        let snapshot = parse_looks(LIST.as_bytes()).unwrap();
        assert_eq!(snapshot.ids(), ["portra-400-endura-v1", "trix-400-mono-v1"]);
        let portra = snapshot.get("portra-400-endura-v1").unwrap();
        assert!(portra.selected);
        assert_eq!((portra.used_by, portra.pending), (1, None));
        let trix = snapshot.get("trix-400-mono-v1").unwrap();
        assert_eq!(trix.pending, Some(PendingChange::Update));
        assert!(trix.listed());
        assert_eq!(portra.source, LookSource::Official);
        // The phone draws the cover of the camera, else the default one.
        assert_eq!(
            trix.shown_cover().to_json(),
            serde_json::json!({"template": "stack", "brand": "Kodak", "name": "TRI-X"})
        );
        assert_eq!(portra.cover, None);
        assert_eq!(portra.shown_cover(), Cover::for_name("Portra 400"));
        // A Look without a cover takes the catalog's; one with a cover keeps it.
        let box_cover = Cover::for_name("Kodak Portra 400");
        let covered = snapshot
            .clone()
            .with_catalog_covers(|_| Some(box_cover.clone()));
        let portra_covered = covered.get("portra-400-endura-v1").unwrap();
        assert_eq!(portra_covered.shown_cover(), box_cover);
        assert_eq!(covered.get("trix-400-mono-v1").unwrap().cover, trix.cover);
        assert_eq!((snapshot.loaded, snapshot.max_loaded), (2, 40));
        assert_eq!(snapshot.boot_id, "boot");
        assert!(snapshot.has_room());
    }

    #[test]
    fn a_camera_that_keeps_looks_on_the_card_lists_them_apart() {
        let snapshot = parse_looks(LIST.as_bytes()).unwrap();
        assert!(snapshot.stored.is_empty() && snapshot.camera_room().is_none());
        let list = LIST
            .replace(
                r#""listedLooks":64,"loadedLooks":40}"#,
                r#""listedLooks":2,"loadedLooks":40,"storedLooks":500}"#,
            )
            .replace(
                r#""counts""#,
                r#""stored":[{"id":"gold","name":"Gold","contentHash":"c","enabled":false,"position":0,
                    "place":"card","runtime":{"source":"custom","loaded":false,"selected":false}}],"counts""#,
            );
        let snapshot = parse_looks(list.as_bytes()).unwrap();
        assert_eq!(snapshot.ids(), ["portra-400-endura-v1", "trix-400-mono-v1"]);
        assert!(snapshot.get("gold").unwrap().stored);
        // A full camera takes a new Look on the card only.
        assert!(snapshot.camera_full() && snapshot.has_room());
    }

    #[test]
    fn uses_name_recipes_and_dial_modes_and_count_the_rest() {
        let list = LIST.replace(
            r#""usedBy":1,"#,
            r#""usedBy":5,"uses":[{"kind":"recipe","name":"Street","number":0},
                {"kind":"recipe","name":null,"number":2},{"kind":"dial","mode":1},
                {"kind":"recipe","name":"Night","number":0}],"#,
        );
        let snapshot = parse_looks(list.as_bytes()).unwrap();
        let portra = snapshot.get("portra-400-endura-v1").unwrap();
        let (names, more) = use_labels(portra, |n| format!("R:{n}"), |m| format!("U{m}"));
        // The automatic name of a recipe is the Look's name and its number.
        assert_eq!(names, ["R:Street", "R:Portra 400 2", "U1"]);
        assert_eq!(more, 2);
    }

    #[test]
    fn a_full_card_and_a_full_menu_are_told_apart() {
        let mut snapshot = parse_looks(LIST.as_bytes()).unwrap();
        assert_eq!(snapshot.room_problem(), None);
        snapshot.max_loaded = 2;
        assert_eq!(snapshot.room_problem(), Some(LookError::NoRoom));
        snapshot.max_listed = 2;
        assert_eq!(snapshot.room_problem(), Some(LookError::CardFull));
        assert!(snapshot.card_full());
    }

    #[test]
    fn an_individual_cover_is_no_variant_of_the_default_cover() {
        let mut snapshot = parse_looks(LIST.as_bytes()).unwrap();
        let statement = Cover::for_name("Kodak Tri-X 400");
        let trix = &mut snapshot.looks[1];
        trix.source = LookSource::Official;
        trix.default_cover = Some(statement.film_box());
        for (cover, individual) in [
            (statement.clone(), false),
            (statement.film_box(), false),
            (Cover::for_name("Mine"), true),
        ] {
            trix.cover = Some(cover);
            assert_eq!(trix.individual_cover(), individual);
        }
        assert_eq!(trix.cover_group(), CoverGroup::Mono);
        assert!(snapshot.has_individual_covers(CoverGroup::Mono));
        assert!(!snapshot.has_individual_covers(CoverGroup::Color));
    }

    #[test]
    fn maps_problem_documents() {
        let look_error = |status: u16, body: &str| {
            LookError::from(ServiceError::Problem(crate::domain::service::read_problem(
                status,
                body.as_bytes(),
            )))
        };
        assert_eq!(
            look_error(409, r#"{"status":409,"code":"dependency_in_use"}"#),
            LookError::InUse
        );
        assert_eq!(
            look_error(404, r#"{"status":404,"code":"not_found"}"#),
            LookError::GrkitOld
        );
        assert_eq!(
            look_error(404, r#"{"status":404,"code":"look_not_found"}"#),
            LookError::NotFound
        );
        assert_eq!(
            look_error(422, r#"{"status":422,"code":"x","detail":"Bad"}"#),
            LookError::Service("Bad".into())
        );
    }

    #[test]
    fn groups_fall_back_by_monochrome() {
        assert_eq!(group_of("velvia-100-v1", false), LookGroup::Slide);
        assert_eq!(group_of("lut-x", true), LookGroup::Mono);
        assert_eq!(group_of("lut-x", false), LookGroup::Negative);
        assert!(LookFilter::Color.accepts(LookGroup::Cinema));
        assert!(!LookFilter::Color.accepts(LookGroup::Mono));
    }

    #[test]
    fn names_follow_the_camera_rule() {
        assert!(valid_name("Portra 400"));
        assert!(!valid_name(""));
        assert!(!valid_name(" Portra"));
        assert!(!valid_name("A name that is too long"));
        assert!(!valid_name("Fuji\u{e9}"));
        assert_eq!(
            name_from_file("Kodak_Portra_400_F-Log2_to_Rec709.cube"),
            "Kodak Portra 400"
        );
        assert_eq!(name_from_file("cube.cube"), "cube");
        assert_eq!(
            name_from_file("Superlongfilenamewithoutspaces.cube"),
            "Superlongfilenam"
        );
    }

    #[test]
    fn import_ids_are_unique_and_valid() {
        let mut taken = BTreeSet::new();
        let id = import_id("Kodak Portra 400", &taken);
        assert_eq!(id, "lut-kodak-portra-400");
        taken.insert(id);
        assert_eq!(
            import_id("Kodak Portra 400", &taken),
            "lut-kodak-portra-400-2"
        );
        // lut-test-146 and lut-test-1220 have the code 0x0a41, and
        // lut-page-38 is in the native page of GR IV (0x01ca).
        let taken = BTreeSet::from(["lut-test-146".to_owned()]);
        assert_eq!(import_id("Test 1220", &taken), "lut-test-1220-2");
        assert_eq!(import_id("Page 38", &BTreeSet::new()), "lut-page-38-2");
        let long = import_id("A very long name for a look indeed", &BTreeSet::new());
        assert!(long.len() <= ID_MAX - 3);
        assert!(grkit_core::effects::valid_id(&long));
    }

    #[test]
    fn moves_a_shown_look_past_the_hidden_ones() {
        let looks = [("a", true), ("b", false), ("c", true), ("d", true)];
        assert_eq!(move_shown(looks, 0, 2), ["c", "b", "d", "a"]);
    }

    #[test]
    fn parses_the_site_catalog() {
        let body = serde_json::json!({
            "schema": grkit_core::site::CATALOG_SCHEMA,
            "target": "gr3-2.21",
            "base_gamma": vec![0u16; 256],
            "preview": {},
            "effects": [{"id":"velvia-100-v1","name":"Velvia 100","monochrome":false,
                "file":"0A1B2C3D.GRF","sha256":"00","icon":"","look":"x","origin":"x","license":"x","preview":"p",
                "cover":{"template":"box","brand":"FUJIFILM","name":"VELVIA","number":"100","band":true}}]
        });
        let catalog = parse_catalog(&serde_json::to_vec(&body).unwrap()).unwrap();
        assert_eq!(catalog.looks[0].name, "Velvia 100");
        assert_eq!(catalog.looks[0].group(), LookGroup::Slide);
        // A group in the catalog decides; an unknown one falls back.
        let mut grouped = body.clone();
        grouped["effects"][0]["id"] = "new-film-v1".into();
        grouped["effects"][0]["group"] = "cinema".into();
        let catalog = parse_catalog(&serde_json::to_vec(&grouped).unwrap()).unwrap();
        assert_eq!(catalog.looks[0].group(), LookGroup::Cinema);
        grouped["effects"][0]["group"] = "documentary".into();
        let catalog = parse_catalog(&serde_json::to_vec(&grouped).unwrap()).unwrap();
        assert_eq!(catalog.looks[0].group(), LookGroup::Negative);
        assert_eq!(
            catalog.looks[0].shown_cover().to_json(),
            body["effects"][0]["cover"]
        );
        let mut bad = body.clone();
        bad["effects"][0]["file"] = "../x".into();
        assert!(parse_catalog(&serde_json::to_vec(&bad).unwrap()).is_err());
    }
}
