//! The camera's Film Looks (`/v1/looks`), in the shapes of the wire
//! contract (`grkit_protocol::looks`), and the changes the phone asks for.

use grkit_core::cover::{Cover, Film, Scheme};
use grkit_protocol::looks as wire;

use super::{LookEdit, LookSource, LookUse, PendingChange, group_of};
use crate::domain::service::{ProblemCode, ServiceError, problem_detail};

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

/// A service before 1.7.0 reports a look unlocked from Ricoh firmware as
/// custom, except Cinema Yellow and Cinema Green.
fn shown_source(source: LookSource, id: &str) -> LookSource {
    match source {
        LookSource::Custom if grkit_core::native_look::is_firmware_look(id) => LookSource::Native,
        source => source,
    }
}

/// Parse a `GET /v1/looks` body.
pub fn parse_looks(body: &[u8]) -> Result<LooksSnapshot, String> {
    let wire: wire::LookList = serde_json::from_slice(body).map_err(|e| e.to_string())?;
    let look = |look: wire::Look, stored: bool| {
        let (configuration, runtime) = (look.configuration, look.runtime);
        let source = shown_source(runtime.source, &configuration.id);
        Look {
            id: configuration.id,
            name: configuration.name,
            content_hash: configuration.content_hash,
            enabled: configuration.enabled,
            position: look.position,
            source,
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
    /// The import needs the online catalog, which the phone cannot reach.
    ImportOffline,
    /// The phone cannot reach the online catalog.
    Offline,
    /// The camera sent a Film Look file larger than any Film Look can be.
    TooLarge,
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
            LookError::InUse => ("looks.error.in_use_title", "looks.cannot_delete_body"),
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
            LookError::ImportOffline => (
                "looks.error.import_title",
                "looks.error.import_offline_body",
            ),
            LookError::Offline => ("looks.error.offline_title", "looks.catalog_offline"),
            LookError::TooLarge => ("looks.error.service_title", "looks.error.too_large_body"),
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
    crate::domain::move_item(&mut shown, from, to);
    let mut shown = shown.into_iter();
    looks
        .into_iter()
        .map(|(id, on)| match on {
            true => shown.next().unwrap_or(id).to_owned(),
            false => id.to_owned(),
        })
        .collect()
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
    fn a_look_unlocked_from_firmware_that_an_older_service_calls_custom_is_native() {
        let list = LIST
            .replace("trix-400-mono-v1", grkit_core::gr2_looks::EFFECT_ID)
            .replacen(r#""source":"official""#, r#""source":"custom""#, 1);
        let snapshot = parse_looks(list.as_bytes()).unwrap();
        let positive = snapshot.get(grkit_core::gr2_looks::EFFECT_ID).unwrap();
        assert_eq!(positive.source, LookSource::Native);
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
    fn moves_a_shown_look_past_the_hidden_ones() {
        let looks = [("a", true), ("b", false), ("c", true), ("d", true)];
        assert_eq!(move_shown(looks, 0, 2), ["c", "b", "d", "a"]);
    }
}
