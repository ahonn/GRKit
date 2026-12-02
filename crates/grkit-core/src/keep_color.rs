//! Partial Color of a monochrome effect: the picture keeps one color, and the rest is black and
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
/// the order of the values of Partial Color Base: Standard is the default. Negative Film is left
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
/// give the effect of the Partial Color filters of Fujifilm cameras on the same scenes: the
/// pictures of a Fujifilm X-T20 (a color checker, its normal picture and one for each color)
/// and of an X-T10 (a garden), each taken as the scene of a GR III, give the share of chroma
/// that each filter keeps at each hue of the GR picture. A pair keeps half of its chroma at
/// about the hue where the filter keeps half. The GR renders a scene with other hues than a
/// Fujifilm camera, so the ranges are not those of the Fujifilm pictures: green reaches into
/// blue-green, and purple into lilac. Those filters also keep the faint colors of a range, so
/// the gate fades out only the lowest chroma, about the noise of a gray. Blue fades out up to
/// a chroma of 60: the tone curves of an effect raise the chroma of a light, faint color, and
/// a near-white wall that the filter keeps faint would turn clearly blue.
fn definition(color: usize) -> serde_json::Value {
    match color {
        1 => json!({"hue": 97, "lower": [9, 21], "higher": [7, 19], "chroma": [1, 5]}),
        2 => json!({"hue": 130, "lower": [14, 26], "higher": [11, 23], "chroma": [1, 5]}),
        3 => json!({"hue": 166, "lower": [9, 21], "higher": [10, 22], "chroma": [1, 5]}),
        4 => json!({"hue": 242, "lower": [46, 58], "higher": [45, 57], "chroma": [1, 5]}),
        5 => json!({"hue": 328, "lower": [22, 34], "higher": [21, 33], "chroma": [20, 60]}),
        6 => json!({"hue": 22, "lower": [24, 36], "higher": [30, 40], "chroma": [1, 5]}),
        _ => panic!("no kept color {color}"),
    }
}

/// The chroma gain and the hue turn in degrees of the kept color of each color after Off,
/// toward the colors that the Fujifilm filters keep (see `definition`). Those keep about 1.2
/// times the chroma of their normal picture and its hue. The gain works before the tone
/// curves of an effect, which leave about 0.8 of the chroma of the look, so a gain of 1.5
/// gives about 1.2. Blue takes less, as its gate fades its light colors. The GR renders
/// yellow about 5 degrees greener than they do, and purple deeper.
const ADJUST: [(f64, f64); 6] = [
    (1.45, 0.0),
    (1.45, 0.0),
    (1.5, -5.0),
    (1.5, 0.0),
    (1.2, 0.0),
    (0.85, 0.0),
];

/// The selective color of each color after Off, as the 14 bytes that a GRF and a record
/// store. The range turns with the hue of the kept color (`ADJUST`), so it keeps the same
/// colors of the scene.
pub fn selective_bytes() -> Vec<[u8; crate::selective::SIZE]> {
    (1..COLORS.len())
        .map(|color| {
            let mut definition = definition(color);
            let hue = definition["hue"].as_f64().expect("a hue") + ADJUST[color - 1].1;
            definition["hue"] = json!(hue.rem_euclid(360.0));
            Selective::from_definition(&definition)
                .expect("a valid kept color")
                .to_bytes()
        })
        .collect()
}

/// The matrix that gives the kept color of each color after Off its gain and turn (`ADJUST`),
/// Q12, row-major: the runtime multiplies the look matrix by it (runtime/keep_color.h). It
/// keeps the luminance of the stage (`DESATURATE`) and turns and scales the chroma, as the
/// angle of (Cb, Cr) gives the hue.
pub fn adjust_matrices() -> Vec<[i32; 9]> {
    let [wr, wg, wb] = DESATURATE.map(|w| f64::from(w) / 1024.0);
    ADJUST
        .iter()
        .map(|&(gain, turn)| {
            let (sin, cos) = turn.to_radians().sin_cos();
            // RGB to (Y, Cb, Cr), the turn and gain of (Cb, Cr), and back.
            let to = [
                [wr, wg, wb],
                [-wr / (2.0 * (1.0 - wb)), -wg / (2.0 * (1.0 - wb)), 0.5],
                [0.5, -wg / (2.0 * (1.0 - wr)), -wb / (2.0 * (1.0 - wr))],
            ];
            let turn = [
                [1.0, 0.0, 0.0],
                [0.0, gain * cos, -gain * sin],
                [0.0, gain * sin, gain * cos],
            ];
            let back = invert(to);
            let m = multiply(back, multiply(turn, to));
            std::array::from_fn(|i| (m[i / 3][i % 3] * 4096.0).round() as i32)
        })
        .collect()
}

type Matrix = [[f64; 3]; 3];

fn multiply(a: Matrix, b: Matrix) -> Matrix {
    std::array::from_fn(|r| std::array::from_fn(|c| (0..3).map(|k| a[r][k] * b[k][c]).sum()))
}

fn invert(m: Matrix) -> Matrix {
    let det = m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
    std::array::from_fn(|r| {
        std::array::from_fn(|c| {
            let (r1, r2, c1, c2) = ((c + 1) % 3, (c + 2) % 3, (r + 1) % 3, (r + 2) % 3);
            (m[r1][c1] * m[r2][c2] - m[r1][c2] * m[r2][c1]) / det
        })
    })
}

/// The rows of the bank that removes all chroma in the MultiAxial stage, in Q10: the stage's
/// luminance (`hue::STAGE`), so a gray keeps the luminance of its color.
pub const DESATURATE: [i32; 3] = [308, 600, 116];
#[cfg(test)]
mod tests {
    use super::*;

    /// The adjust matrix keeps the stage luminance of each color and scales a pure chroma by
    /// the gain.
    #[test]
    fn adjust_keeps_the_luminance() {
        for (m, &(gain, turn)) in adjust_matrices().iter().zip(ADJUST.iter()) {
            for c in 0..3 {
                let y: i32 = (0..3).map(|r| DESATURATE[r] * m[r * 3 + c]).sum();
                assert!(
                    (y - DESATURATE[c] * 4096).abs() < 4096 * 3,
                    "luminance of column {c}"
                );
            }
            if turn == 0.0 {
                let gray: [f64; 3] = [1.0, 1.0, 1.0];
                let out: Vec<f64> = (0..3)
                    .map(|r| {
                        (0..3)
                            .map(|c| f64::from(m[r * 3 + c]) / 4096.0 * gray[c])
                            .sum()
                    })
                    .collect();
                assert!(
                    out.iter().all(|v| (v - 1.0).abs() < 0.01),
                    "gray stays gray at gain {gain}"
                );
            }
        }
    }

    /// Each color keeps its own hue and drops the hue of each other color.
    #[test]
    fn each_color_keeps_only_its_hue() {
        let tables: Vec<Vec<u8>> = selective_bytes()
            .iter()
            .map(|bytes| Selective::from_bytes(bytes).unwrap().table())
            .collect();
        // A saturated display color near the center of each range.
        let samples: [[f64; 3]; 6] = [
            [0.85, 0.15, 0.3],
            [0.8, 0.35, 0.1],
            [0.9, 0.85, 0.3],
            [0.15, 0.9, 0.3],
            [0.1, 0.35, 0.8],
            [0.5, 0.1, 0.9],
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
