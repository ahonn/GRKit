/* Generated from crates/grkit-core/src/abi/. Do not edit: change the tables
   there, then run GRKIT_UPDATE_GENERATED=1 cargo test -p grkit-core --test
   generated. */
#ifndef GRKIT_ABI_H
#define GRKIT_ABI_H

/* The private header: the start of the registry array. ARM code addresses it
   through the literal GRKIT_HEADER_REFERENCE, which the installer relocates. */
#define GRKIT_HEADER_REFERENCE 0x58012340
#define GRKIT_HOST_HEADER_SIZE 10196
/* The most module pages, layers, and plane filters that the header holds. */
#define GRKIT_MODULE_PAGES_MAX 22
#define GRKIT_MODULE_PAGE_WORDS 4
#define GRKIT_MODULE_LAYERS_MAX 16
#define GRKIT_MODULE_FILTERS_MAX 8
#define GRKIT_INDICATORS_MAX 16
#define GRKIT_STATUS_ICONS_MAX 12
/* The AF tables of Low-Light AF, the bytes of their copies, and the entries of
   the AF log and the bytes of each (runtime/focus.h). */
#define GRKIT_FOCUS_TABLES 3U
#define GRKIT_FOCUS_TABLE_BYTES 512U
#define GRKIT_FOCUS_LOG_ENTRIES 32U
#define GRKIT_FOCUS_LOG_ENTRY 16U
/* The recipes (runtime/recipes.h): the most recipes, the most recipes that are
   on, the most undo steps, and the words of one recipe. The recipes that are
   on come first. In the recipe file, word w of recipe n has the key
   GRKIT_RECIPE_KEY_BASE + w * GRKIT_RECIPE_KEY_STRIDE + n. The name of a
   recipe has GRKIT_RECIPE_NAME_WORDS words of four 7-bit characters, at most
   GRKIT_RECIPE_NAME_CHARS; word w of the name of recipe n has the key
   GRKIT_RECIPE_NAME_KEY_BASE + w * GRKIT_RECIPE_KEY_STRIDE + n. The words
   after the names have one key each from GRKIT_RECIPE_IMPORTED_KEY: the hash
   of the imported package library, and the ID of recipe n at
   GRKIT_RECIPE_ID_KEY_BASE + n (grkit_core::runtime::recipe_key). A recipe ID
   is a generated number, 1 to GRKIT_RECIPE_ID_MAX (runtime/recipe_id.h). The
   undo steps are not saved. */
#define GRKIT_RECIPE_SLOTS 64U
#define GRKIT_RECIPE_ON_MAX 40U
#define GRKIT_RECIPE_UNDO 5U
#define GRKIT_RECIPE_WORDS 6U
#define GRKIT_RECIPE_NAME_CHARS 16U
#define GRKIT_RECIPE_NAME_WORDS 4U
#define GRKIT_DIAL_USER_MODES 3U
/* The bit layout of the recipe words (grkit_core::recipes::layout): the index
   of each word, then for each field its _SHIFT and the _MASK of its value
   after the shift, and the bit of each flag. */
#define GRKIT_RECIPE_FN_WORD 1U
#define GRKIT_RECIPE_NATIVE_WORD 2U
#define GRKIT_RECIPE_EXTRA_WORD 3U
#define GRKIT_RECIPE_MODULE_WORD 4U
#define GRKIT_RECIPE_SETTINGS_WORD 5U
#define GRKIT_RECIPE_VALUE_BITS 29U
#define GRKIT_RECIPE_LOOK_MASK 3U
#define GRKIT_RECIPE_LOOK_KEPT 0U
#define GRKIT_RECIPE_LOOK_OFF 1U
#define GRKIT_RECIPE_LOOK_EFFECT 2U
#define GRKIT_RECIPE_GRAIN_HELD 4U
#define GRKIT_RECIPE_GRAIN_LEVEL_SHIFT 3U
#define GRKIT_RECIPE_GRAIN_LEVEL_MASK 7U
#define GRKIT_RECIPE_GRAIN_SIZE_SHIFT 6U
#define GRKIT_RECIPE_GRAIN_SIZE_MASK 3U
#define GRKIT_RECIPE_CODE_SHIFT 8U
#define GRKIT_RECIPE_CODE_MASK 0x00007fffU
#define GRKIT_RECIPE_NUMBER_SHIFT 23U
#define GRKIT_RECIPE_NUMBER_MAX 15U
#define GRKIT_RECIPE_USED 0x08000000U
#define GRKIT_RECIPE_HIDDEN 0x10000000U
#define GRKIT_RECIPE_TYPE_SHIFT 0U
#define GRKIT_RECIPE_TYPE_MASK 31U
#define GRKIT_RECIPE_TONE_SHIFT 5U
#define GRKIT_RECIPE_TONE_MASK 15U
#define GRKIT_RECIPE_INTENSITY_SHIFT 9U
#define GRKIT_RECIPE_INTENSITY_MASK 3U
#define GRKIT_RECIPE_FILTER_SHIFT 11U
#define GRKIT_RECIPE_FILTER_MASK 7U
#define GRKIT_RECIPE_MODE_SHIFT 14U
#define GRKIT_RECIPE_MODE_MASK 31U
#define GRKIT_RECIPE_BA_SHIFT 19U
#define GRKIT_RECIPE_GM_SHIFT 24U
#define GRKIT_RECIPE_SHIFT_MASK 31U
#define GRKIT_RECIPE_LOOK_BITS 0x00003fffU
#define GRKIT_RECIPE_MODE_BITS 0x1fffc000U
#define GRKIT_RECIPE_TEMPERATURE_MASK 0x000003ffU
#define GRKIT_RECIPE_CORRECTION_SHIFT 10U
#define GRKIT_RECIPE_CORRECTION_BITS 3U
#define GRKIT_RECIPE_CORRECTION_MASK 7U
#define GRKIT_RECIPE_NATIVE_GRAIN_SHIFT 22U
#define GRKIT_RECIPE_NATIVE_GRAIN_MASK 3U
#define GRKIT_RECIPE_NATIVE_GRAIN_SIZE_SHIFT 24U
#define GRKIT_RECIPE_NATIVE_GRAIN_SIZE_MASK 3U
#define GRKIT_RECIPE_NATIVE_GRAIN_BITS 0x03c00000U
#define GRKIT_RECIPE_SOLARIZATION_SHIFT 26U
#define GRKIT_RECIPE_SOLARIZATION_MASK 7U
#define GRKIT_RECIPE_TYPE_EXTRA_BITS 0x1fc00000U
#define GRKIT_RECIPE_EV_SHIFT 9U
#define GRKIT_RECIPE_EV_MASK 63U
#define GRKIT_RECIPE_EV_ZERO 31U
#define GRKIT_RECIPE_ISO_SHIFT 15U
#define GRKIT_RECIPE_ISO_MASK 63U
#define GRKIT_RECIPE_METERING_SHIFT 21U
#define GRKIT_RECIPE_METERING_MASK 7U
#define GRKIT_RECIPE_ND_SHIFT 24U
#define GRKIT_RECIPE_ND_MASK 3U
#define GRKIT_RECIPE_EXPOSURE_BITS 0x03fffe00U
#define GRKIT_RECIPE_OFF 0x10000000U
/* The settings of modules that a recipe holds (grkit_core::recipes::SETTINGS):
   GLOW.BLOOM, GLOW.HALATION, GLOW.HALATION_COLOR, CORE.BORDER,
   CORE.BORDER_COLOR, GRAIN.STYLE, GLOW.BLOOM, GLOW.HALATION, GRAIN.STYLE,
   GLOW.HALATION_COLOR, GLOW.HALATION_SIZE, DUST.LEVEL, GLOW.SOFTNESS.
   GRKIT_RECIPE_SETTING_IDS gives the handle of a capability (bit i of
   GRKIT_RECIPE_SETTING_CORE), else the state file ID, which finds the setting
   in the settings table. Its bits are at _SHIFTS in word _WORDS: one bit holds
   it, then its value, at most _MASKS. Bit i of _COLOR_ONLY: GR IV Monochrome
   does not hold it. Of _LOOK: it is part of the whole look. Of _WITH_PREVIOUS:
   a save holds it only while setting i - 1 is not 0. Of _MORE_OF: it holds the
   values of an earlier setting past the bits of that one and is no setting of
   its own. _MORE gives the setting that holds the values of each past its
   bits, else 0: there value v is value _MASKS + 1 + v, and the bits of the
   setting hold _FALLBACKS, which an earlier build applies. Of _REFINES: it
   tells apart the last values of an earlier setting and is no setting of its
   own. _REFINE gives the setting that tells apart the values of each from
   _REFINE_FIRSTS on, else 0: there value v is value _REFINE_FIRSTS + v, and
   the bits of the setting hold _REFINE_FIRSTS. _OWNERS gives 1 + the earlier
   setting that each belongs to, else 0: while that one is not 0, a recipe
   without the setting has value _DEFAULTS. _COME_WITH gives the effect that
   each came later than: 0 none, 1 Grain, else 2 + the earlier setting. A
   recipe that holds that effect without the setting has 0. _MODULES gives the
   module of each, by its position in GRKIT_RECIPE_MODULES: GLOW, BORDER,
   GRAIN, DUST. */
#define GRKIT_RECIPE_SETTINGS 13U
#define GRKIT_RECIPE_SETTING_IDS 73603892U, 979977653U, 208924775U, 265U, 266U, 252484306U, 73603892U, 979977653U, 252484306U, 208924775U, 649956955U, 71558068U, 183353114U
#define GRKIT_RECIPE_SETTING_CORE 24U
#define GRKIT_RECIPE_SETTING_WORDS 4U, 4U, 4U, 5U, 5U, 5U, 5U, 5U, 5U, 5U, 5U, 5U, 5U
#define GRKIT_RECIPE_SETTING_SHIFTS 0U, 3U, 6U, 0U, 4U, 6U, 8U, 9U, 10U, 12U, 14U, 17U, 20U
#define GRKIT_RECIPE_SETTING_MASKS 3U, 3U, 3U, 7U, 1U, 1U, 0U, 0U, 1U, 1U, 3U, 3U, 3U
#define GRKIT_RECIPE_SETTING_COLOR_ONLY 516U
#define GRKIT_RECIPE_SETTING_LOOK 7207U
#define GRKIT_RECIPE_SETTING_WITH_PREVIOUS 16U
#define GRKIT_RECIPE_SETTING_MORE_OF 704U
#define GRKIT_RECIPE_SETTING_MORE 6U, 7U, 9U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U
#define GRKIT_RECIPE_SETTING_FALLBACKS 1U, 1U, 1U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U
#define GRKIT_RECIPE_SETTING_REFINES 256U
#define GRKIT_RECIPE_SETTING_REFINE 0U, 0U, 0U, 0U, 0U, 8U, 0U, 0U, 0U, 0U, 0U, 0U, 0U
#define GRKIT_RECIPE_SETTING_REFINE_FIRSTS 0U, 0U, 0U, 0U, 0U, 1U, 0U, 0U, 0U, 0U, 0U, 0U, 0U
#define GRKIT_RECIPE_SETTING_OWNERS 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 2U, 0U, 0U
#define GRKIT_RECIPE_SETTING_DEFAULTS 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 1U, 0U, 0U
#define GRKIT_RECIPE_SETTING_COME_WITH 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 1U, 2U
#define GRKIT_RECIPE_SETTING_MODULES 0U, 0U, 0U, 1U, 1U, 2U, 0U, 0U, 2U, 0U, 0U, 3U, 0U
#define GRKIT_RECIPE_MODULES 4U
#define GRKIT_RECIPE_SETTING_GRAIN_STYLE 5U
#define GRKIT_RECIPE_SETTING_HALATION_COLOR 2U
/* The module settings that came later than a setting that they are used with:
   the state file ID of that one, their own ID, and their default. A photo or a
   set of the mode dial that holds the first without the second is from before
   it, and has the default. */
#define GRKIT_ADDED_SETTINGS {979977653U, 649956955U, 1U}, {252484306U, 71558068U, 0U}, {73603892U, 183353114U, 0U}
/* The words of the Off row of the Recipes page
   (grkit_core::recipes::off_recipe): Film Look Off, Standard with neutral
   levels and no native grain, Grain, Bloom, Halation, and the border Off, and
   Auto white balance without a shift. _MONOCHROME_WORDS: Monochrome Standard,
   without a white balance. */
#define GRKIT_OFF_RECIPE_WORDS 134217733U, 0U, 242237441U, 300U, 9U, 1U
#define GRKIT_OFF_RECIPE_MONOCHROME_WORDS 134217733U, 0U, 15U, 0U, 9U, 1U
#define GRKIT_RECIPE_KEY_BASE 991000000U
#define GRKIT_RECIPE_KEY_STRIDE 100U
#define GRKIT_RECIPE_NAME_KEY_BASE 991005000U
#define GRKIT_RECIPE_IMPORTED_KEY 991009000U
#define GRKIT_RECIPE_ID_KEY_BASE 991009001U
#define GRKIT_RECIPE_ID_MAX 536870909U
/* The snapshot of a user mode of the mode dial: the GRKit settings that Save
   Current Settings keeps in it (runtime/mode_dial.h,
   grkit_core::abi::DIAL_SET_WORDS): GRKIT_DIAL_SET_WORDS words, the number of
   pairs + 1 (0 without a set), a word for each of the first capabilities, the
   Fn adjustments and the Toning of the effect, GRKIT_DIAL_SET_PAIRS pairs of a
   state file ID and a value, then a word for each other capability. Capability
   n has the word GRKIT_DIAL_SET_CORE_WORDS[n]. The effect word is 0 for Off,
   else GRKIT_DIAL_SET_EFFECT with the recipe code of the effect. In their
   file, word w of user mode u (0 for U1) has the key GRKIT_DIAL_SET_KEY_BASE +
   u * GRKIT_DIAL_SET_KEY_STRIDE + w, and a word is at most
   GRKIT_DIAL_SET_VALUE_MAX. */
#define GRKIT_DIAL_SET_PAIRS 93U
#define GRKIT_DIAL_SET_COUNT 0U
#define GRKIT_DIAL_SET_CORE 1U
#define GRKIT_DIAL_SET_FN 13U
#define GRKIT_DIAL_SET_TONING 14U
#define GRKIT_DIAL_SET_PAIR 15U
#define GRKIT_DIAL_SET_MORE 201U
#define GRKIT_DIAL_SET_WORDS 212U
#define GRKIT_DIAL_SET_EFFECT 32768U
#define GRKIT_DIAL_SET_KEY_BASE 992000000U
#define GRKIT_DIAL_SET_KEY_STRIDE 1000U
#define GRKIT_DIAL_SET_VALUE_MAX 999999999U
#define GRKIT_DIAL_SET_CORE_WORDS {1U, 2U, 3U, 4U, 5U, 6U, 7U, 8U, 9U, 10U, 11U, 210U, 201U, 202U, 203U, 204U, 205U, 206U, 207U, 209U, 208U, 12U, 211U}
/* What a user mode does (GRKIT_HOST_DIAL_SLOTS, runtime/mode_dial.h):
   GRKIT_DIAL_SLOT_WORDS words, its value, GRKIT_DIAL_VALUE_ON,
   GRKIT_DIAL_VALUE_OFF, or GRKIT_DIAL_VALUE_SNAPSHOT, and a fingerprint of the
   name that the core gave its native slot with the snapshot. In the file of
   the sets, word w of user mode u (0 for U1) has the key
   GRKIT_DIAL_SLOT_KEY_BASE + u * GRKIT_DIAL_SLOT_WORDS + w, and
   GRKIT_HOST_DIAL_SHARED_OFF the key after the last of them. */
#define GRKIT_DIAL_SLOT_VALUE 0U
#define GRKIT_DIAL_SLOT_NAME 1U
#define GRKIT_DIAL_SLOT_WORDS 2U
#define GRKIT_DIAL_SLOT_KEY_BASE 992003000U
/* The copy of the switch, Enable at Start, Distance Unit, Uncropped RAW,
   Simplified Info. Battery, Custom Picture, Show Text, Effect Icons in
   Playback, Battery Percentage, Partial Color Base, Follow Film, and Exposure
   Preview, the focus settings, UTC Offset, and Snap Dial
   (GRKIT_HOST_MANAGE_COPY, runtime/manage.h): each as its value + 1, or 0
   without a copy. In the file of the sets, word w has the key
   GRKIT_MANAGE_COPY_KEY + w. */
#define GRKIT_MANAGE_COPY_SWITCH 0U
#define GRKIT_MANAGE_COPY_START 1U
#define GRKIT_MANAGE_COPY_UNIT 2U
#define GRKIT_MANAGE_COPY_RAW 3U
#define GRKIT_MANAGE_COPY_BATTERY 4U
#define GRKIT_MANAGE_COPY_GOODBYE 5U
#define GRKIT_MANAGE_COPY_GOODBYE_TEXT 6U
#define GRKIT_MANAGE_COPY_PLAYBACK_INFO 7U
#define GRKIT_MANAGE_COPY_BATTERY_PERCENT 8U
#define GRKIT_MANAGE_COPY_KEEP_LOOK 9U
#define GRKIT_MANAGE_COPY_FOLLOW_FILM 10U
#define GRKIT_MANAGE_COPY_EXPOSURE_PREVIEW 11U
#define GRKIT_MANAGE_COPY_LOW_AF 12U
#define GRKIT_MANAGE_COPY_AFC_FAST 13U
#define GRKIT_MANAGE_COPY_AF_SNAP 14U
#define GRKIT_MANAGE_COPY_SNAP_SET 15U
#define GRKIT_MANAGE_COPY_UTC_OFFSET 16U
#define GRKIT_MANAGE_COPY_SNAP_DIAL 17U
#define GRKIT_MANAGE_COPY_WORDS 18U
#define GRKIT_MANAGE_COPY_KEY 992003007U
#define GRKIT_DIAL_VALUE_ON 0U
#define GRKIT_DIAL_VALUE_OFF 1U
#define GRKIT_DIAL_VALUE_SNAPSHOT 2U
#define GRKIT_MODULE_SETTINGS_MAX 216
#define GRKIT_MODULE_OWN_SETTINGS 54U
/* The most modules that GRKit lists, and the words of the largest script
   array, which holds the module array. */
#define GRKIT_MODULES_MAX 16U
#define GRKIT_MODULE_ARRAY_WORDS 65536U
/* The row views of the borrowed native settings page: the ADJ Order page has a
   row for each listed module. Without a suffix, for the assembler. */
#define GRKIT_SUBMENU_ROWS 16
/* Icon slots: the host icons, then the effect icons, then the module tiles, in
   chunks of GRKIT_ICONS_PER_CHUNK (GRKIT_HOST_ICON_CHUNKS).
   GRKIT_ICON_MODULE_TILE(n) is the icon ID of module tile n. */
#define GRKIT_HOST_ICON_COUNT 30
#define GRKIT_ICONS_PER_CHUNK 40
#define GRKIT_MODULE_TILES_MAX 128
#define GRKIT_EFFECTS_LISTED 64U
/* Icon IDs: the camera's own icons are below GRKIT_ICON_FIRST. Host slot s has
   the ID GRKIT_HOST_ICON_TOP - s; GRKIT_ICON_SLOT_<name> is the first slot of
   a host icon and GRKIT_ICON_SLOTS_<name> its slots. IDs only reach transient
   menu widgets, so they can change between releases. */
#define GRKIT_ICON_FIRST 0x7000
#define GRKIT_HOST_ICON_TOP 0x7fff
#define GRKIT_ICON_SLOT_OFF 0
#define GRKIT_ICON_SLOTS_OFF 1
#define GRKIT_ICON_OFF 0x7fff
#define GRKIT_ICON_SLOT_GRKIT 1
#define GRKIT_ICON_SLOTS_GRKIT 1
#define GRKIT_ICON_GRKIT 0x7ffe
#define GRKIT_ICON_SLOT_VERSION 2
#define GRKIT_ICON_SLOTS_VERSION 1
#define GRKIT_ICON_VERSION 0x7ffd
#define GRKIT_ICON_SLOT_MODULES 3
#define GRKIT_ICON_SLOTS_MODULES 1
#define GRKIT_ICON_MODULES 0x7ffc
#define GRKIT_ICON_SLOT_MODULES_OFF 4
#define GRKIT_ICON_SLOTS_MODULES_OFF 1
#define GRKIT_ICON_MODULES_OFF 0x7ffb
#define GRKIT_ICON_SLOT_ROTATE 5
#define GRKIT_ICON_SLOTS_ROTATE 1
#define GRKIT_ICON_ROTATE 0x7ffa
#define GRKIT_ICON_SLOT_SCALE_FEET 6
#define GRKIT_ICON_SLOTS_SCALE_FEET 1
#define GRKIT_ICON_SCALE_FEET 0x7ff9
#define GRKIT_ICON_SLOT_SCALE_SIXTEEN 7
#define GRKIT_ICON_SLOTS_SCALE_SIXTEEN 1
#define GRKIT_ICON_SCALE_SIXTEEN 0x7ff8
#define GRKIT_ICON_SLOT_RECIPE_TILE 8
#define GRKIT_ICON_SLOTS_RECIPE_TILE 1
#define GRKIT_ICON_RECIPE_TILE 0x7ff7
#define GRKIT_ICON_SLOT_RECIPE_CARDS 9
#define GRKIT_ICON_SLOTS_RECIPE_CARDS 12
#define GRKIT_ICON_RECIPE_CARDS(n) (0x7ff6-(n))
#define GRKIT_ICON_SLOT_UPDATE 21
#define GRKIT_ICON_SLOTS_UPDATE 1
#define GRKIT_ICON_UPDATE 0x7fea
#define GRKIT_ICON_SLOT_MODULES_UPDATE 22
#define GRKIT_ICON_SLOTS_MODULES_UPDATE 1
#define GRKIT_ICON_MODULES_UPDATE 0x7fe9
#define GRKIT_ICON_SLOT_TAB 23
#define GRKIT_ICON_SLOTS_TAB 3
#define GRKIT_ICON_TAB(n) (0x7fe8-(n))
#define GRKIT_ICON_SLOT_BATTERY 26
#define GRKIT_ICON_SLOTS_BATTERY 4
#define GRKIT_ICON_BATTERY(n) (0x7fe5-(n))
#define GRKIT_ICON_MODULE_TILE(n) (0x7000+(n))
#define GRKIT_ICON_RECIPE(n) (0x7080+(n))
#define GRKIT_ICON_CORE_LABEL(n) (0x70c0+(n))
#define GRKIT_ICON_SLIDER_TRACK(n) (0x70d8+(n))
#define GRKIT_ICON_EFFECT(n) (0x8000+(n))
#define GRKIT_STATE_CHANGED(h) (++(h)[GRKIT_HOST_STATE_CHANGES/4])
#define GRKIT_RECIPES_CHANGED(h) (++(h)[GRKIT_HOST_RECIPE_CHANGES/4])
#define GRKIT_HOST_MAGIC_VALUE 0x314d5247
#define GRKIT_HOST_VERSION_VALUE 1
#define GRKIT_UPDATE_WAITING 1U
#define GRKIT_UPDATE_CONFIRMED 2U
#define GRKIT_UPDATE_READY 3U
#define GRKIT_CUE_PENDING 1U
#define GRKIT_CUE_UPDATE_READY 1U
#define GRKIT_CUE_UPDATE_RESTART 2U
/* Number of Image Control records. */
#define GRKIT_HOST_COUNT 0
/* Address of record 0. The records follow the header without gaps. */
#define GRKIT_HOST_RECORDS 4
/* Selected record, or 0 for native processing. */
#define GRKIT_HOST_ACTIVE 8
/* The ScreenDevice of the last highlight warning setting
   (ScreenDevice::OnSetLevelAlarm), or 0 (runtime/framing.c). */
#define GRKIT_HOST_LEVEL_SCREEN 12
/* GRKIT_HOST_MAGIC_VALUE after the installer writes the header. */
#define GRKIT_HOST_MAGIC 16
/* GRKIT_HOST_VERSION_VALUE. */
#define GRKIT_HOST_VERSION 20
/* The mode of that setting: 0 while the warning is off. A change of the effect
   sets the warning again with this mode. */
#define GRKIT_HOST_LEVEL_MODE 24
/* Number of parameter builds. A diagnostic. */
#define GRKIT_HOST_PROCESSING_CALLS 28
/* ADJ controller that shows the private menu, or 0. */
#define GRKIT_HOST_MENU_CONTROLLER 32
/* Private menu level: 0 native, MENU_ROOT, or MENU_MODULE (runtime/modules.h). */
#define GRKIT_HOST_MENU_LEVEL 36
/* Highlighted row of the private menu. */
#define GRKIT_HOST_MENU_CURSOR 40
/* Address of the tail, an array of its own: the picture scratch, the profile
   table, and the curves (`TAIL_SIZE`). INSTALL writes it. */
#define GRKIT_HOST_TAIL 44
/* Grain level, the capability CORE.GRAIN: 0 Off, 1 weak, 2 medium, 3 strong.
   The native grain stage of recorded pictures uses it instead of the native
   grain settings. */
#define GRKIT_HOST_GRAIN 48
/* Address of the module list of the Modules page (runtime/manage.h), or 0
   without a listed module. INSTALL writes it. */
#define GRKIT_HOST_MANAGE 52
/* Address of the state of the core services (runtime/services.h): the event
   subscribers, the timers, and the UI. INSTALL writes it, with the module
   array. */
#define GRKIT_HOST_SERVICES 56
/* Nonzero while the menu rebuilds the native list. The list callback and the
   native Image Control preview ignore the changes. */
#define GRKIT_HOST_MENU_REBUILDING 60
/* Native list position, saved when the private menu opens. */
#define GRKIT_HOST_MENU_LIST 64
#define GRKIT_HOST_MENU_LIST_WORDS 2
/* The module + 1 whose native settings page the menu opened (Module.settings,
   runtime/core.h), or 0. While it is set, the hooks of the borrowed native
   page show the settings of that module. A change to a controller outside the
   page clears it. */
#define GRKIT_HOST_SETTINGS 72
/* Number of ADJ events. GRKIT_HOST_MENU_EVENT_RING holds the last ones. */
#define GRKIT_HOST_MENU_EVENTS 76
/* GRKIT_HOST_STATE_CHANGES when the live view last took a redraw for it. A
   changed setting redraws the live view once (runtime/framing.c). */
#define GRKIT_HOST_FRAME_CHANGES 80
/* Icon of Off, or 0 for the native icon. */
#define GRKIT_HOST_OFF_ICON 84
/* How the private menu opened: 1 or 2 across an edge of the native slots, 3 by
   touch or on the return from the native parameters. */
#define GRKIT_HOST_MENU_EDGE 88
/* MENU was pressed, and its confirm event has not arrived yet. */
#define GRKIT_HOST_BACK_PENDING 92
/* Text descriptor of the ADJ title: (length + 1) | 0x100, then the address. */
#define GRKIT_HOST_MENU_TITLE 96
#define GRKIT_HOST_MENU_TITLE_WORDS 2
/* Text descriptor of the ADJ detail line. */
#define GRKIT_HOST_MENU_DETAIL 104
#define GRKIT_HOST_MENU_DETAIL_WORDS 2
/* The last ADJ events: kind | argument << 16. */
#define GRKIT_HOST_MENU_EVENT_RING 112
#define GRKIT_HOST_MENU_EVENT_RING_WORDS 8
/* The record whose adjustments the native parameter page edits, or 0. Fn in
   GRKit Image Control stores the record with bit 0 set, and the page start
   clears bit 0. A page that native ADJ opens clears the word. */
#define GRKIT_HOST_PARAMETERS 144
/* Number of adjustment changes. The live view rebuilds its stages when it
   changes. */
#define GRKIT_HOST_PARAMETER_CHANGES 148
/* GRKIT_HOST_PARAMETER_CHANGES at the last live-view build. */
#define GRKIT_HOST_LIVE_PARAMETER_CHANGES 152
/* Icon chunk addresses: chunk n holds icon slots 40 n to 40 n + 39. The host
   icons come first in chunk 0, then the effect icons. */
#define GRKIT_HOST_ICON_CHUNKS 156
#define GRKIT_HOST_ICON_CHUNKS_WORDS 6
/* Icon of the GRKit tile. */
#define GRKIT_HOST_GRKIT_ICON 180
/* Private toolbar cell, or 0. */
#define GRKIT_HOST_TOOLBAR_WIDGET 184
/* ADJ controller of the private toolbar cell. */
#define GRKIT_HOST_TOOLBAR_OWNER 188
/* Module that the private menu shows at MENU_MODULE. At the end of a private
   session it holds the module of the root row where the next session opens
   (menu_reopen). */
#define GRKIT_HOST_MODULE 192
/* Load cue: 0 none, 1 after INSTALL, then 2 + the local second of the day when
   the still live view first shows the cue. */
#define GRKIT_HOST_LOAD_CUE 196
/* Aspect id 2 variant for the photo shown in playback: 0 none (shooting uses
   the Framing ratio), 1 not 65:24, 2 65:24. */
#define GRKIT_HOST_FRAME_FILE 200
/* Record of the last live-view build: an owned record, or 0 for native
   processing. */
#define GRKIT_HOST_LIVE_RECORD 204
/* The capabilities in use: bit n is set when a loaded module uses capability n
   (GRKIT_CORE_SETTING_BASE + n). INSTALL writes it, and the resident loader
   restores only the values of these capabilities. */
#define GRKIT_HOST_CAPABILITIES 208
/* Framing ratio: 0 native, then the Framing rows. */
#define GRKIT_HOST_FRAME_RATIO 212
/* ADJ page preview: the highlighted ratio + 1 in the low byte, 0 none, and 1 +
   the slot of the recipe whose settings ADJ shows in the next byte
   (runtime/services.h: FRAME_PREVIEW_PANEL). */
#define GRKIT_HOST_FRAME_PREVIEW 216
/* Number of Framing paints. A diagnostic. */
#define GRKIT_HOST_FRAME_DRAWS 220
/* ADJ controller of the preview. Its canvas shows the preview. ADJ can make
   its canvas after its first refresh, so a draw reads the canvas from the
   controller. The word stays set until a full draw erases the mask. */
#define GRKIT_HOST_FRAME_PREVIEW_ADJ 224
/* Address of the effect list of the Effects page (runtime/effects.h), or 0
   without a listed effect. INSTALL writes it. */
#define GRKIT_HOST_EFFECTS 228
/* Live view controller that Framing draws on, or 0. */
#define GRKIT_HOST_FRAME_OWNER 232
/* Canvas of that controller. */
#define GRKIT_HOST_FRAME_CANVAS 236
/* Bitmap of the last Framing paint, or 0 when nothing is drawn. */
#define GRKIT_HOST_FRAME_BITMAP 240
/* Grain size, the capability CORE.GRAIN_SIZE: 0 Auto (the ISO of the shot), 1
   small, 2 medium, 3 large. */
#define GRKIT_HOST_GRAIN_SIZE 244
/* Live-view-only override: 0 none, 1 native processing, else an owned record. */
#define GRKIT_HOST_PREVIEW 248
/* The grain of the shot whose grain stage was set up last: 0 the native noise,
   else the size 1 small, 2 medium, 3 large. The GR III noise fill reads it
   (runtime/picture.c). */
#define GRKIT_HOST_GRAIN_SHOT 252
/* Return to GRKit Image Control after the native parameter page: 1 opening, 2
   away. 3: ADJ exited from GRKit, so the next ADJ opens GRKit. 4: MENU or OK
   on GRKit passed the event that closes ADJ to the native list. 5: INSTALL
   restored CORE.ADJ = 1, so the next ADJ that opens after INSTALL opens GRKit
   (runtime/menu.c). */
#define GRKIT_HOST_RETURN 256
/* CORE.ADJ: 1 when the next ADJ should open on GRKit, 0 for a native entry.
   Survives enter clearing HOST_RETURN, and STATE.TXT keeps it across power-off
   (runtime/menu.c). */
#define GRKIT_HOST_ADJ_OPEN 260
/* Number of changes of the saved selections: the effect, CORE.ASPECT,
   CORE.GRAIN, CORE.GRAIN_SIZE, CORE.ADJ, CORE.ADJ_MODULE, the Fn adjustments,
   and the module settings (GRKIT_STATE_CHANGED). This also counts temporary
   user-mode changes. The normal resident path uses the persistence export
   revision instead; only module-free installs poll it. */
#define GRKIT_HOST_STATE_CHANGES 264
/* Number of module plane filters in GRKIT_HOST_MODULE_FILTERS. INSTALL writes
   it. */
#define GRKIT_HOST_MODULE_FILTER_COUNT 268
/* Address of the profile table (GRKIT_PROFILE in the tail) while the
   development profile runs, else 0. INSTALL writes it when the card has
   GRKIT/PROFILE or PROFILE.TXT. */
#define GRKIT_HOST_PROFILE 272
/* Two words for each module plane filter, in stage order: its apply function,
   and its setting handle in the low half. The high half is zero or one plus
   the handle of a second setting that must be nonzero. */
#define GRKIT_HOST_MODULE_FILTERS 276
#define GRKIT_HOST_MODULE_FILTERS_WORDS 16
/* The crop of the capture size hooks (runtime/framing.S): the Framing ratio
   where it applies in the native aspect (aspect_value), else 0. Each live-view
   update sets it, so a native aspect that the camera menu sets takes the stock
   sizes. */
#define GRKIT_HOST_FRAME_CROP 340
/* The listed modules that ADJ can show, a bit each, which ADJ Order lists
   (runtime/manage.h). The menu sets it. The text hooks read this word, so they
   do not walk the module pages. */
#define GRKIT_HOST_ADJ_MODULES 344
/* Address of the module settings table, or 0 (runtime/settings.h). INSTALL
   writes it. */
#define GRKIT_HOST_MODULE_SETTINGS 348
/* The ADJ preview of a module page: its setting handle plus 1 (0 for none),
   then the highlighted value. Module layers of that setting paint the
   highlighted value on the ADJ canvas. */
#define GRKIT_HOST_MODULE_PREVIEW 352
#define GRKIT_HOST_MODULE_PREVIEW_WORDS 2
/* Number of module pages in GRKIT_HOST_MODULE_PAGES. INSTALL writes it. */
#define GRKIT_HOST_MODULE_PAGE_COUNT 360
/* `MODULE_PAGE_WORDS` words for each module page (runtime/sdk/grkit.h), in
   load order: the address of its GrkitPage, its setting handle, the global
   index of its tile 0 (GRKIT_ICON_MODULE_TILE), and the number of languages of
   each text of its module. */
#define GRKIT_HOST_MODULE_PAGES 364
#define GRKIT_HOST_MODULE_PAGES_WORDS 88
/* The module page that the generic page callbacks of the menu serve. */
#define GRKIT_HOST_MODULE_CHOICE 716
/* Number of module layers in GRKIT_HOST_MODULE_LAYERS. INSTALL writes it. */
#define GRKIT_HOST_MODULE_LAYER_COUNT 720
/* Four words for each module layer, in painting order: its paint function,
   setting handle (GRKIT_NO_SETTING paints with value 1), flags in the low half
   with order in the high half, and an optional GrkitLayer descriptor with
   enabled conditions (0 for no conditions). */
#define GRKIT_HOST_MODULE_LAYERS 724
#define GRKIT_HOST_MODULE_LAYERS_WORDS 64
/* Key of the inputs of the last private curve composition in the gamma stage,
   or 0 (runtime/processing.h). */
#define GRKIT_HOST_GAMMA_KEY 980
/* The effect of the RAW development in playback: 1 for native processing, else
   an owned record. The start of a development sets the effect that its DNG
   records (runtime/picture.c), and its lists change it (runtime/menu.c). The
   still builds of a development apply it instead of the selected effect
   (runtime/processing.h). */
#define GRKIT_HOST_DEVELOP 984
/* GRKIT_HOST_DEVELOP when a list of the development opened. Cancel restores
   it, as the list restores its native value. */
#define GRKIT_HOST_DEVELOP_SAVED 988
/* The Image Control of the development before its effect: the category in bits
   8-15 and the value in bits 0-7, or 0 for an effect that the DNG records
   (runtime/develop_film.h). */
#define GRKIT_HOST_DEVELOP_TYPE 992
/* The text ID of the native Standard label of the development, which shows the
   name of a GRKit effect (GRKIT_HOST_DEVELOP_NAME) instead. */
#define GRKIT_HOST_DEVELOP_TEXT 996
/* The text descriptor of that name. */
#define GRKIT_HOST_DEVELOP_NAME 1000
#define GRKIT_HOST_DEVELOP_NAME_WORDS 2
/* Number of registered viewfinder indicators. INSTALL writes it. */
#define GRKIT_HOST_INDICATOR_COUNT 1008
/* Descriptor address and module tile base for each indicator, in module load
   order and declaration order (runtime/sdk/grkit.h). */
#define GRKIT_HOST_INDICATORS 1012
#define GRKIT_HOST_INDICATORS_WORDS 32
/* Code address of an ABI 2.0/2.1 module that supplies CORE.TONE, or 0. Its
   legacy native icon applies only without an explicit slot owner. */
#define GRKIT_HOST_LEGACY_TONE_OWNER 1140
/* CORE.ASPECT_MODE: 0 crops photos, 1 draws a composition frame only. */
#define GRKIT_HOST_ASPECT_MODE 1144
/* The last live-view bind: the native aspect + 1 in the low byte, or 0 before
   the first bind, and above it the binds since the live view last looked for
   something to draw (runtime/viewfinder.h). */
#define GRKIT_HOST_FRAME_NATIVE 1148
/* The Framing ratio of the RAW development in playback (a CORE.ASPECT value),
   or 0 for its native aspect. The start of a development clears it
   (runtime/picture.c), and the aspect list of the development sets it
   (runtime/menu.c). The development sends the capture aspect and the geometry
   of that ratio to the pipeline (runtime/framing.c). */
#define GRKIT_HOST_DEVELOP_RATIO 1152
/* GRKIT_HOST_DEVELOP_RATIO when the aspect list of the development opened.
   Cancel restores it, as the list restores its native value. */
#define GRKIT_HOST_DEVELOP_RATIO_SAVED 1156
/* The native rows of that list. The Framing ratios follow them. */
#define GRKIT_HOST_DEVELOP_ASPECT_ROWS 1160
/* The text ID of the native aspect label that shows the name of the Framing
   ratio (GRKIT_HOST_DEVELOP_RATIO_NAME) instead. */
#define GRKIT_HOST_DEVELOP_RATIO_TEXT 1164
/* The text descriptor of that name. */
#define GRKIT_HOST_DEVELOP_RATIO_NAME 1168
#define GRKIT_HOST_DEVELOP_RATIO_NAME_WORDS 2
/* The effect record whose Fn adjustments the Standard parameter set of the
   development model holds, or 0 while the set holds its own values
   (runtime/develop.h). */
#define GRKIT_HOST_DEVELOP_FILLED 1176
/* The own values of that set while GRKIT_HOST_DEVELOP_FILLED is not 0: one
   byte for each Fn adjustment, in GRKIT_RECORD_PARAMETERS order. */
#define GRKIT_HOST_DEVELOP_NATIVE 1180
#define GRKIT_HOST_DEVELOP_NATIVE_WORDS 3
/* The effect record whose changed adjustments the development keeps while the
   set holds another one, or 0. The start of a development clears it. */
#define GRKIT_HOST_DEVELOP_CHANGED 1192
/* Those adjustments, as GRKIT_HOST_DEVELOP_NATIVE. */
#define GRKIT_HOST_DEVELOP_CHANGES 1196
#define GRKIT_HOST_DEVELOP_CHANGES_WORDS 3
/* The native Image Control type plus 1 when ADJ last opened, or 0 when it was
   not readable. A half-press on the native Image Control slot with another
   type selects that type, as OK does (runtime/menu.c). */
#define GRKIT_HOST_ADJ_IC_TYPE 1208
/* CORE.CROP: 0 Off, then a focal-length crop step (runtime/crop.h). */
#define GRKIT_HOST_CROP 1212
/* CORE.CROP_MODE: 0 crops photos, 1 draws the frame only, 2 crops photos and
   draws the frame in the uncropped live view. */
#define GRKIT_HOST_CROP_MODE 1216
/* The native crop factor that the core set for CORE.CROP, as float bits, or 0
   while the camera keeps its own (runtime/crop.h). */
#define GRKIT_HOST_CROP_NATIVE 1220
/* The crop factor of the next shot, as float bits, where it is longer than the
   native factor of the camera (40 and 70 mm), or 0. */
#define GRKIT_HOST_CROP_SHOT 1224
/* The crop factor that the live view shows in place of the camera's, as float
   bits, or 0 for the camera's own (runtime/framing.S: crop_live). */
#define GRKIT_HOST_CROP_LIVE 1228
/* The zoom of GRKIT_HOST_CROP_LIVE (the factor times 8192), or 0, and the zoom
   of the camera's crop factor that the core set: the live-view window takes
   the first in place of the second (runtime/framing.S: crop_window). */
#define GRKIT_HOST_CROP_LIVE_ZOOM 1232
#define GRKIT_HOST_CROP_CAMERA_ZOOM 1236
/* The zoom of the last live-view window of a crop (the factor times 8192), or
   0 before one (runtime/framing.S: crop_window). */
#define GRKIT_HOST_CROP_LIVE_SEEN 1240
/* The tries to make the live view read its factor again: the count in the high
   byte, and the second of the last try plus 1 below it (runtime/crop.h:
   crop_live_retry). */
#define GRKIT_HOST_CROP_LIVE_RETRY 1244
/* GR IV: the back end of the last shot, whose queue completion the core can
   post when a crop shot finishes before the shutter release stops
   (runtime/crop_queue.S). */
#define GRKIT_HOST_CROP_QUEUE_OWNER 1248
/* GR IV: the flags of that shot (runtime/crop_queue.h): its start and start
   time, its queue completion, and the write of its files. */
#define GRKIT_HOST_CROP_QUEUE_FLAGS 1252
/* CORE.BORDER: 0 Off, 1 Thin, 2 Wide, 3 Instant (runtime/canvas.h). */
#define GRKIT_HOST_BORDER 1256
/* CORE.BORDER_COLOR: 0 white, 1 black. */
#define GRKIT_HOST_BORDER_COLOR 1260
/* CORE.BORDER_FIT: the narrowest shape of the upright picture with its border,
   0 Off, 1 3:4, 2 4:5 (runtime/canvas.h). */
#define GRKIT_HOST_BORDER_FIT 1264
/* CORE.FLASH_COMP: the flash compensation in steps of 1/3 EV, 0 for 0 EV
   (runtime/flash.h and runtime/flash_gf2.h). */
#define GRKIT_HOST_FLASH_COMP 1268
/* CORE.FLASH_MODE: 0 the camera sets the flash exposure, 1 the core sets it
   from the distance of the subject (runtime/flash.h). */
#define GRKIT_HOST_FLASH_MODE 1272
/* CORE.FLASH_AMBIENT: 0 to 2 a background 1 to 3 EV darker than a correct
   exposure, 3 the flash first. */
#define GRKIT_HOST_FLASH_AMBIENT 1276
/* CORE.FLASH_SLOWEST: 0 the camera's slowest shutter speed with the flash, 1
   to 3 1/60, 1/125, and 1/250 s, 4 to 7 1/4, 1/8, 1/15, and 1/30 s. */
#define GRKIT_HOST_FLASH_SLOWEST 1280
/* CORE.FLASH_POWER: 1 keeps the flash on when the camera turns off. */
#define GRKIT_HOST_FLASH_POWER 1284
/* CORE.FLASH_GN: the guide number of the GF-2 Flash Mode of GR III and GR
   IIIx, 0 for the GF-2, 1 to 9 for GN 4 to 24, and 10 to 13 for GN 5, 7, 15,
   and 18 (runtime/flash_gf2.h). */
#define GRKIT_HOST_FLASH_GN 1288
/* CORE.FLASH_OUTPUT: the output of the flash of CORE.FLASH_GN, 0 full and 1 to
   6 for 1/2 to 1/64 (runtime/flash_gf2.h). */
#define GRKIT_HOST_FLASH_OUTPUT 1292
/* CORE.FLASH_SYNC: 0 the flash fires at the start of the exposure, 1 at its
   end (runtime/flash.h). */
#define GRKIT_HOST_FLASH_SYNC 1296
/* The µs by which the core delayed the trigger of the flash of the last shot
   for CORE.FLASH_SYNC 1, or 0: the hold of the trigger after it ends that much
   earlier (runtime/flash.h: flash_sync_hold). */
#define GRKIT_HOST_FLASH_SYNC_DELAY 1300
/* 1 while ADJ shows in movie mode: GRKit then shows only the pages of settings
   that movies have (runtime/tone.h: tone_movie). */
#define GRKIT_HOST_MENU_MOVIE 1304
/* CORE.FLASH_RANGE: 0 without a plan of CORE.FLASH_MODE 1, 1 with the subject
   within the range of the flash, 2 out of it (runtime/flash.h). The core sets
   it, and keeps no copy. */
#define GRKIT_HOST_FLASH_RANGE 1308
/* The recipes (runtime/recipes.h): RECIPE_WORDS words for each of the
   RECIPE_SLOTS recipes. A recipe whose word 0 is 0 is empty. The resident
   loader saves each word that is not 0 in the recipe file
   (`capabilities::StateFile::Recipes`). */
#define GRKIT_HOST_RECIPES 1312
#define GRKIT_HOST_RECIPES_WORDS 384
/* The names of the recipes, RECIPE_NAME_WORDS words each (RECIPE_NAME_CHARS),
   right after HOST_RECIPES, which the loader saves after the recipe words. */
#define GRKIT_HOST_RECIPE_NAMES 2848
#define GRKIT_HOST_RECIPE_NAMES_WORDS 256
/* The hash of the recipe library of the package that INSTALL imported last
   (runtime/install_recipes.h), after the names: the loader saves it with the
   recipes, so a package imports once. */
#define GRKIT_HOST_RECIPE_IMPORTED 3872
/* The ID of each recipe, by slot, 1 to `runtime::RECIPE_ID_MAX`: a generated
   number, so that a recipe that the site moves to another card keeps an ID
   that no recipe of that card had. A reference to a recipe holds its ID, so
   that it stays valid when the recipes move. Each part that creates a recipe
   (the camera, INSTALL, the site) generates its ID. The loader saves the IDs
   after the import hash. */
#define GRKIT_HOST_RECIPE_IDS 3876
#define GRKIT_HOST_RECIPE_IDS_WORDS 64
/* The count of changes of the recipes: the loader saves the recipe file after
   it changes (GRKIT_RECIPES_CHANGED). INSTALL sets 1 after an import. */
#define GRKIT_HOST_RECIPE_CHANGES 4132
/* The undo steps, the oldest first, RECIPE_WORDS words each. They are not
   saved: a start begins without them. */
#define GRKIT_HOST_RECIPE_UNDO 4136
#define GRKIT_HOST_RECIPE_UNDO_WORDS 30
/* Nonzero while a user-mode snapshot holds temporary settings. The persistence
   export reads dial-owned values from the shared copy. */
#define GRKIT_HOST_STATE_HOLD 4256
/* The count of changes of the settings of the user modes (`HOST_DIAL_SETS` to
   `HOST_MANAGE_COPY`): the loader saves their file after it changes. */
#define GRKIT_HOST_DIAL_SET_CHANGES 4260
/* The snapshot of each user mode of the mode dial, U1 to U3, `DIAL_SET_WORDS`
   words each (runtime/mode_dial.h). The resident loader saves each word that
   is not 0 in their file (`capabilities::StateFile::DialSets`), and INSTALL
   restores them. */
#define GRKIT_HOST_DIAL_SETS 4264
#define GRKIT_HOST_DIAL_SETS_WORDS 636
/* What each user mode, U1 to U3, does, `DIAL_SLOT_WORDS` words each
   (runtime/mode_dial.h), right after HOST_DIAL_SETS: the loader saves them in
   the file of the sets after the sets, and INSTALL restores them. Only the
   camera writes them. */
#define GRKIT_HOST_DIAL_SLOTS 6808
#define GRKIT_HOST_DIAL_SLOTS_WORDS 6
/* The positions that share their settings, P, Av, Tv, and M (and Sn on GR IV),
   where GRKit is off: bit c for the position with code c, right after
   HOST_DIAL_SLOTS, in the same file (runtime/mode_dial.h). Bit 0, which no
   position has, is the older value for each of them off. */
#define GRKIT_HOST_DIAL_SHARED_OFF 6832
/* The copy of the switch, Enable at Start, Distance Unit, Uncropped RAW,
   Simplified Info. Battery, Custom Picture, Show Text, Effect Icons in
   Playback, Battery Percentage, Partial Color Base, Follow Film, Exposure
   Preview, the focus settings, UTC Offset, and Snap Dial, `MANAGE_COPY_WORDS`
   words (runtime/manage.h), right after HOST_DIAL_SHARED_OFF, in the same
   file. INSTALL takes them from the copy before the main state file, and
   writes the values of the start here. */
#define GRKIT_HOST_MANAGE_COPY 6836
#define GRKIT_HOST_MANAGE_COPY_WORDS 18
/* Word index of the PERSIST buffer within modulecode, not a native address. */
#define GRKIT_HOST_PERSIST_WORD 6908
/* The word index of the mailbox of the Wi-Fi service in the module array, or 0
   without modules (runtime/control_mailbox.h). */
#define GRKIT_HOST_CONTROL_WORD 6912
/* The record of the ADJ preview of a recipe whose Fn adjustments the live view
   takes from GRKIT_HOST_PREVIEW_FN_BYTES, not from the record, while
   GRKIT_HOST_PREVIEW is that record; else 0 (runtime/recipe_preview.h,
   runtime/processing.h). */
#define GRKIT_HOST_PREVIEW_FN 6916
/* Those adjustments: one stored byte each, in the order of RECORD_PARAMETERS.
   It follows GRKIT_HOST_PREVIEW_FN. */
#define GRKIT_HOST_PREVIEW_FN_BYTES 6920
#define GRKIT_HOST_PREVIEW_FN_BYTES_WORDS 3
/* The copy of the native settings record from the start of the ADJ preview of
   a recipe, in the services block, or 0 while no preview writes native
   settings. A capture of the current settings reads the native settings from
   it (runtime/recipes.h). */
#define GRKIT_HOST_RECIPE_PREVIEW 6932
/* Battery Percentage: the value that the icon shows, 0 for the native icon,
   the picture that has it, and the time of its last change
   (runtime/battery_percent.h). */
#define GRKIT_HOST_BATTERY_ICON 6936
/* Battery Percentage: the average of the charge and the time of its last
   sample (runtime/battery_percent.h). */
#define GRKIT_HOST_BATTERY_AVERAGE 6940
/* The Toning track that the parameter page shows for a native look with Toning
   (runtime/menu.c: toning_track): an 8-byte icon descriptor, then the pixels,
   in a firmware block that the core makes at its first use; else 0. */
#define GRKIT_HOST_TONING_TRACK 6944
/* The Partial Color track that the parameter page shows for a monochrome
   effect (runtime/menu.c: keep_track): the native track of its row with a
   label for each color, as HOST_TONING_TRACK keeps it; else 0. */
#define GRKIT_HOST_KEEP_TRACK 6948
/* The look matrix of each look of Partial Color (`keep_color::LOOKS`), i16[9]
   each, which INSTALL copies from the camera: a kept color renders with the
   matrix of the look that Partial Color Base chooses (runtime/keep_color.h). */
#define GRKIT_HOST_KEEP_LOOKS 6952
#define GRKIT_HOST_KEEP_LOOKS_WORDS 14
/* The camera's Standard base gamma (u16[256], 0..16384 for scene-linear light
   at the index K * linear), which INSTALL copies from the firmware: Partial
   Color finds the light that the hue-sector stage sees for a color of a
   picture through it and the curves of a record (runtime/keep_color.h). */
#define GRKIT_HOST_BASE_GAMMA 7008
#define GRKIT_HOST_BASE_GAMMA_WORDS 128
/* The work area of Partial Color when it places the hue sectors of a kept
   color (runtime/keep_color.h: keep_color_sectors). */
#define GRKIT_HOST_KEEP_SCRATCH 7520
#define GRKIT_HOST_KEEP_SCRATCH_WORDS 340
/* The record whose Toning in the RAW development differs from its own
   (runtime/develop.h): while a development runs, its builds take the curves at
   GRKIT_DEVELOP_CURVES of the tail for it; else 0. */
#define GRKIT_HOST_DEVELOP_TONED 8880
/* The record whose kept color the RAW development changed (runtime/menu.c:
   develop_keep), else 0, then the kept color of that record for shooting,
   which the record gets back when the development ends. */
#define GRKIT_HOST_DEVELOP_KEPT 8884
#define GRKIT_HOST_DEVELOP_KEPT_WORDS 2
/* Fn Highlight below 0 for an effect (runtime/processing.h: .Lsoft_curves):
   the packet of the last live-view build of a record and its softening level
   (`soft_highlights::level`), then the packet and level of the last other
   build of a record. */
#define GRKIT_HOST_SOFT_BUILDS 8892
#define GRKIT_HOST_SOFT_BUILDS_WORDS 4
/* A count of the changes to the curves of a record or of a development after
   INSTALL. A softened curve set (`SOFT_CURVES`) keeps it, so that a change
   makes the set again. */
#define GRKIT_HOST_CURVE_CHANGES 8908
/* An update over Wi-Fi (grkit_core::runtime::update): UPDATE_WAITING while it
   waits for the confirmation on the camera, which the resident loader sets;
   UPDATE_CONFIRMED after the confirmation in GRKit Settings
   (runtime/menu_settings.h); UPDATE_READY after the resident loader made the
   next start run it; else 0. */
#define GRKIT_HOST_UPDATE 8912
/* The version of that update, from `card::SLOT_VERSION`: major << 16, minor <<
   8, and patch, or 0 when the package does not name it. */
#define GRKIT_HOST_UPDATE_VERSION 8916
/* The text of the load cue (GRKIT_HOST_LOAD_CUE): 0 for GRKit Loaded,
   CUE_UPDATE_READY while an update over Wi-Fi waits, or CUE_UPDATE_RESTART
   after its confirmation in ADJ. The cue sets it back to 0 when it ends
   (runtime/viewfinder.h). */
#define GRKIT_HOST_CUE_LABEL 8920
/* 1 while the Wi-Fi access point of the camera is on, else 0. The App task
   copies it at each timer dispatch (runtime/menu.c); the resident loader
   starts the Wi-Fi service while it is 1 and stops it at 0. */
#define GRKIT_HOST_WLAN 8924
/* Address of the text area, an array of its own: the menu text, then the
   live-view labels (`TEXT_AREA_SIZE`). INSTALL writes it. */
#define GRKIT_HOST_TEXT_AREA 8928
/* Low-Light AF (runtime/focus.h): 1 while the AF hooks use the tuned AF data,
   else 0. The AF hooks of the camera read it (runtime/menu.S). */
#define GRKIT_HOST_FOCUS_LOW 8932
/* AF-C Fast (runtime/focus.h): 1 while each AF-C search takes the drive of the
   continuous AF, else 0. */
#define GRKIT_HOST_FOCUS_AFC 8936
/* The offsets that the AF table hooks add to the address of a stock AF table,
   `FOCUS_TABLES` words: 0 for the stock table, else the tuned table of the
   core minus the stock table (runtime/focus.h). */
#define GRKIT_HOST_FOCUS_DELTAS 8940
#define GRKIT_HOST_FOCUS_DELTAS_WORDS 3
/* The tuned copies of the AF tables (runtime/focus.h), in the order of
   `HOST_FOCUS_DELTAS`, at the offsets of the build header. */
#define GRKIT_HOST_FOCUS_TABLE 8952
#define GRKIT_HOST_FOCUS_TABLE_WORDS 128
/* The AF of the camera (runtime/focus.h): the millisecond of the start of the
   AF that runs, or 0 while none runs. */
#define GRKIT_HOST_FOCUS_START 9464
/* The last AF lock: its number (0 before one), the millisecond of its end, the
   focus distance of the lens in mm, and a reserved word. */
#define GRKIT_HOST_FOCUS_LOCK 9468
#define GRKIT_HOST_FOCUS_LOCK_WORDS 4
/* AF to Snap (runtime/focus.h): the Snap distance in cm whose focus takes the
   lens distance of an AF lock, or 0; the number of that lock; and the distance
   in mm. */
#define GRKIT_HOST_FOCUS_SNAP 9484
#define GRKIT_HOST_FOCUS_SNAP_WORDS 3
/* The texts of the Snap distances of the focus settings (runtime/distance.h):
   for each Snap distance text, up to 7 UTF-16 units and a NUL. */
#define GRKIT_HOST_FOCUS_TEXT 9496
#define GRKIT_HOST_FOCUS_TEXT_WORDS 32
/* The focus distance in the live view (runtime/focus.h): bit 0 while GRKit is
   on and the focus mode is an AF mode, bit 1 while the live view shows the
   distance of the last AF lock (runtime/viewfinder.h), and bit 2 while GRKit
   was Off at the last apply of the focus settings. The App task writes them. */
#define GRKIT_HOST_FOCUS_SHOWN 9624
/* The AF log (runtime/focus.h): the number of entries written, then
   `FOCUS_LOG_ENTRIES` entries of `FOCUS_LOG_ENTRY` bytes, entry n at n %
   `FOCUS_LOG_ENTRIES`: the millisecond of the AF start, its duration in ms
   (u16), its result (u8: 0 failed, 1 locked), the tuning (u8: bit 0 Low-Light
   AF, bit 1 AF-C Fast), the lens distance in mm, and the entry number. */
#define GRKIT_HOST_FOCUS_LOG 9628
#define GRKIT_HOST_FOCUS_LOG_WORDS 129
/* Snap Dial (runtime/snap_dial.h): 1 while its adjustment is open, the
   distance of the dial in mm (all ones for Infinity, 0 without one), the Snap
   setting in cm that it stands for, 1 while Snap has it, 1 while the lens
   waits for it, 1 from a press of Up that it takes to the release, then the
   text descriptor and the text for the Snap setting Infinity. */
#define GRKIT_HOST_SNAP_DIAL 10144
#define GRKIT_HOST_SNAP_DIAL_WORDS 12
/* The camera that runs the core (`camera_model` of runtime/sdk/grkit.h): 0
   unknown, 1 GR III, 2 GR IIIx, 3 GR IV, 4 GR IV Monochrome. INSTALL writes
   it. */
#define GRKIT_HOST_CAMERA 10192
/* Consumer request ticket, 1..2147483647. Zero means no request. */
#define GRKIT_PERSIST_REQUEST 0
/* Producer publishes this ticket after all payload stores are visible. */
#define GRKIT_PERSIST_READY 4
/* Consumer releases the matching ticket after its final payload read. */
#define GRKIT_PERSIST_RELEASE 8
/* Content revision, initially 1. Temporary user-mode changes do not advance
   it. */
#define GRKIT_PERSIST_REVISION 12
/* Core state values. TONE is its stable 16-bit ImageTone code. */
#define GRKIT_PERSIST_CORE 16
#define GRKIT_PERSIST_CORE_WORDS 20
#define GRKIT_PERSIST_EFFECT_COUNT 96
/* Each effect: low 15 bits of code, base-9 Fn adjustments, Toning. */
#define GRKIT_PERSIST_EFFECTS 100
#define GRKIT_PERSIST_EFFECTS_WORDS 150
#define GRKIT_PERSIST_MODULE_COUNT 700
/* Each module setting: state ID, value. Zero values must persist too. */
#define GRKIT_PERSIST_MODULES 704
#define GRKIT_PERSIST_MODULES_WORDS 432
#define GRKIT_PERSIST_CORE_COUNT 20U
#define GRKIT_PERSIST_EFFECT_WORDS 3U
#define GRKIT_PERSIST_MODULE_WORDS 2U
#define GRKIT_PERSIST_SIZE 2432U
#define GRKIT_PERSIST_WORDS 608U

#define GRKIT_CONTROL_MAGIC 0
#define GRKIT_CONTROL_VERSION 4
#define GRKIT_CONTROL_CAPACITY 8
#define GRKIT_CONTROL_EPOCH 12
#define GRKIT_CONTROL_EPOCH_WORDS 4
#define GRKIT_CONTROL_STATE_CHANGES 28
#define GRKIT_CONTROL_DESCRIPTOR_PADDING 32
#define GRKIT_CONTROL_DESCRIPTOR_PADDING_WORDS 8
#define GRKIT_CONTROL_REQUEST 64
#define GRKIT_CONTROL_RELEASE 68
#define GRKIT_CONTROL_REQUEST_EPOCH 72
#define GRKIT_CONTROL_REQUEST_EPOCH_WORDS 4
#define GRKIT_CONTROL_COMMAND 88
#define GRKIT_CONTROL_LENGTH 92
#define GRKIT_CONTROL_CHECKSUM 96
/* CONTROL_SERVICE_RUNNING while the Wi-Fi service runs: the service writes it
   as it starts and clears it as it stops. The resident loader starts and stops
   the service with it and GRKIT_HOST_WLAN. */
#define GRKIT_CONTROL_SERVICE 100
#define GRKIT_CONTROL_PRODUCER_PADDING 104
#define GRKIT_CONTROL_PRODUCER_PADDING_WORDS 6
#define GRKIT_CONTROL_CLAIMED 128
#define GRKIT_CONTROL_READY 132
#define GRKIT_CONTROL_RESULT 136
#define GRKIT_CONTROL_RESPONSE_LENGTH 140
#define GRKIT_CONTROL_RESPONSE_CHECKSUM 144
#define GRKIT_CONTROL_CONSUMER_PADDING 148
#define GRKIT_CONTROL_CONSUMER_PADDING_WORDS 11
#define GRKIT_CONTROL_PAYLOAD 192
#define GRKIT_CONTROL_PAYLOAD_WORDS 512
#define GRKIT_CONTROL_RESPONSE 2240
#define GRKIT_CONTROL_RESPONSE_WORDS 512
#define GRKIT_CONTROL_SIZE 4288U
#define GRKIT_CONTROL_WORDS 1072U
#define GRKIT_CONTROL_MAGIC_VALUE 1196573489U
#define GRKIT_CONTROL_VERSION_VALUE 1U
#define GRKIT_CONTROL_PAYLOAD_BYTES 2048U
#define GRKIT_CONTROL_SEQUENCE_MAX 2147483647U
#define GRKIT_CONTROL_EMPTY 0U
#define GRKIT_CONTROL_ACCEPTED 1U
#define GRKIT_CONTROL_BAD_CONTEXT 16U
#define GRKIT_CONTROL_BAD_LENGTH 17U
#define GRKIT_CONTROL_BAD_DIGEST 18U
#define GRKIT_CONTROL_CHANGED 19U
#define GRKIT_CONTROL_UNSUPPORTED 20U
#define GRKIT_CONTROL_INVALID 21U
#define GRKIT_CONTROL_BUSY 22U
#define GRKIT_CONTROL_CLOSING 23U
#define GRKIT_CONTROL_ATTACH 1U
#define GRKIT_CONTROL_PING 2U
#define GRKIT_CONTROL_LOOKS_READ 3U
#define GRKIT_CONTROL_USE_CODE_MASK 32767U
#define GRKIT_CONTROL_USE_ORIGIN_SHIFT 16U
#define GRKIT_CONTROL_USE_ORIGIN_MASK 127U
#define GRKIT_CONTROL_USE_DIAL 8388608U
#define GRKIT_CONTROL_USE_NUMBER_SHIFT 24U
#define GRKIT_CONTROL_USE_NUMBER_MASK 15U
#define GRKIT_CONTROL_USE_NAMED 2147483648U
#define GRKIT_CONTROL_LOOK_TURN 4U
#define GRKIT_CONTROL_LOOKS_ORDER 5U
#define GRKIT_CONTROL_LOOKS_HEADER 16U
#define GRKIT_CONTROL_RECIPES_READ 6U
#define GRKIT_CONTROL_RECIPE_TURN 7U
#define GRKIT_CONTROL_RECIPES_ORDER 8U
#define GRKIT_CONTROL_RECIPE_RENAME 9U
#define GRKIT_CONTROL_RECIPE_DELETE 10U
#define GRKIT_CONTROL_RECIPE_APPLY 11U
#define GRKIT_CONTROL_RECIPE_UNDO 12U
#define GRKIT_CONTROL_RECIPE_ADD 13U
#define GRKIT_CONTROL_MODULES_READ 14U
#define GRKIT_CONTROL_MODULE_TEXTS 15U
#define GRKIT_CONTROL_MODULE_TILE 16U
#define GRKIT_CONTROL_MODULE_SET 17U
#define GRKIT_CONTROL_MODULES_ORDER 18U
#define GRKIT_CONTROL_SETTINGS_READ 19U
#define GRKIT_CONTROL_SETTINGS_SET 20U
#define GRKIT_CONTROL_MODULES_LAYOUT 21U
#define GRKIT_CONTROL_GOODBYE_CHECK 22U
#define GRKIT_CONTROL_LOOK_APPLY 23U
#define GRKIT_CONTROL_WIRELESS_READ 24U
#define GRKIT_CONTROL_WIRELESS_STATE 25U
#define GRKIT_CONTROL_WIRELESS_STATE_BYTES 28U
#define GRKIT_CONTROL_WIRELESS_SETTINGS 26U
#define GRKIT_CONTROL_WIRELESS_LIST 27U
#define GRKIT_CONTROL_WIRELESS_HEADER 76U
#define GRKIT_CONTROL_WIRELESS_SETTINGS_BYTES 272U
#define GRKIT_CONTROL_WIRELESS_LIST_HEADER 8U
#define GRKIT_WIRELESS_IDLE 0U
#define GRKIT_WIRELESS_SEARCHING 1U
#define GRKIT_WIRELESS_CONNECTING 2U
#define GRKIT_WIRELESS_SENDING 3U
#define GRKIT_WIRELESS_DONE 4U
#define GRKIT_WIRELESS_FAILED 5U
#define GRKIT_WIRELESS_LIST_AWAY 1U
#define GRKIT_WIRELESS_LIST_ENDED 2U
#define GRKIT_WIRELESS_DETAIL_NONE 0U
#define GRKIT_WIRELESS_DETAIL_PASSWORD 1U
#define GRKIT_WIRELESS_DETAIL_NETWORK 2U
#define GRKIT_WIRELESS_DETAIL_NO_RECEIVER 3U
#define GRKIT_WIRELESS_DETAIL_CHOOSE 4U
#define GRKIT_WIRELESS_DETAIL_DECLINED 5U
#define GRKIT_WIRELESS_DETAIL_ACCEPT 6U
#define GRKIT_WIRELESS_DETAIL_PROGRAM 7U
#define GRKIT_WIRELESS_DETAIL_BUSY 8U
#define GRKIT_WIRELESS_NOT_COUNTED 4294967295U
#define GRKIT_WIRELESS_PHOTO_BYTES 24U
#define GRKIT_WIRELESS_NAME_BYTES 36U
#define GRKIT_WIRELESS_FORMAT_JPEG 1U
#define GRKIT_WIRELESS_FORMAT_RAW 2U
#define GRKIT_WIRELESS_START 1U
#define GRKIT_WIRELESS_STOP 2U
#define GRKIT_WIRELESS_SCAN 3U
#define GRKIT_WIRELESS_FIND 4U
#define GRKIT_WIRELESS_COUNT 5U
#define GRKIT_WIRELESS_NETWORK 0U
#define GRKIT_WIRELESS_PASSWORD 1U
#define GRKIT_WIRELESS_RECEIVER 2U
#define GRKIT_WIRELESS_METHOD 3U
#define GRKIT_WIRELESS_FIELDS 4U
#define GRKIT_WIRELESS_TEXT_BYTES 68U
#define GRKIT_WIRELESS_LIST_NETWORKS 0U
#define GRKIT_WIRELESS_LIST_RECEIVERS 1U
#define GRKIT_WIRELESS_NETWORKS 12U
#define GRKIT_WIRELESS_RECEIVERS 6U
#define GRKIT_CONTROL_SETTING_START 0U
#define GRKIT_CONTROL_SETTING_RAW 1U
#define GRKIT_CONTROL_SETTING_UNIT 2U
#define GRKIT_CONTROL_SETTING_BATTERY 3U
#define GRKIT_CONTROL_SETTING_BATTERY_PERCENT 4U
#define GRKIT_CONTROL_SETTING_PLAYBACK_INFO 5U
#define GRKIT_CONTROL_SETTING_GOODBYE 6U
#define GRKIT_CONTROL_SETTING_GOODBYE_TEXT 7U
#define GRKIT_CONTROL_SETTING_FOLLOW_FILM 8U
#define GRKIT_CONTROL_SETTING_EXPOSURE_PREVIEW 9U
#define GRKIT_CONTROL_SETTING_LOW_LIGHT_AF 10U
#define GRKIT_CONTROL_SETTING_AFC_FAST 11U
#define GRKIT_CONTROL_SETTING_AF_TO_SNAP 12U
#define GRKIT_CONTROL_SETTING_SNAP_DISTANCES 13U
#define GRKIT_CONTROL_SETTING_SNAP_DIAL 14U
#define GRKIT_CONTROL_SETTINGS 15U
#define GRKIT_CONTROL_SETTING_NONE 4294967295U
#define GRKIT_CONTROL_MODULES_HEADER 24U
#define GRKIT_CONTROL_MODULE_ENTRY 20U
#define GRKIT_CONTROL_MODULE_NAME_AT 4U
#define GRKIT_CONTROL_MODULE_NAME_BYTES 8U
#define GRKIT_CONTROL_MODULE_HIDDEN_AT 12U
#define GRKIT_CONTROL_MODULE_SIZES_AT 16U
#define GRKIT_CONTROL_MODULE_TEXTS_HEADER 8U
#define GRKIT_CONTROL_MODULE_TEXTS_END 4294967295U
#define GRKIT_CONTROL_MODULE_TEXT_UNITS 120U
#define GRKIT_CONTROL_MODULE_RECORD_MODULE 0U
#define GRKIT_CONTROL_MODULE_RECORD_GROUP 1U
#define GRKIT_CONTROL_MODULE_RECORD_SETTING 2U
#define GRKIT_CONTROL_MODULE_RECORD_VALUE 3U
#define GRKIT_CONTROL_MODULE_MANAGED_MASK 255U
#define GRKIT_CONTROL_MODULE_MANAGED_LOOKS 1U
#define GRKIT_CONTROL_MODULE_MANAGED_RECIPES 2U
#define GRKIT_CONTROL_MODULE_HAS_OPTIONS 256U
#define GRKIT_CONTROL_MODULE_ORDERED 512U
#define GRKIT_CONTROL_MODULE_KEY_HANDLE 1073741824U
#define GRKIT_CONTROL_MODULE_STATUS_SHIFT 8U
#define GRKIT_CONTROL_MODULE_STATUS_MASK 3U
#define GRKIT_CONTROL_MODULE_RUNNING 0U
#define GRKIT_CONTROL_MODULE_STOPPED 1U
#define GRKIT_CONTROL_MODULE_SAFE 2U
#define GRKIT_CONTROL_MODULE_FAILED 3U
#define GRKIT_CONTROL_MODULE_PLACE_SHIFT 10U
#define GRKIT_CONTROL_MODULE_PLACE_MASK 3U
#define GRKIT_CONTROL_MODULE_TOOLBAR 0U
#define GRKIT_CONTROL_MODULE_ROOT 1U
#define GRKIT_CONTROL_MODULE_HIDDEN 2U
#define GRKIT_CONTROL_MODULE_ORDERABLE 4096U
#define GRKIT_CONTROL_MODULE_ENABLED 8192U
#define GRKIT_CONTROL_MODULE_PLACEABLE 16384U
#define GRKIT_CONTROL_MODULE_SET_ENABLED 1U
#define GRKIT_CONTROL_MODULE_SET_HIDDEN 2U
#define GRKIT_CONTROL_MODULE_SET_ORDER 4U
#define GRKIT_CONTROL_RECIPES_HEADER 32U
#define GRKIT_CONTROL_RECIPE_ENTRY 44U
#define GRKIT_CONTROL_RECIPES_PAGE 32U
#define GRKIT_CONTROL_RECIPE_NONE 4294967295U
#define GRKIT_CONTROL_LOOK_ENTRY 12U
#define GRKIT_CONTROL_REQUEST_SIZE 2064U

/* The capabilities of the core (grkit_core::capabilities): the handle of each
   CORE setting, and for each handle in order, its header word and its number
   of values. CORE.TONE has neither: its value is the active record, and the
   effects give its number of values (runtime/tone.h). */
#define GRKIT_CORE_SETTING_BASE 0x100U
#define GRKIT_CORE_SETTING_COUNT 23U
#define GRKIT_CORE_TONE 0x100U
#define GRKIT_CORE_TONE_VALUES 0U
#define GRKIT_CORE_TONE_BIT 0x1
#define GRKIT_CORE_ASPECT 0x101U
#define GRKIT_CORE_ASPECT_VALUES 9U
#define GRKIT_CORE_ASPECT_BIT 0x2
#define GRKIT_CORE_GRAIN 0x102U
#define GRKIT_CORE_GRAIN_VALUES 5U
#define GRKIT_CORE_GRAIN_BIT 0x4
#define GRKIT_CORE_GRAIN_SIZE 0x103U
#define GRKIT_CORE_GRAIN_SIZE_VALUES 4U
#define GRKIT_CORE_GRAIN_SIZE_BIT 0x8
#define GRKIT_CORE_ASPECT_MODE 0x104U
#define GRKIT_CORE_ASPECT_MODE_VALUES 2U
#define GRKIT_CORE_ASPECT_MODE_BIT 0x10
#define GRKIT_CORE_ADJ 0x105U
#define GRKIT_CORE_ADJ_VALUES 6U
#define GRKIT_CORE_ADJ_BIT 0x20
#define GRKIT_CORE_ADJ_MODULE 0x106U
#define GRKIT_CORE_ADJ_MODULE_VALUES 22U
#define GRKIT_CORE_ADJ_MODULE_BIT 0x40
#define GRKIT_CORE_CROP 0x107U
#define GRKIT_CORE_CROP_VALUES 5U
#define GRKIT_CORE_CROP_BIT 0x80
#define GRKIT_CORE_CROP_MODE 0x108U
#define GRKIT_CORE_CROP_MODE_VALUES 3U
#define GRKIT_CORE_CROP_MODE_BIT 0x100
#define GRKIT_CORE_BORDER 0x109U
#define GRKIT_CORE_BORDER_VALUES 4U
#define GRKIT_CORE_BORDER_BIT 0x200
#define GRKIT_CORE_BORDER_COLOR 0x10aU
#define GRKIT_CORE_BORDER_COLOR_VALUES 2U
#define GRKIT_CORE_BORDER_COLOR_BIT 0x400
#define GRKIT_CORE_BORDER_FIT 0x10bU
#define GRKIT_CORE_BORDER_FIT_VALUES 3U
#define GRKIT_CORE_BORDER_FIT_BIT 0x800
#define GRKIT_CORE_FLASH_COMP 0x10cU
#define GRKIT_CORE_FLASH_COMP_VALUES 10U
#define GRKIT_CORE_FLASH_COMP_BIT 0x1000
#define GRKIT_CORE_FLASH_MODE 0x10dU
#define GRKIT_CORE_FLASH_MODE_VALUES 2U
#define GRKIT_CORE_FLASH_MODE_BIT 0x2000
#define GRKIT_CORE_FLASH_AMBIENT 0x10eU
#define GRKIT_CORE_FLASH_AMBIENT_VALUES 4U
#define GRKIT_CORE_FLASH_AMBIENT_BIT 0x4000
#define GRKIT_CORE_FLASH_SLOWEST 0x10fU
#define GRKIT_CORE_FLASH_SLOWEST_VALUES 8U
#define GRKIT_CORE_FLASH_SLOWEST_BIT 0x8000
#define GRKIT_CORE_FLASH_POWER 0x110U
#define GRKIT_CORE_FLASH_POWER_VALUES 2U
#define GRKIT_CORE_FLASH_POWER_BIT 0x10000
#define GRKIT_CORE_FLASH_GN 0x111U
#define GRKIT_CORE_FLASH_GN_VALUES 14U
#define GRKIT_CORE_FLASH_GN_BIT 0x20000
#define GRKIT_CORE_FLASH_SYNC 0x112U
#define GRKIT_CORE_FLASH_SYNC_VALUES 2U
#define GRKIT_CORE_FLASH_SYNC_BIT 0x40000
#define GRKIT_CORE_FLASH_OUTPUT 0x113U
#define GRKIT_CORE_FLASH_OUTPUT_VALUES 7U
#define GRKIT_CORE_FLASH_OUTPUT_BIT 0x80000
#define GRKIT_CORE_FLASH_RANGE 0x114U
#define GRKIT_CORE_FLASH_RANGE_VALUES 3U
#define GRKIT_CORE_FLASH_RANGE_BIT 0x100000
#define GRKIT_CORE_RECIPE 0x115U
#define GRKIT_CORE_RECIPE_VALUES 0U
#define GRKIT_CORE_RECIPE_BIT 0x200000
#define GRKIT_CORE_WIRELESS 0x116U
#define GRKIT_CORE_WIRELESS_VALUES 0U
#define GRKIT_CORE_WIRELESS_BIT 0x400000
#define GRKIT_CORE_SETTING_WORDS 0,212,48,244,1144,260,192,1212,1216,1256,1260,1264,1268,1272,1276,1280,1284,1288,1296,1292,1308,0,0
#define GRKIT_CORE_SETTING_VALUES 0,9,5,4,2,6,22,5,3,4,2,3,10,2,4,8,2,14,2,7,3,0,0
/* The bits of the CORE settings that the core sets
   (capabilities::State::Live): no page shows them, and the sets of the mode
   dial do not keep them. */
#define GRKIT_CORE_LIVE_BITS 0x100000U
/* The state file ID of each CORE setting that has a header word, or 0
   (grkit_core::runtime::state_key_id). */
#define GRKIT_CORE_SETTING_IDS 0U,484706023U,790270076U,977751003U,826089556U,458876999U,697053196U,660632122U,618415657U,862826181U,360900158U,233827622U,609169099U,346689626U,34171261U,112067390U,514337793U,672064233U,809375371U,452306399U,0U,0U,0U
/* The XMP packet of a photo (grkit_core::photo_xmp, runtime/photo_xmp.h): its
   namespace, and each setting that changes the picture: its state file ID, its
   core handle or 0, and its property. */
#define GRKIT_PHOTO_XMP_NAMESPACE "https://grkit.app/ns/1.0/"
#define GRKIT_PHOTO_XMP_SETTINGS {790270076U,0x102U,"Grain"},{977751003U,0x103U,"GrainSize"},{71558068U,0x0U,"Dust"},{73603892U,0x0U,"Bloom"},{979977653U,0x0U,"Halation"},{208924775U,0x0U,"HalationColor"},{649956955U,0x0U,"HalationSize"},{183353114U,0x0U,"Softness"},{862826181U,0x109U,"Border"},{360900158U,0x10aU,"BorderColor"},{233827622U,0x10bU,"BorderFit"},{484706023U,0x101U,"Framing"},{660632122U,0x107U,"Crop"},{157666443U,0x0U,"DateImprint"},{247126882U,0x0U,"DateLook"},{330071171U,0x0U,"DatePosition"},{609169099U,0x10cU,"FlashCompensation"},{346689626U,0x10dU,"FlashExposure"},{34171261U,0x10eU,"FlashBackground"},{112067390U,0x10fU,"FlashSlowestShutter"},{672064233U,0x111U,"FlashGuideNumber"},{452306399U,0x113U,"FlashOutput"},{809375371U,0x112U,"FlashSync"}

/* An Image Control record. The records follow the header. */
#define GRKIT_RECORD_SIZE 0x1100
/* The native processing record: a prefix, then the tone curves. */
#define GRKIT_RECORD_COEFFICIENTS 0x54
/* UTF-16 effect name with its NUL. */
#define GRKIT_RECORD_NAME 0x668
/* Bit 0 while the record renders monochrome, which the processing and the
   picture hooks read; bit 1 for a monochrome effect, which keeps it while
   Partial Color renders it in color (`keep_color`); bit 2 for a Solarized look
   (GRKIT_SOLARIZED_PREFIX), which takes only the Fn adjustments of
   GRKIT_SOLARIZED_FN. */
#define GRKIT_RECORD_MONOCHROME 0x690
/* Address of the effect icon. */
#define GRKIT_RECORD_ICON 0x694
/* Effect ID with its NUL. */
#define GRKIT_RECORD_ID 0x698
/* u16 ImageTone code recorded in photos: 0x8000 | hash of the effect ID. */
#define GRKIT_RECORD_CODE 0x6f8
/* GRF extension, zero for an effect without features. */
#define GRKIT_RECORD_FEATURES 0x700
/* i16[9] signed Q13 RGB matrix after the tone curves, applied through the
   YCbCr matrix. */
#define GRKIT_RECORD_POST 0x704
/* Selective color for recorded pictures: i16 cos and sin of the target hue
   (Q12), u16 inner and outer tangents toward smaller hue angles, then toward
   larger ones (Q8), and u8 chroma gate c0 and c1. */
#define GRKIT_RECORD_SELECTIVE 0x716
/* The film of the effect (feature 128), as the GRF holds it: u8 flags
   (GRKIT_FILM_*), a zero byte, and the u16 exposure index. Zero for an effect
   without a film. Bytes 0x728..0x72a are reserved and zero. */
#define GRKIT_RECORD_FILM 0x724
/* The grain that this effect has by itself: 0 none, 1 the Rough grain of GR IV
   firmware (other cameras give 2), or 2 strong grain of medium size while the
   Grain module is Off. INSTALL sets it from the effect ID. It is the last
   reserved byte of a GRF. */
#define GRKIT_RECORD_LOOK_GRAIN 0x72b
/* Fn adjustments of the effect: saturation, hue, high/low key, contrast,
   highlight contrast, shadow contrast, sharpness, shading, clarity. Each byte
   is (native value - 4) mod 9, so zero is neutral. A native value is 0..8, and
   4 is neutral. */
#define GRKIT_RECORD_PARAMETERS 0x72c
/* The default of each Fn adjustment, in the order of RECORD_PARAMETERS:
   (default - 4) mod 9 of a native value 0..8, from the Fn defaults of the
   effect (feature 64), else zero. An adjustment's native value is (stored +
   default + 4) mod 9, so a stored zero is the default. */
#define GRKIT_RECORD_FN_DEFAULTS 0x735
/* The Toning of a native look whose red or blue curve differs from green, as a
   stored Fn byte: (shown value) mod 9, -4..4, 0 the look's own toning. The
   curves of the record hold the toned curves. A monochrome effect has no
   Toning, and the byte holds its kept color (`keep_color::COLORS`, 0 Off). */
#define GRKIT_RECORD_TONING 0x73e
/* 1 + the slot of the look's own red and blue curves in the tail
   (`TONE_CURVES`), or 0 for an effect without Toning. */
#define GRKIT_RECORD_TONE_SLOT 0x73f
/* The MultiAxial parameter set that INSTALL expands from the hue sectors of
   the GRF (feature 8): the address of the set at +0, the address of the
   highlight-correction set at +4, the set (six pointers) at +8, the bounds at
   +0x20, the bank selectors at +0x40, the matrix header at +0x58, the control
   fields at +0x6c, 60 3x3 i32 Q10 matrices at +0x98, the highlight-correction
   set at +0x908, and its control fields at +0x920. Zero without hue sectors. */
#define GRKIT_RECORD_MULTIAXIAL 0x740
/* Partial Color of a monochrome effect: the Q13 gray row of the GRF (i16[3]),
   which INSTALL writes (`runtime/keep_color.h`). Zero for a color effect. */
#define GRKIT_RECORD_KEEP_COLOR 0x10c0
/* The R, G, and B tone curves in the coefficients: 256 14-bit samples each,
   GRKIT_RECORD_CURVE_SIZE bytes apart. */
#define GRKIT_RECORD_CURVES 0x68
#define GRKIT_RECORD_CURVE_SIZE 0x200
/* The Solarized looks of GR IV Monochrome (grkit_core::gr4_looks): the start
   of their effect IDs, and the Fn adjustments that they take as bits of their
   GRKIT_RECORD_PARAMETERS index. Their native type has no others, so the
   others stay neutral. */
#define GRKIT_SOLARIZED_PREFIX "gr4-mono-solarized-"
#define GRKIT_SOLARIZED_FN 0x144U
/* Partial Color of a monochrome effect (grkit_core::keep_color): the count of
   colors with Off, the count of its looks and the index of each in
   NATIVE_TYPE_CODES, the label of each color on the parameter page, and the
   selective color bytes of each color after Off. Then the rows of the bank of
   the MultiAxial stage that removes chroma (Q10), which shows the kept color
   in the live view (runtime/keep_color.h). */
#define GRKIT_KEEP_COLORS 7U
#define GRKIT_KEEP_COLOR_LOOKS 3U
#define GRKIT_KEEP_COLOR_LOOK_TYPES {0U,1U,7U}
#define GRKIT_KEEP_COLOR_LABELS "--","R","O","Y","G","B","P"
#define GRKIT_KEEP_COLOR_SELECTIVE {0x0d,0xfe,0xe1,0x0f,0x29,0x00,0x62,0x00,0x1f,0x00,0x58,0x00,0x01,0x05,0xb7,0xf5,0x42,0x0c,0x40,0x00,0x7d,0x00,0x32,0x00,0x6d,0x00,0x01,0x05,0xdf,0xf0,0x36,0x05,0x29,0x00,0x62,0x00,0x2d,0x00,0x67,0x00,0x01,0x05,0x7d,0xf8,0xdf,0xf1,0x09,0x01,0x9a,0x01,0x00,0x01,0x8a,0x01,0x01,0x05,0x92,0x0d,0x85,0xf7,0x67,0x00,0xad,0x00,0x62,0x00,0xa6,0x00,0x14,0x3c,0xd6,0x0e,0xfe,0x05,0x72,0x00,0xba,0x00,0x94,0x00,0xd7,0x00,0x01,0x05}
#define GRKIT_KEEP_COLOR_ADJUST {5385,-1080,-209,-554,4859,-209,-554,-1080,5730,5385,-1080,-209,-554,4859,-209,-554,-1080,5730,5639,-939,-604,-766,4884,-22,-134,-1584,5814,5528,-1200,-232,-616,4944,-232,-616,-1200,5912,4669,-480,-93,-246,4435,-93,-246,-480,4822,3666,360,70,185,3842,70,185,360,3551}
#define GRKIT_KEEP_COLOR_DESATURATE {308,600,116}
/* A GRFX0001 effect file has GRKIT_GRF_SIZE bytes, or GRKIT_GRF_MAX_SIZE with
   hue levels (feature 16). Each byte that no field holds is zero. */
#define GRKIT_GRF_SIZE 8192U
#define GRKIT_GRF_MAX_SIZE 8704U
/* The magic `GRFX0001`. */
#define GRKIT_GRF_MAGIC 0U
#define GRKIT_GRF_MAGIC_SIZE 8U
/* u32 size of the file. */
#define GRKIT_GRF_BYTES 8U
#define GRKIT_GRF_BYTES_SIZE 4U
/* u32 CRC-32 of the file, which reads these bytes as zero. */
#define GRKIT_GRF_CRC 12U
#define GRKIT_GRF_CRC_SIZE 4U
/* The effect ID: NUL-terminated and zero-padded. */
#define GRKIT_GRF_ID 16U
#define GRKIT_GRF_ID_SIZE 32U
/* The effect name: NUL-terminated and zero-padded ASCII. */
#define GRKIT_GRF_NAME 48U
#define GRKIT_GRF_NAME_SIZE 32U
/* u32 flags: 1 for a monochrome effect. */
#define GRKIT_GRF_FLAGS 80U
#define GRKIT_GRF_FLAGS_SIZE 4U
/* u32 extension features (GRKIT_FEATURE_*), zero without the extension. */
#define GRKIT_GRF_FEATURES 84U
#define GRKIT_GRF_FEATURES_SIZE 4U
/* i16[9] signed Q13 RGB matrix after the tone curves (feature 1). */
#define GRKIT_GRF_POST 88U
#define GRKIT_GRF_POST_SIZE 18U
/* Selective color (feature 2): i16 cos and sin of the target hue, four u16
   tangents, and two u8 chroma limits. */
#define GRKIT_GRF_SELECTIVE 106U
#define GRKIT_GRF_SELECTIVE_SIZE 14U
/* The film (feature 128): u8 flags (GRKIT_FILM_*), a zero byte, and the u16
   exposure index. */
#define GRKIT_GRF_FILM 120U
#define GRKIT_GRF_FILM_SIZE 4U
/* Reserved and zero. */
#define GRKIT_GRF_RESERVED 124U
#define GRKIT_GRF_RESERVED_SIZE 4U
/* i16[9] signed Q13 color matrix. */
#define GRKIT_GRF_MATRIX 128U
#define GRKIT_GRF_MATRIX_SIZE 18U
/* Zero. */
#define GRKIT_GRF_PADDING 146U
#define GRKIT_GRF_PADDING_SIZE 2U
/* The R, G, and B tone curves: 256 14-bit u16 samples each. */
#define GRKIT_GRF_CURVES 148U
#define GRKIT_GRF_CURVES_SIZE 1536U
/* The 40 x 40 RGBA8 icon, with binary alpha. */
#define GRKIT_GRF_ICON 1684U
#define GRKIT_GRF_ICON_SIZE 6400U
/* Hue sectors of feature 8: 11 x 6 i8 coefficients (GRKIT_HUE_MATRICES bytes),
   then the u16 control fields 10..20 of the weight curve. */
#define GRKIT_GRF_HUE 8084U
#define GRKIT_GRF_HUE_SIZE 88U
#define GRKIT_GRF_ID_MAX 31U
#define GRKIT_GRF_NAME_MAX 16U
/* A GRKR0001 recipe library has GRKIT_RCP_HEADER_SIZE bytes, then
   GRKIT_RCP_RECORD_SIZE bytes for each of at most GRKIT_RCP_MAX recipes. */
#define GRKIT_RCP_HEADER_SIZE 32U
#define GRKIT_RCP_RECORD_SIZE 64U
#define GRKIT_RCP_MAX 64U
#define GRKIT_RCP_NAME_UNITS 16U
/* The family byte of a record: the camera line whose INSTALL imports it. */
#define GRKIT_RCP_FAMILY_GR3 1U
#define GRKIT_RCP_FAMILY_GR4 2U
#define GRKIT_RCP_FAMILY_GR4_MONOCHROME 3U
/* The magic `GRKR0001`. */
#define GRKIT_RCP_MAGIC 0U
/* u32 size of the file. */
#define GRKIT_RCP_BYTES 8U
/* u32 CRC-32 of the file, which reads these bytes as zero. */
#define GRKIT_RCP_CRC 12U
/* u32 number of recipes. */
#define GRKIT_RCP_COUNT 16U
/* The name: UTF-16LE units, zero-padded, without a NUL at 16 units. */
#define GRKIT_RCP_RECORD_NAME 0U
/* The RECIPE_WORDS words of the recipe (runtime/recipes.h). */
#define GRKIT_RCP_RECORD_WORDS 32U
/* u8 family: 1 GR III, 2 GR IV, 3 GR IV Monochrome. */
#define GRKIT_RCP_RECORD_FAMILY 56U
#define GRKIT_FEATURE_POST 1U
#define GRKIT_FEATURE_SELECTIVE 2U
#define GRKIT_FEATURE_HUE 8U
#define GRKIT_FEATURE_HUE_LEVELS 16U
#define GRKIT_FEATURE_NATIVE_LOOK 32U
#define GRKIT_FEATURE_FN_DEFAULTS 64U
#define GRKIT_FEATURE_FILM 128U
/* The flags of the film of feature 128 (grkit_core::film), and the largest
   exposure index. The smallest is 1. */
#define GRKIT_FILM_POSITIVE 1U
#define GRKIT_FILM_CINE 2U
#define GRKIT_FILM_WEAK_ANTIHALATION 4U
#define GRKIT_FILM_ISO_MAX 12800U
/* The default Fn adjustments of feature 64: 9 i8 (-4..4) in the order of
   GRKIT_RECORD_PARAMETERS, in a file of GRKIT_GRF_MAX_SIZE bytes. */
#define GRKIT_GRF_FN_DEFAULTS 8624U
#define GRKIT_GRF_FN_DEFAULTS_END 8633U
#define GRKIT_HUE_SIZE 88U
#define GRKIT_HUE_MATRICES 66U
/* Hue levels of feature 16: the sectors of levels 1 to 3 after the first
   GRKIT_GRF_SIZE bytes. */
#define GRKIT_HUE_LEVEL_OFFSET 8192U
#define GRKIT_HUE_LEVEL_SIZE 198U
/* The fixed breakpoints of the weight curve, control fields 18..20. */
#define GRKIT_HUE_BORDERS { 164, 655, 4095 }
/* The quadrant bounds and the bank of each segment: 11 equal sectors, sector k
   in bank k + 1. */
#define GRKIT_HUE_BOUNDS { 1490, 745, 0, 0, 1304, 559, 0, 0, 1862, 1118, 373, 0, 1676, 931, 187, 0 }
#define GRKIT_HUE_SELECTORS { 3, 2, 1, 0, 0, 11, 10, 9, 0, 0, 9, 8, 7, 6, 0, 6, 5, 4, 3, 0 }
/* Control fields 1..8 that spread the levels, and those for a capture with
   highlight correction, which halves the stage's input. */
#define GRKIT_HUE_LEVEL_CONTROL { 656, 656, 656, 586, 150, 650, 1150, 1650 }
#define GRKIT_HUE_LEVEL_CONTROL_HALVED { 1312, 1312, 1312, 1172, 75, 325, 575, 825 }
/* A native look (feature 32, grkit_core::native_look): 16 u16 bounds, 20 u8
   bank selectors, 21 u16 control fields, and 5 u16 level gains from
   GRKIT_GRF_HUE; and 12 x 6 i16 level-0 coefficients and 4 x 12 x 6 i8
   corrections of levels 1 to 4 from GRKIT_GRF_SIZE. */
#define GRKIT_NATIVE_BOUNDS 8084U
#define GRKIT_NATIVE_SELECTORS 8116U
#define GRKIT_NATIVE_CONTROL 8136U
#define GRKIT_NATIVE_GAINS 8178U
#define GRKIT_NATIVE_HEAD_END 8188U
#define GRKIT_NATIVE_MATRICES 8192U
#define GRKIT_NATIVE_CORRECTIONS 8336U
#define GRKIT_NATIVE_END 8624U
/* The plan that SCAN writes: this header, the GRF file of each installed
   effect, then an entry of GRKIT_PLANNED_EFFECT_SIZE bytes for each listed
   effect. */
#define GRKIT_PLAN_HEADER_SIZE 40
#define GRKIT_PLAN_MAGIC_VALUE 0x314d5247
#define GRKIT_PLAN_SAFE 1U
#define GRKIT_PLAN_PROFILE 2U
/* GRKIT_PLAN_MAGIC_VALUE. */
#define GRKIT_PLAN_MAGIC 0
/* Number of installed effects. */
#define GRKIT_PLAN_COUNT 4
/* Words of the registry array: the private header and the records. */
#define GRKIT_PLAN_HEADER_WORDS 8
/* Number of icon chunk arrays. */
#define GRKIT_PLAN_ICON_CHUNKS 12
/* Bytes of the plan. */
#define GRKIT_PLAN_SIZE 16
/* Words of the module array, or 0 without modules. */
#define GRKIT_PLAN_MODULE_WORDS 20
/* Artwork tiles of the usable modules. */
#define GRKIT_PLAN_MODULE_TILES 24
/* GRKIT_PLAN_SAFE and GRKIT_PLAN_PROFILE. */
#define GRKIT_PLAN_MODES 28
/* Effect files past the listed ones. */
#define GRKIT_PLAN_OVERFLOW 32
/* Number of listed effects. */
#define GRKIT_PLAN_LISTED 36
#define GRKIT_PLANNED_EFFECT_SIZE 92
/* The head of its GRF file, which holds its ID and name. */
#define GRKIT_PLANNED_HEAD 0
#define GRKIT_PLANNED_HEAD_WORDS 16
/* Its file name with its NUL. */
#define GRKIT_PLANNED_FILE 64
#define GRKIT_PLANNED_FILE_WORDS 4
/* Its status at this start (runtime/effects.h). */
#define GRKIT_PLANNED_STATUS 80
/* Its choice in the GRKit tab of MENU. */
#define GRKIT_PLANNED_CHOICE 84
/* Its record, or EFFECTS_NO_RECORD. */
#define GRKIT_PLANNED_RECORD 88
/* The longest menu string, with its NUL: an Image Control summary is a prefix
   and a 16-character effect name. */
#define GRKIT_SUMMARY_UNITS 32

/* Picture scratch after the records: the date stamp core and halo masks, then
   the shot ring. */
#define GRKIT_PICTURE_MASKS 141376
/* Shot ring: the record of each recent non-live-view parameter build, keyed by
   its shot settings pointer, which the maker-note setter (+0x18) and the JPEG
   encode configuration (+0x34) also hold. A later shot can start processing
   before an earlier one is written, so a single "last build" word is not
   enough. Word 0 counts the writes, and word 1 (GRKIT_SHOT_LAST_TURNS) holds
   the turns of the last shot with a known posture. Entry n is at
   GRKIT_SHOT_ENTRY + GRKIT_SHOT_STRIDE n and holds the key at GRKIT_SHOT_KEY,
   the record at GRKIT_SHOT_RECORD, the posture of the electronic level at
   GRKIT_SHOT_POSTURE, the effective capture crop at GRKIT_SHOT_FRAME_CROP, the
   border at GRKIT_SHOT_BORDER, and the angles of the level at GRKIT_SHOT_ROLL
   and GRKIT_SHOT_PITCH, or GRKIT_SHOT_NO_ANGLE (runtime/processing.h). */
#define GRKIT_SHOT_RING 141376
#define GRKIT_SHOT_ENTRIES 8
#define GRKIT_SHOT_ENTRY 8
#define GRKIT_SHOT_STRIDE 32
#define GRKIT_SHOT_KEY 0
#define GRKIT_SHOT_RECORD 4
#define GRKIT_SHOT_POSTURE 8
#define GRKIT_SHOT_FRAME_CROP 12
#define GRKIT_SHOT_BORDER 16
#define GRKIT_SHOT_ROLL 20
#define GRKIT_SHOT_PITCH 24
#define GRKIT_SHOT_NO_ANGLE 2147483647
#define GRKIT_SHOT_LAST_TURNS 4
#define GRKIT_CANVAS_TABLE 141640
#define GRKIT_CANVAS_ENTRIES 4
#define GRKIT_CANVAS_ENTRY_SIZE 80
#define GRKIT_PICTURE_SCRATCH 141960

/* The layout of GrkitShot (runtime/sdk/grkit.h) that picture_shot fills:
   its size in bytes, the byte offset of each field, and the bits of
   `known`. tests/runtime/layout_contract.c checks them against the SDK. */
#define GRKIT_SHOT_INFO_BYTES 56
#define GRKIT_SHOT_INFO_SIZE 0
#define GRKIT_SHOT_INFO_KNOWN 4
#define GRKIT_SHOT_INFO_AV 8
#define GRKIT_SHOT_INFO_TV 12
#define GRKIT_SHOT_INFO_SV 16
#define GRKIT_SHOT_INFO_SCENE_EV 20
#define GRKIT_SHOT_INFO_COMPENSATION 24
#define GRKIT_SHOT_INFO_EXPOSURE_US 28
#define GRKIT_SHOT_INFO_F_NUMBER 32
#define GRKIT_SHOT_INFO_ISO 34
#define GRKIT_SHOT_INFO_FOCAL 36
#define GRKIT_SHOT_INFO_FOCAL_35MM 38
#define GRKIT_SHOT_INFO_PROGRAM 40
#define GRKIT_SHOT_INFO_METERING 41
#define GRKIT_SHOT_INFO_FLASH 42
#define GRKIT_SHOT_INFO_TAKEN 44
#define GRKIT_SHOT_INFO_ROLL 52
#define GRKIT_SHOT_INFO_PITCH 54
#define GRKIT_SHOT_INFO_KNOWN_EXPOSURE 1
#define GRKIT_SHOT_INFO_KNOWN_COMPENSATION 2
#define GRKIT_SHOT_INFO_KNOWN_FOCAL 4
#define GRKIT_SHOT_INFO_KNOWN_TAKEN 8
#define GRKIT_SHOT_INFO_KNOWN_FLASH 16
#define GRKIT_SHOT_INFO_KNOWN_PROGRAM 32
#define GRKIT_SHOT_INFO_KNOWN_METERING 64
#define GRKIT_SHOT_INFO_KNOWN_LEVEL 128
#define GRKIT_SHOT_INFO_KNOWN_ALL 255

/* Menu text after the picture scratch, in each menu language: 0 English, 1
   Simplified Chinese, 2 Traditional Chinese, 3 Japanese, 4 Korean, 5 Spanish.
   The installer copies the label table of the build to offset 0: for each
   language, GRKIT_TEXT_STRINGS u16 byte offsets from the text start, then
   NUL-terminated UTF-16 strings. At GRKIT_TEXT_SUMMARY, the installer writes
   the Image Control summary of each record in each language,
   GRKIT_SUMMARY_UNITS units each, language-major. */
#define GRKIT_TEXT_SIZE 40192
/* Live-view labels after the menu text. The installer copies the label table
   of the build (grkit_core::artwork::overlay_labels): the labels, then the
   glyphs from GRKIT_GLYPH_FIRST. For entry n, a u16 width, a u16 height, and
   the u32 offset of its pixels from the table start at 8 n. Each pixel is one
   byte of text coverage, row by row. */
#define GRKIT_LABELS_SIZE 88576
/* The profile table after the labels (runtime/profile.h). For each of the
   first GRKIT_PROFILE_MODULES listed modules, at GRKIT_PROFILE_MODULE_SIZE n:
   its code start, its code end, and GRKIT_PROFILE_NAME_BYTES ASCII bytes of
   its name. At GRKIT_PROFILE_SLOTS, GRKIT_PROFILE_SLOT_COUNT slots of
   GRKIT_PROFILE_SLOT_SIZE bytes: calls, cycles, and the cycles of the largest
   call. The core points come first, then GRKIT_PROFILE_KINDS slots for each of
   those modules. */
#define GRKIT_PROFILE 141960
#define GRKIT_PROFILE_SIZE 2968
#define GRKIT_PROFILE_LOG 916
#define GRKIT_PROFILE_LOG_HEADER 4
#define GRKIT_PROFILE_LOG_LINES 32
#define GRKIT_PROFILE_LOG_TEXT 56
#define GRKIT_PROFILE_LOG_LINE_SIZE 64
#define GRKIT_PROFILE_MODULES 16
#define GRKIT_PROFILE_MODULE_SIZE 16
#define GRKIT_PROFILE_NAME_BYTES 8
#define GRKIT_PROFILE_SLOTS 256
#define GRKIT_PROFILE_SLOT_SIZE 12
#define GRKIT_PROFILE_SLOT_COUNT 55
#define GRKIT_PROFILE_MODULE_BASE 7
#define GRKIT_PROFILE_KINDS 3
#define GRKIT_PROFILE_FRAME_BIND 0
#define GRKIT_PROFILE_FRAME_PREPARE 1
#define GRKIT_PROFILE_FRAME_PAINT 2
#define GRKIT_PROFILE_PICTURE_POST 3
#define GRKIT_PROFILE_PICTURE_ENCODE 4
#define GRKIT_PROFILE_MENU_ICON 5
#define GRKIT_PROFILE_PICTURE_GRAIN 6
#define GRKIT_PROFILE_PAINT 0
#define GRKIT_PROFILE_FILTER 1
#define GRKIT_PROFILE_CALL 2
/* The tail array: the picture scratch, the profile table, and the curves. */
#define GRKIT_TAIL_SIZE 153664
/* The text area array: the menu text, then the live-view labels. */
#define GRKIT_TEXT_AREA_SIZE 128768
/* The own red and blue curves of the native looks with Toning: for each of
   GRKIT_TONE_SLOTS slots, 256 u16 red samples, then the blue ones. */
#define GRKIT_TONE_CURVES 144928
#define GRKIT_TONE_SLOTS 4
#define GRKIT_TONE_SLOT_SIZE 1024
/* The red, green, and blue curves of a RAW development with its own Toning
   (GRKIT_HOST_DEVELOP_TONED), 256 u16 samples each. */
#define GRKIT_DEVELOP_CURVES 149024
#define GRKIT_DEVELOP_CURVES_SIZE 1536
/* The softened curves of Fn Highlight below 0 (GRKIT_HOST_SOFT_BUILDS): for
   the live view, then for the other builds, GRKIT_SOFT_TAG bytes (the curves
   that the entry softened, the level, and GRKIT_HOST_CURVE_CHANGES), then the
   red, green, and blue curves, 256 u16 samples each. */
#define GRKIT_SOFT_CURVES 150560
#define GRKIT_SOFT_TAG 16
#define GRKIT_SOFT_ENTRY_SIZE 1552
#define GRKIT_SOFT_ENTRIES 2
#define GRKIT_TEXT_SUMMARY 19584
/* The parameter page title of a GRKit session, after the summaries: the page,
   its vtable, the descriptor of the effect name, and the descriptor of the
   Partial Color row of a monochrome effect. */
#define GRKIT_TEXT_PARAMETER_TITLE 40168
/* The native settings page of a GRKit session, before the parameter page
   title: the borrowed submenu entry, the text descriptors, and the views that
   show settings (runtime/menu.c). */
#define GRKIT_TEXT_SETTINGS 39432
/* The value of a group page in MENU and on the ADJ root, before the native
   settings page: the titles of the children that are on, joined by a slash,
   GRKIT_TEXT_GROUP_UNITS units with the NUL. */
#define GRKIT_TEXT_GROUP_VALUE 38920
#define GRKIT_TEXT_GROUP_UNITS 256
#define GRKIT_TEXT_LANGUAGES 6
#define GRKIT_TEXT_RECORDS 50
#define GRKIT_TEXT(h) ((h)[GRKIT_HOST_TEXT_AREA/4])
#define GRKIT_LABELS(h) (GRKIT_TEXT(h)+GRKIT_TEXT_SIZE)
#define GRKIT_LABEL_COUNT 24
#define GRKIT_LABEL_CROP_CAMERA 19
#define GRKIT_MODULE_LABEL_COUNT 14
#define GRKIT_GLYPH_FIRST 24
#define GRKIT_GLYPH_COUNT 95
#define GRKIT_GLYPH_HEIGHT 28
#define GRKIT_SMALL_GLYPH_FIRST 119
#define GRKIT_SMALL_GLYPH_HEIGHT 20
#define GRKIT_CAPTION_FIRST 214
#define GRKIT_CAPTION_CHARACTERS "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ"
#define GRKIT_BATTERY_DIGIT_FIRST 250
#define GRKIT_BATTERY_DIGIT_HEIGHT 20
#define GRKIT_CAPTION_TOP 22
#define GRKIT_CAPTION_INK 255
#define GRKIT_TILE_FILL 51
/* String IDs of the label table, in grkit_core::menu_text order. A run of IDs
   follows the rows or values that it names. */
#define TEXT_OFF 0
#define TEXT_IMAGE_OFF_SUMMARY 1
/* The Image Control summary before an effect name, for the installer. */
#define TEXT_IMAGE_PREFIX 2
/* The About row: the GRKit version. */
#define TEXT_VERSION 3
/* The Modules root row: as usual, and in safe mode. */
#define TEXT_MODULES_SUMMARY 4
/* The settings row that turns a module or an effect on or off. */
#define TEXT_ENABLE 6
#define TEXT_ON 7
/* The GRKit row of MENU in safe mode. */
#define TEXT_SAFE_MODE 8
/* The GRKit row of MENU after a change for the next start. */
#define TEXT_RESTART 9
/* The Image Control settings row that opens the Fn adjustments. */
#define TEXT_ADJUSTMENTS 10
/* The ADJ Order row of GRKit Settings, then the places of its value pages: the
   entries 1 to 4 of the ADJ toolbar before GRKit, and Hidden. */
#define TEXT_ADJ 11
/* The settings row that lists the options of a module page. */
#define TEXT_OPTIONS 17
/* About GRKit: the title, the Version row and its value, the Project row and
   its value. */
#define TEXT_ABOUT 18
/* The Film Look settings row that selects the effect. */
#define TEXT_FILM 23
/* The guides of an options value page: OK turns an option on or off, MENU goes
   back. */
#define TEXT_GUIDE 24
/* The switch that stops each module at once: its ADJ summary while on, and
   while off, then its MENU row. */
#define TEXT_SWITCH 26
/* Between a group title and its value in the ADJ root summary. */
#define TEXT_SEPARATOR 29
/* The page of recipes: the Undo and Save rows, the text before a saved name,
   the text before and after the name to delete, the message when the recipes
   are full, the text of a missing effect, the name of a recipe without a look,
   the message of a value that the camera does not have, the message of an
   apply whose Grain has no effect, then the two buttons of Fn on a camera
   recipe: Rename and Delete, then the mark after the name of a recipe whose
   effect is not installed, the Apply, View, and Update rows of the Recipes
   page of MENU, and the message of an apply that left out the settings of a
   module that is not loaded, for each module of the recipe settings. */
#define TEXT_RECIPE 30
/* The names of the native Image Control types, in the order of
   runtime/native.h. */
#define TEXT_NATIVE_TYPE 50
/* Enable at Start, which decides the switch at each start: its MENU row, then
   its Keep Last value. Its On and Off are TEXT_ON and TEXT_OFF. */
#define TEXT_START 71
/* The Mode Dial row of GRKit Settings in MENU, then Save Current Settings, the
   action of a user mode, then the text before and after the name of a user
   mode in the confirm before Save Current Settings overwrites its native slot. */
#define TEXT_DIAL 73
/* GRKit Settings, the MENU row and the title of the settings page of the core,
   then its Distance Unit row and the values Meters and Feet. */
#define TEXT_UNIT 77
/* The settings row that orders the options of a module page. */
#define TEXT_ORDER 81
/* The Partial Color row of the parameter page of a monochrome effect, in the
   place of the native Filter Effect row. */
#define TEXT_KEEP_COLOR 82
/* The Partial Color Base row of Shooting Settings, then its values Standard,
   Vivid, and Positive Film: the look whose colors a kept color has. */
#define TEXT_KEEP_LOOK 83
/* The Uncropped RAW row of GRKit Settings. Its On and Off are TEXT_ON and
   TEXT_OFF. */
#define TEXT_RAW 87
/* The Simplified Info. Battery row of Display Settings. Its values are
   TEXT_OFF and TEXT_ON. */
#define TEXT_BATTERY 88
/* The rows of the groups of GRKit Settings and the titles of their pages:
   Display Settings, Shooting Settings, then Shutdown Screen. */
#define TEXT_DISPLAY 89
/* The Custom Picture row of Shutdown Screen, then its Show Text row. The
   values of both are TEXT_OFF and TEXT_ON. */
#define TEXT_GOODBYE 92
/* The Effect Icons in Playback row of Display Settings. Its values are
   TEXT_OFF and TEXT_ON. */
#define TEXT_PLAYBACK_INFO 94
/* The Battery Percentage row of Display Settings. Its values are TEXT_OFF and
   TEXT_ON. */
#define TEXT_BATTERY_PERCENT 95
/* The Follow Film row of Film Look. Its values are TEXT_OFF and TEXT_ON. */
#define TEXT_FOLLOW_FILM 96
/* The Exposure Preview row of Shooting Settings. Its values are TEXT_OFF and
   TEXT_ON. */
#define TEXT_EXPOSURE_PREVIEW 97
/* The Focus Settings row of GRKit Settings and the title of its page, its rows
   Low-Light AF, AF-C Fast, AF to Snap, and Snap Distances, then the values
   Native and Near of Snap Distances, then the row Snap Dial. */
#define TEXT_FOCUS 98
/* The GRKit Settings row of an update over Wi-Fi that waits for its
   confirmation, then its value Install, then the text of its confirm before
   and after the version. */
#define TEXT_UPDATE 106
/* The UTC Offset row of Shooting Settings. Its values are TEXT_OFF and the
   offsets, which the core writes (runtime/manage.h). */
#define TEXT_UTC_OFFSET 110
/* The rows of the Wireless Transfer page (runtime/wireless.h): Send Photos,
   Send With, and Wi-Fi Network, then the values Forget Network, Not Set,
   Search Again, Connecting, Done, Failed, Searching, and None Reserved, then a
   text for each GRKIT_WIRELESS_DETAIL_*, then the texts of the boxes, of the
   OK guide, of the title, of the number of the photos, of the password, and of
   the options in playback, in the order of its enum. */
#define TEXT_WIRELESS 111
/* The MENU row that counts the module files that did not load, as GRKit loads
   `MODULES_MAX` modules at most. */
#define TEXT_NOT_LOADED 143
/* The first row of Recipes in a RAW development whose settings match no row. */
#define TEXT_DEVELOP_CURRENT 144
/* The recipe page: the row that resets the look, and the mark of a recipe with
   changed settings. */
#define TEXT_RECIPE_STATE 145
#define GRKIT_TEXT_STRINGS 147

#endif
