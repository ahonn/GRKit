//! Share links (design page 方案 · 分享).

use grkit_core::cover::Cover;
use grkit_core::recipes::{Family, Look as RecipeLook, Recipe, effect_code, presets};
use grkit_core::share::{self, SharedLook};

use super::DemoScreen;
use super::seed::Seed;
use crate::dev::fake_looks::DEMO_CUSTOM_ID;
use crate::domain::share::ShareError;
use crate::store::{Alert, Route, Tab};

/// The ID of the shared Look, which the demo camera does not have.
const SHARED_ID: &str = "lut-golden-hour";

pub(super) const SCREENS: &[DemoScreen] = &[
    // SH1 — Share on the page of a recipe.
    DemoScreen {
        id: "SH1",
        key_text: "Save Changes as a New Recipe",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.recipes();
            app.push(Route::RecipeDetail(1));
        },
    },
    // SH2 — Share on the page of an imported Look.
    DemoScreen {
        id: "SH2",
        key_text: "My LUT",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.looks();
            app.push(Route::LookDetail(DEMO_CUSTOM_ID.into()));
        },
    },
    // SH3 — A shared recipe on an imported Look.
    DemoScreen {
        id: "SH3",
        key_text: "Put on Camera",
        alert: false,
        seed: |seed| {
            let look = shared_look(&seed);
            let mut recipe = recipe_of(Family::Gr3, SHARED_ID);
            recipe.name = "Golden Hour".into();
            open(
                seed,
                share::encode_recipe(&recipe, Some(SHARED_ID), Some(&look)),
            );
        },
    },
    // SH4 — A shared recipe on a firmware Look to unlock.
    DemoScreen {
        id: "SH4",
        key_text: "Unlock",
        alert: false,
        seed: |seed| {
            let id = grkit_core::gr4_looks::LOOKS[0].effect_id;
            let mut recipe = recipe_of(Family::Gr3, id);
            recipe.name = "Mono Street".into();
            open(seed, share::encode_recipe(&recipe, Some(id), None));
        },
    },
    // SH5 — A shared recipe for another camera line.
    DemoScreen {
        id: "SH5",
        key_text: "This recipe is for GR IV, not GR III / GR IIIx.",
        alert: false,
        seed: |seed| {
            let recipe = presets()
                .into_iter()
                .flat_map(|p| p.recipes)
                .find(|r| r.family == Family::Gr4 && matches!(r.look, RecipeLook::Native(_)))
                .expect("a GR IV preset on an image control");
            open(seed, share::encode_recipe(&recipe, None, None));
        },
    },
    // SH6 — A link that cannot be read.
    DemoScreen {
        id: "SH6",
        key_text: "Can’t Read This Link",
        alert: true,
        seed: |seed| {
            seed.recipes();
            seed.alert_after_frames(Alert::Share(ShareError::Unreadable));
        },
    },
    // SH7 — A shared Film Look.
    DemoScreen {
        id: "SH7",
        key_text: "Put on Camera",
        alert: false,
        seed: |seed| {
            let look = shared_look(&seed);
            open(seed, share::encode_look(&look));
        },
    },
    // SH8 — Add Film Look with Add from Link.
    DemoScreen {
        id: "SH8",
        key_text: "Add from Link",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.looks();
            app.push(Route::LookAdd);
        },
    },
    // SH10 — The short link could not be made.
    DemoScreen {
        id: "SH10",
        key_text: "No Internet Connection",
        alert: true,
        seed: |seed| {
            let app = seed.app;
            seed.recipes();
            app.push(Route::RecipeDetail(1));
            seed.alert_after_frames(Alert::Share(ShareError::Offline));
        },
    },
    // SH13 — Add from Clipboard of a text with several recipes.
    DemoScreen {
        id: "SH13",
        key_text: "2 recipes in the copied text",
        alert: false,
        seed: |seed| paste(seed, RECIPES_TEXT),
    },
    // SH14 — A recipe of copied text, with a setting it did not take.
    DemoScreen {
        id: "SH14",
        key_text: "Not Imported",
        alert: false,
        seed: |seed| {
            let end = RECIPES_TEXT.find("Quiet Mono").expect("the second recipe");
            paste(seed, &RECIPES_TEXT[..end]);
        },
    },
    // SH15 — A recipe of copied text with a value the camera does not have.
    DemoScreen {
        id: "SH15",
        key_text: "This camera has no Auto Warm white balance. The recipe uses Auto.",
        alert: false,
        seed: |seed| paste(seed, WARM_TEXT),
    },
    // SH16 — Add from Clipboard without a recipe on the clipboard.
    DemoScreen {
        id: "SH16",
        key_text: "No Recipe Found",
        alert: true,
        seed: |seed| {
            seed.recipes();
            seed.alert_after_frames(Alert::Share(ShareError::NoRecipe));
        },
    },
];

/// Recipe text as a person copies it from a page of recipes.
const RECIPES_TEXT: &str = "Street & Travel Recipes
Harbor Slide
Harbor Slide Recipe:
Effect: Positive Film
Saturation: +2
Hue: -1
High/Low Key: -1
Contrast: +1
Clarity: +1
Highlight Correction: On
Shadow Correction: Medium
White Balance: Daylight
WB Compensation: A:6 G:2
ISO: up to ISO 3200
Exposure Compensation: +1/3 to +2/3 (typically)
Bright colors for sunny days.
Quiet Mono
Quiet Mono Recipe:
Effect: Hi-Contrast B&W
High/Low Key: +1
Grain Effect: Medium
Exposure Compensation: -1/3
";

/// A recipe text on a white balance that GR III does not have.
const WARM_TEXT: &str = "Warm Evening
Image Control: Negative Film
Saturation: +1
Contrast: -1
White Balance: Auto Warm
Exposure Compensation: +1/3
";

/// Connected, on Preset Recipes, after Add from Clipboard of `text`.
fn paste(seed: Seed<'_>, text: &str) {
    let app = seed.app;
    seed.recipes();
    app.set_tab(Tab::Recipes);
    app.push(Route::RecipePresets);
    app.add_recipe_text(text.into());
}

/// The demo's imported Look under another ID, as another person shares it.
fn shared_look(seed: &Seed<'_>) -> SharedLook {
    let grf = seed
        .demo
        .look_content(DEMO_CUSTOM_ID)
        .expect("the demo's imported Look");
    let cover = Cover::for_name("Golden Hour");
    let grf = crate::domain::look_media::relabel(&grf, SHARED_ID, "Golden Hour", &cover)
        .expect("a relabelled Look");
    SharedLook { grf, cover }
}

/// A preset of `family` on the Look `id`.
fn recipe_of(family: Family, id: &str) -> Recipe {
    let mut recipe = presets()
        .into_iter()
        .flat_map(|p| p.recipes)
        .find(|r| r.family == family && matches!(r.look, RecipeLook::Effect { .. }))
        .expect("a preset on a Look");
    if let RecipeLook::Effect { code, .. } = &mut recipe.look {
        *code = effect_code(id);
    }
    recipe
}

/// Connected, with the share of `payload` open as from a `grkit://` link.
fn open(seed: Seed<'_>, payload: anyhow::Result<Vec<u8>>) {
    let app = seed.app;
    seed.recipes();
    app.set_tab(Tab::Recipes);
    let payload = payload.expect("a share payload");
    app.receive_share(format!("grkit://recipe#{}", share::to_text(&payload)));
}
