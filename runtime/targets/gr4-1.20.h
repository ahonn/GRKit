/* RICOH GR IV 1.20 (also GR IV HDF): the firmware addresses and the values of
   the 1.20 build. gr4.h has the layouts and constants of each GR IV build and
   describes what each address is. The addresses are those of the pinned 1.20
   build; each address is a FIRMWARE() symbol that the installer relocates.
   Data that no firmware code loads directly is an offset from an address that
   it does load. The values differ from 1.11 where a comment names 1.20: the
   static settings object grew by 0x58 bytes before its UI fields, the capture
   property singleton by one word, 1.20 adds two monochrome Image Control
   types, and the menu text IDs move. Not tested on a camera. */
#ifndef GRKIT_TARGET_H
#define GRKIT_TARGET_H

#include "gr4.h"
/* The native settings of recipes (runtime/native.h), from the firmware. */
#include "gr4-1.20-native.h"

/* The icon draw compares the icon ID with this native limit as an immediate
   (1.11 loads 0x296 into r2). */
#define NATIVE_ICON_LIMIT 0x2c4

/* Camera settings, the still aspect getter, and the settings domain after the
   vtable of the capture property singleton. */
#define FW_SETTINGS FIRMWARE(0x53240c38)
#define FW_STILL_ASPECT_GET FIRMWARE(0x532a03e0)
#define FW_SETTINGS_DOMAIN (FIRMWARE(0x5537b29c) + 4)
/* The native monochrome types, as bit masks of the type: 13 to 16 as on
   GR III, 25 to 30 as on 1.11, and the 1.20 types 31 (ImageTone 0x8107) and
   32 (0x8106) of the table 0x53fd7fc8. NATIVE_MONOCHROME_TYPES_HIGH holds the
   types from 32. */
#define NATIVE_MONOCHROME_TYPES 0xfe01e000U
#define NATIVE_MONOCHROME_TYPES_HIGH 0x00000001U
/* The capture aspect getter, which the live-view mode function 0x538b40c8 and
   the mode check 0x5366440c call, and the still aspect resend. */
#define FW_CAPTURE_ASPECT_GET FIRMWARE(0x5377d960)
#define FW_STILL_ASPECT_RESEND FIRMWARE(0x5328634c)
#define FW_STILL_ASPECT_SET FIRMWARE(0x532fd394)
/* The setter of the wireless LAN on the camera settings (FW_SETTINGS), 0 or
   1, as the switch of the camera calls it (runtime/wireless.h). */
#define FW_WLAN_SET FIRMWARE(0x533435f8)
/* The getter of Camera Name in MENU on the camera settings (FW_SETTINGS), which
   copies at most 32 characters (runtime/control_wireless.h). */
#define FW_CAMERA_NAME FIRMWARE(0x5329ed28)
/* The options of the native file transfer in playback
   (runtime/wireless_playback.h). */
#define FW_PLAYBACK_TRANSFERS FIRMWARE(0x53dd485c)
/* The crop factor of CORE.CROP (runtime/crop.h): its getter and setter on
   the camera settings (FW_SETTINGS), with the factor as a float in s0. */
#define FW_CROP_GET FIRMWARE(0x532a03e8)
#define FW_CROP_SET FIRMWARE(0x532fd530)
/* The queue completion of a crop shot (runtime/crop_queue.S): the counts
   of the recipes of a queue in states 1, 2, and 3, the recipes in states
   2 and 3, the recipe bank and its table of a recipe ID, the
   completion check of the back end, and the return address of its post of
   the image completion. */
#define FW_QUEUE_COUNT1 FIRMWARE(0x5374c62c)
#define FW_QUEUE_COUNT2 FIRMWARE(0x5374c6bc)
#define FW_QUEUE_COUNT3 FIRMWARE(0x5374c74c)
#define FW_QUEUE_RECIPES FIRMWARE(0x5374cc00)
#define FW_RECIPE_BANK FIRMWARE(0x53736cd4)
#define FW_RECIPE_TABLE FIRMWARE(0x53738dcc)
#define FW_QUEUE_COMPLETE FIRMWARE(0x5373e328)
#define FW_QUEUE_WRITTEN_RETURN FIRMWARE(0x53747bec)
/* The size classifier is 0x533b205c. */

/* Allocation and the vector helpers of View children. */
#define FW_ALLOCATE FIRMWARE(0x539084bc)
#define FW_VECTOR_INSERT FIRMWARE(0x53912f10)
#define FW_VECTOR_ERASE FIRMWARE(0x53913094)

/* View classes. */
#define FW_VIEW_SET_TOUCH FIRMWARE(0x535ab874)
#define FW_VIEW_SET_PARENT FIRMWARE(0x535abae4)
#define FW_VIEW_SET_TOUCHABLE FIRMWARE(0x535abb78)
#define FW_VIEW_SET_X FIRMWARE(0x535abf2c)
#define FW_VIEW_SET_Y FIRMWARE(0x535abfa8)
#define FW_VIEW_INVALIDATE FIRMWARE(0x535acccc)
/* ScreenDevice::OnSetLevelAlarm(screen, mode): sets the live-view highlight warning. */
#define FW_LEVEL_ALARM FIRMWARE(0x5392afe4)
/* LiveViewController::UpdateLevelAlarm(controller, 1): sets the warning again
   while LIVEVIEW_LEVEL_PENDING is set. */
#define FW_LIVEVIEW_LEVEL_UPDATE FIRMWARE(0x5318f1a4)
/* The electronic level: a static object whose second word points to the
   level, or holds 0 before the level exists (runtime/processing.h). */
#define FW_LEVEL FIRMWARE(0x553a31a0)
#define FW_VIEW_SET_VISIBLE FIRMWARE(0x535acd84)
#define FW_LINE_VIEW_INIT FIRMWARE(0x53593388)
#define FW_LINE_VIEW_SET_STYLE FIRMWARE(0x53593404)
#define FW_LINE_VIEW_DESTROY FIRMWARE(0x53593358)
#define FW_ICON_VIEW_INIT FIRMWARE(0x5359a06c)
#define FW_ICON_VIEW_SET_ICON FIRMWARE(0x5359a104)
#define FW_ICON_VIEW_DESTROY FIRMWARE(0x53599fd8)
#define FW_STRING_VIEW_RESET FIRMWARE(0x53596654)
/* The width of the text of a string view, in pixels. */
#define FW_STRING_VIEW_WIDTH FIRMWARE(0x5359649c)
#define FW_LIST_SET_COUNT FIRMWARE(0x535944ac)
#define FW_LIST_ROW FIRMWARE(0x53593d64)
#define FW_LIST_SAVE FIRMWARE(0x53593e04)
#define FW_LIST_CURSOR FIRMWARE(0x53593e34)
#define FW_LIST_WIDTH FIRMWARE(0x53593ed8)
#define FW_LIST_RESTORE FIRMWARE(0x53594844)
#define FW_LIST_SET_CURSOR FIRMWARE(0x53594a50)
#define FW_LIST_MOVE FIRMWARE(0x53594880)
#define FW_ROW_SET_ICON FIRMWARE(0x535a1064)
#define FW_ROW_SET_CHECK FIRMWARE(0x535a12e4)

/* AdjModeController: methods and the touch callback pair of a toolbar icon. */
#define FW_ADJ_TOUCH_ENTER FIRMWARE(0x531bccf8)
#define FW_ADJ_TOUCH_LEAVE FIRMWARE(0x531bce24)
#define FW_ADJ_SLOT_TYPE FIRMWARE(0x531beab8)
#define FW_ADJ_SNAPSHOT FIRMWARE(0x531be328)
/* The settings page: the MENU submenu kind table, the text IDs of Instant
   Review, of the five value pages (1.20 moves some of them) and of the sixth
   row (a label of another submenu), the OK and MENU guides of a value page,
   and the row
   text setters. */
#define FW_SUBMENU_KINDS FIRMWARE(0x53dd0f00)
#define SETTINGS_TITLE_TEXT 0x228
#define SETTINGS_ROW_TEXTS {0x22a,0x22c,0x1a8,0x1c8,0x1ce,0x1f2}
/* The text ID of the first of two options of Send, which shows with
   SETTINGS_TITLE_TEXT for the last (runtime/wireless_playback.h). */
#define WIRELESS_OPTION_TEXT 0x22a
#define SELECT_GUIDE_OK_TEXT 0x364
#define SELECT_GUIDE_BACK_TEXT 0x365
/* The setters of a guide: its key icon, with a text or with an icon. The
   return icon is that of MENU on a native submenu. */
#define FW_GUIDE_SET_TEXT FIRMWARE(0x5359ad80)
#define FW_GUIDE_SET_ICON FIRMWARE(0x5359aea8)
#define GUIDE_ICON_RETURN 0x173
#define FW_ROW_TEXT FIRMWARE(0x5359e0ac)
/* Options pages show checkboxes (runtime/menu_settings.h): the constructor of
   SelectMenuController, the vtable and SetItem of CheckBoxListLineView, the
   ScrollListView init, the radio dot of a SelectMenuLineView, and the checked
   and unchecked images. */
#define FW_SELECT_MENU_NEW FIRMWARE(0x531dcc88)
#define CHECK_LINE_VTABLE FIRMWARE(0x53ecff88)
#define FW_CHECK_ITEM FIRMWARE(0x535a8300)
#define FW_LIST_INIT FIRMWARE(0x53593c14)
/* Gives a list value to each of its rows; the ADJ list init passes 0x10.
   GR III keeps it in the list, so it needs no call for added rows. */
#define FW_LIST_ROWS_VALUE FIRMWARE(0x53594efc)
#define FW_ROW_DOT FIRMWARE(0x5359e00c)
#define CHECK_IMAGE_ON 0x111U
#define CHECK_IMAGE_OFF 0x110U
#define FW_ROW_VALUE FIRMWARE(0x535a64b4)
/* The RAM table of the MENU tab descriptors, and the MENU row setters of
   the label and of the value text. */
#define FW_MENU_TABS FIRMWARE(0x55001e78)
/* The TopMenu methods of the GRKit tab (runtime/menu_tab.h): change to a tab
   (top, tab), draw the title and the tab icons (top), fill the list of the
   tab (top), set the focus level (top, level), store the position of the
   tab (top), and restore the positions as MENU starts (top, controller). */
#define FW_MENU_TAB_SET FIRMWARE(0x531b483c)
#define FW_MENU_TAB_HEADER FIRMWARE(0x531b4534)
#define FW_MENU_TAB_FILL FIRMWARE(0x531b47c8)
#define FW_MENU_TAB_LEVEL FIRMWARE(0x531b4a64)
#define FW_MENU_TAB_STORE FIRMWARE(0x531b3f84)
#define FW_MENU_TAB_ENTER FIRMWARE(0x531b3e44)
#define FW_MENU_ROW_LABEL FIRMWARE(0x5359d48c)
#define FW_MENU_ROW_VALUE FIRMWARE(0x5359d740)
#define FW_ADJ_REFRESH FIRMWARE(0x531c0900)
#define FW_ADJ_SELECT_SLOT FIRMWARE(0x531c0e84)
/* The OK method of ADJ: it posts the request of the App task that
   takes the camera to the shooting screen, and uses no argument. */
#define FW_ADJ_OK FIRMWARE(0x531bd048)
#define FW_CHANGE_CONTROLLER FIRMWARE(0x5318408c)
/* The controller factory singleton, which holds one instance of each controller. */
#define INFO_TITLE_TEXT 0x2d5
#define INFO_LABEL_TEXTS {0x2d7,0x2d9,0x2db}
#define FW_STRING_VIEW_SET_ASCII FIRMWARE(0x53590490)
#define FW_CONTROLLER_FACTORY FIRMWARE(0x53187154)
/* The UI language byte of the static settings object 0x550832a8 (reader
   0x5329ef68, +0x14ef; 1.11 +0x1497), with the GR III values. Not confirmed
   on a camera. */
#define LANGUAGE_SETTING_BYTE (FIRMWARE(0x550832a8) + 0x14ef)
/* The text ID of the first Snap focus distance, 0.3 m, then 0.4, 1, 1.5, 2,
   2.5, 3.5, and 5 m (runtime/distance.h). */
#define SNAP_DISTANCE_TEXT 66
/* The icons 1, 3, and 10 of the manual focus scale (runtime/distance.h). */
#define SCALE_ICON_ONE 0x8e
#define SCALE_ICON_THREE 0x92
#define SCALE_ICON_TEN 0x8f
/* The icon setup of a manual focus scale (scale), which its update calls
   when the scale turns between normal and macro. */
#define FW_FOCUS_SCALE_ICONS FIRMWARE(0x53592728)
/* The live-view display mode that DISP cycles, in the same object (reader
   0x5329ec5c, +0x1461; 1.11 +0x1409), with the GR III values: 0 full,
   1 simple, 2 no information, 3 display off. */
#define DISPLAY_MODE_BYTE (FIRMWARE(0x550832a8) + 0x1461)
#define FW_GUIDE_SET_CONTENT FIRMWARE(0x5359af38)
/* The Fn label and the settings icon of the Fn hint, as the native ADJ
   refresh gives them to FW_GUIDE_SET_CONTENT. 1.20 moves both IDs. */
#define FN_GUIDE_TEXT 0x1fd
#define FN_GUIDE_ICON 0x26a
/* 1 in movie mode. GR IV computes the mode from the camera settings. */
#define ADJ_MOVIE(controller) (((u32 (*)(u32))FIRMWARE(0x531be238))(controller))
/* The native ADJ handler acts on EV_FN_ACTION at 0x531be8c0. */

/* Playback metadata singleton and the maker-note IFD entry setter: (entry, 0,
   value) stores a u16 value. */
#define FW_PLAYBACK_METADATA FIRMWARE(0x5324129c)
/* The power report of the sub-CPU (runtime/battery_percent.h): the guard and
   the holder of its service. */
#define FW_POWER_GUARD FIRMWARE(0x5537efbc)
#define FW_POWER_HOLDER FIRMWARE(0x5537ee98)
#define FW_IFD_SET_SHORT FIRMWARE(0x5380dd48)
/* The TIFF writer: append an entry to an IFD, and copy the data of an
   entry (runtime/picture.c: picture_dng_xmp_add). */
#define FW_IFD_APPEND FIRMWARE(0x5380d520)
#define FW_IFD_ENTRY_DATA FIRMWARE(0x5380ddcc)
/* The getter of the entry factory of the Exif IFD (ExifEntryCreator)
   (runtime/picture.c: picture_exif_offset). */
#define FW_EXIF_CREATOR FIRMWARE(0x5380c458)
/* The contents that playback opens (runtime/picture.c:
   picture_develop_record), and the file calls of the RTOS: open, read,
   close, and seek (file, 0, the 64-bit offset, the origin, the place for
   the new position). */
#define FW_CONTENTS FIRMWARE(0x550b9ec0)
#define FW_FILE_OPEN FIRMWARE(0x53ac2704)
#define FW_FILE_READ FIRMWARE(0x53ac2820)
#define FW_FILE_CLOSE FIRMWARE(0x53ac27b8)
#define FW_FILE_SEEK FIRMWARE(0x53ac2f1c)
/* The stat of the RTOS: (path, three words) gives 0 and the length of the
   file in word 2, or not 0 without the file. */
#define FW_FILE_STAT FIRMWARE(0x53abea3c)
/* The power-off takes its picture from the ending screen service, not from
   the JPEG table of the firmware (runtime/goodbye.h). */
#define FW_GOODBYE_INDEXES 0U
/* DNG LONG tag element writer and native sensor rectangle helper. */
#define FW_IFD_SET_LONG FIRMWARE(0x5380dd60)
#define FW_DNG_NATIVE_RECT FIRMWARE(0x538a5a18)
/* RawDevelopmentModel: the guard of its static instance, and the instance.
   The family header gives its state (DEVELOP_STATE). */
#define FW_DEVELOP_GUARD FIRMWARE(0x55089270)
#define FW_DEVELOP_MODEL FIRMWARE(0x55089688)
/* The model passes all of its settings on to the processing (model), as at
   the start of a development (runtime/develop_recipe.h). */
#define FW_DEVELOP_PUSH FIRMWARE(0x53383d50)
/* The Image Control list of a development (controller) asks for the preview,
   as after a cursor move (runtime/menu.c: develop_preview_now). */
#define FW_DEVELOP_LIST_PREVIEW FIRMWARE(0x531a3dac)
/* The fields of the model for a recipe (runtime/targets/gr4.h). */
#define DEVELOP_PERIPHERAL 0x8c1
#define DEVELOP_NOISE 0x8c8
#define DEVELOP_SHADOW 0x8c9
#define DEVELOP_GRAIN_STRENGTH 0x806
#define DEVELOP_GRAIN_SIZE 0x807
/* The time of the photo in the playback metadata (runtime/targets/gr4.h). */
#define METADATA_TIME 0x3e4
/* The EXIF Orientation of the photo in the playback metadata. */
#define METADATA_ORIENTATION 0x2c8
/* The Exif 35 mm focal length of the photo in the playback metadata. */
#define METADATA_FOCAL_35MM 0x298
/* RAW development, the Image Control list (runtime/menu.c): the label and
   the icon of an Image Control (model, category, value), the children of a
   list row view (their maker and layout, a child, and the setups of the icon
   and of the text). */
#define FW_DEVELOP_TONE_TEXT FIRMWARE(0x53382dd4)
#define FW_DEVELOP_TONE_ICON FIRMWARE(0x53382d88)
/* RAW development: the ID of the first development controller (gr4.h). */
#define DEVELOP_CONTROLLERS 0x400001eU
/* RawDevelopmentTopController: the register of the mark of a row in its
   fill switch, and the title text ID of the Image Control list
   (runtime/targets/gr4.h). */
#define DEVELOP_TOP_FILL_MARK r6
#define DEVELOP_TONE_TITLE 0x134U
/* RAW development, the Fn adjustments (runtime/develop.h): the parameter
   set of Standard in RawDevelopmentModel (gr4.h: DEVELOP_CATEGORY). */
#define DEVELOP_PARAMETERS 0xb4
/* RAW development, the aspect list (runtime/menu.c): the row value of the
   model (model, row), the capture aspect of a development aspect (model,
   value), and the label and the icon of a development aspect (model,
   value). */
#define FW_DEVELOP_ASPECT_VALUE FIRMWARE(0x53379c94)
#define FW_DEVELOP_ASPECT_CAPTURE FIRMWARE(0x53383b68)
#define FW_DEVELOP_ASPECT_TEXT FIRMWARE(0x53383c44)
#define FW_DEVELOP_ASPECT_ICON FIRMWARE(0x53383c00)
#define FW_ROW_CHILDREN FIRMWARE(0x535a1ab8)
#define DEVELOP_ROW_LAYOUT FIRMWARE(0x53dc3340)
#define FW_ROW_CHILD FIRMWARE(0x535a1664)
#define FW_ICON_VIEW_STYLE FIRMWARE(0x5359a194)
#define FW_ICON_VIEW_STYLE_Y FIRMWARE(0x5359a1a8)
#define FW_STRING_VIEW_STYLE FIRMWARE(0x53590590)

/* Picture processing: the YCbCr matrix calculation. */
#define FW_YCBCR_CALC FIRMWARE(0x53942440)
/* The processing hooks (gr4-processing.S) keep the type table index in the
   frame slot fp-0x30 (1.11 fp-0x34). The function stores the highlight
   correction flag of the capture in fp-0x34 (1.11 fp-0x30) before the hooks. */
#define PROCESSING_INDEX_SLOT 0x30
#define PROCESSING_HIGHLIGHT_SLOT 0x34

/* Date stamp: cache maintenance and the local time. */
#define FW_CACHE_FLUSH FIRMWARE(0x53abdb48)
/* The IIP rectangle fill of the canvas (runtime/targets/gr4.h). */
#define FW_CANVAS_FILL FIRMWARE(0x536e1df0)
/* The image buffer allocator of the canvas pool (runtime/targets/gr4.h):
   the instance, Info, the Alloc that checks Info first, and Free. */
#define FW_IMAGE_POOL FIRMWARE(0x538f6604)
#define FW_IMAGE_POOL_INFO FIRMWARE(0x538f677c)
#define FW_IMAGE_POOL_ALLOC FIRMWARE(0x538f6934)
#define FW_IMAGE_POOL_FREE FIRMWARE(0x538f666c)
#define FW_CLOCK FIRMWARE(0x53919d68)
#define FW_LOCAL_TIME FIRMWARE(0x53912578)

/* The UI service (runtime/ui.h): the view factory, the App task timers,
   the message box, its progress bar, and the texts of its buttons. */
#define FW_VIEW_FACTORY FIRMWARE(0x535ad1b4)
#define FW_TIMER_SERVICE FIRMWARE(0x53240938)
#define FW_TIMER_START FIRMWARE(0x532611fc)
#define FW_TIMER_CANCEL FIRMWARE(0x53260f80)
/* The mode dial (runtime/targets/gr4.h): the switch model of the App, the
   AE model, and the holder of the user mode model. */
#define DIAL_SWITCHES FIRMWARE(0x55088594)
#define DIAL_AE_MODEL FIRMWARE(0x55083084)
#define DIAL_USER_MODES FIRMWARE(0x55083104)
/* The user modes (gr4.h: the native slots): the assign of the current
   settings record, of DIAL_RECORD_SIZE bytes, to a user mode, set(holder,
   user mode), through the holder of the user mode model; and the getter of
   the model of their names and the setter of a name, set(model, user mode,
   name, registered). DIAL_RECORD_COPY is the offset of the copy of the
   current settings record in the settings object (gr4.h). */
#define FW_USER_MODE_ASSIGN FIRMWARE(0x533f715c)
#define FW_USER_MODE_NAMES FIRMWARE(0x53241cf4)
#define FW_USER_MODE_NAME FIRMWARE(0x533f7ddc)
#define DIAL_RECORD_SIZE 0xb44U
#define DIAL_RECORD_COPY 0xb48U
/* The Set command of the RTOS shell command UserData (runtime/recipes.h):
   set(argc, argv) with argv = {"UserData", "Set", name, value}. It finds the
   setter of a native setting by its name and the stored value by its label. */
#define FW_USERDATA_SET FIRMWARE(0x534bda3c)
/* The setter of the exposure compensation of the EV buttons, which takes
   the stops in s0, keeps them within the limits of the camera, and sets
   them with the setter of the UserData setting CommonXv
   (runtime/menu.S: native_exposure_sixths). */
#define FW_EXPOSURE_SET FIRMWARE(0x5325acec)
/* GR IV Monochrome in recipes (runtime/native_look.h): the setter of the
   Image Control type of set No0, set(settings object, stored value), which
   UserData and the native menu call; and the pointer to the current model
   record. */
#define FW_IMAGE_CONTROL_SET FIRMWARE(0x532bbe84)
#define FW_MODEL_RECORD FIRMWARE(0x553a2550)
/* The text ID of the name of the Filter Effect row, which the subtitle of
   the parameter page shows for Partial Color (runtime/menu.c): entry 13 of the
   row names of the page, 4 bytes apart. */
#define PARAMETER_KEEP_TITLE_TEXT 0x15d
#define FW_ICON_TABLE FIRMWARE(0x55014280)
/* The native icons of the settings of a recipe, as the camera's own menus
   show them (runtime/recipe_details.h), by ID in FW_ICON_TABLE, 0 for
   none: each white balance mode and each parameter in the portable order
   of runtime/native.h, each stored value of each correction, metering,
   and ND filter, then exposure compensation and the Auto ISO limit. */
#define NATIVE_DETAIL_MODE_ICONS 0xd5,0,0xd6,0xd7,0xdb,0xe1,0xd8,0xdc,0xde,0xdf,0xdd,0xe2,0xda,0xe0,0xd9,0,0,0
#define NATIVE_DETAIL_PARAMETER_ICONS 0x213,0x211,0x212,0x208,0x209,0x20a,0x215,0x214,0x207,0x216,0x216,0x216,0x216,0x210,0x216,0x216,0x20b,0x20c,0x20c,0x20c,0x20f
#define NATIVE_DETAIL_CORRECTION_ICONS 0xe4,0x13c,0x13d,0xe5,0x140,0x141,0x142,0x143,0x194,0x193,0xe8,0xea,0xeb,0xec,0xe9,0xed
#define NATIVE_DETAIL_METERING_ICONS 0x257,0x255,0x258,0x256
#define NATIVE_DETAIL_ND_ICONS 0xee,0x1ab,0x1ac
#define NATIVE_DETAIL_COMPENSATION_ICON 0x2b5U
#define NATIVE_DETAIL_ISO_ICON 0x73U
#define FW_MESSAGE_BACKGROUND FIRMWARE(0x5359be98)
#define FW_MESSAGE_SET FIRMWARE(0x5359bf40)
#define FW_MESSAGE_BUTTONS FIRMWARE(0x5359c28c)
#define FW_MESSAGE_ENABLE_BUTTONS FIRMWARE(0x5359c410)
#define FW_MESSAGE_CURSOR FIRMWARE(0x5359c308)
#define FW_MESSAGE_GET_CURSOR FIRMWARE(0x5359c9f8)
#define FW_PROGRESS_PERCENT FIRMWARE(0x53599a3c)
#define UI_EXECUTE_TEXT 0x304
#define UI_CANCEL_TEXT 0x305
/* The slider of ui_slider: the setters of a slider configuration (init,
   range, and one flag) and its apply to a SliderView, and the icons that the
   native sliders use. */
#define FW_SLIDER_INIT FIRMWARE(0x5359eaa0)
/* The update of the development model after the store of a filter value,
   which the model setter of the filter ends with. */
#define FW_DEVELOP_FILTER_UPDATE FIRMWARE(0x533814c0)
#define FW_SLIDER_RANGE FIRMWARE(0x5359eafc)
#define FW_SLIDER_FLAG FIRMWARE(0x5359eb1c)
#define FW_SLIDER_APPLY FIRMWARE(0x5359ec34)
#define UI_SLIDER_ICONS {0x260,0x55,0xc4,0x272}
/* The keyboard of the camera (runtime/ui.h): the getter of
   SoftwareKeyboardModel, which holds the use of the keyboard (the getter
   ignores its argument, the model factory), and the setter of the use,
   which asserts that no use is set. */
#define FW_KEYBOARD_MODEL FIRMWARE(0x53241d54)
#define FW_KEYBOARD_SET_FUNCTION FIRMWARE(0x533f71b0)

/* The resize of a picture for a phone (runtime/picture.S:
   picture_transfer_size): the setter of the size of the copy (the size
   object, width, height), and where the size check goes on without a size
   (the camera sends the whole file) or with one. */
#define FW_TRANSFER_SET FIRMWARE(0x53911d30)
#define FW_TRANSFER_MISS FIRMWARE(0x537d82e8)
#define FW_TRANSFER_DONE FIRMWARE(0x537d85a4)

/* The AF (runtime/focus.h): the millisecond count of the kernel (u64), the
   lock byte of the last AF, which FocusModel::OnInfoUpdate writes before
   the AF state, the focus mode getter of the settings object (FW_SETTINGS),
   and the AF tables of Low-Light AF: the margin bases, the
   rise counts, and the rise floors. */
#define FOCUS_TICKS FIRMWARE(0x55827250)
#define FOCUS_HIT FIRMWARE(0x5508b9a6)
#define FW_FOCUS_MODE FIRMWARE(0x5329b440)
#define FOCUS_BASE_TABLE FIRMWARE(0x53edf948)
#define FOCUS_FALLS_TABLE FIRMWARE(0x53edf9e8)
#define FOCUS_FLOOR_TABLE FIRMWARE(0x53edf890)

#endif
