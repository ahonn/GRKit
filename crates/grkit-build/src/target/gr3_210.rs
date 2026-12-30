//! GR III 2.10, which GR IIIx 1.60 also runs, and the RTOS builds that move
//! by less than the relocation radius (GR III 2.20, GR IIIx 1.70).

use super::{gr3, Download, ImageControl, Source, Target};
use crate::components::{InstructionPatch, Layout, Site};

pub const TARGET: Target = Target {
    name: "gr3-2.10",
    family: &gr3::FAMILY,
    firmware: "GR III 2.10",
    firmware_sha256: "d6a3c9c288d784080e7b283222ecdd8752adfeed6faa36dab44f73115354bfd4",
    decoded_sha256: "53da690797f35ad6dc2c429d8ca1d0de8e333c211ed959816813982cd093b703",
    download: Download {
        zip: "gr3_v210.zip",
        zip_sha256: "e895b439e4b3b96ac04f50072f02a63061ec7de5dcc1b070890baa09bc659470",
        file: "fwdc239b.bin",
        source: Source::Ricoh,
    },
    // GR III 2.10 and 2.20, and GR IIIx 1.60 and 1.70.
    identities: &[0x1b150a02, 0x1c141402, 0x110b3c01, 0x12144601],
    data_start: 0x55000000,
    data_source: 0x5407b540,
    data_size: 0x3a080,
    array_table: 0x55380f6c,
    array_count: 0x5537fb58,
    heap_min: 0x55804374,
    heap_end: 0x60000000,
    english_slot: 0x55002bb0,
    pixel_base_slot: 0x55018734,
    pixel_base_indirect: false,
    native_tone_page: None,
    model_record: None,
    layout: &LAYOUT,
    image_control: Some(&IMAGE_CONTROL),
    // The English entry is +4 in the language table, which the text hooks load.
    relocation_bases: &[(0x55002bb0, 0x55002bac)],
    site_windows: &[],
};

pub const IMAGE_CONTROL: ImageControl = ImageControl {
    tables: [0x55018d94, 0x55018cf0, 0x55018e4c],
    table_bytes: 104,
    record: 0x5501900c,
    coefficients: 0x53dc2754,
    record_tail: [0x53dc27b4, 0x53dc2938, 0x53dc29dc, 0x53dc2444],
    base_gamma: 0x53dcf7f0,
    settings_domain: 0x553458b0,
    settings_type: 0x77c,
    type_count: 26,
};

/// The tail after the decoded RTOS image (0x540b55c0).
pub const LAYOUT: Layout = Layout {
    define: "-DGRKIT_TARGET_GR3_210",
    tail: 0x540b6000,
    contexts: CONTEXTS,
    sites: SITES,
    instruction_patches: INSTRUCTION_PATCHES,
    framing_patches: FRAMING_PATCHES,
    guards: GUARDS,
};

const SITES: &[Site] = &[
    ("module_parameters", 0x536dc124, "abfdffeb"),
    ("module_processing", 0x536dc28c, "940d08e3"),
    ("module_packet", 0x536dc68c, "903084e5"),
    ("module_gamma_flag", 0x536e8694, "9b30d4e5"),
    ("module_gamma_curves", 0x536e87c4, "891900eb"),
    ("menu_native_touch_0", 0x531a48f0, "f431d0e5"),
    ("menu_native_touch_1", 0x531a4904, "f431d0e5"),
    ("menu_native_touch_2", 0x531a4918, "f431d0e5"),
    ("menu_native_touch_3", 0x531a492c, "f431d0e5"),
    ("menu_native_touch_4", 0x531a4940, "f431d0e5"),
    ("menu_destroy", 0x5319ff24, "0dc0a0e1"),
    ("menu_refresh", 0x531a4114, "0dc0a0e1"),
    ("menu_event", 0x531a4db8, "b030d1e1"),
    ("menu_exit", 0x531a3e88, "7022d0e5"),
    ("menu_changed", 0x531a4cfc, "0dc0a0e1"),
    ("menu_apply", 0x531a3100, "0dc0a0e1"),
    ("menu_text_measure", 0x533966fc, "077193e7"),
    ("menu_text_draw", 0x53397108, "073193e7"),
    ("menu_tick_type", 0x531a3fc4, "15faffeb"),
    ("menu_icon_width", 0x53209fb8, "9e3200e3"),
    ("menu_icon_height", 0x53209fec, "9e3200e3"),
    ("menu_icon_guard", 0x5320a7cc, "9e1200e3"),
    ("menu_icon_descriptor", 0x5320a810, "033192e7"),
    ("menu_native_adj_apply", 0x531a0ba0, "0dc0a0e1"),
    ("menu_native_dialog_apply", 0x531ab998, "0dc0a0e1"),
    ("menu_native_page_event", 0x531ac270, "0dc0a0e1"),
    ("menu_native_page_exit", 0x531ab1b0, "0dc0a0e1"),
    ("menu_viewfinder_icon", 0x531710c4, "97e204eb"),
    ("menu_playback_icon", 0x53179b7c, "daf404eb"),
    ("menu_playback_detail", 0x532b7cfc, "eef1ffeb"),
    ("menu_parameter_start", 0x531b1020, "0dc0a0e1"),
    ("menu_parameter_kinds", 0x531b1094, "d2eeffeb"),
    ("menu_parameter_snapshot_0", 0x531b1060, "c54804eb"),
    ("menu_parameter_snapshot_1", 0x531b10c8, "ab4804eb"),
    ("menu_parameter_event", 0x531b0eac, "b030d1e1"),
    ("menu_parameter_get_0", 0x532c283c, "0dc0a0e1"),
    ("menu_parameter_get_1", 0x532c285c, "0dc0a0e1"),
    ("menu_parameter_get_2", 0x532c287c, "0dc0a0e1"),
    ("menu_parameter_get_3", 0x532c289c, "0dc0a0e1"),
    ("menu_parameter_get_4", 0x532c28bc, "0dc0a0e1"),
    ("menu_parameter_get_5", 0x532c28dc, "0dc0a0e1"),
    ("menu_parameter_get_6", 0x532c28fc, "0dc0a0e1"),
    ("menu_parameter_get_7", 0x532c2a1c, "0dc0a0e1"),
    ("menu_parameter_get_8", 0x532c2a3c, "0dc0a0e1"),
    ("menu_parameter_set_0", 0x532bd784, "0dc0a0e1"),
    ("menu_parameter_set_1", 0x532bdcd8, "0dc0a0e1"),
    ("menu_parameter_set_2", 0x532be22c, "0dc0a0e1"),
    ("menu_parameter_set_3", 0x532be8a0, "0dc0a0e1"),
    ("menu_parameter_set_4", 0x532bef14, "0dc0a0e1"),
    ("menu_parameter_set_5", 0x532bf588, "0dc0a0e1"),
    ("menu_parameter_set_6", 0x532bfbfc, "0dc0a0e1"),
    ("menu_parameter_set_7", 0x532c0da8, "0dc0a0e1"),
    ("menu_parameter_set_8", 0x532c141c, "0dc0a0e1"),
    ("menu_parameter_row_0", 0x532abfc4, "d8770aeb"),
    ("menu_parameter_row_1", 0x532ac0e0, "a2770aeb"),
    ("menu_parameter_row_2", 0x532ac1fc, "6c770aeb"),
    ("menu_parameter_row_3", 0x532ac318, "36770aeb"),
    ("menu_parameter_row_4", 0x532ac434, "00770aeb"),
    ("menu_parameter_row_5", 0x532ac550, "ca760aeb"),
    ("menu_parameter_row_6", 0x532ac66c, "94760aeb"),
    ("menu_parameter_row_7", 0x532acc88, "95750aeb"),
    ("menu_parameter_row_8", 0x532acda4, "5f750aeb"),
    ("menu_settings_change", 0x5316c9d8, "0dc0a0e1"),
    ("menu_info_update", 0x531e0abc, "0dc0a0e1"),
    ("menu_tab_next", 0x53199cbc, "0dc0a0e1"),
    ("menu_tab_prev", 0x53199d94, "0dc0a0e1"),
    ("menu_tab_tap", 0x5319a070, "0dc0a0e1"),
    ("menu_tab_strip", 0x531997a4, "0dc0a0e1"),
    ("menu_tab_store", 0x531994cc, "e8ffffeb"),
    ("menu_tab_enter", 0x53199f34, "fefcffeb"),
    ("menu_timer_dispatch", 0x5322b4b4, "402090e5"),
    ("menu_check_factory", 0x5316f3b8, "3b3100e3"),
    ("menu_check_lines", 0x531ba5cc, "0f6807eb"),
    ("menu_check_dot", 0x531be144, "7b8107eb"),
    ("menu_settings_kinds_r3_0", 0x531c5d20, "b33345e3"),
    ("menu_settings_kinds_r2", 0x531c5d88, "b32345e3"),
    ("menu_settings_kinds_r8", 0x531c60f4, "b38345e3"),
    ("menu_settings_kinds_r5", 0x531c631c, "b35345e3"),
    ("menu_settings_kinds_r3_1", 0x531c63f0, "b33345e3"),
    ("menu_settings_build", 0x531c60b0, "1cc04be5"),
    ("menu_settings_hide_first", 0x531c6144, "040057e3"),
    ("menu_settings_hide_next", 0x531c6168, "040054e3"),
    ("menu_settings_row_kind", 0x531c6260, "031198e7"),
    ("menu_settings_label", 0x531c6244, "b810d3e1"),
    ("menu_settings_open", 0x531c5d9c, "145092e5"),
    ("menu_settings_count_0", 0x531b3c84, "0600a0e3"),
    ("menu_settings_draw_0", 0x531b5b34, "0dc0a0e1"),
    ("menu_settings_apply_0", 0x531b7514, "0dc0a0e1"),
    ("menu_settings_current_0", 0x531b8ce4, "0dc0a0e1"),
    ("menu_settings_count_1", 0x531b3c8c, "0200a0e3"),
    ("menu_settings_draw_1", 0x531b5b74, "0dc0a0e1"),
    ("menu_settings_apply_1", 0x531b7544, "0dc0a0e1"),
    ("menu_settings_current_1", 0x531b8d18, "0dc0a0e1"),
    ("menu_settings_count_2", 0x531b3c94, "0200a0e3"),
    ("menu_settings_draw_2", 0x531b5bb4, "0dc0a0e1"),
    ("menu_settings_apply_2", 0x531b7574, "0dc0a0e1"),
    ("menu_settings_current_2", 0x531b8d4c, "0dc0a0e1"),
    ("menu_settings_count_3", 0x531b3ca4, "0200a0e3"),
    ("menu_settings_draw_3", 0x531b5c34, "0dc0a0e1"),
    ("menu_settings_apply_3", 0x531b75d4, "0dc0a0e1"),
    ("menu_settings_current_3", 0x531b8db4, "0dc0a0e1"),
    ("menu_settings_count_4", 0x531b3cac, "0200a0e3"),
    ("menu_settings_draw_4", 0x531b5c74, "0dc0a0e1"),
    ("menu_settings_apply_4", 0x531b7604, "0dc0a0e1"),
    ("menu_settings_current_4", 0x531b8de8, "0dc0a0e1"),
    // SoftwareKeyboardController: the entry of its text length method, then
    // the tail calls of its copyright text load and store to the settings
    // getter (0x5324642c) and setter (0x5326cc14).
    ("menu_keyboard_length", 0x531daf3c, "0dc0a0e1"),
    ("menu_keyboard_load", 0x531dbb10, "45aa01ea"),
    ("menu_keyboard_store", 0x531dbd40, "b34302ea"),
    // The options of the native file transfer in playback.
    ("menu_transfer_count", 0x531d229c, "0180d3e5"),
    ("menu_transfer_text", 0x531d22e4, "b260f5e1"),
    ("menu_transfer_down", 0x531d3040, "0130d3e5"),
    ("menu_transfer_ok", 0x531d417c, "0c0093e9"),
    ("framing_update", 0x5317681c, "0dc0a0e1"),
    ("framing_exit", 0x53176de4, "0dc0a0e1"),
    ("framing_destroy", 0x53170b50, "0dc0a0e1"),
    ("framing_canvas", 0x53391b14, "0dc0a0e1"),
    ("framing_children", 0x53391be0, "500800eb"),
    ("framing_grid", 0x53177544, "9dd708ea"),
    ("framing_capture_request_hook", 0x535423f4, "0010d4e5"),
    ("picture_dng_origin", 0x535fb36c, "d9faffeb"),
    ("picture_dng_size", 0x535fb424, "dffaffeb"),
    ("framing_height_0", 0x536a2e48, "d33ea0e3"),
    ("framing_height_1", 0x536a2e34, "a93ea0e3"),
    ("framing_height_2", 0x536a2e20, "763ea0e3"),
    ("framing_height_3", 0x536a2e08, "383400e3"),
    ("framing_screennail_inset", 0x536a2f98, "2610a0e3"),
    ("framing_thumbnail_inset", 0x536a3050, "1010a0e3"),
    ("framing_width_0", 0x536a2d90, "d02401e3"),
    ("framing_width_1", 0x536a2d54, "b02001e3"),
    ("framing_width_2", 0x536a2d7c, "bb2ea0e3"),
    ("framing_width_3", 0x536a2d68, "1e2da0e3"),
    ("framing_narrow_height_3", 0x536a2d6c, "5a3ea0e3"),
    ("framing_narrow_screennail", 0x536a2fac, "2800a0e3"),
    ("framing_narrow_thumbnail", 0x536a306c, "b010c3e1"),
    ("framing_classify", 0x532b39b8, "0dfcffeb"),
    ("framing_image_aspect", 0x532b3cac, "50fbffea"),
    // RawDevelopmentModel: the BL of the initial aspect for a capture aspect
    // that GR III cannot develop, and the BL to ConvertToCommonPropertyAspectRatio
    // before the aspect goes to the pipeline.
    ("framing_develop_aspect", 0x53289b0c, "5ac7ffeb"),
    ("framing_develop_push", 0x53289ff4, "a4ffffeb"),
    ("framing_develop_size", 0x53289fac, "b6ffffeb"),
    // ResizeModel: `mov r0, r4` at the end of the size getter (r4 the size),
    // and the BL to the size setter in GetResizeResolution.
    ("framing_resize_source", 0x532d6684, "0400a0e1"),
    ("framing_resize_target", 0x532d5fb8, "557f0feb"),
    // The entry of the PlayDefs aspect of an image size (PlayJobEditResize,
    // PlaybackEditProcess::ConvertToAspectRatio).
    ("framing_play_aspect", 0x534a2874, "0dc0a0e1"),
    ("module_gamma_dirty", 0x536de1a8, "0e30d4e5"),
    ("picture_post", 0x536e4774, "e9ffffeb"),
    ("picture_encode_entry", 0x535047d4, "0dc0a0e1"),
    // PentaxMakernoteEntryDataSetter: the ImageTone call of tag 0x4f, then
    // the BL to the adjustments fill of tag 0x247 (handler 0x536078e8).
    ("picture_capture_tone", 0x53608080, "e1fdfeeb"),
    ("picture_capture_parameters", 0x536078f4, "3302ffeb"),
    // The movie maker note: the same two BLs in its own setter.
    ("picture_movie_tone", 0x5361c0cc, "ceadfeeb"),
    ("picture_movie_parameters", 0x5361bcc8, "3eb1feeb"),
    // The JPEG header setup (0x53603844 for a write, 0x53603aa4 for a rewrite):
    // the BL to the APP1 Exif setup (0x536036a8), which sets the APP7 offset
    // at writer +0x48.
    ("picture_jpeg_header", 0x53603898, "82ffffeb"),
    ("picture_jpeg_rewrite", 0x53603af0, "ecfeffeb"),
    // RawDevelopmentModel: the BL to the Image Control conversion of the start.
    ("picture_develop_tone", 0x53289bc8, "63fcffeb"),
    ("framing_level_threshold", 0x536ce194, "fe5ca0e3"),
    ("framing_level_mode", 0x536ce080, "0610a0e1"),
    // LiveViewController histogram update: the BL to the 256-to-128 bin copy.
    ("framing_histogram", 0x53170c28, "c5ed0feb"),
    // CORE.CROP: `mov r12, sp` after the first instruction of GetResolution
    // and of GetImageCrop, `mov r0, r4` after the copy of the capture
    // settings of a shot, `mov r12, sp` at the entry of ChangeCrop, and the BL to
    // GetCropModeIcon in the live-view crop badge update.
    ("crop_resolution", 0x536a2a34, "0dc0a0e1"),
    ("crop_shot", 0x53510834, "0400a0e1"),
    ("crop_button", 0x532271b8, "0dc0a0e1"),
    ("crop_badge", 0x53171968, "d0e204eb"),
    ("menu_scale_meters", 0x533931c8, "f41d00eb"),
    ("menu_scale_five", 0x533931e0, "ee1d00eb"),
    ("menu_scale_three", 0x533931ec, "eb1d00eb"),
    ("menu_scale_one", 0x533931f8, "e81d00eb"),
    ("menu_scale_tenth", 0x53393204, "e51d00eb"),
    ("menu_scale_update_entry", 0x53393aa8, "0dc0a0e1"),
    ("menu_string_text_entry", 0x53396f80, "ba3ed0e1"),
    ("crop_image_crop", 0x536a3180, "0dc0a0e1"),
    // The BLs to the live-view crop factor before the zoom of the live view.
    ("crop_live_0", 0x5343719c, "864d04eb"),
    ("crop_live_1", 0x53443630, "611c04eb"),
    ("crop_live_2", 0x53446d14, "a80e04eb"),
    ("crop_live_3", 0x53447140, "9d0d04eb"),
    // The entry (`mov r12, sp`) of the function that makes the live-view window.
    ("crop_window", 0x5366632c, "0dc0a0e1"),
    // The Image Control list of a RAW development: the entries of
    // GetListItemCount, the row category and value of RawDevelopmentModel, the
    // row fill, IsCurrentValue, the Image Control choice, SetupScrollListView,
    // and the Fn test; the BL to the model restore in Restore; the BLs to the
    // Image Control label in UpdateSubTitle of the list and of
    // RawDevelopmentTopController; the BL to the Image Control icon of its rows.
    ("menu_develop_count", 0x53189ca0, "0dc0a0e1"),
    ("menu_develop_category", 0x532834d0, "0530d0e5"),
    ("menu_develop_value", 0x532834f0, "0dc0a0e1"),
    ("menu_develop_row", 0x5318a480, "0dc0a0e1"),
    ("menu_develop_current", 0x5318abe0, "0dc0a0e1"),
    ("menu_develop_decide", 0x5318a6d0, "0dc0a0e1"),
    ("menu_develop_open", 0x5318b524, "0dc0a0e1"),
    ("menu_develop_fn", 0x5318b0e8, "0dc0a0e1"),
    ("menu_develop_restore", 0x5318add4, "4ef903eb"),
    ("menu_develop_list_text", 0x5318b460, "63f703eb"),
    ("menu_develop_top_text", 0x53186778, "9d0a04eb"),
    ("menu_develop_top_icon", 0x531869c8, "f60904eb"),
    // The aspect list of a RAW development: the entries of the row value of
    // RawDevelopmentModel and of the aspect choice; the BL to the model
    // restore in Restore; the BLs to the aspect label in UpdateSubTitle of the
    // list and of RawDevelopmentTopController; the BL to the aspect icon of its
    // rows.
    ("menu_develop_aspect_value", 0x532833e4, "0530d0e5"),
    ("menu_develop_aspect_decide", 0x5318a61c, "0dc0a0e1"),
    ("menu_develop_aspect_restore", 0x5318ada4, "9efc03eb"),
    ("menu_develop_aspect_list_text", 0x5318b3f4, "cffa03eb"),
    ("menu_develop_aspect_top_text", 0x531867c0, "dc0d04eb"),
    ("menu_develop_aspect_top_icon", 0x53186a1c, "360d04eb"),
    // RawDevelopmentTopController: the BL to the list setup and to the row
    // count, the end test of the setup loop of the rows, the BLs to the
    // highlighted row in the decide, subtitle, and row name methods, the BLs
    // to a row view in the fill of the rows, the branch at its end, and the
    // defaults of the decide, row name, and subtitle switches.
    ("menu_develop_top_cells", 0x53185b5c, "ab3a08eb"),
    ("menu_develop_top_count", 0x53185c48, "8f3c08eb"),
    ("menu_develop_top_setup", 0x53185ca4, "090054e3"),
    ("menu_develop_top_index_0", 0x53185fcc, "133a08eb"),
    ("menu_develop_top_index_1", 0x53186690, "623808eb"),
    ("menu_develop_top_index_2", 0x53186d24, "bd3608eb"),
    ("menu_develop_top_view_0", 0x5318691c, "8d3708eb"),
    ("menu_develop_top_view_1", 0x53186a44, "433708eb"),
    ("menu_develop_top_view_2", 0x53186ac8, "223708eb"),
    ("menu_develop_top_fill", 0x53186b08, "4fffffea"),
    ("menu_develop_top_decide", 0x53185fd8, "5c0000ea"),
    ("menu_develop_top_name", 0x53186d30, "1a0000ea"),
    ("menu_develop_top_value", 0x5318669c, "4e0000ea"),
    // DigitalFilterProcess SetEffectParameter (0x5350304c), and its stage
    // gate (0x535131c0, plan +0x24).
    ("grain_particle", 0x535031b0, "9537d5e5"),
    ("grain_gate", 0x5351361c, "e7feffeb"),
    // The granulation (0x5367ad3c): the BL to its noise fill (0x5368a92c).
    ("grain_fill", 0x5367ae14, "c43e00eb"),
    // The granulation (0x5367ad3c): the first test of its amplitude choice.
    ("grain_amplitude", 0x5367ae28, "020055e3"),
    ("menu_parameter_get_9", 0x532c295c, "0dc0a0e1"),
    ("menu_parameter_set_9", 0x532c0700, "0dc0a0e1"),
    ("menu_parameter_row_9", 0x532ac9a4, "f9750aeb"),
    // The slider setups of the rows of ImageControlDetailController: the call
    // to the native default of the type (Saturation 0x531acfec to Clarity
    // 0x531ae6d8, Toning 0x531adb2c), the call of the Toning setup to
    // FW_SLIDER_INIT, and the end of the Toning row text 0x532ac988.
    ("menu_parameter_mark_0", 0x531ad020, "305904eb"),
    ("menu_parameter_mark_1", 0x531ad160, "7b5a04eb"),
    ("menu_parameter_mark_2", 0x531ad2a0, "c65b04eb"),
    ("menu_parameter_mark_3", 0x531ad3e0, "595d04eb"),
    ("menu_parameter_mark_4", 0x531ad520, "ec5e04eb"),
    ("menu_parameter_mark_5", 0x531ad660, "7f6004eb"),
    ("menu_parameter_mark_6", 0x531ad7a0, "126204eb"),
    ("menu_parameter_mark_7", 0x531ae5cc, "806904eb"),
    ("menu_parameter_mark_8", 0x531ae70c, "136b04eb"),
    ("menu_parameter_mark_9", 0x531adb60, "b46404eb"),
    ("menu_parameter_toning_init", 0x531adbac, "78c507eb"),
    ("menu_parameter_toning_text", 0x532ac9bc, "b8ffffea"),
    // The parameter page of a RAW development: the call of its kinds method
    // to the base kind of a type, the calls to the native default in the
    // slider setups of its rows (Saturation 0x5318e618 to Clarity
    // 0x5318fd28, Toning 0x5318f158), the call of the Toning setup to
    // FW_SLIDER_INIT, the entry of the model setter of Toning, and the call
    // of the Toning row text to the native text of a value.
    ("menu_develop_kinds", 0x5318dfd4, "b1ffffeb"),
    ("menu_develop_mark_0", 0x5318e64c, "d2d803eb"),
    ("menu_develop_mark_1", 0x5318e78c, "8cd803eb"),
    ("menu_develop_mark_2", 0x5318e8cc, "46d803eb"),
    ("menu_develop_mark_3", 0x5318ea0c, "00d803eb"),
    ("menu_develop_mark_4", 0x5318eb4c, "bad703eb"),
    ("menu_develop_mark_5", 0x5318ec8c, "74d703eb"),
    ("menu_develop_mark_6", 0x5318edcc, "2ed703eb"),
    ("menu_develop_mark_7", 0x5318fc1c, "15d403eb"),
    ("menu_develop_mark_8", 0x5318fd5c, "cfd303eb"),
    ("menu_develop_mark_9", 0x5318f18c, "5cd603eb"),
    ("menu_develop_toning_init", 0x5318f1d8, "ed3f08eb"),
    ("menu_develop_toning_set", 0x53287980, "04e02de5"),
    ("menu_develop_toning_text", 0x53190c8c, "046f04eb"),
    // Partial Color on the parameter page of the development: the reads of its
    // row table 0x53b3476c (in 0x53190264, 0x5319062c, 0x53191054,
    // 0x53191160, 0x53191258, two in 0x53191474, 0x53191814, 0x53191994,
    // 0x53191d14, 0x53192160, and two in 0x53192204), the entries of the model getter and
    // setter of the filter and of the map of a filter value to a level
    // (0x5318dc5c), the load of the value of a level before the call of the
    // setter, the calls of the filter row setup 0x5318f518 to the native
    // default and to FW_SLIDER_INIT, and the call of the filter row text
    // 0x531913f0 to the native text of a value.
    ("menu_develop_rows_0", 0x53190298, "823193e7"),
    ("menu_develop_rows_1", 0x53190670, "833192e7"),
    ("menu_develop_rows_2", 0x5319108c, "823183e0"),
    ("menu_develop_rows_3", 0x53191198, "823183e0"),
    ("menu_develop_rows_4", 0x53191290, "823193e7"),
    ("menu_develop_rows_5", 0x531914a0, "821183e0"),
    ("menu_develop_rows_6", 0x531914a4, "825193e7"),
    ("menu_develop_rows_7", 0x53191860, "823193e7"),
    ("menu_develop_rows_8", 0x531919c8, "823193e7"),
    ("menu_develop_rows_9", 0x53191d68, "823193e7"),
    ("menu_develop_rows_10", 0x531921dc, "823183e0"),
    ("menu_develop_rows_11", 0x53192288, "823193e7"),
    ("menu_develop_rows_12", 0x53192300, "823193e7"),
    ("menu_develop_get_10", 0x53284168, "8210d0e5"),
    ("menu_develop_set_10", 0x532880d0, "04e02de5"),
    ("menu_develop_keep_level", 0x5318dc5c, "0dc0a0e1"),
    ("menu_develop_keep_value", 0x53191f10, "0510d0e7"),
    ("menu_develop_mark_10", 0x5318f55c, "86d503eb"),
    ("menu_develop_filter_init", 0x5318f5bc, "f43e08eb"),
    ("menu_develop_filter_text", 0x5319143c, "a8ffffeb"),
    // The Filter Effect row of ImageControlDetailController: the model
    // setter of the filter (0x532c0b3c), the BL of the current slider value
    // to the model getter (0x532c1ac0), the slider setup (0x531adeec): its
    // call to the native default (0x532c7520) and to FW_SLIDER_INIT, and the
    // branch of the row text (0x532acb50) to the native text of a value
    // (0x532acaa0).
    ("menu_parameter_set_10", 0x532c0b3c, "0dc0a0e1"),
    ("menu_parameter_row_10", 0x531b0534, "614504eb"),
    ("menu_parameter_mark_10", 0x531adf20, "7e6504eb"),
    ("menu_parameter_filter_init", 0x531adf6c, "88c407eb"),
    ("menu_parameter_filter_text", 0x532acb84, "c5ffffea"),
    // The reads of the row table of the page (0x53b3488c): the flags of a
    // row (0x531afa10), the count of the rows (0x531afab8), the rows at the
    // page start (0x531aff84), and the kind of a row (0x531b01d0).
    ("menu_parameter_rows_0", 0x531afa30, "82219ce7"),
    ("menu_parameter_rows_1", 0x531afadc, "823183e0"),
    ("menu_parameter_rows_2", 0x531affb4, "83719ce7"),
    ("menu_parameter_rows_3", 0x531b0200, "823193e7"),
    // The map of a value to a level after the read of the current value, and
    // the load of the value of a level before the call of the model setter.
    ("menu_parameter_keep_level", 0x531b0538, "9af0ffeb"),
    ("menu_parameter_keep_value", 0x531b0d60, "0610d3e7"),
    // The entry of the apply of a dial position, which each App event of the
    // dial reaches.
    ("menu_dial", 0x532241a8, "0dc0a0e1"),
    // The entry of the save of a box (FW_BOX_SAVE), which the native Save
    // Settings and the core call.
    ("menu_dial_save", 0x5324b760, "070051e3"),
    // The BL to the R2Y stripe send of StillMake, and the instruction after
    // the resize of BackResize.
    ("canvas_r2y", 0x53501f98, "62a706eb"),
    ("canvas_resize", 0x534ff458, "28201be5"),
    // The BLs of DigitalFilterProcess to the filter step of Shading and
    // Clarity (0x53680dbc).
    ("canvas_filter_0", 0x535033e8, "73f605eb"),
    ("canvas_filter_1", 0x53503ab4, "c0f405eb"),
    ("menu_battery_mode", 0x5317202c, "030053e3"),
    ("menu_battery_icon", 0x532abce0, "010051e3"),
    ("menu_goodbye", 0x5322e4c8, "01119ce7"),
    ("menu_goodbye_text_0", 0x5319ee58, "0dc0a0e1"),
    ("menu_goodbye_text_1", 0x5319ef2c, "0dc0a0e1"),
    // The DNG writer: the add of the Copyright entry to IFD0.
    ("picture_dng_xmp", 0x535f8ba0, "981208e3"),
    // The BL of the DNG writer to its layout, once for each DNG.
    ("picture_dng_layout", 0x535faa90, "33ffffeb"),
    // The tag setter of the DNG writer: its first instruction.
    ("picture_dng_set", 0x535fb17c, "0dc0a0e1"),
    // The BL of the JPEG writer to the layout of its Exif segment.
    ("picture_exif_prepare", 0x53602014, "58ffffeb"),
    // The BL of the Exif setter of the JPEG writer to the base setter.
    ("picture_exif_version", 0x535ff9f0, "63d9ffeb"),
    // The DNG writer: `movw r1, #0x9204` of the ExposureBiasValue entry.
    ("picture_dng_offset", 0x535f96c4, "041209e3"),
    // The end test of the list of sizes that the camera resizes for a phone.
    ("picture_transfer_size", 0x5359d4d4, "000052e3"),
    // The AF (runtime/focus.h): the store of the AF state, the junction of
    // ApplySnapDistance, the branch past the root of the margin, the MOVTs of
    // the AF tables, and the drive choices.
    ("focus_state", 0x532aea30, "0000c3e5"),
    ("focus_snap", 0x532af420, "0500a0e1"),
    ("focus_margin", 0x5340c5f0, "0800008a"),
    ("focus_base", 0x5340c59c, "c10345e3"),
    ("focus_falls_0", 0x5340dcc0, "c13345e3"),
    ("focus_floor_0", 0x5340c458, "c12345e3"),
    ("focus_floor_1", 0x5340c520, "c12345e3"),
    ("focus_level", 0x533f4b10, "0330a083"),
    ("focus_afc", 0x533f7118, "0130a013"),
    // The key map of the shooting screen: the BLs that run the commands of the
    // release of Up (code 28), of the rear dial (codes 24 and 25), and of the
    // press of Up (code 26).
    ("snap_dial_up", 0x5320d684, "b94d02eb"),
    ("snap_dial_plus", 0x5320d8c4, "294d02eb"),
    ("snap_dial_minus", 0x5320d834, "4d4d02eb"),
    ("snap_dial_press", 0x5320d7a4, "714d02eb"),
    // LiveViewController: the BLs to the state of the Snap adjustment, and to
    // the icons of the dials that change the aperture, the shutter speed, and
    // the exposure compensation.
    ("snap_dial_mark", 0x5317172c, "2bcb04eb"),
    ("snap_dial_text", 0x53171838, "e8ca04eb"),
    ("snap_dial_aperture", 0x53173a30, "12dd04eb"),
    ("snap_dial_speed", 0x53173850, "57dc04eb"),
    ("snap_dial_exposure", 0x53173e68, "bcdd04eb"),
    // AeModel: the BL of the command of the ISO button to the state of the ISO
    // setting.
    ("snap_dial_iso", 0x5322412c, "317f00eb"),
    // CORE.FLASH_RANGE: the BL to the exposure program of a shot.
    ("flash_gf2_program", 0x53483634, "50feffeb"),
    // CORE.FLASH_AMBIENT and CORE.FLASH_SLOWEST: the BL of the program to
    // the plan of the GF-2 Flash Mode.
    ("flash_gf2", 0x534831a0, "661800eb"),
    // CORE.FLASH_GN, CORE.FLASH_COMP, and CORE.FLASH_MODE: the BL of that
    // plan to the getter of the subject distance.
    ("flash_gf2_distance", 0x534893cc, "2c2300eb"),
    // CORE.EXPPRV: the BLs of the auto exposure of the live view to the
    // getter of the exposure program, then to the getter of the exposure bias.
    ("exposure_program_0", 0x5346f238, "328800eb"),
    ("exposure_program_1", 0x5347123c, "318000eb"),
    ("exposure_program_2", 0x53472420, "b87b00eb"),
    ("exposure_bias", 0x53471220, "e98100eb"),
];

const CONTEXTS: &[(u32, &str)] = &[
    (0x536dc124, "abfdffeb"),
    // The instructions that module_processing replaces. Its stock path in
    // runtime/processing.S does the same with literal words for the addresses.
    (
        0x536dc28c,
        "940d08e3f0cc08e3010545e301c545e37b9f86e201e190e74c0e08e3010545e3",
    ),
    (0x536dc688, "943196e5903084e58b4e00eb"),
    (0x536de1a8, "0e30d4e5"),
    (0x536e8694, "9b30d4e5"),
    (0x536e87c4, "891900eb"),
    // Gamma stage frame, the end of its custom-curve path (table-build flag and
    // GAMMA_BUILT), and its epilogue, which the curve cache relies on.
    (
        0x536e8660,
        "0dc0a0e17c3705e3f0df2de9053445e304b04ce22cd04de20140a0e14c300be5003093e548100be530300be544000be5",
    ),
    (0x536e89cc, "44301be5034a83e20130a0e30a32c4e50030a0e3303284e5"),
    (0x536e8780, "28d04be2f0af9de8"),
    // LiveViewController's Image Control widget: load native type, map, assign.
    (
        0x531710bc,
        "e83494e5001ad3e597e204eb0040a0e10500a0e10410a0e131a608eb",
    ),
];

const INSTRUCTION_PATCHES: &[InstructionPatch] = &[
    // ImageTone extraction stores 0x10000 | (tag - 0x100) instead of 0 for
    // non-native tags, so playback can match a GRKit code. Native getters still
    // accept only 1..12.
    (0x535c251c, "0020a083", "01288083"),
];

/// Data and single-instruction changes that let capture use the hidden GR IV
/// aspect ids 1 (4:3) and 2 (16:9) while the live view stays 3:2. GR III
/// implements only live-view modes 0 (3:2) and 3 (1:1).
const FRAMING_PATCHES: &[InstructionPatch] = &[
    // Live-view mode table for capture ids 1, 2, 3 (read at 0x53669424): 0, 0, 3.
    (0x53d553c8, "02010300", "00000300"),
    // Second mode lookup at 0x53437170: `bhi` -> `bne`, so only id 3 reads its
    // table. Without it the live view times out after a 4:3 or 16:9 capture.
    (0x534371d8, "1500008a", "1500001a"),
    // Pipeline row 0x536a3200: return row 0 for ids 1 and 2 without the
    // ModelDefs.cpp:115 assertion, as the stock fallback does.
    (0x536a3228, "f83b0ae3", "080000ea"),
    // AF and touch image rectangle 0x535ee890: ids 1 and 2 use the 3:2
    // rectangle. Stock writes zeros for id 2 and leaves id 1 stale.
    (0x535ee8b4, "0c00000a", "0300000a"),
    (0x535ee8c0, "000052e3", "020052e1"),
];

/// The startup literals for the `.data` copy: source, destination, and size.
/// Source plus size is the end of the RTOS image.
const GUARDS: &[(u32, &str)] = &[(0x53000450, "40b507540000005580a00300")];
