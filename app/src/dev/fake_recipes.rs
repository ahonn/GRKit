//! The demo camera's recipes: two on Film Looks, the rest presets. A change
//! follows the camera's rules that the UI depends on.

use grkit_core::recipes::{Family, Look};
use grkit_core::release_index::IndexPreset;
use grkit_protocol::recipes::{
    ImageControl, RecipeCounts, RecipeLimits, RecipeList, RecipeStatus, Skipped,
};

use crate::domain::{
    LooksSnapshot,
    recipes::{PresetItem, RecipeChange, RecipeError, RecipeItem, RecipesSnapshot},
    service::{Problem, ProblemCode, ServiceError},
};

/// The answer of a request for what the demo camera does not have.
fn not_found(code: ProblemCode) -> RecipeError {
    RecipeError::Service(ServiceError::Problem(Problem::new(404, code, "")))
}

/// `f` as the camera service sends it (`GET /v1/recipes`), which the store
/// keeps as the camera snapshot.
pub fn body(f: &RecipesSnapshot) -> Vec<u8> {
    let recipes = f
        .recipes
        .iter()
        .map(|item| {
            let mut value = serde_json::to_value(&item.recipe).expect("JSON encodes");
            let status = RecipeStatus {
                id: item.id,
                name: item.name.clone(),
                enabled: item.enabled,
                current: item.current,
                effect_id: item.effect_id.clone(),
                effect_name: item.effect_name.clone(),
                ready: item.ready,
                effect_stored: item.effect_stored,
            };
            if let (Some(value), serde_json::Value::Object(status)) = (
                value.as_object_mut(),
                serde_json::to_value(status).expect("JSON encodes"),
            ) {
                value.extend(status);
            }
            value
        })
        .collect();
    let list = RecipeList {
        boot_id: f.boot_id.clone(),
        revision: 0,
        undo: f.undo,
        counts: RecipeCounts {
            listed: f.recipes.len(),
            on: f.on_count(),
        },
        limits: RecipeLimits {
            listed: f.max_listed,
            on: f.max_on,
        },
        recipes,
        image_control: f.image_control.map(|kind| ImageControl { kind }),
        applied: None,
        skipped: (!f.skipped.is_empty()).then(|| Skipped {
            grain: f.skipped.iter().any(|id| id == "GRAIN"),
            modules: f
                .skipped
                .iter()
                .filter(|id| *id != "GRAIN")
                .cloned()
                .collect(),
        }),
        added: None,
    };
    serde_json::to_vec(&list).expect("JSON encodes")
}

/// The recipes as the camera serves them with `looks`: a recipe whose Film
/// Look is on the card only does not apply (`recipe_look_missing`).
pub fn served(f: &RecipesSnapshot, looks: &LooksSnapshot) -> RecipesSnapshot {
    let mut f = f.clone();
    for recipe in &mut f.recipes {
        if let Some(id) = &recipe.effect_id {
            let stored = looks.stored.iter().any(|look| &look.id == id);
            recipe.effect_stored = stored;
            recipe.ready = !stored;
        }
    }
    f
}

/// Apply a change as the camera does.
pub fn apply(f: &mut RecipesSnapshot, change: &RecipeChange) -> Result<(), RecipeError> {
    let at = |f: &RecipesSnapshot, id: u32| {
        f.recipes
            .iter()
            .position(|r| r.id == id)
            .ok_or_else(|| not_found(ProblemCode::NotFound))
    };
    match change {
        RecipeChange::Enabled(id, on) => {
            let i = at(f, *id)?;
            if *on && f.on_count() >= f.max_on {
                return Err(RecipeError::MenuFull);
            }
            let mut item = f.recipes.remove(i);
            item.enabled = *on;
            let to = f.on_count();
            f.recipes.insert(to, item);
        }
        RecipeChange::Rename(id, name) => {
            let i = at(f, *id)?;
            f.recipes[i].name = name.clone();
        }
        RecipeChange::Delete(id) => {
            let i = at(f, *id)?;
            f.recipes.remove(i);
        }
        RecipeChange::Order(ids) => {
            f.recipes
                .sort_by_key(|r| ids.iter().position(|id| *id == r.id).unwrap_or(usize::MAX));
        }
        RecipeChange::Apply(id) => {
            at(f, *id)?;
            for r in &mut f.recipes {
                r.current = r.id == *id;
            }
            f.undo = (f.undo + 1).min(5);
        }
        RecipeChange::Undo => {
            if f.undo == 0 {
                return Err(RecipeError::NothingToUndo);
            }
            f.undo -= 1;
            for r in &mut f.recipes {
                r.current = false;
            }
        }
        RecipeChange::Add(_) | RecipeChange::AddRecipe(_) => {
            if f.recipes.len() >= f.max_listed {
                return Err(RecipeError::CardFull);
            }
            let recipe = match change {
                RecipeChange::AddRecipe(recipe) if recipe.family != Family::Gr3 => {
                    return Err(RecipeError::OtherFamily);
                }
                RecipeChange::AddRecipe(recipe) => (**recipe).clone(),
                RecipeChange::Add(preset) => {
                    PresetItem::for_family(&IndexPreset::all(&Default::default()), Family::Gr3)
                        .into_iter()
                        .find(|p| &p.id == preset)
                        .ok_or_else(|| not_found(ProblemCode::PresetNotFound))?
                        .recipe
                }
                _ => unreachable!("an add"),
            };
            let id = f.recipes.iter().map(|r| r.id).max().unwrap_or(0) + 1;
            let enabled = f.on_count() < f.max_on;
            let item = demo_item(id, Some(recipe.name.clone()), recipe, enabled, false, None);
            let to = if enabled {
                f.on_count()
            } else {
                f.recipes.len()
            };
            f.recipes.insert(to, item);
        }
    }
    Ok(())
}

fn demo_item(
    id: u32,
    name: Option<String>,
    recipe: grkit_core::recipes::Recipe,
    enabled: bool,
    current: bool,
    effect: Option<(&str, &str)>,
) -> RecipeItem {
    RecipeItem {
        id,
        name,
        enabled,
        current,
        ready: !matches!(recipe.look, Look::Effect { .. }) || effect.is_some(),
        effect_id: effect.map(|(id, _)| id.to_owned()),
        effect_name: effect.map(|(_, name)| name.to_owned()),
        effect_stored: false,
        recipe,
    }
}

/// The demo camera's recipes: two on Film Looks, the rest presets.
pub fn demo_recipes() -> RecipesSnapshot {
    let presets = PresetItem::for_family(&IndexPreset::all(&Default::default()), Family::Gr3);
    let find = |id: &str| {
        presets
            .iter()
            .find(|p| p.id == id)
            .map(|p| p.recipe.clone())
    };
    // The camera's own recipes on Film Looks: the CineStill 800T preset
    // with its exposure turned down, so that the preset is not on the
    // camera (`AppState::preset_added` compares settings).
    let mut effect = find("cinestill-800t").expect("preset");
    effect.exposure.compensation = Some(-1);
    let mut recipes = vec![
        demo_item(
            1,
            Some("Odd Film".into()),
            effect.clone(),
            true,
            true,
            Some(("portra-400-endura-v1", "Portra 400")),
        ),
        demo_item(
            2,
            Some("Street".into()),
            effect.clone(),
            true,
            false,
            Some(("trix-400-mono-v1", "Tri-X 400")),
        ),
    ];
    let mut numbered = effect;
    numbered.number = 2;
    let mut id = 3;
    for (preset, on) in [("bennet-800", true), ("reggie-negative", true)] {
        let recipe = find(preset).expect("preset");
        recipes.push(demo_item(
            id,
            Some(recipe.name.clone()),
            recipe,
            on,
            false,
            None,
        ));
        id += 1;
    }
    recipes.push(demo_item(
        id,
        None,
        numbered,
        true,
        false,
        Some(("portra-400-endura-v1", "Portra 400")),
    ));
    id += 1;
    for preset in ["dante-sisofo-street-bw", "candy-color-400"] {
        let recipe = find(preset).expect("preset");
        recipes.push(demo_item(
            id,
            Some(recipe.name.clone()),
            recipe,
            false,
            false,
            None,
        ));
        id += 1;
    }
    RecipesSnapshot {
        boot_id: "demo-boot".into(),
        recipes,
        max_on: 40,
        max_listed: 64,
        undo: 0,
        unreadable: 0,
        unreadable_on: Vec::new(),
        skipped: Vec::new(),
        // Negative Film: the hero shows it while no recipe or Look is in use.
        image_control: Some(6),
    }
}
