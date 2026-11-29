use super::*;
use crate::recipes::presets;
use serde_json::Value;

/// Each catalog effect as an imported Look: its ID under `lut-`, and the
/// default cover of its name as icon. Native looks stay out.
fn imported_catalog() -> Vec<SharedLook> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../effects");
    let mut dirs: Vec<_> = std::fs::read_dir(root)
        .unwrap()
        .map(|d| d.unwrap().path())
        .collect();
    dirs.sort();
    dirs.into_iter()
        .filter_map(|dir| {
            let text = std::fs::read(dir.join("effect.json")).ok()?;
            let definition: Value = serde_json::from_slice(&text).unwrap();
            let grf = effects::compile_definition(&definition).unwrap();
            let (mut effect, _) = effects::decode(&grf).unwrap();
            if effect.native_look.is_some() {
                return None;
            }
            effect.id = format!("lut-{}", effect.id)
                .chars()
                .take(effects::ID_MAX)
                .collect();
            let cover = Cover::for_name(&effect.name);
            let grf = effect.encode(&cover.pixels().unwrap()).unwrap();
            Some(SharedLook { grf, cover })
        })
        .collect()
}

/// The recipe as a receiver gets it: on and shown.
fn received(recipe: &Recipe) -> Recipe {
    let mut recipe = recipe.clone();
    recipe.enabled = true;
    recipe.hidden = false;
    recipe
}

#[test]
fn each_catalog_effect_comes_back_byte_for_byte_and_small() {
    let looks = imported_catalog();
    assert!(looks.len() >= 20, "{} effects", looks.len());
    let mut sizes = Vec::new();
    for look in &looks {
        let data = encode_look_data(look).unwrap();
        sizes.push(data.len());
        assert_eq!(
            decode_look_data(&data).unwrap(),
            *look,
            "{}",
            look.id().unwrap()
        );
        let payload = encode_look(look).unwrap();
        assert_eq!(decode(&payload).unwrap(), Shared::Look(look.clone()));
    }
    sizes.sort();
    // About 1.1 K characters of a link for most Looks.
    assert!(sizes[sizes.len() / 2] < 1000, "{sizes:?}");
    assert!(*sizes.last().unwrap() < 1300, "{sizes:?}");
}

#[test]
fn each_preset_recipe_comes_back_with_its_look_id() {
    for preset in presets() {
        for recipe in &preset.recipes {
            let look_id =
                matches!(recipe.look, Look::Effect { .. }).then(|| preset.effect.unwrap());
            let payload = encode_recipe(recipe, look_id, None).unwrap();
            assert!(
                payload.len() < 70,
                "{} is {} bytes",
                preset.id,
                payload.len()
            );
            let expected = Shared::Recipe {
                recipe: received(recipe),
                look_id: look_id.map(str::to_owned),
                look: None,
            };
            assert_eq!(decode(&payload).unwrap(), expected, "{}", preset.id);
            assert_eq!(
                decode(&from_text(&to_text(&payload)).unwrap()).unwrap(),
                expected
            );
        }
    }
}

#[test]
fn a_recipe_carries_its_imported_look() {
    let look = imported_catalog().remove(0);
    let id = look.id().unwrap();
    let mut recipe = presets()
        .into_iter()
        .find(|p| p.effect.is_some())
        .unwrap()
        .recipes
        .remove(0);
    let Look::Effect { code, .. } = &mut recipe.look else {
        panic!("an effect recipe")
    };
    *code = effect_code(&id);
    let payload = encode_recipe(&recipe, Some(&id), Some(&look)).unwrap();
    assert!(payload.len() < 1200, "{} bytes", payload.len());
    assert_eq!(
        decode(&payload).unwrap(),
        Shared::Recipe {
            recipe: received(&recipe),
            look_id: Some(id.clone()),
            look: Some(look.clone())
        }
    );
    // The Look must be the one that the words name, and only imported Looks
    // travel as data.
    assert!(encode_recipe(&recipe, Some("lut-other"), Some(&look)).is_err());
    assert!(encode_recipe(&recipe, None, None).is_err());
    let (mut builtin, icon) = effects::decode(&look.grf).unwrap();
    builtin.id = "portra-400-endura-v1".into();
    let builtin = SharedLook {
        grf: builtin.encode(&icon).unwrap(),
        cover: look.cover.clone(),
    };
    assert!(encode_look_data(&builtin).is_err());
}

#[test]
fn the_format_of_version_1_stays() {
    let preset = presets()
        .into_iter()
        .find(|p| p.id == "bennet-800")
        .unwrap();
    let mut recipe = preset.recipes[0].clone();
    recipe.name = "Bennet 800".into();
    let text = to_text(&encode_recipe(&recipe, preset.effect, None).unwrap());
    assert_eq!(text, GOLDEN_BENNET_800);
}

/// The link text of `the_format_of_version_1_stays`. A change of it breaks
/// the links that people already shared.
const GOLDEN_BENNET_800: &str = "AQEBBQAAKJd-kR4AgTOW1ASQBAAAAAAAAApCZW5uZXQgODAw";

#[test]
fn the_decoder_refuses_what_it_cannot_trust() {
    let look = imported_catalog().remove(0);
    let payload = encode_look(&look).unwrap();
    // A newer version asks for an update.
    let mut newer = payload.clone();
    newer[0] = VERSION + 1;
    assert_eq!(
        decode(&newer)
            .unwrap_err()
            .downcast::<NewerVersion>()
            .unwrap(),
        NewerVersion(VERSION + 1)
    );
    // A cut link, an unknown kind.
    assert!(decode(&payload[..payload.len() - 3]).is_err());
    let mut kind = payload.clone();
    kind[1] = 9;
    assert!(decode(&kind).is_err());
    // An unknown tag is skipped.
    let mut tagged = payload.clone();
    tagged.extend([9, 2, 0xaa, 0xbb]);
    assert_eq!(decode(&tagged).unwrap(), Shared::Look(look.clone()));
    // Data that grows past the limit.
    let mut encoder = DeflateEncoder::new(Vec::new(), Compression::best());
    encoder.write_all(&vec![0; LOOK_DATA_MAX * 4]).unwrap();
    let bomb = encoder.finish().unwrap();
    assert!(decode_look_data(&bomb)
        .unwrap_err()
        .to_string()
        .contains("too large"));
    // Text with a character outside base64url, or a cut quad.
    assert!(from_text("AB+C").is_err());
    assert!(from_text("ABCDE").is_err());
}

#[test]
fn base64url_round_trips_each_length() {
    for n in 0..40u8 {
        let bytes: Vec<u8> = (0..n).map(|i| i.wrapping_mul(37) ^ 0x5a).collect();
        let text = to_text(&bytes);
        assert!(text.bytes().all(|b| BASE64URL.contains(&b)));
        assert_eq!(from_text(&text).unwrap(), bytes);
    }
    assert_eq!(to_text(b"\xfb\xff"), "-_8");
}

#[test]
fn a_taken_id_moves_the_look_and_its_recipe_to_a_free_one() {
    let look = imported_catalog().remove(0);
    let id = look.id().unwrap();
    let taken_id = format!("{id}-2");
    let next = next_import_id(&id, |candidate, _| candidate == taken_id).unwrap();
    assert_eq!(next, format!("{id}-3"));
    let mut recipe = presets()
        .into_iter()
        .find(|p| p.effect.is_some())
        .unwrap()
        .recipes
        .remove(0);
    let moved = with_id(&look, Some(&mut recipe), &next).unwrap();
    assert_eq!(moved.id().unwrap(), next);
    assert!(matches!(recipe.look, Look::Effect { code, .. } if code == effect_code(&next)));
    // A code that another Look has is taken too.
    let code = effect_code(&format!("{id}-2"));
    assert_eq!(
        next_import_id(&id, |_, c| c == code).unwrap(),
        format!("{id}-3")
    );
}

#[test]
fn content_keys_ignore_names_covers_and_ids() {
    let looks = imported_catalog();
    let (a, b) = (&looks[0], &looks[1]);
    let key = look_content_key(&a.grf).unwrap();
    // Another ID, name, and icon: the same Look.
    let moved = with_id(a, None, "lut-moved").unwrap();
    let (mut effect, _) = effects::decode(&moved.grf).unwrap();
    effect.name = "Renamed".into();
    let renamed = effect
        .encode(&Cover::for_name("Renamed").pixels().unwrap())
        .unwrap();
    assert_eq!(look_content_key(&renamed).unwrap(), key);
    assert_ne!(look_content_key(&b.grf).unwrap(), key);
    // A recipe keeps its key when its Look moves to another code and when it
    // is renamed; its Look's content is part of it.
    let mut recipe = presets()
        .into_iter()
        .flat_map(|p| p.recipes)
        .find(|r| matches!(r.look, Look::Effect { .. }))
        .unwrap();
    let recipe_key = recipe_content_key(&recipe, Some(&key)).unwrap();
    recipe.name = "Other".into();
    if let Look::Effect { code, .. } = &mut recipe.look {
        *code = effect_code("lut-moved");
    }
    assert_eq!(recipe_content_key(&recipe, Some(&key)).unwrap(), recipe_key);
    let other_look = look_content_key(&b.grf).unwrap();
    assert_ne!(
        recipe_content_key(&recipe, Some(&other_look)).unwrap(),
        recipe_key
    );
    // On a built-in Look, the code names the Look.
    let builtin = recipe_content_key(&recipe, None).unwrap();
    if let Look::Effect { code, .. } = &mut recipe.look {
        *code = effect_code("portra-400-endura-v1");
    }
    assert_ne!(recipe_content_key(&recipe, None).unwrap(), builtin);
}
