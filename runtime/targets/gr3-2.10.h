/* RICOH GR III 2.10 (also GR IIIx 1.60): the firmware addresses and the
   values of the 2.10 build. gr3.h has the layouts and constants of each GR
   III build. The addresses are those of the pinned 2.10 image. Each is a
   FIRMWARE() symbol that the installer relocates, as on GR IV. */
#ifndef GRKIT_TARGET_H
#define GRKIT_TARGET_H

#include "gr3.h"
/* The native settings of recipes (runtime/native.h), from the firmware. */
#include "gr3-2.10-native.h"

/* Camera settings and the still aspect property. */
#define FW_SETTINGS FIRMWARE(0x5320b31c)
#define FW_STILL_ASPECT_GET FIRMWARE(0x53245260)
#define FW_STILL_ASPECT_SET FIRMWARE(0x532525a4)
/* The setter of the wireless LAN on the camera settings (FW_SETTINGS), 0 or
   1, as the switch of the camera calls it (runtime/wireless.h). */
#define FW_WLAN_SET FIRMWARE(0x53258964)
/* The options of the native file transfer in playback
   (runtime/wireless_playback.h). */
#define FW_PLAYBACK_TRANSFERS FIRMWARE(0x53b42e54)
/* The crop factor of CORE.CROP (runtime/crop.h): its getter and setter on
   the camera settings (FW_SETTINGS), with the factor as a float in s0. */
#define FW_CROP_GET FIRMWARE(0x5324526c)
#define FW_CROP_SET FIRMWARE(0x53252684)
/* The project type that the RTOS sets at boot: 1 on GR III, 0 on GR IIIx
   (2 before it is set). It takes no lock. */
#define FW_PROJECT_TYPE FIRMWARE(0x536b44ec)
/* ShootingModel singleton, and the two requests with which a controller that
   needs no live view stops it (Controller live-view dispatch 0x5316d9b4,
   state 1). Each takes the model and a completion callback. */
#define FW_SHOOTING_MODEL FIRMWARE(0x5320b19c)
#define FW_LIVE_VIEW_END FIRMWARE(0x53238b40)
#define FW_LIVE_VIEW_STOP FIRMWARE(0x53238724)
#define FW_CAPTURE_PROPERTIES FIRMWARE(0x53525d5c)
/* Settings domain (gr3.h: SETTINGS_IC_TYPE). The native monochrome types are
   those of the ImageTone table 0x53d2b6f4 (gr3.h: NATIVE_MONOCHROME_TYPES). */
#define FW_SETTINGS_DOMAIN FIRMWARE(0x553458b0)

/* Allocation and the vector helpers of View children. */
#define FW_ALLOCATE FIRMWARE(0x536af2a8)
#define FW_VECTOR_INSERT FIRMWARE(0x536b6de4)
#define FW_VECTOR_ERASE FIRMWARE(0x536b6f68)

/* View classes. */
#define FW_VIEW_SET_TOUCH FIRMWARE(0x533abeb0)
#define FW_VIEW_SET_PARENT FIRMWARE(0x533ac120)
#define FW_VIEW_SET_TOUCHABLE FIRMWARE(0x533ac1b4)
#define FW_VIEW_SET_X FIRMWARE(0x533ac568)
#define FW_VIEW_SET_Y FIRMWARE(0x533ac5e4)
#define FW_VIEW_INVALIDATE FIRMWARE(0x533ad308)
/* ScreenDevice::OnSetLevelAlarm(screen, mode): sets the live-view highlight warning. */
#define FW_LEVEL_ALARM FIRMWARE(0x536ce030)
/* LiveViewController::UpdateLevelAlarm(controller, 1): sets the warning again
   while LIVEVIEW_LEVEL_PENDING is set. */
#define FW_LIVEVIEW_LEVEL_UPDATE FIRMWARE(0x5317645c)
/* The electronic level: a static object whose second word points to the
   level, or holds 0 before the level exists (runtime/processing.h). */
#define FW_LEVEL FIRMWARE(0x5536e7f0)
#define FW_VIEW_SET_VISIBLE FIRMWARE(0x533ad3c0)
#define FW_LINE_VIEW_INIT FIRMWARE(0x53393d84)
#define FW_LINE_VIEW_SET_STYLE FIRMWARE(0x53393e00)
#define FW_LINE_VIEW_DESTROY FIRMWARE(0x53393d54)
#define FW_ICON_VIEW_INIT FIRMWARE(0x5339a908)
#define FW_ICON_VIEW_SET_ICON FIRMWARE(0x5339a9a0)
#define FW_ICON_VIEW_DESTROY FIRMWARE(0x5339a874)
#define FW_STRING_VIEW_RESET FIRMWARE(0x53396f80)
/* The width of the text of a string view, in pixels. */
#define FW_STRING_VIEW_WIDTH FIRMWARE(0x53396dc8)
#define FW_LIST_SET_COUNT FIRMWARE(0x53394e8c)
#define FW_LIST_ROW FIRMWARE(0x53394758)
#define FW_LIST_SAVE FIRMWARE(0x533947f0)
#define FW_LIST_CURSOR FIRMWARE(0x53394820)
#define FW_LIST_WIDTH FIRMWARE(0x533948c4)
#define FW_LIST_RESTORE FIRMWARE(0x53395224)
#define FW_LIST_SET_CURSOR FIRMWARE(0x53395430)
#define FW_LIST_MOVE FIRMWARE(0x53395260)
#define FW_ROW_SET_ICON FIRMWARE(0x533a1734)
#define FW_ROW_SET_CHECK FIRMWARE(0x533a19b4)

/* AdjModeController: methods and the touch callback pair of a toolbar icon. */
#define FW_ADJ_SNAPSHOT FIRMWARE(0x531a0150)
#define FW_ADJ_TOUCH_ENTER FIRMWARE(0x531a16c4)
#define FW_ADJ_TOUCH_LEAVE FIRMWARE(0x531a1874)
#define FW_ADJ_SLOT_TYPE FIRMWARE(0x531a2820)
/* Image Control processing (runtime/processing.S): the three type tables that
   the parameter build loads before the module_processing site, the
   instruction after those loads, and the two gamma calls of the packet tail:
   the reset of the shared gamma helper, then the special type-16 path. */
#define FW_IC_TABLE_0 FIRMWARE(0x55018d94)
#define FW_IC_TABLE_1 FIRMWARE(0x55018cf0)
#define FW_IC_TABLE_2 FIRMWARE(0x55018e4c)
#define FW_PROCESSING_RESUME FIRMWARE(0x536dc2ac)
#define FW_PACKET_GAMMA_RESET FIRMWARE(0x536f00c4)
#define FW_PACKET_SPECIAL_PATH FIRMWARE(0x536eff34)
/* The row lists of the parameter page hold the Toning rows of Retro at
   0x53b3488c (gr3.h: PARAMETER_TONING_BASE). */
/* The submenu kind table of the native settings page of a GRKit root row
   (gr3.h: SUBMENU_KIND_*). */
#define FW_SUBMENU_KINDS FIRMWARE(0x53b3fb10)
/* The guides of a SelectMenu value page: OK and MENU. */
#define SELECT_GUIDE_OK_TEXT 0x301
#define SELECT_GUIDE_BACK_TEXT 0x302
/* The setters of a guide: its key icon, with a text or with an icon. */
#define FW_GUIDE_SET_TEXT FIRMWARE(0x5339b61c)
#define FW_GUIDE_SET_ICON FIRMWARE(0x5339b744)
/* Row text setters: a value page row sets the string view at ROW_TEXT_VIEW,
   and a submenu row its value view at ROW_VALUE_VIEW. Each sets a text ID. */
#define FW_ROW_TEXT FIRMWARE(0x5339e7a0)
/* Options pages show checkboxes (runtime/menu_settings.h): the constructor of
   SelectMenuController, the vtable and SetItem of CheckBoxListLineView, the
   ScrollListView init, and the radio dot of a SelectMenuLineView. */
#define FW_SELECT_MENU_NEW FIRMWARE(0x531be784)
#define CHECK_LINE_VTABLE FIRMWARE(0x53c0bb60)
#define FW_CHECK_ITEM FIRMWARE(0x533a8938)
#define FW_LIST_INIT FIRMWARE(0x53394610)
#define FW_ROW_DOT FIRMWARE(0x5339e738)
#define FW_ROW_VALUE FIRMWARE(0x533a6ad0)
/* The MENU tab descriptors and the row setters (gr3.h: MENU_TAB_*). */
#define FW_MENU_TABS FIRMWARE(0x55001eb8)
/* The TopMenu methods of the GRKit tab (runtime/menu_tab.h): change to a tab
   (top, tab), draw the title and the tab icons (top), fill the list of the
   tab (top), set the focus level (top, level), store the position of the
   tab (top), and restore the positions as MENU starts (top, controller). */
#define FW_MENU_TAB_SET FIRMWARE(0x53199c48)
#define FW_MENU_TAB_HEADER FIRMWARE(0x531999b4)
#define FW_MENU_TAB_FILL FIRMWARE(0x53199ba4)
#define FW_MENU_TAB_LEVEL FIRMWARE(0x53199b04)
#define FW_MENU_TAB_STORE FIRMWARE(0x53199474)
#define FW_MENU_TAB_ENTER FIRMWARE(0x53199334)
#define FW_MENU_ROW_LABEL FIRMWARE(0x5339dc70)
#define FW_MENU_ROW_VALUE FIRMWARE(0x5339de6c)
#define FW_ADJ_REFRESH FIRMWARE(0x531a4114)
#define FW_ADJ_SELECT_SLOT FIRMWARE(0x531a4864)
/* The OK method of ADJ: it posts the request of the App task that
   takes the camera to the shooting screen, and uses no argument. */
#define FW_ADJ_OK FIRMWARE(0x531a1998)
#define FW_CHANGE_CONTROLLER FIRMWARE(0x5316c9d8)
/* The setter of an ASCII string view (gr3.h: INFO_LINES). */
#define FW_STRING_VIEW_SET_ASCII FIRMWARE(0x53390ef8)
/* The controller factory singleton, which holds one instance of each controller. */
#define FW_CONTROLLER_FACTORY FIRMWARE(0x5316f350)
/* The current UI settings object is at this slot, +4 in the object
   0x55063f30, which firmware code loads. Its UI language byte
   (gr3.h: LANGUAGE_SETTING) has the reader 0x532465dc. */
#define UI_SETTINGS_SLOT (FIRMWARE(0x55063f30) + 4)
/* The icon setup of a manual focus scale (scale), which its update calls
   when the scale turns between normal and macro. */
#define FW_FOCUS_SCALE_ICONS FIRMWARE(0x53393190)
/* The ADJ refresh fills the Fn hint only on a native slot that offers Fn. For
   the Image Control slot, it uses the Fn label, layout 10, and the settings
   icon. A new ADJ starts with an empty hint. */
#define FW_GUIDE_SET_CONTENT FIRMWARE(0x5339b7d4)

/* Playback metadata singleton (gr3.h: METADATA_*) and the native icon table. */
#define FW_PLAYBACK_METADATA FIRMWARE(0x5320b97c)
/* The power report of the sub-CPU (runtime/battery_percent.h): the guard and
   the holder of its service. */
#define FW_POWER_GUARD FIRMWARE(0x55349090)
#define FW_POWER_HOLDER FIRMWARE(0x55348f6c)
#define FW_ICON_TABLE FIRMWARE(0x550020fc)
/* RawDevelopmentModel: the guard of its static instance, and the instance.
   The family header gives its state (DEVELOP_STATE). */
#define FW_DEVELOP_GUARD FIRMWARE(0x550662d0)
#define FW_DEVELOP_MODEL FIRMWARE(0x550666e0)
/* The model passes all of its settings on to the processing (model), as at
   the start of a development (runtime/develop_recipe.h). */
#define FW_DEVELOP_PUSH FIRMWARE(0x5328a030)
/* The update of the development model after a store of Toning. */
#define FW_DEVELOP_TONING_UPDATE FIRMWARE(0x532878d4)
/* The update of the development model after the store of a filter value,
   which the model setter of the filter ends with. */
#define FW_DEVELOP_FILTER_UPDATE FIRMWARE(0x53288038)
/* RAW development, the Image Control list (runtime/menu.c): the label and
   the icon of an Image Control (model, category, value). */
#define FW_DEVELOP_TONE_TEXT FIRMWARE(0x532891f4)
#define FW_DEVELOP_TONE_ICON FIRMWARE(0x532891a8)
/* RAW development, the aspect list (runtime/menu.c): the row value of the
   model (model, row), the capture aspect of a development aspect (model,
   value), and the label and the icon of a development aspect (model,
   value). */
#define FW_DEVELOP_ASPECT_VALUE FIRMWARE(0x532833e4)
#define FW_DEVELOP_ASPECT_CAPTURE FIRMWARE(0x53289e8c)
#define FW_DEVELOP_ASPECT_TEXT FIRMWARE(0x53289f38)
#define FW_DEVELOP_ASPECT_ICON FIRMWARE(0x53289efc)
/* The child view of a list row. */
#define FW_ROW_CHILD FIRMWARE(0x533a1d34)
/* The children of the row views of RawDevelopmentParameterSetController:
   their maker (row, count, layout), the layout, and the setups of the icon
   and of the text that the list init does. */
#define FW_ROW_CHILDREN FIRMWARE(0x533a20dc)
#define DEVELOP_ROW_LAYOUT FIRMWARE(0x53b33640)
#define FW_ICON_VIEW_STYLE FIRMWARE(0x5339aa30)
#define FW_ICON_VIEW_STYLE_Y FIRMWARE(0x5339aa44)
#define FW_STRING_VIEW_STYLE FIRMWARE(0x53390ff8)
/* Maker-note IFD entry setter: (entry, 0, value) stores a u16 value. */
#define FW_IFD_SET_SHORT FIRMWARE(0x535d02c8)
/* The TIFF writer: append an entry to an IFD, and copy the data of an
   entry (runtime/picture.c: picture_dng_xmp_add). */
#define FW_IFD_APPEND FIRMWARE(0x535cfaa0)
#define FW_IFD_ENTRY_DATA FIRMWARE(0x535d034c)
/* The getter of the entry factory of the Exif IFD (ExifEntryCreator)
   (runtime/picture.c: picture_exif_offset). */
#define FW_EXIF_CREATOR FIRMWARE(0x535ce9d8)
/* The contents that playback opens (runtime/picture.c:
   picture_develop_record), and the file calls of the RTOS: open, read,
   close, and seek (file, 0, the 64-bit offset, the origin, the place for
   the new position). */
#define FW_CONTENTS FIRMWARE(0x550870a8)
#define FW_FILE_OPEN FIRMWARE(0x53841464)
#define FW_FILE_READ FIRMWARE(0x53841580)
#define FW_FILE_CLOSE FIRMWARE(0x53841518)
#define FW_FILE_SEEK FIRMWARE(0x53841c7c)
/* The stat of the RTOS: (path, three words) gives 0 and the length of the
   file in word 2, or not 0 without the file. */
#define FW_FILE_STAT FIRMWARE(0x5383d79c)
/* DNG LONG tag element writer and native sensor rectangle helper. */
#define FW_IFD_SET_LONG FIRMWARE(0x535d02e0)
#define FW_DNG_NATIVE_RECT FIRMWARE(0x5365f0ec)

/* Picture processing. */
#define FW_YCBCR_CALC FIRMWARE(0x536e4720)
/* The granulation after its amplitude choice (grain_amplitude). */
#define FW_GRAIN_AMPLITUDE_DONE FIRMWARE(0x5367ae40)
/* Grain size (gr3.h: GRAIN_SV). The EXIF ISO reads the Sv at 0x535f5e80, and
   the granulation 0x5367ad3c calls the noise fill FW_GRAIN_NOISE (buffer,
   pitch x height), which writes a random byte for each sample. FW_RELEASE
   frees a block of FW_ALLOCATE. */
#define FW_GRAIN_NOISE FIRMWARE(0x5368a92c)
#define FW_RELEASE FIRMWARE(0x536af2e4)
#define FW_CACHE_FLUSH FIRMWARE(0x5383c8a8)
/* The IIP rectangle fill of the canvas (runtime/targets/gr3.h). */
#define FW_CANVAS_FILL FIRMWARE(0x534c8d64)
#define FW_CLOCK FIRMWARE(0x536bd838)
#define FW_LOCAL_TIME FIRMWARE(0x536b6510)

/* The UI service (runtime/ui.h): the view factory, the App task timers,
   the message box, its progress bar, and the texts of its buttons. */
#define FW_VIEW_FACTORY FIRMWARE(0x533ad7f0)
#define FW_TIMER_SERVICE FIRMWARE(0x5320b01c)
#define FW_TIMER_START FIRMWARE(0x5322b468)
#define FW_TIMER_CANCEL FIRMWARE(0x5322b1ec)
/* The mode dial (runtime/targets/gr3.h): the switch model of the App, and
   the settings object whose slot +4 is UI_SETTINGS_SLOT. */
#define DIAL_SWITCHES FIRMWARE(0x55064648)
#define DIAL_SETTINGS FIRMWARE(0x55063f30)
/* The Set command of the RTOS shell command UserData (runtime/recipes.h):
   set(argc, argv) with argv = {"UserData", "Set", name, value}. It finds the
   setter of a native setting by its name and the stored value by its label. */
#define FW_USERDATA_SET FIRMWARE(0x5334688c)
/* The setter of the exposure compensation of the EV buttons, which takes
   the stops in s0, keeps them within the limits of the camera, and sets
   them with the setter of the UserData setting CommonXv
   (runtime/menu.S: native_exposure_sixths). */
#define FW_EXPOSURE_SET FIRMWARE(0x53223e0c)
/* The user mode boxes (gr3.h: the native slots): the save of the current
   settings in a box, save(settings object, box). */
#define FW_BOX_SAVE FIRMWARE(0x5324b760)
/* The setters of the box of user modes U1, U2, and U3, set(settings object,
   box). */
#define FW_BOX_ASSIGN1 FIRMWARE(0x53242eb8)
#define FW_BOX_ASSIGN2 FIRMWARE(0x53242f0c)
#define FW_BOX_ASSIGN3 FIRMWARE(0x53242f60)
/* The setters of the name and of the registered flag of box 1, which
   write them at DIAL_BOX_NAME and DIAL_BOX_REGIST of each record (gr3.h:
   dial_names_write). */
#define FW_BOX_NAME1_SET FIRMWARE(0x5326c7e8)
#define FW_BOX_REGIST1_SET FIRMWARE(0x53242fb4)
#define FW_MESSAGE_BACKGROUND FIRMWARE(0x5339c71c)
#define FW_MESSAGE_SET FIRMWARE(0x5339c844)
#define FW_MESSAGE_BUTTONS FIRMWARE(0x5339ca54)
#define FW_MESSAGE_ENABLE_BUTTONS FIRMWARE(0x5339cbd8)
#define FW_MESSAGE_CURSOR FIRMWARE(0x5339cad0)
#define FW_MESSAGE_GET_CURSOR FIRMWARE(0x5339d190)
#define FW_PROGRESS_PERCENT FIRMWARE(0x5339a2d8)
#define UI_EXECUTE_TEXT 0x2a9
#define UI_CANCEL_TEXT 0x2aa
/* The slider of ui_slider: the setters of a slider configuration (init,
   range, and one flag) and its apply to a SliderView (gr3.h: UI_SLIDER_ICONS). */
#define FW_SLIDER_INIT FIRMWARE(0x5339f194)
#define FW_SLIDER_RANGE FIRMWARE(0x5339f1f0)
#define FW_SLIDER_FLAG FIRMWARE(0x5339f210)
#define FW_SLIDER_APPLY FIRMWARE(0x5339f328)

/* The resize of a picture for a phone (runtime/picture.S:
   picture_transfer_size): the setter of the size of the copy (the size
   object, width, height), and where the size check goes on without a size
   (the camera sends the whole file) or with one. */
#define FW_TRANSFER_SET FIRMWARE(0x536b5d20)
#define FW_TRANSFER_MISS FIRMWARE(0x5359d290)
#define FW_TRANSFER_DONE FIRMWARE(0x5359d54c)

/* The AF (runtime/focus.h): the millisecond count of the kernel (u64), the
   lock byte of the last AF, which FocusModel::OnInfoUpdate writes before
   the AF state, the focus mode getter of the settings object (FW_SETTINGS),
   and the AF tables of Low-Light AF: the margin bases, the
   rise counts, and the rise floors. */
#define FOCUS_TICKS FIRMWARE(0x557f25b8)
#define FOCUS_HIT FIRMWARE(0x55068253)
#define FW_FOCUS_MODE FIRMWARE(0x5326c5f8)
#define FOCUS_BASE_TABLE FIRMWARE(0x53c16bb0)
#define FOCUS_FALLS_TABLE FIRMWARE(0x53c16cc0)
#define FOCUS_FLOOR_TABLE FIRMWARE(0x53c16d14)

/* The keys of Snap Dial (runtime/snap_dial.h): the getter of the exposure
   program of the object at word 0 of FW_CAPTURE_PROPERTIES, and the getter of
   the settings object (FW_SETTINGS) that gives 0 only while the Snap distance
   priority program sets the focus. */
#define FW_SHOT_PROGRAM FIRMWARE(0x5354999c)
#define FW_SNAP_PRIORITY FIRMWARE(0x5326c544)
/* Whether Full Press Snap works now, of the shooting model
   (FW_SHOOTING_MODEL). */
#define FW_FULL_PRESS_SNAP FIRMWARE(0x5323a478)
/* The FocusModel, and its apply of the focus mode (gr3.h: KEY_FOCUS_APPLY). */
#define FW_FOCUS_MODEL FIRMWARE(0x5320b73c)
#define FW_FOCUS_APPLY FIRMWARE(0x532af660)
/* The object of the native Snap adjustment, and the getter of its state
   (gr3.h: KEY_SNAP_ADJUST). */
#define FW_SNAP_ADJUST_MODEL FIRMWARE(0x5320b61c)
#define FW_SNAP_ADJUST FIRMWARE(0x532a43e0)
/* The command of a key that does nothing. */
#define KEY_COMMAND_NONE 0x1a4U

#endif
