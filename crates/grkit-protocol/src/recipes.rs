//! The recipes of `GET /v1/recipes` and of the answer of each change.
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The answer of `GET /v1/recipes`, and of each change with the list as it
/// is after the change.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecipeList {
    pub boot_id: String,
    pub revision: u32,
    /// The undo steps of the camera (ADJ and the phone share them).
    pub undo: u32,
    pub counts: RecipeCounts,
    pub limits: RecipeLimits,
    /// The recipes in camera menu order, the ones that are on first. Each
    /// holds the settings of the recipe (`grkit_core::recipes::Recipe`) and
    /// its `RecipeStatus`. A reader keeps a recipe that it cannot read as a
    /// value, so that an order still names it.
    pub recipes: Vec<Value>,
    /// The camera's own Image Control, which shows while no recipe or Look
    /// is in use.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_control: Option<ImageControl>,
    /// After an Apply: the recipe that applied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub applied: Option<u32>,
    /// After an Apply: the settings that it left out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skipped: Option<Skipped>,
    /// After an add: the ID of the new recipe.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub added: Option<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecipeCounts {
    pub listed: usize,
    pub on: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecipeLimits {
    /// The most recipes on the card.
    pub listed: usize,
    /// The most recipes in the camera menu.
    pub on: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImageControl {
    /// The native Image Control type (`grkit_core::native::TYPES`).
    #[serde(rename = "type")]
    pub kind: usize,
}

/// The settings that an Apply left out.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Skipped {
    pub grain: bool,
    /// The modules whose settings it left out.
    pub modules: Vec<String>,
}

/// What the service tells of one recipe of the list. The same object also
/// holds the settings of the recipe (`grkit_core::recipes::Recipe`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecipeStatus {
    pub id: u32,
    /// The name that the person gave, or none for the automatic name.
    pub name: Option<String>,
    /// The recipe shows in the camera menu.
    pub enabled: bool,
    /// The camera settings match the recipe now.
    #[serde(default)]
    pub current: bool,
    /// The Film Look of the recipe, when the card has it on the camera or
    /// on the card only.
    #[serde(default)]
    pub effect_id: Option<String>,
    #[serde(default)]
    pub effect_name: Option<String>,
    /// The camera can apply the recipe: the recipe has no Film Look, or its
    /// Film Look is on the camera.
    #[serde(default = "yes")]
    pub ready: bool,
    /// The Film Look of the recipe is on the card only. The recipe applies
    /// after the Look is on the camera again.
    #[serde(default)]
    pub effect_stored: bool,
}

fn yes() -> bool {
    true
}
