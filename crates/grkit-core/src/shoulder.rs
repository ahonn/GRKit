//! The extended shoulder of a color negative look (definition field `highlights`).
//!
//! A print or a scan reaches its paper white about 1.5 to 2 EV above mid gray, so a fit of its
//! LUT stays flat there while the camera still records about 2 EV more. The compiler keeps the
//! fitted curves up to the `knee` point and lets their mean rise on from there to the code
//! `white` at the last point: `mean(knee) + (white - mean(knee)) F(u)` with
//! `F(u) = a u / (1 + (a - 1) u)`, `u` from 0 at the knee to 1 at the last point, and `a` set so
//! that the slope at the knee is that of the fitted mean. Each curve moves by the same amount, so
//! the tint of the look stays, and no point becomes darker. The colors below the knee stay those
//! of the fit.
//!
//! The steps are additions, multiplications, and divisions of f64, so each platform compiles
//! the same bytes.

use anyhow::{ensure, Context, Result};
use serde_json::{json, Value};

pub type Curves = [[u16; 256]; 3];

/// The parameters of the field `highlights`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shoulder {
    /// The last curve point of the fit, 2..=254. Point 203 is the base code of mid gray + 2 EV
    /// in the Standard base gamma of GR III 2.10.
    pub knee: usize,
    /// The code of the mean curve at the last point, up to 16383.
    pub white: u16,
}

impl Shoulder {
    pub fn from_json(value: &Value) -> Result<Self> {
        let object = value.as_object().context("Expected highlights")?;
        ensure!(
            object.len() == 2,
            "Expected highlights with only knee and white"
        );
        let knee = value["knee"]
            .as_u64()
            .context("Expected a highlights knee")?;
        let white = value["white"]
            .as_u64()
            .context("Expected a highlights white")?;
        ensure!(
            (2..=254).contains(&knee),
            "Expected a highlights knee of 2 to 254"
        );
        ensure!(
            (1..=16383).contains(&white),
            "Expected a highlights white of 1 to 16383"
        );
        Ok(Self {
            knee: knee as usize,
            white: white as u16,
        })
    }

    pub fn to_json(self) -> Value {
        json!({"knee": self.knee, "white": self.white})
    }

    /// `curves` with the extended shoulder.
    pub fn extend(self, curves: &Curves) -> Curves {
        let mean = |i: usize| curves.iter().map(|c| f64::from(c[i])).sum::<f64>() / 3.0;
        let k = self.knee;
        let (start, white) = (mean(k), f64::from(self.white));
        if start >= white {
            return *curves;
        }
        let slope = (start - mean(k - 2)) / 2.0;
        let a = (slope * (255 - k) as f64 / (white - start)).max(1e-3);
        let shift: [f64; 256] = std::array::from_fn(|i| {
            if i <= k {
                return 0.0;
            }
            let u = (i - k) as f64 / (255 - k) as f64;
            (start + (white - start) * a * u / (1.0 + (a - 1.0) * u) - mean(i)).max(0.0)
        });
        curves.map(|curve| {
            std::array::from_fn(|i| {
                (f64::from(curve[i]) + shift[i]).round().clamp(0.0, 16383.0) as u16
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A warm print that flattens at 14000: red 300 above the gray curve, blue 300 below it.
    fn print() -> Curves {
        let gray: [u16; 256] = std::array::from_fn(|i| {
            let v = 64.0 * i as f64;
            (if v <= 7552.0 {
                v
            } else {
                7552.0 + 6448.0 * (1.0 - (-(v - 7552.0) / 2500.0).exp())
            })
            .round() as u16
        });
        [
            gray.map(|v| v + 300),
            gray,
            gray.map(|v| v.saturating_sub(300)),
        ]
    }

    #[test]
    fn the_shoulder_rises_to_white_and_keeps_the_fit_and_tint() {
        let curves = print();
        let shoulder = Shoulder {
            knee: 203,
            white: 15728,
        };
        let out = shoulder.extend(&curves);
        for c in 0..3 {
            assert_eq!(out[c][..=203], curves[c][..=203]);
            assert!(out[c].iter().zip(&curves[c]).all(|(o, f)| o >= f));
            assert!(out[c].windows(2).all(|p| p[0] <= p[1]));
        }
        assert!((i32::from(out[1][255]) - 15728).abs() <= 1);
        let tint = |a: &[u16; 256], b: &[u16; 256]| {
            a[204..]
                .iter()
                .zip(&b[204..])
                .all(|(x, y)| i32::from(*x) - i32::from(*y) == 300)
        };
        assert!(tint(&out[0], &out[1]) && tint(&out[1], &out[2]));
        // A look already above the white keeps its curves.
        let bright = Shoulder {
            knee: 203,
            white: 9000,
        };
        assert_eq!(bright.extend(&curves), curves);
    }

    #[test]
    fn fields_are_checked() {
        let ok = json!({"knee": 203, "white": 15728});
        assert_eq!(Shoulder::from_json(&ok).unwrap().to_json(), ok);
        for bad in [
            json!({"knee": 1, "white": 15728}),
            json!({"knee": 203, "white": 16384}),
            json!({"knee": 203}),
            json!({"knee": 203, "white": 15728, "extra": 1}),
        ] {
            assert!(Shoulder::from_json(&bad).is_err(), "{bad}");
        }
    }
}
