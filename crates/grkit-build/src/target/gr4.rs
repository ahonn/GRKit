//! The GR IV family: each GR IV build, including GR IV HDF and GR IV
//! Monochrome. Its hooks, in installation order: the shared hooks
//! (`super::common`) and its own. Each build gives the site of each hook.
//!
//! On the parameter page, the model getters and setters and the row texts of
//! shading and clarity are those of row kinds 14 and 15. The picture geometry
//! hooks are in ImageResolutionTranslatorKb636 (the GR IV sizes); the Kb588
//! class holds the GR III sizes and is not used.

use super::common::{self, join, len};
use super::Family;
use crate::components::{
    b, bl, bl_shared, HookSpec,
    Part::{Framing, Menu, Processing},
    Point::{
        CaptureAspect, CaptureCrop, FlashExposure, FlashPower, FlashProgram, FlashSync, Focus,
        LiveExposure, MenuPage, ModeDial, PictureCanvas, PipelineGrain, PipelineGrainSize, Tuning,
    },
};

pub const FAMILY: Family = Family {
    name: "gr4",
    hooks: HOOKS,
    processing_source: Some(include_str!("../../../../runtime/targets/gr4-processing.S")),
    scale_one_column: 1,
};

const HOOKS: &[HookSpec] = &join::<{ len(GROUPS) }>(GROUPS);

const GROUPS: &[&[HookSpec]] = &[
    PROCESSING,
    common::ADJ,
    common::IMAGE_CONTROL_PAGES,
    ICONS,
    common::MENU,
    common::KEYBOARD,
    common::PLAYBACK_TRANSFER,
    WLAN,
    common::VIEWFINDER,
    LIVE_VIEW,
    common::PICTURE,
    common::CROP,
    common::SCALE,
    CROP_QUEUE,
    CROP_LIVE,
    common::DEVELOP_TONE,
    common::DEVELOP_ASPECT,
    common::DEVELOP_TOP_KINDS,
    GRAIN,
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
    FLASH,
    LIVE_EXPOSURE,
];

/// Image Control processing (`runtime/targets/gr4-processing.S`): the BL to
/// the parameter normalizer, `mov r1, sl` before the type-table getters, the
/// record and MultiAxial set stores, the last packet field store, the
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
    bl("module_processing", Processing, Tuning),
    bl("module_record", Processing, Tuning),
    bl("module_multiaxial", Processing, Tuning),
    bl("module_packet", Processing, Tuning),
    bl("module_gamma_flag", Processing, Tuning),
    bl("module_gamma_curves", Processing, Tuning),
];

/// The flash on the hot shoe (`runtime/framing.S`): the last add of the
/// function that computes the flash exposure of a shot in EV, which adds the
/// flash compensation; the BL to the exposure program of a shot with the
/// flash, after which the core sets the exposure; the BL that sends the
/// command which turns off the flash when the camera turns off; and, in the
/// exposure control of a shot, the length of the timer that fires the flash
/// and the hold of the trigger after it fires, which set when it fires.
const FLASH: &[HookSpec] = &[
    bl("flash_exposure", Framing, FlashExposure),
    bl("flash_program", Framing, FlashProgram),
    bl("flash_power_off", Framing, FlashPower),
    bl("flash_sync", Framing, FlashSync),
    bl("flash_sync_hold", Framing, FlashSync),
];

/// Exposure Preview (`runtime/framing.S: exposure_program`): the four BLs of
/// the auto exposure of the live view to the getter of the exposure program,
/// then its BL to the getter of the exposure bias. Other callers of the two
/// getters keep the values of the camera.
const LIVE_EXPOSURE: &[HookSpec] = &[
    bl("exposure_program_0", Framing, LiveExposure),
    bl("exposure_program_1", Framing, LiveExposure),
    bl("exposure_program_2", Framing, LiveExposure),
    bl("exposure_program_3", Framing, LiveExposure),
    bl("exposure_bias", Framing, LiveExposure),
];

/// The queue completion of a crop shot (`runtime/crop_queue.S`): the release
/// start of the back end, the entry of the event poster, and the release stop
/// after its drive-mode check.
const CROP_QUEUE: &[HookSpec] = &[
    b("crop_queue_start", Framing, CaptureCrop),
    b("crop_queue_post", Framing, CaptureCrop),
    b("crop_queue_release", Framing, CaptureCrop),
];

/// The five BLs to the live-view crop factor before the live view scales it
/// by 8192 for its zoom (`runtime/framing.S: crop_live`), then the entry of
/// the function that makes the window of the live view from its zoom
/// (`runtime/framing.S: crop_window`).
const CROP_LIVE: &[HookSpec] = &[
    bl("crop_live_0", Framing, CaptureCrop),
    bl("crop_live_1", Framing, CaptureCrop),
    bl("crop_live_2", Framing, CaptureCrop),
    bl("crop_live_3", Framing, CaptureCrop),
    bl("crop_live_4", Framing, CaptureCrop),
    b("crop_window", Framing, CaptureCrop),
];

/// Icon lookup entry, then the limit check and the table read of the icon
/// draw.
const ICONS: &[HookSpec] = &[
    b("menu_icon_lookup", Menu, MenuPage),
    b("menu_icon_limit", Menu, MenuPage),
    b("menu_icon_entry", Menu, MenuPage),
];

/// The camera turns its wireless LAN off when it returns to the shooting screen
/// without a connected phone. A send of Wireless Transfer keeps it on
/// (`runtime/wireless.h`).
const WLAN: &[HookSpec] = &[b("menu_wlan_ends", Menu, MenuPage)];

/// GR IV has a live-view mode for each capture aspect, so instead of the GR
/// III patches the capture aspect getter BLs of the live-view mode function
/// and of the live-view mode check keep the live view in 3:2 while XPan uses
/// capture aspect id 2.
const LIVE_VIEW: &[HookSpec] = &[
    bl("framing_live_mode", Framing, CaptureAspect),
    bl("framing_live_check", Framing, CaptureAspect),
];

/// DigitalFilterProcess SetEffectParameter: the grain on, strength, and size
/// loads, then the BL to the stage gate. The size load gives CORE.GRAIN_SIZE.
/// The grain tables: the `mov r0, #0x200` after the load of their luma
/// amplitude, which gives Extra Strong.
const GRAIN: &[HookSpec] = &[
    // Film Look needs these loads for the grain of its Grainy and Hi-Contrast looks.
    bl_shared("grain_enable", Framing, PipelineGrain, &[Tuning]),
    bl_shared("grain_type", Framing, PipelineGrain, &[Tuning]),
    bl_shared("grain_strength", Framing, PipelineGrain, &[Tuning]),
    bl_shared("grain_size", Framing, PipelineGrainSize, &[Tuning]),
    // Film Look needs the gate for the Shading and Clarity of its effects.
    bl_shared("grain_gate", Framing, PipelineGrain, &[Tuning]),
    bl_shared("grain_amplitude", Framing, PipelineGrain, &[Tuning]),
];

/// The mode dial (`runtime/mode_dial.h`): the BL to the setter of the user
/// mode in the apply of a dial position (AeModel), its only caller, which
/// runs for each position; and the entry of the assign of a user mode
/// (FW_USER_MODE_ASSIGN), which the native Assign User Mode Dial and the core
/// call, so the core sees each save of a user mode.
const DIAL: &[HookSpec] = &[
    bl("menu_dial", Menu, ModeDial),
    b("menu_dial_save", Menu, ModeDial),
];

/// The canvas of CORE.BORDER (`runtime/canvas_shot.h`): the BL to the R2Y
/// stripe dispatch of StillMake, the instruction after the resize of
/// BackResize, the BL that copies the picture of the review after a shot
/// into the playback, and the two BLs of DigitalFilterProcess to the filter
/// step that runs the Shading and the Clarity of an Image Control.
const CANVAS: &[HookSpec] = &[
    bl("canvas_r2y", Framing, PictureCanvas),
    b("canvas_resize", Framing, PictureCanvas),
    bl("canvas_review", Framing, PictureCanvas),
    bl("canvas_filter_0", Framing, PictureCanvas),
    bl("canvas_filter_1", Framing, PictureCanvas),
];

/// Partial Color on the parameter page of a RAW development, as on GR III
/// (`gr3::DEVELOP_KEEP`): the fifteen reads of the row table of the page, the
/// entries of the model getter and setter of the filter and of the map of a
/// filter value to a level, the load of the value of a level before the call
/// of the setter, the calls of the filter row setup to the native default and
/// to `FW_SLIDER_INIT`, and the call of the filter row text to the native text
/// of a value.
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
    bl("menu_develop_rows_13", Menu, Tuning),
    bl("menu_develop_rows_14", Menu, Tuning),
    b("menu_develop_get_10", Menu, Tuning),
    b("menu_develop_set_10", Menu, Tuning),
    b("menu_develop_keep_level", Menu, Tuning),
    bl("menu_develop_keep_value", Menu, Tuning),
    bl("menu_develop_mark_10", Menu, Tuning),
    bl("menu_develop_filter_init", Menu, Tuning),
    bl("menu_develop_filter_text", Menu, Tuning),
];

/// The AF of the camera (`runtime/focus.h`): the store of the AF state in
/// FocusModel::OnInfoUpdate, the junction of ApplySnapDistance where r1 holds
/// the Snap distance in mm, and the AF data of Low-Light AF and AF-C Fast:
/// the branch past the root of the margin, the MOVT of the address of the
/// margin base table, of the rise counts (two sites), and of the rise
/// floors, and the drive choice of AF-C. GR IV has no drive level 3.
const FOCUS: &[HookSpec] = &[
    bl("focus_state", Menu, Focus),
    bl("focus_snap", Menu, Focus),
    b("focus_margin", Menu, Focus),
    b("focus_base", Menu, Focus),
    b("focus_falls_0", Menu, Focus),
    b("focus_falls_1", Menu, Focus),
    b("focus_floor_0", Menu, Focus),
    b("focus_afc", Menu, Focus),
];
