use super::*;
use grkit_core::recipes::{Look as RecipeLook, effect_code, presets};

/// A fresh directory for one test.
fn temp_root(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("grkit-library-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

fn imported(id: &str, name: &str) -> SharedLook {
    let (mut effect, _) = grkit_core::effects::decode(&grkit_core::testing::effect(id)).unwrap();
    effect.name = name.into();
    let cover = Cover::for_name(name);
    let grf = effect.encode(&cover.pixels().unwrap()).unwrap();
    SharedLook { grf, cover }
}

fn recipe_on(id: &str) -> Recipe {
    let mut recipe = presets()
        .into_iter()
        .flat_map(|p| p.recipes)
        .find(|r| r.family == Family::Gr3 && matches!(r.look, RecipeLook::Effect { .. }))
        .unwrap();
    if let RecipeLook::Effect { code, .. } = &mut recipe.look {
        *code = effect_code(id);
    }
    recipe
}

#[test]
fn items_are_saved_once_and_read_back() {
    let root = temp_root("save");
    let look = imported("lut-gold", "Gold");
    let shared = Shared::Recipe {
        recipe: recipe_on("lut-gold"),
        look_id: Some("lut-gold".into()),
        look: Some(look.clone()),
    };
    let item = new_item(&shared, "Golden Hour", Origin::Share, 10).unwrap();
    let (saved, new) = save(&root, &item).unwrap();
    assert!(new);
    // The same recipe with its Look under another ID is the same item.
    let moved = grkit_core::share::with_id(&look, None, "lut-gold-2").unwrap();
    let again = Shared::Recipe {
        recipe: recipe_on("lut-gold-2"),
        look_id: Some("lut-gold-2".into()),
        look: Some(moved),
    };
    let (have, new) = save(
        &root,
        &new_item(&again, "Copy", Origin::Camera, 20).unwrap(),
    )
    .unwrap();
    assert!(!new);
    assert_eq!(have.id, saved.id);
    let items = load(&root);
    assert_eq!(items, vec![saved.clone()]);
    // The item gives back the share that adds it.
    let Some(Shared::Recipe {
        recipe,
        look: Some(back),
        ..
    }) = items[0].shared()
    else {
        panic!("a recipe with its Look")
    };
    assert_eq!(recipe.name, "Golden Hour");
    assert_eq!(back, look);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_rename_writes_the_look_and_a_delete_removes_it() {
    let root = temp_root("rename");
    let item = new_item(
        &Shared::Look(imported("lut-gold", "Gold")),
        "Gold",
        Origin::Import,
        1,
    )
    .unwrap();
    save(&root, &item).unwrap();
    let renamed = rename(&root, &item.id, "Warm Gold").unwrap();
    let (effect, _) = grkit_core::effects::decode(&renamed.look.as_ref().unwrap().grf).unwrap();
    assert_eq!(effect.name, "Warm Gold");
    assert_eq!(renamed.look.unwrap().cover, Cover::for_name("Warm Gold"));
    assert_eq!(load(&root)[0].file.name, "Warm Gold");
    // A new cover goes into the file too, which a share sends.
    let cover = Cover::for_name("Kodak Gold 200");
    let covered = set_cover(&root, &item.id, &cover).unwrap();
    let look = covered.look.unwrap();
    let (effect, icon) = grkit_core::effects::decode(&look.grf).unwrap();
    assert_eq!((effect.name.as_str(), &look.cover), ("Warm Gold", &cover));
    assert!(cover.matches(&icon));
    delete(&root, &item.id).unwrap();
    assert!(load(&root).is_empty());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_newer_item_is_read_only_and_unknown_fields_stay() {
    let root = temp_root("newer");
    let item = new_item(
        &Shared::Look(imported("lut-gold", "Gold")),
        "Gold",
        Origin::Import,
        1,
    )
    .unwrap();
    save(&root, &item).unwrap();
    // A field that a newer app added survives a rename here.
    let path = root.join(&item.id).join(ITEM_FILE);
    let mut value: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    value["tags"] = serde_json::json!(["warm"]);
    fs::write(&path, serde_json::to_vec(&value).unwrap()).unwrap();
    rename(&root, &item.id, "Gold 2").unwrap();
    let value: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(value["tags"], serde_json::json!(["warm"]));
    // A newer version is listed by name and never changed.
    let mut value = value;
    value["version"] = serde_json::json!(VERSION + 1);
    fs::write(&path, serde_json::to_vec(&value).unwrap()).unwrap();
    let items = load(&root);
    assert!(items[0].read_only);
    assert!(rename(&root, &item.id, "Gold 3").is_err());
    assert!(delete(&root, &item.id).is_err());
    let _ = fs::remove_dir_all(&root);
}
