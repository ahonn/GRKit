#ifndef GRKIT_SERVICES_H
#define GRKIT_SERVICES_H
#include "profile.h"
/* The services of the core for modules (runtime/sdk/grkit.h): events, the
   timer, and the UI. Their state is a block of the module array, which
   INSTALL writes, and GRKIT_HOST_SERVICES holds its address. The includer
   defines u8, u16, u32, and the header fields.

   The block: the number of subscribers, then for each its handler and its
   events; the ready flag, the event depth, and the App call depth; a slot
   for each timer; then the UI state.

   The timer and UI services are valid only in the App task. The core calls
   module code in the App task only through services_call1, 2, or 3: an
   event handler, a timer callback, or a UI callback. The App call depth is
   above 0 only in such a call, so the services refuse a call from module
   code in another task, such as a layer or a plane filter. */
#define SERVICES_SUBSCRIBER_COUNT 0U
#define SERVICES_SUBSCRIBERS 4U
#define SERVICES_SUBSCRIBERS_MAX GRKIT_MODULES_MAX
#define SERVICES_READY (SERVICES_SUBSCRIBERS + 8U * SERVICES_SUBSCRIBERS_MAX)
#define SERVICES_DEPTH (SERVICES_READY + 4U)
#define SERVICES_APP (SERVICES_DEPTH + 4U)
/* A timer slot: the id of the firmware timer (0 when free), the callback,
   and its argument. */
#define SERVICES_TIMERS (SERVICES_APP + 4U)
#define SERVICES_TIMER_SLOTS 8U
#define SERVICES_TIMER_SIZE 12U
#define SERVICES_UI (SERVICES_TIMERS + SERVICES_TIMER_SLOTS * SERVICES_TIMER_SIZE)
/* The UI: its mode, the message box and the progress bar, their parent, the
   firmware timer of the box, the callback and its argument, the texts, the
   text descriptor of the box (two words); then the native screen that waits
   to open and its firmware timer, and the callback for the return from a
   native screen and its argument. */
#define UI_MODE 0U
#define UI_VIEW 4U
#define UI_BAR 8U
#define UI_PARENT 12U
#define UI_TIMER 16U
#define UI_DONE 20U
#define UI_ARG 24U
#define UI_TEXT 28U
#define UI_DESCRIPTOR 32U
#define UI_NATIVE 40U
#define UI_NATIVE_TIMER 44U
#define UI_BACK 48U
#define UI_BACK_ARG 52U
/* A slider box (ui_slider): its range, its value and the value when it
   opened, and the callback for each change. The slider view is UI_BAR. */
#define UI_MIN 56U
#define UI_MAX 60U
#define UI_VALUE 64U
#define UI_START 68U
#define UI_CHANGED 72U
/* A choice box (ui_choice): the text descriptors of its two buttons. */
#define UI_CHOICE_TEXTS 76U
/* The keyboard of the camera (ui_keyboard_open): its state, whether OK gave
   a text, the callback for the change from a keyboard that a page of MENU
   opened (ui_keyboard_prepare) and its argument, the most characters of
   this use (UI_KEYBOARD_SHORT, or up to UI_KEYBOARD_CHARS), and the text,
   NUL-terminated ASCII of at most UI_KEYBOARD_CHARS. */
#define UI_KEYBOARD 92U
#define UI_KEYBOARD_RESULT 96U
#define UI_KEYBOARD_DONE 100U
#define UI_KEYBOARD_ARG 104U
#define UI_KEYBOARD_LIMIT 108U
#define UI_KEYBOARD_TEXT 112U
#define UI_KEYBOARD_CHARS 32U
#define UI_KEYBOARD_SHORT 16U
#define UI_SIZE (UI_KEYBOARD_TEXT + ((UI_KEYBOARD_CHARS + 4U) & ~3U))
/* The GRKit tab of the native MENU (runtime/menu_section.h): whether its rows
   are made, the number of rows, the controller of the last controller change,
   the listed module of the open module page and its page slot, whether ADJ
   has refreshed after INSTALL, the text descriptor of the section title,
   and whether an options value page stays open; for each row its module,
   its label and value views, their text descriptors, and what it
   opens; then the tab (MENU_ROWS_TAB). */
#define SERVICES_MENU (SERVICES_UI + UI_SIZE)
#define MENU_ROWS_DONE 0U
#define MENU_ROWS_COUNT 4U
/* The state of the open own value page, which its setting keeps
   (Setting::select), such as the recipe whose actions the Recipes page
   shows (runtime/menu_recipes.h). Each start of the settings page clears
   it. */
#define MENU_ROWS_PAGE_STATE 8U
#define MENU_ROWS_CURRENT 12U
#define MENU_ROWS_LISTED 16U
#define MENU_ROWS_PAGE 20U
#define MENU_ROWS_ADJ 24U
#define MENU_ROWS_TITLE_AT 28U
/* Set by OK on an option: the value page stays open (runtime/menu_settings.h); the
   row of that option, where the page puts its cursor; then for each value of
   a long value page, an options page or Film Stock, which draws each row at
   once: its row and text view, the text descriptor and the text of the view
   (MENU_VALUE_UNITS units). */
#define MENU_ROWS_STAY 36U
#define MENU_ROWS_STAY_ROW 40U
#define MENU_ROWS_VALUES 44U
#define MENU_VALUES_MAX 64U
/* Room for "U1: " and a name of a user mode of the mode dial, which the
   camera keyboard gives up to 32 characters (runtime/menu_dial.h). */
#define MENU_VALUE_UNITS 40U
#define MENU_VALUE_ROW 0U
#define MENU_VALUE_VIEW 4U
#define MENU_VALUE_TEXT_AT 8U
#define MENU_VALUE_TEXT 16U
#define MENU_VALUE_SIZE (MENU_VALUE_TEXT + 2U * MENU_VALUE_UNITS)
/* A row for the GRKit switch, GRKit Settings, each listed module, the module
   files that did not load, and About GRKit (runtime/menu_section.h). */
#define MENU_ROWS_SLOTS (GRKIT_MODULES_MAX + 4U)
#define MENU_ROW_MODULE 0U
#define MENU_ROW_LABEL 4U
#define MENU_ROW_VALUE 8U
#define MENU_ROW_LABEL_TEXT_AT 12U
#define MENU_ROW_VALUE_TEXT_AT 20U
#define MENU_ROW_KIND 28U
#define MENU_ROW_SIZE 32U
/* Whether the camera information page shows About GRKit, the text
   descriptors of its title and labels, and its ASCII lines. */
#define MENU_ROWS_ABOUT (MENU_ROWS_VALUES + MENU_VALUES_MAX * MENU_VALUE_SIZE)
/* MENU_ROWS_ABOUT: the page shows About GRKit or the View of a recipe. */
#define MENU_ABOUT_GRKIT 1U
#define MENU_ABOUT_RECIPE 2U
#define MENU_ROWS_ABOUT_TEXTS (MENU_ROWS_ABOUT + 4U)
#define MENU_ROWS_ABOUT_LINES (MENU_ROWS_ABOUT_TEXTS + 3U * 8U)
#define MENU_ABOUT_LINE 40U
/* The text descriptors of the title and of the OK and MENU guides of an
   options value page, then the text of its title. */
#define MENU_ROWS_PAGE_TEXTS (MENU_ROWS_ABOUT_LINES + 2U * MENU_ABOUT_LINE)
#define MENU_PAGE_TITLE_UNITS 48U
#define MENU_ROWS_PAGE_TITLE (MENU_ROWS_PAGE_TEXTS + 3U * 8U)
#define MENU_ROWS_FIRST (MENU_ROWS_PAGE_TITLE + 2U * MENU_PAGE_TITLE_UNITS)
/* The rows of GRKit Settings as its page opened (runtime/menu_settings.h:
   core_refresh): the kind of row i in bits 3i to 3i + 2, and the number of
   rows in bits 24 to 31. */
#define MENU_ROWS_CORE_KINDS (MENU_ROWS_FIRST + MENU_ROWS_SLOTS * MENU_ROW_SIZE)
/* The row + 1 of a page that a child returns to, where the cursor goes
   (runtime/menu_settings.h: menu_settings_transition), or 0. */
#define MENU_ROWS_BACK_ROW (MENU_ROWS_CORE_KINDS + 4U)
/* The entries of the ADJ toolbar before GRKit (runtime/menu.c): the entry
   that shows, k + 1 for entry k, or 0 for the GRKit entry; the module of
   the GRKit root to open at, as an entry opened from the root; and the view
   of each entry, or 0 before it is made. */
#define MENU_ROWS_PIN (MENU_ROWS_BACK_ROW + 4U)
#define MENU_ROWS_PIN_MODULE (MENU_ROWS_PIN + 4U)
#define MENU_ROWS_PIN_WIDGETS (MENU_ROWS_PIN_MODULE + 4U)
/* 1 while the title and the detail lines of ADJ sit lower, below the cells
   of the entries of modules (runtime/menu.c: title_fit), else 0. */
#define MENU_ROWS_TITLE_LOW (MENU_ROWS_PIN_WIDGETS + 4U * (GRKIT_CORE_ADJ_VALUES - 2U))
/* CORE.ADJ has 2 values besides one for each entry (runtime/manage.h:
   MANAGE_PINS). */
/* The listed module + 1 that a choice of ADJ Order moved, whose row takes
   the cursor when the page shows again (runtime/menu_settings.h), or 0. Or
   MENU_MOVED_SETTING + n for setting n of the page of a listed module, whose
   row takes the cursor after an action that changed the rows of the page,
   as Save Settings of the Recipes page adds the Order row. */
#define MENU_ROWS_MOVED (MENU_ROWS_TITLE_LOW + 4U)
#define MENU_MOVED_SETTING 0x100U
/* The tab that shares the place of Setup in the TopMenu object and is not in
   it now (runtime/menu_tab.h): GRKit, or Setup while GRKit shows. Its tab
   block, up to MENU_ROWS_TAB_SIZE bytes, then its position record. After
   them, the tab icon view of GRKit and the TopMenu that has it, and 1 while
   MENU is closed or shows a page that the GRKit tab opened. */
#define MENU_ROWS_TAB (MENU_ROWS_MOVED + 4U)
#define MENU_ROWS_TAB_SIZE 0x38cU
#define MENU_ROWS_TAB_RECORD (MENU_ROWS_TAB + MENU_ROWS_TAB_SIZE)
#define MENU_ROWS_TAB_ICON (MENU_ROWS_TAB_RECORD + 12U)
#define MENU_ROWS_TAB_TOP (MENU_ROWS_TAB_ICON + 4U)
#define MENU_ROWS_TAB_RESUME (MENU_ROWS_TAB_TOP + 4U)
/* The MENU controller that the pages of the GRKit rows return to
   (runtime/menu_settings.h: menu_return), or 0 before the first change from
   one. */
#define MENU_ROWS_RETURN (MENU_ROWS_TAB_RESUME + 4U)
/* The code of the modules that a soft Off stopped at this start
   (runtime/manage.h): their count, then the start and the end of the code of
   each. The core calls no module code in these ranges. */
/* The controller of the GRKit menu of ADJ that closes for a change of the
   Wi-Fi service (runtime/control.h: control_blocked), or 0. */
#define MENU_ROWS_CLOSING (MENU_ROWS_RETURN + 4U)
#define SERVICES_SUSPENDED (SERVICES_MENU + MENU_ROWS_CLOSING + 4U)
#define SERVICES_SUSPENDED_MAX GRKIT_MODULES_MAX
/* The own SelectMenuControllers of the long value pages
   (runtime/menu_settings.h): the checkbox page of options pages, or 0 before
   the first one; the controller ID of the open long value page, or 0; while a
   controller is built, 1 + its page (CHECK_PAGE_CHECKBOX or CHECK_PAGE_RADIO),
   else 0; the radio page of the other long value pages, or 0; the setting
   that the open long value page shows; the row view type of a radio row and
   the row height of the native constructor; then for each page its list and
   its row count. */
#define SERVICES_CHECK (SERVICES_SUSPENDED + 4U + 8U * SERVICES_SUSPENDED_MAX)
#define CHECK_PAGE 0U
#define CHECK_ID 4U
#define CHECK_BUILD 8U
#define CHECK_RADIO 12U
#define CHECK_SETTING 16U
#define CHECK_RADIO_TYPE 20U
#define CHECK_HEIGHT 24U
#define CHECK_LISTS 28U
#define CHECK_PAGE_CHECKBOX 0U
#define CHECK_PAGE_RADIO 1U
/* For each own page, the native vtable and a copy whose event method is
   menu_select_event (runtime/menu_settings.h): the word before the vtable,
   then SELECT_VTABLE_SLOTS methods. */
#define CHECK_VTABLES (CHECK_LISTS + 2U * 8U)
/* Room for the methods of each family (SELECT_VTABLE_SLOTS of the target). */
#define CHECK_VTABLE_SLOTS 16U
#define CHECK_VTABLE_SIZE (4U * (2U + CHECK_VTABLE_SLOTS))
/* Whether the page takes the events that follow a taken OK or MENU, or
   EAT_HALF_PRESS after a half-press (runtime/menu_settings.h:
   menu_select_event). */
#define CHECK_EAT (CHECK_VTABLES + 2U * CHECK_VTABLE_SIZE)
/* The texts of the page of CORE.RECIPE (runtime/recipe_page.h), which the
   native list reads after the page gives them: the label of Undo and of
   each recipe, the summary of the root row, and the text of a box with a
   pointer to it for each language (GrkitText). Each text has RECIPE_UNITS
   units. */
/* The own page that started and has not stopped, or 0, and the controller
   ID that it started for (runtime/menu_settings.h: menu_select_start). */
#define CHECK_SHOWN (CHECK_EAT + 4U)
#define CHECK_SHOWN_ID (CHECK_EAT + 8U)
/* The title string view of the shared native SelectMenuController, which a
   native value page of a settings page showed, or 0 before the first one
   (runtime/menu_settings.h: settings_text). */
#define CHECK_TITLE (CHECK_EAT + 12U)
#define SERVICES_RECIPES (SERVICES_CHECK + CHECK_TITLE + 4U)
#define RECIPE_UNITS 96U
#define RECIPE_TEXT_SIZE (2U * RECIPE_UNITS)
#define RECIPE_ROWS_MAX (GRKIT_RECIPE_ON_MAX + 2U)
#define RECIPE_SUMMARY_AT (RECIPE_ROWS_MAX * RECIPE_TEXT_SIZE)
#define RECIPE_BOX_AT (RECIPE_SUMMARY_AT + RECIPE_TEXT_SIZE)
#define RECIPE_BOX_TABLE_AT (RECIPE_BOX_AT + RECIPE_TEXT_SIZE)
/* The value of About GRKit and the title of its page while an update over
   Wi-Fi waits: Update and its version (runtime/menu_settings.h). */
#define RECIPE_UPDATE_AT (RECIPE_BOX_TABLE_AT + 4U * GRKIT_TEXT_LANGUAGES)
#define RECIPE_SERVICES_SIZE (RECIPE_UPDATE_AT + RECIPE_TEXT_SIZE)
/* The entry of the menu component for the shooting screen (runtime/menu.c:
   menu_viewfinder), which INSTALL writes: the framing component calls it
   in the App task with an event, as the components link apart: the first
   shooting screen after INSTALL (services_ready). */
#define SERVICES_CORE_VIEWFINDER (SERVICES_RECIPES + RECIPE_SERVICES_SIZE)
#define VIEWFINDER_READY 0U
/* The mode dial (runtime/mode_dial.h): the firmware timer of the dial (0
   when none runs), the number of tries while the firmware loads the native
   settings, the position that the core acted on last + 1 (0 before the
   first), and the user mode with a snapshot that applies (0 at the shared
   settings). Then whether the check of the native slots waits for the dial
   (dial_slots_check), whether GRKit is off at this position by the dial
   (a flag of this session, which runtime/manage.h reads), and the value
   page of the Mode Dial page that opened the confirm of a save
   (runtime/menu_dial.h). Then the name of a slot (DIAL_NAME_BYTES of ASCII), and the text of the automatic name of
   a snapshot (DIAL_TEXT_UNITS units).
   Then the copy of the shared settings while a snapshot applies: the value
   of each capability; the number of module settings and the value of each;
   and the number of effects, the Fn adjustments of each (base-9 digits, as
   a recipe holds them), and its Toning byte. */
#define SERVICES_DIAL (SERVICES_CORE_VIEWFINDER + 4U)
#define DIAL_TIMER 0U
#define DIAL_TRY 4U
#define DIAL_AT 8U
#define DIAL_ACTIVE 12U
#define DIAL_SYNC 16U
#define DIAL_SUSPENDED 20U
#define DIAL_PAGE 24U
#define DIAL_NAME 28U
#define DIAL_NAME_BYTES 36U
#define DIAL_TEXT (DIAL_NAME + DIAL_NAME_BYTES)
#define DIAL_TEXT_UNITS 96U
#define DIAL_BASE_CORE (DIAL_TEXT + 2U * DIAL_TEXT_UNITS)
#define DIAL_BASE_COUNT (DIAL_BASE_CORE + 4U * GRKIT_CORE_SETTING_COUNT)
#define DIAL_BASE_SETTINGS (DIAL_BASE_COUNT + 4U)
#define DIAL_BASE_RECORDS (DIAL_BASE_SETTINGS + 4U * GRKIT_MODULE_SETTINGS_MAX)
#define DIAL_BASE_FN (DIAL_BASE_RECORDS + 4U)
#define DIAL_BASE_TONING (DIAL_BASE_FN + 4U * GRKIT_TEXT_RECORDS)
/* Then the Image Control and the white balance that a user mode gave
   movies (dial_movie): DIAL_MOVIE_KEPT or DIAL_MOVIE_STALE while movies
   follow a user mode, the words that they follow, and the value before of
   each byte of their fields (runtime/recipe_undo.h: native_movie_follow), a
   count word and UNDO_KEPT_MAX words. */
#define DIAL_MOVIE (DIAL_BASE_TONING + ((GRKIT_TEXT_RECORDS + 3U) & ~3U))
#define DIAL_MOVIE_WORDS (DIAL_MOVIE + 4U)
#define DIAL_MOVIE_KEPT (DIAL_MOVIE_WORDS + 4U * GRKIT_RECIPE_WORDS)
/* The user mode of the position that the core acted on last, or 0 at another
   position: the undo steps of the recipes belong to it (dial_land). */
#define DIAL_USER (DIAL_MOVIE_KEPT + 4U + 4U * UNDO_KEPT_MAX)
#define DIAL_SIZE (DIAL_USER + 4U)
/* Distance Unit (runtime/distance.h): the text descriptors of the Snap focus
   distances in feet; the string views that showed a Snap focus distance and
   the manual focus scales, each with the unit it shows in bit 0; and the
   next slot of each list. */
#define SERVICES_DISTANCE (SERVICES_DIAL + DIAL_SIZE)
#define DISTANCE_TEXTS 0U
#define DISTANCE_VIEWS 64U
#define DISTANCE_VIEW_SLOTS 16U
#define DISTANCE_VIEW_NEXT (DISTANCE_VIEWS + 4U * DISTANCE_VIEW_SLOTS)
#define DISTANCE_SCALES (DISTANCE_VIEW_NEXT + 4U)
#define DISTANCE_SCALE_SLOTS 4U
#define DISTANCE_SCALE_NEXT (DISTANCE_SCALES + 4U * DISTANCE_SCALE_SLOTS)
#define DISTANCE_SIZE (DISTANCE_SCALE_NEXT + 4U)
/* The settings of a recipe as items (runtime/recipe_details.h), for the View
   page of MENU and the panel of ADJ: the number of items, then
   DETAIL_ITEMS_MAX items of DETAIL_ITEM_SIZE bytes. An item has its icon
   (DETAIL_ITEM_ICON: 0 for none, a native icon ID below DETAIL_NATIVE_ICONS,
   else a GRKit icon ID), its meta word (DETAIL_ITEM_META: the group, the
   name, and for a module setting its index and value), the short value that
   the panel writes after the icon, and the value that the View page writes
   below the name, each NUL-terminated UTF-16. Then the camera information
   page while it shows the View of a recipe, else 0 (runtime/menu_about.h,
   runtime/viewfinder.h: view_paint), the page of the View that shows, and
   for the information page the native vtable and a copy whose event method
   turns the pages of the View: the word before the vtable, then
   DETAIL_VIEW_VTABLE_SLOTS methods. */
#define SERVICES_DETAILS (SERVICES_DISTANCE + DISTANCE_SIZE)
#define DETAIL_ITEMS_MAX 32U
#define DETAIL_SHORT_UNITS 12U
#define DETAIL_VALUE_UNITS 28U
#define DETAIL_ITEM_ICON 0U
#define DETAIL_ITEM_META 4U
#define DETAIL_ITEM_SHORT 8U
#define DETAIL_ITEM_VALUE (DETAIL_ITEM_SHORT + 2U * DETAIL_SHORT_UNITS)
#define DETAIL_ITEM_SIZE (DETAIL_ITEM_VALUE + 2U * DETAIL_VALUE_UNITS)
#define DETAIL_COUNT 0U
#define DETAIL_ITEMS 4U
#define DETAIL_VIEW_CONTROLLER (DETAIL_ITEMS + DETAIL_ITEMS_MAX * DETAIL_ITEM_SIZE)
#define DETAIL_VIEW_PAGE (DETAIL_VIEW_CONTROLLER + 4U)
#define DETAIL_VIEW_VTABLE (DETAIL_VIEW_PAGE + 4U)
#define DETAIL_VIEW_VTABLE_SLOTS 16U
#define DETAILS_SIZE (DETAIL_VIEW_VTABLE + 4U * (2U + DETAIL_VIEW_VTABLE_SLOTS))
/* A page of the View shows DETAIL_PAGE_ITEMS items: two columns of 7. */
#define DETAIL_PAGE_ITEMS 14U
/* Item i of the details block `base`, a word pointer. */
#define DETAIL_ITEM_AT(base, i) ((base) + (DETAIL_ITEMS + (i) * DETAIL_ITEM_SIZE) / 4U)
/* The native icon IDs are below this; GRKit icon IDs start at
   GRKIT_ICON_FIRST. */
#define DETAIL_NATIVE_ICONS 0x1000U
/* The meta word: the group in bits 0 to 7, the name
   (runtime/recipe_detail_names.h) in bits 8 to 15, and for a setting of a
   module its index in the recipe settings + 1 (DETAIL_GRAIN for Grain) in
   bits 16 to 23 and its value in bits 24 to 31. */
#define DETAIL_GROUP(meta) ((meta) & 0xffU)
#define DETAIL_NAME(meta) ((meta) >> 8 & 0xffU)
#define DETAIL_SETTING(meta) ((meta) >> 16 & 0xffU)
#define DETAIL_SETTING_VALUE(meta) ((meta) >> 24)
#define DETAIL_GRAIN 0xffU
#define DETAIL_GROUP_LOOK 0U
#define DETAIL_GROUP_LEVELS 1U
#define DETAIL_GROUP_MODULES 2U
#define DETAIL_GROUP_WHITE_BALANCE 3U
#define DETAIL_GROUP_CORRECTIONS 4U
#define DETAIL_GROUP_EXPOSURE 5U
/* The tiles of recipes in ADJ (runtime/recipe_card.h): the abbreviation that
   each of the RECIPE_CARD_SLOTS composed tiles shows, four ASCII bytes, 0
   while the slot is free, then the slot that the next new tile takes. */
#define SERVICES_CARDS (SERVICES_DETAILS + DETAILS_SIZE)
#define RECIPE_CARD_SLOTS GRKIT_ICON_SLOTS_RECIPE_CARDS
#define CARD_KEYS 0U
#define CARD_NEXT (4U * RECIPE_CARD_SLOTS)
#define CARDS_SIZE (CARD_NEXT + 4U)
/* GRKIT_HOST_FRAME_PREVIEW: the highlighted ratio + 1 in the low byte
   (runtime/modules.h: frame_preview_set), and 1 + the slot of the recipe
   whose panel ADJ shows in the next byte, else 0. A change of either draws
   the ADJ canvas again. */
#define FRAME_PREVIEW_RATIO(word) ((word) & 0xffU)
#define FRAME_PREVIEW_PANEL(word) ((word) >> 8 & 0xffU)
#define FRAME_PREVIEW_PANEL_SHIFT 8U
/* The App-task timer, the count of fast polls left (runtime/persist.h:
   PERSIST_ACTIVE_POLLS), and the frozen STATE.TXT export. HOST_PERSIST_WORD
   gives the export's word index in the module array. */
#define SERVICES_PERSIST_TIMER (SERVICES_CARDS + CARDS_SIZE)
#define SERVICES_PERSIST_ACTIVE (SERVICES_PERSIST_TIMER + 4U)
#define SERVICES_PERSIST (SERVICES_PERSIST_ACTIVE + 4U)
/* The mailbox of the Wi-Fi service (runtime/control_mailbox.h), on a
   64-byte boundary, then the copy of a request that only the App task
   reads and writes. The 60 bytes are the most that the boundary skips. */
#define SERVICES_CONTROL (SERVICES_PERSIST + GRKIT_PERSIST_SIZE)
#define SERVICES_CONTROL_ADDRESS(base) (((base) + SERVICES_CONTROL + 63U) & ~63U)
#define SERVICES_CONTROL_CANDIDATE (SERVICES_CONTROL + 60U + GRKIT_CONTROL_SIZE)
/* The ADJ preview of a recipe (runtime/recipe_preview.h): the words of the
   recipe that the live view shows, word 0 being 0 while none shows; then
   the copy of the native settings record from the start of the preview
   (GRKIT_HOST_RECIPE_PREVIEW), PREVIEW_IMAGE_BYTES bytes, which hold each
   native field of runtime/native_look.h of each build. */
#define SERVICES_PREVIEW (SERVICES_CONTROL_CANDIDATE + GRKIT_CONTROL_REQUEST_SIZE)
#define PREVIEW_WORDS 0U
#define PREVIEW_IMAGE (4U * GRKIT_RECIPE_WORDS)
#define PREVIEW_IMAGE_BYTES 0xb40U
#define PREVIEW_SIZE (PREVIEW_IMAGE + PREVIEW_IMAGE_BYTES)
/* The native settings of each undo step of the recipes, in the order of the
   steps (runtime/recipe_undo.h): the words of the recipe that the apply
   wrote, then what it kept of the settings record before it
   (runtime/native_look.h: native_keep), a count word and UNDO_KEPT_MAX
   bytes at most. Then the effect of the recipe as it was before the apply:
   its code with UNDO_LOOK_HELD, or 0 without an effect, its Fn adjustments
   and its kept color, as a recipe holds them. Last, the ID of the recipe
   that was current before the apply (SERVICES_RECIPE_LAST). They are not
   saved, as the undo steps. */
#define SERVICES_UNDO (SERVICES_PREVIEW + PREVIEW_SIZE)
#define UNDO_WORDS 0U
#define UNDO_KEPT (4U * GRKIT_RECIPE_WORDS)
#define UNDO_KEPT_MAX 73U
#define UNDO_LOOK (UNDO_KEPT + 4U + 4U * UNDO_KEPT_MAX)
#define UNDO_LOOK_HELD 0x80000000U
#define UNDO_LAST (UNDO_LOOK + 12U)
#define UNDO_STEP_SIZE (UNDO_LAST + 4U)
/* The ID of the recipe that the person applied, saved, or updated last, or
   0: of recipes with the same look, it is the current one
   (runtime/recipes.h: recipe_matching). It is not saved. */
#define SERVICES_RECIPE_LAST (SERVICES_UNDO + GRKIT_RECIPE_UNDO * UNDO_STEP_SIZE)
/* A RAW development (runtime/develop_settings.h): a mark that is
   DEVELOP_COPY_VALID once a development started; the state of its GRKit
   list (runtime/menu.c: DEVELOP_LIST_*), the controller that the list
   returns to, the highlighted row, whether MENU left the list, the number
   of modules of the list, the modules, a byte each, the recipe that the
   settings of the development match (develop_recipe_find), the white
   balance and the corrections before its first recipe
   (runtime/develop_recipe.h), the text descriptor of
   its title, the row of the module that the list opened, and the string
   view of its title, or 0 before the list drew one, the Framing ratio that
   the photo records, or 0 (runtime/photo_xmp.h: photo_xmp_apply), and for
   the step that the list shows, the settings rows of its page that show
   and its rows whose tile is in a card slot, a bit each
   (runtime/menu.c: develop_go), and the native rows of the Image Control
   list, which its effects follow (runtime/menu.c: develop_row); whether a
   recipe of the development kept the white balance, 1 + the value of the
   first row of the values that no other row shows, or 0
   (runtime/menu.c: develop_own), the result of the recipe of the
   highlighted row (runtime/develop_recipe.h), and whether the next step of
   the list asks for a new preview when it opens (runtime/menu.c:
   develop_preview_later); then the header words of the core settings, the
   value of each module setting, and the buffer of the record of a photo. */
#define SERVICES_DEVELOP (SERVICES_RECIPE_LAST + 4U)
#define DEVELOP_COPY_MARK 0U
#define DEVELOP_COPY_VALID 0x44455631U
#define DEVELOP_COPY_LIST 4U
#define DEVELOP_COPY_TOP 8U
#define DEVELOP_COPY_CURSOR 12U
#define DEVELOP_COPY_CANCEL 16U
#define DEVELOP_COPY_ROWS 20U
#define DEVELOP_COPY_MODULES 24U
#define DEVELOP_COPY_MODULE_BYTES 8U
#define DEVELOP_COPY_RECIPE 32U
#define DEVELOP_COPY_TITLE 36U
#define DEVELOP_COPY_MODULE_ROW 44U
#define DEVELOP_COPY_TITLE_VIEW 48U
#define DEVELOP_COPY_ASPECT 52U
#define DEVELOP_COPY_SHOWN 56U
#define DEVELOP_COPY_TILES 60U
#define DEVELOP_COPY_TYPES 64U
#define DEVELOP_COPY_BALANCE 68U
#define DEVELOP_COPY_BALANCE_BYTES 52U
#define DEVELOP_COPY_BALANCED (DEVELOP_COPY_BALANCE + DEVELOP_COPY_BALANCE_BYTES)
#define DEVELOP_COPY_OWN (DEVELOP_COPY_BALANCED + 4U)
#define DEVELOP_COPY_RESULT (DEVELOP_COPY_OWN + 4U)
#define DEVELOP_COPY_PREVIEW (DEVELOP_COPY_RESULT + 4U)
#define DEVELOP_COPY_HEADER (DEVELOP_COPY_PREVIEW + 4U)
#define DEVELOP_COPY_HEADER_WORDS 5U
#define DEVELOP_COPY_MODULE (DEVELOP_COPY_HEADER + 4U * DEVELOP_COPY_HEADER_WORDS)
/* The buffer of the XMP packet of a photo (runtime/photo_xmp.h): the packet
   that a DNG gets, or the start of the DNG that a development reads. */
#define DEVELOP_COPY_RECORD (DEVELOP_COPY_MODULE + 4U * GRKIT_MODULE_SETTINGS_MAX)
#define DEVELOP_RECORD_SIZE 4096U
/* While the GRKit list of a development shows the values of a setting, the
   same buffer holds the development as it was when they opened
   (runtime/menu.c: develop_values_keep). */
#define DEVELOP_COPY_KEPT DEVELOP_COPY_RECORD
#define DEVELOP_COPY_SIZE (DEVELOP_COPY_RECORD + DEVELOP_RECORD_SIZE)
/* The Camera Raw crop in the XMP packet of the DNG that the camera writes
   while Uncropped RAW is On (runtime/picture.c: picture_dng_xmp_add and
   picture_dng_xmp_set): the entry of the packet, or 0, and the place of the
   crop values in its data. */
#define SERVICES_DNG_CROP (SERVICES_DEVELOP + DEVELOP_COPY_SIZE)
#define DNG_CROP_ENTRY 0U
#define DNG_CROP_AT 4U
/* The ExifVersion entry of the JPEG writer that becomes 0231 when the
   writer sets it, as the JPEG gets the offset tags of UTC Offset
   (runtime/picture.c: picture_exif_offset), or 0. */
#define SERVICES_EXIF_VERSION (SERVICES_DNG_CROP + 8U)
/* Effect Icons in Playback (runtime/playback_info.h): the firmware timer of
   its poll in the App task, 0 when none runs; the playback controller while
   playback shows and the setting is On, else 0, which the live view reads;
   whether the live view painted the icons in the last draw of the canvas of
   playback; the right end of the row of icons of the photo whose items
   follow; the CORE.CROP value of that photo, 0 without a crop; the path of
   that photo, NUL-terminated, or an empty path; then its items, as the
   details block holds them: their number, then PLAYBACK_ITEMS_MAX items. */
#define SERVICES_PLAYBACK (SERVICES_EXIF_VERSION + 4U)
#define PLAYBACK_TIMER 0U
#define PLAYBACK_CONTROLLER 4U
#define PLAYBACK_PAINTED 8U
#define PLAYBACK_ROW_RIGHT 12U
#define PLAYBACK_CROP 16U
#define PLAYBACK_PATH 20U
#define PLAYBACK_PATH_BYTES 64U
#define PLAYBACK_DETAILS (PLAYBACK_PATH + PLAYBACK_PATH_BYTES)
#define PLAYBACK_ITEMS_MAX 8U
#define PLAYBACK_SIZE (PLAYBACK_DETAILS + DETAIL_ITEMS + PLAYBACK_ITEMS_MAX * DETAIL_ITEM_SIZE)
/* Custom Picture of Shutdown Screen (runtime/goodbye.h): whether the card
   has a usable picture, GOODBYE_UNCHECKED until a check, then the state of
   the check of the file. */
#define SERVICES_GOODBYE (SERVICES_PLAYBACK + PLAYBACK_SIZE)
#define GOODBYE_SCRATCH_BYTES 2560U
/* The App-task timer of a crop change that waits for a shot
   (runtime/modules.h: crop_follow). */
#define SERVICES_CROP_TIMER (SERVICES_GOODBYE + 4U + GOODBYE_SCRATCH_BYTES)
/* The code that services_call runs now, or 0 outside such a call. A UI
   text has the languages of the module whose code range holds it, and the
   core's own callbacks have each language (runtime/ui.h). */
#define SERVICES_CALLER (SERVICES_CROP_TIMER + 4U)
/* The Wireless Transfer page (runtime/wireless.h): the state of the send and its
   photos, sent and in total; the request of the person or of the page,
   GRKIT_WIRELESS_START and after, until the service takes it; the count of
   changes that the service watches; the state that the live view drew; the
   text of a row or a title. */
#define SERVICES_WIRELESS (SERVICES_CALLER + 4U)
#define WIRELESS_STATE 0U
#define WIRELESS_DONE 4U
#define WIRELESS_TOTAL 8U
#define WIRELESS_REQUEST 12U
#define WIRELESS_EDITS 16U
#define WIRELESS_DRAWN 20U
#define WIRELESS_PROGRESS 24U
#define WIRELESS_PROGRESS_BYTES 192U
_Static_assert(WIRELESS_PROGRESS_BYTES == 2U * RECIPE_UNITS, "recipe_append ends in the text");
/* The views of the rows on the open page, and the box on an own page, or 0. A
   box from WIRELESS_BOX_KEY stays until a key. */
#define WIRELESS_ROWS 3U
#define WIRELESS_ROW_VIEWS (WIRELESS_PROGRESS + WIRELESS_PROGRESS_BYTES)
#define WIRELESS_BOX (WIRELESS_ROW_VIEWS + 4U * WIRELESS_ROWS)
#define WIRELESS_BOX_SEND 1U
#define WIRELESS_BOX_STOP 2U
#define WIRELESS_BOX_KEY 3U
#define WIRELESS_BOX_NOTE 3U
#define WIRELESS_BOX_PASSWORD 4U
#define WIRELESS_BOX_END 5U
#define WIRELESS_BOX_ASK 6U
/* The GRKIT_WIRELESS_DETAIL_* of the state; the seconds that a send of the
   photos in total takes; 1 once the page counted its photos, and once it has
   its saved settings; WIRELESS_SEARCHED for each list, once the camera has
   it, then the number of its rows; the settings: GRKIT_WIRELESS_FIELDS
   NUL-terminated UTF-16 texts; the lists of
   the networks and the receivers. */
#define WIRELESS_DETAIL (WIRELESS_BOX + 4U)
#define WIRELESS_SECONDS (WIRELESS_DETAIL + 4U)
#define WIRELESS_COUNTED (WIRELESS_SECONDS + 4U)
#define WIRELESS_LOADED (WIRELESS_COUNTED + 4U)
#define WIRELESS_SEARCHED (WIRELESS_LOADED + 4U)
#define WIRELESS_COUNTS (WIRELESS_SEARCHED + 8U)
/* The percent of the bytes that went; the GRKIT_WIRELESS_LIST_* flags of the
   receivers; the timer of the page and its ticks since the last key; 1
   while the wireless LAN is on because of the page; 1 while the
   network page is a step of a send. */
#define WIRELESS_PERCENT (WIRELESS_COUNTS + 8U)
#define WIRELESS_FLAGS (WIRELESS_PERCENT + 4U)
#define WIRELESS_TIMER (WIRELESS_FLAGS + 4U)
#define WIRELESS_STEPS (WIRELESS_TIMER + 4U)
#define WIRELESS_LAN_OURS (WIRELESS_STEPS + 4U)
#define WIRELESS_FLOW (WIRELESS_LAN_OURS + 4U)
/* The own page that is open: its row plus 1, its controller, how far it is,
   and the row of its cursor; how the keyboard ended; 1 once a half-press ended
   the mark of a failure on the live view. */
#define WIRELESS_PAGE (WIRELESS_FLOW + 4U)
#define WIRELESS_CONTROLLER (WIRELESS_PAGE + 4U)
#define WIRELESS_PHASE (WIRELESS_CONTROLLER + 4U)
#define WIRELESS_PHASE_START 0U
#define WIRELESS_PHASE_SEARCH 1U
#define WIRELESS_PHASE_SEND 2U
#define WIRELESS_PHASE_LIST 3U
/* START, once the page shows. */
#define WIRELESS_PHASE_WAIT 4U
#define WIRELESS_CURSOR (WIRELESS_PHASE + 4U)
#define WIRELESS_RETURNS (WIRELESS_CURSOR + 4U)
#define WIRELESS_RETURNS_TAKEN 1U
#define WIRELESS_RETURNS_SHORT 2U
#define WIRELESS_SEEN (WIRELESS_RETURNS + 4U)
/* The controller that a send from playback returns to, or 0; the
   GRKIT_WIRELESS_FORMAT_* and the photo of that send
   (GRKIT_CONTROL_WIRELESS_READ); the texts of its two options in playback, and
   the controller that showed the options last. */
#define WIRELESS_HOME (WIRELESS_SEEN + 4U)
#define WIRELESS_FORMATS (WIRELESS_HOME + 4U)
#define WIRELESS_PHOTO (WIRELESS_FORMATS + 4U)
#define WIRELESS_OPTION (WIRELESS_PHOTO + GRKIT_WIRELESS_PHOTO_BYTES)
#define WIRELESS_OPTION_AT (WIRELESS_OPTION + 16U)
/* The x of the value column of the row in MENU, before a long value moves its
   view (runtime/menu_section.h: menu_wireless_row). */
#define WIRELESS_COLUMN (WIRELESS_OPTION_AT + 4U)
/* The guides that the open page shows (runtime/wireless.h: wireless_guides). */
#define WIRELESS_GUIDES (WIRELESS_COLUMN + 4U)
#define WIRELESS_SETTINGS (WIRELESS_GUIDES + 4U)
#define WIRELESS_TEXTS WIRELESS_SETTINGS
#define WIRELESS_TEXT_UNITS (UI_KEYBOARD_CHARS + 1U)
#define WIRELESS_TEXT_BYTES GRKIT_WIRELESS_TEXT_BYTES
_Static_assert(2U * WIRELESS_TEXT_UNITS <= WIRELESS_TEXT_BYTES, "A text of the keyboard fits");
#define WIRELESS_LISTS (WIRELESS_TEXTS + GRKIT_WIRELESS_FIELDS * WIRELESS_TEXT_BYTES)
#define WIRELESS_SIZE (WIRELESS_LISTS + (GRKIT_WIRELESS_NETWORKS + GRKIT_WIRELESS_RECEIVERS) * WIRELESS_TEXT_BYTES)
#define SERVICES_SIZE (SERVICES_WIRELESS + WIRELESS_SIZE)
#define SERVICES_WORDS (SERVICES_SIZE / 4U)
/* The events (GRKIT_EVENT_*). */
#define SERVICE_EVENT_SYSTEM_READY 1U
#define SERVICE_EVENT_SETTING_CHANGED 2U
/* The native screens of ui_open_native (GRKIT_NATIVE_*). */
#define SERVICE_NATIVE_WHITE_BALANCE 1U
#define SERVICE_NATIVE_LCD 2U

/* The block at a camera address. A host test maps it. */
#ifndef SERVICES_MAP
#define SERVICES_MAP(address) ((volatile u32 *)(address))
#endif
static __attribute__((unused)) volatile u32 *services_word(volatile u32 *h,u32 offset) {
    return SERVICES_MAP(h[GRKIT_HOST_SERVICES/4]+offset);
}
static __attribute__((unused)) volatile u32 *wireless_word(volatile u32 *h,u32 at) { return services_word(h,SERVICES_WIRELESS+at); }

/* Whether module code that the core called in the App task runs now. */
/* The pages of the View of n items: at least 1. A multiply and a shift
   divide by DETAIL_PAGE_ITEMS, exactly for each count of items, as the core
   has no division routine (__aeabi_uidiv). */
#define DETAIL_PAGE_RECIPROCAL (65536U / DETAIL_PAGE_ITEMS + 1U)
_Static_assert((DETAIL_ITEMS_MAX + DETAIL_PAGE_ITEMS) * (DETAIL_PAGE_RECIPROCAL * DETAIL_PAGE_ITEMS - 65536U) < 65536U,
               "the reciprocal divides each count of items exactly");
static __attribute__((unused)) u32 detail_pages(u32 n) {
    return n ? (n+DETAIL_PAGE_ITEMS-1U)*DETAIL_PAGE_RECIPROCAL>>16 : 1U;
}
/* The items on page `page` of the View of n items, from item
   page * DETAIL_PAGE_ITEMS. */
static __attribute__((unused)) u32 detail_page_items(u32 page,u32 n) {
    u32 first=page*DETAIL_PAGE_ITEMS;
    if(first>=n) return 0;
    return n-first<DETAIL_PAGE_ITEMS ? n-first : DETAIL_PAGE_ITEMS;
}
/* The page after `page` (`forward`) or before it, of the View of n items:
   the first and the last page stay. */
static __attribute__((unused)) u32 detail_page_turn(u32 page,u32 n,u32 forward) {
    u32 last=detail_pages(n)-1U;
    if(page>last) return last;
    if(forward) return page<last ? page+1U : last;
    return page ? page-1U : 0;
}
static __attribute__((unused)) u32 services_in_app(volatile u32 *h) {
    return h[GRKIT_HOST_SERVICES/4] && services_word(h,SERVICES_APP)[0];
}
/* Whether `fn` is code of a module that a soft Off stopped. */
static __attribute__((unused)) u32 services_suspended(volatile u32 *h,u32 fn) {
    u32 n, i;
    if(!h[GRKIT_HOST_SERVICES/4]) return 0;
    n=services_word(h,SERVICES_SUSPENDED)[0];
    for(i=0;i<n && i<SERVICES_SUSPENDED_MAX;++i)
        if(fn>=services_word(h,SERVICES_SUSPENDED+4+8*i)[0] && fn<services_word(h,SERVICES_SUSPENDED+8+8*i)[0]) return 1;
    return 0;
}
/* The start and the end of a call of module code `fn` in the App task:
   SERVICES_CALLER names it while it runs. Return the earlier caller. */
static __attribute__((unused)) u32 services_enter(volatile u32 *h,u32 fn) {
    u32 caller=services_word(h,SERVICES_CALLER)[0];
    services_word(h,SERVICES_CALLER)[0]=fn;
    ++services_word(h,SERVICES_APP)[0];
    return caller;
}
static __attribute__((unused)) void services_leave(volatile u32 *h,u32 caller) {
    --services_word(h,SERVICES_APP)[0];
    services_word(h,SERVICES_CALLER)[0]=caller;
}
/* Call module code in the App task with one, two, or three arguments. Code
   of a stopped module does not run. */
static __attribute__((unused)) void services_call1(volatile u32 *h,u32 fn,u32 a) {
    u32 start, caller;
    if(services_suspended(h,fn)) return;
    caller=services_enter(h,fn);
    start=profile_begin(h);
    ((void (*)(u32))fn)(a);
    profile_end_module(h,start,fn,GRKIT_PROFILE_CALL);
    services_leave(h,caller);
}
static __attribute__((unused)) void services_call2(volatile u32 *h,u32 fn,u32 a,u32 b) {
    u32 start, caller;
    if(services_suspended(h,fn)) return;
    caller=services_enter(h,fn);
    start=profile_begin(h);
    ((void (*)(u32,u32))fn)(a,b);
    profile_end_module(h,start,fn,GRKIT_PROFILE_CALL);
    services_leave(h,caller);
}
static __attribute__((unused)) void services_call3(volatile u32 *h,u32 fn,u32 a,u32 b,u32 c) {
    u32 start, caller;
    if(services_suspended(h,fn)) return;
    caller=services_enter(h,fn);
    start=profile_begin(h);
    ((void (*)(u32,u32,u32))fn)(a,b,c);
    profile_end_module(h,start,fn,GRKIT_PROFILE_CALL);
    services_leave(h,caller);
}

/* Call the handler of each subscriber to `event`. A handler that changes a
   setting sends no second event, so a handler cannot loop. */
static __attribute__((unused)) void services_emit(volatile u32 *h,u32 event,u32 a,u32 b) {
    u32 n, i;
    if(!h[GRKIT_HOST_SERVICES/4] || services_word(h,SERVICES_DEPTH)[0]) return;
    n=services_word(h,SERVICES_SUBSCRIBER_COUNT)[0];
    if(n>SERVICES_SUBSCRIBERS_MAX) return;
    services_word(h,SERVICES_DEPTH)[0]=1;
    for(i=0;i<n;++i) {
        u32 handler=services_word(h,SERVICES_SUBSCRIBERS+8*i)[0];
        if(handler && services_word(h,SERVICES_SUBSCRIBERS+8*i+4)[0]&event)
            services_call3(h,handler,event,a,b);
    }
    services_word(h,SERVICES_DEPTH)[0]=0;
}
/* Call the entry of the menu component for the shooting screen with
   `event` (VIEWFINDER_*). A host test maps the call. */
#ifndef SERVICES_CORE_CALL
#define SERVICES_CORE_CALL(address,event) ((void (*)(u32))(address))(event)
#endif
static __attribute__((unused)) void services_viewfinder(volatile u32 *h,u32 event) {
    u32 core=services_word(h,SERVICES_CORE_VIEWFINDER)[0];
    if(core) SERVICES_CORE_CALL(core,event);
}
/* SYSTEM_READY, once after INSTALL: the core calls it when the shooting
   screen first shows (runtime/framing.c). */
static __attribute__((unused)) void services_ready(volatile u32 *h) {
    if(!h[GRKIT_HOST_SERVICES/4] || services_word(h,SERVICES_READY)[0]) return;
    services_word(h,SERVICES_READY)[0]=1;
    services_viewfinder(h,VIEWFINDER_READY);
    services_emit(h,SERVICE_EVENT_SYSTEM_READY,0,0);
}
#endif
