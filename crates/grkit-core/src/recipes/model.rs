//! The portable model of a recipe and the checks of its values against the
//! camera tables of its family.

use super::layout::CODE_MASK;
use crate::native::{self, Family as NativeFamily};
use anyhow::{bail, ensure, Context, Result};
use serde::{Deserialize, Serialize};

/// The most recipes of a library and of a camera (`abi::RECIPE_SLOTS`).
pub const LIBRARY_MAX: usize = crate::abi::RECIPE_SLOTS;
/// The most recipes that are on (`abi::RECIPE_ON_MAX`): the camera lists only
/// them, and keeps the others for the site.
pub const ON_MAX: usize = crate::abi::RECIPE_ON_MAX;
/// The most UTF-16 units of a name.
pub const NAME_UNITS: usize = 16;

/// The GRKit Grain levels: Off to Extra Strong, and the sizes: Auto, then
/// small to large (`CORE.GRAIN`, `CORE.GRAIN_SIZE`).
pub const GRAIN_LEVELS: u8 = 5;
pub const GRAIN_SIZES: u8 = 4;
/// The largest exposure compensation, in thirds of a stop.
pub const EXPOSURE_THIRDS_MAX: i8 = native::EXPOSURE_THIRDS_MAX as i8;

/// The camera line of a recipe. A recipe applies only on its own line.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Family {
    /// GR III and GR IIIx.
    Gr3,
    /// GR IV and GR IV HDF.
    Gr4,
    /// GR IV Monochrome.
    Gr4Monochrome,
}

impl Family {
    /// The family of a camera model of the camera's own HTTP API
    /// (`camera::of_api_model`).
    pub fn of_api_model(model: &str) -> Option<Family> {
        if model.contains("Monochrome") {
            return Some(Family::Gr4Monochrome);
        }
        match crate::camera::of_api_model(model)?.id {
            "gr3" | "gr3x" => Some(Family::Gr3),
            "gr4" => Some(Family::Gr4),
            _ => None,
        }
    }

    /// The value of the family byte of a record.
    pub fn code(self) -> u8 {
        match self {
            Family::Gr3 => 1,
            Family::Gr4 => 2,
            Family::Gr4Monochrome => 3,
        }
    }

    pub(super) fn from_code(code: u8) -> Result<Family> {
        Ok(match code {
            1 => Family::Gr3,
            2 => Family::Gr4,
            3 => Family::Gr4Monochrome,
            _ => bail!("Unknown recipe family {code}"),
        })
    }

    /// The family of the native names and labels.
    pub fn native(self) -> NativeFamily {
        match self {
            Family::Gr3 => NativeFamily::Gr3,
            Family::Gr4 | Family::Gr4Monochrome => NativeFamily::Gr4,
        }
    }

    pub fn monochrome(self) -> bool {
        self == Family::Gr4Monochrome
    }
}

/// The look of a recipe. A recipe holds a whole look (`runtime/recipes.h`):
/// an effect or a native type. Only a save on the camera that could not read
/// the native type holds `Kept` or `Off`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum Look {
    /// The look stays as it is: a save without Film Look.
    Kept,
    /// Film Look Off, and the native type stays as it is.
    Off,
    /// A GRKit effect, by the low 15 bits of its record code, with its Fn
    /// adjustments as the record stores them (`abi::RECORD_PARAMETERS`): each
    /// 0 to 8, the offset from the Fn default of the effect mod 9, so 0
    /// keeps the default. A monochrome effect also has its kept color
    /// (`keep_color::COLORS`, 0 Off), which a color effect keeps at 0.
    #[serde(rename_all = "camelCase")]
    Effect {
        code: u16,
        adjustments: [u8; 9],
        #[serde(default)]
        keep_color: u8,
    },
    /// Film Look Off and a native Image Control type.
    Native(NativeLook),
}

/// A native Image Control type and its parameters, as stored values of the
/// camera (`grkit_core::native`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeLook {
    /// The portable index of the type (`native::TYPES`).
    pub image_type: usize,
    /// The stored value of each level (`native::LEVELS`) in portable order,
    /// 4 for a level that the type does not have.
    pub levels: [u8; 9],
    /// The stored value of the one tone parameter of the type, else 0.
    pub tone: u8,
    /// The stored HDR intensity, else 0.
    pub intensity: u8,
    /// The stored filter of a B&W type, else 0.
    pub filter: u8,
    /// The native grain: strength 0 (Off) to 3 (High), size 0 (Small) to 2
    /// (Large). GR III has one size, 0.
    pub grain_strength: u8,
    pub grain_size: u8,
    /// The stored Solarized Effect type, else 0.
    pub solarization: u8,
}

/// The GRKit Grain of a recipe.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Grain {
    /// 0 Off to 4 Extra Strong.
    pub level: u8,
    /// 0 Auto, then 1 to 3 small to large.
    pub size: u8,
}

/// A setting of a module that a recipe holds: a setting of the module, or a
/// capability that the module uses. The camera holds it only while the
/// module is loaded (`runtime/recipes.h`).
#[derive(Clone, Copy, Debug)]
pub struct Setting {
    /// The module, whose message says that the recipe needs it.
    pub module: &'static str,
    /// The key of a module setting, which the camera finds in the settings
    /// table by its state file ID, or `CORE.<KEY>` of a capability.
    pub key: &'static str,
    /// The number of values of the setting.
    pub values: u8,
    /// The bits of the value in the words, after the bit that holds it.
    pub bits: u32,
    /// Color-only (`color_only` in the manifest of its module): GR IV
    /// Monochrome does not hold it.
    pub color_only: bool,
    /// Part of the whole look: a save holds it at 0 (Off) while its module
    /// is not loaded, unless it is color-only, and it decides a match.
    /// Otherwise it is like the exposure settings: a preset can leave it
    /// out, and it does not decide a match.
    pub look: bool,
    /// A save holds it only while the setting before it is not 0, as the
    /// color of a border that is on.
    pub with_previous: bool,
    /// It holds the values of an earlier setting past the bits of that one,
    /// and is no setting of its own (`More`).
    pub more_of: Option<More>,
    /// It holds which of the values of an earlier setting from one value on
    /// the camera has, and is no setting of its own (`Refine`).
    pub refines: Option<Refine>,
    /// It is a later addition to an earlier setting, and a recipe without it
    /// has its default (`Belongs`).
    pub belongs: Option<Belongs>,
    /// It came later than an effect of its module, and a recipe that holds the
    /// effect, also Off, without it has 0 (Off): apply sets that, and a match
    /// needs it. A save leaves the setting out at 0, so that the words stay as
    /// before the setting.
    pub comes_with: Option<Owner>,
}

/// The effect that a later setting comes with (`Setting::comes_with`).
#[derive(Clone, Copy, Debug)]
pub enum Owner {
    /// Grain, which a recipe holds outside `SETTINGS`.
    Grain,
    /// The setting with this index.
    Setting(usize),
}

/// A setting that came later than setting `to`, which it changes while that
/// one is not 0. A recipe with `to` but without this setting has `default`,
/// the look from before the setting: apply sets it, and a match needs it. A
/// save leaves the setting out at `default` and while `to` is 0, so that the
/// words stay as before the setting.
#[derive(Clone, Copy, Debug)]
pub struct Belongs {
    pub to: usize,
    pub default: u8,
}

/// The values of setting `of` from `first` on, which the bits of `of` hold
/// as `first`: a later setting holds which of them. Camera value `first + v`
/// is `first` in the bits of `of` and v in the later setting, so a build
/// without the later values applies `first`, and a recipe with `first` but
/// without the later setting is `first`.
#[derive(Clone, Copy, Debug)]
pub struct Refine {
    pub of: usize,
    pub first: u8,
}

/// The values of setting `of` past its bits: a later setting holds them.
/// Its value v is value `values + v` of `of`, whose bits then hold
/// `fallback`, which a build without the later setting applies. So a value
/// added to a full setting reads as a near one on an earlier build.
#[derive(Clone, Copy, Debug)]
pub struct More {
    pub of: usize,
    pub fallback: u8,
}

impl Setting {
    /// The full setting name: `MODULE.KEY`, or the key of a capability.
    pub fn name(&self) -> String {
        if self.key.starts_with("CORE.") {
            self.key.to_owned()
        } else {
            format!("{}.{}", self.module, self.key)
        }
    }
}

/// The settings of modules that a recipe holds, in the order of their bits
/// (`layout::SETTING_PLACES`): Glow (`modules/glow`), Border
/// (`modules/border`), the style of Grain (`modules/grain`), Extra Weak of
/// Bloom and of Halation, the tone of Grain, Scarlet of the Halation color,
/// the size of Halation, the dust of Grain, and the softness of Glow. A new
/// setting comes last, so the bits of the others stay
/// (`layout::SETTING_PLACES`).
pub const SETTINGS: [Setting; 13] = [
    Setting {
        module: "GLOW",
        key: "BLOOM",
        values: 4,
        bits: 2,
        color_only: false,
        look: true,
        with_previous: false,
        more_of: None,
        refines: None,
        belongs: None,
        comes_with: None,
    },
    Setting {
        module: "GLOW",
        key: "HALATION",
        values: 4,
        bits: 2,
        color_only: false,
        look: true,
        with_previous: false,
        more_of: None,
        refines: None,
        belongs: None,
        comes_with: None,
    },
    Setting {
        module: "GLOW",
        key: "HALATION_COLOR",
        values: 4,
        bits: 2,
        color_only: true,
        look: true,
        with_previous: false,
        more_of: None,
        refines: None,
        belongs: None,
        comes_with: None,
    },
    // Three bits leave room for more styles.
    Setting {
        module: "BORDER",
        key: "CORE.BORDER",
        values: 4,
        bits: 3,
        color_only: false,
        look: false,
        with_previous: false,
        more_of: None,
        refines: None,
        belongs: None,
        comes_with: None,
    },
    Setting {
        module: "BORDER",
        key: "CORE.BORDER_COLOR",
        values: 2,
        bits: 1,
        color_only: false,
        look: false,
        with_previous: true,
        more_of: None,
        refines: None,
        belongs: None,
        comes_with: None,
    },
    // 0 System, the grain of the camera; 1 a film style, Print, or Slide
    // with the tone of the setting that refines it. A recipe from
    // before the style holds 0, as a save without the module does.
    Setting {
        module: "GRAIN",
        key: "STYLE",
        values: 2,
        bits: 1,
        color_only: false,
        look: true,
        with_previous: false,
        more_of: None,
        refines: None,
        belongs: None,
        comes_with: None,
    },
    // Extra Weak, value 4 of Bloom and of Halation: Bloom or Halation holds
    // Weak, which an earlier build applies, and this bit makes it Extra Weak.
    Setting {
        module: "GLOW",
        key: "BLOOM",
        values: 1,
        bits: 0,
        color_only: false,
        look: false,
        with_previous: false,
        more_of: Some(More { of: 0, fallback: 1 }),
        refines: None,
        belongs: None,
        comes_with: None,
    },
    Setting {
        module: "GLOW",
        key: "HALATION",
        values: 1,
        bits: 0,
        color_only: false,
        look: false,
        with_previous: false,
        more_of: Some(More { of: 1, fallback: 1 }),
        refines: None,
        belongs: None,
        comes_with: None,
    },
    // The tone of the film styles of Grain: 0 Print, 1 Slide. The camera
    // has them as styles 1 Print and 2 Slide; the style holds 1
    // for both, which an earlier build applies, and this setting tells them
    // apart (`Refine`). A recipe of style 1 without it is Print.
    Setting {
        module: "GRAIN",
        key: "STYLE",
        values: 2,
        bits: 1,
        color_only: false,
        look: false,
        with_previous: false,
        more_of: None,
        refines: Some(Refine { of: 5, first: 1 }),
        belongs: None,
        comes_with: None,
    },
    // Scarlet, value 4 of the Halation color: the color holds Orange, which
    // an earlier build applies, and this setting makes it Scarlet. Its bit
    // leaves room for one more color.
    Setting {
        module: "GLOW",
        key: "HALATION_COLOR",
        values: 1,
        bits: 1,
        color_only: true,
        look: false,
        with_previous: false,
        more_of: Some(More { of: 2, fallback: 1 }),
        refines: None,
        belongs: None,
        comes_with: None,
    },
    // The size of Halation, 0 Small, 1 Medium, 2 Large: a recipe from before
    // it has Medium, the only size then. Two bits leave room for one more.
    Setting {
        module: "GLOW",
        key: "HALATION_SIZE",
        values: 3,
        bits: 2,
        color_only: false,
        look: true,
        with_previous: false,
        more_of: None,
        refines: None,
        belongs: Some(Belongs { to: 1, default: 1 }),
        comes_with: None,
    },
    // The dust and scratches of Grain, 0 Off to 3 Heavy: a recipe from before
    // them has none.
    Setting {
        module: "GRAIN",
        key: "DUST",
        values: 4,
        bits: 2,
        color_only: false,
        look: true,
        with_previous: false,
        more_of: None,
        refines: None,
        belongs: None,
        comes_with: Some(Owner::Grain),
    },
    // The softness of Glow, 0 Off to 3 Strong: a recipe from before it has
    // none, also with Bloom and Halation Off.
    Setting {
        module: "GLOW",
        key: "SOFTNESS",
        values: 4,
        bits: 2,
        color_only: false,
        look: true,
        with_previous: false,
        more_of: None,
        refines: None,
        belongs: None,
        comes_with: Some(Owner::Setting(0)),
    },
];

/// The setting that holds the values of setting `index` past its bits.
pub const fn more_values(index: usize) -> Option<usize> {
    let mut i = 0;
    while i < SETTINGS.len() {
        if let Some(more) = SETTINGS[i].more_of {
            if more.of == index {
                return Some(i);
            }
        }
        i += 1;
    }
    None
}

/// The setting that tells apart the values of setting `index` from its
/// `Refine::first` on.
pub const fn refined_by(index: usize) -> Option<usize> {
    let mut i = 0;
    while i < SETTINGS.len() {
        if let Some(refine) = SETTINGS[i].refines {
            if refine.of == index {
                return Some(i);
            }
        }
        i += 1;
    }
    None
}

/// The number of values of setting `index` on the camera, with those that a
/// later setting holds or tells apart for it.
pub const fn all_values(index: usize) -> u32 {
    let own = match more_values(index) {
        Some(more) => SETTINGS[index].values as u32 + SETTINGS[more].values as u32,
        None => SETTINGS[index].values as u32,
    };
    match refined_by(index) {
        Some(refine) => own + SETTINGS[refine].values as u32 - 1,
        None => own,
    }
}

/// The modules of `SETTINGS`, in the order of their first setting. A recipe
/// that needs a module that is not loaded names it by its position here
/// (`runtime/recipes.h`, `runtime/install_recipes.h`).
pub fn setting_modules() -> Vec<&'static str> {
    let mut modules: Vec<&str> = Vec::new();
    for setting in &SETTINGS {
        if !modules.contains(&setting.module) {
            modules.push(setting.module);
        }
    }
    modules
}

/// The Glow of a recipe: Bloom and Halation, each 0 Off, 1 Weak, 2 Medium,
/// 3 Strong, or 4 Extra Weak, and the color of Halation, 0 Red, 1 Orange,
/// 2 Gold, 3 White, 4 Scarlet. A recipe without a color keeps the color of
/// the camera. GR IV Monochrome has no color. The size of Halation is 0
/// Small, 1 Medium, 2 Large, or `None`, which is Medium. Softness is 0 Off, 1
/// Weak, 2 Medium, 3 Strong, or `None`, which is Off. The JSON of a recipe
/// without one of these two has no key, as before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Glow {
    pub bloom: u8,
    pub halation: u8,
    #[serde(default)]
    pub halation_color: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub halation_size: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub softness: Option<u8>,
}

/// The border of a recipe (`CORE.BORDER`, `CORE.BORDER_COLOR`): the style,
/// 0 Off, 1 Thin, 2 Wide, 3 Instant, and the color of a style other than
/// Off, 0 white, 1 black. A recipe without a color keeps the color of the
/// camera. A recipe without a border keeps the border of the camera.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Border {
    pub style: u8,
    #[serde(default)]
    pub color: Option<u8>,
}

impl Recipe {
    /// The value of each of `SETTINGS`, `None` for each that is not held. A
    /// value past the bits of its setting is the fallback there, and the
    /// rest in the setting that holds more values (`More`).
    pub(super) fn setting_values(&self) -> [Option<u8>; SETTINGS.len()] {
        let glow = self.glow.map_or([None; 3], |glow| {
            [Some(glow.bloom), Some(glow.halation), glow.halation_color]
        });
        let border = self
            .border
            .map_or([None; 2], |border| [Some(border.style), border.color]);
        let mut values = [
            glow[0],
            glow[1],
            glow[2],
            border[0],
            border[1],
            self.grain_style,
            None,
            None,
            self.grain_tone,
            None,
            self.glow.and_then(|glow| glow.halation_size),
            self.dust,
            self.glow.and_then(|glow| glow.softness),
        ];
        for (index, setting) in SETTINGS.iter().enumerate() {
            let Some(more) = setting.more_of else {
                continue;
            };
            let first = SETTINGS[more.of].values;
            if let Some(value) = values[more.of].filter(|&value| value >= first) {
                values[more.of] = Some(more.fallback);
                values[index] = Some(value - first);
            }
        }
        values
    }

    /// Set Glow, Border, and the Grain style, tone, and dust from the value of each
    /// of `SETTINGS`. Bloom and Halation are held together, and the Halation
    /// color and size and the softness only with them; a border color only with
    /// a style.
    pub(super) fn set_setting_values(
        &mut self,
        mut values: [Option<u8>; SETTINGS.len()],
    ) -> Result<()> {
        for (index, setting) in SETTINGS.iter().enumerate() {
            let (Some(more), Some(value)) = (setting.more_of, values[index]) else {
                continue;
            };
            ensure!(
                values[more.of] == Some(more.fallback),
                "A recipe holds more values of {} only with {}",
                SETTINGS[more.of].name(),
                more.fallback
            );
            values[more.of] = Some(SETTINGS[more.of].values + value);
        }
        self.glow = match [values[0], values[1], values[2]] {
            [None, None, None] if values[10].is_none() && values[12].is_none() => None,
            [Some(bloom), Some(halation), halation_color] => Some(Glow {
                bloom,
                halation,
                halation_color,
                halation_size: values[10],
                softness: values[12],
            }),
            _ => bail!("A recipe holds Bloom and Halation together"),
        };
        self.border = match [values[3], values[4]] {
            [None, None] => None,
            [Some(style), color] => Some(Border { style, color }),
            _ => bail!("A recipe holds a border color only with a border"),
        };
        self.grain_style = values[5];
        self.grain_tone = values[8];
        self.dust = values[11];
        Ok(())
    }
}

/// The white balance of a recipe.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WhiteBalance {
    /// The portable index of the mode (`native::WHITE_BALANCE`).
    pub mode: usize,
    /// The A-B and G-M shifts: stored values 0 to 28, 14 is no shift.
    pub shift_ba: u8,
    pub shift_gm: u8,
    /// The color temperature of ColorTemp1, in kelvin.
    pub kelvin: u32,
}

/// The metering of a recipe, in the order of the stored values.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Metering {
    Multi,
    Center,
    Spot,
    Highlight,
}

/// The ND filter of a recipe, in the order of the stored values.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Nd {
    Auto,
    On,
    Off,
}

/// The exposure settings of a recipe, which apply sets: each `None` keeps the
/// camera setting. The camera rounds the compensation to its exposure step,
/// and the ISO limit to its ISO step and up to its lower limit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Exposure {
    /// Exposure compensation in thirds of a stop.
    pub compensation: Option<i8>,
    /// The upper limit of Auto ISO: a value of `native::ISO_STEPS`.
    pub iso_limit: Option<u32>,
    pub metering: Option<Metering>,
    pub nd: Option<Nd>,
}

/// A recipe of the library.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Recipe {
    pub name: String,
    pub family: Family,
    pub look: Look,
    pub grain: Option<Grain>,
    /// The style of Grain (`GRAIN.STYLE`) in the bits of a recipe: 0 System,
    /// 1 a film style, which `grain_tone` tells apart. The JSON of a recipe
    /// without it has no key, as before the style.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grain_style: Option<u8>,
    /// The tone of the film styles of Grain: 0 Print, 1 Slide, as the
    /// camera's styles 1 and 2 name them, or `None`, which is Print. The JSON
    /// of a recipe without it has no key, as before the tone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grain_tone: Option<u8>,
    /// The dust and scratches of Grain (`GRAIN.DUST`): 0 Off, 1 Light, 2
    /// Medium, 3 Heavy, or `None`, which is Off in a recipe with Grain. The
    /// JSON of a recipe without it has no key, as before the dust.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dust: Option<u8>,
    #[serde(default)]
    pub glow: Option<Glow>,
    #[serde(default)]
    pub border: Option<Border>,
    pub white_balance: Option<WhiteBalance>,
    /// The stored value of each correction setting
    /// (`native::CORRECTIONS`), or `None` for Unset.
    pub corrections: [Option<u8>; 4],
    #[serde(default)]
    pub exposure: Exposure,
    /// The recipe is on: the camera lists it in MENU, and ADJ shows it
    /// unless it is hidden. A recipe that is off stays on the card for the
    /// site. At most `ON_MAX` recipes are on.
    #[serde(default = "on")]
    pub enabled: bool,
    /// The recipe stays out of the rows of ADJ (the Options of the module).
    #[serde(default)]
    pub hidden: bool,
    /// The number after the automatic name of a recipe without a name: 0
    /// for none, 2 for the second recipe of a look, at most 15.
    #[serde(default)]
    pub number: u8,
    /// The ID of the recipe, 1 to `runtime::RECIPE_ID_MAX`, or 0 for none: a
    /// generated number that stays with the recipe, so a reference to it
    /// stays valid when the recipes move and when the site moves the recipe
    /// to another card. The site generates it when the recipe joins its
    /// library, and the camera and INSTALL when they create a recipe. A
    /// package library holds no IDs.
    #[serde(default)]
    pub id: u32,
    /// The settings of a later build that this build does not know, or
    /// `None`. The JSON of a recipe without them has no key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub later_settings: Option<LaterSettings>,
}

/// The bits of SETTINGS_WORD past the settings of this build, which a later
/// build holds. The words of the recipe keep them, so that the later build
/// reads its settings again, while the settings that this build knows stay
/// as they were (`with`). After a change of those, the later settings could
/// change their meaning (`More`), so the words drop them, and the later
/// build reads what this build reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LaterSettings {
    /// The bits, at their place in SETTINGS_WORD.
    pub bits: u32,
    /// The bits of the settings that this build knows, when it read them.
    pub with: u64,
}

fn on() -> bool {
    true
}

impl Exposure {
    fn check(&self, family: Family) -> Result<()> {
        if let Some(thirds) = self.compensation {
            ensure!(
                thirds.abs() <= EXPOSURE_THIRDS_MAX,
                "Exposure compensation {thirds}/3 is out of range"
            );
        }
        if let Some(iso) = self.iso_limit {
            ensure!(
                native::ISO_STEPS.contains(&iso) && iso <= family.native().iso_max(),
                "The camera has no ISO limit {iso}"
            );
        }
        Ok(())
    }
}

impl Recipe {
    /// Check each value against the camera tables of the family. The camera
    /// checks the same values and shows a recipe that fails as unavailable.
    pub fn check(&self) -> Result<()> {
        check_name(&self.name)?;
        ensure!(
            self.id <= crate::runtime::RECIPE_ID_MAX,
            "Recipe ID {} is out of range",
            self.id
        );
        let family = self.family.native();
        match &self.look {
            Look::Effect {
                code,
                adjustments,
                keep_color,
            } => {
                ensure!(
                    *code != 0 && u32::from(*code) <= CODE_MASK,
                    "Effect code {code} is out of range"
                );
                ensure!(
                    adjustments.iter().all(|&v| v <= 8),
                    "An Fn adjustment is out of range"
                );
                ensure!(
                    usize::from(*keep_color) < crate::keep_color::COLORS.len(),
                    "The kept color {keep_color} is out of range"
                );
            }
            Look::Native(look) => check_native(self.family, look)?,
            Look::Kept | Look::Off => {}
        }
        if let Some(grain) = self.grain {
            ensure!(
                grain.level < GRAIN_LEVELS && grain.size < GRAIN_SIZES,
                "Grain is out of range"
            );
        }
        let values = self.setting_values();
        for (index, (setting, value)) in SETTINGS.iter().zip(values).enumerate() {
            let Some(value) = value else { continue };
            ensure!(value < setting.values, "{} is out of range", setting.name());
            ensure!(
                !setting.color_only || !self.family.monochrome(),
                "GR IV Monochrome has no {}",
                setting.name()
            );
            ensure!(
                !setting.with_previous || values[index - 1].is_some_and(|value| value != 0),
                "A recipe holds {} only while {} is on",
                setting.name(),
                SETTINGS[index - 1].name()
            );
        }
        if let Some(balance) = self.white_balance {
            ensure!(
                !self.family.monochrome(),
                "GR IV Monochrome has no white balance"
            );
            let mode = native::WHITE_BALANCE
                .get(balance.mode)
                .context("Unknown white balance mode")?;
            ensure!(
                mode.labels[family as usize].is_some(),
                "The camera has no white balance mode {}",
                balance.mode
            );
            let shifts = native::SHIFT_BA.labels.len() as u8;
            ensure!(
                balance.shift_ba < shifts && balance.shift_gm < shifts,
                "A white balance shift is out of range"
            );
            ensure!(
                (native::TEMPERATURE_MIN..=native::TEMPERATURE_MAX).contains(&balance.kelvin)
                    && (balance.kelvin - native::TEMPERATURE_MIN)
                        .is_multiple_of(native::TEMPERATURE_STEP),
                "Color temperature {} K is out of range",
                balance.kelvin
            );
        }
        for (index, value) in self.corrections.iter().enumerate() {
            if let Some(value) = value {
                let labels = &native::CORRECTIONS[index].labels;
                ensure!(
                    labels
                        .values()
                        .any(|(_, stored)| stored == u32::from(*value)),
                    "{} has no value {value}",
                    native::CORRECTIONS[index].name
                );
            }
        }
        self.exposure.check(self.family)
    }
}

/// A name of at most `NAME_UNITS` printable ASCII characters, or none for
/// the automatic name. The camera draws a name with the font of its menu
/// language, and only ASCII is in each one: the English font has no other
/// characters.
pub fn check_name(name: &str) -> Result<()> {
    ensure!(
        name.len() <= NAME_UNITS,
        "A recipe name has at most {NAME_UNITS} characters"
    );
    ensure!(
        name.bytes().all(|byte| (b' '..=b'~').contains(&byte)),
        "A recipe name has only the letters, digits, and symbols of ASCII"
    );
    Ok(())
}

fn check_native(family: Family, look: &NativeLook) -> Result<()> {
    let native_family = family.native();
    let image_type = native::TYPES
        .get(look.image_type)
        .context("Unknown Image Control type")?;
    ensure!(
        image_type.monochrome == family.monochrome(),
        "{} is not a type of this camera",
        image_type.label
    );
    let (_, keys) = image_type.families[native_family as usize]
        .with_context(|| format!("{} is not a type of this camera", image_type.label))?;
    let has = |key: &str| keys.contains(&key);
    let fits = |key: &str, value: u8| -> bool {
        let parameter = native::parameter(key);
        native::type_parameter_labels(native_family, look.image_type, parameter).is_some_and(
            |labels| {
                labels
                    .values()
                    .any(|(_, stored)| stored == u32::from(value))
            },
        )
    };
    for (index, &value) in look.levels.iter().enumerate() {
        let key = native::PARAMETERS[index].key;
        if has(key) {
            ensure!(fits(key, value), "{key} has no value {value}");
        } else {
            ensure!(value == 4, "{} has no {key}", image_type.label);
        }
    }
    let tone = keys
        .iter()
        .find(|key| key.starts_with("ColorTone"))
        .copied();
    match tone {
        Some(key) => ensure!(fits(key, look.tone), "{key} has no value {}", look.tone),
        None => ensure!(look.tone == 0, "{} has no tone", image_type.label),
    }
    let optional = |key: &str, value: u8| -> Result<()> {
        if has(key) {
            ensure!(fits(key, value), "{key} has no value {value}");
        } else {
            ensure!(value == 0, "{} has no {key}", image_type.label);
        }
        Ok(())
    };
    optional("HdrIntense", look.intensity)?;
    optional("FilterEffectCustom", look.filter)?;
    optional("SolarizationType", look.solarization)?;
    // The native grain in portable values (runtime/native_look.h).
    if look.grain_strength == 0 {
        ensure!(look.grain_size == 0, "Grain Off has no size");
    } else {
        ensure!(
            has("Particle") && look.grain_strength <= 3,
            "{} has no native grain {}",
            image_type.label,
            look.grain_strength
        );
        if has("ParticleSize") {
            ensure!(look.grain_size <= 2, "Native grain size is out of range");
        } else {
            ensure!(look.grain_size == 0, "The native grain has one size");
        }
    }
    Ok(())
}

/// The code of an effect in the records and in recipes: the low 15 bits of
/// the FNV-1a hash of its ID (`effect_code` in runtime/install_effects.h).
pub fn effect_code(id: &str) -> u16 {
    let hash = id.bytes().fold(0x811c_9dc5u32, |hash, byte| {
        (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193)
    });
    (hash & CODE_MASK) as u16
}
