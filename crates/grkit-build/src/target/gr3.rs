//! The GR III family: GR III and GR IIIx, which run the same RTOS code. Its
//! hooks, in installation order: the shared hooks (`super::common`) and its
//! own. Each build gives the site of each hook.

use super::common::{self, join, len};
use super::Family;
use crate::components::{
    b, bl, bl_shared, HookSpec,
    Part::{Framing, Menu, Processing},
    Point::{
        CaptureAspect, CaptureCrop, FlashExposure, FlashProgram, Focus, LiveExposure, MenuPage,
        ModeDial, PictureCanvas, PipelineGrain, PipelineGrainSize, SnapDial, Tuning,
    },
};

pub const FAMILY: Family = Family {
    name: "gr3",
    hooks: HOOKS,
    processing_source: Some(include_str!("../../../../runtime/processing.S")),
    scale_one_column: 4,
};

const HOOKS: &[HookSpec] = &join::<{ len(GROUPS) }>(GROUPS);

const GROUPS: &[&[HookSpec]] = &[
    PROCESSING,
    common::ADJ,
    ICONS,
    common::IMAGE_CONTROL_PAGES,
    common::MENU,
    common::KEYBOARD,
    common::PLAYBACK_TRANSFER,
    common::VIEWFINDER,
    common::PICTURE,
    common::CROP,
    common::SCALE,
    CROP,
    common::DEVELOP_TONE,
    common::DEVELOP_ASPECT,
    common::DEVELOP_TOP,
    GRAIN,
    TONING,
    DEVELOP_KEEP,
    common::FILTER,
    DIAL,
    CANVAS,
    common::BATTERY,
    common::GOODBYE,
    common::DNG_XMP,
    common::EXIF_OFFSET,
    common::TRANSFER,
    FOCUS,
    SNAP_DIAL,
    FLASH,
    LIVE_EXPOSURE,
];

/// The GF-2 Flash Mode (`runtime/framing.S: flash_gf2`): the BL to the
/// exposure program of a shot, after which the core sets the range of the
/// flash; the BL of the program to the plan of the GF-2 Flash Mode, after
/// which the core sets the shutter speed; and the BL of that plan to the
/// getter of the subject distance, whose result the core changes. That
/// distance also sets the flash exposure of the plan, so the flash
/// compensation shares its hook.
const FLASH: &[HookSpec] = &[
    bl("flash_gf2_program", Framing, FlashProgram),
    bl("flash_gf2", Framing, FlashProgram),
    bl_shared(
        "flash_gf2_distance",
        Framing,
        FlashProgram,
        &[FlashExposure],
    ),
];

/// Exposure Preview (`runtime/framing.S: exposure_program`): the three BLs of
/// the auto exposure of the live view to the getter of the exposure program,
/// then its BL to the getter of the exposure bias. Other callers of the two
/// getters keep the values of the camera.
const LIVE_EXPOSURE: &[HookSpec] = &[
    bl("exposure_program_0", Framing, LiveExposure),
    bl("exposure_program_1", Framing, LiveExposure),
    bl("exposure_program_2", Framing, LiveExposure),
    bl("exposure_bias", Framing, LiveExposure),
];

/// Image Control processing (`runtime/processing.S`): the BL to the parameter
/// normalizer, the type-table loads, the last packet field store, the
/// custom-curve flag, and the BL to the curve getter.
const PROCESSING: &[HookSpec] = &[
    // The shot ring records the capture crop and the border even without
    // Film Look.
    bl_shared(
        "module_parameters",
        Processing,
        Tuning,
        &[CaptureAspect, PictureCanvas],
    ),
    b("module_processing", Processing, Tuning),
    b("module_packet", Processing, Tuning),
    b("module_gamma_flag", Processing, Tuning),
    bl("module_gamma_curves", Processing, Tuning),
];

/// GetImageCrop after its first instruction: GR III maps only its native
/// crop factors to the maps of their crop step, and a crop factor of
/// CORE.CROP takes the maps of its step (`runtime/framing.S`).
///
/// The four BLs to the live-view crop factor before the live view scales it
/// by 8192 for its zoom: a crop that the live view shows takes its own
/// factor there (`runtime/framing.S: crop_live`), while the camera keeps its
/// own crop factor. Then the entry of the function that makes the window
/// of the live view from its zoom (`runtime/framing.S: crop_window`).
const CROP: &[HookSpec] = &[
    b("crop_image_crop", Framing, CaptureCrop),
    bl("crop_live_0", Framing, CaptureCrop),
    bl("crop_live_1", Framing, CaptureCrop),
    bl("crop_live_2", Framing, CaptureCrop),
    bl("crop_live_3", Framing, CaptureCrop),
    b("crop_window", Framing, CaptureCrop),
];

/// The icon width, height, and limit checks, and the descriptor load.
const ICONS: &[HookSpec] = &[
    b("menu_icon_width", Menu, MenuPage),
    b("menu_icon_height", Menu, MenuPage),
    b("menu_icon_guard", Menu, MenuPage),
    b("menu_icon_descriptor", Menu, MenuPage),
];

/// DigitalFilterProcess SetEffectParameter: the Particle load, then the BL to
/// the stage gate. The granulation: the BL to its noise fill, which gives
/// CORE.GRAIN_SIZE, and the first test of its amplitude choice, which gives
/// Extra Strong.
const GRAIN: &[HookSpec] = &[
    // Film Look needs these for the grain of its Hi-Contrast look, and the gate
    // for the Shading and Clarity of its effects.
    bl_shared("grain_particle", Framing, PipelineGrain, &[Tuning]),
    bl_shared("grain_gate", Framing, PipelineGrain, &[Tuning]),
    bl_shared("grain_fill", Framing, PipelineGrainSize, &[Tuning]),
    b("grain_amplitude", Framing, PipelineGrain),
];

/// Toning of a native look on the parameter page (`runtime/toning.h`): the
/// Image Control model getter and setter of the Retro Toning row (kind 9), and
/// the call to its settings getter in the row text. Then, in the slider setup
/// of each row of the page, the call to the native default of the type, which
/// places the marker of the slider (`menu_parameter_mark`): the nine
/// adjustments in the order of `GRKIT_RECORD_PARAMETERS`, then Toning. Last,
/// the call of the Toning slider setup to `FW_SLIDER_INIT`, and the end of the
/// Toning row text, which asks for the native text of a value.
/// The parameter page of a RAW development
/// (RawDevelopmentImageControlDetailSetController) gets the same, for the
/// effect whose adjustments the Standard set of the development holds
/// (`runtime/develop.h`): the call to the base kind of its type, the calls to
/// the native defaults, the call of the Toning setup to `FW_SLIDER_INIT`, the
/// entry of the model setter of Toning in the development, and the call of
/// the Toning row text to the native text of a value.
const TONING: &[HookSpec] = &[
    b("menu_parameter_get_9", Menu, Tuning),
    b("menu_parameter_set_9", Menu, Tuning),
    bl("menu_parameter_row_9", Menu, Tuning),
    bl("menu_parameter_mark_0", Menu, Tuning),
    bl("menu_parameter_mark_1", Menu, Tuning),
    bl("menu_parameter_mark_2", Menu, Tuning),
    bl("menu_parameter_mark_3", Menu, Tuning),
    bl("menu_parameter_mark_4", Menu, Tuning),
    bl("menu_parameter_mark_5", Menu, Tuning),
    bl("menu_parameter_mark_6", Menu, Tuning),
    bl("menu_parameter_mark_7", Menu, Tuning),
    bl("menu_parameter_mark_8", Menu, Tuning),
    bl("menu_parameter_mark_9", Menu, Tuning),
    bl("menu_parameter_toning_init", Menu, Tuning),
    b("menu_parameter_toning_text", Menu, Tuning),
    bl("menu_develop_kinds", Menu, Tuning),
    bl("menu_develop_mark_0", Menu, Tuning),
    bl("menu_develop_mark_1", Menu, Tuning),
    bl("menu_develop_mark_2", Menu, Tuning),
    bl("menu_develop_mark_3", Menu, Tuning),
    bl("menu_develop_mark_4", Menu, Tuning),
    bl("menu_develop_mark_5", Menu, Tuning),
    bl("menu_develop_mark_6", Menu, Tuning),
    bl("menu_develop_mark_7", Menu, Tuning),
    bl("menu_develop_mark_8", Menu, Tuning),
    bl("menu_develop_mark_9", Menu, Tuning),
    bl("menu_develop_toning_init", Menu, Tuning),
    b("menu_develop_toning_set", Menu, Tuning),
    bl("menu_develop_toning_text", Menu, Tuning),
];

/// Partial Color on the parameter page of a RAW development, as on the page of a
/// record (`common::FILTER`, which follows): the thirteen reads of the row table of the page,
/// the entries of the model getter and setter of the filter and of the map of
/// a filter value to a level, the load of the value of a level before the
/// call of the setter, the calls of the filter row setup to the native default
/// and to `FW_SLIDER_INIT`, and the call of the filter row text to the native
/// text of a value.
const DEVELOP_KEEP: &[HookSpec] = &[
    bl("menu_develop_rows_0", Menu, Tuning),
    bl("menu_develop_rows_1", Menu, Tuning),
    bl("menu_develop_rows_2", Menu, Tuning),
    bl("menu_develop_rows_3", Menu, Tuning),
    bl("menu_develop_rows_4", Menu, Tuning),
    bl("menu_develop_rows_5", Menu, Tuning),
    bl("menu_develop_rows_6", Menu, Tuning),
    bl("menu_develop_rows_7", Menu, Tuning),
    bl("menu_develop_rows_8", Menu, Tuning),
    bl("menu_develop_rows_9", Menu, Tuning),
    bl("menu_develop_rows_10", Menu, Tuning),
    bl("menu_develop_rows_11", Menu, Tuning),
    bl("menu_develop_rows_12", Menu, Tuning),
    b("menu_develop_get_10", Menu, Tuning),
    b("menu_develop_set_10", Menu, Tuning),
    b("menu_develop_keep_level", Menu, Tuning),
    bl("menu_develop_keep_value", Menu, Tuning),
    bl("menu_develop_mark_10", Menu, Tuning),
    bl("menu_develop_filter_init", Menu, Tuning),
    bl("menu_develop_filter_text", Menu, Tuning),
];

/// The mode dial (`runtime/mode_dial.h`): the entry of the apply of a dial
/// position, which both App events of the dial reach; and the entry of the
/// save of a box (FW_BOX_SAVE), which the native Save Settings and the core
/// call, so the core sees each save of a box.
const DIAL: &[HookSpec] = &[
    b("menu_dial", Menu, ModeDial),
    b("menu_dial_save", Menu, ModeDial),
];

/// The canvas of CORE.BORDER (`runtime/canvas_shot.h`): the BL to the R2Y
/// stripe send of StillMake, the instruction after the resize of
/// BackResize, and the two BLs of DigitalFilterProcess to the filter step
/// that runs the Shading and the Clarity of an Image Control.
const CANVAS: &[HookSpec] = &[
    bl("canvas_r2y", Framing, PictureCanvas),
    b("canvas_resize", Framing, PictureCanvas),
    bl("canvas_filter_0", Framing, PictureCanvas),
    bl("canvas_filter_1", Framing, PictureCanvas),
];

/// The AF of the camera (`runtime/focus.h`): the store of the AF state in
/// FocusModel::OnInfoUpdate, the junction of ApplySnapDistance where r1 holds
/// the Snap distance in mm, and the AF data of Low-Light AF and AF-C Fast:
/// the branch past the root of the margin, the MOVT of the address of the
/// margin base table, of the rise counts, and of the rise floors (two
/// sites), the drive level of the darkest light, and the drive choice of
/// AF-C.
const FOCUS: &[HookSpec] = &[
    bl("focus_state", Menu, Focus),
    bl("focus_snap", Menu, Focus),
    b("focus_margin", Menu, Focus),
    b("focus_base", Menu, Focus),
    b("focus_falls_0", Menu, Focus),
    b("focus_floor_0", Menu, Focus),
    b("focus_floor_1", Menu, Focus),
    b("focus_level", Menu, Focus),
    b("focus_afc", Menu, Focus),
];

/// Snap Dial (`runtime/snap_dial.h`): the BLs of the key map of the shooting
/// screen that run the commands of the release of Up, of a step of the rear
/// dial, and of the press of Up; the BLs of the live view to the state of the native Snap adjustment,
/// for the mark of the Snap distance and for its text in the displays with
/// less information; and its BLs to the icons of the dials that change the
/// aperture, the shutter speed, and the exposure compensation; and the BL of
/// the command of the ISO button to the state of the ISO setting.
const SNAP_DIAL: &[HookSpec] = &[
    bl("snap_dial_up", Menu, SnapDial),
    bl("snap_dial_plus", Menu, SnapDial),
    bl("snap_dial_minus", Menu, SnapDial),
    bl("snap_dial_press", Menu, SnapDial),
    bl("snap_dial_mark", Menu, SnapDial),
    bl("snap_dial_text", Menu, SnapDial),
    bl("snap_dial_aperture", Menu, SnapDial),
    bl("snap_dial_speed", Menu, SnapDial),
    bl("snap_dial_exposure", Menu, SnapDial),
    bl("snap_dial_iso", Menu, SnapDial),
];
