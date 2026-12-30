//! GR IV and GR IV HDF 1.20, the build of 2026-05-28 that GR IV 30th
//! Anniversary Edition cameras have from the factory. Ricoh publishes a later
//! 1.20 build (`gr4-1.20`). This build has the menus and the settings layout of
//! that build, but the processing function, the Image Control tables, the
//! parameter getters, playback detail, and Grain of 1.11. Its addresses come
//! from both builds; the image is a dump of a camera. Not tested on a camera.

use super::{gr4, Download, ImageControl, Source, Target};
use crate::components::{InstructionPatch, Layout, Site};

pub const TARGET: Target = Target {
    name: "gr4-1.20-0528",
    family: &gr4::FAMILY,
    firmware: "GR IV 1.20 (2026-05-28 build)",
    firmware_sha256: "dedeeb58ce8e0aee7522b699c1df3270b3601bc73b1a6cc31926c84a7516037b",
    decoded_sha256: "dedeeb58ce8e0aee7522b699c1df3270b3601bc73b1a6cc31926c84a7516037b",
    download: Download {
        zip: "gr4_v120_0528.zip",
        zip_sha256: "62274772b8d0580a9344410bc5ebdc134783eed63c702497770a18f5b6bac6d7",
        file: "RTOS.BIN",
        source: Source::Dump,
    },
    identities: &[0x0a001401],
    data_start: 0x55000000,
    data_source: 0x543aa600,
    data_size: 0x583c0,
    array_table: 0x553b596c,
    array_count: 0x553b4558,
    heap_min: 0x55838d94,
    heap_end: 0x60000000,
    english_slot: 0x5500211c,
    // The drawer of the icon manager singleton (0x55082f28 + 0x10).
    pixel_base_slot: 0x55082f38,
    pixel_base_indirect: true,
    native_tone_page: Some(0x81),
    model_record: Some((0x553a22f8, 0x19)),
    layout: &LAYOUT,
    image_control: Some(&IMAGE_CONTROL),
    // As on 1.11: the settings domain follows the vtable of the capture
    // property singleton, and the icon drawer is +0x10 in the icon manager.
    relocation_bases: &[(0x5537b080, 0x5537b07c), (0x55082f38, 0x55082f28)],
    site_windows: &[],
};

/// The tables of 1.11: 0x22 entries for each model variant, and no 1.20
/// monochrome types.
pub const IMAGE_CONTROL: ImageControl = ImageControl {
    tables: [0x550546c0, 0x55054444, 0x55053c34],
    table_bytes: 408,
    record: 0x5501bcfc,
    coefficients: 0x54078130,
    record_tail: [0x540781b8, 0x54078350, 0x54078408, 0x54077df8],
    base_gamma: 0x540add94,
    settings_domain: 0x5537b080,
    settings_type: 0x79c,
    type_count: 31,
};

/// The tail after the RTOS image (0x544029c0), with the regions of 1.11.
pub const LAYOUT: Layout = Layout {
    define: "-DGRKIT_TARGET_GR4_120_0528",
    tail: 0x54403000,
    contexts: CONTEXTS,
    sites: SITES,
    instruction_patches: INSTRUCTION_PATCHES,
    framing_patches: FRAMING_PATCHES,
    guards: GUARDS,
};

const SITES: &[Site] = &[
    ("module_parameters", 0x53934018, "d8f9ffeb"),
    ("module_processing", 0x539340e8, "0a10a0e1"),
    ("module_record", 0x539340f4, "080084e5"),
    ("module_multiaxial", 0x53934104, "0c0084e5"),
    ("module_packet", 0x53934530, "903084e5"),
    ("module_gamma_flag", 0x5393f708, "9b10d1e5"),
    ("module_gamma_curves", 0x5393fb14, "231a00eb"),
    ("menu_native_touch_0", 0x531c05a8, "fc31d0e5"),
    ("menu_native_touch_1", 0x531c05bc, "fc31d0e5"),
    ("menu_native_touch_2", 0x531c05d0, "fc31d0e5"),
    ("menu_native_touch_3", 0x531c05e4, "fc31d0e5"),
    ("menu_native_touch_4", 0x531c05f8, "fc31d0e5"),
    ("menu_destroy", 0x531bad94, "0dc0a0e1"),
    ("menu_refresh", 0x531bff98, "0dc0a0e1"),
    ("menu_event", 0x531c0404, "b030d1e1"),
    ("menu_exit", 0x531c0150, "fc11d0e5"),
    ("menu_changed", 0x531bff5c, "0dc0a0e1"),
    ("menu_apply", 0x531bfaa4, "0dc0a0e1"),
    ("menu_text_measure", 0x53591c00, "077193e7"),
    ("menu_text_draw", 0x53592610, "073193e7"),
    ("menu_tick_type", 0x531be8fc, "13feffeb"),
    ("menu_native_adj_apply", 0x531bb9a8, "0dc0a0e1"),
    ("menu_native_dialog_apply", 0x531c6464, "0dc0a0e1"),
    ("menu_native_page_event", 0x531c6f2c, "0dc0a0e1"),
    ("menu_native_page_exit", 0x531c5b88, "0dc0a0e1"),
    ("menu_icon_lookup", 0x5323eb94, "0dc0a0e1"),
    // The icon ID is compared with an immediate limit (NATIVE_ICON_LIMIT), and
    // `bhs` takes the out-of-range path (`bhi` on gr4-1.20).
    ("menu_icon_limit", 0x5323f45c, "b10f57e3"),
    ("menu_icon_entry", 0x5323f4fc, "073190e7"),
    ("menu_viewfinder_icon", 0x53188ba0, "417008eb"),
    ("menu_playback_icon", 0x531922d0, "9f8708eb"),
    ("menu_playback_detail", 0x533b4f38, "7af0ffeb"),
    ("menu_parameter_start", 0x531cc29c, "0dc0a0e1"),
    ("menu_parameter_kinds", 0x531cc314, "51edffeb"),
    ("menu_parameter_snapshot_0", 0x531cc2e0, "fa0208eb"),
    ("menu_parameter_snapshot_1", 0x531cc34c, "df0208eb"),
    ("menu_parameter_event", 0x531cc12c, "b030d1e1"),
    ("menu_parameter_get_0", 0x533c4ab0, "0dc0a0e1"),
    ("menu_parameter_get_1", 0x533c5198, "0dc0a0e1"),
    ("menu_parameter_get_2", 0x533c5880, "0dc0a0e1"),
    ("menu_parameter_get_3", 0x533c62a8, "0dc0a0e1"),
    ("menu_parameter_get_4", 0x533c6cd0, "0dc0a0e1"),
    ("menu_parameter_get_5", 0x533c76f8, "0dc0a0e1"),
    ("menu_parameter_get_6", 0x533c8120, "0dc0a0e1"),
    ("menu_parameter_get_7", 0x533ca738, "0dc0a0e1"),
    ("menu_parameter_get_8", 0x533cb160, "0dc0a0e1"),
    ("menu_parameter_set_0", 0x533c40ac, "0dc0a0e1"),
    ("menu_parameter_set_1", 0x533c40fc, "0dc0a0e1"),
    ("menu_parameter_set_2", 0x533c414c, "0dc0a0e1"),
    ("menu_parameter_set_3", 0x533c419c, "0dc0a0e1"),
    ("menu_parameter_set_4", 0x533c41ec, "0dc0a0e1"),
    ("menu_parameter_set_5", 0x533c423c, "0dc0a0e1"),
    ("menu_parameter_set_6", 0x533c428c, "0dc0a0e1"),
    ("menu_parameter_set_7", 0x533c450c, "0dc0a0e1"),
    ("menu_parameter_set_8", 0x533c455c, "0dc0a0e1"),
    ("menu_parameter_row_0", 0x533a7f08, "743f0feb"),
    ("menu_parameter_row_1", 0x533a8024, "3e3f0feb"),
    ("menu_parameter_row_2", 0x533a8140, "083f0feb"),
    ("menu_parameter_row_3", 0x533a825c, "d23e0feb"),
    ("menu_parameter_row_4", 0x533a8378, "9c3e0feb"),
    ("menu_parameter_row_5", 0x533a8494, "663e0feb"),
    ("menu_parameter_row_6", 0x533a85b0, "303e0feb"),
    ("menu_parameter_row_7", 0x533a8cb0, "093d0feb"),
    ("menu_parameter_row_8", 0x533a8dcc, "d33c0feb"),
    ("menu_settings_change", 0x53183a4c, "0dc0a0e1"),
    ("menu_info_update", 0x531fd70c, "0dc0a0e1"),
    ("menu_tab_next", 0x531b3f4c, "0dc0a0e1"),
    ("menu_tab_prev", 0x531b402c, "0dc0a0e1"),
    ("menu_tab_tap", 0x531b43ac, "b021d0e5"),
    ("menu_tab_strip", 0x531b39c0, "0dc0a0e1"),
    ("menu_tab_store", 0x531b3678, "e8ffffeb"),
    ("menu_tab_enter", 0x531b4278, "98fcffeb"),
    ("menu_timer_dispatch", 0x53260640, "402090e5"),
    ("menu_check_factory", 0x53186b7c, "2e3100e3"),
    ("menu_check_lines", 0x531d7bec, "96df0eeb"),
    ("menu_check_dot", 0x531db8f4, "52f90eeb"),
    ("menu_settings_kinds_r3_0", 0x531e2eac, "dc3345e3"),
    ("menu_settings_kinds_r2", 0x531e2f14, "dc2345e3"),
    ("menu_settings_kinds_r8", 0x531e3284, "dc8345e3"),
    ("menu_settings_kinds_r5", 0x531e34ac, "dc5345e3"),
    ("menu_settings_kinds_r3_1", 0x531e3580, "dc3345e3"),
    ("menu_settings_build", 0x531e3240, "1cc04be5"),
    ("menu_settings_hide_first", 0x531e32d4, "040057e3"),
    ("menu_settings_hide_next", 0x531e32f8, "040054e3"),
    ("menu_settings_row_kind", 0x531e33f0, "031198e7"),
    ("menu_settings_label", 0x531e33d4, "b810d3e1"),
    ("menu_settings_open", 0x531e2f28, "145092e5"),
    ("menu_settings_count_0", 0x531d00ac, "0600a0e3"),
    ("menu_settings_draw_0", 0x531d296c, "0dc0a0e1"),
    ("menu_settings_apply_0", 0x531d46dc, "0dc0a0e1"),
    ("menu_settings_current_0", 0x531d60f8, "0dc0a0e1"),
    ("menu_settings_count_1", 0x531d00b4, "0200a0e3"),
    ("menu_settings_draw_1", 0x531d29b0, "0dc0a0e1"),
    ("menu_settings_apply_1", 0x531d470c, "0dc0a0e1"),
    ("menu_settings_current_1", 0x531d612c, "0dc0a0e1"),
    ("menu_settings_count_2", 0x531d00bc, "0200a0e3"),
    ("menu_settings_draw_2", 0x531d29f4, "0dc0a0e1"),
    ("menu_settings_apply_2", 0x531d473c, "0dc0a0e1"),
    ("menu_settings_current_2", 0x531d6160, "0dc0a0e1"),
    ("menu_settings_count_3", 0x531d00c4, "0400a0e3"),
    ("menu_settings_draw_3", 0x531d2a38, "0dc0a0e1"),
    ("menu_settings_apply_3", 0x531d476c, "0dc0a0e1"),
    ("menu_settings_current_3", 0x531d6194, "0dc0a0e1"),
    ("menu_settings_count_4", 0x531d00cc, "0200a0e3"),
    ("menu_settings_draw_4", 0x531d2a7c, "0dc0a0e1"),
    ("menu_settings_apply_4", 0x531d479c, "0dc0a0e1"),
    ("menu_settings_current_4", 0x531d61c8, "0dc0a0e1"),
    // SoftwareKeyboardController: the entry of its text length method, then
    // the tail calls of its copyright text load and store to the settings
    // getter (0x5329e18c) and setter (0x53340600).
    ("menu_keyboard_length", 0x531f7e94, "0dc0a0e1"),
    ("menu_keyboard_load", 0x531f8a8c, "be9502ea"),
    ("menu_keyboard_store", 0x531f8cf0, "421e05ea"),
    // The options of the native file transfer in playback.
    ("menu_transfer_count", 0x531f0b6c, "0180d3e5"),
    ("menu_transfer_text", 0x531f0bb0, "b260f5e1"),
    ("menu_transfer_down", 0x531f1888, "0130d3e5"),
    ("menu_transfer_ok", 0x531f238c, "0c0093e9"),
    // The end of the wireless LAN on the shooting screen.
    ("menu_wlan_ends", 0x53385348, "0dc0a0e1"),
    ("framing_update", 0x5318ef60, "0dc0a0e1"),
    ("framing_exit", 0x5318f594, "0dc0a0e1"),
    ("framing_destroy", 0x531885f0, "0dc0a0e1"),
    ("framing_canvas", 0x5358cee0, "0dc0a0e1"),
    ("framing_children", 0x5358cfac, "6c0800eb"),
    ("framing_grid", 0x5318fcdc, "b66310ea"),
    ("framing_capture_request_hook", 0x5376f420, "0010d4e5"),
    // The live-view mode function (0x538ad808) and the mode check (0x5365f164).
    ("framing_live_mode", 0x538ad820, "742bfbeb"),
    ("framing_live_check", 0x5365f17c, "1d6504eb"),
    ("picture_dng_origin", 0x53824a48, "dafaffeb"),
    ("picture_dng_size", 0x53824b00, "e0faffeb"),
    ("framing_height_0", 0x538f1050, "983d00e3"),
    ("framing_height_1", 0x538f103c, "ae3ea0e3"),
    ("framing_height_2", 0x538f1024, "7b3ea0e3"),
    ("framing_height_3", 0x538f1010, "383400e3"),
    ("framing_screennail_inset", 0x538f1154, "2610a0e3"),
    ("framing_thumbnail_inset", 0x538f120c, "1010a0e3"),
    ("framing_width_0", 0x538f0f80, "562da0e3"),
    ("framing_width_1", 0x538f0f6c, "302101e3"),
    ("framing_width_2", 0x538f0f58, "c32ea0e3"),
    ("framing_width_3", 0x538f0f44, "1e2da0e3"),
    ("framing_narrow_height_3", 0x538f0f48, "5a3ea0e3"),
    ("framing_narrow_screennail", 0x538f1168, "2800a0e3"),
    ("framing_narrow_thumbnail", 0x538f1228, "b010c3e1"),
    ("framing_classify", 0x533b0174, "53fcffeb"),
    ("framing_image_aspect", 0x533b057c, "51fbffea"),
    ("framing_develop_aspect", 0x5338277c, "5affffeb"),
    ("framing_develop_push", 0x533829f4, "96ffffeb"),
    ("framing_develop_size", 0x533829a8, "a9ffffeb"),
    ("framing_resize_source", 0x533e7c48, "0400a0e1"),
    ("framing_resize_target", 0x533e74f8, "d58f14eb"),
    ("framing_play_aspect", 0x536b5bcc, "0dc0a0e1"),
    ("module_gamma_dirty", 0x539354b4, "0e30d4e5"),
    ("picture_post", 0x5393ba4c, "e9ffffeb"),
    ("picture_encode_entry", 0x53722b60, "0dc0a0e1"),
    // The ImageTone call of the maker-note setter, then the adjustments fill
    // of tag 0x247 (handler 0x538310d4).
    ("picture_capture_tone", 0x53831864, "1c37ffeb"),
    ("picture_capture_parameters", 0x538310e0, "6c3bffeb"),
    // The movie maker note: the same two BLs in its own setter.
    ("picture_movie_tone", 0x538459e0, "bde6feeb"),
    ("picture_movie_parameters", 0x53845a84, "03e9feeb"),
    // The JPEG header setup (0x5382cffc for a write, 0x5382d25c for a rewrite):
    // the BL to the APP1 Exif setup (0x5382ce60), which sets the APP7 offset
    // at writer +0x48.
    ("picture_jpeg_header", 0x5382d050, "82ffffeb"),
    ("picture_jpeg_rewrite", 0x5382d2a8, "ecfeffeb"),
    ("picture_develop_tone", 0x53382838, "d3faffeb"),
    ("framing_level_threshold", 0x539247a0, "fe5ca0e3"),
    ("framing_level_mode", 0x5392468c, "0610a0e1"),
    // LiveViewController histogram update: the BL to the 256-to-128 bin copy.
    ("framing_histogram", 0x531886a4, "e24d18eb"),
    // CORE.CROP: `mov r12, sp` after the first instruction of GetResolution,
    // `mov r1, r5` after the copy of the capture settings of a shot,
    // `mov r12, sp` at the entry of ChangeCrop, and the BL to GetCropModeIcon
    // in the live-view crop badge update.
    ("crop_resolution", 0x538f0c54, "0dc0a0e1"),
    ("crop_shot", 0x53730c50, "0510a0e1"),
    ("crop_button", 0x5325bf24, "0dc0a0e1"),
    ("crop_badge", 0x5318949c, "cf7108eb"),
    ("menu_scale_meters", 0x5358e598, "671e00eb"),
    ("menu_scale_five", 0x5358e5b0, "611e00eb"),
    ("menu_scale_three", 0x5358e5bc, "5e1e00eb"),
    ("menu_scale_one", 0x5358e5c8, "5b1e00eb"),
    ("menu_scale_tenth", 0x5358e5d4, "581e00eb"),
    ("menu_scale_update_entry", 0x5358ee78, "0dc0a0e1"),
    ("menu_string_text_entry", 0x5359248c, "ba3ed0e1"),
    ("crop_queue_start", 0x53744b18, "dd32c5e5"),
    ("crop_queue_post", 0x537465a8, "0dc0a0e1"),
    ("crop_queue_release", 0x5373b19c, "0400a0e1"),
    // The BLs to the live-view crop factor before the zoom of the live view.
    ("crop_live_0", 0x5364db78, "afaa04eb"),
    ("crop_live_1", 0x5365395c, "369304eb"),
    ("crop_live_2", 0x536576a8, "e38304eb"),
    ("crop_live_3", 0x5365afb8, "9f7504eb"),
    ("crop_live_4", 0x5365f238, "ff6404eb"),
    // The entry (`mov r12, sp`) of the function that makes the live-view window.
    ("crop_window", 0x538a8708, "0dc0a0e1"),
    ("menu_develop_count", 0x531a213c, "0dc0a0e1"),
    ("menu_develop_category", 0x533791ec, "0530d0e5"),
    ("menu_develop_value", 0x5337921c, "0dc0a0e1"),
    ("menu_develop_row", 0x531a2924, "0dc0a0e1"),
    ("menu_develop_current", 0x531a3084, "0dc0a0e1"),
    ("menu_develop_decide", 0x531a2b74, "0dc0a0e1"),
    ("menu_develop_open", 0x531a39fc, "0dc0a0e1"),
    ("menu_develop_fn", 0x531a35c0, "0dc0a0e1"),
    ("menu_develop_restore", 0x531a3278, "627a07eb"),
    ("menu_develop_list_text", 0x531a3938, "687807eb"),
    ("menu_develop_top_text", 0x5319f1ec, "3b8a07eb"),
    ("menu_develop_top_icon", 0x5319f480, "838907eb"),
    // The aspect list of a RAW development: the entries of the row value of
    // RawDevelopmentModel and of the aspect choice; the BL to the model
    // restore in Restore; the BLs to the aspect label in UpdateSubTitle of the
    // list and of RawDevelopmentTopController; the BL to the aspect icon of its
    // rows.
    ("menu_develop_aspect_value", 0x53379078, "0dc0a0e1"),
    ("menu_develop_aspect_decide", 0x531a2ac0, "0dc0a0e1"),
    ("menu_develop_aspect_restore", 0x531a3248, "f87d07eb"),
    ("menu_develop_aspect_list_text", 0x531a38cc, "177c07eb"),
    ("menu_develop_aspect_top_text", 0x5319f234, "bd8d07eb"),
    ("menu_develop_aspect_top_icon", 0x5319f4d4, "048d07eb"),
    // RawDevelopmentTopController: the default of the check of a kind of
    // row, both end tests of the loop over the kinds, the start of its pass,
    // and the defaults of the fill, decide, row name, and subtitle switches.
    ("menu_develop_top_available", 0x5319e010, "230000ea"),
    ("menu_develop_top_kinds_0", 0x5319e110, "090054e3"),
    ("menu_develop_top_kinds_1", 0x5319e14c, "090054e3"),
    ("menu_develop_top_kind", 0x5319e118, "7460efe6"),
    ("menu_develop_top_kind_fill", 0x5319f354, "6b0000ea"),
    ("menu_develop_top_decide", 0x5319eaa0, "5c0000ea"),
    ("menu_develop_top_name", 0x5319f6c0, "1a0000ea"),
    ("menu_develop_top_value", 0x5319f110, "4e0000ea"),
    // DigitalFilterProcess SetEffectParameter (0x537212ec), and its stage
    // gate (0x537347ac, plan +0x25).
    ("grain_enable", 0x537214c0, "b537d4e5"),
    ("grain_type", 0x537214cc, "9c37d4e5"),
    ("grain_strength", 0x537214e0, "b737d4e5"),
    ("grain_size", 0x53721504, "b637d4e5"),
    ("grain_gate", 0x53734c2c, "defeffeb"),
    // The grain tables: `mov r0, #0x200` after the luma amplitude load.
    ("grain_amplitude", 0x538bf418, "020ca0e3"),
    // Partial Color on the parameter page of the development: the reads of its row
    // table 0x53dbcf38 (in 0x531a6724, 0x531a8ab0, 0x531a8ea4, 0x531a99a8,
    // 0x531a9af0, 0x531a9be8, two in 0x531a9e1c, 0x531aa1d0, 0x531aa350,
    // 0x531aa6fc, 0x531aab94, two in 0x531aac58, and 0x531aad98), the entries of
    // the model getter and setter of the filter and of the map of a filter value
    // to a level (0x531a6198), the load of the value of a level before the call
    // of the setter, the calls of the filter row setup 0x531a7d50 to the native
    // default and to FW_SLIDER_INIT, and the call of the filter row text
    // 0x531a9d98 to the native text of a value.
    ("menu_develop_rows_0", 0x531a6768, "823193e7"),
    ("menu_develop_rows_1", 0x531a8ae4, "823193e7"),
    ("menu_develop_rows_2", 0x531a8eec, "812192e7"),
    ("menu_develop_rows_3", 0x531a99e0, "823183e0"),
    ("menu_develop_rows_4", 0x531a9b28, "823183e0"),
    ("menu_develop_rows_5", 0x531a9c20, "823193e7"),
    ("menu_develop_rows_6", 0x531a9e48, "821183e0"),
    ("menu_develop_rows_7", 0x531a9e4c, "825193e7"),
    ("menu_develop_rows_8", 0x531aa21c, "823193e7"),
    ("menu_develop_rows_9", 0x531aa384, "823193e7"),
    ("menu_develop_rows_10", 0x531aa750, "823193e7"),
    ("menu_develop_rows_11", 0x531aabe8, "823183e0"),
    ("menu_develop_rows_12", 0x531aacdc, "823193e7"),
    ("menu_develop_rows_13", 0x531aad54, "823193e7"),
    ("menu_develop_rows_14", 0x531aadec, "823193e7"),
    ("menu_develop_get_10", 0x53379f84, "9c10d0e5"),
    ("menu_develop_set_10", 0x533803e4, "04e02de5"),
    ("menu_develop_keep_level", 0x531a6198, "0dc0a0e1"),
    ("menu_develop_keep_value", 0x531aa8fc, "0510d0e7"),
    ("menu_develop_mark_10", 0x531a7d94, "7f4b07eb"),
    ("menu_develop_filter_init", 0x531a7df4, "b7ca0feb"),
    ("menu_develop_filter_text", 0x531a9de4, "a8ffffeb"),
    // The Filter Effect row of ImageControlDetailController: the model
    // setter of the filter (0x533c44bc), the BL of the current slider value
    // to the model getter (0x533c46ec), the slider setup (0x531c8d28): its
    // call to the native default and to FW_SLIDER_INIT, and the branch of the
    // row text to the native text of a value.
    ("menu_parameter_set_10", 0x533c44bc, "0dc0a0e1"),
    ("menu_parameter_row_10", 0x531cb6c4, "08e407eb"),
    ("menu_parameter_mark_10", 0x531c8d5c, "5e3008eb"),
    ("menu_parameter_filter_init", 0x531c8da8, "ca460feb"),
    ("menu_parameter_filter_text", 0x533a8bac, "c5ffffea"),
    // The reads of the row table of the page (0x53dbd1b8): the flags of a
    // row, the count of the rows, the rows at the page start, and the kind of
    // a row.
    ("menu_parameter_rows_0", 0x531caa40, "82219ce7"),
    ("menu_parameter_rows_1", 0x531caaec, "823183e0"),
    ("menu_parameter_rows_2", 0x531cafd0, "83719ce7"),
    ("menu_parameter_rows_3", 0x531cb230, "823193e7"),
    // The map of a value to a level after the read of the current value, and
    // the load of the value of a level before the call of the model setter.
    ("menu_parameter_keep_level", 0x531cb6c8, "5cefffeb"),
    ("menu_parameter_keep_value", 0x531cbfb8, "0610d3e7"),
    // AeModel's apply of a dial position (0x53258dd4): the BL to
    // UserModeModel::SetUserMode (0x533f3090).
    ("menu_dial", 0x53258e38, "946806eb"),
    // The entry of the assign of a user mode (FW_USER_MODE_ASSIGN), which
    // the native Assign User Mode Dial and the core call.
    ("menu_dial_save", 0x533f30ac, "000090e5"),
    // The BL to the R2Y stripe dispatch of StillMake, and the instruction
    // after the resize of BackResize.
    ("canvas_r2y", 0x53720b0c, "23feffeb"),
    ("canvas_resize", 0x5371af04, "28201be5"),
    // The BL that copies the picture of the review after a shot into the
    // playback.
    ("canvas_review", 0x536bb128, "a5e408eb"),
    // The BLs of DigitalFilterProcess to the filter step of Shading and
    // Clarity (0x538c7c5c).
    ("canvas_filter_0", 0x53721700, "559906eb"),
    ("canvas_filter_1", 0x53721d8c, "b29706eb"),
    ("menu_battery_mode", 0x53189c68, "030053e3"),
    ("menu_battery_icon", 0x533a7a48, "010051e3"),
    ("menu_goodbye", 0x532637d8, "9b9a14eb"),
    ("menu_goodbye_text_0", 0x531b9dc0, "0dc0a0e1"),
    ("menu_goodbye_text_1", 0x531b9e94, "0dc0a0e1"),
    // The DNG writer: the add of the Copyright entry to IFD0.
    ("picture_dng_xmp", 0x538220b0, "981208e3"),
    // The BL of the DNG writer to its layout, once for each DNG.
    ("picture_dng_layout", 0x53824170, "33ffffeb"),
    // The tag setter of the DNG writer: its first instruction.
    ("picture_dng_set", 0x53824858, "0dc0a0e1"),
    // The BL of the JPEG writer to the layout of its Exif segment.
    ("picture_exif_prepare", 0x5382b790, "3fffffeb"),
    // The BL of the Exif setter of the JPEG writer to the base setter.
    ("picture_exif_version", 0x538290cc, "e8d8ffeb"),
    // The DNG writer: `movw r1, #0x9204` of the ExposureBiasValue entry.
    ("picture_dng_offset", 0x53822d48, "041209e3"),
    // The end test of the list of sizes that the camera resizes for a phone.
    ("picture_transfer_size", 0x537d3204, "000052e3"),
    // The AF (runtime/focus.h): the store of the AF state, the junction of
    // ApplySnapDistance, the branch past the root of the margin, the MOVTs of
    // the AF tables, and the drive choices.
    ("focus_state", 0x533aaad8, "0000c3e5"),
    ("focus_snap", 0x533ab4bc, "0500a0e1"),
    ("focus_margin", 0x53622d8c, "0900008a"),
    ("focus_base", 0x53622d34, "ed0345e3"),
    ("focus_falls_0", 0x5362294c, "ed1345e3"),
    ("focus_falls_1", 0x536229d4, "ed1345e3"),
    ("focus_floor_0", 0x53622c40, "ed1345e3"),
    ("focus_afc", 0x53611310, "0100a013"),
    // CORE.FLASH_COMP: the last add of the flash exposure in EV,
    // `vadd.f32 s0, s16, s0`.
    ("flash_exposure", 0x53697c98, "000a38ee"),
    // CORE.FLASH_MODE and CORE.FLASH_SLOWEST: the BL to the exposure program
    // of a shot with the flash.
    ("flash_program", 0x53699f7c, "41ffffeb"),
    // CORE.FLASH_POWER: the BL that sends the command of the flash when the
    // camera turns off.
    ("flash_power_off", 0x53a94b10, "5afeffeb"),
    // CORE.FLASH_SYNC: the length of the timer of the flash trigger of a
    // shot, `sub r3, r3, #5`, then the hold of the trigger after it fires
    // while the exposure lasts, `sub r3, r2, #1488`.
    ("flash_sync", 0x536770e0, "053043e2"),
    ("flash_sync_hold", 0x53676f50, "5d3e42e2"),
    // CORE.EXPPRV: the BLs of the auto exposure of the live view to the
    // getter of the exposure program, then to the getter of the exposure bias.
    ("exposure_program_0", 0x536889d8, "2b6600eb"),
    ("exposure_program_1", 0x5368a85c, "8a5e00eb"),
    ("exposure_program_2", 0x5368bb50, "cd5900eb"),
    ("exposure_program_3", 0x5368bdfc, "225900eb"),
    ("exposure_bias", 0x5368a84c, "d66000eb"),
];

/// The stock instructions around the processing hooks.
const CONTEXTS: &[(u32, &str)] = &[
    // Normalizer BL, then the type-table getters, the record store, and the
    // MultiAxial set store. As on 1.11, the table index is in fp-0x34.
    (0x53934018, "d8f9ffeb"),
    (
        0x539340e4,
        "34a01be50a10a0e10600a0e18d4c00eb080084e50a10a0e10600a0e1944c00eb0c0084e5",
    ),
    // Packet: the last field store before the native tail.
    (0x5393452c, "943195e5903084e5255000eb"),
    // Gamma stage: the custom-curve flag and the curve getter BL.
    (0x5393f708, "9b10d1e5"),
    (0x5393fb14, "231a00eb"),
    // Gamma stage frame, the end of its custom-curve path (table-build flag and
    // GAMMA_BUILT), and its epilogue, which the curve cache relies on.
    (
        0x5393f6e8,
        "0dc0a0e1543903e3f0df2de904b04ce20120a0e1383445e334d04de254100be5",
    ),
    (0x5393f70c, "58300be5003093e5000051e3142092e550000be5"),
    (
        0x5393fad8,
        "50301be5034a83e20130a0e30a38c4e50030a0e32c3884e5",
    ),
    (0x5393f9d0, "28d04be2f0af9de8"),
    // LiveViewController's Image Control widget: load native type, map, assign.
    (0x53188b98, "ec3494e5401ad3e5417008eb"),
];

const INSTRUCTION_PATCHES: &[InstructionPatch] = &[
    // ImageTone extraction, as on 1.11.
    (0x537f9abc, "0020a0e3", "ff2c80e2"),
];

const FRAMING_PATCHES: &[InstructionPatch] = &[];

/// The startup `.data` literals, as on GR III, and the icon catalog getter
/// (`movw r0` / `movt r0`, 0x55014280), which patched firmware moves into the
/// RTOS tail when it adds icons.
const GUARDS: &[(u32, &str)] = &[
    (0x53000450, "00a63a5400000055c0830500"),
    (0x533fd22c, "800204e3010545e3"),
];
