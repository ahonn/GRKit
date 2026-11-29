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
        key_text: "Change Settings on the Camera",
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
        key_text: "Add to Camera",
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
        key_text: "This recipe is for GR IV. The connected camera is GR III / GR IIIx, so it can't be added.",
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
        key_text: "Can't Read This Link",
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
        key_text: "Sharing Needs a Network",
        alert: true,
        seed: |seed| {
            let app = seed.app;
            seed.recipes();
            app.push(Route::RecipeDetail(1));
            seed.alert_after_frames(Alert::Share(ShareError::Offline));
        },
    },
];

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
