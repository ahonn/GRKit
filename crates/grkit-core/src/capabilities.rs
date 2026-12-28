//! The capabilities of the core: public settings `CORE.<KEY>` that modules
//! name in `uses` (`runtime/sdk/grkit.h`).
//!
//! The core owns the state of each capability in the private header, and its
//! hooks read that state. A module only reads or writes the setting. The
//! installer applies the patches of a capability only when a loaded module
//! uses its setting. The resident loader saves the value as the state key
//! `CORE.<KEY>`, and restores it only while a loaded module uses it.

use crate::abi::{
    HOST_ADJ_OPEN, HOST_ASPECT_MODE, HOST_BORDER, HOST_BORDER_COLOR, HOST_BORDER_FIT, HOST_CROP,
    HOST_CROP_MODE, HOST_FLASH_AMBIENT, HOST_FLASH_COMP, HOST_FLASH_GN, HOST_FLASH_MODE,
    HOST_FLASH_OUTPUT, HOST_FLASH_POWER, HOST_FLASH_RANGE, HOST_FLASH_SLOWEST, HOST_FLASH_SYNC,
    HOST_FRAME_RATIO, HOST_GRAIN, HOST_GRAIN_SIZE, HOST_MODULE, MODULE_PAGES_MAX,
};

/// An extension point: the firmware changes that a group of features needs.
/// The installer applies the patches of a point only when a loaded module
/// needs it. The hooks of each family in `grkit_build::target` give their points.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Point {
    /// The private ADJ entry, its list, text, and icons.
    MenuPage,
    /// Image Control: private processing records, the effect tag, and the
    /// native Image Control pages.
    Tuning,
    /// Drawing over the still live view.
    ViewfinderOverlay,
    /// The capture aspect and the recorded picture geometry.
    CaptureAspect,
    /// Changes to the JPEG planes of a recorded picture.
    PictureEncode,
    /// The native grain stage of recorded pictures.
    PipelineGrain,
    /// The grain size: the native size on GR IV, and the noise fill of the
    /// grain stage on GR III.
    PipelineGrainSize,
    /// The focal-length crop of recorded pictures: the window and the size
    /// of a crop factor, the factor of a shot, and the crop button.
    CaptureCrop,
    /// The mode dial: the firmware's apply of a dial position, after which
    /// the core applies what the position does (`runtime/mode_dial.h`). The
    /// dial belongs to the core: INSTALL applies this point, and the
    /// shooting screen of `ViewfinderOverlay`, whenever it lists a module.
    ModeDial,
    /// The canvas of recorded pictures: a larger developed picture with the
    /// border around the picture at its own size (`runtime/canvas.h`).
    PictureCanvas,
    /// The XMP packet of recorded pictures, JPEG and DNG, with the look and
    /// the GRKit settings of the shot (`runtime/photo_xmp.h`). INSTALL
    /// applies this point whenever it loads a module, so that each module
    /// records its settings, also without Film Look.
    PictureXmp,
    /// The flash exposure of a shot with a flash on the hot shoe: on GR IV,
    /// the value that sets the flash output (`runtime/flash.h`); on GR III
    /// and GR IIIx, the subject distance that the GF-2 Flash Mode plans with
    /// (`runtime/flash_gf2.h`).
    FlashExposure,
    /// The exposure of a shot with a flash on the hot shoe: the shutter
    /// speed, aperture, sensitivity, and ND filter that the camera sets for
    /// it (`runtime/flash.h`). On GR III and GR IIIx, the exposure of the
    /// GF-2 Flash Mode, and the subject distance that it plans with
    /// (`runtime/flash_gf2.h`).
    FlashProgram,
    /// The command that turns off the flash on the hot shoe when the camera
    /// turns off (`runtime/flash.h`). GR IV only.
    FlashPower,
    /// The exposure that the auto exposure of the still live view reads: the
    /// exposure program and the exposure bias, for Exposure Preview
    /// (`runtime/manage.h`). INSTALL applies this point whenever it loads a
    /// module, as `PictureXmp`.
    LiveExposure,
    /// The time of the trigger of the flash on the hot shoe in the exposure
    /// of a shot (`runtime/flash.h`). GR IV only.
    FlashSync,
    /// The AF of the camera (`runtime/focus.h`): the AF state, the Snap
    /// distance that the lens takes, and the AF data of Low-Light AF and
    /// AF-C Fast. INSTALL applies this point whenever it loads a module, as
    /// the focus settings are settings of the core.
    Focus,
    /// The keys and the live view of Snap Dial (`runtime/snap_dial.h`).
    /// INSTALL applies this point whenever it loads a module, as `Focus`. GR
    /// III and GR IIIx only.
    SnapDial,
}

impl Point {
    pub const ALL: [Point; 18] = [
        Point::MenuPage,
        Point::Tuning,
        Point::ViewfinderOverlay,
        Point::CaptureAspect,
        Point::PictureEncode,
        Point::PipelineGrain,
        Point::PipelineGrainSize,
        Point::CaptureCrop,
        Point::ModeDial,
        Point::PictureCanvas,
        Point::PictureXmp,
        Point::FlashExposure,
        Point::FlashProgram,
        Point::FlashPower,
        Point::LiveExposure,
        Point::FlashSync,
        Point::Focus,
        Point::SnapDial,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Point::MenuPage => "menu.page",
            Point::Tuning => "tuning",
            Point::ViewfinderOverlay => "viewfinder.overlay",
            Point::CaptureAspect => "capture.aspect",
            Point::PictureEncode => "picture.encode",
            Point::PipelineGrain => "pipeline.grain",
            Point::PipelineGrainSize => "pipeline.grain-size",
            Point::CaptureCrop => "capture.crop",
            Point::ModeDial => "mode.dial",
            Point::PictureCanvas => "picture.canvas",
            Point::PictureXmp => "picture.xmp",
            Point::FlashExposure => "flash.exposure",
            Point::FlashProgram => "flash.program",
            Point::FlashPower => "flash.power",
            Point::LiveExposure => "live.exposure",
            Point::FlashSync => "flash.sync",
            Point::Focus => "focus",
            Point::SnapDial => "snap.dial",
        }
    }

    pub fn bit(self) -> u32 {
        1 << self as u32
    }
}

/// The entries of modules in the ADJ toolbar before GRKit
/// (`MANAGE_PINS`, runtime/manage.h).
pub const ADJ_ENTRIES: u32 = 4;

/// The module ID of the core settings.
pub const MODULE: &str = "CORE";
/// The handle of capability n is `HANDLE_BASE + n`. It is above the handles of
/// module settings (`runtime::MODULE_SETTINGS_MAX`).
pub const HANDLE_BASE: u32 = 0x100;

/// Where the core keeps the value of a capability.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// A header word at this byte offset.
    Word(usize),
    /// The active Image Control record. The state file keeps its ImageTone
    /// code, so the value stays with its effect when the effects change.
    Effect,
    /// A header word at this byte offset that the core sets from what the
    /// camera does, such as the result of a plan. It is not a page row, and
    /// the state files and the sets of the mode dial do not keep it. A module
    /// reads it in the conditions of its indicators.
    Live(usize),
    /// No value of its own: the page rows are the camera recipes
    /// (`runtime/recipes.h`), which the state file keeps as recipe entries
    /// (`runtime::RECIPE_KEY_BASE`). It has no state key.
    Recipes,
    /// No value of its own: it names a page whose rows the core gives. It has
    /// no state key.
    Page,
}

pub struct Capability {
    pub key: &'static str,
    /// The number of values: 0 to `values - 1`. 0 for a capability whose
    /// number of values the installer sets (`CORE.TONE`: the effects + 1).
    pub values: u32,
    pub state: State,
    /// The extension points whose patches apply the value.
    pub points: &'static [Point],
}

impl Capability {
    /// `CORE.<KEY>`.
    pub fn name(&self) -> String {
        format!("{MODULE}.{}", self.key)
    }

    pub fn point_mask(&self) -> u32 {
        self.points.iter().fold(0, |mask, point| mask | point.bit())
    }
}

/// The capabilities in handle order.
pub const CAPABILITIES: [Capability; 23] = [
    Capability {
        // The effect of still pictures and the live view: 0 Off, then effect
        // n - 1 of the installed effects (runtime/tone.h). The core gives
        // the rows of its page: the effect names, icons, and Fn adjustments.
        // Without a module that uses it, the installer converts no effect.
        key: "TONE",
        values: 0,
        state: State::Effect,
        points: &[Point::Tuning, Point::PictureEncode],
    },
    Capability {
        // The composition ratio (runtime/aspect.h): 0 Off, then the ratios of
        // `aspect::RATIOS`. Each family offers some of them. The word keeps the selection; ASPECT_MODE determines whether
        // it changes the capture area or only the composition frame.
        key: "ASPECT",
        values: crate::aspect::RATIOS.len() as u32,
        state: State::Word(HOST_FRAME_RATIO),
        points: &[Point::ViewfinderOverlay, Point::CaptureAspect],
    },
    Capability {
        // 0 Off, 1 weak, 2 medium, 3 strong, 4 extra strong, in the native
        // grain stage of recorded pictures. Extra strong is strong with
        // larger grain tables (runtime/picture.S: grain_amplitude).
        key: "GRAIN",
        values: 5,
        state: State::Word(HOST_GRAIN),
        points: &[Point::PipelineGrain],
    },
    Capability {
        // The grain size: 0 Auto, which follows the ISO of the shot, then 1
        // small, 2 medium, 3 large (runtime/picture.S).
        key: "GRAIN_SIZE",
        values: 4,
        state: State::Word(HOST_GRAIN_SIZE),
        points: &[Point::PipelineGrainSize],
    },
    Capability {
        // Keep the existing capture behavior when this setting is absent or
        // zero. Guides-only preserves the native aspect and file geometry.
        key: "ASPECT_MODE",
        values: 2,
        state: State::Word(HOST_ASPECT_MODE),
        points: &[Point::ViewfinderOverlay, Point::CaptureAspect],
    },
    Capability {
        // 1 when ADJ should open on GRKit after the next power-on, 2 + k on
        // entry k of a module before GRKit (MANAGE_PINS entries,
        // runtime/manage.h), 0 for a native entry. No firmware patches:
        // INSTALL always restores it (runtime/installer.c), and menu_exit
        // writes it (runtime/menu.c).
        key: "ADJ",
        values: 2 + ADJ_ENTRIES,
        state: State::Word(HOST_ADJ_OPEN),
        points: &[],
    },
    Capability {
        // The module of the GRKit root row where the next ADJ session opens
        // (HOST_MODULE). No firmware patches: INSTALL always restores it.
        key: "ADJ_MODULE",
        values: MODULE_PAGES_MAX as u32,
        state: State::Word(HOST_MODULE),
        points: &[],
    },
    Capability {
        // A focal-length crop of the lens (runtime/crop.h): 0 Off, then 35,
        // 40, 50, and 70 mm of a 28 mm lens, the same factors of the 40 mm
        // lens of GR IIIx. The live view shows the crop, and the photo is
        // cropped in every aspect and Framing ratio (runtime/crop.h).
        key: "CROP",
        values: 5,
        state: State::Word(HOST_CROP),
        points: &[Point::ViewfinderOverlay, Point::CaptureCrop],
    },
    Capability {
        // 0 crops the photo, 1 draws the frame only, 2 crops the photo and
        // draws the frame in the uncropped live view.
        key: "CROP_MODE",
        values: 3,
        state: State::Word(HOST_CROP_MODE),
        points: &[Point::ViewfinderOverlay, Point::CaptureCrop],
    },
    Capability {
        // A border around each recorded picture (runtime/canvas.h): 0 Off,
        // 1 Thin, 2 Wide, 3 Instant. The picture keeps its pixels, and the
        // JPEG grows by the border. Each shot keeps the border of its still
        // build (the shot ring).
        key: "BORDER",
        values: 4,
        state: State::Word(HOST_BORDER),
        points: &[Point::PictureCanvas, Point::PictureEncode],
    },
    Capability {
        // The color of the border: 0 white, 1 black.
        key: "BORDER_COLOR",
        values: 2,
        state: State::Word(HOST_BORDER_COLOR),
        points: &[Point::PictureCanvas, Point::PictureEncode],
    },
    Capability {
        // The narrowest shape of the upright picture with its border
        // (runtime/canvas.h): 0 Off, 1 3:4, 2 4:5. A narrower
        // picture gets wider side margins. Since ABI 2.14.
        key: "BORDER_FIT",
        values: 3,
        state: State::Word(HOST_BORDER_FIT),
        points: &[Point::PictureCanvas, Point::PictureEncode],
    },
    Capability {
        // The flash compensation of a shot with a flash whose output the
        // camera sets (runtime/flash.h), or of the GF-2 Flash Mode of GR III
        // and GR IIIx (runtime/flash_gf2.h), in steps of 1/3 EV: 0 is 0 EV,
        // 1 to 3 are +1/3 to +1 EV, and 4 to 9 are -1/3 to -2 EV.
        key: "FLASH_COMP",
        values: 10,
        state: State::Word(HOST_FLASH_COMP),
        points: &[Point::FlashExposure],
    },
    Capability {
        // How the flash exposure of a shot is set (runtime/flash.h): 0 by
        // the camera, 1 by the distance of the subject, with the flash at
        // full output and the exposure that the core plans for it. On GR III
        // and GR IIIx (runtime/flash_gf2.h), 1 gives the GF-2 Flash Mode
        // the background of FLASH_AMBIENT, the Snap focus distance without a
        // subject distance, and FLASH_RANGE.
        key: "FLASH_MODE",
        values: 2,
        state: State::Word(HOST_FLASH_MODE),
        points: &[Point::FlashProgram],
    },
    Capability {
        // The background of a shot with FLASH_MODE 1 (runtime/flash.h and
        // runtime/flash_gf2.h): 0 to 2 are 1 to 3 EV darker than a correct
        // exposure, 3 is the flash first, at the slowest shutter speed of
        // FLASH_SLOWEST.
        key: "FLASH_AMBIENT",
        values: 4,
        state: State::Word(HOST_FLASH_AMBIENT),
        points: &[Point::FlashProgram],
    },
    Capability {
        // The slowest shutter speed of a shot with the flash
        // (runtime/flash.h and runtime/flash_gf2.h): 0 that of the camera, 1
        // to 3 are 1/60, 1/125, and 1/250 s, and 4 to 7 are 1/4, 1/8, 1/15,
        // and 1/30 s for the slow-sync flash modes (ABI 2.15).
        key: "FLASH_SLOWEST",
        values: 8,
        state: State::Word(HOST_FLASH_SLOWEST),
        points: &[Point::FlashProgram],
    },
    Capability {
        // The flash on the hot shoe when the camera turns off
        // (runtime/flash.h): 0 the camera turns it off, 1 it stays on.
        key: "FLASH_POWER",
        values: 2,
        state: State::Word(HOST_FLASH_POWER),
        points: &[Point::FlashPower],
    },
    Capability {
        // The guide number of the GF-2 Flash Mode of GR III and GR IIIx
        // (runtime/flash_gf2.h), and on GR IV of a flash that the camera
        // does not set (runtime/flash.h): 0 that of the GF-2, about 3, on
        // GR IV only the GF-2, then 1 to 9
        // are GN 4, 6, 8, 10, 12, 14, 16, 20, and 24 at ISO 100 in metres,
        // and 10 to 13 are GN 5, 7, 15, and 18 (ABI 2.13). The camera plans
        // the exposure for it.
        key: "FLASH_GN",
        values: 14,
        state: State::Word(HOST_FLASH_GN),
        points: &[Point::FlashProgram],
    },
    Capability {
        // When the flash on the hot shoe fires in the exposure of a shot
        // (runtime/flash.h): 0 at its start, as the camera does, 1 at its
        // end, so that the light of a moving subject trails behind it.
        key: "FLASH_SYNC",
        values: 2,
        state: State::Word(HOST_FLASH_SYNC),
        points: &[Point::FlashSync],
    },
    Capability {
        // The output of the flash of CORE.FLASH_GN (runtime/flash_gf2.h and
        // runtime/flash.h): 0 full, then 1 to 6 are 1/2 to 1/64. The plan is
        // for the guide number at that output.
        key: "FLASH_OUTPUT",
        values: 7,
        state: State::Word(HOST_FLASH_OUTPUT),
        points: &[Point::FlashProgram],
    },
    Capability {
        // The last plan of FLASH_MODE 1 (runtime/flash.h and
        // runtime/flash_gf2.h): 0 none, as without a GF-2, 1 within the range
        // of the flash, 2 out of it: the plan missed the exposure of the
        // subject by more than 1/2 EV.
        key: "FLASH_RANGE",
        values: 3,
        state: State::Live(HOST_FLASH_RANGE),
        points: &[Point::FlashProgram],
    },
    Capability {
        // The camera recipes (runtime/recipes.h). The core gives the rows of
        // its page: undo, the recipes, and save. A recipe sets the other
        // capabilities only while a module uses them, so applying one needs
        // no point.
        key: "RECIPE",
        values: 0,
        state: State::Recipes,
        points: &[],
    },
    Capability {
        // The Wireless Transfer page (runtime/wireless.h), only in MENU. The core
        // gives its rows, and the program of the module does the work.
        key: "WIRELESS",
        values: 0,
        state: State::Page,
        points: &[],
    },
];

/// The number of capabilities with a state key, which come first.
pub const KEYED: usize = {
    let mut n = 0;
    while n < CAPABILITIES.len() && matches!(CAPABILITIES[n].state, State::Word(_) | State::Effect)
    {
        n += 1;
    }
    n
};

/// A state file of the resident loader in `card::DATA_FOLDER`. The loader
/// restores the files in the order of `ALL`, so the settings of the main file
/// apply first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StateFile {
    /// The values of the capabilities and the settings of the modules, and
    /// the Fn adjustments of the effects.
    Main,
    /// The recipes, their names, and the hash of the last imported package
    /// library (`runtime::recipe_key`). The site reads and writes it too.
    Recipes,
    /// The settings of the mode dial: the snapshot and the value of each user
    /// mode, and where GRKit is off at P/Av/Tv/M (`runtime::dial_set_key`);
    /// and a copy of the switch, Enable at Start, and Distance Unit, which
    /// INSTALL takes before the main file. Only the camera writes it.
    DialSets,
}

impl StateFile {
    pub const ALL: [StateFile; 3] = [StateFile::Main, StateFile::Recipes, StateFile::DialSets];

    /// The file name without its extension. The file is `<stem>.TXT`, and the
    /// loader writes `<stem>.TMP` before it replaces the file.
    pub fn stem(self) -> &'static str {
        match self {
            Self::Main => "STATE",
            Self::Recipes => "RECIPES",
            Self::DialSets => "USERMODE",
        }
    }
}

/// The bit of the capability `key` in `GRKIT_HOST_CAPABILITIES`.
pub fn bit_of(key: &str) -> u32 {
    CAPABILITIES
        .iter()
        .position(|capability| capability.key == key)
        .map_or(0, |index| 1 << index)
}

/// A state key of a capability.
pub struct StateEntry {
    /// `CORE.<KEY>`.
    pub name: String,
    /// The header word that holds the value, or `None` for the effect, which
    /// the file keeps as the ImageTone code of the record.
    pub word: Option<usize>,
    /// The largest value that the loader restores, or 0xffff for the effect.
    pub max: u32,
    /// The bit of the capability in `GRKIT_HOST_CAPABILITIES`.
    pub bit: u32,
    pub file: StateFile,
}

/// The state keys of the capabilities, in handle order. The effect is first.
/// `CORE.RECIPE` has none: the capabilities with a key come first, so key n
/// is capability n.
pub fn state_keys() -> Vec<StateEntry> {
    CAPABILITIES
        .iter()
        .enumerate()
        .filter_map(|(index, capability)| {
            let (word, max) = match capability.state {
                State::Word(offset) => (Some(offset), capability.values - 1),
                State::Effect => (None, 0xffff),
                State::Live(_) | State::Recipes | State::Page => return None,
            };
            Some(StateEntry {
                name: capability.name(),
                word,
                max,
                bit: index as u32,
                file: StateFile::Main,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_follow_the_module_settings() {
        assert!(HANDLE_BASE as usize >= crate::runtime::MODULE_SETTINGS_MAX);
        for (i, capability) in CAPABILITIES.iter().enumerate() {
            assert!(CAPABILITIES[..i].iter().all(|c| c.key != capability.key));
            match capability.state {
                State::Word(_) | State::Live(_) => assert!(capability.values >= 2),
                State::Effect | State::Recipes | State::Page => assert_eq!(capability.values, 0),
            }
        }
        // The resident loader keeps the effect in key 0.
        assert_eq!(CAPABILITIES[0].state, State::Effect);
        // The capabilities without a state key come last, so the state key
        // of index n is capability n (CORE_STATE_IDS in runtime/installer.c).
        let keyed = state_keys().len();
        assert_eq!(keyed, KEYED);
        assert!(CAPABILITIES[keyed..].iter().all(|capability| matches!(
            capability.state,
            State::Live(_) | State::Recipes | State::Page
        )));
    }
}
