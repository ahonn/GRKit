//! Add Recipe: what a Paste found when it opened no recipe, New Recipe, and
//! the Fn defaults of the camera's Looks, which a Film Look recipe's Fn
//! values are offsets from.

use grkit_core::recipes::{Look as RecipeLook, Recipe};
use grkit_core::share::Shared;

use super::{AppState, RecipeKey, Route};
use crate::domain::recipes::{fn_values, recipe_site_link};

/// What a Paste on Add Recipe found in text without a recipe.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pasted {
    /// A link to a page of a recipe site, whose settings to copy as text.
    SiteLink { site: &'static str, url: String },
    /// No recipe and no such link.
    Nothing,
}

impl Pasted {
    pub(super) fn of(text: &str) -> Self {
        match recipe_site_link(text) {
            Some((site, url)) => Pasted::SiteLink { site, url },
            None => Pasted::Nothing,
        }
    }
}

impl AppState {
    /// What the last Paste found, while it opened nothing.
    pub fn pasted(self) -> Option<Pasted> {
        self.share.pasted.get()
    }

    /// Add Recipe opens, or closes: an earlier Paste no longer shows.
    pub fn clear_pasted(self) {
        self.share.pasted.set(None);
    }

    /// Add the recipe of New Recipe. A Film Look recipe names its Look,
    /// which is on the camera; the page closes once the recipe is added.
    pub fn add_new_recipe(self, recipe: Recipe, look_id: Option<String>) {
        let shared = Shared::Recipe {
            recipe,
            look_id,
            look: None,
        };
        // Back to the recipes, past Add Recipe.
        self.add_shared(shared, RecipeKey::New, |app| {
            app.stacks.update(|stacks| {
                for stack in stacks.iter_mut() {
                    if let Some(at) = stack.iter().position(|r| *r == Route::RecipePresets) {
                        stack.truncate(at);
                    }
                }
            });
        });
    }

    /// The recipe of New Recipe is being added.
    pub fn new_recipe_adding(self) -> bool {
        self.recipe_working(&RecipeKey::New, super::RecipeAction::Add)
    }

    /// The Fn values, -4 to +4, of a Film Look recipe whose Look is `look_id`
    /// on the camera, or `None` for another recipe and while the Look's file
    /// is read.
    pub fn recipe_fn_values(self, recipe: &Recipe, look_id: Option<&str>) -> Option<[i8; 9]> {
        let RecipeLook::Effect { adjustments, .. } = &recipe.look else {
            return None;
        };
        Some(fn_values(adjustments, &self.look_fn_defaults(look_id?)?))
    }

    /// The Fn defaults of the camera's Look `id`, read once from its file:
    /// `None` until then.
    pub fn look_fn_defaults(self, id: &str) -> Option<[i8; 9]> {
        let look = self.look(id)?;
        let hash = look.content_hash.clone();
        if let Some(known) = self.recipes.fn_defaults.with(|all| all.get(&hash).copied()) {
            return known;
        }
        self.recipes.fn_defaults.update(|all| {
            all.insert(hash.clone(), None);
        });
        let id = id.to_owned();
        self.run(async move {
            let Ok(grf) = self.api().look_content(&id, &hash).await else {
                return;
            };
            let Ok((effect, _)) = grkit_core::effects::decode(&grf) else {
                return;
            };
            // A Look without its own defaults has the camera's: 0.
            let defaults = effect.fn_defaults.unwrap_or([0; 9]);
            self.recipes.fn_defaults.update(|all| {
                all.insert(hash, Some(defaults));
            });
        });
        None
    }
}
