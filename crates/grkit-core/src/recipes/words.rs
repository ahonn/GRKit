//! The words of a recipe as the camera holds them (`layout`).

use super::layout::*;
use super::{
    Exposure, Family, Grain, LaterSettings, Look, Metering, NativeLook, Nd, Recipe, WhiteBalance,
    SETTINGS,
};
use crate::abi::RECIPE_WORDS;
use crate::native;
use anyhow::{bail, ensure, Context, Result};

/// Each word stays below 2^29, as the state file keeps it.
pub const WORD_LIMIT: u32 = 1 << VALUE_BITS;

/// The bits of SETTINGS_WORD that hold the settings of this build: those
/// above are the settings of a later build.
const KNOWN_SETTINGS: u32 = {
    let last = SETTINGS.len() - 1;
    assert!(SETTING_PLACES[last].0 == SETTINGS_WORD);
    (1 << (SETTING_PLACES[last].1 + 1 + SETTINGS[last].bits)) - 1
};

/// The bits of the settings that this build knows: those of MODULE_WORD
/// below the exposure settings, then those of SETTINGS_WORD.
fn known_settings(w: &[u32; RECIPE_WORDS]) -> u64 {
    u64::from(w[MODULE_WORD] & ((1 << EV_SHIFT) - 1))
        | u64::from(w[SETTINGS_WORD] & KNOWN_SETTINGS) << EV_SHIFT
}

/// The base-9 digits of nine values, the first lowest.
fn digits(values: &[u8; 9], digit: impl Fn(u8) -> u32) -> u32 {
    values.iter().rev().fold(0, |sum, &v| sum * 9 + digit(v))
}

fn undigits(mut word: u32, value: impl Fn(u32) -> u8) -> [u8; 9] {
    let mut values = [0; 9];
    for slot in &mut values {
        *slot = value(word % 9);
        word /= 9;
    }
    values
}

/// A level as a digit: (stored - 4) mod 9, so that 0 is neutral.
fn level_digit(stored: u8) -> u32 {
    (u32::from(stored) + 5) % 9
}

fn level_of_digit(digit: u32) -> u8 {
    ((digit + 4) % 9) as u8
}

impl Exposure {
    fn bits(&self) -> u32 {
        let compensation = self
            .compensation
            .map_or(0, |thirds| (2 * i32::from(thirds) + EV_ZERO as i32) as u32);
        let iso = self.iso_limit.map_or(0, |iso| {
            native::ISO_STEPS
                .iter()
                .position(|&step| step == iso)
                .unwrap() as u32
                + 1
        });
        let metering = self.metering.map_or(0, |m| m as u32 + 1);
        let nd = self.nd.map_or(0, |nd| nd as u32 + 1);
        compensation << EV_SHIFT | iso << ISO_SHIFT | metering << METERING_SHIFT | nd << ND_SHIFT
    }

    pub(super) fn of_bits(word: u32) -> Result<Exposure> {
        let compensation = (word >> EV_SHIFT & EV_MASK) as i32;
        let iso = (word >> ISO_SHIFT & ISO_MASK) as usize;
        let metering = word >> METERING_SHIFT & METERING_MASK;
        let nd = word >> ND_SHIFT & ND_MASK;
        ensure!(
            compensation == 0 || (compensation - EV_ZERO as i32) % 2 == 0,
            "A library recipe has its compensation in thirds of a stop"
        );
        Ok(Exposure {
            compensation: (compensation != 0).then(|| ((compensation - EV_ZERO as i32) / 2) as i8),
            iso_limit: match iso {
                0 => None,
                n => Some(*native::ISO_STEPS.get(n - 1).context("Unknown ISO limit")?),
            },
            metering: match metering {
                0 => None,
                1 => Some(Metering::Multi),
                2 => Some(Metering::Center),
                3 => Some(Metering::Spot),
                4 => Some(Metering::Highlight),
                _ => bail!("Unknown metering {metering}"),
            },
            nd: match nd {
                0 => None,
                1 => Some(Nd::Auto),
                2 => Some(Nd::On),
                _ => Some(Nd::Off),
            },
        })
    }
}

impl Recipe {
    /// The words of the recipe, as the camera holds them.
    pub fn words(&self) -> Result<[u32; RECIPE_WORDS]> {
        self.check()?;
        ensure!(
            u32::from(self.number) <= NUMBER_MAX,
            "The number of a recipe is at most {NUMBER_MAX}"
        );
        let mut w = [
            USED | u32::from(self.number) << NUMBER_SHIFT | if self.hidden { HIDDEN } else { 0 },
            0,
            0,
            0,
            0,
            0,
        ];
        match &self.look {
            Look::Kept => w[0] |= LOOK_KEPT,
            Look::Off => w[0] |= LOOK_OFF,
            Look::Effect {
                code,
                adjustments,
                keep_color,
            } => {
                w[0] |= LOOK_EFFECT | u32::from(*code) << CODE_SHIFT;
                w[FN_WORD] = digits(adjustments, u32::from);
                // An effect holds no native type: the kept color takes the
                // bits of the native filter.
                w[NATIVE_WORD] = u32::from(*keep_color) << FILTER_SHIFT;
            }
            Look::Native(look) => {
                w[0] |= LOOK_OFF;
                w[FN_WORD] = digits(&look.levels, level_digit);
                w[NATIVE_WORD] = (look.image_type as u32 + 1) << TYPE_SHIFT
                    | u32::from(look.tone) << TONE_SHIFT
                    | u32::from(look.intensity) << INTENSITY_SHIFT
                    | u32::from(look.filter) << FILTER_SHIFT;
                w[EXTRA_WORD] = u32::from(look.grain_strength) << NATIVE_GRAIN_SHIFT
                    | u32::from(look.grain_size) << NATIVE_GRAIN_SIZE_SHIFT
                    | u32::from(look.solarization) << SOLARIZATION_SHIFT;
            }
        }
        if let Some(grain) = self.grain {
            w[0] |= GRAIN_HELD
                | u32::from(grain.level) << GRAIN_LEVEL_SHIFT
                | u32::from(grain.size) << GRAIN_SIZE_SHIFT;
        }
        if let Some(balance) = self.white_balance {
            w[NATIVE_WORD] |= (balance.mode as u32 + 1) << MODE_SHIFT
                | u32::from(balance.shift_ba) << BA_SHIFT
                | u32::from(balance.shift_gm) << GM_SHIFT;
            w[EXTRA_WORD] |= (balance.kelvin - native::TEMPERATURE_MIN) / native::TEMPERATURE_STEP;
        }
        for (index, value) in self.corrections.iter().enumerate() {
            if let Some(value) = value {
                w[EXTRA_WORD] |=
                    (u32::from(*value) + 1) << (CORRECTION_SHIFT + CORRECTION_BITS * index as u32);
            }
        }
        w[MODULE_WORD] |= self.exposure.bits() | if self.enabled { 0 } else { OFF };
        for ((word, shift), value) in SETTING_PLACES.into_iter().zip(self.setting_values()) {
            if let Some(value) = value {
                w[word] |= (1 | u32::from(value) << 1) << shift;
            }
        }
        if let Some(later) = self.later_settings {
            // A recipe that an earlier build kept can hold here a setting
            // that this build knows. `with` then has no bits of it, so the
            // words take it only while the recipe itself holds none.
            ensure!(
                later.bits < WORD_LIMIT,
                "The later settings of {} do not fit the words",
                self.name
            );
            if later.with == known_settings(&w) {
                w[SETTINGS_WORD] |= later.bits;
            }
        }
        debug_assert!(w.iter().all(|&word| word < WORD_LIMIT));
        Ok(w)
    }

    /// The recipe of the words of a record.
    pub fn from_words(name: String, family: Family, w: [u32; RECIPE_WORDS]) -> Result<Recipe> {
        ensure!(
            w[0] & USED != 0 && w.iter().all(|&word| word < WORD_LIMIT),
            "Not the words of a recipe"
        );
        let image_type = w[NATIVE_WORD] >> TYPE_SHIFT & TYPE_MASK;
        let look = match w[0] & LOOK_MASK {
            LOOK_EFFECT => Look::Effect {
                code: (w[0] >> CODE_SHIFT & CODE_MASK) as u16,
                adjustments: undigits(w[FN_WORD], |digit| digit as u8),
                keep_color: (w[NATIVE_WORD] >> FILTER_SHIFT & FILTER_MASK) as u8,
            },
            LOOK_OFF if image_type != 0 => Look::Native(NativeLook {
                image_type: image_type as usize - 1,
                levels: undigits(w[FN_WORD], level_of_digit),
                tone: (w[NATIVE_WORD] >> TONE_SHIFT & TONE_MASK) as u8,
                intensity: (w[NATIVE_WORD] >> INTENSITY_SHIFT & INTENSITY_MASK) as u8,
                filter: (w[NATIVE_WORD] >> FILTER_SHIFT & FILTER_MASK) as u8,
                grain_strength: (w[EXTRA_WORD] >> NATIVE_GRAIN_SHIFT & NATIVE_GRAIN_MASK) as u8,
                grain_size: (w[EXTRA_WORD] >> NATIVE_GRAIN_SIZE_SHIFT & NATIVE_GRAIN_SIZE_MASK)
                    as u8,
                solarization: (w[EXTRA_WORD] >> SOLARIZATION_SHIFT & SOLARIZATION_MASK) as u8,
            }),
            LOOK_OFF => Look::Off,
            LOOK_KEPT => Look::Kept,
            other => bail!("Unknown look {other}"),
        };
        let mode = w[NATIVE_WORD] >> MODE_SHIFT & MODE_MASK;
        let mut recipe = Recipe {
            name,
            family,
            look,
            grain: (w[0] & GRAIN_HELD != 0).then(|| Grain {
                level: (w[0] >> GRAIN_LEVEL_SHIFT & GRAIN_LEVEL_MASK) as u8,
                size: (w[0] >> GRAIN_SIZE_SHIFT & GRAIN_SIZE_MASK) as u8,
            }),
            white_balance: (mode != 0).then(|| WhiteBalance {
                mode: mode as usize - 1,
                shift_ba: (w[NATIVE_WORD] >> BA_SHIFT & SHIFT_MASK) as u8,
                shift_gm: (w[NATIVE_WORD] >> GM_SHIFT & SHIFT_MASK) as u8,
                kelvin: native::TEMPERATURE_MIN
                    + (w[EXTRA_WORD] & TEMPERATURE_MASK) * native::TEMPERATURE_STEP,
            }),
            corrections: std::array::from_fn(|index| {
                let value = w[EXTRA_WORD] >> (CORRECTION_SHIFT + CORRECTION_BITS * index as u32)
                    & CORRECTION_MASK;
                (value != 0).then(|| value as u8 - 1)
            }),
            glow: None,
            grain_style: None,
            grain_tone: None,
            dust: None,
            border: None,
            exposure: Exposure::of_bits(w[MODULE_WORD])?,
            enabled: w[MODULE_WORD] & OFF == 0,
            hidden: w[0] & HIDDEN != 0,
            number: (w[0] >> NUMBER_SHIFT & NUMBER_MAX) as u8,
            // The words hold no ID: the recipe file keeps it apart.
            id: 0,
            later_settings: (w[SETTINGS_WORD] & !KNOWN_SETTINGS != 0).then(|| LaterSettings {
                bits: w[SETTINGS_WORD] & !KNOWN_SETTINGS,
                with: known_settings(&w),
            }),
        };
        recipe.set_setting_values(setting_values(&w))?;
        recipe.check()?;
        ensure!(
            recipe.words()? == w,
            "The words of {} hold bits that no field has",
            recipe.name
        );
        Ok(recipe)
    }
}

/// The value of each of `SETTINGS` in the words, `None` for each that the
/// words do not hold.
pub(super) fn setting_values(w: &[u32; RECIPE_WORDS]) -> [Option<u8>; SETTINGS.len()] {
    std::array::from_fn(|index| {
        let (word, shift) = SETTING_PLACES[index];
        let bits = w[word] >> shift;
        (bits & 1 != 0).then_some((bits >> 1 & SETTING_MASKS[index]) as u8)
    })
}
