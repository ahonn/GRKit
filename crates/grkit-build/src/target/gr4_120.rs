//! GR IV and GR IV HDF 1.20, with the hooks of 1.11. Its addresses come
//! from 1.11 through the code that uses them; not tested on a camera.

use super::{gr4, Download, ImageControl, Source, Target};
use crate::components::{InstructionPatch, Layout, Site};

pub const TARGET: Target = Target {
    name: "gr4-1.20",
    family: &gr4::FAMILY,
    firmware: "GR IV 1.20",
    firmware_sha256: "7563d7e462f0c53b6ab2fbab7cdfbbb57151a41192ee82f4f3a2108f9d77650d",
    decoded_sha256: "f5cf55a48f65d55f4ebbd40bcd1d64d1ceca3c88432a2a4ceaa93fe1cad5fc3a",
    download: Download {
        zip: "gr4_v120.zip",
        zip_sha256: "dcc1b6fb004f0d855bb46b30a529da894c7b717501276fec2d198b3d7eb76a59",
        file: "fwdc248b.bin",
        source: Source::Ricoh,
    },
    identities: &[0x0b0a1401],
    data_start: 0x55000000,
    data_source: 0x543b3100,
    data_size: 0x58500,
    array_table: 0x553b5bcc,
    array_count: 0x553b47b8,
    heap_min: 0x55839014,
    heap_end: 0x60000000,
    english_slot: 0x5500211c,
    // The drawer of the icon manager singleton (0x55083028 + 0x10).
    pixel_base_slot: 0x55083038,
    pixel_base_indirect: true,
    native_tone_page: Some(0x81),
    model_record: Some((0x553a2550, 0x19)),
    layout: &LAYOUT,
    image_control: Some(&IMAGE_CONTROL),
    // As on 1.11: the settings domain follows the vtable of the capture
    // property singleton, and the icon drawer is +0x10 in the icon manager.
    relocation_bases: &[(0x5537b2a0, 0x5537b29c), (0x55083038, 0x55083028)],
    site_windows: &[],
};

/// GR IV 1.20 tables hold 0x26 entries for each model variant, and 1.20 adds
/// the monochrome types 31 and 32, so the settings hold types up to 32.
pub const IMAGE_CONTROL: ImageControl = ImageControl {
    tables: [0x55054800, 0x55054554, 0x55053ce4],
    table_bytes: 456,
    record: 0x5501bd58,
    coefficients: 0x5408051c,
    record_tail: [0x540805a4, 0x5408073c, 0x540807f4, 0x540801d0],
    base_gamma: 0x540b57d0,
    settings_domain: 0x5537b2a0,
    settings_type: 0x79c,
    type_count: 33,
};

/// The tail after the decoded RTOS image (0x5440b600), with the regions of
/// 1.11.
pub const LAYOUT: Layout = Layout {
    define: "-DGRKIT_TARGET_GR4_120",
    tail: 0x5440c000,
    contexts: CONTEXTS,
    sites: SITES,
    instruction_patches: INSTRUCTION_PATCHES,
    framing_patches: FRAMING_PATCHES,
    guards: GUARDS,
};

const SITES: &[Site] = &[
    ("module_parameters", 0x5393aa10, "c4f9ffeb"),
    ("module_processing", 0x5393af68, "0a10a0e1"),
    ("module_record", 0x5393af74, "080084e5"),
    ("module_multiaxial", 0x5393af84, "0c0084e5"),
    ("module_packet", 0x5393ae74, "903084e5"),
    ("module_gamma_flag", 0x53946150, "9b10d1e5"),
    ("module_gamma_curves", 0x5394655c, "ad1a00eb"),
    ("menu_native_touch_0", 0x531c0f10, "fc31d0e5"),
    ("menu_native_touch_1", 0x531c0f24, "fc31d0e5"),
    ("menu_native_touch_2", 0x531c0f38, "fc31d0e5"),
    ("menu_native_touch_3", 0x531c0f4c, "fc31d0e5"),
    ("menu_native_touch_4", 0x531c0f60, "fc31d0e5"),
    ("menu_destroy", 0x531bb6f8, "0dc0a0e1"),
    ("menu_refresh", 0x531c0900, "0dc0a0e1"),
    ("menu_event", 0x531c0d6c, "b030d1e1"),
    ("menu_exit", 0x531c0ab8, "fc11d0e5"),
    ("menu_changed", 0x531c08c4, "0dc0a0e1"),
    ("menu_apply", 0x531c040c, "0dc0a0e1"),
    ("menu_text_measure", 0x53595dc8, "077193e7"),
    ("menu_text_draw", 0x535967d8, "073193e7"),
    ("menu_tick_type", 0x531bf264, "13feffeb"),
    ("menu_native_adj_apply", 0x531bc30c, "0dc0a0e1"),
    ("menu_native_dialog_apply", 0x531c6dcc, "0dc0a0e1"),
    ("menu_native_page_event", 0x531c7894, "0dc0a0e1"),
    ("menu_native_page_exit", 0x531c64f0, "0dc0a0e1"),
    ("menu_icon_lookup", 0x5323f7a0, "0dc0a0e1"),
    // 1.20 compares the icon ID with an immediate limit (NATIVE_ICON_LIMIT).
    ("menu_icon_limit", 0x53240064, "b10f57e3"),
    ("menu_icon_entry", 0x53240104, "073190e7"),
    ("menu_viewfinder_icon", 0x531891e0, "477608eb"),
    ("menu_playback_icon", 0x53192918, "f38d08eb"),
    ("menu_playback_detail", 0x533b6fdc, "17f0ffeb"),
    ("menu_parameter_start", 0x531ccea8, "0dc0a0e1"),
    ("menu_parameter_kinds", 0x531ccf20, "c5ecffeb"),
    ("menu_parameter_snapshot_0", 0x531cceec, "170d08eb"),
    ("menu_parameter_snapshot_1", 0x531ccf58, "fc0c08eb"),
    ("menu_parameter_event", 0x531ccd38, "b030d1e1"),
    ("menu_parameter_get_0", 0x533c77a0, "0dc0a0e1"),
    ("menu_parameter_get_1", 0x533c7e88, "0dc0a0e1"),
    ("menu_parameter_get_2", 0x533c8570, "0dc0a0e1"),
    ("menu_parameter_get_3", 0x533c9088, "0dc0a0e1"),
    ("menu_parameter_get_4", 0x533c9b00, "0dc0a0e1"),
    ("menu_parameter_get_5", 0x533ca578, "0dc0a0e1"),
    ("menu_parameter_get_6", 0x533caff0, "0dc0a0e1"),
    ("menu_parameter_get_7", 0x533cd7e8, "0dc0a0e1"),
    ("menu_parameter_get_8", 0x533ce260, "0dc0a0e1"),
    ("menu_parameter_set_0", 0x533c6d4c, "0dc0a0e1"),
    ("menu_parameter_set_1", 0x533c6d9c, "0dc0a0e1"),
    ("menu_parameter_set_2", 0x533c6dec, "0dc0a0e1"),
    ("menu_parameter_set_3", 0x533c6e3c, "0dc0a0e1"),
    ("menu_parameter_set_4", 0x533c6e8c, "0dc0a0e1"),
    ("menu_parameter_set_5", 0x533c6edc, "0dc0a0e1"),
    ("menu_parameter_set_6", 0x533c6f2c, "0dc0a0e1"),
    ("menu_parameter_set_7", 0x533c71ac, "0dc0a0e1"),
    ("menu_parameter_set_8", 0x533c71fc, "0dc0a0e1"),
    ("menu_parameter_row_0", 0x533a9d60, "a74c0feb"),
    ("menu_parameter_row_1", 0x533a9e7c, "714c0feb"),
    ("menu_parameter_row_2", 0x533a9f98, "3b4c0feb"),
    ("menu_parameter_row_3", 0x533aa0b4, "054c0feb"),
    ("menu_parameter_row_4", 0x533aa1d0, "cf4b0feb"),
    ("menu_parameter_row_5", 0x533aa2ec, "994b0feb"),
    ("menu_parameter_row_6", 0x533aa408, "634b0feb"),
    ("menu_parameter_row_7", 0x533aab08, "3c4a0feb"),
    ("menu_parameter_row_8", 0x533aac24, "064a0feb"),
    ("menu_settings_change", 0x5318408c, "0dc0a0e1"),
    ("menu_info_update", 0x531fe318, "0dc0a0e1"),
    ("menu_tab_next", 0x531b48b0, "0dc0a0e1"),
    ("menu_tab_prev", 0x531b4990, "0dc0a0e1"),
    ("menu_tab_tap", 0x531b4d10, "b021d0e5"),
    ("menu_tab_strip", 0x531b4324, "0dc0a0e1"),
    ("menu_tab_store", 0x531b3fdc, "e8ffffeb"),
    ("menu_tab_enter", 0x531b4bdc, "98fcffeb"),
    ("menu_timer_dispatch", 0x53261248, "402090e5"),
    ("menu_check_factory", 0x531871bc, "2e3100e3"),
    ("menu_check_lines", 0x531d87f8, "05ed0eeb"),
    ("menu_check_dot", 0x531dc500, "c1060feb"),
    ("menu_settings_kinds_r3_0", 0x531e3ab8, "dd3345e3"),
    ("menu_settings_kinds_r2", 0x531e3b20, "dd2345e3"),
    ("menu_settings_kinds_r8", 0x531e3e90, "dd8345e3"),
    ("menu_settings_kinds_r5", 0x531e40b8, "dd5345e3"),
    ("menu_settings_kinds_r3_1", 0x531e418c, "dd3345e3"),
    ("menu_settings_build", 0x531e3e4c, "1cc04be5"),
    ("menu_settings_hide_first", 0x531e3ee0, "040057e3"),
    ("menu_settings_hide_next", 0x531e3f04, "040054e3"),
    ("menu_settings_row_kind", 0x531e3ffc, "031198e7"),
    ("menu_settings_label", 0x531e3fe0, "b810d3e1"),
    ("menu_settings_open", 0x531e3b34, "145092e5"),
    ("menu_settings_count_0", 0x531d0cb8, "0600a0e3"),
    ("menu_settings_draw_0", 0x531d3578, "0dc0a0e1"),
    ("menu_settings_apply_0", 0x531d52e8, "0dc0a0e1"),
    ("menu_settings_current_0", 0x531d6d04, "0dc0a0e1"),
    ("menu_settings_count_1", 0x531d0cc0, "0200a0e3"),
    ("menu_settings_draw_1", 0x531d35bc, "0dc0a0e1"),
    ("menu_settings_apply_1", 0x531d5318, "0dc0a0e1"),
    ("menu_settings_current_1", 0x531d6d38, "0dc0a0e1"),
    ("menu_settings_count_2", 0x531d0cc8, "0200a0e3"),
    ("menu_settings_draw_2", 0x531d3600, "0dc0a0e1"),
    ("menu_settings_apply_2", 0x531d5348, "0dc0a0e1"),
    ("menu_settings_current_2", 0x531d6d6c, "0dc0a0e1"),
    ("menu_settings_count_3", 0x531d0cd0, "0400a0e3"),
    ("menu_settings_draw_3", 0x531d3644, "0dc0a0e1"),
    ("menu_settings_apply_3", 0x531d5378, "0dc0a0e1"),
    ("menu_settings_current_3", 0x531d6da0, "0dc0a0e1"),
    ("menu_settings_count_4", 0x531d0cd8, "0200a0e3"),
    ("menu_settings_draw_4", 0x531d3688, "0dc0a0e1"),
    ("menu_settings_apply_4", 0x531d53a8, "0dc0a0e1"),
    ("menu_settings_current_4", 0x531d6dd4, "0dc0a0e1"),
    // SoftwareKeyboardController: the entry of its text length method, then
    // the tail calls of its copyright text load and store to the settings
    // getter (0x5329ed94) and setter (0x53341208).
    ("menu_keyboard_length", 0x531f8aa0, "0dc0a0e1"),
    ("menu_keyboard_load", 0x531f9698, "bd9502ea"),
    ("menu_keyboard_store", 0x531f98fc, "411e05ea"),
    // The options of the native file transfer in playback.
    ("menu_transfer_count", 0x531f1778, "0180d3e5"),
    ("menu_transfer_text", 0x531f17bc, "b260f5e1"),
    ("menu_transfer_down", 0x531f2494, "0130d3e5"),
    ("menu_transfer_ok", 0x531f2f98, "0c0093e9"),
    // The end of the wireless LAN on the shooting screen.
    ("menu_wlan_ends", 0x53387040, "0dc0a0e1"),
    ("framing_update", 0x5318f5a8, "0dc0a0e1"),
    ("framing_exit", 0x5318fbdc, "0dc0a0e1"),
    ("framing_destroy", 0x53188c30, "0dc0a0e1"),
    ("framing_canvas", 0x535910ac, "0dc0a0e1"),
    ("framing_children", 0x53591178, "6b0800eb"),
    ("framing_grid", 0x53190324, "967210ea"),
    ("framing_capture_request_hook", 0x53774744, "0010d4e5"),
    // The live-view mode function (0x538b40c8) and the mode check (0x5366440c).
    ("framing_live_mode", 0x538b40e0, "1e26fbeb"),
    ("framing_live_check", 0x53664424, "4d6504eb"),
    ("picture_dng_origin", 0x5382a5f8, "dafaffeb"),
    ("picture_dng_size", 0x5382a6b0, "e0faffeb"),
    ("framing_height_0", 0x538f7920, "983d00e3"),
    ("framing_height_1", 0x538f790c, "ae3ea0e3"),
    ("framing_height_2", 0x538f78f4, "7b3ea0e3"),
    ("framing_height_3", 0x538f78e0, "383400e3"),
    ("framing_screennail_inset", 0x538f7a24, "2610a0e3"),
    ("framing_thumbnail_inset", 0x538f7adc, "1010a0e3"),
    ("framing_width_0", 0x538f7850, "562da0e3"),
    ("framing_width_1", 0x538f783c, "302101e3"),
    ("framing_width_2", 0x538f7828, "c32ea0e3"),
    ("framing_width_3", 0x538f7814, "1e2da0e3"),
    ("framing_narrow_height_3", 0x538f7818, "5a3ea0e3"),
    ("framing_narrow_screennail", 0x538f7a38, "2800a0e3"),
    ("framing_narrow_thumbnail", 0x538f7af8, "b010c3e1"),
    ("framing_classify", 0x533b208c, "51fcffeb"),
    ("framing_image_aspect", 0x533b2494, "4ffbffea"),
    ("framing_develop_aspect", 0x53383a90, "57ffffeb"),
    ("framing_develop_push", 0x53383d08, "96ffffeb"),
    ("framing_develop_size", 0x53383cbc, "a9ffffeb"),
    ("framing_resize_source", 0x533ebcf8, "0400a0e1"),
    ("framing_resize_target", 0x533eb5a8, "dd9914eb"),
    ("framing_play_aspect", 0x536bae74, "0dc0a0e1"),
    ("module_gamma_dirty", 0x5393befc, "0e30d4e5"),
    ("picture_post", 0x53942494, "e9ffffeb"),
    ("picture_encode_entry", 0x53727e10, "0dc0a0e1"),
    // The ImageTone call of the maker-note setter, then the adjustments fill
    // of tag 0x247 (handler 0x53836c84).
    ("picture_capture_tone", 0x53837414, "c636ffeb"),
    ("picture_capture_parameters", 0x53836c90, "163bffeb"),
    // The movie maker note: the same two BLs in its own setter.
    ("picture_movie_tone", 0x5384b598, "65e6feeb"),
    ("picture_movie_parameters", 0x5384b63c, "abe8feeb"),
    // The JPEG header setup (0x53832bac for a write, 0x53832e0c for a rewrite):
    // the BL to the APP1 Exif setup (0x53832a10), which sets the APP7 offset
    // at writer +0x48.
    ("picture_jpeg_header", 0x53832c00, "82ffffeb"),
    ("picture_jpeg_rewrite", 0x53832e58, "ecfeffeb"),
    ("picture_develop_tone", 0x53383b4c, "b6faffeb"),
    ("framing_level_threshold", 0x5392b148, "fe5ca0e3"),
    ("framing_level_mode", 0x5392b034, "0610a0e1"),
    // LiveViewController histogram update: the BL to the 256-to-128 bin copy.
    ("framing_histogram", 0x53188ce4, "046118eb"),
    // CORE.CROP: `mov r12, sp` after the first instruction of GetResolution,
    // `mov r1, r5` after the copy of the capture settings of a shot,
    // `mov r12, sp` at the entry of ChangeCrop, and the BL to GetCropModeIcon
    // in the live-view crop badge update.
    ("crop_resolution", 0x538f7524, "0dc0a0e1"),
    ("crop_shot", 0x53735f00, "0510a0e1"),
    ("crop_button", 0x5325cb2c, "0dc0a0e1"),
    ("crop_badge", 0x53189adc, "d57708eb"),
    ("menu_scale_meters", 0x53592760, "671e00eb"),
    ("menu_scale_five", 0x53592778, "611e00eb"),
    ("menu_scale_three", 0x53592784, "5e1e00eb"),
    ("menu_scale_one", 0x53592790, "5b1e00eb"),
    ("menu_scale_tenth", 0x5359279c, "581e00eb"),
    ("menu_scale_update_entry", 0x53593040, "0dc0a0e1"),
    ("menu_string_text_entry", 0x53596654, "ba3ed0e1"),
    ("crop_queue_start", 0x53749e2c, "dd32c5e5"),
    ("crop_queue_post", 0x5374b8bc, "0dc0a0e1"),
    ("crop_queue_release", 0x537404b0, "0400a0e1"),
    // The BLs to the live-view crop factor before the zoom of the live view.
    ("crop_live_0", 0x53652e00, "e7aa04eb"),
    ("crop_live_1", 0x53658be4, "6e9304eb"),
    ("crop_live_2", 0x5365c930, "1b8404eb"),
    ("crop_live_3", 0x53660260, "cf7504eb"),
    ("crop_live_4", 0x536644e0, "2f6504eb"),
    // The entry (`mov r12, sp`) of the function that makes the live-view window.
    ("crop_window", 0x538aefc8, "0dc0a0e1"),
    ("menu_develop_count", 0x531a27e8, "0dc0a0e1"),
    ("menu_develop_category", 0x53379e08, "0530d0e5"),
    ("menu_develop_value", 0x53379e38, "0dc0a0e1"),
    ("menu_develop_row", 0x531a2fd0, "0dc0a0e1"),
    ("menu_develop_current", 0x531a3730, "0dc0a0e1"),
    ("menu_develop_decide", 0x531a3220, "0dc0a0e1"),
    ("menu_develop_open", 0x531a40a8, "0dc0a0e1"),
    ("menu_develop_fn", 0x531a3c6c, "0dc0a0e1"),
    ("menu_develop_restore", 0x531a3924, "767d07eb"),
    ("menu_develop_list_text", 0x531a3fe4, "7a7b07eb"),
    ("menu_develop_top_text", 0x5319f838, "658d07eb"),
    ("menu_develop_top_icon", 0x5319faec, "a58c07eb"),
    // The aspect list of a RAW development: the entries of the row value of
    // RawDevelopmentModel and of the aspect choice; the BL to the model
    // restore in Restore; the BLs to the aspect label in UpdateSubTitle of the
    // list and of RawDevelopmentTopController; the BL to the aspect icon of its
    // rows.
    ("menu_develop_aspect_value", 0x53379c94, "0dc0a0e1"),
    ("menu_develop_aspect_decide", 0x531a316c, "0dc0a0e1"),
    ("menu_develop_aspect_restore", 0x531a38f4, "128107eb"),
    ("menu_develop_aspect_list_text", 0x531a3f78, "317f07eb"),
    ("menu_develop_aspect_top_text", 0x5319f880, "ef9007eb"),
    ("menu_develop_aspect_top_icon", 0x5319fb70, "229007eb"),
    // RawDevelopmentTopController: the default of the check of a kind of
    // row, both end tests of the loop over the kinds, the start of its pass,
    // and the defaults of the fill, decide, row name, and subtitle switches.
    ("menu_develop_top_available", 0x5319e65c, "230000ea"),
    ("menu_develop_top_kinds_0", 0x5319e75c, "090054e3"),
    ("menu_develop_top_kinds_1", 0x5319e798, "090054e3"),
    ("menu_develop_top_kind", 0x5319e764, "7460efe6"),
    ("menu_develop_top_kind_fill", 0x5319f9a0, "830000ea"),
    ("menu_develop_top_decide", 0x5319f0ec, "5c0000ea"),
    ("menu_develop_top_name", 0x5319fd6c, "1a0000ea"),
    ("menu_develop_top_value", 0x5319f75c, "4e0000ea"),
    // DigitalFilterProcess SetEffectParameter (0x53726594), and its stage
    // gate (0x53739a5c, plan +0x25).
    ("grain_enable", 0x53726770, "b537d4e5"),
    ("grain_type", 0x5372677c, "9c37d4e5"),
    ("grain_strength", 0x53726790, "b737d4e5"),
    ("grain_size", 0x537267b4, "b637d4e5"),
    ("grain_gate", 0x53739f40, "c5feffeb"),
    // The grain tables: `mov r0, #0x200` after the luma amplitude load.
    ("grain_amplitude", 0x538c5cd8, "020ca0e3"),
    // Partial Color on the parameter page of the development: the reads of its row
    // table 0x53dc487c (in 0x531a6e44, 0x531a9330, 0x531a9738, 0x531aa2c8,
    // 0x531aa410, 0x531aa508, two in 0x531aa73c, 0x531aab04, 0x531aac84,
    // 0x531ab044, 0x531ab4f8, two in 0x531ab5bc, and 0x531ab6fc), the entries of
    // the model getter and setter of the filter and of the map of a filter value
    // to a level (0x531a68a0), the load of the value of a level before the call
    // of the setter, the calls of the filter row setup 0x531a8470 to the native
    // default and to FW_SLIDER_INIT, and the call of the filter row text
    // 0x531aa6b8 to the native text of a value.
    ("menu_develop_rows_0", 0x531a6e88, "823193e7"),
    ("menu_develop_rows_1", 0x531a9364, "823193e7"),
    ("menu_develop_rows_2", 0x531a9780, "812192e7"),
    ("menu_develop_rows_3", 0x531aa300, "823183e0"),
    ("menu_develop_rows_4", 0x531aa448, "823183e0"),
    ("menu_develop_rows_5", 0x531aa540, "823193e7"),
    ("menu_develop_rows_6", 0x531aa768, "821183e0"),
    ("menu_develop_rows_7", 0x531aa76c, "825193e7"),
    ("menu_develop_rows_8", 0x531aab50, "823193e7"),
    ("menu_develop_rows_9", 0x531aacb8, "823193e7"),
    ("menu_develop_rows_10", 0x531ab098, "823193e7"),
    ("menu_develop_rows_11", 0x531ab54c, "823183e0"),
    ("menu_develop_rows_12", 0x531ab640, "823193e7"),
    ("menu_develop_rows_13", 0x531ab6b8, "823193e7"),
    ("menu_develop_rows_14", 0x531ab750, "823193e7"),
    ("menu_develop_get_10", 0x5337aba0, "9c10d0e5"),
    ("menu_develop_set_10", 0x53381560, "04e02de5"),
    ("menu_develop_keep_level", 0x531a68a0, "0dc0a0e1"),
    ("menu_develop_keep_value", 0x531ab260, "0510d0e7"),
    ("menu_develop_mark_10", 0x531a84b4, "d14c07eb"),
    ("menu_develop_filter_init", 0x531a8514, "61d90feb"),
    ("menu_develop_filter_text", 0x531aa704, "a8ffffeb"),
    // The Filter Effect row of ImageControlDetailController: the model
    // setter of the filter (0x533c715c), the BL of the current slider value
    // to the model getter (0x533c73dc), the slider setup (0x531c9704): its
    // call to the native default and to FW_SLIDER_INIT, and the branch of the
    // row text to the native text of a value.
    ("menu_parameter_set_10", 0x533c715c, "0dc0a0e1"),
    ("menu_parameter_row_10", 0x531cc214, "70ec07eb"),
    ("menu_parameter_mark_10", 0x531c9738, "5a3c08eb"),
    ("menu_parameter_filter_init", 0x531c9784, "c5540feb"),
    ("menu_parameter_filter_text", 0x533aaa04, "c5ffffea"),
    // The reads of the row table of the page (0x53dc4b3c): the flags of a
    // row, the count of the rows, the rows at the page start, and the kind of
    // a row.
    ("menu_parameter_rows_0", 0x531cb5f4, "82219ce7"),
    ("menu_parameter_rows_1", 0x531cb6a0, "823183e0"),
    ("menu_parameter_rows_2", 0x531cbb88, "83719ce7"),
    ("menu_parameter_rows_3", 0x531cbdfc, "823193e7"),
    // The map of a value to a level after the read of the current value, and
    // the load of the value of a level before the call of the model setter.
    ("menu_parameter_keep_level", 0x531cc218, "e2eeffeb"),
    ("menu_parameter_keep_value", 0x531ccbc4, "0610d3e7"),
    // AeModel's apply of a dial position (0x532599dc): the BL to
    // UserModeModel::SetUserMode (0x533f7140).
    ("menu_dial", 0x53259a40, "be7506eb"),
    // The entry of the assign of a user mode (FW_USER_MODE_ASSIGN), which
    // the native Assign User Mode Dial and the core call.
    ("menu_dial_save", 0x533f715c, "000090e5"),
    // The BL to the R2Y stripe dispatch of StillMake, and the instruction
    // after the resize of BackResize.
    ("canvas_r2y", 0x53725db4, "23feffeb"),
    ("canvas_resize", 0x537201ac, "28201be5"),
    // The BL that copies the picture of the review after a shot into the
    // playback.
    ("canvas_review", 0x536c03d0, "2fea08eb"),
    // The BLs of DigitalFilterProcess to the filter step of Shading and
    // Clarity (0x538ce51c).
    ("canvas_filter_0", 0x537269b0, "d99e06eb"),
    ("canvas_filter_1", 0x5372703c, "369d06eb"),
    ("menu_battery_mode", 0x5318a2a8, "030053e3"),
    ("menu_battery_icon", 0x533a98a0, "010051e3"),
    ("menu_goodbye", 0x532643e0, "76ac14eb"),
    ("menu_goodbye_text_0", 0x531ba724, "0dc0a0e1"),
    ("menu_goodbye_text_1", 0x531ba7f8, "0dc0a0e1"),
    // The DNG writer: the add of the Copyright entry to IFD0.
    ("picture_dng_xmp", 0x53827c60, "981208e3"),
    // The BL of the DNG writer to its layout, once for each DNG.
    ("picture_dng_layout", 0x53829d20, "33ffffeb"),
    // The tag setter of the DNG writer: its first instruction.
    ("picture_dng_set", 0x5382a408, "0dc0a0e1"),
    // The BL of the JPEG writer to the layout of its Exif segment.
    ("picture_exif_prepare", 0x53831340, "3fffffeb"),
    // The BL of the Exif setter of the JPEG writer to the base setter.
    ("picture_exif_version", 0x5382ec7c, "e8d8ffeb"),
    // The DNG writer: `movw r1, #0x9204` of the ExposureBiasValue entry.
    ("picture_dng_offset", 0x538288f8, "041209e3"),
    // The end test of the list of sizes that the camera resizes for a phone.
    ("picture_transfer_size", 0x537d852c, "000052e3"),
    // The AF (runtime/focus.h): the store of the AF state, the junction of
    // ApplySnapDistance, the branch past the root of the margin, the MOVTs of
    // the AF tables, and the drive choices.
    ("focus_state", 0x533ac9e8, "0000c3e5"),
    ("focus_snap", 0x533ad3cc, "0500a0e1"),
    ("focus_margin", 0x53628014, "0900008a"),
    ("focus_base", 0x53627fbc, "ed0345e3"),
    ("focus_falls_0", 0x53627bd4, "ed1345e3"),
    ("focus_falls_1", 0x53627c5c, "ed1345e3"),
    ("focus_floor_0", 0x53627ec8, "ed1345e3"),
    ("focus_afc", 0x53616598, "0100a013"),
    // CORE.FLASH_COMP: the last add of the flash exposure in EV,
    // `vadd.f32 s0, s16, s0`.
    ("flash_exposure", 0x5369cf40, "000a38ee"),
    // CORE.FLASH_MODE and CORE.FLASH_SLOWEST: the BL to the exposure program
    // of a shot with the flash.
    ("flash_program", 0x5369f224, "41ffffeb"),
    // CORE.FLASH_POWER: the BL that sends the command of the flash when the
    // camera turns off.
    ("flash_power_off", 0x53a9b94c, "5afeffeb"),
    // CORE.FLASH_SYNC: the length of the timer of the flash trigger of a
    // shot, `sub r3, r3, #5`, then the hold of the trigger after it fires
    // while the exposure lasts, `sub r3, r2, #1488`.
    ("flash_sync", 0x5367c388, "053043e2"),
    ("flash_sync_hold", 0x5367c1f8, "5d3e42e2"),
    // CORE.EXPPRV: the BLs of the auto exposure of the live view to the
    // getter of the exposure program, then to the getter of the exposure bias.
    ("exposure_program_0", 0x5368dc80, "2b6600eb"),
    ("exposure_program_1", 0x5368fb04, "8a5e00eb"),
    ("exposure_program_2", 0x53690df8, "cd5900eb"),
    ("exposure_program_3", 0x536910a4, "225900eb"),
    ("exposure_bias", 0x5368faf4, "d66000eb"),
];

/// The stock instructions around the processing hooks.
const CONTEXTS: &[(u32, &str)] = &[
    // Normalizer BL, then the type-table getters, the record store, and the
    // MultiAxial set store. 1.20 keeps the table index in fp-0x30.
    (0x5393aa10, "c4f9ffeb"),
    (
        0x5393af64,
        "30a01be50a10a0e10600a0e1094c00eb080084e50a10a0e10600a0e1104c00eb0c0084e5",
    ),
    // Packet: the last field store before the native tail.
    (0x5393ae70, "943195e5903084e5f05000eb"),
    // Gamma stage: the custom-curve flag and the curve getter BL.
    (0x53946150, "9b10d1e5"),
    (0x5394655c, "ad1a00eb"),
    // Gamma stage frame, the end of its custom-curve path (table-build flag and
    // GAMMA_BUILT), and its epilogue, which the curve cache relies on.
    (
        0x53946130,
        "0dc0a0e184340ce3f0df2de904b04ce20120a0e1383445e334d04de254100be5",
    ),
    (0x53946154, "58300be5003093e5000051e3142092e550000be5"),
    (
        0x53946520,
        "50301be5034a83e20130a0e30a38c4e50030a0e32c3884e5",
    ),
    (0x53946418, "28d04be2f0af9de8"),
    // LiveViewController's Image Control widget: load native type, map, assign.
    (0x531891d8, "ec3494e5401ad3e5477608eb"),
];

const INSTRUCTION_PATCHES: &[InstructionPatch] = &[
    // ImageTone extraction, as on 1.11.
    (0x537ff004, "0020a0e3", "ff2c80e2"),
];

const FRAMING_PATCHES: &[InstructionPatch] = &[];

/// The startup `.data` literals, as on GR III, and the icon catalog getter
/// (`movw r0` / `movt r0`, 0x55014280), which patched firmware moves into the
/// RTOS tail when it adds icons.
const GUARDS: &[(u32, &str)] = &[
    (0x53000450, "00313b540000005500850500"),
    (0x534013f8, "800204e3010545e3"),
];
