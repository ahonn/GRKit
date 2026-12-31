/* RICOH GR IV 1.11 (also GR IV HDF): the firmware addresses and the values of
   the 1.11 build. gr4.h has the layouts and constants of each GR IV build and
   describes what each address is. The addresses are those of the pinned 1.11
   build. Cameras also run other 1.11 builds, so each address is a FIRMWARE()
   symbol that the installer relocates. Data that no firmware code loads
   directly is an offset from an address that it does load. */
#ifndef GRKIT_TARGET_H
#define GRKIT_TARGET_H

#include "gr4.h"
/* The native settings of recipes (runtime/native.h), from the firmware. */
#include "gr4-1.11-native.h"

/* Camera settings, the still aspect getter, and the settings domain after the
   vtable of the capture property singleton. */
#define FW_SETTINGS FIRMWARE(0x5323f018)
#define FW_STILL_ASPECT_GET FIRMWARE(0x5329c09c)
#define FW_SETTINGS_DOMAIN (FIRMWARE(0x5537960c) + 4)
/* The native monochrome types, as a bit mask of the type: 13 to 16 as on
   GR III, and 25 to 30, the types of GR IV Monochrome (ImageTone 0x8100 to
   0x8105, table 0x53fa1758). */
#define NATIVE_MONOCHROME_TYPES 0x7e01e000U
/* The capture aspect getter, which the live-view mode function 0x5388c7b8 and
   the mode check 0x5363fa84 call, and the still aspect resend. */
#define FW_CAPTURE_ASPECT_GET FIRMWARE(0x5375840c)
#define FW_STILL_ASPECT_RESEND FIRMWARE(0x53284454)
#define FW_STILL_ASPECT_SET FIRMWARE(0x532f8490)
/* The setter of the wireless LAN on the camera settings (FW_SETTINGS), 0 or
   1, as the switch of the camera calls it (runtime/wireless.h). */
#define FW_WLAN_SET FIRMWARE(0x5333e624)
/* The getter of Camera Name in MENU on the camera settings (FW_SETTINGS), which
   copies at most 32 characters (runtime/control_wireless.h). */
#define FW_CAMERA_NAME FIRMWARE(0x5329ae28)
/* The options of the native file transfer in playback
   (runtime/wireless_playback.h). */
#define FW_PLAYBACK_TRANSFERS FIRMWARE(0x53daa074)
/* The crop factor of CORE.CROP (runtime/crop.h): its getter and setter on
   the camera settings (FW_SETTINGS), with the factor as a float in s0. */
#define FW_CROP_GET FIRMWARE(0x5329c0a4)
#define FW_CROP_SET FIRMWARE(0x532f862c)
/* The queue completion of a crop shot (runtime/crop_queue.S): the counts
   of the recipes of a queue in states 1, 2, and 3, the recipes in states
   2 and 3, the recipe bank and its table of a recipe ID, the
   completion check of the back end, and the return address of its post of
   the image completion. */
#define FW_QUEUE_COUNT1 FIRMWARE(0x53727c44)
#define FW_QUEUE_COUNT2 FIRMWARE(0x53727cd4)
#define FW_QUEUE_COUNT3 FIRMWARE(0x53727d64)
#define FW_QUEUE_RECIPES FIRMWARE(0x53728218)
#define FW_RECIPE_BANK FIRMWARE(0x53712374)
#define FW_RECIPE_TABLE FIRMWARE(0x5371446c)
#define FW_QUEUE_COMPLETE FIRMWARE(0x53719940)
#define FW_QUEUE_WRITTEN_RETURN FIRMWARE(0x53723204)
/* The size classifier is 0x533a2820. */

/* Allocation and the vector helpers of View children. */
#define FW_ALLOCATE FIRMWARE(0x538e09b0)
#define FW_VECTOR_INSERT FIRMWARE(0x538eb348)
#define FW_VECTOR_ERASE FIRMWARE(0x538eb4cc)

/* View classes. */
#define FW_VIEW_SET_TOUCH FIRMWARE(0x535885a4)
#define FW_VIEW_SET_PARENT FIRMWARE(0x53588814)
#define FW_VIEW_SET_TOUCHABLE FIRMWARE(0x535888a8)
#define FW_VIEW_SET_X FIRMWARE(0x53588c5c)
#define FW_VIEW_SET_Y FIRMWARE(0x53588cd8)
#define FW_VIEW_INVALIDATE FIRMWARE(0x535899fc)
/* ScreenDevice::OnSetLevelAlarm(screen, mode): sets the live-view highlight warning. */
#define FW_LEVEL_ALARM FIRMWARE(0x53903294)
/* LiveViewController::UpdateLevelAlarm(controller, 1): sets the warning again
   while LIVEVIEW_LEVEL_PENDING is set. */
#define FW_LIVEVIEW_LEVEL_UPDATE FIRMWARE(0x5318df4c)
/* The electronic level: a static object whose second word points to the
   level, or holds 0 before the level exists (runtime/processing.h). */
#define FW_LEVEL FIRMWARE(0x553a149c)
#define FW_VIEW_SET_VISIBLE FIRMWARE(0x53589ab4)
#define FW_LINE_VIEW_INIT FIRMWARE(0x535700c0)
#define FW_LINE_VIEW_SET_STYLE FIRMWARE(0x5357013c)
#define FW_LINE_VIEW_DESTROY FIRMWARE(0x53570090)
#define FW_ICON_VIEW_INIT FIRMWARE(0x53576da0)
#define FW_ICON_VIEW_SET_ICON FIRMWARE(0x53576e38)
#define FW_ICON_VIEW_DESTROY FIRMWARE(0x53576d0c)
#define FW_STRING_VIEW_RESET FIRMWARE(0x5357338c)
/* The width of the text of a string view, in pixels. */
#define FW_STRING_VIEW_WIDTH FIRMWARE(0x535731d4)
#define FW_LIST_SET_COUNT FIRMWARE(0x535711e4)
#define FW_LIST_ROW FIRMWARE(0x53570a9c)
#define FW_LIST_SAVE FIRMWARE(0x53570b3c)
#define FW_LIST_CURSOR FIRMWARE(0x53570b6c)
#define FW_LIST_WIDTH FIRMWARE(0x53570c10)
#define FW_LIST_RESTORE FIRMWARE(0x5357157c)
#define FW_LIST_SET_CURSOR FIRMWARE(0x53571788)
#define FW_LIST_MOVE FIRMWARE(0x535715b8)
#define FW_ROW_SET_ICON FIRMWARE(0x5357dd98)
#define FW_ROW_SET_CHECK FIRMWARE(0x5357e018)

/* AdjModeController: methods and the touch callback pair of a toolbar icon. */
#define FW_ADJ_TOUCH_ENTER FIRMWARE(0x531bb7c0)
#define FW_ADJ_TOUCH_LEAVE FIRMWARE(0x531bb8ec)
#define FW_ADJ_SLOT_TYPE FIRMWARE(0x531bd580)
#define FW_ADJ_SNAPSHOT FIRMWARE(0x531bcdf0)
/* The settings page: the MENU submenu kind table, the text IDs of Instant
   Review, of the five value pages and of the sixth row (a label of another
   submenu), the row text setters, and the OK and MENU guides of a value
   page. */
#define FW_SUBMENU_KINDS FIRMWARE(0x53da6718)
#define SETTINGS_TITLE_TEXT 0x204
#define SETTINGS_ROW_TEXTS {0x206,0x208,0x188,0x1a8,0x1ae,0x1ce}
/* The text ID of the first of two options of Send, which shows with
   SETTINGS_TITLE_TEXT for the last (runtime/wireless_playback.h). */
#define WIRELESS_OPTION_TEXT 0x206
#define SELECT_GUIDE_OK_TEXT 0x338
#define SELECT_GUIDE_BACK_TEXT 0x339
/* The setters of a guide: its key icon, with a text or with an icon. The
   return icon is that of MENU on a native submenu. */
#define FW_GUIDE_SET_TEXT FIRMWARE(0x53577ab4)
#define FW_GUIDE_SET_ICON FIRMWARE(0x53577bdc)
#define GUIDE_ICON_RETURN 0x15e
#define FW_ROW_TEXT FIRMWARE(0x5357ade0)
/* Options pages show checkboxes (runtime/menu_settings.h): the constructor of
   SelectMenuController, the vtable and SetItem of CheckBoxListLineView, the
   ScrollListView init, the radio dot of a SelectMenuLineView, and the checked
   and unchecked images. */
#define FW_SELECT_MENU_NEW FIRMWARE(0x531db284)
#define CHECK_LINE_VTABLE FIRMWARE(0x53e99d60)
#define FW_CHECK_ITEM FIRMWARE(0x53585030)
#define FW_LIST_INIT FIRMWARE(0x5357094c)
/* Gives a list value to each of its rows; the ADJ list init passes 0x10.
   GR III keeps it in the list, so it needs no call for added rows. */
#define FW_LIST_ROWS_VALUE FIRMWARE(0x53571c34)
#define FW_ROW_DOT FIRMWARE(0x5357ad40)
#define CHECK_IMAGE_ON 0xfeU
#define CHECK_IMAGE_OFF 0xfdU
#define FW_ROW_VALUE FIRMWARE(0x535831e8)
/* The RAM table of the MENU tab descriptors, and the MENU row setters of
   the label and of the value text. */
#define FW_MENU_TABS FIRMWARE(0x55001e78)
/* The TopMenu methods of the GRKit tab (runtime/menu_tab.h): change to a tab
   (top, tab), draw the title and the tab icons (top), fill the list of the
   tab (top), set the focus level (top, level), store the position of the
   tab (top), and restore the positions as MENU starts (top, controller). */
#define FW_MENU_TAB_SET FIRMWARE(0x531b3274)
#define FW_MENU_TAB_HEADER FIRMWARE(0x531b2f6c)
#define FW_MENU_TAB_FILL FIRMWARE(0x531b3200)
#define FW_MENU_TAB_LEVEL FIRMWARE(0x531b349c)
#define FW_MENU_TAB_STORE FIRMWARE(0x531b29bc)
#define FW_MENU_TAB_ENTER FIRMWARE(0x531b287c)
#define FW_MENU_ROW_LABEL FIRMWARE(0x5357a1c0)
#define FW_MENU_ROW_VALUE FIRMWARE(0x5357a474)
#define FW_ADJ_REFRESH FIRMWARE(0x531bf3c8)
#define FW_ADJ_SELECT_SLOT FIRMWARE(0x531bf94c)
/* The OK method of ADJ: it posts the request of the App task that
   takes the camera to the shooting screen, and uses no argument. */
#define FW_ADJ_OK FIRMWARE(0x531bbb10)
#define FW_CHANGE_CONTROLLER FIRMWARE(0x53182e4c)
/* The controller factory singleton, which holds one instance of each controller. */
#define INFO_TITLE_TEXT 0x2ab
#define INFO_LABEL_TEXTS {0x2ad,0x2af,0x2b1}
#define FW_STRING_VIEW_SET_ASCII FIRMWARE(0x5356d1c8)
#define FW_CONTROLLER_FACTORY FIRMWARE(0x53185f14)
/* The UI language byte of the static settings object 0x55084dd8 (reader
   0x5329b068, +0x1497), with the GR III values. Not confirmed on a camera. */
#define LANGUAGE_SETTING_BYTE (FIRMWARE(0x55084dd8) + 0x1497)
/* The text ID of the first Snap focus distance, 0.3 m, then 0.4, 1, 1.5, 2,
   2.5, 3.5, and 5 m (runtime/distance.h). */
#define SNAP_DISTANCE_TEXT 63
/* The icons 1, 3, and 10 of the manual focus scale (runtime/distance.h). */
#define SCALE_ICON_ONE 0x83
#define SCALE_ICON_THREE 0x87
#define SCALE_ICON_TEN 0x84
/* The icon setup of a manual focus scale (scale), which its update calls
   when the scale turns between normal and macro. */
#define FW_FOCUS_SCALE_ICONS FIRMWARE(0x5356f460)
/* The live-view display mode that DISP cycles, in the same object, with the
   GR III values: 0 full, 1 simple, 2 no information, 3 display off. */
#define DISPLAY_MODE_BYTE (FIRMWARE(0x55084dd8) + 0x1409)
#define FW_GUIDE_SET_CONTENT FIRMWARE(0x53577c6c)
/* The Fn label and the settings icon of the Fn hint, as the native ADJ
   refresh gives them to FW_GUIDE_SET_CONTENT. */
#define FN_GUIDE_TEXT 0x1de
#define FN_GUIDE_ICON 0x240
/* 1 in movie mode. GR IV computes the mode from the camera settings. */
#define ADJ_MOVIE(controller) (((u32 (*)(u32))FIRMWARE(0x531bcd00))(controller))
/* The native ADJ handler acts on EV_FN_ACTION at 0x531bd388. */

/* Playback metadata singleton and the maker-note IFD entry setter: (entry, 0,
   value) stores a u16 value. */
#define FW_PLAYBACK_METADATA FIRMWARE(0x5323f67c)
/* The power report of the sub-CPU (runtime/battery_percent.h): the guard and
   the holder of its service. */
#define FW_POWER_GUARD FIRMWARE(0x5537d2fc)
#define FW_POWER_HOLDER FIRMWARE(0x5537d1d8)
#define FW_IFD_SET_SHORT FIRMWARE(0x537e7148)
/* The TIFF writer: append an entry to an IFD, and copy the data of an
   entry (runtime/picture.c: picture_dng_xmp_add). */
#define FW_IFD_APPEND FIRMWARE(0x537e6920)
#define FW_IFD_ENTRY_DATA FIRMWARE(0x537e71cc)
/* The getter of the entry factory of the Exif IFD (ExifEntryCreator)
   (runtime/picture.c: picture_exif_offset). */
#define FW_EXIF_CREATOR FIRMWARE(0x537e5858)
/* The contents that playback opens (runtime/picture.c:
   picture_develop_record), and the file calls of the RTOS: open, read,
   close, and seek (file, 0, the 64-bit offset, the origin, the place for
   the new position). */
#define FW_CONTENTS FIRMWARE(0x550b8234)
#define FW_FILE_OPEN FIRMWARE(0x53a9a3c0)
#define FW_FILE_READ FIRMWARE(0x53a9a4dc)
#define FW_FILE_CLOSE FIRMWARE(0x53a9a474)
#define FW_FILE_SEEK FIRMWARE(0x53a9abd8)
/* The stat of the RTOS: (path, three words) gives 0 and the length of the
   file in word 2, or not 0 without the file. */
#define FW_FILE_STAT FIRMWARE(0x53a966f8)
/* The pictures of the JPEG table of the firmware that the power-off shows,
   by the edition of the camera, a bit for each index: 1, 2, 3, and 11
   (runtime/goodbye.h). */
#define FW_GOODBYE_INDEXES 0x80eU
/* DNG LONG tag element writer and native sensor rectangle helper. */
#define FW_IFD_SET_LONG FIRMWARE(0x537e7160)
#define FW_DNG_NATIVE_RECT FIRMWARE(0x5387e108)
/* RawDevelopmentModel: the guard of its static instance, and the instance.
   The family header gives its state (DEVELOP_STATE). */
#define FW_DEVELOP_GUARD FIRMWARE(0x5508819c)
#define FW_DEVELOP_MODEL FIRMWARE(0x550885b4)
/* The model passes all of its settings on to the processing (model), as at
   the start of a development (runtime/develop_recipe.h). */
#define FW_DEVELOP_PUSH FIRMWARE(0x53375270)
/* The Image Control list of a development (controller) asks for the preview,
   as after a cursor move (runtime/menu.c: develop_preview_now). */
#define FW_DEVELOP_LIST_PREVIEW FIRMWARE(0x531a2af4)
/* The fields of the model for a recipe (runtime/targets/gr4.h). */
#define DEVELOP_PERIPHERAL 0x7c5
#define DEVELOP_NOISE 0x7cc
#define DEVELOP_SHADOW 0x7cd
#define DEVELOP_GRAIN_STRENGTH 0x71a
#define DEVELOP_GRAIN_SIZE 0x71b
/* The time of the photo in the playback metadata (runtime/targets/gr4.h). */
#define METADATA_TIME 0x3e0
/* The EXIF Orientation of the photo in the playback metadata. */
#define METADATA_ORIENTATION 0x2c4
/* The Exif 35 mm focal length of the photo in the playback metadata. */
#define METADATA_FOCAL_35MM 0x294
/* RAW development, the Image Control list (runtime/menu.c): the label and
   the icon of an Image Control (model, category, value), the children of a
   list row view (their maker and layout, a child, and the setups of the icon
   and of the text). */
#define FW_DEVELOP_TONE_TEXT FIRMWARE(0x53374314)
#define FW_DEVELOP_TONE_ICON FIRMWARE(0x533742c8)
/* RAW development: the ID of the first development controller (gr4.h). */
#define DEVELOP_CONTROLLERS 0x400001eU
/* RawDevelopmentTopController: the register of the mark of a row in its
   fill switch, and the title text ID of the Image Control list
   (runtime/targets/gr4.h). */
#define DEVELOP_TOP_FILL_MARK r4
#define DEVELOP_TONE_TITLE 0x123U
/* RAW development, the Fn adjustments (runtime/develop.h): the parameter
   set of Standard in RawDevelopmentModel (gr4.h: DEVELOP_CATEGORY). */
#define DEVELOP_PARAMETERS 0xb3
/* RAW development, the aspect list (runtime/menu.c): the row value of the
   model (model, row), the capture aspect of a development aspect (model,
   value), and the label and the icon of a development aspect (model,
   value). */
#define FW_DEVELOP_ASPECT_VALUE FIRMWARE(0x5336b8c4)
#define FW_DEVELOP_ASPECT_CAPTURE FIRMWARE(0x53375088)
#define FW_DEVELOP_ASPECT_TEXT FIRMWARE(0x53375164)
#define FW_DEVELOP_ASPECT_ICON FIRMWARE(0x53375120)
#define FW_ROW_CHILDREN FIRMWARE(0x5357e7ec)
#define DEVELOP_ROW_LAYOUT FIRMWARE(0x53d98ce8)
#define FW_ROW_CHILD FIRMWARE(0x5357e398)
#define FW_ICON_VIEW_STYLE FIRMWARE(0x53576ec8)
#define FW_ICON_VIEW_STYLE_Y FIRMWARE(0x53576edc)
#define FW_STRING_VIEW_STYLE FIRMWARE(0x5356d2c8)

/* Picture processing: the YCbCr matrix calculation. */
#define FW_YCBCR_CALC FIRMWARE(0x5391a650)
/* The processing hooks (gr4-processing.S) keep the type table index in the
   frame slot fp-0x34. The function stores the highlight correction flag of
   the capture in fp-0x30 before the hooks. */
#define PROCESSING_INDEX_SLOT 0x34
#define PROCESSING_HIGHLIGHT_SLOT 0x30

/* Date stamp: cache maintenance and the local time. */
#define FW_CACHE_FLUSH FIRMWARE(0x53a95804)
/* The IIP rectangle fill of the canvas (runtime/targets/gr4.h). */
#define FW_CANVAS_FILL FIRMWARE(0x536bd61c)
/* The image buffer allocator of the canvas pool (runtime/targets/gr4.h):
   the instance, Info, the Alloc that checks Info first, and Free. */
#define FW_IMAGE_POOL FIRMWARE(0x538cecdc)
#define FW_IMAGE_POOL_INFO FIRMWARE(0x538cee54)
#define FW_IMAGE_POOL_ALLOC FIRMWARE(0x538cf00c)
#define FW_IMAGE_POOL_FREE FIRMWARE(0x538ced44)
#define FW_CLOCK FIRMWARE(0x538f21a0)
#define FW_LOCAL_TIME FIRMWARE(0x538ea9b0)

/* The UI service (runtime/ui.h): the view factory, the App task timers,
   the message box, its progress bar, and the texts of its buttons. */
#define FW_VIEW_FACTORY FIRMWARE(0x53589ee4)
#define FW_TIMER_SERVICE FIRMWARE(0x5323ed18)
#define FW_TIMER_START FIRMWARE(0x5325f59c)
#define FW_TIMER_CANCEL FIRMWARE(0x5325f320)
/* The mode dial (runtime/targets/gr4.h): the switch model of the App, the
   AE model, and the holder of the user mode model. */
#define DIAL_SWITCHES FIRMWARE(0x550874d0)
#define DIAL_AE_MODEL FIRMWARE(0x55082084)
#define DIAL_USER_MODES FIRMWARE(0x55082104)
/* The user modes (gr4.h: the native slots): the assign of the current
   settings record, of DIAL_RECORD_SIZE bytes, to a user mode, set(holder,
   user mode), through the holder of the user mode model; and the getter of
   the model of their names and the setter of a name, set(model, user mode,
   name, registered). DIAL_RECORD_COPY is the offset of the copy of the
   current settings record in the settings object (gr4.h). */
#define FW_USER_MODE_ASSIGN FIRMWARE(0x533e54b4)
#define FW_USER_MODE_NAMES FIRMWARE(0x532400d4)
#define FW_USER_MODE_NAME FIRMWARE(0x533e6018)
#define DIAL_RECORD_SIZE 0xae9U
#define DIAL_RECORD_COPY 0xaf0U
/* The Set command of the RTOS shell command UserData (runtime/recipes.h):
   set(argc, argv) with argv = {"UserData", "Set", name, value}. It finds the
   setter of a native setting by its name and the stored value by its label. */
#define FW_USERDATA_SET FIRMWARE(0x534a4650)
/* The setter of the exposure compensation of the EV buttons, which takes
   the stops in s0, keeps them within the limits of the camera, and sets
   them with the setter of the UserData setting CommonXv
   (runtime/menu.S: native_exposure_sixths). */
#define FW_EXPOSURE_SET FIRMWARE(0x5325908c)
/* GR IV Monochrome in recipes (runtime/native_look.h): the setter of the
   Image Control type of set No0, set(settings object, stored value), which
   UserData and the native menu call; and the pointer to the current model
   record. */
#define FW_IMAGE_CONTROL_SET FIRMWARE(0x532b6f80)
#define FW_MODEL_RECORD FIRMWARE(0x553a0850)
/* The text ID of the name of the Filter Effect row, which the subtitle of
   the parameter page shows for Partial Color (runtime/menu.c): entry 13 of the
   row names of the page, 4 bytes apart. */
#define PARAMETER_KEEP_TITLE_TEXT 0x14b
#define FW_ICON_TABLE FIRMWARE(0x55013410)
/* The native icons of the settings of a recipe, as the camera's own menus
   show them (runtime/recipe_details.h), by ID in FW_ICON_TABLE, 0 for
   none: each white balance mode and each parameter in the portable order
   of runtime/native.h, each stored value of each correction, metering,
   and ND filter, then exposure compensation and the Auto ISO limit. */
#define NATIVE_DETAIL_MODE_ICONS 0xc7,0,0xc8,0xc9,0xcd,0xd3,0xca,0xce,0xd0,0xd1,0xcf,0xd4,0xcc,0xd2,0xcb,0,0,0
#define NATIVE_DETAIL_PARAMETER_ICONS 0x1f3,0x1f1,0x1f2,0x1e9,0x1ea,0x1eb,0x1f5,0x1f4,0x1e8,0x1f6,0x1f6,0x1f6,0x1f6,0x1f0,0x1f6,0x1f6,0x1ec,0x1ed,0x1ed,0x1ed,0
#define NATIVE_DETAIL_CORRECTION_ICONS 0xd6,0x129,0x12a,0xd7,0x12d,0x12e,0x12f,0x130,0x17e,0x17d,0xda,0xdc,0xdd,0xde,0xdb,0xdf
#define NATIVE_DETAIL_METERING_ICONS 0x231,0x22f,0x232,0x230
#define NATIVE_DETAIL_ND_ICONS 0xe0,0x192,0x193
#define NATIVE_DETAIL_COMPENSATION_ICON 0x287U
#define NATIVE_DETAIL_ISO_ICON 0x68U
#define FW_MESSAGE_BACKGROUND FIRMWARE(0x53578bcc)
#define FW_MESSAGE_SET FIRMWARE(0x53578c74)
#define FW_MESSAGE_BUTTONS FIRMWARE(0x53578fc0)
#define FW_MESSAGE_ENABLE_BUTTONS FIRMWARE(0x53579144)
#define FW_MESSAGE_CURSOR FIRMWARE(0x5357903c)
#define FW_MESSAGE_GET_CURSOR FIRMWARE(0x5357972c)
#define FW_PROGRESS_PERCENT FIRMWARE(0x53576770)
#define UI_EXECUTE_TEXT 0x2d8
#define UI_CANCEL_TEXT 0x2d9
/* The slider of ui_slider: the setters of a slider configuration (init,
   range, and one flag) and its apply to a SliderView, and the icons that the
   native sliders use. */
#define FW_SLIDER_INIT FIRMWARE(0x5357b7d4)
/* The update of the development model after the store of a filter value,
   which the model setter of the filter ends with. */
#define FW_DEVELOP_FILTER_UPDATE FIRMWARE(0x53372b80)
#define FW_SLIDER_RANGE FIRMWARE(0x5357b830)
#define FW_SLIDER_FLAG FIRMWARE(0x5357b850)
#define FW_SLIDER_APPLY FIRMWARE(0x5357b968)
#define UI_SLIDER_ICONS {0x23a,0x4a,0xb9,0x248}
/* The keyboard of the camera (runtime/ui.h): the getter of
   SoftwareKeyboardModel, which holds the use of the keyboard (the getter
   ignores its argument, the model factory), and the setter of the use,
   which asserts that no use is set. */
#define FW_KEYBOARD_MODEL FIRMWARE(0x53240134)
#define FW_KEYBOARD_SET_FUNCTION FIRMWARE(0x533e5508)

/* The resize of a picture for a phone (runtime/picture.S:
   picture_transfer_size): the setter of the size of the copy (the size
   object, width, height), and where the size check goes on without a size
   (the camera sends the whole file) or with one. */
#define FW_TRANSFER_SET FIRMWARE(0x538ea168)
#define FW_TRANSFER_MISS FIRMWARE(0x537b1f80)
#define FW_TRANSFER_DONE FIRMWARE(0x537b223c)

/* The AF (runtime/focus.h): the millisecond count of the kernel (u64), the
   lock byte of the last AF, which FocusModel::OnInfoUpdate writes before
   the AF state, the focus mode getter of the settings object (FW_SETTINGS),
   and the AF tables of Low-Light AF: the margin bases, the
   rise counts, and the rise floors. */
#define FOCUS_TICKS FIRMWARE(0x55825510)
#define FOCUS_HIT FIRMWARE(0x5508a79e)
#define FW_FOCUS_MODE FIRMWARE(0x53297618)
#define FOCUS_BASE_TABLE FIRMWARE(0x53ea94c0)
#define FOCUS_FALLS_TABLE FIRMWARE(0x53ea9560)
#define FOCUS_FLOOR_TABLE FIRMWARE(0x53ea9408)

#endif
