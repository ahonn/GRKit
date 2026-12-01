//! Keep Color of a monochrome effect: the picture keeps one color, and the rest is black and
//! white.
//!
//! A monochrome effect renders gray: its matrix has one gray row (`effects/README.md`). With
//! a kept color, the record renders the colors of one of the camera's own looks instead
//! (`LOOKS`: its look matrix, with the tone curves of the effect), which the setting Keep
//! Color Base of the core chooses. The camera's hue-sector stage (`hue`) removes the chroma
//! of the other hues (`sectors`), in the live view, the review, and the picture, and
//! selective color (`selective`) then removes the faint chroma of near-gray parts from the
//! recorded picture, which the stage cannot tell by hue. So the kept color has the hue,
//! saturation, and brightness of that look, and the rest is the luminance of that picture.
//!
//! INSTALL keeps the gray row of each monochrome effect, copies the look matrix of each of
//! `LOOKS` from the camera to the header, and writes the hue-sector set
//! (`runtime/keep_color.h`), and the core switches the record between the gray row and the
//! matrix of the chosen look.

use crate::hue;
use crate::selective::Selective;
use serde_json::json;

/// The colors in the order of their stored values: 0 is Off, black and white. The six colors
/// are those of the Partial Color filters of Fujifilm cameras.
pub const COLORS: [&str; 7] = ["Off", "Red", "Orange", "Yellow", "Green", "Blue", "Purple"];
/// The looks whose colors a kept color can have, as labels of `native::TYPES`, in
/// the order of the values of Keep Color Base: Standard is the default. Negative Film is left
/// out: on GR IV 1.20 and later its look matrix is that of Standard.
pub const LOOKS: [&str; 3] = ["Standard", "Vivid", "PositiveFilm"];

/// The index of each of `LOOKS` in the portable order of the native types, which
/// `NATIVE_TYPE_CODES` of a build follows.
pub fn look_types() -> Vec<usize> {
    LOOKS
        .iter()
        .map(|label| {
            crate::native::TYPES
                .iter()
                .position(|t| t.label == *label)
                .expect("a native type of each look")
        })
        .collect()
}

/// The short label of each color on the camera: the parameter page has room for two
/// characters.
pub const LABELS: [&str; 7] = ["--", "R", "O", "Y", "G", "B", "P"];

/// The hue range of each color after Off, as a selective color definition: the hue is the
/// angle of (Cb, Cr) in degrees, the widths are the inner and outer half widths toward
/// smaller and larger angles, and the chroma gate fades out pairs of low chroma. The ranges
/// follow in-camera Partial Color pictures of a Fujifilm X-T20 (one scene in each color and
/// without the filter): a pair keeps half of its chroma at about the bounds that those
/// pictures show. Those pictures also keep the faint colors of a range, so the gate fades
/// out only the lowest chroma, about the noise of a gray.
fn definition(color: usize) -> serde_json::Value {
    match color {
        1 => json!({"hue": 108.6, "lower": [10, 18], "higher": [6, 12], "chroma": [1, 5]}),
        2 => json!({"hue": 135, "lower": [6, 14], "higher": [6, 14], "chroma": [1, 5]}),
        3 => json!({"hue": 160, "lower": [10, 18], "higher": [12, 22], "chroma": [1, 5]}),
        4 => json!({"hue": 218, "lower": [32, 44], "higher": [32, 44], "chroma": [1, 5]}),
        5 => json!({"hue": 320, "lower": [30, 40], "higher": [30, 40], "chroma": [1, 5]}),
        6 => json!({"hue": 45, "lower": [18, 30], "higher": [16, 28], "chroma": [1, 5]}),
        _ => panic!("no kept color {color}"),
    }
}

/// The selective color of each color after Off, as the 14 bytes that a GRF and a record
/// store.
pub fn selective_bytes() -> Vec<[u8; crate::selective::SIZE]> {
    (1..COLORS.len())
        .map(|color| {
            Selective::from_definition(&definition(color))
                .expect("a valid kept color")
                .to_bytes()
        })
        .collect()
}

/// The rows of the bank that removes all chroma in the MultiAxial stage, in Q10: the stage's
/// luminance (`hue::STAGE`), so a gray keeps the luminance of its color.
pub const DESATURATE: [i32; 3] = [308, 600, 116];
/// The banks of the MultiAxial stage of a kept color: 0 keeps the color (the identity), 1
/// removes its chroma, and 2 removes half of it, between the two.
pub const KEEP_BANK: u8 = 0;
pub const GRAY_BANK: u8 = 1;
pub const HALF_BANK: u8 = 2;

/// Bins of the stage's joined hue coordinate (0..8192) for `banks`.
const BINS: usize = 512;

/// The bank of each bin of the stage's joined hue coordinate for the selective color
/// `table`: the share of chroma that it leaves to the colors of the bin, averaged over a
/// grid of gamma-encoded colors (as the recorded picture holds them) whose linear values
/// fall in the bin. The stage finds the hue of linear colors, and the hue of a color shifts
/// between the two encodings with its saturation, so the grid weighs each color as a
/// picture can hold it. A bin without colors takes the bank of the bin before it.
fn banks(table: &[u8]) -> [u8; BINS] {
    let chroma = |p: [f64; 3]| {
        let cb = -0.168736 * p[0] - 0.331264 * p[1] + 0.5 * p[2];
        let cr = 0.5 * p[0] - 0.418688 * p[1] - 0.081312 * p[2];
        cb.hypot(cr)
    };
    let mut sums = [(0.0f64, 0.0f64); BINS];
    let steps = 32;
    for r in 0..=steps {
        for g in 0..=steps {
            for b in 0..=steps {
                let rgb = [r, g, b].map(|v| f64::from(v) / f64::from(steps));
                let before = chroma(rgb);
                if before < 0.06 {
                    continue;
                }
                let Some(c) = hue::coordinate(rgb.map(|v| v.powf(2.2))) else {
                    continue;
                };
                let share = chroma(crate::selective::apply_rgb(table, rgb)) / before;
                let bin = ((c / 8192.0 * BINS as f64) as usize).min(BINS - 1);
                sums[bin].0 += share * before;
                sums[bin].1 += before;
            }
        }
    }
    let mut out = [GRAY_BANK; BINS];
    let mut last = GRAY_BANK;
    for (bin, (share, weight)) in sums.iter().enumerate() {
        if *weight > 0.0 {
            last = match share / weight {
                s if s >= 0.6 => KEEP_BANK,
                s if s >= 0.15 => HALF_BANK,
                _ => GRAY_BANK,
            };
        }
        out[bin] = last;
    }
    // The hardware has five segments in each quadrant: a run shorter than MIN_RUN bins at
    // the edge of a range joins the run before it.
    const MIN_RUN: usize = 6;
    loop {
        let mut changed = false;
        let mut start = 0;
        while start < BINS {
            let mut end = start;
            while end < BINS && out[end] == out[start] {
                end += 1;
            }
            if end - start < MIN_RUN {
                let before = out[(start + BINS - 1) % BINS];
                if before != out[start] {
                    out[start..end].fill(before);
                    changed = true;
                }
            }
            start = end;
        }
        if !changed {
            return out;
        }
    }
}

/// The MultiAxial bounds and bank selectors of each color after Off (`hue::bank_in`): the
/// hue range of its selective color keeps its chroma in the live view, and the other hues
/// lose it, so the live view shows the kept color as the recorded picture does.
pub fn sectors() -> Vec<([u16; 16], [u8; 20])> {
    selective_bytes()
        .iter()
        .map(|bytes| {
            let table = Selective::from_bytes(bytes)
                .expect("a valid kept color")
                .table();
            let banks = banks(&table);
            let mut bounds = [0u16; 16];
            let mut selectors = [0u8; 20];
            for quarter in 0..4 {
                let q = hue::QUADRANT_AT[quarter];
                // The runs of one bank from the top of the quadrant down: each bound is
                // the lowest x of its run, and the last run reaches 0.
                let mut runs: Vec<(u8, u16)> = Vec::new();
                for x in (0..2048u16).rev() {
                    let b = banks[(quarter * 2048 + usize::from(x)) * BINS / 8192];
                    match runs.last_mut() {
                        Some(run) if run.0 == b => run.1 = x,
                        _ => runs.push((b, x)),
                    }
                }
                assert!(runs.len() <= 5, "a kept color needs at most five segments");
                for (n, (b, low)) in runs.iter().enumerate() {
                    selectors[5 * q + n] = *b;
                    if n + 1 < runs.len() {
                        bounds[4 * q + n] = *low;
                    }
                }
            }
            (bounds, selectors)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each color keeps its own hue and drops the hue of each other color.
    #[test]
    fn each_color_keeps_only_its_hue() {
        let tables: Vec<Vec<u8>> = selective_bytes()
            .iter()
            .map(|bytes| Selective::from_bytes(bytes).unwrap().table())
            .collect();
        // A saturated display color near the center of each range.
        let samples: [[f64; 3]; 6] = [
            [0.85, 0.1, 0.12],
            [0.95, 0.5, 0.1],
            [0.95, 0.8, 0.1],
            [0.15, 0.7, 0.2],
            [0.15, 0.35, 0.9],
            [0.7, 0.1, 0.8],
        ];
        let chroma = |rgb: [f64; 3]| (rgb[0] - rgb[1]).abs().max((rgb[1] - rgb[2]).abs());
        let sectors = sectors();
        for (color, table) in tables.iter().enumerate() {
            for (sample, rgb) in samples.iter().enumerate() {
                let kept = chroma(crate::selective::apply_rgb(table, *rgb)) > 0.1;
                assert_eq!(kept, sample == color, "color {color} sample {sample}");
                // The live view keeps the same color in the MultiAxial stage.
                let linear = rgb.map(|c| c.powf(2.2));
                let (bounds, selectors) = &sectors[color];
                let b = hue::bank_in(bounds, selectors, hue::coordinate(linear).unwrap());
                assert_eq!(
                    b == 0,
                    sample == color,
                    "stage color {color} sample {sample}"
                );
            }
        }
    }
}
