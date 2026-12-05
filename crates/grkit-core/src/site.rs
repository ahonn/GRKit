//! Effect files for the website: compiled effects, preview tables, and their catalog.
//!
//! Published preview tables render scene-linear sRGB from decoded RAW photos. The sRGB
//! transfer function spaces the table coordinates more densely in the shadows. The
//! Standard baseline and each effect render the same linear input independently.

use anyhow::{ensure, Context, Result};
use serde_json::{json, Value};
use std::collections::BTreeSet;

use crate::cube::{self, Encoding};
use crate::effects::{self, Effect};
use crate::fit::{self, Model, Params};
use crate::native_look::{self, NativeLook};
use crate::selective::{self, Selective};
use crate::{hue, packaging, Files};

/// The runtime build whose catalog the site shows. Its Standard base gamma is also the
/// one that `grkit effects import` reads from the firmware, so the CLI and the site fit
/// imported LUTs over the same table.
pub const PREVIEW_TARGET: &str = "gr3-2.10";
/// Points on each axis of a preview table.
pub const LUT_SIZE: usize = 33;
pub const CATALOG_SCHEMA: &str = "grkit-site-effects-v1";
const STANDARD_PREVIEW: &str = "preview/standard.lut";
/// A bound on the catalog. A package still holds at most `runtime::MAX_COUNT` effects.
pub const MAX_EFFECTS: usize = 100;

fn unit(m: &[i16; 9]) -> [f64; 9] {
    m.map(|v| v as f64 / 8192.0)
}

/// The effect ID of the file name sample in the generated module.
const FILENAME_SAMPLE: &str = "velvia-100-v1";

/// The constants that the site shares with the packager, as a TypeScript module.
pub fn generated() -> Vec<(&'static str, String)> {
    let filename = effects::filename(FILENAME_SAMPLE).expect("a valid sample ID");
    let module = format!(
        "// Generated from crates/grkit-core/src/site.rs. Do not edit: change the\n\
         // constants there, then run\n\
         // GRKIT_UPDATE_GENERATED=1 cargo test -p grkit-core --test generated.\n\n\
         /** The target whose effects and previews the site shows. */\n\
         export const PREVIEW_TARGET = '{PREVIEW_TARGET}';\n\n\
         /** The effects that one package can hold. */\n\
         export const MAX_EFFECTS = {};\n\n\
         /** The schema of the effect catalog of each target. */\n\
         export const CATALOG_SCHEMA = '{CATALOG_SCHEMA}';\n\n\
         /** The longest effect name and the longest effect ID (effects.rs). */\n\
         export const EFFECT_NAME_MAX = {};\n\
         export const EFFECT_ID_MAX = {};\n\n\
         /** An effect ID and the name of its GRF file in a package (effects::filename). */\n\
         export const EFFECT_FILENAME_SAMPLE = {{ id: '{FILENAME_SAMPLE}', filename: '{filename}' }} as const;\n",
        crate::runtime::MAX_COUNT,
        effects::NAME_MAX,
        effects::ID_MAX,
    );
    vec![
        ("web/src/generated/site.ts", module),
        ("web/src/generated/framing.ts", framing_module()),
    ]
}

/// The Framing ratios of the camera menu (`aspect::RATIOS`), as a TypeScript
/// module: the landing page and the module texts list them.
fn framing_module() -> String {
    use crate::aspect::{rows, RATIOS};
    let mut out = String::from(
        "// Generated from crates/grkit-core/src/aspect/ratios.rs. Do not edit: change the\n\
         // table there, then run\n\
         // GRKIT_UPDATE_GENERATED=1 cargo test -p grkit-core --test generated.\n\n\
         /** The Framing ratios in the order of the camera menu: the row, the\n \
         * summary, and the width over the height. */\n\
         export const FRAMING_RATIOS = [\n",
    );
    for &value in &rows("gr3")[1..] {
        let ratio = &RATIOS[value];
        out.push_str(&format!(
            "  {{ label: '{}', name: '{}', ratio: {} / {} }},\n",
            ratio.row, ratio.summary, ratio.aspect.0, ratio.aspect.1
        ));
    }
    out.push_str("] as const;\n");
    out
}

/// The model parameters of a decoded effect.
pub fn params(effect: &Effect) -> Params {
    Params {
        matrix: unit(&effect.matrix),
        curves: effect.curves.map(|curve| curve.map(f64::from)),
        post: native_saturation(effect),
        sectors: effect.hue_sectors.as_ref().map(hue::HueSectors::stage),
        native: effect.native_look.as_ref().map(NativeLook::stage),
    }
}

/// The post matrix of an effect, then the default saturation of a native look, which
/// GR III applies after the post matrix as GR IV does.
fn native_saturation(effect: &Effect) -> [f64; 9] {
    let post = effect.post_matrix.as_ref().map_or(fit::IDENTITY, unit);
    match (&effect.native_look, &effect.fn_defaults) {
        (Some(_), Some(defaults)) => {
            let s = native_look::saturation_matrix(defaults[0]);
            std::array::from_fn(|k| (0..3).map(|n| s[k / 3 * 3 + n] * post[n * 3 + k % 3]).sum())
        }
        _ => post,
    }
}

/// The input scale of GR III still pictures (`native_tone::ToneSteps`), as GR III 2.10
/// computes it for a daylight scene. Previews use it to place the tone steps of a native look.
pub const GR3_STILL_SCALE: u32 = 17829;

/// The two base curves that place a native look's default tone steps (key, contrast,
/// highlight, shadow) in its preview: the camera's base curve at neutral steps and at the
/// look's steps. They come from the firmware of the look, so a page that keeps them can
/// draw the preview again without the firmware.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToneCurves {
    pub neutral: [u16; 256],
    pub look: [u16; 256],
}

impl ToneCurves {
    /// The number of values of `to_values`: the neutral curve, then the look curve.
    pub const VALUES: usize = 512;

    /// The curves of the default tone steps `defaults` (`effects::FN_KEYS` order).
    pub fn new(tables: &crate::native_tone::ToneTables, defaults: &[i8; 9]) -> Self {
        use crate::native_tone::ToneSteps;
        let steps = |key: i8, contrast: i8, shadow: i8, highlight: i8| ToneSteps {
            key: key.into(),
            contrast: contrast.into(),
            shadow: shadow.into(),
            highlight: highlight.into(),
            input_scale: GR3_STILL_SCALE,
        };
        // effects::FN_KEYS: saturation, hue, key, contrast, highlight, shadow, ...
        Self {
            neutral: tables.base_curve(&steps(0, 0, 0, 0)),
            look: tables.base_curve(&steps(defaults[2], defaults[3], defaults[5], defaults[4])),
        }
    }

    pub fn to_values(&self) -> Vec<u16> {
        [self.neutral, self.look].concat()
    }

    /// The curves of `to_values`. It fails for another number of values.
    pub fn from_values(values: &[u16]) -> Result<Self> {
        ensure!(
            values.len() == Self::VALUES,
            "Tone curves need {} values, not {}",
            Self::VALUES,
            values.len()
        );
        let (neutral, look) = values.split_at(256);
        Ok(Self {
            neutral: neutral.try_into()?,
            look: look.try_into()?,
        })
    }

    /// The base gamma of the preview: `base_gamma` after the change that the look's steps
    /// make to the base curve. A Standard code `v` becomes `S'(S^-1(v))`, where `S` and `S'`
    /// are the neutral and look curves, so the preview keeps the coordinates of the Standard
    /// baseline.
    pub fn base(&self, base_gamma: &[u16; 256]) -> [u16; 256] {
        let (neutral, look) = (&self.neutral, &self.look);
        let at = |curve: &[u16; 256], x: f64| {
            let x = x.clamp(0.0, 255.0);
            let low = (x as usize).min(254);
            let t = x - low as f64;
            f64::from(curve[low]) * (1.0 - t) + f64::from(curve[low + 1]) * t
        };
        // The input of the neutral curve that gives `v`; the curve rises monotonically.
        let inverse = |v: f64| {
            let i = neutral.partition_point(|&c| f64::from(c) < v);
            match i {
                0 => 0.0,
                256 => 255.0,
                i => {
                    let (a, b) = (f64::from(neutral[i - 1]), f64::from(neutral[i]));
                    (i - 1) as f64 + if b > a { (v - a) / (b - a) } else { 0.0 }
                }
            }
        };
        base_gamma.map(|v| at(look, inverse(f64::from(v))).round().clamp(0.0, 16384.0) as u16)
    }
}

/// The tone curves of a native look from the tone tables of its firmware, or None for a
/// look without default tone steps.
pub fn native_tone_curves(
    effect: &Effect,
    tables: &crate::native_tone::ToneTables,
) -> Option<ToneCurves> {
    effect
        .fn_defaults
        .as_ref()
        .map(|defaults| ToneCurves::new(tables, defaults))
}

/// The RAW preview table of an effect with Fn defaults (`linear_preview_lut`) after its
/// default tone steps, from the tone curves of the firmware that the effect came from.
pub fn native_preview_lut(
    base_gamma: &[u16; 256],
    effect: &Effect,
    curves: Option<&ToneCurves>,
) -> Result<Vec<u8>> {
    let base = match curves {
        Some(curves) => curves.base(base_gamma),
        None => *base_gamma,
    };
    linear_preview_lut(&base, effect)
}

/// A legacy Standard-JPEG input table, red fastest, then green, then blue.
/// Published catalogs use `linear_preview_lut` instead.
pub fn preview_lut(base_gamma: &[u16; 256], effect: &Effect) -> Result<Vec<u8>> {
    let params = params(effect);
    let selective = effect.selective.as_ref().map(Selective::table);
    let model = Model::new(base_gamma);
    let step = |i: usize| i as f64 / (LUT_SIZE - 1) as f64;
    let mut table = Vec::with_capacity(LUT_SIZE.pow(3) * 3);
    for b in 0..LUT_SIZE {
        for g in 0..LUT_SIZE {
            for r in 0..LUT_SIZE {
                // Scene-linear light that Standard renders as this display color.
                let linear = model.decode(Encoding::Standard, [step(r), step(g), step(b)]);
                let mut display = model.render(&params, linear);
                if let Some(table) = &selective {
                    display = selective::apply_rgb(table, display);
                }
                table.extend(display.map(|v| (v * 255.0).round() as u8));
            }
        }
    }
    Ok(table)
}

/// Samples linear sRGB through an sRGB coordinate shaper, with 8-bit display RGB output.
fn linear_lut(render: impl Fn([f64; 3]) -> [f64; 3]) -> Vec<u8> {
    let step = |i: usize| cube::srgb_decode(i as f64 / (LUT_SIZE - 1) as f64);
    let mut table = Vec::with_capacity(LUT_SIZE.pow(3) * 3);
    for b in 0..LUT_SIZE {
        for g in 0..LUT_SIZE {
            for r in 0..LUT_SIZE {
                let display = render([step(r), step(g), step(b)]);
                table.extend(display.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8));
            }
        }
    }
    table
}

/// Renders RAW linear sRGB, using sRGB-encoded lookup coordinates in red-fastest order.
/// The output contains `LUT_SIZE` cubed 8-bit RGB samples.
pub fn linear_preview_lut(base_gamma: &[u16; 256], effect: &Effect) -> Result<Vec<u8>> {
    let params = params(effect);
    let selective = effect.selective.as_ref().map(Selective::table);
    let model = Model::new(base_gamma);
    Ok(linear_lut(|linear| {
        let display = model.render(&params, linear);
        match &selective {
            Some(table) => selective::apply_rgb(table, display),
            None => display,
        }
    }))
}

/// The Standard baseline for RAW previews, with the same coordinates as effect tables.
/// Standard applies its look matrix and base gamma directly, without effect curves.
pub fn standard_linear_preview_lut(base_gamma: &[u16; 256]) -> Vec<u8> {
    let model = Model::new(base_gamma);
    linear_lut(|linear| model.standard(linear))
}

/// Standard base64 with padding. The catalog carries each 40 x 40 RGBA icon
/// in this form, so the site shows the pixels that the camera shows.
fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let word = chunk.iter().enumerate().fold(0u32, |word, (i, byte)| {
            word | u32::from(*byte) << (16 - 8 * i)
        });
        for i in 0..4 {
            out.push(if i <= chunk.len() {
                char::from(ALPHABET[(word >> (18 - 6 * i) & 63) as usize])
            } else {
                '='
            });
        }
    }
    out
}

fn text<'a>(value: &'a Value, what: &str) -> Result<&'a str> {
    value
        .as_str()
        .with_context(|| format!("Expected effect {what}"))
}

/// Checks a Standard base gamma table from a site catalog: 256 values from 0 that do
/// not decrease and end near 16384, as `grkit_build::firmware::standard_base_gamma` reads them.
pub fn base_gamma(values: &[u16]) -> Result<[u16; 256]> {
    let table: [u16; 256] = values
        .try_into()
        .context("Expected 256 base gamma values")?;
    ensure!(
        table[0] == 0
            && table.windows(2).all(|pair| pair[0] <= pair[1])
            && (16000..=16384).contains(&table[255]),
        "Unexpected Standard base gamma"
    );
    Ok(table)
}

/// Compiles effect definitions for the site catalog of `target`, whose firmware holds
/// `base_gamma`. The result holds `catalog.json`, one `.GRF` per effect under its
/// package filename, `preview/<id>.lut`, and the Standard baseline preview table.
/// The catalog also gives `base_gamma`, so the site can import LUTs without the firmware.
pub fn publish_effects(
    definitions: &[Value],
    base_gamma: &[u16; 256],
    target: &str,
) -> Result<Files> {
    ensure!(
        (1..=MAX_EFFECTS).contains(&definitions.len()),
        "Expected 1 to {MAX_EFFECTS} effects"
    );
    let mut files = Files::new();
    files.insert(
        STANDARD_PREVIEW.into(),
        standard_linear_preview_lut(base_gamma),
    );
    let mut ids = BTreeSet::new();
    let mut entries = Vec::new();
    for definition in definitions {
        let blob = effects::compile_definition(definition)?;
        let (effect, icon) = effects::decode(&blob)?;
        let id = effect.id.as_str();
        let file = effects::filename(id)?;
        ensure!(
            ids.insert(id.to_owned()) && !files.contains_key(&file),
            "Duplicate effect ID or filename hash collision: {id}"
        );
        let attribution = &definition["attribution"];
        let preview = format!("preview/{id}.lut");
        ensure!(
            !files.contains_key(&preview),
            "Effect preview conflicts with the Standard baseline: {id}"
        );
        let mut entry = json!({
            "id": id,
            "name": effect.name,
            "icon": base64(&icon),
            "monochrome": effect.monochrome(),
            "look": text(&attribution["target"], "target look")?,
            "origin": text(&attribution["origin"], "origin")?,
            "license": text(&attribution["license"], "license")?,
            "file": file,
            "sha256": packaging::sha256(&blob),
            // The features of the file: a phone adds the Look only to a camera
            // that takes each of them.
            "features": effects::Header::read(&blob)?.features,
            "preview": preview,
        });
        // The site draws a film cover icon from its fields with web fonts, so it
        // stays sharp at any size. The pixels remain the camera's icon.
        if definition["icon"].get("template").is_some() {
            entry["cover"] = definition["icon"].clone();
        }
        entries.push(entry);
        files.insert(preview, linear_preview_lut(base_gamma, &effect)?);
        files.insert(file, blob);
    }
    let catalog = json!({
        "schema": CATALOG_SCHEMA,
        "target": target,
        // The site fits imported LUTs over this table, as `grkit effects import` does with
        // the table that it reads from the firmware. See `base_gamma`.
        "base_gamma": base_gamma.as_slice(),
        "preview": {
            "size": LUT_SIZE,
            "order": "rgb",
            "input": "linear-srgb16",
            "shaper": "srgb",
            "baseline": STANDARD_PREVIEW,
        },
        "effects": entries,
    });
    files.insert("catalog.json".into(), packaging::json_bytes(&catalog)?);
    Ok(files)
}
