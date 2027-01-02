use grkit_core::{artwork, effects};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{fs, path::PathBuf};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../effects")
}

fn fixture() -> Value {
    let curve: Vec<u16> = (0..256).map(|v| v * 64).collect();
    json!({"effect_id": "custom-v1", "name": "Custom", "flags": 0,
        "matrix": [8192, 0, 0, 0, 8192, 0, 0, 0, 8192], "curves": [&curve, &curve, &curve]})
}

/// A selective color definition that keeps only red. No published effect uses the feature.
fn keep_red() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/keep-red.json")
}

fn read_json(path: impl AsRef<std::path::Path>) -> Value {
    effects::parse_json(&fs::read(path).unwrap()).unwrap()
}

#[test]
fn starter_definitions_match_existing_golden_bytes() {
    let expected = read_json(root().join("golden.json"));
    let mut actual = serde_json::Map::new();
    for entry in fs::read_dir(root()).unwrap() {
        let path = entry.unwrap().path().join("effect.json");
        if !path.is_file() {
            continue;
        }
        let definition = read_json(path);
        let bytes = effects::compile_definition(&definition).unwrap();
        let filename = effects::filename(definition["effect_id"].as_str().unwrap()).unwrap();
        actual.insert(filename, hex::encode(Sha256::digest(&bytes)).into());
        let (_, icon) = effects::decode(&bytes).unwrap();
        assert_eq!(
            hex::encode(Sha256::digest(icon)),
            expected["icons"][definition["effect_id"].as_str().unwrap()]
        );
    }
    assert_eq!(Value::Object(actual), expected["grf"]);
    assert_eq!(
        hex::encode(Sha256::digest(artwork::off_pixels())),
        expected["off"]
    );
}

/// The service on the camera brings an official Look of an earlier release up to date only
/// when `history.json` lists its body, so each body that a release ships must be in it.
#[test]
fn history_lists_the_body_of_each_effect() {
    let history = read_json(root().join("history.json"));
    let mut missing = Vec::new();
    for entry in fs::read_dir(root()).unwrap() {
        let path = entry.unwrap().path().join("effect.json");
        if !path.is_file() {
            continue;
        }
        let definition = read_json(path);
        let id = definition["effect_id"].as_str().unwrap();
        let body = effects::body_hash(&effects::compile_definition(&definition).unwrap()).unwrap();
        let listed = history[id]
            .as_array()
            .is_some_and(|bodies| bodies.iter().any(|known| *known == body.as_str()));
        if !listed {
            missing.push(format!("\"{id}\": add \"{body}\""));
        }
    }
    assert!(
        missing.is_empty(),
        "Add the new bodies to effects/history.json:\n{}",
        missing.join("\n")
    );
}

#[test]
fn host_artwork_matches_golden_pixels_and_preserves_binary_transparency() {
    assert_eq!(
        hex::encode(Sha256::digest(artwork::grkit_pixels())),
        "5d9423843d61423d1a3b7d8cbbe84a7885b729ab29aa5b92333d3b7d43b25e46"
    );
    assert_eq!(
        hex::encode(Sha256::digest(artwork::version_pixels())),
        "4119d11482f7f7a0636d481beae529aa4d87a4ec8d4afc62c2d8d4c8b295b0c6"
    );
    // The tiles of the module folders keep the rules of the host artwork.
    let mut modules: Vec<Vec<u8>> = Vec::new();
    for entry in std::fs::read_dir(root().join("../modules")).unwrap() {
        let tiles = entry.unwrap().path().join("tiles");
        for tile in std::fs::read_dir(tiles).into_iter().flatten() {
            let png = std::fs::read(tile.unwrap().path()).unwrap();
            let (width, height, rgba) = grkit_core::png::decode_rgba8(&png).unwrap();
            assert_eq!((width, height), (40, 40));
            modules.push(rgba);
        }
    }
    for pixels in [
        artwork::grkit_pixels(),
        artwork::version_pixels(),
        artwork::off_pixels(),
        artwork::render_tile("OFF", "film").unwrap(),
        artwork::render_tile("OFF", "filter").unwrap(),
        artwork::render_tile("OFF", "plain").unwrap(),
        artwork::render_box("Kodak", "PORTRA", "400", true, artwork::NEUTRAL_PALETTE).unwrap(),
        artwork::render_box(
            "FUJIFILM",
            "SUPERIA",
            "400",
            false,
            artwork::NEUTRAL_PALETTE,
        )
        .unwrap(),
        artwork::render_cine("Kodak", "VISION3", "250D", artwork::NEUTRAL_PALETTE).unwrap(),
    ]
    .into_iter()
    .chain(modules)
    {
        assert_eq!(pixels.len(), effects::ICON_SIZE);
        assert!(pixels[..160].iter().chain(&pixels[6240..]).all(|v| *v == 0));
        assert!(pixels
            .iter()
            .skip(3)
            .step_by(4)
            .all(|v| *v == 0 || *v == 255));
    }
}

/// The labels of the manual focus scale in feet are white strokes in a black
/// edge on a transparent label, as the native labels: "16" takes the
/// places of the digits of the native "10" of each family, and "ft" the box
/// of the native "m".
#[test]
fn scale_labels_are_white_in_a_black_edge() {
    let (width, height) = (artwork::SCALE_LABEL_WIDTH, artwork::SCALE_LABEL_HEIGHT);
    let columns = |pixels: &[u8]| {
        let shown: Vec<usize> = (0..width)
            .filter(|&x| (0..height).any(|y| pixels[(y * width + x) * 4 + 3] != 0))
            .collect();
        (shown[0], *shown.last().unwrap())
    };
    for (pixels, shown) in [
        (artwork::scale_sixteen_pixels(4), (3, 25)),
        (artwork::scale_sixteen_pixels(1), (0, 22)),
        (artwork::scale_feet_pixels(), (6, 23)),
    ] {
        assert_eq!(pixels.len(), width * height * 4);
        assert_eq!(columns(&pixels), shown);
        for pixel in pixels.as_chunks::<4>().0 {
            assert!(matches!(
                pixel,
                [0, 0, 0, 0] | [0, 0, 0, 255] | [255, 255, 255, 255]
            ));
        }
        // Each white pixel has no transparent neighbor: the edge is closed.
        for y in 0..height {
            for x in 0..width {
                if pixels[(y * width + x) * 4] != 255 {
                    continue;
                }
                for (nx, ny) in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
                    assert_eq!(pixels[(ny * width + nx) * 4 + 3], 255, "({x}, {y})");
                }
            }
        }
    }
}

#[test]
fn user_definition_preserves_edited_name_and_creative_curve() {
    let mut definition = read_json(root().join("portra-400-endura-v1/effect.json"));
    // `highlights` extends the curves; a definition without it keeps them as written.
    definition.as_object_mut().unwrap().remove("highlights");
    definition["name"] = json!("My Portrait");
    definition["curves"][0][100] = json!(0);
    let (compiled, _) =
        effects::decode(&effects::compile_definition(&definition).unwrap()).unwrap();
    let compiled = compiled.to_json();
    assert_eq!(compiled["name"], "My Portrait");
    assert_eq!(compiled["curves"], definition["curves"]);
    assert_eq!(compiled["matrix"], definition["matrix"]);
    assert_eq!(compiled["effect_id"], definition["effect_id"]);
}

/// Each effect that spektrafilm generates names its film.
#[test]
fn spektrafilm_effects_carry_their_film() {
    let mut count = 0;
    for entry in fs::read_dir(root()).unwrap() {
        let path = entry.unwrap().path().join("effect.json");
        if !path.is_file() {
            continue;
        }
        let definition = read_json(path);
        let generator = definition["attribution"]["generator"]
            .as_str()
            .unwrap_or("");
        if generator.starts_with("spektrafilm") {
            assert!(
                grkit_core::film::Film::from_json(&definition["film"]).is_ok(),
                "{}",
                definition["effect_id"]
            );
            count += 1;
        }
    }
    assert!(count > 0);
}

#[test]
fn cube_fits_record_their_pinned_luts() {
    let manifest = read_json(root().join("sources/manifest.json"));
    let luts = manifest["luts"].as_object().unwrap();
    let mut used = Vec::new();
    for entry in fs::read_dir(root()).unwrap() {
        let path = entry.unwrap().path().join("effect.json");
        if !path.is_file() {
            continue;
        }
        let definition = read_json(path);
        let attribution = &definition["attribution"];
        if attribution["origin"] != "cube-fit" {
            continue;
        }
        // A .cube LUT, or a HaldCLUT image, named after the effect.
        let source = attribution["source"].as_str().unwrap();
        let id = definition["effect_id"].as_str().unwrap();
        assert!(
            [".cube", ".png"]
                .iter()
                .any(|extension| source == format!("{id}{extension}")),
            "{source}"
        );
        let lut = &luts[source];
        assert_eq!(lut["sha256"], attribution["source_sha256"], "{source}");
        let generator = &manifest["generators"][lut["generator"].as_str().unwrap()];
        assert_eq!(generator["license"], attribution["license"], "{source}");
        used.push(source.to_owned());
    }
    used.sort();
    assert_eq!(used, luts.keys().cloned().collect::<Vec<_>>());
}

#[test]
fn round_trip_preserves_layout_and_nonmonotone_curves() {
    let mut effect = fixture();
    effect["curves"][0][100] = json!(0);
    let icon = vec![0; effects::ICON_SIZE];
    let bytes = effects::encode(&effect, &icon).unwrap();
    assert_eq!(bytes.len(), 8192);
    assert_eq!(&bytes[..8], b"GRFX0001");
    assert_eq!(&bytes[1684..8084], &icon);
    let (decoded, decoded_icon) = effects::decode(&bytes).unwrap();
    assert_eq!((decoded.to_json(), &decoded_icon), (effect, &icon));
    assert_eq!(decoded.encode(&decoded_icon).unwrap(), bytes);
}

#[test]
fn invalid_fields_and_types_are_rejected() {
    let edits = [
        ("effect_id", json!("Bad_ID")),
        ("effect_id", json!("a\n")),
        ("name", json!(" Bad")),
        ("name", json!("x".repeat(17))),
        ("name", json!("é")),
        ("flags", json!(true)),
        ("flags", json!(2)),
        ("flags", json!(1.0)),
        ("matrix", json!(vec![0; 8])),
        ("matrix", json!(vec![32768; 9])),
        ("curves", json!(vec![vec![0; 255]; 3])),
    ];
    for (key, value) in edits {
        let mut effect = fixture();
        effect[key] = value;
        assert!(
            effects::encode(&effect, &vec![0; effects::ICON_SIZE]).is_err(),
            "{key}: {}",
            effect[key]
        );
    }
    let mut effect = fixture();
    effect["extra"] = json!(0);
    assert!(effects::encode(&effect, &vec![0; effects::ICON_SIZE]).is_err());
    for icon in [vec![0; 6399], vec![0; 6401], [0, 0, 0, 128].repeat(1600)] {
        assert!(effects::encode(&fixture(), &icon).is_err());
    }
}

#[test]
fn monochrome_requires_identical_rows_and_channels() {
    let mut effect = fixture();
    effect["flags"] = json!(effects::MONOCHROME);
    let icon = vec![0; effects::ICON_SIZE];
    assert!(effects::encode(&effect, &icon).is_err());
    effect["matrix"] = json!([4096, 3686, 410, 4096, 3686, 410, 4096, 3686, 410]);
    assert_eq!(
        effects::decode(&effects::encode(&effect, &icon).unwrap())
            .unwrap()
            .0
            .to_json(),
        effect
    );
    effect["curves"][1][3] = json!(193);
    assert!(effects::encode(&effect, &icon).is_err());
}

#[test]
fn film_round_trips_and_needs_a_color_effect() {
    let mut effect = fixture();
    effect["film"] =
        json!({"type": "negative", "use": "cine", "antihalation": "strong", "iso": 500});
    let bytes = effects::encode(&effect, &vec![0; effects::ICON_SIZE]).unwrap();
    assert_eq!(bytes.len(), effects::SIZE);
    assert_eq!(
        u32::from_le_bytes(bytes[84..88].try_into().unwrap()),
        effects::FEATURE_FILM
    );
    assert_eq!(bytes[120..124], [2, 0, 0xf4, 0x01]);
    let (decoded, _) = effects::decode(&bytes).unwrap();
    assert_eq!(decoded.to_json()["film"], effect["film"]);
    // A valid monochrome effect, but for its film.
    effect["flags"] = json!(effects::MONOCHROME);
    effect["matrix"] = json!([4096, 3686, 410, 4096, 3686, 410, 4096, 3686, 410]);
    assert!(effects::encode(&effect, &vec![0; effects::ICON_SIZE]).is_err());
}

/// An older runtime takes the file without its film: the same file as the
/// effect without film data, so only the features, the film, and the CRC
/// change.
#[test]
fn without_film_is_the_file_of_the_effect_without_one() {
    let icon = vec![0; effects::ICON_SIZE];
    let plain = effects::encode(&fixture(), &icon).unwrap();
    let mut effect = fixture();
    effect["film"] = json!({"type": "positive", "use": "still", "antihalation": "weak", "iso": 64});
    let filmed = effects::encode(&effect, &icon).unwrap();
    assert_eq!(effects::without_film(&filmed), Some(plain.clone()));
    let changed: Vec<usize> = (0..plain.len())
        .filter(|&i| plain[i] != filmed[i])
        .collect();
    assert!(changed
        .iter()
        .all(|i| (84..88).contains(i) || (120..124).contains(i) || (12..16).contains(i)));
    assert_eq!(effects::without_film(&plain), None);
}

#[test]
fn corruption_reserved_fields_and_string_padding_are_rejected() {
    let bytes = effects::encode(&fixture(), &vec![0; effects::ICON_SIZE]).unwrap();
    for offset in [0, 8, 12, 16, 48, 80, 128, 148, 1684, 8084] {
        let mut changed = bytes.clone();
        changed[offset] ^= 1;
        assert!(effects::decode(&changed).is_err());
    }
    for offset in [106, 108, 146, 8084, 47, 79] {
        let mut changed = bytes.clone();
        changed[offset] = 1;
        let checksum = effects::checksum(&changed);
        changed[12..16].copy_from_slice(&checksum.to_le_bytes());
        assert!(effects::decode(&changed).is_err(), "offset {offset}");
    }
    assert!(effects::decode(&bytes[..8191]).is_err());
    assert!(effects::decode(&[bytes.as_slice(), &[0]].concat()).is_err());
    for length in 0..16 {
        assert!(effects::decode(&vec![0; length]).is_err());
    }
}

#[test]
fn default_flags_and_filename_contract() {
    let mut effect = fixture();
    effect.as_object_mut().unwrap().remove("flags");
    assert_eq!(
        effects::decode(&effects::encode(&effect, &vec![0; effects::ICON_SIZE]).unwrap())
            .unwrap()
            .0
            .flags,
        0
    );
    let filename = effects::filename("custom-v1").unwrap();
    assert_eq!(filename.len(), 12);
    assert!(effects::valid_filename(&filename));
    assert!(effects::filename("../bad").is_err());
    for name in ["../a.GRF", "aaaaaaaaa.GRF", "a.GRF\n", ".GRF", "é.GRF"] {
        assert!(!effects::valid_filename(name));
    }
}

#[test]
fn duplicate_json_keys_are_rejected_recursively() {
    for input in [
        r#"{"flags":0,"flags":1}"#,
        r#"{"nested":[{"x":1,"x":2}]}"#,
        r#"{"x":1,"\u0078":2}"#,
        "{} {}",
    ] {
        assert!(effects::parse_json(input.as_bytes()).is_err());
    }
    let input = br#"{"values":[true,false,null,-1,18446744073709551615,1.5,"abc"]}"#;
    assert_eq!(
        effects::parse_json(input).unwrap(),
        serde_json::from_slice::<Value>(input).unwrap()
    );
}

#[test]
fn knots_validate_and_round_ties_even() {
    assert_eq!(
        effects::interpolate_curve(&json!([[0, 0], [255, 16320]])).unwrap(),
        (0..256).map(|i| i * 64).collect::<Vec<_>>()
    );
    let curve = effects::interpolate_curve(&json!([[0, 0], [4, 2], [255, 2]])).unwrap();
    assert_eq!(&curve[..5], &[0, 0, 1, 2, 2]);
    for points in [
        json!([[1, 0], [255, 1]]),
        json!([[0, 0], [0, 1], [255, 2]]),
        json!([[0, 0], [255, 16384]]),
        json!([[0, 0], [true, 1], [255, 3]]),
    ] {
        assert!(effects::interpolate_curve(&points).is_err());
    }
}

#[test]
fn compiler_rejects_ambiguous_definitions_and_invalid_artwork() {
    let mut definition = read_json(root().join("red-filter-mono-v1/effect.json"));
    definition["curves"] = json!([]);
    definition["curve_knots"] = json!(vec![[[0, 0], [255, 16320]]; 3]);
    assert!(effects::compile_definition(&definition).is_err());
    for (label, shape) in [
        ("", "film"),
        ("x", "film"),
        ("XXXXX", "plain"),
        ("MO", "other"),
        ("é", "film"),
    ] {
        assert!(artwork::render_tile(label, shape).is_err());
    }
}

#[test]
fn cover_icons_span_the_tile_width_inside_the_row_margin() {
    for pixels in [
        artwork::render_box("Kodak", "KODACHROME", "64", true, artwork::NEUTRAL_PALETTE).unwrap(),
        artwork::render_cine("Kodak", "EXR", "200T", artwork::NEUTRAL_PALETTE).unwrap(),
    ] {
        for y in 0..40 {
            for x in 0..40 {
                let alpha = pixels[(y * 40 + x) * 4 + 3];
                let inside = (3..37).contains(&y);
                assert_eq!(alpha, if inside { 255 } else { 0 }, "({x}, {y})");
            }
        }
    }
    // Only the pixel font has no lowercase, so a wide brand must be capitals.
    assert!(artwork::render_box(
        "Fujicolorpro",
        "PRO",
        "400H",
        true,
        artwork::NEUTRAL_PALETTE
    )
    .is_err());
    assert!(
        artwork::render_box("FUJICOLOR", "PRO", "400H", true, artwork::NEUTRAL_PALETTE).is_ok()
    );
}

#[test]
fn covers_without_a_number_show_a_large_name() {
    // Below the brand band, only the name is light on a box without a band.
    let rows = |pixels: &[u8]| -> Vec<usize> {
        (12..40)
            .filter(|y| (0..40).any(|x| pixels[(y * 40 + x) * 4] > 128))
            .collect()
    };
    let large =
        artwork::render_box("Kodak", "PORTRA", "", false, artwork::NEUTRAL_PALETTE).unwrap();
    let small =
        artwork::render_box("Kodak", "PORTRA", "400", false, artwork::NEUTRAL_PALETTE).unwrap();
    assert_ne!(large, small);
    let large_rows = rows(&large);
    // Taller than the 5-pixel font, inside the body, and centered within one row.
    assert!(large_rows.len() >= 8, "{large_rows:?}");
    assert!(
        large_rows.iter().all(|y| (12..37).contains(y)),
        "{large_rows:?}"
    );
    let middle = (large_rows[0] + large_rows[large_rows.len() - 1]) as f32 / 2.0;
    assert!((middle - 24.5).abs() <= 1.5, "{middle}");
    // A long name gets a smaller size and still fills no more than the body.
    for name in [
        "KODACHROME",
        "TEAL ORANGE",
        "MMMMMMMMMMMM",
        "classic chrome"[..12].trim(),
    ] {
        let pixels =
            artwork::render_box("Kodak", name, "", false, artwork::NEUTRAL_PALETTE).unwrap();
        let used = rows(&pixels);
        assert!(
            !used.is_empty() && used.iter().all(|y| (12..37).contains(y)),
            "{name}: {used:?}"
        );
    }
    // With a number, a name too wide for the pixel font, or with lowercase, gets a smaller
    // Roboto Condensed Black on the name row. A name that fits keeps the pixel font.
    // The condensed font fits every name of 12 characters.
    for name in ["TEAL ORANGE", "VISION 2383", "Portra", "WWWWWWWWWWWW"] {
        assert!(
            artwork::render_box("Kodak", name, "400", true, artwork::NEUTRAL_PALETTE).is_ok(),
            "{name}"
        );
    }
    let error = artwork::render_box(
        "Kodak",
        "PORTRA",
        "WWWWWWWWWWWW",
        true,
        artwork::NEUTRAL_PALETTE,
    )
    .unwrap_err();
    assert!(format!("{error:#}").contains("does not fit"), "{error:#}");
    // Lowercase works only in Roboto Condensed Black.
    assert!(artwork::render_box("Kodak", "Portra", "", true, artwork::NEUTRAL_PALETTE).is_ok());
}

#[test]
fn compiler_rejects_cover_icons_that_do_not_fit() {
    let definition = read_json(root().join("portra-400-endura-v1/effect.json"));
    let box_icon = definition["icon"].clone();
    for (key, value) in [
        ("name", json!("")),
        ("number", json!("123456789")),
        ("number", json!("é")),
        ("band", json!("yes")),
        ("template", json!("can")),
        ("label", json!("P4")),
    ] {
        let mut changed = definition.clone();
        changed["icon"][key] = value.clone();
        assert!(
            effects::compile_definition(&changed).is_err(),
            "{key} = {value}"
        );
    }
    let mut changed = definition.clone();
    // A cover without a number shows a large name.
    changed["icon"] = json!({"template": "cine", "brand": "Kodak", "name": "VISION3"});
    assert_eq!(
        effects::icon_pixels(&changed["icon"]).unwrap(),
        artwork::render_cine("Kodak", "VISION3", "", artwork::NEUTRAL_PALETTE).unwrap()
    );
    changed["icon"] =
        json!({"template": "box", "brand": "Kodak", "name": "PORTRA", "number": "", "band": true});
    assert!(effects::compile_definition(&changed).is_err());
    changed["icon"] = json!({"template": "cine", "brand": "Kodak", "name": "VISION3", "number": "250D", "band": true});
    assert!(effects::compile_definition(&changed).is_err());
    assert_eq!(
        effects::icon_pixels(&box_icon).unwrap(),
        artwork::render_box("Kodak", "PORTRA", "400", true, artwork::NEUTRAL_PALETTE).unwrap()
    );
}

#[test]
fn pinned_source_inputs_match_their_manifest() {
    let directory = root().join("sources");
    let manifest = read_json(directory.join("manifest.json"));
    assert_eq!(manifest["schema"], "grkit-effect-sources-v1");
    let files = manifest["files"].as_object().unwrap();
    assert!(!files.is_empty());
    for (name, item) in files {
        assert!(!name.contains('/'), "{name}");
        let bytes = fs::read(directory.join(name)).unwrap();
        assert_eq!(
            item["sha256"],
            json!(hex::encode(Sha256::digest(&bytes))),
            "{name}"
        );
    }
}

#[test]
fn selective_color_compiles_to_kernel_integers_and_round_trips() {
    let definition = read_json(keep_red());
    let blob = effects::compile_definition(&definition).unwrap();
    assert_eq!(&blob[84..88], &effects::FEATURE_SELECTIVE.to_le_bytes());
    // cos and sin of 108.6 degrees in Q12, Q8 tangents of 20/35 and 6/14 degrees,
    // then the chroma gate. The runtime test uses the same integers.
    assert_eq!(
        blob[106..120],
        [0xe6, 0xfa, 0x2a, 0x0f, 93, 0, 179, 0, 27, 0, 64, 0, 6, 16]
    );
    assert!(blob[120..128].iter().all(|v| *v == 0));
    let (effect, icon) = effects::decode(&blob).unwrap();
    assert_eq!(
        effect.selective.unwrap().to_json(),
        json!({"direction_q12": [-1306, 3882], "lower_tan_q8": [93, 179],
               "higher_tan_q8": [27, 64], "chroma": [6, 16]})
    );
    assert_eq!(effect.encode(&icon).unwrap(), blob);
}

#[test]
fn selective_color_rejects_invalid_parameters() {
    let base = read_json(keep_red());
    let invalid = [
        json!({"hue": 360, "lower": [20, 35], "higher": [6, 14], "chroma": [6, 16]}),
        json!({"hue": -1, "lower": [20, 35], "higher": [6, 14], "chroma": [6, 16]}),
        json!({"hue": 108.6, "lower": [20, 20], "higher": [6, 14], "chroma": [6, 16]}),
        json!({"hue": 108.6, "lower": [20, 35], "higher": [6, 76], "chroma": [6, 16]}),
        json!({"hue": 108.6, "lower": [-1, 35], "higher": [6, 14], "chroma": [6, 16]}),
        json!({"hue": 108.6, "lower": [20, 20.05], "higher": [6, 14], "chroma": [6, 16]}),
        json!({"hue": 108.6, "lower": [20, 35], "higher": [6, 14], "chroma": [16, 6]}),
        json!({"hue": 108.6, "lower": [20, 35], "higher": [6, 14], "chroma": [6, 182]}),
        json!({"hue": 108.6, "lower": [20, 35], "higher": [6, 14], "chroma": [6.5, 16]}),
        json!({"hue": 108.6, "lower": [20, 35], "higher": [6, 14], "chroma": [6, 16], "x": 1}),
        json!({"hue": 108.6, "lower": [20, 35], "higher": [6, 14]}),
        json!({"direction_q12": [-1306, 3882], "lower_tan_q8": [93, 179],
               "higher_tan_q8": [27, 64], "chroma": [6, 16]}),
    ];
    for value in invalid {
        let mut definition = base.clone();
        definition["selective_color"] = value.clone();
        assert!(effects::compile_definition(&definition).is_err(), "{value}");
    }
    // Selective color needs the chroma that a monochrome effect removes.
    let mut mono = read_json(root().join("red-filter-mono-v1/effect.json"));
    mono["selective_color"] = base["selective_color"].clone();
    let error = effects::compile_definition(&mono).unwrap_err().to_string();
    assert!(error.contains("selective"), "{error}");
}

/// The words of an effect name or an icon text, in capitals. A space or a
/// hyphen separates words.
fn words(text: &str) -> Vec<String> {
    let mut words: Vec<String> = text
        .split([' ', '-'])
        .filter(|word| !word.is_empty())
        .map(str::to_ascii_uppercase)
        .collect();
    words.sort();
    words
}

/// A cover icon shows the words of the effect name. A motion picture film can
/// show its film number, which its target names, in place of the series name:
/// Vision3 500T shows 5219 above 500T.
#[test]
fn published_cover_icons_show_the_words_of_the_effect_name() {
    for entry in fs::read_dir(root()).unwrap() {
        let path = entry.unwrap().path().join("effect.json");
        if !path.is_file() {
            continue;
        }
        let definition = read_json(path);
        let icon = &definition["icon"];
        let name = definition["name"].as_str().unwrap();
        assert!(icon.get("template").is_some(), "{name} has no cover icon");
        // A cover without a number shows the name large, as Instax does.
        let (series, number) = (
            icon["name"].as_str().unwrap(),
            icon["number"].as_str().unwrap_or(""),
        );
        if icon["template"] == "cine" && series.bytes().all(|c| c.is_ascii_digit()) {
            let target = definition["attribution"]["target"].as_str().unwrap();
            assert!(
                target.split(' ').any(|word| word == series),
                "{name}: {target}"
            );
            assert_eq!(name.rsplit(' ').next(), Some(number), "{name}");
        } else {
            assert_eq!(words(&format!("{series} {number}")), words(name), "{name}");
        }
        assert!(
            ["Kodak", "FUJIFILM", "ILFORD", "AGFA"].contains(&icon["brand"].as_str().unwrap()),
            "{name}"
        );
    }
}

/// The status row holds every built-in status indicator of a camera at once,
/// with the widest label of each label indicator, before its right edge
/// (`runtime/viewfinder.h`). A label takes its width and a gap; an icon
/// takes one step.
#[test]
fn built_in_status_row_fits_with_its_widest_labels() {
    let repository = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let viewfinder = fs::read_to_string(repository.join("runtime/viewfinder.h")).unwrap();
    let define = |name: &str| -> usize {
        viewfinder
            .lines()
            .find_map(|line| line.strip_prefix(&format!("#define {name} ")))
            .unwrap_or_else(|| panic!("runtime/viewfinder.h has no {name}"))
            .trim()
            .trim_end_matches('U')
            .parse()
            .unwrap()
    };
    let table = artwork::overlay_labels();
    let width = |index: usize| artwork::overlay_label_pixels(&table, index).0;
    let widest = |range: std::ops::RangeInclusive<usize>| range.map(width).max().unwrap();
    let date = artwork::OVERLAY_LABELS
        .iter()
        .position(|label| *label == "DATE")
        .unwrap();
    // The width and the count of the status indicators of each module.
    let mut modules: Vec<_> = fs::read_dir(repository.join("modules"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    modules.sort();
    let mut status = Vec::new();
    for folder in modules {
        let manifest: toml::Table = fs::read_to_string(folder.join("module.toml"))
            .unwrap()
            .parse()
            .unwrap();
        let (mut row, mut indicators) = (0, 0);
        for indicator in manifest
            .get("indicators")
            .and_then(|v| v.as_array())
            .into_iter()
            .flatten()
        {
            if indicator["placement"].as_str() != Some("status_row") {
                continue;
            }
            indicators += 1;
            let icon = indicator["icon"].as_table().unwrap();
            row += match icon.get("label").and_then(|v| v.as_str()) {
                Some("ratio") => {
                    (1..grkit_core::aspect::RATIOS.len())
                        .map(|value| width(grkit_core::aspect::label_index(value)))
                        .max()
                        .unwrap()
                        + define("STATUS_LABEL_GAP")
                }
                // The Date Imprint formats, up to the crop badges.
                Some("DATE") if icon.contains_key("setting") => {
                    let badges = artwork::OVERLAY_LABELS
                        .iter()
                        .position(|label| *label == "40mm")
                        .unwrap();
                    widest(date + 1..=badges - 1) + define("STATUS_LABEL_GAP")
                }
                Some(label) => {
                    let index = artwork::OVERLAY_LABELS
                        .iter()
                        .position(|l| *l == label)
                        .unwrap();
                    width(index) + define("STATUS_LABEL_GAP")
                }
                None => define("STATUS_STEP"),
            };
        }
        status.push((manifest["id"].as_str().unwrap().to_owned(), row, indicators));
    }
    for camera in [&grkit_core::camera::GR3, &grkit_core::camera::GR4] {
        let installed = status
            .iter()
            .filter(|(id, _, _)| grkit_core::modules::installs_on(id, camera));
        let row = define("STATUS_LEFT") + installed.clone().map(|(_, row, _)| row).sum::<usize>();
        let indicators: usize = installed.map(|(_, _, count)| count).sum();
        assert_eq!(
            indicators, 10,
            "Framing, Date Imprint, Bloom, Halation, Softness, Border, Grain, Dust & Scratches, and two of Flash"
        );
        assert!(
            row <= define("STATUS_RIGHT"),
            "the status row of {} needs {row} pixels",
            camera.name
        );
    }
}

#[test]
fn overlay_labels_fit_their_area_and_outline_their_text() {
    let table = artwork::overlay_labels();
    assert!(table.len() <= grkit_core::abi::LABELS_SIZE);
    assert_eq!(table.len() % 4, 0);
    let field = |at: usize, bytes: usize| {
        let mut value = 0usize;
        for (index, byte) in table[at..at + bytes].iter().enumerate() {
            value |= usize::from(*byte) << (8 * index);
        }
        value
    };
    for index in 0..artwork::OVERLAY_LABELS.len() {
        let (width, height, pixels) = artwork::overlay_label_pixels(&table, index);
        assert_eq!(
            (width, height),
            (field(index * 8, 2), field(index * 8 + 2, 2))
        );
        // A crop badge has the size and the grays of the camera's own badge:
        // an opaque 56 x 20 box with a 1-pixel border, a dark fill, and white
        // text.
        if artwork::OVERLAY_LABELS[index].ends_with("mm") {
            assert_eq!((width, height), (56, 20), "badge {index}");
            for y in 0..height {
                for x in 0..width {
                    let value = pixels[y * width + x];
                    if y == 0 || x == 0 || y + 1 == height || x + 1 == width {
                        assert_eq!(value, 128, "badge {index} at {x},{y}");
                    } else {
                        assert!(value >= 53, "badge {index} at {x},{y}");
                    }
                }
            }
            assert!(pixels.contains(&53) && pixels.contains(&255));
            continue;
        }
        // A one-line label is as high as a ratio. A Date Imprint format with
        // the time on a second line is as high as a status-row icon, and
        // fits the 40-pixel status row.
        let expected = if artwork::OVERLAY_LABELS[index].ends_with(" HM") {
            artwork::OVERLAY_TWO_LINE_HEIGHT
        } else {
            artwork::OVERLAY_LABEL_HEIGHT
        };
        // A text of the load cue with a descender has rows below for it.
        if artwork::OVERLAY_LABELS[index].contains(['g', 'j', 'p', 'q', 'y']) {
            assert!(
                index >= 19 && (expected + 1..=40).contains(&height),
                "label {index}"
            );
        } else {
            assert_eq!(height, expected, "label {index}");
        }
        assert!(height <= 40);
        // A status-row label at the left of the row ends before the centered
        // load cue starts.
        let cue = artwork::OVERLAY_LABELS[index].starts_with("GRKit ")
            || artwork::OVERLAY_LABELS[index] == "Restart Camera";
        let widest = if cue { 300 } else { 80 };
        assert!(
            (30..=widest).contains(&width),
            "label {index} is {width} wide"
        );
        // White text, its black outline, and transparent pixels.
        for value in [0, 1, 255] {
            assert!(pixels.contains(&value), "label {index} lacks {value}");
        }
        // The outline separates the text from the live view on every side.
        for y in 0..height {
            for x in 0..width {
                if pixels[y * width + x] <= 1 {
                    continue;
                }
                assert!(x > 0 && y > 0 && x + 1 < width && y + 1 < height);
                for (nx, ny) in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
                    assert_ne!(pixels[ny * width + nx], 0, "label {index} at {x},{y}");
                }
            }
        }
    }
    let cue = field(0, 2);
    let widest = (1..=7).map(|index| field(index * 8, 2)).max().unwrap();
    assert!(7 + widest < 360 - cue / 2);
}

/// The glyphs of printable ASCII follow the labels. Each has the same height
/// and baseline, so a row of text needs no other alignment, white text with
/// the outline of the labels, and an advance that the live view reads as its
/// width less the outline on both sides (GLYPH_OUTLINES in
/// runtime/viewfinder.h).
#[test]
fn overlay_glyphs_share_a_baseline_and_outline_their_text() {
    let repository = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let viewfinder = fs::read_to_string(repository.join("runtime/viewfinder.h")).unwrap();
    assert!(viewfinder.contains(&format!(
        "#define GLYPH_OUTLINES {}U",
        2 * artwork::OVERLAY_OUTLINE
    )));
    let table = artwork::overlay_labels();
    assert!(table.len() <= grkit_core::abi::LABELS_SIZE);
    let first = artwork::OVERLAY_LABELS.len();
    let baseline =
        artwork::OVERLAY_OUTLINE + artwork::OVERLAY_GLYPH_ABOVE + artwork::OVERLAY_GLYPH_CAPITAL;
    for (n, character) in artwork::OVERLAY_GLYPHS.enumerate() {
        let (width, height, pixels) = artwork::overlay_label_pixels(&table, first + n);
        assert_eq!(height, artwork::OVERLAY_GLYPH_HEIGHT, "{character:?}");
        assert!(
            width > 2 * artwork::OVERLAY_OUTLINE && width <= 24,
            "{character:?} is {width} wide"
        );
        let ink = |x: usize, y: usize| pixels[y * width + x] > 1;
        if character == ' ' {
            assert!(pixels.iter().all(|&value| value == 0));
            continue;
        }
        assert!(pixels.contains(&1), "{character:?} has no outline");
        // The outline separates the text from the live view on every side.
        for y in 0..height {
            for x in 0..width {
                if !ink(x, y) {
                    continue;
                }
                assert!(
                    x > 0 && y > 0 && x + 1 < width && y + 1 < height,
                    "{character:?} at {x},{y}"
                );
                for (nx, ny) in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
                    assert_ne!(pixels[ny * width + nx], 0, "{character:?} at {x},{y}");
                }
            }
        }
        // Capitals and digits stand on the baseline, as high as the
        // capital height; round ones overshoot it by a row.
        if character.is_ascii_uppercase() && !"JQ".contains(character) || character.is_ascii_digit()
        {
            let rows: Vec<usize> = (0..height)
                .filter(|&y| (0..width).any(|x| ink(x, y)))
                .collect();
            let (top, bottom) = (rows[0], *rows.last().unwrap());
            assert!(
                (baseline - 1..=baseline).contains(&bottom),
                "{character:?} ends on row {bottom}"
            );
            assert!(
                (artwork::OVERLAY_GLYPH_CAPITAL - 1..=artwork::OVERLAY_GLYPH_CAPITAL + 2)
                    .contains(&(bottom + 1 - top)),
                "{character:?} is {} rows high",
                bottom + 1 - top
            );
        }
    }
}

/// The small glyphs after the glyphs, for the names of the settings on the
/// View page of a recipe: the same characters, the same outline, smaller.
/// The caption glyphs after them, for the tiles of recipes: coverage only,
/// as high as `CAPTION_GLYPH_HEIGHT`, standing on its baseline, and narrow
/// enough that four of them fit in the frame of a tile.
#[test]
fn small_and_caption_glyphs_follow_the_glyphs() {
    let table = artwork::overlay_labels();
    assert!(table.len() <= grkit_core::abi::LABELS_SIZE);
    let small = artwork::OVERLAY_LABELS.len() + artwork::OVERLAY_GLYPH_COUNT;
    for (n, character) in artwork::OVERLAY_GLYPHS.enumerate() {
        let (width, height, pixels) = artwork::overlay_label_pixels(&table, small + n);
        let (large, _, _) =
            artwork::overlay_label_pixels(&table, small - artwork::OVERLAY_GLYPH_COUNT + n);
        assert_eq!(height, artwork::OVERLAY_SMALL_HEIGHT, "{character:?}");
        assert!(
            width > 2 * artwork::OVERLAY_OUTLINE && width <= large,
            "{character:?}"
        );
        assert_eq!(character == ' ', !pixels.contains(&1), "{character:?}");
    }
    let captions = small + artwork::OVERLAY_GLYPH_COUNT;
    let mut widest = 0;
    for (n, &character) in artwork::CAPTION_CHARACTERS.iter().enumerate() {
        let (width, height, pixels) = artwork::overlay_label_pixels(&table, captions + n);
        assert_eq!(
            height,
            artwork::CAPTION_GLYPH_HEIGHT,
            "{}",
            character as char
        );
        let rows: Vec<usize> = (0..height)
            .filter(|&y| (0..width).any(|x| pixels[y * width + x] > 64))
            .collect();
        // The tail of Q passes the baseline.
        if character != b'Q' {
            assert_eq!(
                *rows.last().unwrap() + 1,
                artwork::CAPTION_GLYPH_BASELINE,
                "{}",
                character as char
            );
        }
        widest = widest.max(width);
    }
    // The widest abbreviation that the recipes of the site give, and four
    // digits, fit the 36 pixels inside the frame.
    let width = |text: &str| -> usize {
        text.bytes()
            .map(|c| {
                let n = artwork::CAPTION_CHARACTERS
                    .iter()
                    .position(|&k| k == c)
                    .unwrap();
                artwork::overlay_label_pixels(&table, captions + n).0
            })
            .sum()
    };
    for text in ["C800", "B800", "V500", "NF2", "KOD", "8888"] {
        assert!(width(text) <= 36, "{text} is {} wide", width(text));
    }
    // Four of the widest fit too, so each abbreviation of a value, of up to
    // four characters (module.toml `abbreviations`), fits a tile.
    assert!(
        4 * widest <= 36,
        "the widest caption glyph is {widest} wide"
    );
    // The tile of a recipe: the list frame, the cards above the caption,
    // and an empty caption area on the fill of the tile.
    let tile = artwork::recipe_card_pixels();
    assert_eq!(tile.len(), 40 * 40 * 4);
    let gray = |x: usize, y: usize| tile[(y * 40 + x) * 4];
    let top = artwork::CAPTION_BASELINE - artwork::CAPTION_GLYPH_BASELINE;
    for y in top..37 {
        for x in 2..38 {
            assert_eq!(gray(x, y), artwork::TILE_FILL, "{x},{y}");
        }
    }
    assert!((4..top).any(|y| (2..38).any(|x| gray(x, y) == 210)));
}

/// The labels of GRKit 1.6.0 in their order. A module names a label by its
/// index, so a released label never moves: a new label goes at the end.
const RELEASED_LABELS: [&str; 18] = [
    "GRKit Loaded",
    "XPan",
    "16:9",
    "4:3",
    "2.35",
    "1:1",
    "5:4",
    "7:6",
    "DATE",
    "YMD",
    "YMD HM",
    "MDY",
    "DMY",
    "DMY HM",
    "40mm",
    "70mm",
    "57mm",
    "100mm",
];

#[test]
fn released_labels_keep_their_index() {
    assert_eq!(
        artwork::OVERLAY_LABELS[..RELEASED_LABELS.len()],
        RELEASED_LABELS
    );
    // The labels that a module names by index only grow, and the crop
    // badges follow them.
    const { assert!(artwork::MODULE_LABELS >= 14) };
    assert!(artwork::OVERLAY_LABELS
        [artwork::MODULE_LABELS..artwork::MODULE_LABELS + artwork::CROP_BADGES]
        .iter()
        .all(|label| label.ends_with("mm")));
    // The SDK names the Date Imprint sign at its released index.
    let sdk = fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../runtime/sdk/grkit.h"),
    )
    .unwrap();
    let date: usize = sdk
        .lines()
        .find_map(|line| line.strip_prefix("#define LABEL_DATE "))
        .unwrap()
        .trim_end_matches('U')
        .parse()
        .unwrap();
    assert_eq!(artwork::OVERLAY_LABELS[date], "DATE");
    for header in ["runtime/sdk/grkit.h", "runtime/core.h"] {
        let text = fs::read_to_string(
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../..")
                .join(header),
        )
        .unwrap();
        assert!(
            text.contains("#define LABEL_RATIO_AREA 0x100U"),
            "{header} names a later ratio label the same way"
        );
    }
}

/// Each Framing ratio has a label (FRAMING_RATIO_LABELS), which starts the
/// summary of its value of the Framing module. The ratios of 1.6.0 keep the
/// label of their value (LABEL_RATIO in runtime/sdk/grkit.h).
#[test]
fn each_ratio_has_its_label() {
    use grkit_core::aspect::{label_index, RATIOS};
    let text = fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../modules/framing/text/en.toml"),
    )
    .unwrap();
    // A TOML array of strings is also a JSON array.
    let line = text
        .lines()
        .find_map(|line| line.strip_prefix("summaries = "))
        .unwrap();
    let summaries: Vec<String> = serde_json::from_str(line).unwrap();
    assert_eq!(summaries.len(), RATIOS.len());
    let mut labels = Vec::new();
    for (value, summary) in summaries.iter().enumerate().skip(1) {
        let label = label_index(value);
        assert!(
            summary.starts_with(artwork::OVERLAY_LABELS[label]),
            "label of value {value}"
        );
        if value < 8 {
            assert_eq!(label, value, "a ratio of 1.6.0 keeps its label");
        } else {
            assert!(
                label >= RELEASED_LABELS.len(),
                "a later ratio appends its label"
            );
        }
        labels.push(label);
    }
    labels.sort();
    labels.dedup();
    assert_eq!(labels.len(), RATIOS.len() - 1, "one label for each ratio");
}

/// A native look whose level-0 rows hold `a` and `b` off the diagonal.
fn native_look() -> grkit_core::native_look::NativeLook {
    use grkit_core::native_look::{NativeLook, BANKS, LEVELS};
    let levels: [[[i32; 9]; LEVELS]; BANKS] = std::array::from_fn(|bank| {
        std::array::from_fn(|level| {
            let gain = 1024 - 64 * level as i32;
            let (a, b) = (20 + bank as i32, -10);
            let mut m = [0; 9];
            for r in 0..3 {
                let off = [a * gain / 1024, b * gain / 1024];
                m[r * 3 + (r + 1) % 3] = off[0];
                m[r * 3 + (r + 2) % 3] = off[1];
                m[r * 4] = gain - off[0] - off[1];
            }
            m
        })
    });
    NativeLook::from_levels(
        [
            1298, 750, 0, 0, 1448, 843, 0, 0, 1298, 750, 0, 0, 1205, 843, 0, 0,
        ],
        [
            0, 1, 2, 2, 2, 3, 4, 5, 5, 5, 6, 7, 8, 8, 8, 9, 10, 11, 11, 11,
        ],
        [0; 21],
        &levels,
    )
    .unwrap()
}

fn fn_defaults() -> serde_json::Value {
    json!({"saturation": -2, "hue": 0, "key": 0, "contrast": 1, "highlight": 0, "shadow": -3,
        "sharpness": -3, "shading": 0, "clarity": 0})
}

#[test]
fn native_look_round_trips_in_the_larger_file() {
    let mut effect = fixture();
    effect["native_look"] = native_look().to_json();
    effect["fn_defaults"] = fn_defaults();
    let icon = vec![0; effects::ICON_SIZE];
    let bytes = effects::encode(&effect, &icon).unwrap();
    assert_eq!(bytes.len(), effects::SIZE_WITH_LEVELS);
    assert_eq!(
        u32::from_le_bytes(bytes[84..88].try_into().unwrap()),
        32 | 64
    );
    // The Fn defaults after the set, and no bytes in the reserved field.
    assert_eq!(effects::FN_DEFAULTS, 8624);
    assert_eq!(&bytes[8624..8633], &[0xfe, 0, 0, 1, 0, 0xfd, 0xfd, 0, 0]);
    assert!(bytes[120..128].iter().all(|v| *v == 0));
    let (decoded, _) = effects::decode(&bytes).unwrap();
    assert_eq!(decoded.native_look, Some(native_look()));
    assert_eq!(decoded.to_json(), effect);
    assert_eq!(decoded.encode(&icon).unwrap(), bytes);
}

#[test]
fn native_look_excludes_hue_sectors_and_monochrome() {
    let mut effect = fixture();
    effect["native_look"] = native_look().to_json();
    effect["hue_sectors"] = json!({"matrices": vec![vec![0; 6]; 11], "weight": [0, 0, 0, 0]});
    let icon = vec![0; effects::ICON_SIZE];
    assert!(effects::encode(&effect, &icon).is_err());
    let mut mono = fixture();
    mono["flags"] = json!(1);
    mono["native_look"] = native_look().to_json();
    assert!(effects::encode(&mono, &icon).is_err());
    let mut bad = fixture();
    bad["native_look"] = native_look().to_json();
    bad["fn_defaults"] = fn_defaults();
    bad["fn_defaults"]["shadow"] = json!(5);
    assert!(effects::encode(&bad, &icon).is_err());
}

/// Feature 64 alone: any effect, a monochrome one included, takes the larger file with the
/// defaults at FN_DEFAULTS and zeros elsewhere after SIZE.
#[test]
fn fn_defaults_go_with_any_effect() {
    let icon = vec![0; effects::ICON_SIZE];
    let mut mono = fixture();
    mono["flags"] = json!(1);
    let row = mono["matrix"].as_array().unwrap()[..3].to_vec();
    mono["matrix"] = json!([row.clone(), row.clone(), row].concat());
    let curve = mono["curves"][0].clone();
    mono["curves"] = json!([curve.clone(), curve.clone(), curve]);
    mono["fn_defaults"] = fn_defaults();
    let bytes = effects::encode(&mono, &icon).unwrap();
    assert_eq!(bytes.len(), effects::SIZE_WITH_LEVELS);
    assert_eq!(u32::from_le_bytes(bytes[84..88].try_into().unwrap()), 64);
    assert!(bytes[effects::SIZE..8624].iter().all(|v| *v == 0));
    assert!(bytes[8633..].iter().all(|v| *v == 0));
    let (decoded, _) = effects::decode(&bytes).unwrap();
    assert_eq!(decoded.fn_defaults, Some([-2, 0, 0, 1, 0, -3, -3, 0, 0]));
    assert_eq!(decoded.encode(&icon).unwrap(), bytes);
    // A byte after the defaults, or defaults without the feature bit, fail.
    let mut extra = bytes.clone();
    extra[8633] = 1;
    assert!(effects::decode(&extra).is_err());
    let mut missing = bytes.clone();
    missing[84] = 0;
    assert!(effects::decode(&missing).is_err());
    // Hue levels keep their place before the defaults.
    let mut hue = fixture();
    hue["hue_sectors"] = json!({"matrices": vec![vec![0; 6]; 11], "weight": [0, 0, 0, 0],
        "levels": vec![vec![vec![0; 6]; 11]; 3]});
    hue["fn_defaults"] = fn_defaults();
    let bytes = effects::encode(&hue, &icon).unwrap();
    let (decoded, _) = effects::decode(&bytes).unwrap();
    assert!(decoded.hue_sectors.unwrap().levels.is_some());
    assert_eq!(decoded.fn_defaults, Some([-2, 0, 0, 1, 0, -3, -3, 0, 0]));
}

#[test]
fn a_long_cover_number_takes_a_smaller_size() {
    // YELLOW is too wide at the full size; GREEN keeps it.
    let yellow =
        artwork::render_cine("RICOH", "CINEMA", "YELLOW", artwork::NEUTRAL_PALETTE).unwrap();
    let green = artwork::render_cine("RICOH", "CINEMA", "GREEN", artwork::NEUTRAL_PALETTE).unwrap();
    // The first and last rows with number ink (white) in the body below the name.
    let rows = |rgba: &[u8]| {
        let ink: Vec<usize> = (21..32)
            .filter(|y| (0..40).any(|x| rgba[(y * 40 + x) * 4] > 200))
            .collect();
        (ink[0], *ink.last().unwrap())
    };
    let (top_y, bottom_y) = rows(&yellow);
    let (top_g, bottom_g) = rows(&green);
    assert!(bottom_y - top_y < bottom_g - top_g);
    assert!(
        artwork::render_cine("RICOH", "CINEMA", "123456789", artwork::NEUTRAL_PALETTE).is_err()
    );
}

#[test]
fn the_body_hash_ignores_only_the_name_and_the_icon() {
    let effect = effects::Effect::from_json(&fixture()).unwrap();
    let hash = effects::body_hash(&effect.encode(&[0; effects::ICON_SIZE]).unwrap()).unwrap();
    let covered = effect.encode(&artwork::off_pixels()).unwrap();
    assert_eq!(effects::body_hash(&covered).unwrap(), hash);
    let mut renamed = effect.clone();
    renamed.name = "Other".into();
    let renamed = renamed.encode(&[0; effects::ICON_SIZE]).unwrap();
    assert_eq!(effects::body_hash(&renamed).unwrap(), hash);
    let mut recolored = effect.clone();
    recolored.matrix[0] += 1;
    let recolored = recolored.encode(&[0; effects::ICON_SIZE]).unwrap();
    assert_ne!(effects::body_hash(&recolored).unwrap(), hash);
}

/// Fn Highlight -1 to -4 (`soft_highlights`) keeps the curves of each built-in effect rising
/// where they rise.
#[test]
fn soft_highlights_keep_builtin_curves_rising() {
    use grkit_core::soft_highlights::{soften, LEVELS};
    let mut falls = Vec::new();
    for entry in fs::read_dir(root()).unwrap() {
        let path = entry.unwrap().path().join("effect.json");
        if !path.is_file() {
            continue;
        }
        let bytes = effects::compile_definition(&read_json(path)).unwrap();
        let (effect, _) = effects::decode(&bytes).unwrap();
        for level in 1..=LEVELS {
            for (own, soft) in effect.curves.iter().zip(soften(&effect.curves, level)) {
                let fall = (1..256)
                    .filter(|&i| own[i] >= own[i - 1])
                    .map(|i| i32::from(soft[i - 1]) - i32::from(soft[i]))
                    .max()
                    .unwrap_or(0);
                if fall > 0 {
                    falls.push((effect.id.clone(), level, fall));
                }
            }
        }
    }
    assert!(falls.is_empty(), "{falls:?}");
}

/// A new identity and icon change only those bytes and the CRC: the same file as the decoded
/// effect encoded again, for each published effect.
#[test]
fn relabel_matches_encoding_again() {
    let icon = artwork::off_pixels();
    for entry in fs::read_dir(root()).unwrap() {
        let path = entry.unwrap().path().join("effect.json");
        if !path.is_file() {
            continue;
        }
        let bytes = effects::compile_definition(&read_json(path)).unwrap();
        let (mut effect, _) = effects::decode(&bytes).unwrap();
        effect.id = "copy-of-it".into();
        effect.name = "A Copy".into();
        assert_eq!(
            effects::relabel(&bytes, "copy-of-it", "A Copy", &icon).unwrap(),
            effect.encode(&icon).unwrap(),
            "{}",
            effect.id
        );
    }
}

/// A file of a later GRKit, with a feature and a size that this build does not know, still
/// shows its identity and takes a new one, and keeps the rest of its bytes.
#[test]
fn a_later_file_keeps_what_this_build_cannot_read() {
    use grkit_core::abi::{GRF_BYTES, GRF_CRC, GRF_FEATURES, GRF_ICON, GRF_ID, GRF_NAME};
    let mut later = effects::encode(&fixture(), &[0; effects::ICON_SIZE]).unwrap();
    later.resize(effects::SIZE + 1024, 7);
    let size = later.len() as u32;
    later[GRF_BYTES..GRF_BYTES + 4].copy_from_slice(&size.to_le_bytes());
    later[GRF_FEATURES..GRF_FEATURES + 4].copy_from_slice(&(1u32 << 20).to_le_bytes());
    let crc = effects::checksum(&later);
    later[GRF_CRC..GRF_CRC + 4].copy_from_slice(&crc.to_le_bytes());
    assert!(effects::decode(&later).is_err());

    let header = effects::Header::read(&later).unwrap();
    assert_eq!(
        (header.id.as_str(), header.name.as_str()),
        ("custom-v1", "Custom")
    );
    assert_eq!(header.unknown_features(), 1 << 20);

    let icon = artwork::off_pixels();
    let renamed = effects::relabel(&later, "mine", "Mine", &icon).unwrap();
    let header = effects::Header::read(&renamed).unwrap();
    assert_eq!((header.id.as_str(), header.name.as_str()), ("mine", "Mine"));
    assert_eq!(header.icon, icon);
    let kept = |file: &[u8]| {
        [
            &file[..GRF_CRC],
            &file[GRF_CRC + 4..GRF_ID],
            &file[GRF_NAME + 32..GRF_ICON],
            &file[GRF_ICON + effects::ICON_SIZE..],
        ]
        .concat()
    };
    assert_eq!(kept(&renamed), kept(&later));
    assert!(effects::relabel(&later, "Not An ID", "Mine", &icon).is_err());
}

#[test]
fn mono_lut_encodes_three_equal_curves() {
    use grkit_core::{cube::Cube, effects};

    let cube = Cube::parse(b"LUT_1D_SIZE 2\n0 0 0\n1 1 1\n").unwrap();
    let effect = effects::mono_lut(&cube, "fp4-plus", "Ilford FP4+ 125").unwrap();
    assert!(effect.monochrome());
    assert_eq!(
        [
            effect.curves[0][0],
            effect.curves[0][128],
            effect.curves[0][255]
        ],
        [0, 8224, 16383]
    );
    assert_eq!(effect.curves, [effect.curves[0]; 3]);
    let blob = effect.encode(&[0; effects::ICON_SIZE]).unwrap();
    assert_eq!(effects::decode(&blob).unwrap().0, effect);
}

#[test]
fn mono_lut_samples_3d_luminance_on_the_neutral_axis() {
    use grkit_core::{cube::Cube, effects};

    // Red changes fastest. This LUT sends the input's red channel to green only.
    let cube =
        Cube::parse(b"LUT_3D_SIZE 2\n0 0 0\n0 1 0\n0 0 0\n0 1 0\n0 0 0\n0 1 0\n0 0 0\n0 1 0\n")
            .unwrap();
    let effect = effects::mono_lut(&cube, "green", "Green").unwrap();
    assert_eq!(effect.curves[0][0], 0);
    assert_eq!(effect.curves[0][255], 11717);
    assert_eq!(effect.curves, [effect.curves[0]; 3]);
    assert!(effects::mono_lut(&cube, "green", "A very long label").is_err());
}
