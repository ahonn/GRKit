//! Share links of recipes and Film Looks (`grkit_core::share`): finding a
//! link in text, the payload of a recipe or a Look to share, and what adding
//! a received share to this camera takes. The network and the pages are in
//! `camera_api::share` and `store::share`.

use grkit_core::recipes::{Family, Look as RecipeLook, Recipe};
use grkit_core::share::{self, IMPORTED_PREFIX, Shared, SharedLook};

use super::LooksSnapshot;
use super::recipes::RecipesSnapshot;

/// The host of short links.
pub const SHORT_HOST: &str = "s.grkit.app";
/// The custom scheme that the site's share pages open the app with.
pub const SCHEME: &str = "grkit";

/// Where the payload of a link is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LinkRef {
    /// A short link: the payload is in the redirect of its code.
    Short(String),
    /// The payload text after `#` of `grkit.app/recipe#…`, `grkit.app/filmlook#…`, or
    /// `grkit://…#…`.
    Payload(String),
}

/// The first share link in `text`, such as a message that holds a title and
/// the link.
pub fn find_link(text: &str) -> Option<LinkRef> {
    text.split(|c: char| c.is_whitespace() || matches!(c, '<' | '>' | '"' | '\'' | '(' | ')'))
        .find_map(link_of_word)
}

fn link_of_word(word: &str) -> Option<LinkRef> {
    let lower = word.to_ascii_lowercase();
    let scheme = format!("{SCHEME}://");
    let start = ["https://", "http://", scheme.as_str()]
        .iter()
        .find(|prefix| lower.starts_with(*prefix))
        .map_or(0, |prefix| prefix.len());
    let (rest, lower_rest) = (&word[start..], &lower[start..]);
    let base64url = |c: &char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_');
    if let Some(code) = lower_rest.strip_prefix(&format!("{SHORT_HOST}/")) {
        let code: String = code
            .chars()
            .take_while(char::is_ascii_alphanumeric)
            .collect();
        return (!code.is_empty()).then_some(LinkRef::Short(code));
    }
    let path = if lower.starts_with(&scheme) {
        rest
    } else if lower_rest.starts_with("grkit.app/") {
        &rest["grkit.app/".len()..]
    } else {
        return None;
    };
    ["recipe#", "filmlook#"].iter().find_map(|page| {
        let payload = path
            .get(..page.len())
            .filter(|p| p.eq_ignore_ascii_case(page))?;
        let payload: String = path[payload.len()..]
            .chars()
            .take_while(base64url)
            .collect();
        (!payload.is_empty()).then_some(LinkRef::Payload(payload))
    })
}

/// Why a share link could not be made or read, in terms the UI explains.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShareError {
    /// No network: a short link needs one, also on the camera Wi-Fi.
    Offline,
    /// Too many shares in a short time.
    Busy,
    /// Sharing is full or off for now.
    Unavailable,
    /// The link was removed, or no such link exists.
    Removed,
    /// The link is damaged.
    Unreadable,
    /// The link comes from a newer GRKit.
    NeedsUpdate,
    /// The clipboard holds no share link.
    NoLink,
    /// The clipboard holds no share link and no recipe text.
    NoRecipe,
    /// The camera line has no Image Control type of a recipe text.
    TextNotOnCamera,
    /// A recipe text is made for the camera's model: no camera is known yet.
    TextNoCamera,
    /// The camera did not send the file of the Film Look to share.
    LookUnreadable,
    Service(String),
}

impl ShareError {
    /// String keys of the title and body (`strings.rs`).
    pub fn keys(&self) -> (&'static str, &'static str) {
        match self {
            ShareError::Offline => ("share.error.offline_title", "error.cellular_body"),
            ShareError::Busy => ("share.error.busy_title", "share.error.busy_body"),
            ShareError::Unavailable => (
                "share.error.unavailable_title",
                "share.error.unavailable_body",
            ),
            ShareError::Removed => ("share.error.removed_title", "share.error.removed_body"),
            ShareError::Unreadable => ("share.error.invalid_title", "share.error.invalid_body"),
            ShareError::NeedsUpdate => ("share.error.update_title", "share.error.update_body"),
            ShareError::NoLink => ("share.error.no_link_title", "share.error.no_link_body"),
            ShareError::NoRecipe => ("share.error.no_recipe_title", "share.error.no_recipe_body"),
            ShareError::TextNotOnCamera => (
                "share.error.text_camera_title",
                "share.error.text_camera_body",
            ),
            ShareError::TextNoCamera => (
                "share.error.text_no_camera_title",
                "share.error.text_no_camera_body",
            ),
            ShareError::LookUnreadable => (
                "share.error.look_unreadable_title",
                "service.error.lost_body",
            ),
            ShareError::Service(_) => (
                "share.error.unavailable_title",
                "share.error.unavailable_body",
            ),
        }
    }
}

/// The error of an answer of the share endpoint (`code` of its problem JSON).
pub fn share_error(status: u16, body: &str) -> ShareError {
    let code = serde_json::from_str::<serde_json::Value>(body)
        .ok()
        .and_then(|v| v["code"].as_str().map(str::to_owned))
        .unwrap_or_default();
    match (status, code.as_str()) {
        (429, _) => ShareError::Busy,
        (451, _) => ShareError::Removed,
        (_, "share_unavailable" | "share_disabled") => ShareError::Unavailable,
        // The service refuses a payload that its decoder cannot read: one
        // from a newer app, until the service updates. The person who shares
        // has no link to fix, so the link errors do not apply.
        (422, _) => ShareError::Unavailable,
        _ => ShareError::Service(format!("HTTP {status} {code}")),
    }
}

/// What a payload text holds, after each check; a newer version is
/// `NeedsUpdate`.
pub fn decode_text(text: &str) -> Result<Shared, ShareError> {
    let payload = share::from_text(text).map_err(|_| ShareError::Unreadable)?;
    share::decode(&payload).map_err(|e| {
        if e.downcast_ref::<share::NewerVersion>().is_some() {
            ShareError::NeedsUpdate
        } else {
            ShareError::Unreadable
        }
    })
}

/// The payload text after `#` of a URL, as the redirect of a short link
/// gives it.
pub fn payload_of_location(location: &str) -> Option<String> {
    let (_, payload) = location.split_once('#')?;
    (!payload.is_empty()).then(|| payload.to_owned())
}

/// The share payload of a recipe of the camera. `look_id` names its GRKit
/// Look; `look` is that Look's data when it is imported.
pub fn recipe_payload(
    recipe: &Recipe,
    look_id: Option<&str>,
    look: Option<&SharedLook>,
) -> Result<Vec<u8>, String> {
    share::encode_recipe(recipe, look_id, look).map_err(|e| e.to_string())
}

/// The share payload of an imported Film Look.
pub fn look_payload(look: &SharedLook) -> Result<Vec<u8>, String> {
    share::encode_look(look).map_err(|e| e.to_string())
}

/// A Look that only travels as data: an imported one.
pub fn is_imported(id: &str) -> bool {
    id.starts_with(IMPORTED_PREFIX)
}

/// A Look that the receiver makes from a firmware of its own.
pub fn is_firmware_look(id: &str) -> bool {
    grkit_core::native_look::is_firmware_look(id)
}

/// What the Look of a received recipe or a received Look takes.
#[derive(Clone, Debug, PartialEq)]
pub enum LookStep {
    /// The recipe has no GRKit Look, or the camera has the Look.
    None,
    /// A built-in Look that the camera does not have: the app adds it from
    /// the catalog, and it loads at the next start.
    Catalog(String),
    /// An imported Look to put on the camera, under `id` (another ID than in
    /// the link when the camera has a Look with that ID and other content).
    Put { look: SharedLook, id: String },
    /// The camera has the Look on the card only.
    Stored(String),
    /// A firmware Look that this camera does not have: unlock it first.
    Unlock(String),
}

/// What adding a received share to the camera takes, or why it cannot.
#[derive(Clone, Debug, PartialEq)]
pub enum Plan {
    /// Add the recipe (with its Look first), or only the Look for a Film
    /// Look link.
    Add {
        recipe: Option<Box<Recipe>>,
        look: LookStep,
    },
    /// The recipe is for another camera line.
    OtherFamily(Family),
    /// The camera has a recipe with the same settings: its display name.
    Duplicate(String),
    /// The camera has this very Look.
    HaveLook(String),
}

/// The plan for `shared` on a camera of `family` with `looks` and `recipes`.
/// `recipe_name` gives the display name of a recipe of the camera.
pub fn plan(
    shared: &Shared,
    family: Family,
    looks: &LooksSnapshot,
    recipes: &RecipesSnapshot,
    recipe_name: impl Fn(u32) -> String,
) -> Plan {
    match shared {
        Shared::Look(look) => match look_step(look, None, looks) {
            LookStep::None => Plan::HaveLook(look.id().unwrap_or_default()),
            step => Plan::Add {
                recipe: None,
                look: step,
            },
        },
        Shared::Recipe {
            recipe,
            look_id,
            look,
        } => {
            if recipe.family != family {
                return Plan::OtherFamily(recipe.family);
            }
            let mut recipe = recipe.clone();
            let step = match (look_id, look) {
                (_, Some(look)) => look_step(look, Some(&mut recipe), looks),
                (Some(id), None) if looks.get(id).is_some_and(|l| l.stored) => {
                    LookStep::Stored(id.clone())
                }
                (Some(id), None) if looks.get(id).is_some() => LookStep::None,
                (Some(id), None) if is_firmware_look(id) => LookStep::Unlock(id.clone()),
                (Some(id), None) => LookStep::Catalog(id.clone()),
                (None, None) => LookStep::None,
            };
            if let Some(existing) = recipes
                .recipes
                .iter()
                .find(|r| same_settings(&r.recipe, &recipe))
            {
                return Plan::Duplicate(recipe_name(existing.id));
            }
            Plan::Add {
                recipe: Some(Box::new(recipe)),
                look: step,
            }
        }
    }
}

/// The step for an imported Look in a link: nothing when the camera has the
/// same file, else a put under a free ID. `recipe` gets the code of a new ID.
fn look_step(look: &SharedLook, recipe: Option<&mut Recipe>, looks: &LooksSnapshot) -> LookStep {
    let Ok(id) = look.id() else {
        return LookStep::None;
    };
    let hash = grkit_core::packaging::sha256(&look.grf);
    match looks.get(&id) {
        Some(have) if have.content_hash == hash => {
            if have.stored {
                LookStep::Stored(id)
            } else {
                LookStep::None
            }
        }
        Some(_) => {
            let taken = |candidate: &str, code: u16| {
                looks.get(candidate).is_some()
                    || looks
                        .looks
                        .iter()
                        .chain(&looks.stored)
                        .any(|l| grkit_core::recipes::effect_code(&l.id) == code)
            };
            match share::next_import_id(&id, taken)
                .and_then(|new| share::with_id(look, recipe, &new).map(|l| (l, new)))
            {
                Ok((look, id)) => LookStep::Put { look, id },
                Err(_) => LookStep::None,
            }
        }
        None => LookStep::Put {
            look: look.clone(),
            id,
        },
    }
}

/// Two recipes set the camera the same way: the words of the camera,
/// without the name, the place, and the number.
pub(crate) fn same_settings(a: &Recipe, b: &Recipe) -> bool {
    let words = |r: &Recipe| {
        let mut r = r.clone();
        r.name.clear();
        r.enabled = true;
        r.hidden = false;
        r.number = 0;
        r.words().ok()
    };
    a.family == b.family && words(a).is_some() && words(a) == words(b)
}

/// The Look ID of a recipe of the camera: its effect, for a GRKit Look.
pub fn recipe_look_id(recipe: &Recipe, effect_id: Option<&str>) -> Option<String> {
    matches!(recipe.look, RecipeLook::Effect { .. })
        .then(|| effect_id.map(str::to_owned))
        .flatten()
}

#[cfg(test)]
mod tests;
