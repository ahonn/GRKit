/* RICOH GR III family: the object layouts, events, and constants that each
   GR III firmware build shares. A build header (gr3-<version>.h) defines the
   firmware addresses (FW_*) and the values that differ in its build, then
   includes this file. Comments here name no firmware address, because each
   build has its own; the build header gives them.
   A build that changes a value of this file defines it in its build header,
   and the value moves there for each build of the family. */
#ifndef GRKIT_GR3_H
#define GRKIT_GR3_H

/* Icon slots hold an 8-byte descriptor, then 40 x 40 RGBA. */
#define GRKIT_ICON_STRIDE 6408

/* Settings domain (FW_SETTINGS_DOMAIN): +0x518 -> control -> payload with the
   native Image Control type at SETTINGS_IC_TYPE. Standard is type 11. */
#define SETTINGS_IC_TYPE 0x77c
/* 1 while the Wi-Fi access point of the camera is on. */
#define SETTINGS_WLAN_ENABLED 0x7da
/* The networks that the camera can join (runtime/wireless.h), after the
   label of the page. */
#define WIRELESS_JOINS u" (2.4 GHz, WPA2)"
/* The native monochrome types, as a bit mask of the type: 13 to 16 are
   Monotone, Soft Monotone, Hard Monotone, and Hi-Contrast B&W (ImageTone 258
   to 261). The shot settings hold the type at the same offset as the
   settings payload. */
#define NATIVE_MONOCHROME_TYPES 0x0001e000U
/* The digital filter values of the shot settings, which the grain stage of
   recorded pictures reads: Shading and Clarity (0 to 8, 4 is neutral),
   Particle (0 is no grain), and the HDR Tone strength (0 is off). The native
   parameter build writes them for its Image Control type. */
#define SETTINGS_SHADING 0x793
#define SETTINGS_CLARITY 0x794
#define SETTINGS_GRAIN 0x795
#define SETTINGS_HDR 0x796

/* The list's row vector (first and end pointers) and its shown row count. */
#define LIST_ROWS 0xf4
#define LIST_COUNT 0x108

/* AdjModeController. The slot type of the native Image Control slot, and the
   controller of its Standard parameter page (still mode). */
#define ADJ_IC_SLOT_TYPE 12
#define IC_PARAMETERS_CONTROLLER 0x2000014
/* The same page for movies, and the page of MENU that selects the Image
   Control of movies. */
#define IC_MOVIE_PARAMETERS_CONTROLLER 0x2000016
#define IC_MOVIE_CONTROLLER 0x2000013
/* The shooting screen: a half-press on a page changes to it, and the release
   changes back to the page. */
#define SHOOTING_CONTROLLER 0x8000000
/* The native screens of ui_open_native (runtime/ui.h): the targets of the
   MENU rows White Balance (still) and LCD. */
#define UI_NATIVE_WHITE_BALANCE 0x200004eU
#define UI_NATIVE_LCD 0x2000018U
/* ImageControlDetailController, the parameter page. Its start method sets the
   type (+0x198), the set kind (+0x199: 0 the base set, 1 and 2 Custom), and
   the base kind of its row table (+0x19a: 0 Standard). The Image Control
   model keeps a snapshot of the adjustments from +3, one byte for each row
   kind, and a cancel writes the snapshot back through the model setters. */
/* The main title view of the page. UpdateViewMainTitle sets its text from the type. */
#define DETAIL_TITLE 0x15c
#define DETAIL_TYPE 0x198
#define DETAIL_SET_KIND 0x199
#define DETAIL_BASE_KIND 0x19a
#define MODEL_SNAPSHOT 3
/* The row kinds of the Standard adjustments, in GRKIT_RECORD_PARAMETERS order. */
#define PARAMETER_KINDS {0,1,2,3,4,5,6,13,14}
/* The last two of them, Shading and Clarity, for assembly (runtime/processing.h). */
#define PARAMETER_KIND_SHADING 13
#define PARAMETER_KIND_CLARITY 14
/* Toning (runtime/toning.h): base kind 9 of the row lists, the rows of
   Retro, adds Toning, row kind 9, to the Standard rows. Its model getter and
   setter and row read hook as adjustment 9. The page keeps the Standard type:
   the Retro type also sets its own Shading. */
#define PARAMETER_TONING_BASE 9
#define PARAMETER_TONING_KIND 9
/* The slider of that Toning row for a native look: the three levels of the
   GR IV Cinema slider, 180 pixels apart, which spans the track as the nine
   native values 45 pixels apart do. The track of the Retro row, icon
   TONING_TRACK_ICON of TONING_TRACK_WIDTH x TONING_TRACK_HEIGHT pixels, has
   its gradient in rows TONING_TRACK_TOP to TONING_TRACK_BOTTOM from column
   TONING_TRACK_LEFT to TONING_TRACK_RIGHT, but for the white mark and its
   black edges in columns TONING_TRACK_MARK_LEFT to TONING_TRACK_MARK_RIGHT.
   GR IV draws the track of a Cinema look the same way, with a gradient
   between two colors. */
/* Partial Color of a monochrome effect (runtime/keep_color.h), on the Filter
   Effect row of Monotone, row kind 12. The page of a monochrome effect shows
   the rows of Monotone without its Toning (7) and its grain (15), as
   (flags, row kind) pairs of the row table of the page. The slider has a
   level for Off and each color, 60 pixels apart, which spans the track as
   the five native levels 90 pixels apart do. */
#define PARAMETER_KEEP_KIND 12
#define PARAMETER_KEEP_ROWS {2,2,2,3,2,4,2,5,2,6,2,12,2,13,0,14}
/* The rows of a Solarized look (GRKIT_SOLARIZED_FN): those of the native
   Solarized type of GR IV Monochrome, High/Low Key, Sharpness, and Clarity,
   with Partial Color before Clarity, in the order of PARAMETER_KEEP_ROWS. */
#define PARAMETER_SOLARIZED_ROWS {2,2,2,6,2,12,0,14}
#define PARAMETER_KEEP_STEP 60U
/* The text ID of the name of the Filter Effect row, which the subtitle of
   the page shows (2.21: the string view at +0x160 of the page). */
#define PARAMETER_KEEP_TITLE_TEXT 0x127
/* The rows of the parameter page of a development for a monochrome effect,
   one row kind each: those of PARAMETER_KEEP_ROWS, after the Image Control
   row, kind 17, which a set of rows of the page can start with
   (runtime/menu.c: menu_develop_rows). */
#define DEVELOP_KEEP_ROWS {17,2,3,4,5,6,12,13,14}
/* Those of a Solarized look, from PARAMETER_SOLARIZED_ROWS. */
#define DEVELOP_SOLARIZED_ROWS {17,2,6,12,14}
/* The reads of the row table of that page: kind, destination, table base,
   and entry index (runtime/menu.S: DEVELOP_ROWS). Then the load of the value
   of a level before the call of the model setter of the filter: the value,
   the table, and the level. */
#define DEVELOP_ROWS_0 load, r3, r3, r2
#define DEVELOP_ROWS_1 load, r3, r2, r3
#define DEVELOP_ROWS_2 address, r3, r3, r2
#define DEVELOP_ROWS_3 address, r3, r3, r2
#define DEVELOP_ROWS_4 load, r3, r3, r2
#define DEVELOP_ROWS_5 address, r1, r3, r2
#define DEVELOP_ROWS_6 load, r5, r3, r2
#define DEVELOP_ROWS_7 load, r3, r3, r2
#define DEVELOP_ROWS_8 load, r3, r3, r2
#define DEVELOP_ROWS_9 load, r3, r3, r2
#define DEVELOP_ROWS_10 address, r3, r3, r2
#define DEVELOP_ROWS_11 load, r3, r3, r2
#define DEVELOP_ROWS_12 load, r3, r3, r2
#define DEVELOP_KEEP_VALUE r1, r0, r5
/* The track of that slider, which its setup gives, has
   KEEP_TRACK_WIDTH x KEEP_TRACK_HEIGHT pixels: its labels OFF and 1 to 4
   have the rows KEEP_TRACK_LABEL_TOP to KEEP_TRACK_LABEL_TOP + 9 with a
   black edge around them, centered on the levels from column
   KEEP_TRACK_ORIGIN, and OFF ends before column KEEP_TRACK_CLEAR. */
#define KEEP_TRACK_WIDTH 400U
#define KEEP_TRACK_HEIGHT 60U
#define KEEP_TRACK_LABEL_TOP 7U
#define KEEP_TRACK_ORIGIN 20U
#define KEEP_TRACK_CLEAR 40U
/* The four reads of the row table of the parameter page, each `load` (the
   entry word) or `address` (the entry address), with its destination, its
   table base, and its entry index (runtime/menu.S: PARAMETER_ROWS): the
   flags of a row, the count of the rows, the rows at the page start, and
   the kind of a row. */
#define PARAMETER_ROWS_0 load, r2, ip, r2
#define PARAMETER_ROWS_1 address, r3, r3, r2
#define PARAMETER_ROWS_2 load, r7, ip, r3
#define PARAMETER_ROWS_3 load, r3, r3, r2
#define PARAMETER_TONING_LEVELS 3U
#define PARAMETER_TONING_STEP 180U
#define TONING_TRACK_ICON 0x232U
#define TONING_TRACK_WIDTH 400U
#define TONING_TRACK_HEIGHT 60U
#define TONING_TRACK_TOP 10U
#define TONING_TRACK_BOTTOM 13U
#define TONING_TRACK_LEFT 20U
#define TONING_TRACK_RIGHT 379U
#define TONING_TRACK_MARK_LEFT 197U
#define TONING_TRACK_MARK_RIGHT 202U
/* The page event that opens another controller (0x2000015) from the page. */
#define DETAIL_EV_SUBPAGE 0x88

/* The native settings page of a GRKit root row (runtime/menu_settings.h). It
   borrows the MENU submenu Instant Review (controller 0x20000be, entry 10 of
   the submenu kind table FW_SUBMENU_KINDS), its three value pages (0x20000c3
   Display Time, 0x20000c4 Zoom Review, 0x20000c5), and two value pages of
   the MENU Setup tab (0x200009f, 0x20000a0), one for each row. Each is a
   plain SelectMenu page: its record has one title and no description. A
   switch in the SelectMenu start maps the page to its record; records 83, 84,
   85, 87, 88. A kind table entry holds the row count at +6, the row label IDs
   (u16) at +8, the row controllers (u32) at +0x14, a kind for each row (u32,
   0x21c for a row with a value page) at +0x28, and the row value methods (C++
   member pointers, 8 bytes) at +0x3c. A row without its kind draws its value
   over its label.
   A value method gets the submenu and the row. A value page shows the label
   ID of its SelectMenu record as title, which is the label of its row. */
#define SUBMENU_KIND_SIZE 0x64
#define SUBMENU_KIND_ROWS 6
#define SUBMENU_KIND_LABELS 8
#define SUBMENU_KIND_CONTROLLERS 0x14
#define SUBMENU_KIND_ROW_KINDS 0x28
#define SUBMENU_KIND_VALUES 0x3c
#define SETTINGS_SUBMENU 0x20000beU
#define SETTINGS_SUBMENU_KIND 10
#define SETTINGS_PAGES {0x20000c3U,0x20000c4U,0x20000c5U,0x200009fU,0x20000a0U}
/* The text IDs of the submenu title and of the title of each value page,
   which are also the row labels. The sixth row, which has no value page of
   its own, shows a label of another submenu. */
#define SETTINGS_TITLE_TEXT 0x1e7
#define SETTINGS_ROW_TEXTS {0x1e9,0x1eb,0x16e,0x194,0x1ed,0x1b0}
/* The text ID of the first of two options of Send, which shows with
   SETTINGS_TITLE_TEXT for the last (runtime/wireless_playback.h). */
#define WIRELESS_OPTION_TEXT 0x1e9
/* Options pages show checkboxes (runtime/menu_settings.h): the checked and
   unchecked images. A value page row sets the string view at ROW_TEXT_VIEW,
   and a submenu row its value view at ROW_VALUE_VIEW. */
#define CHECK_IMAGE_ON 0x10fU
#define CHECK_IMAGE_OFF 0x10eU
#define ROW_TEXT_VIEW 0xf8
#define ROW_VALUE_VIEW 0xfc
/* The label view of a submenu row, which its label setter sets. */
#define ROW_LABEL_VIEW 0xec

/* The tabs of the native MENU (runtime/menu_tab.h, runtime/menu_section.h).
   MENU has five tabs, Setup the last (MENU_TAB_SETUP). The table FW_MENU_TABS
   of the build header holds their descriptors. MENU copies each to a block of
   its TopMenu object, with its layout, as it makes the object. A descriptor
   has a title text ID; the icons of the tab while it is current, while the
   focus is on it, and else; its sections: their count, title text IDs, and
   first rows; and the row count (u8), then for each of MENU_TAB_MAX_ROWS rows
   its filler (a C++ member pointer) and its target controller, which is
   MENU_TAB_NO_PAGE for a row that opens nothing. A filler gets the row view
   and sets its label view and value view with the row setters. */
#define MENU_TAB_SETUP 4U
#define MENU_TAB_TITLE 0x8
#define MENU_TAB_ICON 0xa
#define MENU_TAB_ICON_FOCUS 0xc
#define MENU_TAB_ICON_OTHER 0xe
#define MENU_TAB_SECTIONS 0x68
#define MENU_TAB_TITLES 0x6a
#define MENU_TAB_STARTS 0x80
/* The TopMenu object: its root view, the view that marks the focus, the five
   tab icon views, the current tab (u8), the position record of each tab, the
   focus level (u8; 0: the tab icons, 1: the sections, 2: the rows), and the
   tab blocks. A block has the size MENU_TOP_BLOCK_SIZE. */
#define MENU_TOP_ROOT 0x158
#define MENU_TOP_MARKER 0x168
#define MENU_TOP_ICONS 0x16c
#define MENU_TOP_TAB 0x1b0
#define MENU_TOP_RECORDS 0x1b4
#define MENU_TOP_LEVEL 0x1f0
#define MENU_TOP_BLOCKS 0x228
#define MENU_TOP_BLOCK_SIZE 0x384
/* The controller IDs with which the shooting screen and playback open MENU.
   A return from a page of MENU has other IDs. */
#define MENU_OPEN_SHOOTING 0x200004bU
#define MENU_OPEN_PLAYBACK 0x200004dU
#define MENU_TAB_ROWS 0x8b
#define MENU_TAB_FILLERS 0x8c
#define MENU_TAB_TARGETS 0x1bc
#define MENU_TAB_NO_PAGE 0x10000000U
#define MENU_TAB_MAX_ROWS 38
#define MENU_ROW_LABEL_VIEW 0xec
#define MENU_ROW_VALUE_VIEW 0xf8
/* A native view keeps its frame {x, y, width, height} at VIEW_FRAME, and its
   vtable sets it at VIEW_SET_FRAME. The value of a MENU or submenu row shows
   in a column of VALUE_COLUMN pixels from the x of the view. */
#define VIEW_FRAME 0x20
#define VIEW_SET_FRAME 0x18
#define VALUE_COLUMN 140
/* The camera information page (Setup tab, Firmware Info/Options), which
   About GRKit opens: its controller, the text ID of its title, and its two
   lines, ASCII string views that the page update sets (menu_info_update)
   with FW_STRING_VIEW_SET_ASCII(view, text). */
#define INFO_CONTROLLER 0x200011aU
#define INFO_TITLE_TEXT 0x28d
#define INFO_LINES {0x168,0x16c}

/* AdjModeController fields. */
#define ADJ_CANVAS 0x4
/* The UI language byte of the UI settings object (UI_SETTINGS_SLOT): 18 is
   Traditional Chinese and 19 Simplified Chinese. */
#define LANGUAGE_SETTING 0x9ba
/* The text ID of the first Snap focus distance, 0.3 m, then 0.4, 1, 1.5, 2,
   2.5, 3.5, and 5 m (runtime/distance.h). */
#define SNAP_DISTANCE_TEXT 62
/* The text of the Snap setting Infinity, which other settings show too. */
#define SNAP_INFINITY_TEXT 12
/* The icons 1, 3, and 10 of the manual focus scale (runtime/distance.h). */
#define SCALE_ICON_ONE 0x83
#define SCALE_ICON_THREE 0x86
#define SCALE_ICON_TEN 0x84
/* The live-view display mode that DISP cycles, in the same settings object:
   0 full, 1 simple, 2 no information, 3 display off. */
#define DISPLAY_MODE_SETTING 0x912
#define ADJ_TITLE 0x160
#define ADJ_DETAIL 0x164
#define ADJ_DETAIL_VALUE 0x168
#define ADJ_CELLS 0x16c
#define ADJ_FRAME 0x180
#define ADJ_ICONS 0x184
#define ADJ_FN_GUIDE 0x1ac
/* The Fn hint of the Image Control slot (FW_GUIDE_SET_CONTENT): the Fn label,
   layout 10, and the settings icon. */
#define FN_GUIDE_TEXT 0x1cf
#define FN_GUIDE_ICON 0x233
#define ADJ_LIST 0x1f0
#define ADJ_SLOT 0x1f4
/* 1 in movie mode. */
#define ADJ_MOVIE_FIELD 0x270
#define ADJ_MOVIE(controller) BYTE(controller,ADJ_MOVIE_FIELD)
/* 1 while the held Fn action of an ADJ slot (type 13) runs. */
#define ADJ_FN_HELD 0x279

/* AdjModeController events (the first halfword of an event). */
#define EV_SWITCH 5
#define EV_SWITCH_END 8
/* A half-press of the shutter on a MENU value page, before the confirm that
   OK also sends. */
#define EV_HALF_PRESS 2
#define EV_FN 0x1b
/* An ADJ press, before the confirm that OK also sends. */
#define EV_ADJ_PRESS 0x1e
/* The argument of an Fn press. ADJ opens the native parameters on it. */
#define FN_PRESS_ARG 2
#define EV_TOUCH 0x30
#define EV_LEFT 0xce
#define EV_RIGHT 0xcf
#define EV_UP 0xd0
#define EV_DOWN 0xd1
#define EV_DIAL_UP 0xd4
#define EV_DIAL_DOWN 0xd5
#define EV_CONFIRM 0xd8
/* The request that FW_ADJ_OK posts, which ADJ also gets as an event. */
#define EV_OK_REQUEST 0x86

/* The playback metadata (FW_PLAYBACK_METADATA): +0x220 holds key 0x25, the
   Image Control tag. */
#define METADATA_TONE 0x220
/* The native Off icon, used until the installer provides the GRKit one. */
#define NATIVE_OFF_ICON() WORD(FW_ICON_TABLE,0x166*4)
/* The native icons of the settings of a recipe, as the camera's own menus
   show them (runtime/recipe_details.h), by ID in FW_ICON_TABLE, 0 for
   none: each white balance mode and each parameter in the portable order
   of runtime/native.h, each stored value of each correction, metering,
   and ND filter, then exposure compensation and the Auto ISO limit. */
#define NATIVE_DETAIL_MODE_ICONS 0xd5,0xe1,0,0,0xda,0xe2,0xd6,0xdb,0xdd,0xde,0xdc,0xe3,0xd9,0xdf,0xd7,0,0,0
#define NATIVE_DETAIL_PARAMETER_ICONS 0x1e3,0x1e1,0x1e2,0x1da,0x1db,0x1dc,0x1e5,0x1e4,0x1d9,0x1e9,0x1e9,0x1e9,0x1e9,0x1e0,0x1e9,0x1e9,0x1dd,0x1de,0x1de,0x1de,0
#define NATIVE_DETAIL_CORRECTION_ICONS 0xe5,0x117,0x118,0xe6,0x11c,0x11d,0x11e,0x11f,0x175,0x174,0xe9,0xeb,0xec,0xed,0xea,0xee
#define NATIVE_DETAIL_METERING_ICONS 0x222,0x220,0x223,0x221
#define NATIVE_DETAIL_ND_ICONS 0xef,0x183,0x184
#define NATIVE_DETAIL_COMPENSATION_ICON 0x288U
#define NATIVE_DETAIL_ISO_ICON 0x5eU
/* The contents that playback opens (FW_CONTENTS): the handle of the open
   file, and in it the path of the file, whose first byte, the drive
   letter, is 0. */
#define CONTENTS_HANDLE 0x24
#define CONTENTS_PATH 0x30
/* The playback metadata (FW_PLAYBACK_METADATA) holds the number of the
   folder and of the file of the photo that playback shows, as the page
   shows them (100-0001), as u16 values. Playback that opens before the last
   shot is saved shows that shot, while the contents keep the photo before
   it until another photo shows. */
#define METADATA_FOLDER 0xe
#define METADATA_FILE 0x10
/* Playback of one photo (runtime/playback_info.h): the ID of its controller,
   the slot of the controller in the controller factory
   (FW_CONTROLLER_FACTORY), which keeps it after playback ends, and its
   display, which DISP turns: PLAYBACK_DETAIL shows the detailed information,
   whose page, PLAYBACK_INFO_PAGE for the first one, follows in the next byte. Its
   canvas is the word at ADJ_CANVAS of the controller. */
#define PLAYBACK_SINGLE 0x4000001U
#define PLAYBACK_FACTORY_SLOT 0xc
#define PLAYBACK_DISPLAY 0x306
#define PLAYBACK_DETAIL 2U
#define PLAYBACK_INFO_PAGE 0U
/* The row of icons of Effect Icons in Playback on the first page
   (runtime/viewfinder.h: playback_paint), in the row of the drive mode, which
   stays free with each Image Control: the right of its last icon, the right
   of its last icon for a photo of interval shooting, whose shot number the
   camera shows at the right of the row, and of interval composite, whose
   time the camera shows before that, the left of its first icon, which
   the camera leaves free after the icons that it adds from the left (the
   drive mode, the self-timer), and the top of the row. */
#define PLAYBACK_INFO_ROW_RIGHT 700U
#define PLAYBACK_INFO_INTERVAL_RIGHT 520U
#define PLAYBACK_INFO_COMPOSITE_RIGHT 390U
#define PLAYBACK_INFO_ROW_LEFT 330U
#define PLAYBACK_INFO_ROW_TOP 120U
/* The crop badge of the photo on that page: the place of the camera's own,
   right of the focal length. */
#define PLAYBACK_CROP_LEFT 642U
#define PLAYBACK_CROP_TOP 180U
/* The time of the photo in the playback metadata. */
#define METADATA_TIME 0x3c0
/* The EXIF Orientation of the photo in the playback metadata. */
#define METADATA_ORIENTATION 0x2b0
/* RAW development, the Fn adjustments (runtime/develop.h). RawDevelopmentModel
   holds the selected Image Control: the category at DEVELOP_CATEGORY and the
   value of each category from DEVELOP_VALUES. Each Image Control has a
   parameter set of a byte for each parameter kind; that of Standard is at
   DEVELOP_PARAMETERS. The parameter page of the development edits the set of
   the selected Image Control. */
#define DEVELOP_CATEGORY 0x82
#define DEVELOP_VALUES 0x83
#define DEVELOP_PARAMETERS 0x97
/* RAW development, a recipe (runtime/develop_recipe.h). The model holds the
   white balance mode, its A-B and G-M shifts, a byte for each mode, the
   color temperature, Peripheral Illumination, Noise Reduction, and Shadow
   Correction. A parameter set has DEVELOP_SET_SIZE bytes, and the set of
   Image Control n is n - 1 sets after that of Standard. */
#define DEVELOP_BALANCE 0x4c
#define DEVELOP_TEMPERATURE 0x50
#define DEVELOP_BALANCE_BA 0x58
#define DEVELOP_BALANCE_GM 0x69
#define DEVELOP_BALANCE_SIZE (0x7aU - DEVELOP_BALANCE)
#define DEVELOP_PERIPHERAL 0x38d
#define DEVELOP_NOISE 0x394
#define DEVELOP_SHADOW 0x395
#define DEVELOP_SET_SIZE 17U
#define DEVELOP_TYPES {1,2,3,4,5,6,7,8,9,10,11,12,0,0,0,0,0,0,0,0,0}
#define DEVELOP_BALANCES {1,2,0,0,3,4,5,6,7,8,9,10,11,12,13,0,0,0}
#define DEVELOP_PARAMETER_KINDS {0,1,2,3,4,5,6,13,14,7,8,9,10,16,11,0xff,12,15,0xff,0xff,0xff}
/* RAW development, the Image Control list and the aspect list
   (runtime/menu.c): the controller ID word, the ID of each list, the ID of
   Preview, the full-screen picture that the preview button opens from the
   development and from its lists, and the first instruction of the row
   value of the model, which its entry hook replaces. */
#define CONTROLLER_ID 0x124
#define DEVELOP_TONE_LIST 0x4000025U
#define DEVELOP_PREVIEW 0x400001fU
#define DEVELOP_ASPECT_LIST 0x4000022U
/* The parameter page that Fn on the Image Control list opens, and the title
   view of that page. */
#define DEVELOP_PARAMETER_PAGE (DEVELOP_TONE_LIST + 6U)
#define DEVELOP_PARAMETER_TITLE 0x15c
#define DEVELOP_ASPECT_VALUE_FIRST "ldrb r3, [r0, #5]"
/* The list view of RawDevelopmentParameterSetController, and the style and
   the height of its row views. */
#define DEVELOP_LIST_VIEW 0x168
#define DEVELOP_ROW_STYLE 0x1aU
#define DEVELOP_ROW_HEIGHT 0x3aU
/* The first instruction of the row category, which its entry hook replaces.
   The subtitle of the list is at +0x160 of the controller (r4 in
   UpdateSubTitle), the subtitle of RawDevelopmentTopController in r6. */
#define DEVELOP_CATEGORY_FIRST "ldrb r3, [r0, #5]"
#define DEVELOP_LIST_TITLE ldr r3, [r4, #0x160]
#define DEVELOP_TOP_TITLE mov r3, r6
/* RawDevelopmentTopController: its native rows, and the kind of the GRKit
   row before them (runtime/menu.c); the register of the kind in its switches
   of the rows;
   the end of the decide method of its rows (r4 the controller) and of its
   row name method (the text ID in r0); and the
   offset from the default of its subtitle switch (r5 the controller) to
   the branch to the subtitle without a value. */
#define DEVELOP_TOP_ROWS 9
/* The text ID of the title of the Image Control list of the development,
   which the GRKit list replaces (runtime/menu.c). */
#define DEVELOP_TONE_TITLE 0x10aU
#define DEVELOP_TOP_ROW r0
#define DEVELOP_TOP_DECIDE_END sub sp, r11, #16; ldm sp, {r4, r11, sp, pc}
#define DEVELOP_TOP_NAME_END sub sp, r11, #12; ldm sp, {r11, sp, pc}
#define DEVELOP_TOP_NO_VALUE 0x28

/* LiveViewController: nonzero in movie mode, and the LCD canvas. */
#define LIVEVIEW_MOVIE 0x2d2
#define LIVEVIEW_CANVAS 0x15c
/* LiveViewController: the byte that makes UpdateLevelAlarm set the
   highlight warning again (FW_LIVEVIEW_LEVEL_UPDATE). */
#define LIVEVIEW_LEVEL_PENDING 0x4df
/* The posture word of the electronic level: 1 landscape, 2 upside down, 3
   and 4 the two vertical postures, 5 and 6 the lens down or up
   (runtime/picture.c: picture_turns). */
#define LEVEL_POSTURE 0x7c
/* The angles of the same object, s16 in quarters of a degree. LEVEL_ROLL_ZERO:
   the roll of a level camera in degrees. */
#define LEVEL_ROLL 0x86
#define LEVEL_PITCH 0x8a
#define LEVEL_ROLL_ZERO (-90)
/* Picture processing. GAMMA_BUILT: the word of the gamma object that is 1
   after the native curves are built. */
#define GAMMA_BUILT 0x3230
/* GAMMA_UPLOAD: the byte of the gamma object that makes the table build use
   the composed curves. */
#define GAMMA_UPLOAD 0x320a
/* DigitalFilterProcess plan: the grain stage flag that the stage gate sets. */
#define GRAIN_GATE_FLAG 0x24
/* Grain size. The shot settings hold the float APEX Sv of the shot at
   GRAIN_SV, which the EXIF ISO also uses. The granulation keeps the pitch and
   the height of its noise plane at fp - GRAIN_FILL_PITCH and
   fp - GRAIN_FILL_HEIGHT when it calls the noise fill FW_GRAIN_NOISE. */
#define GRAIN_SV 0xb68
#define GRAIN_FILL_PITCH 0x650
#define GRAIN_FILL_HEIGHT 0x644
/* The system counter behind the generic timer of the cores runs at 40 MHz
   (the GR III device tree and kernel log). Only Linux writes CNTFRQ, so the
   RTOS cores read 0 there. */
#define SYSTEM_COUNTER_MHZ 40U

/* The icons that the native sliders use (runtime/ui.h: ui_slider). */
#define UI_SLIDER_ICONS {0x230,0x40,0xc7,0x240}
/* The keyboard of the camera (runtime/ui.h): the controller ID of its
   copyright use, which the Copyright Information page opens.
   SoftwareKeyboardController sets its use from the controller ID at its
   start, in the byte KEYBOARD_FUNCTION; the copyright use is
   KEYBOARD_COPYRIGHT. */
#define KEYBOARD_CONTROLLER 0x2000105U
#define KEYBOARD_FUNCTION 0x1f0
#define KEYBOARD_COPYRIGHT 2U

/* Framing: the rows and the sizes of the family (runtime/firmware.h), from
   grkit_core::framing. GR III has the native aspects 3:2 and 1:1. Framing
   captures each ratio through a hidden aspect id from native 3:2, so the
   live view stays in 3:2: the wide ratios use the 16:9 id with their own
   heights, the narrow ones the 4:3 id with their own widths. */
#define FRAMING_FAMILY_GR3
#include "../framing_ratios.h"
/* Requested capture StillAspectRatio (CommonProperty +0x7b6). The property
   setter writes the next copy at [property+4]; readers see the current copy
   at [property] only after a later commit. Comparing the next copy sends
   each change once. */
#define FRAMING_CAPTURE_ASPECT() BYTE(WORD(WORD(WORD(((u32 (*)(void))FW_CAPTURE_PROPERTIES)(),0),0x518),4),0x7b6)
/* Native StillAspectRatio setter with the unchanged 3:2 UI value. It sends
   capture property 0xd4 again and posts no UI change event. */
#define FRAMING_REQUEST_ASPECT() (((u32 (*)(u32,u32))FW_STILL_ASPECT_SET)(FRAMING_SETTINGS(),0))
/* Resend the native StillAspectRatio value, as a native menu change does.
   The Framing capture hook maps a 3:2 request to the Framing ratio. */
#define MENU_FRAMING_REQUEST() do { u32 s=CALL0(FW_SETTINGS)(); CALL2(FW_STILL_ASPECT_SET)(s,CALL1(FW_STILL_ASPECT_GET)(s)); } while(0)
/* The native StillAspectRatio, and its setter as the native menu calls it:
   a change posts the UI change event and switches the live view. */
#define MENU_NATIVE_ASPECT() CALL1(FW_STILL_ASPECT_GET)(CALL0(FW_SETTINGS)())
/* GR IIIx runs this runtime with its 40 mm lens: the crops of CORE.CROP
   are 50, 57, 71, and 100 mm there (runtime/crop.h). */
#ifndef CROP_LENS_40MM
#define CROP_LENS_40MM() ((((u32 (*)(void))FW_PROJECT_TYPE)()&0xffU)==0)
#endif
#define MENU_SET_NATIVE_ASPECT(id) CALL2(FW_STILL_ASPECT_SET)(CALL0(FW_SETTINGS)(),(id))
/* GR III picks the live-view mode of the native aspect when the live view
   starts, so a native aspect change needs a stopped live view, as the native
   MENU has it. ADJ keeps the live view running. Stop it as a controller that
   needs no live view does: with an empty completion callback (std::function,
   16 bytes, no manager). Closing ADJ returns to the live-view controller,
   which starts the live view again in the mode of the new aspect. */
#define MENU_STOP_LIVE_VIEW() do { \
    u32 done[4]={0,0,0,0}, model=CALL0(FW_SHOOTING_MODEL)(); \
    CALL2(FW_LIVE_VIEW_END)(model,(u32)done); \
    CALL2(FW_LIVE_VIEW_STOP)(model,(u32)done); \
} while(0)
/* The size classifier at its aspect BL: the frame is {r4-r7,fp,ip,lr,pc},
   r7 = width, r4 = height, r6 = class pointer. */
#define CLASSIFY_WIDTH r7
#define CLASSIFY_CLASS r6
#define CLASSIFY_RETURN ldm sp, {r4,r5,r6,r7,fp,sp,pc}
/* RAW development (RawDevelopmentModel) of the photo in playback. The
   playback metadata (FW_PLAYBACK_METADATA) holds the width and the height of
   that photo at METADATA_SIZE, as u16 values 4 bytes apart. The development
   aspect 0 develops the capture aspect that the DNG records, DEVELOP_SQUARE
   is the native 1:1, and DEVELOP_NATIVE_ASPECTS has a bit for each capture
   aspect id that the camera develops itself (3:2 and 1:1). The
   initial-aspect hook gets the model in DEVELOP_MODEL and the recorded
   capture aspect in DEVELOP_ASPECT. */
#define METADATA_SIZE 0x30
/* The playback metadata also holds the time of that photo at METADATA_TIME
   (build header), in the layout of GrkitDateTime (runtime/sdk/grkit.h).
   RawDevelopmentModel has its state at DEVELOP_STATE: 0 while no
   development runs. */
#define DEVELOP_STATE 4
/* 1 while the development makes its JPEG, from Execute to its end. */
#define DEVELOP_EXECUTES 0x14
/* RawDevelopmentModel holds at DEVELOP_SETTINGS the settings that it reads
   from the DNG, with the crop factor at SHOT_CROP, as a shot does. The
   playback metadata holds the Exif 35 mm focal length of the photo in mm,
   below 256 for each lens, at METADATA_FOCAL_35MM. */
#define DEVELOP_SETTINGS 0x24
#define METADATA_FOCAL_35MM 0x280
#define DEVELOP_SQUARE 2
/* The value of the Standard Image Control in the development (category 0). */
#define DEVELOP_STANDARD 1
#define DEVELOP_NATIVE_ASPECTS 0x9U
#define DEVELOP_MODEL r4
#define DEVELOP_ASPECT r2
/* Resize: the register of the source size at the end of its getter, and the
   aspect that the resize job gives a 16:9 and a 4:3 source size. */
#define RESIZE_SIZE r4
#define RESIZE_JOB_WIDE 1
#define RESIZE_JOB_NARROW 2

/* The size of SelectMenuController, and the view type and the text view of
   CheckBoxListLineView (runtime/menu_settings.h). */
/* The string view of the submenu title view (submenu +0x15c): the title
   setter (2.10: 0x533a2ba0) sets the text ID of this view. */
#define SUBMENU_TITLE_STRING 0xf0
#define SELECT_MENU_SIZE 0x1d4U
/* The string view of the SelectMenuController title, whose text ID its
   start sets from its kind. */
#define SELECT_TITLE_STRING 0x160
/* The guides of MENU and OK of a SelectMenuController, and the views of the key
   icon and of the text of a guide. */
#define SELECT_GUIDE_MENU 0x178
#define SELECT_GUIDE_OK 0x17c
#define GUIDE_KEY 0xf4
#define GUIDE_TEXT 0xf8
/* The return icon of the MENU guide of a native submenu. */
#define GUIDE_ICON_RETURN 0x154
/* The text ID of a string view (a halfword), which FW_STRING_VIEW_RESET sets:
   the view measures its text when the ID changes. */
#define STRING_VIEW_TEXT 0xea
/* The methods of the SelectMenuController vtable. */
#define SELECT_VTABLE_SLOTS 15U
/* The Start and Stop methods of a controller, which a controller change
   calls. */
#define SELECT_START_SLOT 5U
#define SELECT_STOP_SLOT 14U
/* The events that a SelectMenu page gets after MENU (CANCEL), and after OK
   and MENU (DONE): DONE returns the page. */
#define SELECT_EV_CANCEL 0xdaU
#define SELECT_EV_DONE 0xa2U
/* The fewest row views of a SelectMenuController. Its constructor builds a
   view for each row of its longest kind (+0x199). The longest native kind has
   21 rows, and no GRKit hook borrows it (2.10: kind table 0x53b3c6c0). The
   firmware can build the controller before INSTALL, so a value page on it
   shows at most these rows. A long value page shows on an own controller
   (runtime/menu_settings.h). */
#define SELECT_MENU_ROWS 21U
#define CHECK_LINE_TYPE 0x2aU
#define CHECK_TEXT_VIEW 0xf0

/* Visible-area id of a native aspect. GR III offers only 3:2 (0) and 1:1 (3). */
#define PICTURE_NATIVE_ID(native) ((native)==3 ? 3 : 0)

/* The shooting data of a shot (picture_shot), at these offsets from its shot
   settings pointer: the data that the camera writes into the EXIF of the
   picture. The exposure is in APEX values (float): Av, Tv, and Sv, then the
   exposure compensation. A time or bulb exposure
   (SHOT_LONG_MODE values SHOT_LONG_FIRST and the next) holds its time in
   microseconds (u64) at SHOT_TIME; another shot holds it there (u32) when the
   byte SHOT_TIME_SET is set. The capture time: the year (u16), then the
   month, the day, a gap, the hour, the minute, and the second. The focal
   length is a float in mm; times 1.5339 (runtime/picture.c) and the crop
   factor (float) at SHOT_CROP, it is the focal length of 35 mm film. The flash: on
   (byte), its mode (byte, 1 or 3 with red-eye reduction), and fired (byte).
   The program and the metering are bytes of the settings of the shot, with
   their EXIF codes. */
#define SHOT_SETTINGS 0x6c4
#define SHOT_APEX 0xb60
#define SHOT_TIME 0x918
#define SHOT_TIME_SET 0x94c
#define SHOT_LONG_MODE (SHOT_SETTINGS + 0x8b)
#define SHOT_LONG_FIRST 7
#define SHOT_TAKEN 0x944
#define SHOT_FOCAL 0x694
#define SHOT_CROP 0x7b8
/* CORE.CROP (runtime/crop.h): the side of the frame of each crop in
   1/65536 of the uncropped view. runtime/framing_ratios.h gives the factor
   of each crop, so that the Exif focal length (18.3 mm x 1.5339 x the
   factor) names it. The shot request object holds the copy of the capture
   settings of a shot at CROP_SHOT_COPY, with its factor at SHOT_CROP. */
#define CROP_SCALES 65536,52429,45875,36700,26214
/* The Exif 35 mm focal length of a photo of each crop that the camera does
   not have, 40 and 70 mm, 0 for the others (runtime/crop.h: crop_of_photo);
   GR IIIx: 57 and 100 mm. */
#define CROP_FOCALS 0,0,40,0,70
#define CROP_FOCALS_LENS_40MM 0,0,57,0,100
/* The icon of no crop, which hides the live-view crop badge. */
#define CROP_BADGE_OFF 0
/* The live view zooms to the factor of a crop (runtime/framing.S:
   crop_live). */
#define CROP_LIVE_FACTOR 1
#define CROP_SHOT_COPY 0x44c8
/* The instruction that the shot hook displaces (runtime/framing.S). */
#define CROP_SHOT_DISPLACED mov r0, r4
/* DNGMetaDataWriter::TiffEntryDataSetter: RAW image info and shot metadata. */
#define DNG_SETTER_INFO 0x7c
#define DNG_SETTER_SHOT 0x84
#define SHOT_FLASH_ON 0xde
#define SHOT_FLASH_MODE 0x760
#define SHOT_FLASH_FIRED 0x71aa8
#define SHOT_PROGRAM (SHOT_SETTINGS + 0x8b)
#define SHOT_PROGRAM_CODES 2,4,3,0,1,1,1,1,1
#define SHOT_METERING (SHOT_SETTINGS + 0x8e)

/* The GF-2 Flash Mode (runtime/flash_gf2.h). The word of the exposure
   program object (runtime/framing.S: flash_gf2_program) and of the object
   of the plan of the GF-2 Flash Mode (flash_gf2) that holds the exposure
   record, then the fields of that record. The exposure of the shot is in
   codes of 1/8 EV: Tv and Av are 8 Tv + 68 and 8 Av + 68 (APEX, as
   FLASH_GF2_CODE_ZERO is Tv 0 and Av 0), and Sv is 8 (Sv - 1), so
   FLASH_GF2_SV_100 is ISO 100. The program runs the plan of the GF-2 Flash
   Mode for a shot with the flash (FLASH_GF2_UNLIT 0) that the camera does
   not set (FLASH_GF2_LINKED 0) while the mode is on (FLASH_GF2_ON). */
#define FLASH_GF2_PROGRAM_RECORD 0x28
#define FLASH_GF2_RECORD 0x10
#define FLASH_GF2_UNLIT 0xad           /* u8: not 0 for a shot without the
                                          flash */
#define FLASH_GF2_ISO_AUTO 0x12c       /* u8: not 0 with ISO Auto */
#define FLASH_GF2_ISO_LOWEST 0x12e     /* u16 Sv codes: the range of ISO Auto */
#define FLASH_GF2_ISO_HIGHEST 0x130
#define FLASH_GF2_TV 0x166             /* u16 codes: the exposure of the shot */
#define FLASH_GF2_AV 0x168
#define FLASH_GF2_SV 0x16a
#define FLASH_GF2_LINKED 0x18d         /* u8: not 0 for a flash whose output
                                          the camera sets */
#define FLASH_GF2_ND 0x65b             /* u8: 1 with the ND filter in */
#define FLASH_GF2_DISTANCE 0x680       /* u32: the subject distance in mm */
#define FLASH_GF2_ON 0x6d0             /* u8: not 0 in the GF-2 Flash Mode */
#define FLASH_GF2_CODE_ZERO 68
#define FLASH_GF2_SV_100 32
/* The fastest shutter speed, 1/4000 s. */
#define FLASH_GF2_TV_FASTEST 164
/* The guide number that the plan takes, 16 log2 of GN 2.95 at ISO 100 in
   metres, and with the ND filter on, 2 EV less. */
#define FLASH_GF2_GUIDE 25
#define FLASH_GF2_GUIDE_ND 9
/* The Av codes of the aperture of the lens, f/2.8 to f/16. */
#define FLASH_GF2_AV_WIDEST 92
#define FLASH_GF2_AV_NARROWEST 132
/* Exposure Preview (runtime/framing.S: exposure_program): the fields of the
   same record that the auto exposure of the live view reads. The live view
   takes the exposure of the shot for M and the modes of a long exposure,
   EXPOSURE_MODE_M and the next three. The bias is 64 - 8 EV of the
   exposure compensation. */
#define EXPOSURE_MOVIE 0x3a            /* u8: 0 for stills, else a movie */
#define EXPOSURE_PROGRAM_HALF 0x8e     /* u16: EXPOSURE_MODE_P and the others */
#define EXPOSURE_MODE_P 0
#define EXPOSURE_MODE_TV 1
#define EXPOSURE_MODE_AV 2
#define EXPOSURE_MODE_M_AUTO_ISO 4
#define EXPOSURE_MODE_M 5
#define EXPOSURE_BIAS_CODE 0x16c       /* u16 */
#define EXPOSURE_BIAS_CODE_ZERO 64
#define EXPOSURE_MISS_CODE 0x16e       /* u16: 64 - 8 EV by which the shot is
                                          brighter than the camera wants */
#define EXPOSURE_ND_MODE 0x659         /* u8: 1 with ND On */
#define EXPOSURE_ND_MODE_ON 1
#define EXPOSURE_ND FLASH_GF2_ND
/* FLASH_GF2_UNLIT is 0 in the live view with and without a flash. In the
   GF-2 Flash Mode, the program is EXPOSURE_MODE_P. */
#define EXPOSURE_FLASH_BYTE FLASH_GF2_LINKED

/* The native processing applies saturation before the tone curves. GR IV
   applies it after them, so a native look moves it (runtime/picture.c). */
#define NATIVE_SATURATION_BEFORE_CURVES 1

/* The mode dial (runtime/mode_dial.h). The switch model of the App
   (DIAL_SWITCHES, build header) keeps the state of each switch in a byte at
   DIAL_SWITCH_STATES + 8 x its ID. The mode dial is switch DIAL_SWITCH: P 3,
   Tv 5, Av 6, M 8, and U1 to U3 from DIAL_CODE_U1. The first byte of the
   header of the settings object (DIAL_SETTINGS, build header) is the user
   mode box that the camera loaded, 0 for P to M. The settings of a position
   are loaded when that box is not 0 for a user mode, and 0 for another
   position. */
#define DIAL_SWITCH_STATES 0x114
#define DIAL_SWITCH 38
#define DIAL_CODE_U1 10U
#define DIAL_POSITION() BYTE(DIAL_SWITCHES,DIAL_SWITCH_STATES+DIAL_SWITCH*8)
/* The half-press of the shutter: switch SWITCH_S1 of the same switch model,
   whose state is 2 while the switch is pressed and 1 when it is released
   (S2, the full press, is switch 3). */
#define SWITCH_S1 2
#define SHUTTER_HALF_PRESSED() (BYTE(DIAL_SWITCHES,DIAL_SWITCH_STATES+SWITCH_S1*8)==2U)
#define DIAL_NATIVE_SETTLED(position) \
    ((BYTE(WORD(DIAL_SETTINGS,0),0)!=0)==((u32)((position)-DIAL_CODE_U1)<3U))
/* The native slots of the user modes (runtime/mode_dial.h) are the six
   boxes of the settings object. Its word 1 points to the current settings
   record, and word 2 + n to that of box n (1 to 6); a record has
   DIAL_RECORD_SIZE bytes. A user mode loads the box that the byte at
   DIAL_BOX_ASSIGN + 2 x (u - 1) of the current record gives, 1 to 6. Each
   of the eight records holds the name of each box, ASCII of at most 32
   characters with 0 after it, and whether the box is registered; the
   setters of the firmware write the eight records, as the core does. The
   save copies the current settings into box n (FW_BOX_SAVE); the native
   Save Settings calls it too, and the hook of the save is at its entry. The
   setter of the box of user mode u (FW_BOX_ASSIGN1 to 3)
   writes the eight records and tells the camera of a change, as the native
   Recall does. DIAL_SHARED_CODES and DIAL_SHARED_NAMES give P, Av, Tv, and
   M, the positions that share their settings, in the order of the Mode
   Dial page. */
#define DIAL_SHARED_CODES 3U,6U,5U,8U
#define DIAL_SHARED_NAMES {'P',0},{'A','v',0},{'T','v',0},{'M',0}
#define DIAL_RECORD_SIZE 0xb26U
#define DIAL_RECORD() WORD(DIAL_SETTINGS,4)
#define DIAL_BOX_ASSIGN 0x7e0U
#define DIAL_BOXES 6U
#define DIAL_NAME_RECORDS 8U
#define DIAL_NAME_RECORD(i) WORD(DIAL_SETTINGS,4U+4U*(i))
#define DIAL_BOX_NAME 0x7e6U
#define DIAL_BOX_NAME_STRIDE 0x22U
#define DIAL_BOX_REGIST 0x8b2U
#define DIAL_BOX_NAME_FIELD(slot) (DIAL_BOX_NAME+DIAL_BOX_NAME_STRIDE*((slot)-1U))
#define DIAL_BOX_REGIST_FIELD(slot) (DIAL_BOX_REGIST+2U*((slot)-1U))
#define DIAL_SLOT_NAME_AT(slot) (DIAL_RECORD()+DIAL_BOX_NAME_FIELD(slot))
#define DIAL_SLOT_REGIST_AT(slot) (DIAL_RECORD()+DIAL_BOX_REGIST_FIELD(slot))
#define DIAL_SLOT_OF(u) dial_box_of(u)
#define DIAL_SLOT_SAVE(slot) CALL2(FW_BOX_SAVE)(DIAL_SETTINGS,(slot))
#define DIAL_SLOT_NAME_SET(slot,name,registered) dial_names_write((slot),(name),(registered))
#define DIAL_SLOTS DIAL_BOXES
#define DIAL_SLOT_ASSIGN(u,slot) \
    CALL2((u)==1U ? FW_BOX_ASSIGN1 : (u)==2U ? FW_BOX_ASSIGN2 : FW_BOX_ASSIGN3)(DIAL_SETTINGS,(slot))

/* The canvas of CORE.BORDER (runtime/canvas_shot.h). A still develops in
   StillMake into the bank of its recipe R: R2Y writes the source picture in
   stripes, then BackResize makes the main picture and the previews, which
   the JPEG encode takes. Each picture is a 32-byte descriptor in R: +4 Y,
   +8 interleaved CbCr (4:2:2), +0x10 u16 width and height, +0x14 u16 pitch
   and rows. The R2Y hook gets the config of the stripe send, which is
   R + CANVAS_R2Y_RECIPE, and the StillMake module + CANVAS_R2Y_MODULE_BIAS;
   the BackResize hook gets its config, R + CANVAS_RESIZE_RECIPE, and the
   module. */
#define CANVAS_R2Y_RECIPE 0x96c
#define CANVAS_R2Y_MODULE_REG r4
#define CANVAS_R2Y_MODULE_BIAS 0x9000
#define CANVAS_R2Y_CONFIG_REG r6
#define CANVAS_RESIZE_RECIPE 0x904
#define CANVAS_RESIZE_MODULE_REG r7
#define CANVAS_RESIZE_CONFIG_REG r4
/* The instruction that the BackResize hook replaces. */
#define CANVAS_RESIZE_STOCK ldr r2, [fp, #-0x28]
/* The descriptors of R: the R2Y source, the R2Y resize output (a quick
   view), the main picture, the screennail, and the thumbnail. */
#define CANVAS_SOURCE 0x70
#define CANVAS_QUICK 0x90
#define CANVAS_MAIN 0xb0
#define CANVAS_SCREENNAIL 0xd0
#define CANVAS_THUMBNAIL 0xf0
/* The developed bank of R, its size, and the shot settings of the picture
   (the key of the shot ring). */
#define CANVAS_BANK 0x304
#define CANVAS_BANK_SIZE 0x364
#define CANVAS_SHOT 0x44c8
/* The source starts this many rows after the main picture in the bank. */
#define CANVAS_SOURCE_ROWS 144U
/* Above the top margin, the canvas keeps the guard rows of the stock layout,
   which R2Y may write. */
#define CANVAS_ROWS_ABOVE(top) (2U*CANVAS_SOURCE_ROWS+(top))
/* The stripe send config: the source Y and CbCr, then the Y and CbCr of the
   R2Y resize output. The module: the Y and CbCr of the stripe, and the u16
   output pitch of R2Y. */
#define CANVAS_CONFIG_SOURCE 0x18
#define CANVAS_CONFIG_QUICK 0x20
#define CANVAS_MODULE_SOURCE 0x9950
#define CANVAS_MODULE_PITCH 0x9960
/* The playback and the review need each preview at the size of its box. */
#define CANVAS_PREVIEW_BOX 1
/* FW_CANVAS_FILL(0, descriptor, color, 1) fills the rectangle of a
   descriptor through the IIP and returns when it is done; the last argument
   leaves out its cache maintenance. Its descriptor adds +0 format (1 for
   4:2:2), +0x18 u16 x and y, and +0x1c tag 2. */
#define CANVAS_FILL_FORMAT 1U
#define CANVAS_FILL_TAG 2U
/* FW_CANVAS_FILL splits a rectangle of this many pixels or more into parts
   and then asserts that its pitch is its width. */
#define CANVAS_FILL_PIXELS 0x100000U
#define CANVAS_FILL_BLACK 1U
#define CANVAS_FILL_WHITE 2U

/* The pictures of the JPEG table of the firmware that the power-off shows,
   by the edition of the camera, a bit for each index: 2, 3, and 10 to 14.
   The earlier builds have no pictures 13 and 14, and ask for none
   (runtime/goodbye.h). */
#define FW_GOODBYE_INDEXES 0x7c0cU

/* The AF (runtime/focus.h). The settings payload (FW_SETTINGS_DOMAIN: +0x518
   -> control -> payload) holds the focus distance of the lens in mm at
   FOCUS_LENS_MM. The hooks of runtime/menu.S keep the registers of their
   sites: ApplySnapDistance holds the Snap distance in cm in FOCUS_SNAP_CM at
   its junction, the drive choice of AF-C sets FOCUS_AFC_REG, and the MOVTs
   of the AF tables set FOCUS_BASE_REG, FOCUS_FALLS_REG, and FOCUS_FLOOR_REG.
   The drive level function has level 3 for the darkest light (FOCUS_LEVEL).
   The copies of the AF tables have FOCUS_*_BYTES bytes of the stock table,
   in which Low-Light AF scales the first FOCUS_BASE_TUNED margin bases by
   0.32, sets the first FOCUS_FALLS_TUNED rise counts to 2, and sets the
   first FOCUS_FLOOR_TUNED rise floors to 0.014: the values that nils-fl/
   RicohGR measured on GR IIIx 1.60. The focal length gives the hyperfocal
   distance at f/2.8 and a circle of 0.02 mm. FOCUS_SNAP_LEAST_MM is the
   closest distance that AF to Snap gives the lens: the near limit of the
   lens driver without macro, to which it moves a closer Snap distance.
   With macro, the camera focuses with AF and applies no Snap distance. */
#define FOCUS_LENS_MM 0x698
#define FOCUS_SNAP_CM r4
#define FOCUS_AFC_REG r3
#define FOCUS_BASE_REG r0
#define FOCUS_FALLS_REG r3
#define FOCUS_FLOOR_REG r2
#define FOCUS_LEVEL 1
#define FOCUS_BASE_BYTES 32U
#define FOCUS_BASE_TUNED 6U
#define FOCUS_FALLS_BYTES 16U
#define FOCUS_FALLS_TUNED 1U
#define FOCUS_FLOOR_BYTES 128U
#define FOCUS_FLOOR_TUNED 1U
#define FOCUS_HYPERFOCAL_MM() (CROP_LENS_40MM() ? 12190 : 5998)
#define FOCUS_SNAP_LEAST_MM() (CROP_LENS_40MM() ? 178 : 97)
/* Whether the focus mode of the settings is an AF mode: not 9 (MF), 10
   (Snap), or 11 (Infinity), as ApplySnapDistance reads it. */
#define FOCUS_MODE_AF() ({ u32 focus_mode_=CALL1(FW_FOCUS_MODE)(CALL0(FW_SETTINGS)()); \
    focus_mode_<9U || focus_mode_>11U; })
/* Whether the focus setting of still pictures is Snap: the stored setting,
   which Full Press Snap and touch AF do not change for their time. */
#define FOCUS_SETTING_SNAP() ({ u32 focus_settings_=CALL0(FW_SETTINGS)(); \
    if(focus_settings_) focus_settings_=WORD(focus_settings_,NATIVE_RECORD); \
    focus_settings_ && BYTE(focus_settings_,NATIVE_FOCUS_FIELD)==NATIVE_FOCUS_SNAP; })
/* Whether the focus setting of still pictures is an AF mode with Full Press
   Snap On, which applies the Snap distance at a full press. */
#define NATIVE_FULL_PRESS_SNAP_FIELD 0x138U
#define FOCUS_SETTING_FULL_PRESS_SNAP() ({ u32 press_settings_=CALL0(FW_SETTINGS)(), press_focus_; \
    if(press_settings_) press_settings_=WORD(press_settings_,NATIVE_RECORD); \
    press_focus_=press_settings_ ? BYTE(press_settings_,NATIVE_FOCUS_FIELD) : NATIVE_FOCUS_SNAP; \
    (press_focus_<9U || press_focus_>11U) && BYTE(press_settings_,NATIVE_FULL_PRESS_SNAP_FIELD)!=0; })
/* The state of the camera at a key of the shooting screen, in the App task
   (runtime/snap_dial.h), as the native key code reads it: the exposure
   program (EXPOSURE_MODE_*), the focus mode in effect, which is an AF mode
   while Macro Mode is on, whether the camera is in movie mode
   (NATIVE_MOVIE_MODE_FLAG of the settings record), and whether the Snap
   distance priority program sets the focus. */
#define NATIVE_MOVIE_MODE_FLAG 0x44U
/* Whether the ISO setting of the ISO button shows over the shooting screen,
   where the rear and the front dial change the ISO: a flag of the settings
   record (CommonSvSettingMode). The ISO button turns it on and off, and the
   press of another key, such as OK or Up, turns it off. */
#define NATIVE_ISO_SETTING_FLAG 0x2aU
#define KEY_ISO_SETTING() (BYTE(WORD(CALL0(FW_SETTINGS)(),NATIVE_RECORD),NATIVE_ISO_SETTING_FLAG)!=0)
/* The first command of a command list of the key code, or 0 for none: word 0
   of the list points to the begin and end pointers of the commands, whose
   first half-word is the command. */
#define KEY_COMMAND(list) ({ u32 key_list_=WORD(list,0); \
    key_list_ && WORD(key_list_,0)!=WORD(key_list_,4) ? HALF(WORD(key_list_,0),0) : 0U; })
#define KEY_COMMAND_REPLACE(list,command) (HALF(WORD(WORD(list,0),0),0)=(u16)(command))
/* Leave no command in a list with commands. */
#define KEY_COMMAND_DROP(list) (WORD(WORD(list,0),4)=WORD(WORD(list,0),0))
#define KEY_COMMAND_EXPOSURE_PLUS 0x3eU
#define KEY_COMMAND_EXPOSURE_MINUS 0x3fU
#define KEY_COMMAND_SNAP_END 0x4eU
#define KEY_COMMAND_MACRO 0x71U
#define KEY_PROGRAM() CALL1(FW_SHOT_PROGRAM)(WORD(CALL0(FW_CAPTURE_PROPERTIES)(),0))
#define KEY_FOCUS_MODE() CALL1(FW_FOCUS_MODE)(CALL0(FW_SETTINGS)())
#define KEY_MOVIE() (BYTE(WORD(CALL0(FW_SETTINGS)(),NATIVE_RECORD),NATIVE_MOVIE_MODE_FLAG)!=0)
/* The Snap setting of still pictures in cm, and the native apply of the focus
   mode, which the camera calls after a change of the Snap distance by Up and
   the front dial: it moves the lens to the Snap distance in Snap, and does
   nothing while the camera takes a picture. It starts no AF. */
#define KEY_SNAP_CM() WORD(WORD(CALL0(FW_SETTINGS)(),NATIVE_RECORD),NATIVE_SNAP_DISTANCE_FIELD)
#define KEY_FOCUS_APPLY() CALL2(FW_FOCUS_APPLY)(CALL0(FW_FOCUS_MODEL)(),0)
/* The state of the native Snap adjustment: KEY_SNAP_ADJUST_HELD while Up is
   held in Snap, 2 after a turn of the front dial then, else 0. And the icon
   that the live view shows beside the value that the rear dial changes. */
#define KEY_SNAP_ADJUST() CALL1(FW_SNAP_ADJUST)(CALL0(FW_SNAP_ADJUST_MODEL)())
#define KEY_SNAP_ADJUST_HELD 1U
#define KEY_SNAP_ADJUST_SET(state) (BYTE(CALL0(FW_SNAP_ADJUST_MODEL)(),4)=(u8)(state))
#define KEY_REAR_DIAL_ICON 0x7eU
/* Whether a full press takes Snap now, in an AF mode with Full Press Snap: the
   camera takes Up and the front dial for the Snap distance then, as in Snap. */
#define KEY_FULL_PRESS_SNAP() (CALL1(FW_FULL_PRESS_SNAP)(CALL0(FW_SHOOTING_MODEL)())!=0)
#define KEY_SNAP_PRIORITY() (!CALL1(FW_SNAP_PRIORITY)(CALL0(FW_SETTINGS)()))

#endif
