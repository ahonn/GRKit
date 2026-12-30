//! GR IV and GR IV HDF 1.21, and GR IV Monochrome 1.11, which has the same
//! firmware file. Its addresses come from 1.20 through the code that uses
//! them; not tested on a camera.

use super::{gr4, Download, ImageControl, Source, Target};
use crate::components::{InstructionPatch, Layout, Site};

pub const TARGET: Target = Target {
    name: "gr4-1.21",
    family: &gr4::FAMILY,
    firmware: "GR IV 1.21",
    firmware_sha256: "bf4d6c35f6da1c16ed5f2943af570eab8fef326f7501a2b3ce5413fa55ec5c99",
    decoded_sha256: "38352e38a626e14f599cb3df740b115b515a05a3c6bf45de55fb70b06bdd0bdf",
    download: Download {
        zip: "gr4_v121.zip",
        zip_sha256: "ace9fc65f6e4fa3b1096d590ba4bddad4f4814e075a4d85a973cb943f166da73",
        file: "fwdc248b.bin",
        source: Source::Ricoh,
    },
    identities: &[0x0c0a1501],
    data_start: 0x55000000,
    data_source: 0x543b4900,
    data_size: 0x58500,
    array_table: 0x553b5bd4,
    array_count: 0x553b47c0,
    heap_min: 0x55839014,
    heap_end: 0x60000000,
    english_slot: 0x5500211c,
    // The drawer of the icon manager singleton (0x55083028 + 0x10).
    pixel_base_slot: 0x55083038,
    pixel_base_indirect: true,
    native_tone_page: Some(0x81),
    model_record: Some((0x553a2558, 0x19)),
    layout: &LAYOUT,
    image_control: Some(&IMAGE_CONTROL),
    // As on 1.11: the settings domain follows the vtable of the capture
    // property singleton, and the icon drawer is +0x10 in the icon manager.
    relocation_bases: &[(0x5537b2a8, 0x5537b2a4), (0x55083038, 0x55083028)],
    site_windows: &[],
};

/// The tables and types of 1.20.
pub const IMAGE_CONTROL: ImageControl = ImageControl {
    tables: [0x55054800, 0x55054554, 0x55053ce4],
    table_bytes: 456,
    record: 0x5501bd58,
    coefficients: 0x54081d0c,
    record_tail: [0x54081d94, 0x54081f2c, 0x54081fe4, 0x540819c0],
    base_gamma: 0x540b6fc0,
    settings_domain: 0x5537b2a8,
    settings_type: 0x79c,
    type_count: 33,
};

/// The tail after the decoded RTOS image (0x5440ce00), with the regions of
/// 1.11.
pub const LAYOUT: Layout = Layout {
    define: "-DGRKIT_TARGET_GR4_121",
    tail: 0x5440d000,
    contexts: CONTEXTS,
    sites: SITES,
    instruction_patches: INSTRUCTION_PATCHES,
    framing_patches: FRAMING_PATCHES,
    guards: GUARDS,
};

const SITES: &[Site] = &[
    ("module_parameters", 0x5393bfd8, "c4f9ffeb"),
    ("module_processing", 0x5393c530, "0a10a0e1"),
    ("module_record", 0x5393c53c, "080084e5"),
    ("module_multiaxial", 0x5393c54c, "0c0084e5"),
    ("module_packet", 0x5393c43c, "903084e5"),
    ("module_gamma_flag", 0x53947718, "9b10d1e5"),
    ("module_gamma_curves", 0x53947b24, "ad1a00eb"),
    ("menu_native_touch_0", 0x531c1518, "fc31d0e5"),
    ("menu_native_touch_1", 0x531c152c, "fc31d0e5"),
    ("menu_native_touch_2", 0x531c1540, "fc31d0e5"),
    ("menu_native_touch_3", 0x531c1554, "fc31d0e5"),
    ("menu_native_touch_4", 0x531c1568, "fc31d0e5"),
    ("menu_destroy", 0x531bbd04, "0dc0a0e1"),
    ("menu_refresh", 0x531c0f08, "0dc0a0e1"),
    ("menu_event", 0x531c1374, "b030d1e1"),
    ("menu_exit", 0x531c10c0, "fc11d0e5"),
    ("menu_changed", 0x531c0ecc, "0dc0a0e1"),
    ("menu_apply", 0x531c0a14, "0dc0a0e1"),
    ("menu_text_measure", 0x535966f0, "077193e7"),
    ("menu_text_draw", 0x53597100, "073193e7"),
    ("menu_tick_type", 0x531bf86c, "13feffeb"),
    ("menu_native_adj_apply", 0x531bc918, "0dc0a0e1"),
    ("menu_native_dialog_apply", 0x531c73d4, "0dc0a0e1"),
    ("menu_native_page_event", 0x531c7e9c, "0dc0a0e1"),
    ("menu_native_page_exit", 0x531c6af8, "0dc0a0e1"),
    ("menu_icon_lookup", 0x5323fda8, "0dc0a0e1"),
    // As on 1.20, an immediate limit (NATIVE_ICON_LIMIT).
    ("menu_icon_limit", 0x5324066c, "b10f57e3"),
    ("menu_icon_entry", 0x5324070c, "073190e7"),
    ("menu_viewfinder_icon", 0x531891b8, "7d7808eb"),
    ("menu_playback_icon", 0x53192918, "099008eb"),
    ("menu_playback_detail", 0x533b783c, "15f0ffeb"),
    ("menu_parameter_start", 0x531cd4b0, "0dc0a0e1"),
    ("menu_parameter_kinds", 0x531cd528, "c5ecffeb"),
    ("menu_parameter_snapshot_0", 0x531cd4f4, "af0d08eb"),
    ("menu_parameter_snapshot_1", 0x531cd560, "940d08eb"),
    ("menu_parameter_event", 0x531cd340, "b030d1e1"),
    ("menu_parameter_get_0", 0x533c8008, "0dc0a0e1"),
    ("menu_parameter_get_1", 0x533c86f0, "0dc0a0e1"),
    ("menu_parameter_get_2", 0x533c8dd8, "0dc0a0e1"),
    ("menu_parameter_get_3", 0x533c98f0, "0dc0a0e1"),
    ("menu_parameter_get_4", 0x533ca368, "0dc0a0e1"),
    ("menu_parameter_get_5", 0x533cade0, "0dc0a0e1"),
    ("menu_parameter_get_6", 0x533cb858, "0dc0a0e1"),
    ("menu_parameter_get_7", 0x533ce050, "0dc0a0e1"),
    ("menu_parameter_get_8", 0x533ceac8, "0dc0a0e1"),
    ("menu_parameter_set_0", 0x533c75b4, "0dc0a0e1"),
    ("menu_parameter_set_1", 0x533c7604, "0dc0a0e1"),
    ("menu_parameter_set_2", 0x533c7654, "0dc0a0e1"),
    ("menu_parameter_set_3", 0x533c76a4, "0dc0a0e1"),
    ("menu_parameter_set_4", 0x533c76f4, "0dc0a0e1"),
    ("menu_parameter_set_5", 0x533c7744, "0dc0a0e1"),
    ("menu_parameter_set_6", 0x533c7794, "0dc0a0e1"),
    ("menu_parameter_set_7", 0x533c7a14, "0dc0a0e1"),
    ("menu_parameter_set_8", 0x533c7a64, "0dc0a0e1"),
    ("menu_parameter_row_0", 0x533aa610, "9f4d0feb"),
    ("menu_parameter_row_1", 0x533aa72c, "694d0feb"),
    ("menu_parameter_row_2", 0x533aa848, "334d0feb"),
    ("menu_parameter_row_3", 0x533aa964, "fd4c0feb"),
    ("menu_parameter_row_4", 0x533aaa80, "c74c0feb"),
    ("menu_parameter_row_5", 0x533aab9c, "914c0feb"),
    ("menu_parameter_row_6", 0x533aacb8, "5b4c0feb"),
    ("menu_parameter_row_7", 0x533ab3b8, "344b0feb"),
    ("menu_parameter_row_8", 0x533ab4d4, "fe4a0feb"),
    ("menu_settings_change", 0x5318408c, "0dc0a0e1"),
    ("menu_info_update", 0x531fe920, "0dc0a0e1"),
    ("menu_tab_next", 0x531b4c94, "0dc0a0e1"),
    ("menu_tab_prev", 0x531b4d74, "0dc0a0e1"),
    ("menu_tab_tap", 0x531b50f4, "b021d0e5"),
    ("menu_tab_strip", 0x531b4708, "0dc0a0e1"),
    ("menu_tab_store", 0x531b43c0, "e8ffffeb"),
    ("menu_tab_enter", 0x531b4fc0, "98fcffeb"),
    ("menu_timer_dispatch", 0x53261a98, "402090e5"),
    ("menu_check_factory", 0x531871bc, "2e3100e3"),
    ("menu_check_lines", 0x531d8e00, "cded0eeb"),
    ("menu_check_dot", 0x531dcb08, "89070feb"),
    ("menu_settings_kinds_r3_0", 0x531e40c0, "dd3345e3"),
    ("menu_settings_kinds_r2", 0x531e4128, "dd2345e3"),
    ("menu_settings_kinds_r8", 0x531e4498, "dd8345e3"),
    ("menu_settings_kinds_r5", 0x531e46c0, "dd5345e3"),
    ("menu_settings_kinds_r3_1", 0x531e4794, "dd3345e3"),
    ("menu_settings_build", 0x531e4454, "1cc04be5"),
    ("menu_settings_hide_first", 0x531e44e8, "040057e3"),
    ("menu_settings_hide_next", 0x531e450c, "040054e3"),
    ("menu_settings_row_kind", 0x531e4604, "031198e7"),
    ("menu_settings_label", 0x531e45e8, "b810d3e1"),
    ("menu_settings_open", 0x531e413c, "145092e5"),
    ("menu_settings_count_0", 0x531d12c0, "0600a0e3"),
    ("menu_settings_draw_0", 0x531d3b80, "0dc0a0e1"),
    ("menu_settings_apply_0", 0x531d58f0, "0dc0a0e1"),
    ("menu_settings_current_0", 0x531d730c, "0dc0a0e1"),
    ("menu_settings_count_1", 0x531d12c8, "0200a0e3"),
    ("menu_settings_draw_1", 0x531d3bc4, "0dc0a0e1"),
    ("menu_settings_apply_1", 0x531d5920, "0dc0a0e1"),
    ("menu_settings_current_1", 0x531d7340, "0dc0a0e1"),
    ("menu_settings_count_2", 0x531d12d0, "0200a0e3"),
    ("menu_settings_draw_2", 0x531d3c08, "0dc0a0e1"),
    ("menu_settings_apply_2", 0x531d5950, "0dc0a0e1"),
    ("menu_settings_current_2", 0x531d7374, "0dc0a0e1"),
    ("menu_settings_count_3", 0x531d12d8, "0400a0e3"),
    ("menu_settings_draw_3", 0x531d3c4c, "0dc0a0e1"),
    ("menu_settings_apply_3", 0x531d5980, "0dc0a0e1"),
    ("menu_settings_current_3", 0x531d73a8, "0dc0a0e1"),
    ("menu_settings_count_4", 0x531d12e0, "0200a0e3"),
    ("menu_settings_draw_4", 0x531d3c90, "0dc0a0e1"),
    ("menu_settings_apply_4", 0x531d59b0, "0dc0a0e1"),
    ("menu_settings_current_4", 0x531d73dc, "0dc0a0e1"),
    // SoftwareKeyboardController: the entry of its text length method, then
    // the tail calls of its copyright text load and store to the settings
    // getter (0x5329f5e4) and setter (0x53341a58).
    ("menu_keyboard_length", 0x531f90a8, "0dc0a0e1"),
    ("menu_keyboard_load", 0x531f9ca0, "4f9602ea"),
    ("menu_keyboard_store", 0x531f9f04, "d31e05ea"),
    // The options of the native file transfer in playback.
    ("menu_transfer_count", 0x531f1d80, "0180d3e5"),
    ("menu_transfer_text", 0x531f1dc4, "b260f5e1"),
    ("menu_transfer_down", 0x531f2a9c, "0130d3e5"),
    ("menu_transfer_ok", 0x531f35a0, "0c0093e9"),
    // The end of the wireless LAN on the shooting screen.
    ("menu_wlan_ends", 0x533878f0, "0dc0a0e1"),
    ("framing_update", 0x5318f580, "0dc0a0e1"),
    ("framing_exit", 0x5318fbb4, "0dc0a0e1"),
    ("framing_destroy", 0x53188c08, "0dc0a0e1"),
    ("framing_canvas", 0x535919d4, "0dc0a0e1"),
    ("framing_children", 0x53591aa0, "6b0800eb"),
    ("framing_grid", 0x531902fc, "ea7410ea"),
    ("framing_capture_request_hook", 0x537753d4, "0010d4e5"),
    // The live-view mode function (0x538b4d70) and the mode check (0x53664d4c).
    ("framing_live_mode", 0x538b4d88, "1826fbeb"),
    ("framing_live_check", 0x53664d64, "216604eb"),
    ("picture_dng_origin", 0x5382b4c0, "dafaffeb"),
    ("picture_dng_size", 0x5382b578, "e0faffeb"),
    ("framing_height_0", 0x538f85b8, "983d00e3"),
    ("framing_height_1", 0x538f85a4, "ae3ea0e3"),
    ("framing_height_2", 0x538f858c, "7b3ea0e3"),
    ("framing_height_3", 0x538f8578, "383400e3"),
    ("framing_screennail_inset", 0x538f86bc, "2610a0e3"),
    ("framing_thumbnail_inset", 0x538f8774, "1010a0e3"),
    ("framing_width_0", 0x538f84e8, "562da0e3"),
    ("framing_width_1", 0x538f84d4, "302101e3"),
    ("framing_width_2", 0x538f84c0, "c32ea0e3"),
    ("framing_width_3", 0x538f84ac, "1e2da0e3"),
    ("framing_narrow_height_3", 0x538f84b0, "5a3ea0e3"),
    ("framing_narrow_screennail", 0x538f86d0, "2800a0e3"),
    ("framing_narrow_thumbnail", 0x538f8790, "b010c3e1"),
    ("framing_classify", 0x533b28e4, "67fcffeb"),
    ("framing_image_aspect", 0x533b2cec, "65fbffea"),
    ("framing_develop_aspect", 0x5338433c, "57ffffeb"),
    ("framing_develop_push", 0x533845b4, "96ffffeb"),
    ("framing_develop_size", 0x53384568, "a9ffffeb"),
    ("framing_resize_source", 0x533ec5c0, "0400a0e1"),
    ("framing_resize_target", 0x533ebe70, "d19a14eb"),
    ("framing_play_aspect", 0x536bb7b4, "0dc0a0e1"),
    ("module_gamma_dirty", 0x5393d4c4, "0e30d4e5"),
    ("picture_post", 0x53943a5c, "e9ffffeb"),
    ("picture_encode_entry", 0x53728860, "0dc0a0e1"),
    // The ImageTone call of the maker-note setter, then the adjustments fill
    // of tag 0x247 (handler 0x53837b4c).
    ("picture_capture_tone", 0x538382dc, "6336ffeb"),
    ("picture_capture_parameters", 0x53837b58, "b33affeb"),
    // The movie maker note: the same two BLs in its own setter.
    ("picture_movie_tone", 0x5384c47c, "fbe5feeb"),
    ("picture_movie_parameters", 0x5384c520, "41e8feeb"),
    // The JPEG header setup (0x53833a74 for a write, 0x53833cd4 for a rewrite):
    // the BL to the APP1 Exif setup (0x538338d8), which sets the APP7 offset
    // at writer +0x48.
    ("picture_jpeg_header", 0x53833ac8, "82ffffeb"),
    ("picture_jpeg_rewrite", 0x53833d20, "ecfeffeb"),
    ("picture_develop_tone", 0x533843f8, "b6faffeb"),
    ("framing_level_threshold", 0x5392c70c, "fe5ca0e3"),
    ("framing_level_mode", 0x5392c5f8, "0610a0e1"),
    // LiveViewController histogram update: the BL to the 256-to-128 bin copy.
    ("framing_histogram", 0x53188cbc, "546418eb"),
    // CORE.CROP: `mov r12, sp` after the first instruction of GetResolution,
    // `mov r1, r5` after the copy of the capture settings of a shot,
    // `mov r12, sp` at the entry of ChangeCrop, and the BL to GetCropModeIcon
    // in the live-view crop badge update.
    ("crop_resolution", 0x538f81bc, "0dc0a0e1"),
    ("crop_shot", 0x53736950, "0510a0e1"),
    ("crop_button", 0x5325d378, "0dc0a0e1"),
    ("crop_badge", 0x53189ab4, "0b7a08eb"),
    ("menu_scale_meters", 0x53593088, "671e00eb"),
    ("menu_scale_five", 0x535930a0, "611e00eb"),
    ("menu_scale_three", 0x535930ac, "5e1e00eb"),
    ("menu_scale_one", 0x535930b8, "5b1e00eb"),
    ("menu_scale_tenth", 0x535930c4, "581e00eb"),
    ("menu_scale_update_entry", 0x53593968, "0dc0a0e1"),
    ("menu_string_text_entry", 0x53596f7c, "ba3ed0e1"),
    ("crop_queue_start", 0x5374a87c, "dd32c5e5"),
    ("crop_queue_post", 0x5374c30c, "0dc0a0e1"),
    ("crop_queue_release", 0x53740f00, "0400a0e1"),
    // The BLs to the live-view crop factor before the zoom of the live view.
    ("crop_live_0", 0x53653740, "bbab04eb"),
    ("crop_live_1", 0x53659524, "429404eb"),
    ("crop_live_2", 0x5365d270, "ef8404eb"),
    ("crop_live_3", 0x53660ba0, "a37604eb"),
    ("crop_live_4", 0x53664e20, "036604eb"),
    // The entry (`mov r12, sp`) of the function that makes the live-view window.
    ("crop_window", 0x538afc70, "0dc0a0e1"),
    ("menu_develop_count", 0x531a2bcc, "0dc0a0e1"),
    ("menu_develop_category", 0x5337a6b4, "0530d0e5"),
    ("menu_develop_value", 0x5337a6e4, "0dc0a0e1"),
    ("menu_develop_row", 0x531a33b4, "0dc0a0e1"),
    ("menu_develop_current", 0x531a3b14, "0dc0a0e1"),
    ("menu_develop_decide", 0x531a3604, "0dc0a0e1"),
    ("menu_develop_open", 0x531a448c, "0dc0a0e1"),
    ("menu_develop_fn", 0x531a4050, "0dc0a0e1"),
    ("menu_develop_restore", 0x531a3d08, "a87e07eb"),
    ("menu_develop_list_text", 0x531a43c8, "ac7c07eb"),
    ("menu_develop_top_text", 0x5319fc20, "968e07eb"),
    ("menu_develop_top_icon", 0x5319fed4, "d68d07eb"),
    // The aspect list of a RAW development: the entries of the row value of
    // RawDevelopmentModel and of the aspect choice; the BL to the model
    // restore in Restore; the BLs to the aspect label in UpdateSubTitle of the
    // list and of RawDevelopmentTopController; the BL to the aspect icon of its
    // rows.
    ("menu_develop_aspect_value", 0x5337a540, "0dc0a0e1"),
    ("menu_develop_aspect_decide", 0x531a3550, "0dc0a0e1"),
    ("menu_develop_aspect_restore", 0x531a3cd8, "448207eb"),
    ("menu_develop_aspect_list_text", 0x531a435c, "638007eb"),
    ("menu_develop_aspect_top_text", 0x5319fc68, "209207eb"),
    ("menu_develop_aspect_top_icon", 0x5319ff58, "539107eb"),
    // RawDevelopmentTopController: the default of the check of a kind of
    // row, both end tests of the loop over the kinds, the start of its pass,
    // and the defaults of the fill, decide, row name, and subtitle switches.
    ("menu_develop_top_available", 0x5319ea44, "230000ea"),
    ("menu_develop_top_kinds_0", 0x5319eb44, "090054e3"),
    ("menu_develop_top_kinds_1", 0x5319eb80, "090054e3"),
    ("menu_develop_top_kind", 0x5319eb4c, "7460efe6"),
    ("menu_develop_top_kind_fill", 0x5319fd88, "830000ea"),
    ("menu_develop_top_decide", 0x5319f4d4, "5c0000ea"),
    ("menu_develop_top_name", 0x531a0154, "1a0000ea"),
    ("menu_develop_top_value", 0x5319fb44, "4e0000ea"),
    // DigitalFilterProcess SetEffectParameter (0x53726fe4), and its stage
    // gate (0x5373a4ac, plan +0x25).
    ("grain_enable", 0x537271c0, "b537d4e5"),
    ("grain_type", 0x537271cc, "9c37d4e5"),
    ("grain_strength", 0x537271e0, "b737d4e5"),
    ("grain_size", 0x53727204, "b637d4e5"),
    ("grain_gate", 0x5373a990, "c5feffeb"),
    // The grain tables: `mov r0, #0x200` after the luma amplitude load.
    ("grain_amplitude", 0x538c6980, "020ca0e3"),
    // Partial Color on the parameter page of the development: the reads of its row
    // table 0x53dc5ee4 (in 0x531a7228, 0x531a9714, 0x531a9b1c, 0x531aa6ac,
    // 0x531aa7f4, 0x531aa8ec, two in 0x531aab20, 0x531aaee8, 0x531ab068,
    // 0x531ab428, 0x531ab8dc, two in 0x531ab9a0, and 0x531abae0), the entries of
    // the model getter and setter of the filter and of the map of a filter value
    // to a level (0x531a6c84), the load of the value of a level before the call
    // of the setter, the calls of the filter row setup 0x531a8854 to the native
    // default and to FW_SLIDER_INIT, and the call of the filter row text
    // 0x531aaa9c to the native text of a value.
    ("menu_develop_rows_0", 0x531a726c, "823193e7"),
    ("menu_develop_rows_1", 0x531a9748, "823193e7"),
    ("menu_develop_rows_2", 0x531a9b64, "812192e7"),
    ("menu_develop_rows_3", 0x531aa6e4, "823183e0"),
    ("menu_develop_rows_4", 0x531aa82c, "823183e0"),
    ("menu_develop_rows_5", 0x531aa924, "823193e7"),
    ("menu_develop_rows_6", 0x531aab4c, "821183e0"),
    ("menu_develop_rows_7", 0x531aab50, "825193e7"),
    ("menu_develop_rows_8", 0x531aaf34, "823193e7"),
    ("menu_develop_rows_9", 0x531ab09c, "823193e7"),
    ("menu_develop_rows_10", 0x531ab47c, "823193e7"),
    ("menu_develop_rows_11", 0x531ab930, "823183e0"),
    ("menu_develop_rows_12", 0x531aba24, "823193e7"),
    ("menu_develop_rows_13", 0x531aba9c, "823193e7"),
    ("menu_develop_rows_14", 0x531abb34, "823193e7"),
    ("menu_develop_get_10", 0x5337b44c, "9c10d0e5"),
    ("menu_develop_set_10", 0x53381e0c, "04e02de5"),
    ("menu_develop_keep_level", 0x531a6c84, "0dc0a0e1"),
    ("menu_develop_keep_value", 0x531ab644, "0510d0e7"),
    ("menu_develop_mark_10", 0x531a8898, "034e07eb"),
    ("menu_develop_filter_init", 0x531a88f8, "b2da0feb"),
    ("menu_develop_filter_text", 0x531aaae8, "a8ffffeb"),
    // The Filter Effect row of ImageControlDetailController: the model
    // setter of the filter (0x533c79c4), the BL of the current slider value
    // to the model getter (0x533c7c44), the slider setup (0x531c9d0c): its
    // call to the native default (0x533d9110) and to FW_SLIDER_INIT, and the
    // branch of the row text (0x533ab280) to the native text of a value
    // (0x533ab1d0).
    ("menu_parameter_set_10", 0x533c79c4, "0dc0a0e1"),
    ("menu_parameter_row_10", 0x531cc81c, "08ed07eb"),
    ("menu_parameter_mark_10", 0x531c9d40, "f23c08eb"),
    ("menu_parameter_filter_init", 0x531c9d8c, "8d550feb"),
    ("menu_parameter_filter_text", 0x533ab2b4, "c5ffffea"),
    // The reads of the row table of the page (0x53dc61a4): the flags of a
    // row (0x531cbbdc), the count of the rows (0x531cbc84), the rows at the
    // page start (0x531cc160), and the kind of a row (0x531cc3d4).
    ("menu_parameter_rows_0", 0x531cbbfc, "82219ce7"),
    ("menu_parameter_rows_1", 0x531cbca8, "823183e0"),
    ("menu_parameter_rows_2", 0x531cc190, "83719ce7"),
    ("menu_parameter_rows_3", 0x531cc404, "823193e7"),
    // The map of a value to a level after the read of the current value, and
    // the load of the value of a level before the call of the model setter.
    ("menu_parameter_keep_level", 0x531cc820, "e2eeffeb"),
    ("menu_parameter_keep_value", 0x531cd1cc, "0610d3e7"),
    // AeModel's apply of a dial position (0x5325a228): the BL to
    // UserModeModel::SetUserMode (0x533f7a68).
    ("menu_dial", 0x5325a28c, "f57506eb"),
    // The entry of the assign of a user mode (FW_USER_MODE_ASSIGN), which
    // the native Assign User Mode Dial and the core call.
    ("menu_dial_save", 0x533f7a84, "000090e5"),
    // The BL to the R2Y stripe dispatch of StillMake, and the instruction
    // after the resize of BackResize.
    ("canvas_r2y", 0x53726804, "23feffeb"),
    ("canvas_resize", 0x53720bfc, "28201be5"),
    // The quick view of the playback (0x536c0ca0): the BL that copies the
    // picture of the review after a shot.
    ("canvas_review", 0x536c0d10, "05eb08eb"),
    // The BLs of DigitalFilterProcess to the filter step of Shading and
    // Clarity (0x538cf1c4).
    ("canvas_filter_0", 0x53727400, "6f9f06eb"),
    ("canvas_filter_1", 0x53727a8c, "cc9d06eb"),
    ("menu_battery_mode", 0x5318a280, "030053e3"),
    ("menu_battery_icon", 0x533aa150, "010051e3"),
    ("menu_goodbye", 0x53264c30, "86ad14eb"),
    ("menu_goodbye_text_0", 0x531bad30, "0dc0a0e1"),
    ("menu_goodbye_text_1", 0x531bae04, "0dc0a0e1"),
    // The DNG writer: the add of the Copyright entry to IFD0.
    ("picture_dng_xmp", 0x53828b28, "981208e3"),
    // The BL of the DNG writer to its layout, once for each DNG.
    ("picture_dng_layout", 0x5382abe8, "33ffffeb"),
    // The tag setter of the DNG writer: its first instruction.
    ("picture_dng_set", 0x5382b2d0, "0dc0a0e1"),
    // The BL of the JPEG writer to the layout of its Exif segment.
    ("picture_exif_prepare", 0x53832208, "3fffffeb"),
    // The BL of the Exif setter of the JPEG writer to the base setter.
    ("picture_exif_version", 0x5382fb44, "e8d8ffeb"),
    // The DNG writer: `movw r1, #0x9204` of the ExposureBiasValue entry.
    ("picture_dng_offset", 0x538297c0, "041209e3"),
    // The end test of the list of sizes that the camera resizes for a phone.
    ("picture_transfer_size", 0x537d9244, "000052e3"),
    // The AF (runtime/focus.h): the store of the AF state, the junction of
    // ApplySnapDistance, the branch past the root of the margin, the MOVTs of
    // the AF tables, and the drive choices.
    ("focus_state", 0x533ad298, "0000c3e5"),
    ("focus_snap", 0x533adc7c, "0500a0e1"),
    ("focus_margin", 0x53628954, "0900008a"),
    ("focus_base", 0x536288fc, "ee0345e3"),
    ("focus_falls_0", 0x53628514, "ee1345e3"),
    ("focus_falls_1", 0x5362859c, "ee1345e3"),
    ("focus_floor_0", 0x53628808, "ee1345e3"),
    ("focus_afc", 0x53616ed8, "0100a013"),
    // CORE.FLASH_COMP: the last add of the flash exposure in EV,
    // `vadd.f32 s0, s16, s0`.
    ("flash_exposure", 0x5369d880, "000a38ee"),
    // CORE.FLASH_MODE and CORE.FLASH_SLOWEST: the BL to the exposure program
    // of a shot with the flash.
    ("flash_program", 0x5369fb64, "41ffffeb"),
    // CORE.FLASH_POWER: the BL that sends the command of the flash when the
    // camera turns off.
    ("flash_power_off", 0x53a9cf14, "5afeffeb"),
    // CORE.FLASH_SYNC: the length of the timer of the flash trigger of a
    // shot, `sub r3, r3, #5`, then the hold of the trigger after it fires
    // while the exposure lasts, `sub r3, r2, #1488`.
    ("flash_sync", 0x5367ccc8, "053043e2"),
    ("flash_sync_hold", 0x5367cb38, "5d3e42e2"),
    // CORE.EXPPRV: the BLs of the auto exposure of the live view to the
    // getter of the exposure program, then to the getter of the exposure bias.
    ("exposure_program_0", 0x5368e5c0, "2b6600eb"),
    ("exposure_program_1", 0x53690444, "8a5e00eb"),
    ("exposure_program_2", 0x53691738, "cd5900eb"),
    ("exposure_program_3", 0x536919e4, "225900eb"),
    ("exposure_bias", 0x53690434, "d66000eb"),
];

/// The stock instructions around the processing hooks.
const CONTEXTS: &[(u32, &str)] = &[
    // Normalizer BL, then the type-table getters, the record store, and the
    // MultiAxial set store. As on 1.20, the table index is in fp-0x30.
    (0x5393bfd8, "c4f9ffeb"),
    (
        0x5393c52c,
        "30a01be50a10a0e10600a0e1094c00eb080084e50a10a0e10600a0e1104c00eb0c0084e5",
    ),
    // Packet: the last field store before the native tail.
    (0x5393c438, "943195e5903084e5f05000eb"),
    // Gamma stage: the custom-curve flag and the curve getter BL.
    (0x53947718, "9b10d1e5"),
    (0x53947b24, "ad1a00eb"),
    // Gamma stage frame, the end of its custom-curve path (table-build flag and
    // GAMMA_BUILT), and its epilogue, which the curve cache relies on.
    (
        0x539476f8,
        "0dc0a0e1743c0de3f0df2de904b04ce20120a0e1383445e334d04de254100be5",
    ),
    (0x5394771c, "58300be5003093e5000051e3142092e550000be5"),
    (
        0x53947ae8,
        "50301be5034a83e20130a0e30a38c4e50030a0e32c3884e5",
    ),
    (0x539479e0, "28d04be2f0af9de8"),
    // LiveViewController's Image Control widget: load native type, map, assign.
    (0x531891b0, "ec3494e5401ad3e57d7808eb"),
];

const INSTRUCTION_PATCHES: &[InstructionPatch] = &[
    // ImageTone extraction, as on 1.11.
    (0x537ffccc, "0020a0e3", "ff2c80e2"),
];

const FRAMING_PATCHES: &[InstructionPatch] = &[];

/// The startup `.data` literals, as on GR III, and the icon catalog getter
/// (`movw r0` / `movt r0`, 0x55014280), which patched firmware moves into the
/// RTOS tail when it adds icons.
const GUARDS: &[(u32, &str)] = &[
    (0x53000450, "00493b540000005500850500"),
    (0x53401d20, "800204e3010545e3"),
];
