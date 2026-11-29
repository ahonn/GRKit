//! The phone library (design page 方案 · 手机库, section v2).

use grkit_core::cover::Cover;
use grkit_core::recipes::{Family, Look as RecipeLook, Recipe, effect_code, presets};
use grkit_core::share::{Shared, SharedLook};

use super::DemoScreen;
use super::seed::Seed;
use crate::dev::fake_looks::DEMO_CUSTOM_ID;
use crate::domain::library::{self, Origin};
use crate::store::{Route, Tab};

/// 2026-11-29, the snapshot time of the screens.
const SAVED: u64 = 1_795_910_400;

pub(super) const SCREENS: &[DemoScreen] = &[
    // PL11 — Film Looks without a camera: the phone, then the snapshot.
    DemoScreen {
        id: "PL11",
        key_text: "On This Phone",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            offline(&seed);
            seed_items(&seed);
            app.set_tab(Tab::Looks);
        },
    },
    // PL12 — Recipes without a camera.
    DemoScreen {
        id: "PL12",
        key_text: "On This Phone · GR III / GR IIIx",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            offline(&seed);
            seed_items(&seed);
            app.set_tab(Tab::Recipes);
        },
    },
    // PL13 — Film Looks with a camera, its Phone part.
    DemoScreen {
        id: "PL13",
        key_text: "Open one to put it on the camera.",
        alert: false,
        seed: |seed| {
            seed_items(&seed);
            seed.app.looks_part_signal().set(crate::store::Part::Phone);
            seed.looks();
        },
    },
    // PL4 — A recipe of the phone.
    DemoScreen {
        id: "PL4",
        key_text: "Delete from Phone",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            let items = seed_items(&seed);
            seed.recipes();
            app.push(Route::PhoneItem(items[0].clone()));
        },
    },
    // PL14 — A camera Look that the phone does not keep: Save to Phone.
    DemoScreen {
        id: "PL14",
        key_text: "Save to Phone",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.looks();
            app.push(Route::LookDetail(DEMO_CUSTOM_ID.into()));
        },
    },
    // PL8 — A camera Look that the phone keeps.
    DemoScreen {
        id: "PL8",
        key_text: "Imported · Saved on this phone",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            let grf = seed
                .demo
                .look_content(DEMO_CUSTOM_ID)
                .expect("the demo Look");
            let look = SharedLook {
                grf,
                cover: Cover::for_name("My LUT"),
            };
            let item = library::new_item(&Shared::Look(look), "My LUT", Origin::Camera, SAVED)
                .expect("an item");
            app.seed_phone_items(vec![item]);
            seed.looks();
            app.push(Route::LookDetail(DEMO_CUSTOM_ID.into()));
        },
    },
    // PL17 — Film Looks without a camera and with nothing kept.
    DemoScreen {
        id: "PL17",
        key_text: "No Film Looks on This Phone",
        alert: false,
        seed: |seed| {
            let app = seed.app;
            seed.disconnected();
            app.set_tab(Tab::Looks);
        },
    },
];

/// Not connected, with the saved GR III's snapshot.
fn offline(seed: &Seed<'_>) {
    let app = seed.app;
    let mut looks = None;
    seed.demo.edit_looks(|f| looks = Some(f.snapshot()));
    let mut recipes = None;
    seed.demo.edit_recipes(|r| recipes = Some(r.clone()));
    Seed {
        app,
        demo: seed.demo,
    }
    .saved();
    app.seed_status(None);
    app.seed_package(None);
    app.seed_snapshot(
        "DEMO-GR3".into(),
        looks.expect("demo Looks"),
        recipes.expect("demo recipes"),
        SAVED,
    );
}

/// The demo's imported Look under another name, as the phone keeps it.
fn kept_look(seed: &Seed<'_>, id: &str, name: &str) -> SharedLook {
    let grf = seed
        .demo
        .look_content(DEMO_CUSTOM_ID)
        .expect("the demo Look");
    let cover = Cover::for_name(name);
    let grf = crate::domain::look_media::relabel(&grf, id, name, &cover).expect("a Look");
    SharedLook { grf, cover }
}

fn recipe(family: Family, name: &str, look: Option<&str>) -> Recipe {
    let mut recipe = presets()
        .into_iter()
        .flat_map(|p| p.recipes)
        .find(|r| {
            r.family == family
                && match look {
                    Some(_) => matches!(r.look, RecipeLook::Effect { .. }),
                    None => matches!(r.look, RecipeLook::Native(_)),
                }
        })
        .expect("a preset");
    if let (Some(id), RecipeLook::Effect { code, .. }) = (look, &mut recipe.look) {
        *code = effect_code(id);
    }
    recipe.name = name.into();
    recipe
}

/// The collection of the screens: two Looks and three recipes. The IDs of
/// the recipes come first.
fn seed_items(seed: &Seed<'_>) -> Vec<String> {
    let gold = kept_look(seed, "lut-gold-200-pushed", "Gold 200 Pushed");
    let night = kept_look(seed, "lut-night-cine", "Night Cine");
    let golden = Shared::Recipe {
        recipe: recipe(Family::Gr3, "Golden Hour", Some("lut-gold-200-pushed")),
        look_id: Some("lut-gold-200-pushed".into()),
        look: Some(gold.clone()),
    };
    let street = Shared::Recipe {
        recipe: recipe(Family::Gr3, "Street Nega", None),
        look_id: None,
        look: None,
    };
    let mono = Shared::Recipe {
        recipe: recipe(Family::Gr4, "Mono Street", None),
        look_id: None,
        look: None,
    };
    let items: Vec<_> = [
        (golden, "Golden Hour", 5),
        (street, "Street Nega", 4),
        (mono, "Mono Street", 3),
        (Shared::Look(gold), "Gold 200 Pushed", 2),
        (Shared::Look(night), "Night Cine", 1),
    ]
    .into_iter()
    .map(|(shared, name, age)| {
        library::new_item(&shared, name, Origin::Share, SAVED - age).expect("an item")
    })
    .collect();
    let ids = items.iter().map(|i| i.id.clone()).collect();
    seed.app.seed_phone_items(items);
    ids
}
