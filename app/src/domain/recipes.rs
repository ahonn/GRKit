//! Recipes of the connected camera (`/v1/recipes`) and the presets of the
//! release index. The camera makes recipes with Save Current Settings, so the
//! phone reads their settings and does not edit them.

use std::collections::BTreeMap;

use grkit_core::recipes::{Family, Look, Recipe};
use grkit_core::release_index::IndexPreset;
use grkit_protocol::recipes::{RecipeList, RecipeStatus};
use serde_json::Value;

use super::{
    LookError,
    service::{ProblemCode, ServiceError},
};

/// A recipe on the camera.
#[derive(Clone, Debug, PartialEq)]
pub struct RecipeItem {
    pub id: u32,
    /// The name that the person gave, or `None` for the automatic name.
    pub name: Option<String>,
    pub enabled: bool,
    /// The camera settings match the recipe now.
    pub current: bool,
    /// The Look of a recipe on a Film Look, when the camera has it.
    pub effect_id: Option<String>,
    pub effect_name: Option<String>,
    /// The camera can apply the recipe: it has its Look.
    pub ready: bool,
    /// The Look of the recipe is on the card only: it must go back on the
    /// camera before the recipe applies.
    pub effect_stored: bool,
    pub recipe: Recipe,
}

impl RecipeItem {
    /// The name that the camera shows: the given one, else the name of the
    /// look and the number of the recipe on that look. `look_name` names
    /// the look by its code when the camera does not (its Film Look is not
    /// on the camera); `kept` names a recipe that keeps the camera's look.
    /// A missing Look is a state, which the line under the name says, not a
    /// name.
    pub fn display_name(
        &self,
        native_label: impl Fn(usize) -> String,
        look_name: impl Fn(u16) -> String,
        kept: &str,
    ) -> String {
        if let Some(name) = self.name.as_ref().filter(|n| !n.is_empty()) {
            return name.clone();
        }
        let look = match &self.recipe.look {
            Look::Effect { code, .. } => {
                self.effect_name.clone().unwrap_or_else(|| look_name(*code))
            }
            Look::Native(native) => native_label(native.image_type),
            Look::Off | Look::Kept => kept.to_owned(),
        };
        match self.recipe.number {
            0 | 1 => look,
            n => format!("{look} {n}"),
        }
    }

    /// The recipe holds a Film Look.
    pub fn on_effect(&self) -> bool {
        matches!(self.recipe.look, Look::Effect { .. })
    }
}

/// The recipes of the camera, in camera menu order: the ones that are on
/// first.
#[derive(Clone, Debug, PartialEq)]
pub struct RecipesSnapshot {
    pub boot_id: String,
    pub recipes: Vec<RecipeItem>,
    pub max_on: usize,
    pub max_listed: usize,
    /// The undo steps of the camera (ADJ and the phone share them).
    pub undo: u32,
    /// The recipes of a later GRKit that this app cannot read.
    pub unreadable: usize,
    /// The place among the recipes that are on, and the ID, of each
    /// unreadable recipe that is on: an order names each of them.
    pub unreadable_on: Vec<(usize, u32)>,
    /// The modules whose settings the last Apply left out.
    pub skipped: Vec<String>,
    /// The camera's own Image Control type, when the camera says it.
    pub image_control: Option<usize>,
}

impl RecipesSnapshot {
    pub fn get(&self, id: u32) -> Option<&RecipeItem> {
        self.recipes.iter().find(|r| r.id == id)
    }

    pub fn on_count(&self) -> usize {
        self.recipes.iter().filter(|r| r.enabled).count() + self.unreadable_on.len()
    }

    /// The IDs of the recipes that are on, with the one at `from` moved to
    /// `to`, both counted among them.
    pub fn moved(&self, from: usize, to: usize) -> Vec<u32> {
        let mut ids: Vec<u32> = self
            .recipes
            .iter()
            .filter(|r| r.enabled)
            .map(|r| r.id)
            .collect();
        super::move_item(&mut ids, from, to);
        for &(at, id) in &self.unreadable_on {
            ids.insert(at.min(ids.len()), id);
        }
        ids
    }
}

fn read_item(value: &Value) -> Option<RecipeItem> {
    // A recipe without a name has `name: null`, which the model reads as
    // the empty name.
    let mut fields = value.clone();
    fields["name"] = Value::String(value["name"].as_str().unwrap_or_default().to_owned());
    let recipe: Recipe = serde_json::from_value(fields).ok()?;
    let status: RecipeStatus = serde_json::from_value(value.clone()).ok()?;
    Some(RecipeItem {
        id: status.id,
        name: status.name,
        enabled: status.enabled,
        current: status.current,
        effect_id: status.effect_id,
        effect_name: status.effect_name,
        ready: status.ready,
        effect_stored: status.effect_stored,
        recipe,
    })
}

/// The answer of `GET /v1/recipes` and of each change.
pub fn parse_recipes(body: &[u8]) -> Result<RecipesSnapshot, String> {
    let list: RecipeList = serde_json::from_slice(body).map_err(|e| e.to_string())?;
    let (mut recipes, mut unreadable, mut unreadable_on, mut on) = (Vec::new(), 0, Vec::new(), 0);
    for item in &list.recipes {
        let enabled = item["enabled"].as_bool().unwrap_or(false);
        match read_item(item) {
            Some(recipe) => recipes.push(recipe),
            None => {
                unreadable += 1;
                if let Some(id) = item["id"].as_u64().and_then(|id| u32::try_from(id).ok())
                    && enabled
                {
                    unreadable_on.push((on, id));
                }
            }
        }
        on += usize::from(enabled);
    }
    Ok(RecipesSnapshot {
        boot_id: list.boot_id,
        recipes,
        max_on: list.limits.on,
        max_listed: list.limits.listed,
        undo: list.undo,
        unreadable,
        unreadable_on,
        // Grain is a setting of the recipe, not a module: it names itself.
        skipped: list
            .skipped
            .map(|skipped| {
                skipped
                    .grain
                    .then(|| "GRAIN".to_owned())
                    .into_iter()
                    .chain(skipped.modules)
                    .collect()
            })
            .unwrap_or_default(),
        image_control: list.image_control.map(|control| control.kind),
    })
}

/// The recipe family of a camera model, or of its `monochrome` model.
pub fn family_of(model: super::CameraModel, monochrome: bool) -> Family {
    match model {
        super::CameraModel::Gr3 | super::CameraModel::Gr3x => Family::Gr3,
        super::CameraModel::Gr4 if monochrome => Family::Gr4Monochrome,
        super::CameraModel::Gr4 => Family::Gr4,
    }
}

/// A preset of the release index for one camera family.
#[derive(Clone, Debug, PartialEq)]
pub struct PresetItem {
    pub id: String,
    /// The official Look that the preset needs.
    pub effect: Option<String>,
    pub author: Option<String>,
    pub text: BTreeMap<String, String>,
    pub recipe: Recipe,
}

impl PresetItem {
    /// The presets of the index that fit `family`.
    pub fn for_family(presets: &[IndexPreset], family: Family) -> Vec<PresetItem> {
        presets
            .iter()
            .filter_map(|p| {
                let recipe = p.recipes.iter().find(|r| r.family == family)?.clone();
                Some(PresetItem {
                    id: p.id.clone(),
                    effect: p.effect.clone(),
                    author: p.author.clone(),
                    text: p.text.clone(),
                    recipe,
                })
            })
            .collect()
    }

    /// The description in `language` (a tag of the release index), else in
    /// English.
    pub fn text_in(&self, language: &str) -> Option<&str> {
        self.text
            .iter()
            .find(|(code, _)| code.starts_with(language))
            .or_else(|| self.text.iter().find(|(code, _)| code.starts_with("en")))
            .map(|(_, text)| text.as_str())
    }

    pub fn monochrome(&self) -> bool {
        match &self.recipe.look {
            Look::Native(native) => monochrome_type(native.image_type),
            _ => self.effect.as_deref().is_some_and(|id| id.contains("mono")),
        }
    }
}

/// A B&W Image Control type (`grkit_core::native::TYPES`).
pub fn monochrome_type(image_type: usize) -> bool {
    matches!(image_type, 2..=5 | 14..=20)
}

/// A change to the camera's recipes. The camera answers each one with the
/// list as it is after the change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecipeChange {
    Enabled(u32, bool),
    /// A new name, or `None` for the automatic one.
    Rename(u32, Option<String>),
    Delete(u32),
    /// The complete order, by ID.
    Order(Vec<u32>),
    Apply(u32),
    Undo,
    /// Add a preset of the site, by its ID.
    Add(String),
    /// Add a whole recipe, as one that another person shared.
    AddRecipe(Box<Recipe>),
}

/// A failed recipe change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecipeError {
    /// A failure that each request to the camera service can have.
    Service(ServiceError),
    /// The Film Look that the recipe needs did not go on the camera.
    Look(LookError),
    /// A name that the camera does not take.
    InvalidName,
    /// The camera menu shows as many recipes as it can.
    MenuFull,
    /// The card holds as many recipes as it can.
    CardFull,
    NothingToUndo,
    /// The camera does not have the Look of the recipe.
    LookMissing,
    /// The camera cannot apply some settings of the recipe.
    Unsupported,
    /// The recipe is for another camera line.
    OtherFamily,
    /// The camera refuses a value of the recipe.
    Invalid,
}

impl RecipeError {
    /// The change did not reach the camera.
    pub fn is_transport(&self) -> bool {
        matches!(self, RecipeError::Service(error) if error.is_transport())
    }

    pub fn keys(&self) -> (&'static str, &'static str) {
        match self {
            RecipeError::Service(error) => error.keys(),
            RecipeError::Look(error) => error.keys(),
            RecipeError::InvalidName => ("looks.error.name_title", "looks.error.name_body"),
            RecipeError::MenuFull => (
                "recipes.error.menu_full_title",
                "recipes.error.menu_full_body",
            ),
            RecipeError::CardFull => (
                "recipes.error.card_full_title",
                "recipes.error.card_full_body",
            ),
            RecipeError::NothingToUndo => ("recipes.error.undo_title", "recipes.error.undo_body"),
            RecipeError::LookMissing => ("recipes.error.look_title", "recipes.error.look_body"),
            RecipeError::Unsupported => (
                "recipes.error.unsupported_title",
                "recipes.error.unsupported_body",
            ),
            RecipeError::OtherFamily => ("share.error.family_title", "share.error.family_body"),
            RecipeError::Invalid => ("recipes.error.invalid_title", "recipes.error.invalid_body"),
        }
    }
}

impl From<ServiceError> for RecipeError {
    fn from(error: ServiceError) -> Self {
        match error.code() {
            Some(ProblemCode::MenuFull) => RecipeError::MenuFull,
            Some(ProblemCode::CardFull) => RecipeError::CardFull,
            Some(ProblemCode::NothingToUndo) => RecipeError::NothingToUndo,
            Some(ProblemCode::RecipeLookMissing) => RecipeError::LookMissing,
            Some(ProblemCode::RecipeUnsupported) => RecipeError::Unsupported,
            Some(ProblemCode::RecipeFamily) => RecipeError::OtherFamily,
            Some(ProblemCode::InvalidRecipe) => RecipeError::Invalid,
            Some(ProblemCode::InvalidName) => RecipeError::InvalidName,
            _ => RecipeError::Service(error),
        }
    }
}

/// The Fn values that a Film Look recipe gives, -4 to +4: `adjustments`
/// as the recipe holds them (each the offset from the Look's Fn default,
/// mod 9) on the Look's `defaults`.
pub fn fn_values(adjustments: &[u8; 9], defaults: &[i8; 9]) -> [i8; 9] {
    std::array::from_fn(|i| {
        ((i16::from(defaults[i]) + 4 + i16::from(adjustments[i])) % 9 - 4) as i8
    })
}

/// The adjustment that a recipe holds for Fn value `value` of a Look whose
/// Fn default is `default`: [`fn_values`] backwards.
pub fn fn_adjustment(value: i8, default: i8) -> u8 {
    (i16::from(value) - i16::from(default)).rem_euclid(9) as u8
}

/// The sites whose recipe pages have the settings as text to copy.
pub const RECIPE_SITES: [&str; 4] = [
    "ricohcookbook.com",
    "ricohgr.recipes",
    "grrecipestudio.com",
    "grblog.jp",
];

/// The first link in `text` to a page of one of `RECIPE_SITES`: the site
/// and the link. A site's name alone, as in "via ricohcookbook.com", is no
/// link: it needs a scheme or a path.
pub fn recipe_site_link(text: &str) -> Option<(&'static str, String)> {
    text.split_whitespace().find_map(|word| {
        let word = word
            .trim_matches(|c: char| matches!(c, '(' | ')' | '<' | '>' | '"' | '\'' | ',' | '.'));
        let rest = word
            .strip_prefix("https://")
            .or_else(|| word.strip_prefix("http://"));
        let address = rest.unwrap_or(word);
        let (host, path) = address.split_once('/').unwrap_or((address, ""));
        if rest.is_none() && path.is_empty() {
            return None;
        }
        let host = host.to_ascii_lowercase();
        let host = host.strip_prefix("www.").unwrap_or(&host);
        let site = RECIPE_SITES.into_iter().find(|site| host == *site)?;
        let url = if rest.is_some() {
            word.to_owned()
        } else {
            format!("https://{word}")
        };
        Some((site, url))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body() -> Value {
        let presets = grkit_core::recipes::presets();
        let recipe = |id: &str| {
            presets
                .iter()
                .find(|p| p.id == id)
                .unwrap()
                .recipes
                .iter()
                .find(|r| r.family == Family::Gr3)
                .unwrap()
                .clone()
        };
        let mut items = Vec::new();
        for (i, (id, enabled)) in [
            ("bennet-800", true),
            ("reggie-negative", true),
            ("candy-color-400", false),
        ]
        .into_iter()
        .enumerate()
        {
            let mut value = serde_json::to_value(recipe(id)).unwrap();
            value["id"] = (i as u64 + 1).into();
            value["name"] = if i == 1 {
                Value::Null
            } else {
                recipe(id).name.into()
            };
            value["enabled"] = enabled.into();
            value["current"] = (i == 0).into();
            if i == 2 {
                value["ready"] = false.into();
                value["effectStored"] = true.into();
            }
            items.push(value);
        }
        serde_json::json!({"bootId":"b","revision":1,"undo":1,"counts":{"listed":3,"on":2},
            "limits":{"on":40,"listed":64},"recipes":items,"imageControl":{"type":6}})
    }

    fn snapshot() -> RecipesSnapshot {
        parse_recipes(&serde_json::to_vec(&body()).unwrap()).unwrap()
    }

    #[test]
    fn a_recipe_of_a_later_grkit_is_left_out_and_keeps_its_place() {
        let mut value = body();
        let recipes = value["recipes"].as_array_mut().unwrap();
        recipes.insert(
            1,
            serde_json::json!({"id": 9, "enabled": true, "look": {"kind": "later"}}),
        );
        value["skipped"] = serde_json::json!({"grain": true, "modules": ["BORDER"]});
        let s = parse_recipes(&serde_json::to_vec(&value).unwrap()).unwrap();
        assert_eq!((s.recipes.len(), s.unreadable, s.on_count()), (3, 1, 3));
        assert_eq!(s.moved(1, 0), vec![2, 9, 1]);
        assert_eq!(s.skipped, ["GRAIN", "BORDER"]);
    }

    #[test]
    fn the_list_reads_and_moves() {
        let s = snapshot();
        assert_eq!(s.recipes.len(), 3);
        assert_eq!(s.on_count(), 2);
        assert!(s.get(1).unwrap().current);
        assert_eq!(s.undo, 1);
        assert_eq!(s.image_control, Some(6));
        assert_eq!(s.moved(1, 0), vec![2, 1]);
        // A recipe whose Look is on the card only waits for it.
        let (first, third) = (s.get(1).unwrap(), s.get(3).unwrap());
        assert!(first.ready && !first.effect_stored);
        assert!(!third.ready && third.effect_stored);
        // An unnamed recipe shows the look and its number; a Film Look
        // that the camera lacks by the name of its code.
        let unnamed = s.get(2).unwrap();
        assert_eq!(
            unnamed.display_name(|_| "Negative Film".into(), |_| "?".into(), "-"),
            "Negative Film"
        );
        let mut missing = third.clone();
        missing.name = None;
        missing.effect_name = None;
        missing.recipe.look = Look::Effect {
            code: 1,
            adjustments: [0; 9],
            keep_color: 0,
        };
        missing.recipe.number = 0;
        assert_eq!(
            missing.display_name(|_| "-".into(), |_| "Ektar 100".into(), "-"),
            "Ektar 100"
        );
    }

    #[test]
    fn errors_map_by_code() {
        let error = |status, body: &str| {
            RecipeError::from(ServiceError::Problem(crate::domain::service::read_problem(
                status,
                body.as_bytes(),
            )))
        };
        assert_eq!(error(409, r#"{"code":"menu_full"}"#), RecipeError::MenuFull);
        let busy = error(503, r#"{"code":"camera_busy"}"#);
        assert_eq!(busy.keys().0, "service.error.camera_title");
    }

    #[test]
    fn fn_values_wrap_around_the_looks_defaults() {
        let defaults = [3, 0, -4, 0, 0, 0, 0, 0, 0];
        let values = [-4, 2, 4, 0, 0, 0, 0, 0, 0];
        let adjustments: [u8; 9] =
            std::array::from_fn(|i| super::fn_adjustment(values[i], defaults[i]));
        assert_eq!(adjustments[..3], [2, 2, 8]);
        assert_eq!(super::fn_values(&adjustments, &defaults), values);
    }

    #[test]
    fn a_recipe_site_link_needs_a_scheme_or_a_path() {
        assert_eq!(
            super::recipe_site_link("see https://www.ricohcookbook.com/recipes/kodak."),
            Some((
                "ricohcookbook.com",
                "https://www.ricohcookbook.com/recipes/kodak".to_owned()
            ))
        );
        assert_eq!(
            super::recipe_site_link("grblog.jp/abc"),
            Some(("grblog.jp", "https://grblog.jp/abc".to_owned()))
        );
        assert_eq!(super::recipe_site_link("via ricohcookbook.com"), None);
        assert_eq!(super::recipe_site_link("https://example.com/a"), None);
    }
}
