//! GR IV and GR IV HDF 1.11, which GR IV Monochrome also runs. The runtime
//! has the private menu, Image Control, Framing (XPan only), Guides, Date
//! Stamp, and Grain.

use super::{gr4, Download, ImageControl, Source, Target};
use crate::components::{InstructionPatch, Layout, Site};

pub const TARGET: Target = Target {
    name: "gr4-1.11",
    family: &gr4::FAMILY,
    firmware: "GR IV 1.11",
    firmware_sha256: "a2f664dfca034059eb0fd6e18ab08684c326b4a034d85c164dad7e1ec9b5655f",
    decoded_sha256: "c4e597c7c9ca1bc181b30e35139ed90a4fd876ddcca14f12be0e00b6702233ae",
    download: Download {
        zip: "gr4_v111.zip",
        zip_sha256: "ded47aa6385886e4b1f8f41f8551866ab0f1ecd0aef89934a43ef0e456539e8f",
        file: "fwdc248b.bin",
        source: Source::Ricoh,
    },
    // Build 7 (2025-12-01, the Ricoh download) and build 8 (2026-02-18).
    identities: &[0x070a0b01, 0x080a0b01],
    data_start: 0x55000000,
    data_source: 0x5437b640,
    data_size: 0x57480,
    array_table: 0x553b3ec4,
    array_count: 0x553b2ab0,
    heap_min: 0x558372d4,
    heap_end: 0x60000000,
    english_slot: 0x5500211c,
    // The drawer of the icon manager singleton (0x55082028 + 0x10). GR IV draws
    // icons from a copy of the icon pixels, not from the ICONBIN load address.
    pixel_base_slot: 0x55082038,
    pixel_base_indirect: true,
    native_tone_page: Some(0x81),
    model_record: Some((0x553a0850, 0x19)),
    layout: &LAYOUT,
    image_control: Some(&IMAGE_CONTROL),
    // The settings domain follows the vtable of the capture property
    // singleton, and the icon drawer is +0x10 in the icon manager singleton.
    relocation_bases: &[(0x55379610, 0x5537960c), (0x55082038, 0x55082028)],
    // Build 8 moves the byte fields 0x429 and 0x42a of a live-view object by
    // 0x10 in the function of crop_live_3, so its window ends at the hook.
    // GR IV 1.04 differs elsewhere in the functions of menu_develop_rows_6,
    // menu_develop_rows_7, menu_develop_rows_10, and menu_develop_keep_value.
    site_windows: &[0x5363b8d8, 0x531a923c, 0x531a9240, 0x531a9b44, 0x531a9cf0],
};

/// GR IV tables hold 0x22 entries for each of three model variants, which are
/// equal in 1.11. GR IV computes the base gamma with the GR III function from
/// the same curves, so its base gamma is the GR III one.
pub const IMAGE_CONTROL: ImageControl = ImageControl {
    tables: [0x55053780, 0x55053504, 0x55052cf4],
    table_bytes: 408,
    record: 0x5501adbc,
    coefficients: 0x54049850,
    record_tail: [0x540498d8, 0x54049a70, 0x54049b28, 0x54049518],
    base_gamma: 0x5407f4b4,
    settings_domain: 0x55379610,
    settings_type: 0x79c,
    type_count: 31,
};

/// The tail after the decoded RTOS image (0x543d2ac0).
pub const LAYOUT: Layout = Layout {
    define: "-DGRKIT_TARGET_GR4_111",
    tail: 0x543d3000,
    contexts: CONTEXTS,
    sites: SITES,
    instruction_patches: INSTRUCTION_PATCHES,
    framing_patches: FRAMING_PATCHES,
    guards: GUARDS,
};

const SITES: &[Site] = &[
    ("module_parameters", 0x53912c70, "d8f9ffeb"),
    ("module_processing", 0x53912d40, "0a10a0e1"),
    ("module_record", 0x53912d4c, "080084e5"),
    ("module_multiaxial", 0x53912d5c, "0c0084e5"),
    ("module_packet", 0x53913188, "903084e5"),
    ("module_gamma_flag", 0x5391e360, "9b10d1e5"),
    ("module_gamma_curves", 0x5391e76c, "231a00eb"),
    ("menu_native_touch_0", 0x531bf9d8, "fc31d0e5"),
    ("menu_native_touch_1", 0x531bf9ec, "fc31d0e5"),
    ("menu_native_touch_2", 0x531bfa00, "fc31d0e5"),
    ("menu_native_touch_3", 0x531bfa14, "fc31d0e5"),
    ("menu_native_touch_4", 0x531bfa28, "fc31d0e5"),
    ("menu_destroy", 0x531ba1c0, "0dc0a0e1"),
    ("menu_refresh", 0x531bf3c8, "0dc0a0e1"),
    ("menu_event", 0x531bf834, "b030d1e1"),
    ("menu_exit", 0x531bf580, "fc11d0e5"),
    ("menu_changed", 0x531bf38c, "0dc0a0e1"),
    ("menu_apply", 0x531beed4, "0dc0a0e1"),
    ("menu_text_measure", 0x53572b00, "077193e7"),
    ("menu_text_draw", 0x5357350c, "073193e7"),
    ("menu_tick_type", 0x531bdd2c, "13feffeb"),
    ("menu_native_adj_apply", 0x531badd4, "0dc0a0e1"),
    ("menu_native_dialog_apply", 0x531c5894, "0dc0a0e1"),
    ("menu_native_page_event", 0x531c635c, "0dc0a0e1"),
    ("menu_native_page_exit", 0x531c4fb8, "0dc0a0e1"),
    ("menu_icon_lookup", 0x5323db68, "0dc0a0e1"),
    ("menu_icon_limit", 0x5323e434, "020057e1"),
    ("menu_icon_entry", 0x5323e4d8, "073190e7"),
    ("menu_viewfinder_icon", 0x53187f90, "2e3d08eb"),
    ("menu_playback_icon", 0x531916c0, "5a5408eb"),
    ("menu_playback_detail", 0x533a7614, "7af0ffeb"),
    ("menu_parameter_start", 0x531cb6cc, "0dc0a0e1"),
    ("menu_parameter_kinds", 0x531cb744, "51edffeb"),
    ("menu_parameter_snapshot_0", 0x531cb710, "86cf07eb"),
    ("menu_parameter_snapshot_1", 0x531cb77c, "6bcf07eb"),
    ("menu_parameter_event", 0x531cb55c, "b030d1e1"),
    ("menu_parameter_get_0", 0x533b7110, "0dc0a0e1"),
    ("menu_parameter_get_1", 0x533b77f8, "0dc0a0e1"),
    ("menu_parameter_get_2", 0x533b7ee0, "0dc0a0e1"),
    ("menu_parameter_get_3", 0x533b8908, "0dc0a0e1"),
    ("menu_parameter_get_4", 0x533b9330, "0dc0a0e1"),
    ("menu_parameter_get_5", 0x533b9d58, "0dc0a0e1"),
    ("menu_parameter_get_6", 0x533ba780, "0dc0a0e1"),
    ("menu_parameter_get_7", 0x533bcd98, "0dc0a0e1"),
    ("menu_parameter_get_8", 0x533bd7c0, "0dc0a0e1"),
    ("menu_parameter_set_0", 0x533b670c, "0dc0a0e1"),
    ("menu_parameter_set_1", 0x533b675c, "0dc0a0e1"),
    ("menu_parameter_set_2", 0x533b67ac, "0dc0a0e1"),
    ("menu_parameter_set_3", 0x533b67fc, "0dc0a0e1"),
    ("menu_parameter_set_4", 0x533b684c, "0dc0a0e1"),
    ("menu_parameter_set_5", 0x533b689c, "0dc0a0e1"),
    ("menu_parameter_set_6", 0x533b68ec, "0dc0a0e1"),
    ("menu_parameter_set_7", 0x533b6b6c, "0dc0a0e1"),
    ("menu_parameter_set_8", 0x533b6bbc, "0dc0a0e1"),
    ("menu_parameter_row_0", 0x5339a6a8, "11f50eeb"),
    ("menu_parameter_row_1", 0x5339a7c4, "dbf40eeb"),
    ("menu_parameter_row_2", 0x5339a8e0, "a5f40eeb"),
    ("menu_parameter_row_3", 0x5339a9fc, "6ff40eeb"),
    ("menu_parameter_row_4", 0x5339ab18, "39f40eeb"),
    ("menu_parameter_row_5", 0x5339ac34, "03f40eeb"),
    ("menu_parameter_row_6", 0x5339ad50, "cdf30eeb"),
    ("menu_parameter_row_7", 0x5339b450, "a6f20eeb"),
    ("menu_parameter_row_8", 0x5339b56c, "70f20eeb"),
    ("menu_settings_change", 0x53182e4c, "0dc0a0e1"),
    ("menu_info_update", 0x531fc888, "0dc0a0e1"),
    ("menu_tab_next", 0x531b32e8, "0dc0a0e1"),
    ("menu_tab_prev", 0x531b33c8, "0dc0a0e1"),
    ("menu_tab_tap", 0x531b3748, "b021d0e5"),
    ("menu_tab_strip", 0x531b2d5c, "0dc0a0e1"),
    ("menu_tab_store", 0x531b2a14, "e8ffffeb"),
    ("menu_tab_enter", 0x531b3614, "98fcffeb"),
    ("menu_timer_dispatch", 0x5325f5e8, "402090e5"),
    ("menu_check_factory", 0x53185f7c, "2e3100e3"),
    ("menu_check_lines", 0x531d6e04, "d0660eeb"),
    ("menu_check_dot", 0x531daafc, "8f800eeb"),
    ("menu_settings_kinds_r3_0", 0x531e206c, "da3345e3"),
    ("menu_settings_kinds_r2", 0x531e20d4, "da2345e3"),
    ("menu_settings_kinds_r8", 0x531e2444, "da8345e3"),
    ("menu_settings_kinds_r5", 0x531e266c, "da5345e3"),
    ("menu_settings_kinds_r3_1", 0x531e2740, "da3345e3"),
    ("menu_settings_build", 0x531e2400, "1cc04be5"),
    ("menu_settings_hide_first", 0x531e2494, "040057e3"),
    ("menu_settings_hide_next", 0x531e24b8, "040054e3"),
    ("menu_settings_row_kind", 0x531e25b0, "031198e7"),
    ("menu_settings_label", 0x531e2594, "b810d3e1"),
    ("menu_settings_open", 0x531e20e8, "145092e5"),
    ("menu_settings_count_0", 0x531cf4d4, "0600a0e3"),
    ("menu_settings_draw_0", 0x531d1cb0, "0dc0a0e1"),
    ("menu_settings_apply_0", 0x531d39ac, "0dc0a0e1"),
    ("menu_settings_current_0", 0x531d5364, "0dc0a0e1"),
    ("menu_settings_count_1", 0x531cf4dc, "0200a0e3"),
    ("menu_settings_draw_1", 0x531d1cf4, "0dc0a0e1"),
    ("menu_settings_apply_1", 0x531d39dc, "0dc0a0e1"),
    ("menu_settings_current_1", 0x531d5398, "0dc0a0e1"),
    ("menu_settings_count_2", 0x531cf4e4, "0200a0e3"),
    ("menu_settings_draw_2", 0x531d1d38, "0dc0a0e1"),
    ("menu_settings_apply_2", 0x531d3a0c, "0dc0a0e1"),
    ("menu_settings_current_2", 0x531d53cc, "0dc0a0e1"),
    ("menu_settings_count_3", 0x531cf4ec, "0400a0e3"),
    ("menu_settings_draw_3", 0x531d1d7c, "0dc0a0e1"),
    ("menu_settings_apply_3", 0x531d3a3c, "0dc0a0e1"),
    ("menu_settings_current_3", 0x531d5400, "0dc0a0e1"),
    ("menu_settings_count_4", 0x531cf4f4, "0200a0e3"),
    ("menu_settings_draw_4", 0x531d1dc0, "0dc0a0e1"),
    ("menu_settings_apply_4", 0x531d3a6c, "0dc0a0e1"),
    ("menu_settings_current_4", 0x531d5434, "0dc0a0e1"),
    // SoftwareKeyboardController: the entry of its text length method, then
    // the tail calls of its copyright text load and store to the settings
    // getter (0x5329ae94) and setter (0x5333c234).
    ("menu_keyboard_length", 0x531f7054, "0dc0a0e1"),
    ("menu_keyboard_load", 0x531f7c4c, "908c02ea"),
    ("menu_keyboard_store", 0x531f7eb0, "df1005ea"),
    // The options of the native file transfer in playback.
    ("menu_transfer_count", 0x531efd2c, "0180d3e5"),
    ("menu_transfer_text", 0x531efd70, "b260f5e1"),
    ("menu_transfer_down", 0x531f0a48, "0130d3e5"),
    ("menu_transfer_ok", 0x531f154c, "0c0093e9"),
    // The end of the wireless LAN on the shooting screen.
    ("menu_wlan_ends", 0x53377ba8, "0dc0a0e1"),
    ("framing_update", 0x5318e350, "0dc0a0e1"),
    ("framing_exit", 0x5318e984, "0dc0a0e1"),
    ("framing_destroy", 0x531879e0, "0dc0a0e1"),
    ("framing_canvas", 0x5356dde4, "0dc0a0e1"),
    ("framing_children", 0x5356deb0, "6b0800eb"),
    ("framing_grid", 0x5318f0cc, "78ea0fea"),
    ("framing_capture_request_hook", 0x5374f2ac, "0010d4e5"),
    // The live-view mode function (0x5388c7b8) and the mode check (0x5363fa84).
    ("framing_live_mode", 0x5388c7d0, "0d2ffbeb"),
    ("framing_live_check", 0x5363fa9c, "5a6204eb"),
    ("picture_dng_origin", 0x538039e8, "dafaffeb"),
    ("picture_dng_size", 0x53803aa0, "e0faffeb"),
    ("framing_height_0", 0x538cfff8, "983d00e3"),
    ("framing_height_1", 0x538cffe4, "ae3ea0e3"),
    ("framing_height_2", 0x538cffcc, "7b3ea0e3"),
    ("framing_height_3", 0x538cffb8, "383400e3"),
    ("framing_screennail_inset", 0x538d00fc, "2610a0e3"),
    ("framing_thumbnail_inset", 0x538d01b4, "1010a0e3"),
    ("framing_width_0", 0x538cff28, "562da0e3"),
    ("framing_width_1", 0x538cff14, "302101e3"),
    ("framing_width_2", 0x538cff00, "c32ea0e3"),
    ("framing_width_3", 0x538cfeec, "1e2da0e3"),
    ("framing_narrow_height_3", 0x538cfef0, "5a3ea0e3"),
    ("framing_narrow_screennail", 0x538d0110, "2800a0e3"),
    ("framing_narrow_thumbnail", 0x538d01d0, "b010c3e1"),
    ("framing_classify", 0x533a2850, "6dfcffeb"),
    ("framing_image_aspect", 0x533a2c58, "6bfbffea"),
    // RawDevelopmentModel: the BL to ConvertToRawDevelopmentModelAspectRatio
    // of the initial aspect, and the BL to ConvertToCommonPropertyAspectRatio
    // before the aspect goes to the pipeline.
    ("framing_develop_aspect", 0x53374fb0, "5affffeb"),
    ("framing_develop_push", 0x53375228, "96ffffeb"),
    ("framing_develop_size", 0x533751dc, "a9ffffeb"),
    ("framing_resize_source", 0x533da26c, "0400a0e1"),
    ("framing_resize_target", 0x533d9b1c, "8e4114eb"),
    ("framing_play_aspect", 0x53696704, "0dc0a0e1"),
    ("module_gamma_dirty", 0x5391410c, "0e30d4e5"),
    ("picture_post", 0x5391a6a4, "e9ffffeb"),
    ("picture_encode_entry", 0x537034b4, "0dc0a0e1"),
    // The ImageTone call of the maker-note setter, then the adjustments fill
    // of tag 0x247 (handler 0x53810074).
    ("picture_capture_tone", 0x53810804, "1a37ffeb"),
    ("picture_capture_parameters", 0x53810080, "6a3bffeb"),
    // The movie maker note: the same two BLs in its own setter.
    ("picture_movie_tone", 0x53824988, "b9e6feeb"),
    ("picture_movie_parameters", 0x53824a2c, "ffe8feeb"),
    // The JPEG header setup (0x5380bf9c for a write, 0x5380c1fc for a rewrite):
    // the BL to the APP1 Exif setup (0x5380be00), which sets the APP7 offset
    // at writer +0x48.
    ("picture_jpeg_header", 0x5380bff0, "82ffffeb"),
    ("picture_jpeg_rewrite", 0x5380c248, "ecfeffeb"),
    ("picture_develop_tone", 0x5337506c, "d3faffeb"),
    ("framing_level_threshold", 0x539033f8, "fe5ca0e3"),
    ("framing_level_mode", 0x539032e4, "0610a0e1"),
    // LiveViewController histogram update: the BL to the 256-to-128 bin copy.
    ("framing_histogram", 0x53187a94, "06cd17eb"),
    // CORE.CROP: `mov r12, sp` after the first instruction of GetResolution,
    // `mov r1, r5` after the copy of the capture settings of a shot,
    // `mov r12, sp` at the entry of ChangeCrop, and the BL to GetCropModeIcon
    // in the live-view crop badge update.
    ("crop_resolution", 0x538cfbfc, "0dc0a0e1"),
    ("crop_shot", 0x537115a0, "0510a0e1"),
    ("crop_button", 0x5325aecc, "0dc0a0e1"),
    ("crop_badge", 0x5318888c, "bb3e08eb"),
    ("menu_scale_meters", 0x5356f498, "661e00eb"),
    ("menu_scale_five", 0x5356f4b0, "601e00eb"),
    ("menu_scale_three", 0x5356f4bc, "5d1e00eb"),
    ("menu_scale_one", 0x5356f4c8, "5a1e00eb"),
    ("menu_scale_tenth", 0x5356f4d4, "571e00eb"),
    ("menu_scale_update_entry", 0x5356fd78, "0dc0a0e1"),
    ("menu_string_text_entry", 0x5357338c, "ba3ed0e1"),
    ("crop_queue_start", 0x53725444, "dd32c5e5"),
    ("crop_queue_post", 0x53726ed4, "0dc0a0e1"),
    ("crop_queue_release", 0x5371bac8, "0400a0e1"),
    // The BLs to the live-view crop factor before the zoom of the live view.
    ("crop_live_0", 0x5362e498, "eca704eb"),
    ("crop_live_1", 0x5363427c, "739004eb"),
    ("crop_live_2", 0x53637fc8, "208104eb"),
    ("crop_live_3", 0x5363b8d8, "dc7204eb"),
    ("crop_live_4", 0x5363fb58, "3c6204eb"),
    // The entry (`mov r12, sp`) of the function that makes the live-view window.
    ("crop_window", 0x538876b8, "0dc0a0e1"),
    ("menu_develop_count", 0x531a1530, "0dc0a0e1"),
    ("menu_develop_category", 0x5336ba38, "0530d0e5"),
    ("menu_develop_value", 0x5336ba68, "0dc0a0e1"),
    ("menu_develop_row", 0x531a1d18, "0dc0a0e1"),
    ("menu_develop_current", 0x531a2478, "0dc0a0e1"),
    ("menu_develop_decide", 0x531a1f68, "0dc0a0e1"),
    ("menu_develop_open", 0x531a2df0, "0dc0a0e1"),
    ("menu_develop_fn", 0x531a29b4, "0dc0a0e1"),
    ("menu_develop_restore", 0x531a266c, "724707eb"),
    ("menu_develop_list_text", 0x531a2d2c, "784507eb"),
    ("menu_develop_top_text", 0x5319e5e0, "4b5707eb"),
    ("menu_develop_top_icon", 0x5319e874, "935607eb"),
    // The aspect list of a RAW development: the entries of the row value of
    // RawDevelopmentModel and of the aspect choice; the BL to the model
    // restore in Restore; the BLs to the aspect label in UpdateSubTitle of the
    // list and of RawDevelopmentTopController; the BL to the aspect icon of its
    // rows.
    ("menu_develop_aspect_value", 0x5336b8c4, "0dc0a0e1"),
    ("menu_develop_aspect_decide", 0x531a1eb4, "0dc0a0e1"),
    ("menu_develop_aspect_restore", 0x531a263c, "084b07eb"),
    ("menu_develop_aspect_list_text", 0x531a2cc0, "274907eb"),
    ("menu_develop_aspect_top_text", 0x5319e628, "cd5a07eb"),
    ("menu_develop_aspect_top_icon", 0x5319e8c8, "145a07eb"),
    // RawDevelopmentTopController: the default of the check of a kind of
    // row, both end tests of the loop over the kinds, the start of its pass,
    // and the defaults of the fill, decide, row name, and subtitle switches.
    ("menu_develop_top_available", 0x5319d404, "230000ea"),
    ("menu_develop_top_kinds_0", 0x5319d504, "090054e3"),
    ("menu_develop_top_kinds_1", 0x5319d540, "090054e3"),
    ("menu_develop_top_kind", 0x5319d50c, "7460efe6"),
    ("menu_develop_top_kind_fill", 0x5319e748, "6b0000ea"),
    ("menu_develop_top_decide", 0x5319de94, "5c0000ea"),
    ("menu_develop_top_name", 0x5319eab4, "1a0000ea"),
    ("menu_develop_top_value", 0x5319e504, "4e0000ea"),
    // DigitalFilterProcess SetEffectParameter (0x53701c40), and its stage
    // gate (0x537150fc, plan +0x25).
    ("grain_enable", 0x53701e14, "b537d4e5"),
    ("grain_type", 0x53701e20, "9c37d4e5"),
    ("grain_strength", 0x53701e34, "b737d4e5"),
    ("grain_size", 0x53701e58, "b637d4e5"),
    ("grain_gate", 0x5371557c, "defeffeb"),
    // The grain tables: `mov r0, #0x200` after the luma amplitude load.
    ("grain_amplitude", 0x5389e3c8, "020ca0e3"),
    // Partial Color on the parameter page of the development: the reads of its row
    // table 0x53d9a1d8 (in 0x531a5b18, 0x531a7ea4, 0x531a8298, 0x531a8d9c,
    // 0x531a8ee4, 0x531a8fdc, two in 0x531a9210, 0x531a95c4, 0x531a9744,
    // 0x531a9af0, 0x531a9f88, two in 0x531aa04c, and 0x531aa18c), the entries of
    // the model getter and setter of the filter and of the map of a filter value
    // to a level (0x531a558c), the load of the value of a level before the call
    // of the setter, the calls of the filter row setup 0x531a7144 to the native
    // default and to FW_SLIDER_INIT, and the call of the filter row text
    // 0x531a918c to the native text of a value.
    ("menu_develop_rows_0", 0x531a5b5c, "823193e7"),
    ("menu_develop_rows_1", 0x531a7ed8, "823193e7"),
    ("menu_develop_rows_2", 0x531a82e0, "812192e7"),
    ("menu_develop_rows_3", 0x531a8dd4, "823183e0"),
    ("menu_develop_rows_4", 0x531a8f1c, "823183e0"),
    ("menu_develop_rows_5", 0x531a9014, "823193e7"),
    ("menu_develop_rows_6", 0x531a923c, "821183e0"),
    ("menu_develop_rows_7", 0x531a9240, "825193e7"),
    ("menu_develop_rows_8", 0x531a9610, "823193e7"),
    ("menu_develop_rows_9", 0x531a9778, "823193e7"),
    ("menu_develop_rows_10", 0x531a9b44, "823193e7"),
    ("menu_develop_rows_11", 0x531a9fdc, "823183e0"),
    ("menu_develop_rows_12", 0x531aa0d0, "823193e7"),
    ("menu_develop_rows_13", 0x531aa148, "823193e7"),
    ("menu_develop_rows_14", 0x531aa1e0, "823193e7"),
    ("menu_develop_get_10", 0x5336c7d0, "9c10d0e5"),
    ("menu_develop_set_10", 0x53372c18, "04e02de5"),
    ("menu_develop_keep_level", 0x531a558c, "0dc0a0e1"),
    ("menu_develop_keep_value", 0x531a9cf0, "0510d0e7"),
    ("menu_develop_mark_10", 0x531a7188, "951807eb"),
    ("menu_develop_filter_init", 0x531a71e8, "79510feb"),
    ("menu_develop_filter_text", 0x531a91d8, "a8ffffeb"),
    // The Filter Effect row of ImageControlDetailController: the model
    // setter of the filter (0x533b6b1c), the BL of the current slider value
    // to the model getter (0x533b6d4c), the slider setup (0x531c8158): its
    // call to the native default and to FW_SLIDER_INIT, and the branch of the
    // row text to the native text of a value.
    ("menu_parameter_set_10", 0x533b6b1c, "0dc0a0e1"),
    ("menu_parameter_row_10", 0x531caaf4, "94b007eb"),
    ("menu_parameter_mark_10", 0x531c818c, "eafc07eb"),
    ("menu_parameter_filter_init", 0x531c81d8, "7dcd0eeb"),
    ("menu_parameter_filter_text", 0x5339b34c, "c5ffffea"),
    // The reads of the row table of the page (0x53d9a458): the flags of a
    // row, the count of the rows, the rows at the page start, and the kind of
    // a row.
    ("menu_parameter_rows_0", 0x531c9e70, "82219ce7"),
    ("menu_parameter_rows_1", 0x531c9f1c, "823183e0"),
    ("menu_parameter_rows_2", 0x531ca400, "83719ce7"),
    ("menu_parameter_rows_3", 0x531ca660, "823193e7"),
    // The map of a value to a level after the read of the current value, and
    // the load of the value of a level before the call of the model setter.
    ("menu_parameter_keep_level", 0x531caaf8, "5cefffeb"),
    ("menu_parameter_keep_value", 0x531cb3e8, "0610d3e7"),
    // AeModel's apply of a dial position (0x53257d80): the BL to
    // UserModeModel::SetUserMode (0x533e5498).
    ("menu_dial", 0x53257de4, "ab3506eb"),
    // The entry of the assign of a user mode (FW_USER_MODE_ASSIGN), which
    // the native Assign User Mode Dial and the core call.
    ("menu_dial_save", 0x533e54b4, "000090e5"),
    // The BL to the R2Y stripe dispatch of StillMake, and the instruction
    // after the resize of BackResize.
    ("canvas_r2y", 0x53701460, "23feffeb"),
    ("canvas_resize", 0x536fb858, "28201be5"),
    // The BL that copies the picture of the review after a shot into the
    // playback.
    ("canvas_review", 0x5369bc58, "c3dd08eb"),
    // The BLs of DigitalFilterProcess to the filter step of Shading and
    // Clarity (0x538a6c0c).
    ("canvas_filter_0", 0x53702054, "ec9206eb"),
    ("canvas_filter_1", 0x537026e0, "499106eb"),
    ("menu_battery_mode", 0x53189058, "030053e3"),
    ("menu_battery_icon", 0x5339a1e8, "010051e3"),
    ("menu_goodbye", 0x53262338, "01119ce7"),
    ("menu_goodbye_text_0", 0x531b915c, "0dc0a0e1"),
    ("menu_goodbye_text_1", 0x531b9230, "0dc0a0e1"),
    // The DNG writer: the add of the Copyright entry to IFD0.
    ("picture_dng_xmp", 0x53801050, "981208e3"),
    // The BL of the DNG writer to its layout, once for each DNG.
    ("picture_dng_layout", 0x53803110, "33ffffeb"),
    // The tag setter of the DNG writer: its first instruction.
    ("picture_dng_set", 0x538037f8, "0dc0a0e1"),
    // The BL of the JPEG writer to the layout of its Exif segment.
    ("picture_exif_prepare", 0x5380a730, "3fffffeb"),
    // The BL of the Exif setter of the JPEG writer to the base setter.
    ("picture_exif_version", 0x5380806c, "e8d8ffeb"),
    // The DNG writer: `movw r1, #0x9204` of the ExposureBiasValue entry.
    ("picture_dng_offset", 0x53801ce8, "041209e3"),
    // The end test of the list of sizes that the camera resizes for a phone.
    ("picture_transfer_size", 0x537b21c4, "000052e3"),
    // The AF (runtime/focus.h): the store of the AF state, the junction of
    // ApplySnapDistance, the branch past the root of the margin, the MOVTs of
    // the AF tables, and the drive choices.
    ("focus_state", 0x5339d278, "0000c3e5"),
    ("focus_snap", 0x5339dc30, "0500a0e1"),
    ("focus_margin", 0x536036a0, "0900008a"),
    ("focus_base", 0x53603648, "ea0345e3"),
    ("focus_falls_0", 0x53603260, "ea1345e3"),
    ("focus_falls_1", 0x536032e8, "ea1345e3"),
    ("focus_floor_0", 0x53603554, "ea1345e3"),
    ("focus_afc", 0x535f1c24, "0100a013"),
    // CORE.FLASH_COMP: the last add of the flash exposure in EV,
    // `vadd.f32 s0, s16, s0`.
    ("flash_exposure", 0x53678578, "000a38ee"),
    // CORE.FLASH_MODE and CORE.FLASH_SLOWEST: the BL to the exposure program
    // of a shot with the flash.
    ("flash_program", 0x5367aaa8, "41ffffeb"),
    // CORE.FLASH_POWER: the BL that sends the command of the flash when the
    // camera turns off.
    ("flash_power_off", 0x53a7371c, "5afeffeb"),
    // CORE.FLASH_SYNC: the length of the timer of the flash trigger of a
    // shot, `sub r3, r3, #5`, then the hold of the trigger after it fires
    // while the exposure lasts, `sub r3, r2, #1488`.
    ("flash_sync", 0x536579c0, "053043e2"),
    ("flash_sync_hold", 0x53657830, "5d3e42e2"),
    // CORE.EXPPRV: the BLs of the auto exposure of the live view to the
    // getter of the exposure program, then to the getter of the exposure bias.
    ("exposure_program_0", 0x536692b8, "bf6600eb"),
    ("exposure_program_1", 0x5366b13c, "1e5f00eb"),
    ("exposure_program_2", 0x5366c430, "615a00eb"),
    ("exposure_program_3", 0x5366c6dc, "b65900eb"),
    ("exposure_bias", 0x5366b12c, "6a6100eb"),
];

/// The stock instructions around the processing hooks.
const CONTEXTS: &[(u32, &str)] = &[
    // Normalizer BL, then the type-table getters, the record store, and the
    // MultiAxial set store.
    (0x53912c70, "d8f9ffeb"),
    (
        0x53912d3c,
        "34a01be50a10a0e10600a0e18d4c00eb080084e50a10a0e10600a0e1944c00eb0c0084e5",
    ),
    // Packet: the last field store before the native tail.
    (0x53913184, "943195e5903084e5255000eb"),
    // Gamma stage: the custom-curve flag and the curve getter BL.
    (0x5391e360, "9b10d1e5"),
    (0x5391e76c, "231a00eb"),
    // Gamma stage frame, the end of its custom-curve path (table-build flag and
    // GAMMA_BUILT), and its epilogue, which the curve cache relies on.
    (
        0x5391e340,
        "0dc0a0e1bc3904e3f0df2de904b04ce20120a0e1353445e334d04de254100be5",
    ),
    (0x5391e364, "58300be5003093e5000051e3142092e550000be5"),
    (
        0x5391e730,
        "50301be5034a83e20130a0e30a38c4e50030a0e32c3884e5",
    ),
    (0x5391e628, "28d04be2f0af9de8"),
    // LiveViewController's Image Control widget: load native type, map, assign.
    (0x53187f88, "ec3494e5401ad3e52e3d08eb"),
];

const INSTRUCTION_PATCHES: &[InstructionPatch] = &[
    // ImageTone extraction compares each native tag value. Its default case
    // stores 0x10000 | (tag - 0x100), as on GR III, instead of 0.
    (0x537d8a54, "0020a0e3", "ff2c80e2"),
];

const FRAMING_PATCHES: &[InstructionPatch] = &[];

/// The startup `.data` literals, as on GR III, and the icon catalog getter
/// (`movw r0` / `movt r0`, 0x55013410), which patched firmware moves into the
/// RTOS tail when it adds icons.
const GUARDS: &[(u32, &str)] = &[
    (0x53000450, "40b637540000005580740500"),
    (0x533ef604, "100403e3010545e3"),
];
