use super::*;
use crate::domain::LookSource;
use crate::domain::looks::Look as CameraLook;
use crate::domain::recipes::RecipeItem;
use grkit_core::cover::Cover;
use grkit_core::gr2_looks;
use grkit_core::recipes::{effect_code, presets};

fn camera_look(id: &str, content_hash: &str, stored: bool) -> CameraLook {
    CameraLook {
        id: id.into(),
        name: id.into(),
        content_hash: content_hash.into(),
        enabled: !stored,
        position: 0,
        source: LookSource::Custom,
        loaded: !stored,
        selected: false,
        used_by: 0,
        uses: Vec::new(),
        pending: None,
        edits: Vec::new(),
        cover: None,
        default_cover: None,
        stored,
    }
}

fn snapshot(looks: Vec<CameraLook>) -> LooksSnapshot {
    let (stored, looks) = looks.into_iter().partition(|l| l.stored);
    LooksSnapshot {
        looks,
        stored,
        ..Default::default()
    }
}

fn recipes(items: Vec<RecipeItem>) -> RecipesSnapshot {
    RecipesSnapshot {
        boot_id: "boot".into(),
        recipes: items,
        max_on: 40,
        max_listed: 64,
        undo: 0,
        unreadable: 0,
        unreadable_on: Vec::new(),
        skipped: Vec::new(),
        image_control: None,
    }
}

fn item(id: u32, recipe: Recipe) -> RecipeItem {
    RecipeItem {
        id,
        name: Some(recipe.name.clone()),
        enabled: true,
        current: false,
        effect_id: None,
        effect_name: None,
        ready: true,
        effect_stored: false,
        recipe,
    }
}

/// An imported Look whose icon its cover draws, as the camera keeps it.
fn imported(id: &str) -> SharedLook {
    let (mut effect, _) = grkit_core::effects::decode(&grkit_core::testing::effect(id)).unwrap();
    effect.name = "Shared".into();
    let cover = Cover::for_name("Shared");
    let grf = effect.encode(&cover.pixels().unwrap()).unwrap();
    SharedLook { grf, cover }
}

/// A GR III recipe on the Look `id`.
fn recipe_on(id: &str) -> Recipe {
    let mut recipe = presets()
        .into_iter()
        .flat_map(|p| p.recipes)
        .find(|r| r.family == Family::Gr3 && matches!(r.look, RecipeLook::Effect { .. }))
        .unwrap();
    let RecipeLook::Effect { code, .. } = &mut recipe.look else {
        unreachable!()
    };
    *code = effect_code(id);
    recipe
}

#[test]
fn a_link_is_found_in_each_form_and_in_a_message() {
    let payload = "AQEBBQAAKJd-kR4AgTOW1ASQBAAAAAAAAApCZW5uZXQgODAw";
    for text in [
        format!("https://grkit.app/recipe#{payload}"),
        format!("看看这个配方 grkit.app/recipe#{payload} 很好看"),
        format!("grkit://recipe#{payload}"),
        format!("HTTPS://GRKIT.APP/RECIPE#{payload}."),
    ] {
        assert_eq!(
            find_link(&text),
            Some(LinkRef::Payload(payload.into())),
            "{text}"
        );
    }
    assert_eq!(
        find_link("Odd Film · GRKit\nhttps://s.grkit.app/k3v9qx2m7a"),
        Some(LinkRef::Short("k3v9qx2m7a".into()))
    );
    assert_eq!(
        find_link("HTTPS://S.GRKIT.APP/K3V9QX2M7A"),
        Some(LinkRef::Short("k3v9qx2m7a".into()))
    );
    assert_eq!(find_link("https://grkit.app/recipe"), None);
    assert_eq!(find_link("https://example.com/recipe#abc"), None);
    assert_eq!(
        payload_of_location(&format!("https://grkit.app/filmlook#{payload}")),
        Some(payload.into())
    );
    assert_eq!(payload_of_location("https://grkit.app/recipe"), None);
}

#[test]
fn the_plan_follows_the_look_and_the_camera() {
    let name = |_| "Mine".to_owned();
    let none = recipes(Vec::new());
    // A built-in Look that the camera lacks comes from the catalog; one that
    // it has needs nothing; one on the card only stays there.
    let builtin = recipe_on("portra-400-endura-v1");
    let shared = Shared::Recipe {
        recipe: builtin.clone(),
        look_id: Some("portra-400-endura-v1".into()),
        look: None,
    };
    assert_eq!(
        plan(&shared, Family::Gr3, &snapshot(Vec::new()), &none, name),
        Plan::Add {
            recipe: Some(Box::new(builtin.clone())),
            look: LookStep::Catalog("portra-400-endura-v1".into())
        }
    );
    let have = snapshot(vec![camera_look("portra-400-endura-v1", "h", false)]);
    assert_eq!(
        plan(&shared, Family::Gr3, &have, &none, name),
        Plan::Add {
            recipe: Some(Box::new(builtin.clone())),
            look: LookStep::None
        }
    );
    let stored = snapshot(vec![camera_look("portra-400-endura-v1", "h", true)]);
    assert!(matches!(
        plan(&shared, Family::Gr3, &stored, &none, name),
        Plan::Add {
            look: LookStep::Stored(_),
            ..
        }
    ));
    // Another camera line, and a recipe that the camera has with the same settings.
    assert_eq!(
        plan(&shared, Family::Gr4, &have, &none, name),
        Plan::OtherFamily(Family::Gr3)
    );
    let mut twin = builtin.clone();
    twin.name = "Other".into();
    twin.hidden = true;
    assert_eq!(
        plan(
            &shared,
            Family::Gr3,
            &have,
            &recipes(vec![item(7, twin)]),
            name
        ),
        Plan::Duplicate("Mine".into())
    );
    // A firmware Look is unlocked, not sent.
    let firmware = Shared::Recipe {
        recipe: recipe_on(gr2_looks::EFFECT_ID),
        look_id: Some(gr2_looks::EFFECT_ID.into()),
        look: None,
    };
    assert!(matches!(
        plan(&firmware, Family::Gr3, &have, &none, name),
        Plan::Add {
            look: LookStep::Unlock(_),
            ..
        }
    ));
}

#[test]
fn an_imported_look_goes_on_under_a_free_id() {
    let name = |_| String::new();
    let none = recipes(Vec::new());
    let look = imported("lut-shared");
    let recipe = recipe_on("lut-shared");
    let shared = Shared::Recipe {
        recipe: recipe.clone(),
        look_id: Some("lut-shared".into()),
        look: Some(look.clone()),
    };
    // New on this camera: as it came.
    assert_eq!(
        plan(&shared, Family::Gr3, &snapshot(Vec::new()), &none, name),
        Plan::Add {
            recipe: Some(Box::new(recipe.clone())),
            look: LookStep::Put {
                look: look.clone(),
                id: "lut-shared".into()
            }
        }
    );
    // The same file: nothing to put.
    let hash = grkit_core::packaging::sha256(&look.grf);
    let same = snapshot(vec![camera_look("lut-shared", &hash, false)]);
    assert!(matches!(
        plan(&shared, Family::Gr3, &same, &none, name),
        Plan::Add {
            look: LookStep::None,
            ..
        }
    ));
    assert_eq!(
        plan(&Shared::Look(look.clone()), Family::Gr3, &same, &none, name),
        Plan::HaveLook("lut-shared".into())
    );
    // Another file with its ID: the Look and the recipe move to the next ID.
    let other = snapshot(vec![camera_look("lut-shared", "other", false)]);
    let Plan::Add {
        recipe: Some(moved),
        look: LookStep::Put { look: put, id },
    } = plan(&shared, Family::Gr3, &other, &none, name)
    else {
        panic!("a put under another ID")
    };
    assert_eq!(id, "lut-shared-2");
    assert_eq!(put.id().unwrap(), id);
    assert!(matches!(moved.look, RecipeLook::Effect { code, .. } if code == effect_code(&id)));
}

#[test]
fn a_recipe_payload_decodes_to_what_was_shared() {
    let look = imported("lut-shared");
    let recipe = recipe_on("lut-shared");
    let payload = recipe_payload(&recipe, Some("lut-shared"), Some(&look)).unwrap();
    let Shared::Recipe {
        recipe: back,
        look: Some(back_look),
        ..
    } = share::decode(&payload).unwrap()
    else {
        panic!("a recipe")
    };
    assert_eq!(back.look, recipe.look);
    assert_eq!(back_look, look);
    assert!(look_payload(&look).is_ok());
    assert!(is_imported("lut-x") && !is_imported("portra-400-endura-v1"));
    assert!(is_firmware_look("gr4-mono-standard") && !is_firmware_look("lut-x"));
}

#[test]
fn a_share_that_the_service_cannot_read_is_unavailable() {
    let body = r#"{"status":422,"code":"invalid_share"}"#;
    assert_eq!(share_error(422, body), ShareError::Unavailable);
}
