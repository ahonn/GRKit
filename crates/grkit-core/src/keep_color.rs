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
/// pictures show. Three bounds follow GR III pictures instead: Red reaches about 128
/// degrees, where the camera puts red brick and pinkish red; Orange reaches down to about 112
/// degrees, so vermilion is both red and orange; and Yellow reaches about 172 degrees, past
/// the lemons and taxis at 150 to 165 degrees. Those pictures also keep the faint colors of a
/// range, so the gate fades out only the lowest chroma, about the noise of a gray.
fn definition(color: usize) -> serde_json::Value {
    match color {
        1 => json!({"hue": 112, "lower": [14, 22], "higher": [12, 20], "chroma": [1, 5]}),
        2 => json!({"hue": 135, "lower": [18, 28], "higher": [6, 14], "chroma": [1, 5]}),
        3 => json!({"hue": 160, "lower": [10, 18], "higher": [8, 16], "chroma": [1, 5]}),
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
        for (color, table) in tables.iter().enumerate() {
            for (sample, rgb) in samples.iter().enumerate() {
                let kept = chroma(crate::selective::apply_rgb(table, *rgb)) > 0.1;
                assert_eq!(kept, sample == color, "color {color} sample {sample}");
            }
        }
    }
}
