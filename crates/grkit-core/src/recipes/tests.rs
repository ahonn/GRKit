use super::file::file_records;
use super::layout::*;
use super::words::setting_values;
use super::*;
use crate::abi::RECIPE_WORDS;
use crate::native;

fn index(label: &str) -> usize {
    native::TYPES.iter().position(|t| t.label == label).unwrap()
}

pub(crate) fn sample() -> Vec<Recipe> {
    vec![
        Recipe {
            name: "Portra Days".into(),
            family: Family::Gr3,
            look: Look::Effect {
                code: 0x1234,
                adjustments: [4, 5, 3, 4, 4, 4, 4, 8, 0],
                keep_color: 2,
            },
            grain: Some(Grain { level: 2, size: 0 }),
            glow: Some(Glow {
                bloom: 1,
                halation: 3,
                halation_color: Some(2),
                halation_size: None,
                softness: None,
            }),
            grain_style: Some(1),
            grain_tone: Some(1),
            dust: None,
            border: Some(Border {
                style: 2,
                color: Some(1),
            }),
            white_balance: Some(WhiteBalance {
                mode: 4,
                shift_ba: 17,
                shift_gm: 12,
                kelvin: 5500,
            }),
            corrections: [Some(2), None, Some(1), Some(0)],
            exposure: Exposure {
                compensation: Some(-2),
                iso_limit: Some(3200),
                metering: Some(Metering::Spot),
                nd: Some(Nd::Auto),
            },
            enabled: true,
            hidden: false,
            number: 0,
            id: 0,
            later_settings: None,
        },
        Recipe {
            name: "Nega 2".into(),
            family: Family::Gr4,
            look: Look::Native(NativeLook {
                image_type: index("NegativeFilm"),
                levels: [6, 3, 4, 2, 4, 4, 5, 4, 7],
                tone: 0,
                intensity: 0,
                filter: 0,
                grain_strength: 2,
                grain_size: 1,
                solarization: 0,
            }),
            grain: None,
            glow: None,
            grain_style: None,
            grain_tone: None,
            dust: None,
            border: Some(Border {
                style: 0,
                color: None,
            }),
            white_balance: Some(WhiteBalance {
                mode: 14,
                shift_ba: 14,
                shift_gm: 14,
                kelvin: 3200,
            }),
            corrections: [None; 4],
            exposure: Exposure::default(),
            enabled: true,
            hidden: false,
            number: 0,
            id: 0,
            later_settings: None,
        },
        Recipe {
            name: "Solar".into(),
            family: Family::Gr4Monochrome,
            look: Look::Native(NativeLook {
                image_type: index("MonochromeSolarization"),
                levels: [4, 4, 5, 4, 4, 4, 3, 4, 6],
                tone: 1,
                intensity: 0,
                filter: 0,
                grain_strength: 0,
                grain_size: 0,
                solarization: 2,
            }),
            grain: Some(Grain { level: 4, size: 3 }),
            glow: Some(Glow {
                bloom: 0,
                halation: 2,
                halation_color: None,
                halation_size: None,
                softness: None,
            }),
            grain_style: None,
            grain_tone: None,
            dust: None,
            border: None,
            white_balance: None,
            corrections: [Some(0), Some(4), Some(0), Some(5)],
            exposure: Exposure::default(),
            enabled: true,
            hidden: false,
            number: 0,
            id: 0,
            later_settings: None,
        },
    ]
}

#[test]
fn a_library_round_trips() {
    let recipes = sample();
    let bytes = encode(&recipes).unwrap();
    assert_eq!(bytes.len(), HEADER_SIZE + 3 * RECORD_SIZE);
    assert_eq!(decode(&bytes).unwrap(), recipes);
    // Each word stays below 2^29, as the camera checks.
    for recipe in &recipes {
        assert!(recipe.words().unwrap().iter().all(|&w| w < WORD_LIMIT));
    }
}

#[test]
fn the_words_follow_the_camera_layout() {
    let words = sample()[1].words().unwrap();
    // Film Look Off, the native type + 1, ColorTemp1 + 1, no shift.
    assert_eq!(words[0], USED | LOOK_OFF);
    assert_eq!(words[2] & 31, index("NegativeFilm") as u32 + 1);
    assert_eq!(words[2] >> MODE_SHIFT & 31, 15);
    assert_eq!(words[3] & 1023, 70);
    assert_eq!(words[3] >> NATIVE_GRAIN_SHIFT & 3, 2);
    // Saturation 6 is digit 2, the first and lowest.
    assert_eq!(words[1] % 9, 2);
    let effect = sample()[0].words().unwrap();
    assert_eq!(effect[0] & 3, LOOK_EFFECT);
    assert_eq!(effect[0] >> CODE_SHIFT & CODE_MASK, 0x1234);
    assert_eq!(effect[0] >> GRAIN_LEVEL_SHIFT & 7, 2);
    // The kept color Yellow in the bits of the native filter.
    assert_eq!(effect[NATIVE_WORD] >> FILTER_SHIFT & FILTER_MASK, 2);
    assert_eq!(effect[3] >> CORRECTION_SHIFT & 7, 3);
    assert_eq!(effect[3] >> (CORRECTION_SHIFT + 3) & 7, 0);
    // Bloom 1, Halation 3, color 2: held bit, then the value.
    assert_eq!(effect[MODULE_WORD] & 0x1ff, 0b101_111_011);
    // -2/3 stop is -4 sixths + 31, ISO 3200 the 16th third stop, Spot 2 + 1,
    // ND Auto 0 + 1.
    assert_eq!(effect[MODULE_WORD] >> EV_SHIFT & 63, 27);
    assert_eq!(effect[MODULE_WORD] >> ISO_SHIFT & 63, 16);
    assert_eq!(effect[MODULE_WORD] >> METERING_SHIFT & 7, 3);
    assert_eq!(effect[MODULE_WORD] >> ND_SHIFT & 3, 1);
    assert_eq!(words[MODULE_WORD], 0);
    // Without a color, the camera keeps its own.
    assert_eq!(sample()[2].words().unwrap()[MODULE_WORD], 0b101_001);
    // The border follows in the next word: Wide, then black, then the Grain
    // style Film-like, and after the bits of Extra Weak the Grain tone Slide.
    assert_eq!(SETTING_PLACES[3], (SETTINGS_WORD, 0));
    assert_eq!(SETTING_PLACES[5], (SETTINGS_WORD, 6));
    assert_eq!(SETTING_PLACES[8], (SETTINGS_WORD, 10));
    assert_eq!(effect[SETTINGS_WORD], 0b1100_1111_0101);
    // Border Off holds no color.
    assert_eq!(words[SETTINGS_WORD], 0b0001);
    assert_eq!(sample()[2].words().unwrap()[SETTINGS_WORD], 0);
}

#[test]
fn exposure_values_that_the_camera_does_not_have_are_rejected() {
    let mut recipes = sample();
    recipes[0].exposure.compensation = Some(16);
    assert!(recipes[0].check().is_err(), "more than 5 stops");
    let mut recipes = sample();
    recipes[0].exposure.iso_limit = Some(204_800);
    assert!(recipes[0].check().is_err(), "GR III stops at ISO 102400");
    recipes[0].exposure.iso_limit = Some(3000);
    assert!(recipes[0].check().is_err(), "not a third stop");
    recipes[1].exposure.iso_limit = Some(204_800);
    assert!(recipes[1].check().is_ok());
    // A library recipe holds its compensation in thirds.
    assert!(Exposure::of_bits(30 << EV_SHIFT).is_err());
}

#[test]
fn the_recipe_file_round_trips_and_keeps_the_import() {
    let mut recipes = sample()
        .into_iter()
        .filter(|recipe| recipe.family == Family::Gr3)
        .collect::<Vec<_>>();
    let mut camera = recipes[0].clone();
    camera.name = String::new();
    camera.number = 2;
    camera.hidden = true;
    recipes.push(camera);
    let previous = format!(
        "{}\r\n123\r\n991000000\r\n5\r\n",
        crate::runtime::RECIPE_IMPORTED_KEY
    );
    let text = write_recipe_file(&recipes, Family::Gr3, &previous).unwrap();
    assert!(text.contains(&format!(
        "{}\r\n123\r\n",
        crate::runtime::RECIPE_IMPORTED_KEY
    )));
    assert_eq!(read_recipe_file(&text, Family::Gr3), recipes);
    // Recipe 1 has the automatic name and number 2, and is hidden.
    let w0 = recipes[1].words().unwrap()[0];
    assert_eq!(w0 >> NUMBER_SHIFT & 15, 2);
    assert_eq!(w0 >> 28 & 1, 1);
    assert!(text.contains(&format!("991000001\r\n{w0}\r\n")));
    // A package record keeps the automatic name, as the recipe file does.
    assert_eq!(decode(&encode(&recipes).unwrap()).unwrap(), recipes);
}

/// A recipe of the card that the site cannot read stays in the file
/// that the site writes: after the recipes of its on or off, and off
/// past `ON_MAX`.
#[test]
fn a_write_keeps_the_recipes_that_the_site_cannot_read() {
    let gr3 = |recipe: &Recipe| recipe.family == Family::Gr3;
    let recipes: Vec<Recipe> = sample().into_iter().filter(gr3).collect();
    let mut card = recipes.clone();
    card[0].name = "Card".into();
    let mut previous = write_recipe_file(&card, Family::Gr3, "").unwrap();
    // A recipe word with a look that no build has, which is on, and its
    // name "Odd".
    let odd = USED | 3;
    let slot = card.len();
    let names = RECIPE_WORDS * crate::abi::RECIPE_SLOTS;
    let name = u32::from(b'O') | u32::from(b'd') << 7 | u32::from(b'd') << 14;
    for (key, value) in [
        (crate::runtime::recipe_key(slot * RECIPE_WORDS), odd),
        (
            crate::runtime::recipe_key(names + slot * crate::abi::RECIPE_NAME_WORDS),
            name,
        ),
    ] {
        previous.push_str(&format!("{key}\r\n{value}\r\n"));
    }
    assert_eq!(read_recipe_file(&previous, Family::Gr3), card);
    let text = write_recipe_file(&recipes, Family::Gr3, &previous).unwrap();
    assert_eq!(read_recipe_file(&text, Family::Gr3), recipes);
    let records = file_records(&text);
    assert_eq!(records.len(), recipes.len() + 1);
    let last = &records[recipes.len()];
    assert_eq!((last.words[0], last.name[0]), (odd, name));
    assert!(last.on());
    // With `ON_MAX` recipes on, it turns off; with `LIBRARY_MAX` recipes,
    // it does not fit.
    let mut full = vec![recipes[0].clone(); ON_MAX];
    let text = write_recipe_file(&full, Family::Gr3, &previous).unwrap();
    assert!(!file_records(&text)[ON_MAX].on());
    full.resize(
        LIBRARY_MAX,
        Recipe {
            enabled: false,
            ..recipes[0].clone()
        },
    );
    assert!(write_recipe_file(&full, Family::Gr3, &previous).is_err());
}

#[test]
fn glow_holds_bloom_and_halation_together() {
    let decode = |module: u32, settings: u32| {
        let mut w = [0; RECIPE_WORDS];
        (w[MODULE_WORD], w[SETTINGS_WORD]) = (module, settings);
        let mut recipe = sample()[0].clone();
        recipe.set_setting_values(setting_values(&w))
    };
    assert!(decode(0b011, 0).is_err());
    assert!(decode(0b111_000_000, 0).is_err());
    assert!(
        decode(0, 0b11_0000).is_err(),
        "a border color holds a border"
    );
    assert!(decode(0b001_001, 0b11_0101).is_ok());
    let mut recipes = sample();
    recipes[1].border = Some(Border {
        style: 0,
        color: Some(1),
    });
    assert!(
        recipes[1].check().is_err(),
        "a border that is off has no color"
    );
    recipes[1].border = Some(Border {
        style: 4,
        color: None,
    });
    assert!(recipes[1].check().is_err(), "four border styles");
    recipes[2].glow = Some(Glow {
        bloom: 0,
        halation: 2,
        halation_color: Some(1),
        halation_size: None,
        softness: None,
    });
    assert!(
        recipes[2].check().is_err(),
        "Monochrome has no Halation color"
    );
    recipes[0].glow = Some(Glow {
        bloom: 5,
        halation: 0,
        halation_color: None,
        halation_size: None,
        softness: None,
    });
    assert!(recipes[0].check().is_err(), "Extra Weak is the last value");
}

/// Extra Weak, value 4 of Bloom and of Halation, is Weak in their bits, which
/// an earlier build applies, and a bit of its own in SETTINGS_WORD.
#[test]
fn extra_weak_is_weak_with_a_later_bit() {
    let mut recipe = sample()[0].clone();
    recipe.glow = Some(Glow {
        bloom: 4,
        halation: 4,
        halation_color: Some(2),
        halation_size: None,
        softness: None,
    });
    recipe.check().unwrap();
    let words = recipe.words().unwrap();
    // Bloom 1, Halation 1, color 2, as Weak.
    assert_eq!(words[MODULE_WORD] & 0x1ff, 0b101_011_011);
    assert_eq!(SETTING_PLACES[6], (SETTINGS_WORD, 8));
    assert_eq!(SETTING_PLACES[7], (SETTINGS_WORD, 9));
    assert_eq!(words[SETTINGS_WORD] >> 8 & 0b11, 0b11);
    let read = Recipe::from_words(recipe.name.clone(), recipe.family, words).unwrap();
    assert_eq!(read.glow, recipe.glow);
    // Without the later bit, an earlier build reads Weak.
    let mut earlier = words;
    earlier[SETTINGS_WORD] &= !(0b11 << 8);
    let weak = Recipe::from_words(recipe.name.clone(), recipe.family, earlier).unwrap();
    assert_eq!(
        weak.glow.map(|glow| (glow.bloom, glow.halation)),
        Some((1, 1))
    );
    // The later bit holds only with Weak.
    let mut medium = words;
    medium[MODULE_WORD] = medium[MODULE_WORD] & !0b110 | 0b100;
    assert!(Recipe::from_words(recipe.name, recipe.family, medium).is_err());
}

#[test]
fn values_that_the_camera_does_not_have_are_rejected() {
    let mut recipes = sample();
    recipes[0].family = Family::Gr4Monochrome;
    assert!(
        recipes[0].check().is_err(),
        "Monochrome has no white balance"
    );
    let mut recipes = sample();
    let Look::Native(look) = &mut recipes[1].look else {
        unreachable!()
    };
    look.image_type = index("CinemaYellow");
    recipes[1].family = Family::Gr3;
    assert!(recipes[1].check().is_err(), "GR III has no Cinema");
    let mut recipes = sample();
    recipes[2].corrections[0] = Some(3);
    assert!(
        recipes[2].check().is_err(),
        "highlight correction has 3 values"
    );
    let mut recipes = sample();
    recipes[0].name = "A name that is too long".into();
    assert!(recipes[0].check().is_err());
    // An empty name is the automatic name of the camera.
    recipes[0].name.clear();
    assert!(recipes[0].check().is_ok());
    recipes[0].name = "負片".into();
    assert!(
        recipes[0].check().is_err(),
        "the English font draws only ASCII"
    );
    assert!(encode(&vec![sample()[0].clone(); LIBRARY_MAX + 1]).is_err());
}

/// A library holds `LIBRARY_MAX` recipes, at most `ON_MAX` of them on. The
/// recipe file has those that are on first; a recipe that is off keeps
/// its off bit through the file and the package library.
#[test]
fn recipes_that_are_off_follow_those_that_are_on() {
    let mut recipes = vec![sample()[0].clone(); LIBRARY_MAX];
    for (index, recipe) in recipes.iter_mut().enumerate() {
        recipe.name = format!("R{index}");
        recipe.enabled = index >= LIBRARY_MAX - ON_MAX;
    }
    assert!(encode(&recipes).is_ok());
    let text = write_recipe_file(&recipes, Family::Gr3, "").unwrap();
    let read = read_recipe_file(&text, Family::Gr3);
    assert_eq!(read.len(), LIBRARY_MAX);
    assert!(read[..ON_MAX].iter().all(|recipe| recipe.enabled));
    assert!(read[ON_MAX..].iter().all(|recipe| !recipe.enabled));
    assert_eq!(read[0].name, format!("R{}", LIBRARY_MAX - ON_MAX));
    assert_eq!(read[ON_MAX].name, "R0");
    assert_eq!(decode(&encode(&recipes).unwrap()).unwrap(), recipes);
    // The off bit is bit 28 of word 4, past the exposure settings.
    assert_eq!(recipes[0].words().unwrap()[MODULE_WORD] >> 28, 1);
    recipes[0].enabled = true;
    let error = encode(&recipes).unwrap_err();
    assert!(format!("{error:#}").contains("At most 40"), "{error:#}");
    assert!(write_recipe_file(&recipes, Family::Gr3, "").is_err());
}

#[test]
fn the_effect_code_is_that_of_the_installer() {
    // FNV-1a of "portra-400" in the low 15 bits.
    let hash = "portra-400".bytes().fold(0x811c_9dc5u32, |h, b| {
        (h ^ u32::from(b)).wrapping_mul(0x0100_0193)
    });
    assert_eq!(u32::from(effect_code("portra-400")), hash & 0x7fff);
}

/// Each preset holds a recipe that the camera can hold, for distinct
/// camera lines, with the code of a built-in effect. A community recipe
/// names its author and its post.
#[test]
fn the_presets_are_recipes_of_the_camera() {
    for preset in presets() {
        assert!(encode(&preset.recipes).is_ok(), "{}", preset.id);
        let families: std::collections::BTreeSet<_> = preset
            .recipes
            .iter()
            .map(|recipe| recipe.family.code())
            .collect();
        assert_eq!(families.len(), preset.recipes.len(), "{}", preset.id);
        assert_eq!(
            preset.author.is_some(),
            preset.source.is_some(),
            "{}",
            preset.id
        );
        assert!(
            preset.source.is_none_or(|url| url.starts_with("https://")),
            "{}",
            preset.id
        );
        for recipe in &preset.recipes {
            // A whole look (runtime/recipes.h): each setting of the picture,
            // so the preset gives the same picture after any other recipe.
            // The sources of the presets give no exposure settings, so the
            // presets hold none and apply keeps those of the camera.
            assert!(
                matches!(recipe.look, Look::Effect { .. } | Look::Native(_)),
                "{}",
                preset.id
            );
            assert!(recipe.grain.is_some(), "{}", preset.id);
            let glow = recipe
                .glow
                .unwrap_or_else(|| panic!("{} has no Glow", preset.id));
            let color = !recipe.family.monochrome();
            assert_eq!(glow.halation_color.is_some(), color, "{}", preset.id);
            assert_eq!(recipe.white_balance.is_some(), color, "{}", preset.id);
            assert!(
                recipe.corrections.iter().all(Option::is_some),
                "{}",
                preset.id
            );
            assert_eq!(recipe.exposure, Exposure::default(), "{}", preset.id);
            match (&recipe.look, preset.effect) {
                (
                    Look::Effect {
                        code, adjustments, ..
                    },
                    Some(effect),
                ) => {
                    assert_eq!(*code, effect_code(effect));
                    // A preset keeps the Fn defaults of its effect: a
                    // stored 0 is the default, not a native 0.
                    assert_eq!(*adjustments, [0; 9], "{}", preset.id);
                    assert_eq!(recipe.words().unwrap()[1], 0, "{}", preset.id);
                    let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                        .join("../../effects")
                        .join(effect)
                        .join("effect.json");
                    assert!(source.exists(), "{} needs the effect {effect}", preset.id);
                }
                (Look::Effect { .. }, None) => panic!("{} names no effect", preset.id),
                (_, effect) => assert!(effect.is_none(), "{}", preset.id),
            }
        }
    }
}

/// The stored values of the CineStill preset name the settings that its
/// comment gives.
#[test]
fn the_cinestill_preset_holds_its_camera_settings() {
    let label = |labels: &native::Labels, stored: u8| {
        labels
            .values()
            .find(|(_, value)| *value == u32::from(stored))
            .map(|(label, _)| label)
    };
    let preset = presets()
        .into_iter()
        .find(|preset| preset.id == "cinestill-800t")
        .unwrap();
    for recipe in &preset.recipes {
        let balance = recipe.white_balance.unwrap();
        assert_eq!(native::WHITE_BALANCE[balance.mode].labels[0], Some("Auto"));
        assert_eq!(label(&native::SHIFT_BA, balance.shift_ba), Some("B10"));
        assert_eq!(label(&native::SHIFT_GM, balance.shift_gm), Some("NORMAL"));
        let corrections: Vec<_> = recipe
            .corrections
            .iter()
            .zip(&native::CORRECTIONS)
            .map(|(stored, correction)| label(&correction.labels, stored.unwrap()))
            .collect();
        assert_eq!(
            corrections,
            [Some("Auto"), Some("Off"), Some("Off"), Some("Low")]
        );
    }
}

#[test]
fn a_damaged_file_is_rejected() {
    let mut bytes = encode(&sample()).unwrap();
    bytes[HEADER_SIZE + 5] ^= 1;
    assert!(decode(&bytes).is_err());
    let bytes = encode(&sample()).unwrap();
    assert!(decode(&bytes[..bytes.len() - 1]).is_err());
}

/// Recipes of the sample line GR III with these names and IDs.
fn named(recipes: &[(&str, u32)]) -> Vec<Recipe> {
    let base = sample()
        .into_iter()
        .find(|recipe| recipe.family == Family::Gr3)
        .unwrap();
    recipes
        .iter()
        .map(|&(name, id)| Recipe {
            name: name.into(),
            id,
            ..base.clone()
        })
        .collect()
}

/// The IDs of the recipes of a recipe file.
fn file_ids(text: &str) -> Vec<u32> {
    read_recipe_file(text, Family::Gr3)
        .iter()
        .map(|recipe| recipe.id)
        .collect()
}

/// Each recipe keeps the ID that the site generated, and the file holds
/// each ID once: a recipe without one, or with one that an earlier recipe
/// has, goes without one, and INSTALL generates it.
#[test]
fn a_write_holds_each_id_once() {
    let text = write_recipe_file(&named(&[("A", 70_001), ("B", 9)]), Family::Gr3, "").unwrap();
    assert_eq!(file_ids(&text), [70_001, 9]);
    let text =
        write_recipe_file(&named(&[("A", 9), ("B", 9), ("C", 0)]), Family::Gr3, &text).unwrap();
    assert_eq!(file_ids(&text), [9, 0, 0]);
    // An ID out of range is no ID.
    let mut wrong = named(&[("D", crate::runtime::RECIPE_ID_MAX + 1)]);
    assert!(wrong[0].check().is_err());
    wrong[0].id = crate::runtime::RECIPE_ID_MAX;
    assert!(wrong[0].check().is_ok());
}

/// A recipe of the card that the site cannot read keeps its ID, unless a
/// recipe of the site has it.
#[test]
fn a_kept_recipe_keeps_its_id_unless_the_site_has_it() {
    use crate::runtime::{recipe_key, RECIPE_ID_KEY_BASE};
    let card = write_recipe_file(&named(&[("A", 5)]), Family::Gr3, "").unwrap();
    // A record with a look that no build has, with ID 6.
    let mut previous = card.clone();
    for (key, value) in [
        (recipe_key(RECIPE_WORDS), USED | 3),
        (RECIPE_ID_KEY_BASE + 1, 6),
    ] {
        previous.push_str(&format!("{key}\r\n{value}\r\n"));
    }
    let kept_id = |text: &str| file_records(text).last().unwrap().id;
    let text = write_recipe_file(&named(&[("A", 5)]), Family::Gr3, &previous).unwrap();
    assert_eq!(kept_id(&text), 6);
    let text = write_recipe_file(&named(&[("A", 6)]), Family::Gr3, &previous).unwrap();
    assert_eq!((file_ids(&text), kept_id(&text)), (vec![6], 0));
}

/// The recipe file holds recipes only: the mode dial keeps its settings in
/// its own file. A write of the site drops the keys of the user modes that
/// earlier builds kept after the IDs, and keeps the import hash.
#[test]
fn a_write_drops_the_keys_of_the_mode_dial() {
    use crate::runtime::{RECIPE_ID_KEY_BASE, RECIPE_IMPORTED_KEY, RECIPE_SLOTS};
    let recipes = named(&[("A", 11)]);
    let mut card = write_recipe_file(&recipes, Family::Gr3, "").unwrap();
    let dial = RECIPE_ID_KEY_BASE + RECIPE_SLOTS as u32;
    for (key, value) in [
        (RECIPE_IMPORTED_KEY, 77),
        (dial, 11),
        (dial + 2, 536_870_911),
    ] {
        card.push_str(&format!("{key}\r\n{value}\r\n"));
    }
    let text = write_recipe_file(&recipes, Family::Gr3, &card).unwrap();
    let keys: Vec<u32> = text
        .split_whitespace()
        .step_by(2)
        .map(|word| word.parse().unwrap())
        .collect();
    assert!(keys.contains(&RECIPE_IMPORTED_KEY));
    assert!(keys.iter().all(|&key| !(dial..dial + 3).contains(&key)));
    assert_eq!(read_recipe_file(&text, Family::Gr3), recipes);
}

/// A package library holds no IDs: INSTALL generates one for each recipe
/// that it adds.
#[test]
fn a_package_library_holds_no_ids() {
    let decoded = decode(&encode(&named(&[("A", 11), ("B", 22)])).unwrap()).unwrap();
    assert_eq!(decoded, named(&[("A", 0), ("B", 0)]));
}

/// The settings of a later build stay in the words while the settings of
/// this build stay as they were, and go with a change of those.
#[test]
fn the_words_keep_the_settings_of_a_later_build() {
    let recipe = sample()[0].clone();
    let mut words = recipe.words().unwrap();
    words[SETTINGS_WORD] |= 0b11 << 23;
    let mut read = Recipe::from_words(recipe.name.clone(), recipe.family, words).unwrap();
    assert_eq!(read.glow, recipe.glow);
    read.name = "Renamed".into();
    read.exposure.nd = None;
    let mut kept = words;
    kept[MODULE_WORD] = read.words().unwrap()[MODULE_WORD];
    assert_eq!(read.words().unwrap(), kept);
    let json = serde_json::to_string(&read).unwrap();
    assert_eq!(serde_json::from_str::<Recipe>(&json).unwrap(), read);
    read.glow.as_mut().unwrap().halation_color = Some(1);
    assert_eq!(read.words().unwrap()[SETTINGS_WORD] >> 23, 0);
}

/// Scarlet, value 4 of the Halation color, is Orange in its bits, which an
/// earlier build applies, and a later setting holds it. A color that fits
/// holds no later setting, so the words of such a recipe stay as before.
#[test]
fn scarlet_is_orange_with_a_later_setting() {
    let mut recipe = sample()[0].clone();
    assert_eq!(sample()[0].words().unwrap()[SETTINGS_WORD] >> 12, 0);
    recipe.glow.as_mut().unwrap().halation_color = Some(4);
    recipe.check().unwrap();
    let words = recipe.words().unwrap();
    // Bloom 1, Halation 3, and the color 1, Orange.
    assert_eq!(words[MODULE_WORD] & 0x1ff, 0b011_111_011);
    assert_eq!(SETTING_PLACES[9], (SETTINGS_WORD, 12));
    assert_eq!(words[SETTINGS_WORD] >> 12, 0b01);
    let read = Recipe::from_words(recipe.name.clone(), recipe.family, words).unwrap();
    assert_eq!(read.glow, recipe.glow);
    // Without the later setting, an earlier build reads Orange.
    let mut earlier = words;
    earlier[SETTINGS_WORD] &= !(0b11 << 12);
    let orange = Recipe::from_words(recipe.name.clone(), recipe.family, earlier).unwrap();
    assert_eq!(orange.glow.unwrap().halation_color, Some(1));
    // The later setting holds only with Orange.
    let mut red = words;
    red[MODULE_WORD] &= !(0b110 << 6);
    assert!(Recipe::from_words(recipe.name.clone(), recipe.family, red).is_err());
    recipe.glow.as_mut().unwrap().halation_color = Some(5);
    assert!(recipe.check().is_err(), "Scarlet is the last color");
}

/// The size of Halation takes bits past the settings of the released builds,
/// which keep them as later settings. A recipe without it is Medium and has
/// the words and the JSON from before the size.
#[test]
fn the_halation_size_is_a_later_setting_of_the_released_builds() {
    let mut recipe = sample()[0].clone();
    let medium = recipe.words().unwrap();
    assert_eq!(SETTING_PLACES[10], (SETTINGS_WORD, 14));
    assert!(!serde_json::to_string(&recipe)
        .unwrap()
        .contains("halationSize"));
    recipe.glow.as_mut().unwrap().halation_size = Some(2);
    let words = recipe.words().unwrap();
    let mut expected = medium;
    expected[SETTINGS_WORD] |= 0b101 << 14;
    assert_eq!(words, expected);
    let read = Recipe::from_words(recipe.name.clone(), recipe.family, words).unwrap();
    assert_eq!(read, recipe);

    // A recipe that a released build kept in its JSON holds the size as a
    // later setting: the words have it again.
    let mut kept = sample()[0].clone();
    kept.later_settings = Some(LaterSettings {
        bits: 0b101 << 14,
        with: u64::from(medium[MODULE_WORD] & 0x1ff) | u64::from(medium[SETTINGS_WORD]) << 9,
    });
    assert_eq!(kept.words().unwrap(), words);
    // After a change of Halation there, the size is gone.
    kept.glow.as_mut().unwrap().halation = 1;
    assert_eq!(kept.words().unwrap()[SETTINGS_WORD] >> 14, 0);

    recipe.glow.as_mut().unwrap().halation_size = Some(3);
    assert!(recipe.check().is_err(), "Large is the last size");
}

/// The dust of Grain takes bits past the settings of the released builds,
/// which keep them as later settings. A recipe without it has the words and
/// the JSON from before the dust.
#[test]
fn the_dust_is_a_later_setting_of_the_released_builds() {
    let mut recipe = sample()[0].clone();
    let clean = recipe.words().unwrap();
    let (word, shift) = SETTING_PLACES[11];
    assert_eq!(word, SETTINGS_WORD);
    assert!(!serde_json::to_string(&recipe).unwrap().contains("dust"));
    recipe.dust = Some(3);
    let words = recipe.words().unwrap();
    let mut expected = clean;
    expected[SETTINGS_WORD] |= 0b111 << shift;
    assert_eq!(words, expected);
    let read = Recipe::from_words(recipe.name.clone(), recipe.family, words).unwrap();
    assert_eq!(read, recipe);

    // A recipe that a released build kept in its JSON holds the dust as a
    // later setting: the words have it again, until Glow changes there.
    let mut kept = sample()[0].clone();
    kept.later_settings = Some(LaterSettings {
        bits: 0b111 << shift,
        with: u64::from(clean[MODULE_WORD] & 0x1ff) | u64::from(clean[SETTINGS_WORD]) << 9,
    });
    assert_eq!(kept.words().unwrap(), words);
    kept.glow.as_mut().unwrap().halation = 1;
    assert_eq!(kept.words().unwrap()[SETTINGS_WORD] >> shift, 0);

    recipe.dust = Some(4);
    assert!(recipe.check().is_err(), "Heavy is the last level");
}

/// The softness of Glow comes after the dust. A recipe without it has the
/// words and the JSON from before it, and one with it holds Glow.
#[test]
fn the_softness_is_a_later_setting_of_the_released_builds() {
    let mut recipe = sample()[0].clone();
    let sharp = recipe.words().unwrap();
    let (word, shift) = SETTING_PLACES[12];
    assert_eq!(word, SETTINGS_WORD);
    assert!(!serde_json::to_string(&recipe).unwrap().contains("softness"));
    recipe.glow.as_mut().unwrap().softness = Some(2);
    let words = recipe.words().unwrap();
    let mut expected = sharp;
    expected[SETTINGS_WORD] |= 0b101 << shift;
    assert_eq!(words, expected);
    let read = Recipe::from_words(recipe.name.clone(), recipe.family, words).unwrap();
    assert_eq!(read, recipe);

    recipe.glow.as_mut().unwrap().softness = Some(4);
    assert!(recipe.check().is_err(), "Strong is the last level");
}

/// A setting that a recipe does not give takes a value that the camera
/// has, in each type of each camera line: Bleach Bypass toning and HDR
/// intensity have no 0.
#[test]
fn unset_settings_take_a_value_of_the_camera() {
    for mut recipe in sample() {
        let native_family = recipe.family.native();
        for (image_type, t) in native::TYPES.iter().enumerate() {
            let Some((_, keys)) = t.families[native_family as usize] else {
                continue;
            };
            if t.monochrome != recipe.family.monochrome() {
                continue;
            }
            let value = |key: &str| {
                if keys.contains(&key) {
                    native::unset_value(native_family, image_type, key)
                } else {
                    0
                }
            };
            let tone = keys
                .iter()
                .find(|key| key.starts_with("ColorTone"))
                .map_or(0, |key| value(key));
            recipe.look = Look::Native(NativeLook {
                image_type,
                levels: [4; native::LEVEL_COUNT],
                tone,
                intensity: value("HdrIntense"),
                filter: value("FilterEffectCustom"),
                grain_strength: 0,
                grain_size: 0,
                solarization: value("SolarizationType"),
            });
            recipe
                .check()
                .unwrap_or_else(|e| panic!("{} on {:?}: {e}", t.label, recipe.family));
        }
    }
    let gr4 = native::Family::Gr4;
    assert_eq!(
        native::unset_value(gr4, index("BleechBypass_GR"), "ColorToneBleechBypass"),
        1
    );
    assert_eq!(
        native::unset_value(gr4, index("Retro"), "ColorToneRetro"),
        4
    );
}
