//! Fn Highlight below 0 for an effect. The native step changes only the base curve, so it hardly
//! moves the shoulder of an effect's own curves: a print look stays flat above its paper white.
//! The runtime (runtime/processing.h: .Lsoft_curves) therefore also moves the effect curves
//! above mid gray: the mean of the three curves blends toward the base code itself, which is the
//! highlight tone of Standard at the same step, and each curve moves by the same amount, so the
//! tint of the effect (each curve's difference from the mean) stays. Level `n` (1..=4 for Fn
//! Highlight -1..-4) blends by `n / 4` times a smoothstep weight that is 0 at mid gray and 1 at
//! the last curve point.
//!
//! The steps are the integer steps of the runtime, so both give the same curves.

/// The curve point of mid gray: 118 x 64 in base codes (`native_tone::ToneTables::unit`).
pub const MID_POINT: i32 = 118;
/// `(i - MID_POINT) * SLOPE >> 10` is the place of point `i` between mid gray and the last
/// point, 4096 = the last point: 4096 * 1024 / (255 - MID_POINT), rounded.
pub const SLOPE: i32 = 30616;
/// The largest level, Fn Highlight -4.
pub const LEVELS: u32 = 4;

/// The weight (4096 = 1) of the blend at curve point `i` for level 4.
fn weight(i: i32) -> i32 {
    if i <= MID_POINT {
        return 0;
    }
    let x = (((i - MID_POINT) * SLOPE) >> 10).min(4096);
    (((x * x) >> 12) * (3 * 4096 - 2 * x)) >> 12
}

/// The softening level of the native Fn Highlight value `native` (0..=8, 4 is neutral).
pub fn level(native: u32) -> u32 {
    4u32.saturating_sub(native)
}

/// `curves` (red, green, blue, 14-bit codes at the base codes `64 i`) at softening `level`.
/// Each curve at point `i` moves by `w (64 i - mean)`, the mean of the three curves taken as
/// `(3 * 64 i - sum) * 21846 >> 16` (one third, rounded down); a code stays in 0..=16383.
pub fn soften(curves: &[[u16; 256]; 3], level: u32) -> [[u16; 256]; 3] {
    let level = level.min(LEVELS) as i32;
    let shift: [i32; 256] = std::array::from_fn(|i| {
        let sum: i32 = curves.iter().map(|curve| i32::from(curve[i])).sum();
        let third = ((192 * i as i32 - sum) * 21846) >> 16;
        (third * weight(i as i32) * level + 0x2000) >> 14
    });
    curves.map(|curve| {
        std::array::from_fn(|i| (i32::from(curve[i]) + shift[i]).clamp(0, 16383) as u16)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A print-like curve: Standard up to mid gray, then a shoulder at 14000.
    fn print() -> [u16; 256] {
        std::array::from_fn(|i| {
            let v = 64.0 * i as f64;
            (if v <= 7552.0 {
                v
            } else {
                7552.0 + 6448.0 * (1.0 - (-(v - 7552.0) / 2500.0).exp())
            })
            .round() as u16
        })
    }

    #[test]
    fn levels_blend_the_highlight_tone_and_keep_the_tint() {
        // A warm print: red 300 above the gray curve, blue 300 below it.
        let gray = print();
        let curves = [
            gray.map(|v| v + 300),
            gray,
            gray.map(|v| v.saturating_sub(300)),
        ];
        assert_eq!(soften(&curves, 0), curves);
        let full = soften(&curves, 4);
        let half = soften(&curves, 2);
        // Up to mid gray nothing changes; the gray curve reaches the base code at the top.
        assert_eq!(full[1][..=118], curves[1][..=118]);
        assert!((i32::from(full[1][255]) - 64 * 255).abs() <= 1);
        for i in 119..256 {
            let (own, base) = (i32::from(gray[i]), 64 * i as i32);
            let (h, f) = (i32::from(half[1][i]), i32::from(full[1][i]));
            assert!((own.min(base) - 1..=own.max(base) + 1).contains(&f), "{i}");
            assert!((own.min(f) - 1..=own.max(f) + 1).contains(&h), "{i}");
            if full[0][i] < 16383 {
                assert_eq!(full[0][i] - full[1][i], 300, "{i}");
                assert_eq!(full[1][i] - full[2][i], 300, "{i}");
            }
        }
        assert!(full.iter().all(|c| c.windows(2).all(|p| p[0] <= p[1])));
    }

    #[test]
    fn levels_follow_the_native_value() {
        assert_eq!([0, 3, 4, 5, 8].map(level), [4, 1, 0, 0, 0]);
    }
}
