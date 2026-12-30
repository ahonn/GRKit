#ifndef GRKIT_MANAGE_H
#define GRKIT_MANAGE_H
/* Module management: the GRKit section of the native MENU lists each module
   file of the package and of GRKIT/MODULES, also one that did not load. Its
   settings page turns the module on or off (Enable), and the ADJ Order row of
   the section orders the modules, and so their pages in the GRKit root of
   ADJ, at once. Off applies at once too, as a soft Off: the page of the
   module leaves ADJ, and the core calls no code of the module and treats the
   capabilities that only it uses as unused (manage_suspend). On applies at
   once too. A module that is Off at a start loads stopped, so that On can
   apply at once (runtime/install_plan.h).

   Three settings of the settings table keep the choices of each listed
   module (runtime/settings.h): CORE.OFF.<ID>, 1 for Off; CORE.POS.<ID>, its
   position + 1, or 0 for the default place; and CORE.ROWS.<ID>, a bit for
   each value of its page that is off in ADJ (the options of the page,
   runtime/modules.h). Two more keep the order of the values of its page in
   ADJ, CORE.ORDER.<ID> and CORE.ORDER2.<ID> (manage_order).
   The resident loader saves them as other settings, and SCAN reads them to
   select and order the modules (runtime/install_plan.h).

   The switch Enable GRKit, the first row of the GRKit section and a root
   row of ADJ after the module pages, stops each module at once as a soft
   Off does, and On starts again each module whose own Enable is On. Its
   setting, CORE.OFF, 1 for Off, follows the settings of the effects in the
   table. A module that is Off at a start, by its Enable or by the switch,
   loads stopped.

   The mode dial can turn GRKit off at a position (runtime/mode_dial.h): a
   flag of the session, not the switch, which stops the modules as the
   switch Off does (manage_grkit_off). The Enable row of ADJ shows whether
   GRKit runs; the MENU row shows the switch.

   GRKit Settings has Enable at Start and groups the other settings of the
   core in pages (runtime/menu_settings.h: core_groups): Shooting Settings,
   Display Settings, and Shutdown Screen.

   Enable at Start, a row of GRKit Settings (no ADJ row), decides the switch at each start: On, Off, or Keep Last, which
   keeps the value of the last session. Its setting, CORE.START, follows
   the switch in the table. INSTALL applies it before it selects the modules
   (runtime/install_plan.h: start_switch), so a start with Off loads each
   module stopped. A change of the switch during a session applies at once,
   and On or Off overrides it at the next start.

   Distance Unit, a row of Display Settings, shows the
   focus distances of the camera in meters or in feet: the Snap focus
   distances (runtime/distance.h). Its setting, CORE.UNIT, follows Enable at
   Start in the table, and a change applies at once.

   Uncropped RAW, a row of Shooting Settings, keeps the whole 3:2 picture of the
   sensor in each DNG, with the crop of the shot as Camera Raw settings
   (runtime/picture.c: picture_dng_crop). Its setting, CORE.RAW, follows
   Distance Unit in the table. The picture code reads it from the copy.

   Simplified Info. Battery, a row of Display Settings, shows the battery
   icon of the full information also in the simple information of the live view, where the camera shows
   it only for a low battery (runtime/menu.S: menu_battery_mode). Its
   setting, CORE.BATTERY, follows Uncropped RAW in the table. A change
   applies at the next update of the live view, which the return from MENU
   makes.

   Custom Picture, a row of Shutdown Screen, shows the picture
   GRKIT/GOODBYE.JPG of the card when the camera turns off, in place of the
   picture of the firmware (runtime/goodbye.h). Its setting, CORE.GOODBYE,
   follows Simplified Info. Battery in the table. On is the default, so the
   file alone gives the picture. A change applies at the next power-off.

   Show Text, the row after it, shows or hides the text that the
   camera draws over the picture of the power-off, the shot counts and the
   firmware version, over the picture of the firmware too (runtime/goodbye.h).
   Its setting, CORE.BYETEXT, follows Custom Picture in the table. On,
   as the camera, is the default.

   Effect Icons in Playback, a row of Display Settings, shows the icons of
   the GRKit settings of the photo that playback shows on the first page of
   its detailed information (runtime/playback_info.h). Its setting, CORE.PBINFO,
   follows Show Text in the table. On is the default; Off reads
   no file and draws nothing.

   Battery Percentage, a row of Display Settings, shows the charge in the
   battery icon (runtime/battery_percent.h). Its setting, CORE.BATPCT, follows
   Effect Icons in Playback in the table. Off, as the camera, is the default.

   Partial Color Base, a row of Shooting Settings, chooses the look whose
   colors a kept color of a monochrome effect has (runtime/keep_color.h):
   Standard, the default, Vivid, or Positive Film. Its setting, CORE.KCLOOK,
   follows Battery Percentage in the table. A change gives each kept color
   the matrix of the new look at once.

   Follow Film, a row of the Film Look page after Film Stock: while it is
   On, a choice of an effect with film data sets the Grain size, the Grain
   tone, and the Halation color of its film (runtime/follow_film.h), and the
   Auto grain size follows its exposure index (runtime/picture.c). Its
   setting, CORE.FOLLOW, follows Partial Color Base in the table. Off is the
   default.

   Exposure Preview, a row of Shooting Settings on a camera whose build has
   its hooks (POINT_LIVE_EXPOSURE): On, the default, is the live view
   of the camera, which in M with ISO Auto at an end of its range also gets
   as dark or bright as the picture. Off keeps the live view of stills at a
   normal brightness in M and with exposure compensation, so that a person
   with a flash can compose in the dark with a fast shutter speed and a low
   ISO. Pictures still take the exposure that is set, and movies do not
   change. The hooks
   of the auto exposure of the live view read the copy of the setting
   (runtime/framing.S: exposure_program), so a change applies at the next
   frame. Its setting, CORE.EXPPRV, follows Follow Film in the table. A
   build without the hooks has no row: the module list has no handle for
   it.

   Focus Settings, a group of GRKit Settings, holds the settings of the AF
   (runtime/focus.h): Low-Light AF (CORE.LOWAF), AF-C Fast (CORE.AFCFAST),
   AF to Snap (CORE.AFSNAP), and Snap Distances (CORE.SNAPSET). They follow
   Exposure Preview in the table, Off and Native by default. The focus
   distance after an AF lock shows without a setting (runtime/viewfinder.h).
   Without the AF hooks (POINT_FOCUS), INSTALL lists none of them. A change
   applies at once. Snap Dial (CORE.SNAPDIAL, runtime/snap_dial.h), the last
   row of the group, is Off by default and follows UTC Offset in the table.
   INSTALL lists it only with its own hooks too (POINT_SNAP_DIAL).

   UTC Offset, a row of Shooting Settings, gives the offset of the camera
   clock from UTC. Each JPEG and DNG that the camera writes for a shot then
   has it in the Exif tags OffsetTime, OffsetTimeOriginal, and
   OffsetTimeDigitized (runtime/picture.c: picture_exif_offset). Off, the
   default, writes no offset. Value v > 0 is utc_offsets[v - 1]
   (runtime/utc_offset.h). The camera
   has no time zone, so a change of the clock for daylight saving time needs
   a change here too. Its setting, CORE.UTCOFF, follows the focus settings
   in the table. A build without the Exif hook has no row: the module list
   has no handle for it.

   The header keeps a copy of these eighteen settings (GRKIT_HOST_MANAGE_COPY,
   manage_copy), which the resident loader saves in the file of the user
   modes of the mode dial. On a user mode with a snapshot, the core holds
   the main state file (runtime/mode_dial.h), but not that file, so a change
   of these settings there saves. INSTALL takes them from the copy before the
   main state file (runtime/install_recipes.h: read_manage_copy).

   INSTALL writes the module list (GRKIT_HOST_MANAGE): MANAGE_HEADER words,
   then MANAGE_STRIDE bytes for each listed module, in the order of the last
   start. The includer defines u16, u32, and the header fields. */
#define MANAGE_COUNT 0U
/* The handle of CORE.OFF of module 0. Module i has CORE.OFF at handle
   base + 3i, CORE.POS at base + 3i + 1, and CORE.ROWS at base + 3i + 2. */
#define MANAGE_SETTINGS 4U
#define MANAGE_PER_MODULE 3U
/* CORE.ROWS has a bit for each of the first MANAGE_OPTION_VALUES values. */
#define MANAGE_OPTION_VALUES 16U
#define MANAGE_FLAGS 8U
#define MANAGE_SAFE_MODE 1U
/* The listed module whose native settings page the Modules page opened. */
#define MANAGE_OPEN 12U
/* The handle + 1 of CORE.OFF, the GRKit switch, or 0 without it. */
#define MANAGE_SWITCH 16U
/* The handle + 1 of CORE.START, Enable at Start, or 0 without it. */
#define MANAGE_START 20U
/* The handle + 1 of CORE.UNIT, Distance Unit, or 0 without it. */
#define MANAGE_UNIT 24U
/* The handle + 1 of CORE.RAW, Uncropped RAW, or 0 without it. */
#define MANAGE_RAW 28U
/* The handle + 1 of CORE.BATTERY, Simplified Info. Battery, or 0 without
   it. */
#define MANAGE_BATTERY 32U
/* The handle + 1 of CORE.GOODBYE, Custom Picture, or 0 without
   it. */
#define MANAGE_GOODBYE 36U
/* The handle + 1 of CORE.BYETEXT, Show Text, or 0 without it. */
#define MANAGE_GOODBYE_TEXT 40U
/* The handle + 1 of CORE.PBINFO, Effect Icons in Playback, or 0 without it. */
#define MANAGE_PLAYBACK_INFO 44U
/* The handle + 1 of CORE.BATPCT, Battery Percentage, or 0 without it. */
#define MANAGE_BATTERY_PERCENT 48U
/* The handle + 1 of CORE.KCLOOK, Partial Color Base, or 0 without it. */
#define MANAGE_KEEP_LOOK 52U
/* The handle + 1 of CORE.FOLLOW, Follow Film, or 0 without it. */
#define MANAGE_FOLLOW 56U
/* The handle + 1 of CORE.EXPPRV, Exposure Preview, or 0 without it. */
#define MANAGE_EXPOSURE_PREVIEW 60U
/* The handles + 1 of the focus settings, or 0 without them: Low-Light AF,
   AF-C Fast, AF to Snap, and Snap Distances. */
#define MANAGE_LOW_AF 64U
#define MANAGE_AFC_FAST 68U
#define MANAGE_AF_SNAP 72U
#define MANAGE_SNAP_SET 76U
/* The handle + 1 of CORE.UTCOFF, UTC Offset, or 0 without it. */
#define MANAGE_UTC_OFFSET 80U
/* The handle + 1 of CORE.SNAPDIAL, Snap Dial, or 0 without it. */
#define MANAGE_SNAP_DIAL 84U
/* The handle + 1 of CORE.ORDER of module 0, or 0 without it. Module i has
   CORE.ORDER at handle base + MANAGE_ORDER_WORDS * i, then CORE.ORDER2.
   The two settings hold the values of the page of the module after its
   first row in the order of ADJ, a nibble each from bit 0 of CORE.ORDER,
   MANAGE_ORDER_NIBBLES in each setting: the state file takes a value of
   nine digits at most (runtime/state.h), so a setting keeps to 28 bits. A
   nibble of 0 is no value, so 0 in both is the order of the setting. A
   value without a nibble follows the others in the order of the setting
   (runtime/modules.h: choice_sequence), so the nibbles order each page with
   options: its MANAGE_OPTION_VALUES - 1 values after the first row but the
   last one, which follows. */
#define MANAGE_ORDERS 88U
#define MANAGE_ORDER_WORDS 2U
#define MANAGE_ORDER_NIBBLES 7U
#define MANAGE_ORDER_VALUES (MANAGE_ORDER_NIBBLES * MANAGE_ORDER_WORDS)
#define MANAGE_ORDER_LIMIT (1U << 4U * MANAGE_ORDER_NIBBLES)
/* The number of module files that GRKit did not list, as it lists
   MANAGE_MODULES at most. */
#define MANAGE_OVERFLOW 92U
#define MANAGE_HEADER 96U
/* Each module: its status at this start, the address of the title texts of
   its page or 0, the global index of its tile 0 or MANAGE_NO_TILE, the start
   and the end of its code, the capabilities that it uses, and the number of
   languages of its texts (a loaded module; 0 otherwise), then its name: the
   file name before .GRM, with the error status after a module that did not
   link. */
#define MANAGE_STATUS 0U
#define MANAGE_TITLE 4U
#define MANAGE_TILE 8U
#define MANAGE_CODE 12U
#define MANAGE_CODE_END 16U
#define MANAGE_USES 20U
#define MANAGE_LANGUAGES 24U
#define MANAGE_NAME 28U
#define MANAGE_NAME_UNITS 16U
#define MANAGE_STRIDE (MANAGE_NAME + 2U * MANAGE_NAME_UNITS)
#define MANAGE_NO_TILE 0xffffffffU
/* The status of a module that loaded, also stopped, and of one that safe
   mode kept out. Other values are the errors of runtime/module_link.h. */
#define MANAGE_LOADED 0U
#define MANAGE_SAFE 1U
/* A color-only module on a monochrome camera (GRM_COLOR_ONLY): MENU does not
   list it. */
#define MANAGE_COLOR_ONLY 56U
/* The most listed modules (MODULES_MAX of the installer). */
#define MANAGE_MODULES GRKIT_MODULES_MAX
/* A position without a CORE.POS value sorts after each position. */
#define MANAGE_DEFAULT_KEY 1000U
/* CORE.POS of a module: 0 for its default place in the GRKit root of ADJ,
   or its position there from 1 (manage_root_value); MANAGE_POS_HIDDEN while
   ADJ does not show it; or MANAGE_POS_PIN + k while it has entry k of the
   ADJ toolbar, before the GRKit entry (k < MANAGE_PINS, runtime/menu.c). The
   module works in each place. The state file keeps these values, so they
   never change: a release with 10 modules wrote the values below
   MANAGE_POS_MORE, and a later position of the root has a value from there. */
#define MANAGE_PINS (GRKIT_CORE_ADJ_VALUES-2U)
#define MANAGE_POS_FIRST 10U
#define MANAGE_POS_HIDDEN 11U
#define MANAGE_POS_PIN 12U
#define MANAGE_POS_MORE 16U
#define MANAGE_POS_VALUES (MANAGE_POS_MORE+MANAGE_MODULES-MANAGE_POS_FIRST)
/* The place of a module (manage_place): the GRKit root, hidden, or entry
   MANAGE_PLACE_PIN + k of the toolbar. */
#define MANAGE_PLACE_ROOT 0U
#define MANAGE_PLACE_HIDDEN 1U
#define MANAGE_PLACE_PIN 2U
/* The setting of the GRKit switch: the CORE.OFF of each module without the
   module ID. */
#define MANAGE_SWITCH_KEY "CORE.OFF"
/* The setting of Enable at Start and its values, in the order of its value
   page. */
#define MANAGE_START_KEY "CORE.START"
#define MANAGE_START_ON 0U
#define MANAGE_START_OFF 1U
#define MANAGE_START_KEEP 2U
#define MANAGE_START_VALUES 3U
/* The setting of Distance Unit and its values, in the order of its value
   page. */
#define MANAGE_UNIT_KEY "CORE.UNIT"
#define MANAGE_UNIT_METERS 0U
#define MANAGE_UNIT_FEET 1U
#define MANAGE_UNIT_VALUES 2U
/* The setting of Uncropped RAW and its values. */
#define MANAGE_RAW_KEY "CORE.RAW"
#define MANAGE_RAW_OFF 0U
#define MANAGE_RAW_ON 1U
#define MANAGE_RAW_VALUES 2U
/* The setting of Simplified Info. Battery: 0 Off, as the camera, 1 On. */
#define MANAGE_BATTERY_KEY "CORE.BATTERY"
#define MANAGE_BATTERY_VALUES 2U
/* The setting of Custom Picture: 0 Off, the picture of the firmware,
   1 On, the default. */
#define MANAGE_GOODBYE_KEY "CORE.GOODBYE"
#define MANAGE_GOODBYE_OFF 0U
#define MANAGE_GOODBYE_ON 1U
#define MANAGE_GOODBYE_VALUES 2U
/* The setting of Show Text: 0 Off, no text, 1 On, as the camera,
   the default. */
#define MANAGE_GOODBYE_TEXT_KEY "CORE.BYETEXT"
#define MANAGE_GOODBYE_TEXT_OFF 0U
#define MANAGE_GOODBYE_TEXT_ON 1U
#define MANAGE_GOODBYE_TEXT_VALUES 2U
/* The setting of Effect Icons in Playback: 0 Off, 1 On, the default. */
#define MANAGE_PLAYBACK_INFO_KEY "CORE.PBINFO"
#define MANAGE_PLAYBACK_INFO_OFF 0U
#define MANAGE_PLAYBACK_INFO_ON 1U
#define MANAGE_PLAYBACK_INFO_VALUES 2U
/* The setting of Battery Percentage: 0 Off, as the camera, 1 On. */
#define MANAGE_BATTERY_PERCENT_KEY "CORE.BATPCT"
#define MANAGE_BATTERY_PERCENT_VALUES 2U
/* The setting of Partial Color Base: the index of its look in
   GRKIT_KEEP_COLOR_LOOK_TYPES, 0 Standard, the default. */
#define MANAGE_KEEP_LOOK_KEY "CORE.KCLOOK"
#define MANAGE_KEEP_LOOK_VALUES GRKIT_KEEP_COLOR_LOOKS
/* The setting of Follow Film: 0 Off, the default, 1 On. */
#define MANAGE_FOLLOW_KEY "CORE.FOLLOW"
#define MANAGE_FOLLOW_VALUES 2U
/* The setting of Exposure Preview: 0 Off, the exposure of the shot does not
   change the brightness of the live view of stills, 1 On, the default, it
   does, also at the limits of ISO Auto in M. */
#define MANAGE_EXPOSURE_PREVIEW_KEY "CORE.EXPPRV"
#define MANAGE_EXPOSURE_PREVIEW_OFF 0U
#define MANAGE_EXPOSURE_PREVIEW_ON 1U
#define MANAGE_EXPOSURE_PREVIEW_VALUES 2U
/* The focus settings (runtime/focus.h): 0 Off, the default, 1 On. Snap
   Distances: 0 Native, the default, 1 Close. */
#define MANAGE_LOW_AF_KEY "CORE.LOWAF"
#define MANAGE_AFC_FAST_KEY "CORE.AFCFAST"
#define MANAGE_AF_SNAP_KEY "CORE.AFSNAP"
#define MANAGE_SNAP_SET_KEY "CORE.SNAPSET"
#define MANAGE_FOCUS_VALUES 2U
/* The focus settings in the order of their handles from MANAGE_LOW_AF. */
#define FOCUS_SETTINGS 4U
#define MANAGE_FOCUS_KEYS {MANAGE_LOW_AF_KEY, MANAGE_AFC_FAST_KEY, MANAGE_AF_SNAP_KEY, MANAGE_SNAP_SET_KEY}
/* The setting of UTC Offset: 0 Off, the default, else 1 + the index of its
   offset in utc_offsets. */
#include "utc_offset.h"
#define MANAGE_UTC_OFFSET_KEY "CORE.UTCOFF"
#define MANAGE_UTC_OFFSET_OFF 0U
#define MANAGE_UTC_OFFSET_VALUES (1U + UTC_OFFSETS)
/* Snap Dial has the values of the focus settings: 0 Off, the default, 1
   On. */
#define MANAGE_SNAP_DIAL_KEY "CORE.SNAPDIAL"

#ifdef MENU_TEXT
/* The module list at a camera address. A host test maps it. */
#ifndef MANAGE_MAP
#define MANAGE_MAP(address) ((volatile u32 *)(address))
#endif

static u32 manage_count(volatile u32 *h) {
    u32 list=h[GRKIT_HOST_MANAGE/4];
    u32 n=list ? MANAGE_MAP(list+MANAGE_COUNT)[0] : 0;
    return n<=MANAGE_MODULES ? n : 0;
}
static u32 manage_word(volatile u32 *h,u32 offset) { return MANAGE_MAP(h[GRKIT_HOST_MANAGE/4]+offset)[0]; }
static u32 manage_entry(volatile u32 *h,u32 module) { return h[GRKIT_HOST_MANAGE/4]+MANAGE_HEADER+module*MANAGE_STRIDE; }
static u32 manage_off_handle(volatile u32 *h,u32 module) {
    return manage_word(h,MANAGE_SETTINGS)+MANAGE_PER_MODULE*module;
}
static u32 manage_off(volatile u32 *h,u32 module) { return setting_value(h,manage_off_handle(h,module)); }
/* The GRKit switch: the handle + 1 of CORE.OFF, or 0 without a module list,
   and whether it is Off. */
static u32 manage_switch(volatile u32 *h) { return h[GRKIT_HOST_MANAGE/4] ? manage_word(h,MANAGE_SWITCH) : 0; }
static u32 manage_all_off(volatile u32 *h) { u32 at=manage_switch(h); return at && setting_value(h,at-1); }
/* Whether GRKit is off: by the switch, or at this position of the mode dial
   (runtime/mode_dial.h). */
static u32 manage_grkit_off(volatile u32 *h) {
    return manage_all_off(h) || (h[GRKIT_HOST_SERVICES/4] && services_word(h,SERVICES_DIAL+DIAL_SUSPENDED)[0]);
}
/* Whether a module is Off by its Enable, by the switch, or by the dial. */
static u32 manage_halted(volatile u32 *h,u32 module) { return manage_off(h,module) || manage_grkit_off(h); }
/* The values of the page of a module that are off in ADJ, a bit each. */
static u32 manage_rows_handle(volatile u32 *h,u32 module) { return manage_off_handle(h,module)+2; }
static u32 manage_hidden_values(volatile u32 *h,u32 module) { return setting_value(h,manage_rows_handle(h,module)); }
static u32 manage_position(volatile u32 *h,u32 module) { return setting_value(h,manage_off_handle(h,module)+1); }
/* The handle + 1 of word `i` of the order of the values of the page of a
   module, or 0 without it, and the nibble of place `k` of that order. */
static u32 manage_order_handle(volatile u32 *h,u32 module,u32 i) {
    u32 base=manage_word(h,MANAGE_ORDERS);
    return base ? base+MANAGE_ORDER_WORDS*module+i : 0;
}
static u32 manage_order_value(volatile u32 *h,u32 module,u32 k) {
    u32 word=k>=MANAGE_ORDER_NIBBLES, at=manage_order_handle(h,module,word);
    return at ? setting_value(h,at-1)>>(4U*(k-MANAGE_ORDER_NIBBLES*word))&15U : 0;
}
_Static_assert(MANAGE_ORDER_WORDS==2U && MANAGE_ORDER_VALUES+2U>=MANAGE_OPTION_VALUES,
               "The nibbles order each page with options");
_Static_assert(MANAGE_POS_PIN+MANAGE_PINS==MANAGE_POS_MORE && MANAGE_MODULES>=MANAGE_POS_FIRST,
               "The saved places keep their values");
/* The CORE.POS of position `position` of the root, from 1. */
static u32 manage_root_value(u32 position) {
    return position<=MANAGE_POS_FIRST ? position : MANAGE_POS_MORE+position-MANAGE_POS_FIRST-1U;
}
static u32 manage_place(volatile u32 *h,u32 module) {
    u32 position=manage_position(h,module);
    if(position>=MANAGE_POS_PIN && position<MANAGE_POS_MORE) return MANAGE_PLACE_PIN+position-MANAGE_POS_PIN;
    return position==MANAGE_POS_HIDDEN ? MANAGE_PLACE_HIDDEN : MANAGE_PLACE_ROOT;
}
/* The sort key of a module: an entry of the toolbar first, then its
   position in the root, the default place after them, and a module that
   ADJ does not show last. */
static u32 manage_key(volatile u32 *h,u32 module) {
    u32 position=manage_position(h,module);
    if(position>=MANAGE_POS_PIN && position<MANAGE_POS_MORE) return position-MANAGE_POS_PIN;
    if(position==MANAGE_POS_HIDDEN) return 2U*MANAGE_DEFAULT_KEY+module;
    if(position>=MANAGE_POS_MORE) position-=MANAGE_POS_MORE-MANAGE_POS_FIRST-1U;
    return position ? MANAGE_PINS+position : MANAGE_DEFAULT_KEY+module;
}
/* The module of a row: the modules in the order of their keys. Equal keys
   keep the order of this start. */
static u32 manage_module(volatile u32 *h,u32 row) {
    u32 n=manage_count(h), i, j, before;
    for(i=0;i<n;++i) {
        before=0;
        for(j=0;j<n;++j) {
            u32 a=manage_key(h,j), b=manage_key(h,i);
            if(a<b || (a==b && j<i)) ++before;
        }
        if(before==row) return i;
    }
    return 0;
}
/* The listed modules that the root of ADJ can show, a bit each: those with
   a module page of two rows or more, as the menu last found them
   (runtime/modules.h: manage_adj_refresh). A soft Off hides a page in ADJ,
   but its module keeps its place in ADJ Order. */
static u32 manage_adj_modules(volatile u32 *h);
/* ADJ Order lists these modules in the order of their keys: the number of
   its rows, the module of a row, and the row of a module. */
static u32 manage_adj_count(volatile u32 *h) {
    u32 mask=manage_adj_modules(h), n=0;
    for(;mask;mask&=mask-1) ++n;
    return n;
}
static u32 manage_adj_module(volatile u32 *h,u32 row) {
    u32 mask=manage_adj_modules(h), n=manage_count(h), i, module;
    for(i=0;i<n;++i) {
        module=manage_module(h,i);
        if(mask>>module&1 && !row--) return module;
    }
    return 0;
}
static u32 manage_adj_row(volatile u32 *h,u32 module) {
    u32 mask=manage_adj_modules(h), n=manage_count(h), i, row=0, m;
    for(i=0;i<n;++i) {
        m=manage_module(h,i);
        if(m==module) return row;
        row+=mask>>m&1;
    }
    return 0;
}
static u32 manage_status(volatile u32 *h,u32 module) { return MANAGE_MAP(manage_entry(h,module)+MANAGE_STATUS)[0]; }
/* Whether a soft Off stops a module that loaded at this start. */
static u32 manage_stopped(volatile u32 *h,u32 module) {
    return manage_status(h,module)==MANAGE_LOADED && manage_halted(h,module);
}
/* The switch shows while a module loaded at this start, and not in safe
   mode, where no module loads. */
static u32 manage_switch_shown(volatile u32 *h) {
    u32 i;
    if(!manage_switch(h)) return 0;
    for(i=0;i<manage_count(h);++i) if(manage_status(h,i)==MANAGE_LOADED) return 1;
    return 0;
}
/* Apply the soft Off after a change of Enable: the code ranges of the
   stopped modules (SERVICES_SUSPENDED), and the capabilities of the modules
   that run (GRKIT_HOST_CAPABILITIES). */
static void manage_suspend(volatile u32 *h) {
    u32 i, n=0, uses=0;
    if(!h[GRKIT_HOST_SERVICES/4]) return;
    for(i=0;i<manage_count(h);++i) {
        u32 entry=manage_entry(h,i);
        if(manage_status(h,i)!=MANAGE_LOADED) continue;
        if(!manage_halted(h,i)) { uses|=MANAGE_MAP(entry+MANAGE_USES)[0]; continue; }
        if(n>=SERVICES_SUSPENDED_MAX) continue;
        services_word(h,SERVICES_SUSPENDED+4+8*n)[0]=MANAGE_MAP(entry+MANAGE_CODE)[0];
        services_word(h,SERVICES_SUSPENDED+8+8*n)[0]=MANAGE_MAP(entry+MANAGE_CODE_END)[0];
        ++n;
    }
    services_word(h,SERVICES_SUSPENDED)[0]=n;
    h[GRKIT_HOST_CAPABILITIES/4]=uses;
}
/* Apply a change of an Enable or of the switch: the soft Off, then the
   capabilities that start or stop. Framing sends the current native request
   again, so the capture hook applies the crop or the full area at once, and
   Film Look sets the highlight warning again. */
static void manage_off_changed(volatile u32 *h) {
    u32 before=h[GRKIT_HOST_CAPABILITIES/4], changed;
    manage_suspend(h);
    changed=before^h[GRKIT_HOST_CAPABILITIES/4];
    if(changed&(GRKIT_CORE_ASPECT_BIT|GRKIT_CORE_ASPECT_MODE_BIT)) aspect_refresh(h);
    if(changed&GRKIT_CORE_TONE_BIT) tone_stored(h);
}
/* Keep the switch, Enable at Start, Distance Unit, Uncropped RAW, Simplified
   Info. Battery, Custom Picture, Show Text, Effect Icons in Playback, Battery
   Percentage, Partial Color Base, Follow Film, Exposure Preview, the focus
   settings, and UTC Offset in their copy, each as its value + 1, after a change of
   one of them. A copy that changes counts as a change of the file of the
   user modes, which the loader saves independently of the main state file.
   Off of the mode dial is not the switch and changes no copy. */
_Static_assert(MANAGE_START==MANAGE_SWITCH+4U*GRKIT_MANAGE_COPY_START &&
               MANAGE_UNIT==MANAGE_SWITCH+4U*GRKIT_MANAGE_COPY_UNIT &&
               MANAGE_RAW==MANAGE_SWITCH+4U*GRKIT_MANAGE_COPY_RAW &&
               MANAGE_BATTERY==MANAGE_SWITCH+4U*GRKIT_MANAGE_COPY_BATTERY &&
               MANAGE_GOODBYE==MANAGE_SWITCH+4U*GRKIT_MANAGE_COPY_GOODBYE &&
               MANAGE_GOODBYE_TEXT==MANAGE_SWITCH+4U*GRKIT_MANAGE_COPY_GOODBYE_TEXT &&
               MANAGE_PLAYBACK_INFO==MANAGE_SWITCH+4U*GRKIT_MANAGE_COPY_PLAYBACK_INFO &&
               MANAGE_BATTERY_PERCENT==MANAGE_SWITCH+4U*GRKIT_MANAGE_COPY_BATTERY_PERCENT &&
               MANAGE_KEEP_LOOK==MANAGE_SWITCH+4U*GRKIT_MANAGE_COPY_KEEP_LOOK &&
               MANAGE_FOLLOW==MANAGE_SWITCH+4U*GRKIT_MANAGE_COPY_FOLLOW_FILM &&
               MANAGE_EXPOSURE_PREVIEW==MANAGE_SWITCH+4U*GRKIT_MANAGE_COPY_EXPOSURE_PREVIEW &&
               MANAGE_LOW_AF==MANAGE_SWITCH+4U*GRKIT_MANAGE_COPY_LOW_AF &&
               MANAGE_AFC_FAST==MANAGE_SWITCH+4U*GRKIT_MANAGE_COPY_AFC_FAST &&
               MANAGE_AF_SNAP==MANAGE_SWITCH+4U*GRKIT_MANAGE_COPY_AF_SNAP &&
               MANAGE_SNAP_SET==MANAGE_SWITCH+4U*GRKIT_MANAGE_COPY_SNAP_SET &&
               MANAGE_UTC_OFFSET==MANAGE_SWITCH+4U*GRKIT_MANAGE_COPY_UTC_OFFSET &&
               MANAGE_SNAP_DIAL==MANAGE_SWITCH+4U*GRKIT_MANAGE_COPY_SNAP_DIAL && GRKIT_MANAGE_COPY_SWITCH==0U &&
               GRKIT_MANAGE_COPY_WORDS==18U, "The copy follows the handles of the module list");
static void manage_copy(volatile u32 *h) {
    u32 i, at, value, changed=0;
    if(!h[GRKIT_HOST_MANAGE/4]) return;
    for(i=0;i<GRKIT_MANAGE_COPY_WORDS;++i) {
        at=manage_word(h,MANAGE_SWITCH+4U*i);
        if(!at) continue;
        value=setting_value(h,at-1)+1U;
        if(h[GRKIT_HOST_MANAGE_COPY/4+i]==value) continue;
        h[GRKIT_HOST_MANAGE_COPY/4+i]=value;
        changed=1;
    }
    if(changed) ++h[GRKIT_HOST_DIAL_SET_CHANGES/4];
}
/* The mode dial follows a change of the switch (runtime/mode_dial.h). */
static void dial_master_changed(volatile u32 *h);
static void manage_set_all_off(volatile u32 *h,u32 off) {
    u32 at=manage_switch(h), was;
    if(!at) return;
    was=manage_all_off(h);
    setting_store(h,at-1,off);
    manage_copy(h);
    manage_off_changed(h);
    if(was!=manage_all_off(h)) dial_master_changed(h);
}
/* The name of a module: the title of its page in the menu language, else
   its file name. */
static const u16 *manage_name(volatile u32 *h,u32 module) {
    u32 entry=manage_entry(h,module), title=MANAGE_MAP(entry+MANAGE_TITLE)[0];
    if(title) return MENU_TEXT(module_text(title,MANAGE_MAP(entry+MANAGE_LANGUAGES)[0],0,menu_language()));
    return (const u16 *)MANAGE_MAP(entry+MANAGE_NAME);
}

/* The number of languages of the texts of the module whose code holds
   `code`, or GRKIT_TEXT_LANGUAGES for the core (runtime/ui.h). */
static u32 manage_languages_at(volatile u32 *h,u32 code) {
    u32 i, entry;
    for(i=0;code && i<manage_count(h);++i) {
        entry=manage_entry(h,i);
        if(code>=MANAGE_MAP(entry+MANAGE_CODE)[0] && code<MANAGE_MAP(entry+MANAGE_CODE_END)[0])
            return MANAGE_MAP(entry+MANAGE_LANGUAGES)[0];
    }
    return GRKIT_TEXT_LANGUAGES;
}

/* The listed module of a loaded module page, by the address of its title
   texts, or MANAGE_MODULES. */
static u32 manage_of_title(volatile u32 *h,u32 title) {
    u32 i;
    for(i=0;i<manage_count(h);++i)
        if(title && MANAGE_MAP(manage_entry(h,i)+MANAGE_TITLE)[0]==title) return i;
    return MANAGE_MODULES;
}
static const u16 *manage_title(volatile u32 *h) { return text(h,TEXT_ADJ); }
static const u16 *manage_summary(volatile u32 *h) {
    return text(h,TEXT_MODULES_SUMMARY+(manage_word(h,MANAGE_FLAGS)&MANAGE_SAFE_MODE ? 1 : 0));
}
static u32 manage_rows(volatile u32 *h) { return manage_adj_count(h); }
static const u16 *manage_label(volatile u32 *h,u32 row) { return manage_name(h,manage_adj_module(h,row)); }
/* A module that is Off shows the Off icon, and a loaded module its tile. */
static u32 manage_icon(volatile u32 *h,u32 row) {
    u32 module, tile;
    if(h[GRKIT_HOST_MENU_LEVEL/4]==MENU_ROOT) return GRKIT_ICON_MODULES;
    module=manage_adj_module(h,row);
    if(manage_off(h,module)) return GRKIT_ICON_OFF;
    tile=MANAGE_MAP(manage_entry(h,module)+MANAGE_TILE)[0];
    return tile!=MANAGE_NO_TILE ? GRKIT_ICON_MODULE_TILE(tile) : GRKIT_ICON_MODULES;
}
static u32 manage_checked(volatile u32 *h,u32 row) { return !manage_off(h,manage_adj_module(h,row)); }
/* OK opens the settings of the row (runtime/menu.c: open_settings). */
static void manage_apply(volatile u32 *h,u32 row) { (void)h; (void)row; }
/* The page opens at the module of the last settings page. */
static u32 manage_committed(volatile u32 *h) {
    u32 module=manage_word(h,MANAGE_OPEN);
    return module<manage_count(h) ? manage_adj_row(h,module) : 0;
}

/* The ADJ Order row of GRKit Settings in MENU (runtime/menu_settings.h:
   CORE_PAGE) opens a native settings page with a row for each module that
   ADJ can show (manage_adj_modules), in the order of their keys: the
   entries of the toolbar, the GRKit root, then the modules that ADJ does
   not show. The value page of a row lists the places in that order: Top 1
   to Top MANAGE_PINS, the positions 1 to n of the root, and Hidden; the row
   shows the place of its module. A choice moves the module there. A module
   that had that entry of the toolbar takes the place that the moved module
   left. Each module of the page then gets its place as CORE.POS, so the page,
   the toolbar, and the root of ADJ (runtime/modules.h: root_order) show the
   change at once. The other modules keep their CORE.POS. */
_Static_assert(MANAGE_MODULES<=SUBMENU_ROWS,"The ADJ Order page has a row for each module");
/* More places than SETTING_VALUES make a long value page
   (runtime/menu_settings.h: settings_long). */
_Static_assert(MANAGE_PINS+MANAGE_MODULES+1U<=MENU_VALUES_MAX,"A value page holds each place");
static const u16 manage_positions[][3]={{'1',0},{'2',0},{'3',0},{'4',0},{'5',0},{'6',0},{'7',0},{'8',0},{'9',0},
    {'1','0',0},{'1','1',0},{'1','2',0},{'1','3',0},{'1','4',0},{'1','5',0},{'1','6',0}};
_Static_assert(sizeof(manage_positions)/sizeof(manage_positions[0])==MANAGE_MODULES,"A text for each position");
/* The modules of the page by place: the module of each entry of the
   toolbar (or MANAGE_MODULES), the root in order, and the hidden ones. */
typedef struct {
    u32 pins[MANAGE_PINS], root[MANAGE_MODULES], hidden[MANAGE_MODULES], roots, hiddens;
} ManagePlaces;
static void manage_places(volatile u32 *h,ManagePlaces *p) {
    u32 n=manage_adj_count(h), i, module, place;
    for(i=0;i<MANAGE_PINS;++i) p->pins[i]=MANAGE_MODULES;
    p->roots=p->hiddens=0;
    for(i=0;i<n;++i) {
        module=manage_adj_module(h,i);
        place=manage_place(h,module);
        if(place>=MANAGE_PLACE_PIN && p->pins[place-MANAGE_PLACE_PIN]==MANAGE_MODULES) p->pins[place-MANAGE_PLACE_PIN]=module;
        else if(place==MANAGE_PLACE_HIDDEN) p->hidden[p->hiddens++]=module;
        else p->root[p->roots++]=module;
    }
}
/* The places of the module of row `row`: the entries of the toolbar, the
   positions of the root with room for the module, and Hidden. */
static u32 manage_root_room(volatile u32 *h,u32 row) {
    ManagePlaces p;
    manage_places(h,&p);
    return p.roots+(manage_place(h,manage_adj_module(h,row))!=MANAGE_PLACE_ROOT);
}
static u32 manage_place_values(volatile u32 *h,u32 row) { return MANAGE_PINS+manage_root_room(h,row)+1U; }
static const u16 *manage_place_text(volatile u32 *h,u32 row,u32 value) {
    u32 room;
    if(value<MANAGE_PINS) return text(h,TEXT_ADJ+1U+value);
    room=manage_root_room(h,row);
    if(value<MANAGE_PINS+room) return manage_positions[value-MANAGE_PINS<MANAGE_MODULES ? value-MANAGE_PINS : MANAGE_MODULES-1];
    return text(h,TEXT_ADJ+1U+MANAGE_PINS);
}
/* The value of the place of the module of row `row`. */
static u32 manage_place_value(volatile u32 *h,u32 row) {
    u32 module=manage_adj_module(h,row), place=manage_place(h,module), i;
    ManagePlaces p;
    if(place>=MANAGE_PLACE_PIN) return place-MANAGE_PLACE_PIN;
    manage_places(h,&p);
    /* Hidden follows each position of the root and the one for this module. */
    if(place==MANAGE_PLACE_HIDDEN) return MANAGE_PINS+p.roots+1U;
    for(i=0;i<p.roots && p.root[i]!=module;++i) {}
    return MANAGE_PINS+i;
}
/* Insert `module` at index `at` of the root. */
static void manage_root_insert(ManagePlaces *p,u32 at,u32 module) {
    u32 i;
    if(at>p->roots) at=p->roots;
    for(i=p->roots;i>at;--i) p->root[i]=p->root[i-1];
    p->root[at]=module;
    ++p->roots;
}
/* Move the module of row `row` to the place of value `value`. */
static void manage_place_set(volatile u32 *h,u32 row,u32 value) {
    u32 module=manage_adj_module(h,row), old=manage_place(h,module), i, at=0, other=MANAGE_MODULES;
    ManagePlaces p;
    if(row>=manage_adj_count(h) || value>=manage_place_values(h,row)) return;
    manage_places(h,&p);
    /* Take the module out of its place. */
    if(old>=MANAGE_PLACE_PIN) p.pins[old-MANAGE_PLACE_PIN]=MANAGE_MODULES;
    else if(old==MANAGE_PLACE_HIDDEN) {
        for(i=0;i<p.hiddens && p.hidden[i]!=module;++i) {}
        for(;i+1<p.hiddens;++i) p.hidden[i]=p.hidden[i+1];
        --p.hiddens;
    }
    else {
        for(at=0;at<p.roots && p.root[at]!=module;++at) {}
        for(i=at;i+1<p.roots;++i) p.root[i]=p.root[i+1];
        --p.roots;
    }
    if(value<MANAGE_PINS) {
        other=p.pins[value];
        p.pins[value]=module;
        /* A module that had the entry takes the place that the module left. */
        if(other<MANAGE_MODULES) {
            if(old>=MANAGE_PLACE_PIN) p.pins[old-MANAGE_PLACE_PIN]=other;
            else if(old==MANAGE_PLACE_HIDDEN) p.hidden[p.hiddens++]=other;
            else manage_root_insert(&p,at,other);
        }
    }
    else if(value<MANAGE_PINS+p.roots+1U) manage_root_insert(&p,value-MANAGE_PINS,module);
    else p.hidden[p.hiddens++]=module;
    for(i=0;i<MANAGE_PINS;++i)
        if(p.pins[i]<MANAGE_MODULES) setting_store(h,manage_off_handle(h,p.pins[i])+1,MANAGE_POS_PIN+i);
    for(i=0;i<p.roots;++i) setting_store(h,manage_off_handle(h,p.root[i])+1,manage_root_value(i+1));
    for(i=0;i<p.hiddens;++i) setting_store(h,manage_off_handle(h,p.hidden[i])+1,MANAGE_POS_HIDDEN);
    /* The page shows again with the cursor on the module at its new row. */
    if(h[GRKIT_HOST_SERVICES/4]) services_word(h,SERVICES_MENU+MENU_ROWS_MOVED)[0]=module+1;
}
#define MANAGE_ROW(n) \
    static const u16 *manage_label_##n(volatile u32 *h) { \
        return manage_name(h,manage_adj_module(h,n)); } \
    static u32 manage_values_##n(volatile u32 *h) { return manage_place_values(h,n); } \
    static const u16 *manage_text_##n(volatile u32 *h,u32 value) { return manage_place_text(h,n,value); } \
    static u32 manage_get_##n(volatile u32 *h) { return manage_place_value(h,n); } \
    static void manage_set_##n(volatile u32 *h,u32 value) { manage_place_set(h,n,value); }
MANAGE_ROW(0) MANAGE_ROW(1) MANAGE_ROW(2) MANAGE_ROW(3) MANAGE_ROW(4) MANAGE_ROW(5) MANAGE_ROW(6) MANAGE_ROW(7)
MANAGE_ROW(8) MANAGE_ROW(9) MANAGE_ROW(10) MANAGE_ROW(11) MANAGE_ROW(12) MANAGE_ROW(13) MANAGE_ROW(14) MANAGE_ROW(15)
#define MANAGE_SETTING(n) {manage_label_##n,manage_values_##n,manage_text_##n,manage_get_##n,manage_set_##n}
_Static_assert(SUBMENU_ROWS==16U,"A function set for each row");
static const Setting manage_settings[SUBMENU_ROWS]={
    MANAGE_SETTING(0),MANAGE_SETTING(1),MANAGE_SETTING(2),MANAGE_SETTING(3),MANAGE_SETTING(4),
    MANAGE_SETTING(5),MANAGE_SETTING(6),MANAGE_SETTING(7),MANAGE_SETTING(8),MANAGE_SETTING(9),
    MANAGE_SETTING(10),MANAGE_SETTING(11),MANAGE_SETTING(12),MANAGE_SETTING(13),MANAGE_SETTING(14),
    MANAGE_SETTING(15),
};
#define MANAGE_PAGE {manage_title,manage_summary,manage_rows,manage_label,manage_icon, \
    manage_checked,manage_apply,manage_committed,0,0,manage_settings}

/* The switch in ADJ: a root row after the module pages, under the GRKit
   title, so its page is Enable and its summary Enable: On or Enable: Off.
   The page has two rows, Off first as on each module page, then On: row r
   gives CORE.OFF !r. The root row shows the Modules tile, with a line
   through it while GRKit is off. The page shows whether GRKit runs, also
   where the mode dial turned it off; On there turns it on until the dial
   goes to another position, and the switch keeps its value
   (runtime/mode_dial.h: dial_suspend). While an update over Wi-Fi waits, the
   root row names it and has the Modules tile with a dot, and the page has a
   third row, Update, under the GRKit title. The page opens on that row, and
   OK on it asks to install it (runtime/menu_update.h: update_row). */
#define SWITCH_ROW_UPDATE 2U
static void dial_suspend(volatile u32 *h,u32 off);
static const u16 *update_title(volatile u32 *h);
static u32 switch_update(volatile u32 *h) { return h[GRKIT_HOST_UPDATE/4]==GRKIT_UPDATE_WAITING; }
static const u16 *switch_title(volatile u32 *h) {
    return switch_update(h) && h[GRKIT_HOST_MENU_CURSOR/4]==SWITCH_ROW_UPDATE ? grkit_title : text(h,TEXT_ENABLE);
}
static const u16 *switch_summary(volatile u32 *h) {
    return switch_update(h) ? update_title(h) : text(h,TEXT_SWITCH+manage_grkit_off(h));
}
/* The MENU row: Enable GRKit. */
static const u16 *switch_menu_label(volatile u32 *h) { return text(h,TEXT_SWITCH+2); }
static u32 switch_rows(volatile u32 *h) { (void)h; return 2; }
static const u16 *switch_value_text(volatile u32 *h,u32 off) { return text(h,off ? TEXT_OFF : TEXT_ON); }
static u32 switch_page_rows(volatile u32 *h) { return switch_update(h) ? SWITCH_ROW_UPDATE+1U : SWITCH_ROW_UPDATE; }
static const u16 *switch_label(volatile u32 *h,u32 row) {
    return row==SWITCH_ROW_UPDATE ? update_title(h) : switch_value_text(h,!row);
}
static u32 switch_icon(volatile u32 *h,u32 row) {
    if(h[GRKIT_HOST_MENU_LEVEL/4]==MENU_ROOT)
        return switch_update(h) ? GRKIT_ICON_MODULES_UPDATE : manage_grkit_off(h) ? GRKIT_ICON_MODULES_OFF : GRKIT_ICON_MODULES;
    if(row==SWITCH_ROW_UPDATE) return GRKIT_ICON_UPDATE;
    return row ? GRKIT_ICON_MODULES : GRKIT_ICON_OFF;
}
static u32 switch_checked(volatile u32 *h,u32 row) { return row<SWITCH_ROW_UPDATE && (!row)==manage_grkit_off(h); }
static void switch_apply(volatile u32 *h,u32 row) {
    /* The Update row only asks, on OK. An ADJ exit on it changes nothing. */
    if(row>=SWITCH_ROW_UPDATE) return;
    manage_set_all_off(h,!row);
    if(row && h[GRKIT_HOST_SERVICES/4]) dial_suspend(h,0);
}
static u32 switch_committed(volatile u32 *h) { return switch_update(h) ? SWITCH_ROW_UPDATE : !manage_grkit_off(h); }
#define SWITCH_PAGE {switch_title,switch_summary,switch_page_rows,switch_label,switch_icon, \
    switch_checked,switch_apply,switch_committed,0,0,0}
/* The MENU row opens the value page of this one setting at once
   (menu_rows_controller), titled Enable GRKit: On, then Off, as the Enable
   of a module. */
static const Setting switch_settings[SETTING_ROWS]={
    {switch_menu_label,switch_rows,switch_value_text,manage_all_off,manage_set_all_off},
};

/* The GRKit Settings row of MENU opens a settings page of the core, titled
   GRKit Settings (runtime/menu_settings.h: CORE_PAGE), and its group rows
   the pages of the groups (GROUP_PAGE).
   Enable at Start: On, Off, then Keep Last. On and Off are the texts of the
   switch. A choice applies at the next start; the switch keeps its value in
   this session. Distance Unit: Meters, then Feet, at once. */
static u32 start_handle(volatile u32 *h) { return h[GRKIT_HOST_MANAGE/4] ? manage_word(h,MANAGE_START) : 0; }
static u32 start_value(volatile u32 *h) {
    u32 at=start_handle(h);
    return at ? setting_value(h,at-1) : MANAGE_START_KEEP;
}
static void start_set(volatile u32 *h,u32 value) {
    u32 at=start_handle(h);
    if(at && value<MANAGE_START_VALUES) {
        setting_store(h,at-1,value);
        manage_copy(h);
    }
}
static const u16 *start_label(volatile u32 *h) { return text(h,TEXT_START); }
static u32 start_values(volatile u32 *h) { (void)h; return MANAGE_START_VALUES; }
static const u16 *start_value_text(volatile u32 *h,u32 value) {
    if(value==MANAGE_START_KEEP) return text(h,TEXT_START+1);
    return switch_value_text(h,value==MANAGE_START_OFF);
}
static u32 unit_handle(volatile u32 *h) { return h[GRKIT_HOST_MANAGE/4] ? manage_word(h,MANAGE_UNIT) : 0; }
/* Whether the camera shows its focus distances in feet. */
static u32 unit_feet(volatile u32 *h) {
    u32 at=unit_handle(h);
    return at && setting_value(h,at-1)==MANAGE_UNIT_FEET;
}
static u32 unit_value(volatile u32 *h) { return unit_feet(h) ? MANAGE_UNIT_FEET : MANAGE_UNIT_METERS; }
static void unit_set(volatile u32 *h,u32 value) {
    u32 at=unit_handle(h);
    if(at && value<MANAGE_UNIT_VALUES) {
        setting_store(h,at-1,value);
        manage_copy(h);
    }
}
static const u16 *unit_label(volatile u32 *h) { return text(h,TEXT_UNIT+1); }
static u32 unit_values(volatile u32 *h) { (void)h; return MANAGE_UNIT_VALUES; }
static const u16 *unit_value_text(volatile u32 *h,u32 value) { return text(h,TEXT_UNIT+2+(value==MANAGE_UNIT_FEET)); }
static const u16 *core_settings_title(volatile u32 *h) { return text(h,TEXT_UNIT); }
static u32 raw_handle(volatile u32 *h) { return h[GRKIT_HOST_MANAGE/4] ? manage_word(h,MANAGE_RAW) : 0; }
static u32 raw_value(volatile u32 *h) {
    u32 at=raw_handle(h);
    return at && setting_value(h,at-1)==MANAGE_RAW_ON ? MANAGE_RAW_ON : MANAGE_RAW_OFF;
}
static void raw_set(volatile u32 *h,u32 value) {
    u32 at=raw_handle(h);
    if(at && value<MANAGE_RAW_VALUES) {
        setting_store(h,at-1,value);
        manage_copy(h);
    }
}
static const u16 *raw_label(volatile u32 *h) { return text(h,TEXT_RAW); }
static u32 battery_handle(volatile u32 *h) { return h[GRKIT_HOST_MANAGE/4] ? manage_word(h,MANAGE_BATTERY) : 0; }
/* Whether the simple information of the live view shows the battery icon. */
static u32 battery_simple(volatile u32 *h) {
    u32 at=battery_handle(h);
    return at && setting_value(h,at-1)==1U;
}
static void battery_set(volatile u32 *h,u32 value) {
    u32 at=battery_handle(h);
    if(at && value<MANAGE_BATTERY_VALUES) {
        setting_store(h,at-1,value);
        manage_copy(h);
    }
}
static const u16 *battery_label(volatile u32 *h) { return text(h,TEXT_BATTERY); }
static u32 goodbye_handle(volatile u32 *h) { return h[GRKIT_HOST_MANAGE/4] ? manage_word(h,MANAGE_GOODBYE) : 0; }
/* Whether the power-off shows the picture of the card. */
static u32 goodbye_custom(volatile u32 *h) {
    u32 at=goodbye_handle(h);
    return at && setting_value(h,at-1)==MANAGE_GOODBYE_ON;
}
static void goodbye_set(volatile u32 *h,u32 value) {
    u32 at=goodbye_handle(h);
    if(at && value<MANAGE_GOODBYE_VALUES) {
        setting_store(h,at-1,value);
        manage_copy(h);
    }
}
static const u16 *goodbye_label(volatile u32 *h) { return text(h,TEXT_GOODBYE); }
static u32 goodbye_text_handle(volatile u32 *h) {
    return h[GRKIT_HOST_MANAGE/4] ? manage_word(h,MANAGE_GOODBYE_TEXT) : 0;
}
/* Whether the camera draws its text over the picture of the power-off:
   without the setting, as the camera. */
static u32 goodbye_text_shown(volatile u32 *h) {
    u32 at=goodbye_text_handle(h);
    return !at || setting_value(h,at-1)!=MANAGE_GOODBYE_TEXT_OFF;
}
static void goodbye_text_set(volatile u32 *h,u32 value) {
    u32 at=goodbye_text_handle(h);
    if(at && value<MANAGE_GOODBYE_TEXT_VALUES) {
        setting_store(h,at-1,value);
        manage_copy(h);
    }
}
static const u16 *goodbye_text_label(volatile u32 *h) { return text(h,TEXT_GOODBYE+1); }
static u32 playback_info_handle(volatile u32 *h) {
    return h[GRKIT_HOST_MANAGE/4] ? manage_word(h,MANAGE_PLAYBACK_INFO) : 0;
}
/* Whether playback lists the GRKit settings of its photo. */
static u32 playback_info_on(volatile u32 *h) {
    u32 at=playback_info_handle(h);
    return at && setting_value(h,at-1)==MANAGE_PLAYBACK_INFO_ON;
}
static void playback_info_set(volatile u32 *h,u32 value) {
    u32 at=playback_info_handle(h);
    if(at && value<MANAGE_PLAYBACK_INFO_VALUES) {
        setting_store(h,at-1,value);
        manage_copy(h);
    }
}
static const u16 *playback_info_label(volatile u32 *h) { return text(h,TEXT_PLAYBACK_INFO); }
static u32 battery_percent_handle(volatile u32 *h) {
    return h[GRKIT_HOST_MANAGE/4] ? manage_word(h,MANAGE_BATTERY_PERCENT) : 0;
}
/* Whether the battery icon shows the charge as a number. */
static u32 battery_percent_on(volatile u32 *h) {
    u32 at=battery_percent_handle(h);
    return at && setting_value(h,at-1)==1U;
}
static void battery_percent_set(volatile u32 *h,u32 value) {
    u32 at=battery_percent_handle(h);
    if(at && value<MANAGE_BATTERY_PERCENT_VALUES) {
        setting_store(h,at-1,value);
        manage_copy(h);
    }
}
static const u16 *battery_percent_label(volatile u32 *h) { return text(h,TEXT_BATTERY_PERCENT); }
static u32 keep_look_handle(volatile u32 *h) {
    return h[GRKIT_HOST_MANAGE/4] ? manage_word(h,MANAGE_KEEP_LOOK) : 0;
}
static u32 keep_look_value(volatile u32 *h) {
    u32 at=keep_look_handle(h), value=at ? setting_value(h,at-1) : 0;
    return value<MANAGE_KEEP_LOOK_VALUES ? value : 0;
}
/* The look matrix (i16[9]) of a kept color in the look of Partial Color Base. */
static u32 keep_look_matrix(volatile u32 *h) {
    return (u32)h+GRKIT_HOST_KEEP_LOOKS+keep_look_value(h)*18U;
}
/* Give `record` kept color `stored` (runtime/keep_color.h) in the look of
   Partial Color Base, with its hue sectors for the curves of the record. */
static void keep_color_set(volatile u32 *h,u32 record,u32 stored) {
    keep_color_apply(record,stored,keep_look_matrix(h),(u32)h+GRKIT_HOST_BASE_GAMMA,(u32)h+GRKIT_HOST_KEEP_SCRATCH);
}
/* Store the look, and give each kept color of a monochrome effect its
   matrix: the next live-view frame builds them again. */
static void keep_look_set(volatile u32 *h,u32 value) {
    u32 at=keep_look_handle(h), i, record;
    if(!at || value>=MANAGE_KEEP_LOOK_VALUES) return;
    setting_store(h,at-1,value);
    manage_copy(h);
    for(i=0;i<h[GRKIT_HOST_COUNT/4];++i) {
        record=h[GRKIT_HOST_RECORDS/4]+i*GRKIT_RECORD_SIZE;
        if((WORD(record,GRKIT_RECORD_MONOCHROME)&2U) && BYTE(record,GRKIT_RECORD_TONING))
            keep_color_set(h,record,BYTE(record,GRKIT_RECORD_TONING));
    }
    ++h[GRKIT_HOST_PARAMETER_CHANGES/4];
}
static const u16 *keep_look_label(volatile u32 *h) { return text(h,TEXT_KEEP_LOOK); }
static u32 keep_look_values(volatile u32 *h) { (void)h; return MANAGE_KEEP_LOOK_VALUES; }
static const u16 *keep_look_value_text(volatile u32 *h,u32 value) { return text(h,TEXT_KEEP_LOOK+1U+value); }
static u32 follow_handle(volatile u32 *h) {
    return h[GRKIT_HOST_MANAGE/4] ? manage_word(h,MANAGE_FOLLOW) : 0;
}
/* Whether a new Film Look sets the settings of its film. */
static u32 follow_on(volatile u32 *h) {
    u32 at=follow_handle(h);
    return at && setting_value(h,at-1)==1U;
}
static void follow_set(volatile u32 *h,u32 value) {
    u32 at=follow_handle(h);
    if(at && value<MANAGE_FOLLOW_VALUES) {
        setting_store(h,at-1,value);
        manage_copy(h);
    }
}
static const u16 *follow_label(volatile u32 *h) { return text(h,TEXT_FOLLOW_FILM); }
static u32 exposure_preview_handle(volatile u32 *h) {
    return h[GRKIT_HOST_MANAGE/4] ? manage_word(h,MANAGE_EXPOSURE_PREVIEW) : 0;
}
/* Whether the live view shows the exposure of the shot: without the
   setting, as the camera. */
static u32 exposure_preview_on(volatile u32 *h) {
    u32 at=exposure_preview_handle(h);
    return !at || setting_value(h,at-1)!=MANAGE_EXPOSURE_PREVIEW_OFF;
}
/* The hooks read the copy, the value + 1 (runtime/framing.S:
   EXPOSURE_PREVIEW_COPY_OFF, EXPOSURE_PREVIEW_COPY_ON), so a change applies
   at the next frame. */
_Static_assert(MANAGE_EXPOSURE_PREVIEW_OFF+1U==1U && MANAGE_EXPOSURE_PREVIEW_ON+1U==2U,
               "runtime/framing.S reads 1 in the copy as Off and 2 as On");
static void exposure_preview_set(volatile u32 *h,u32 value) {
    u32 at=exposure_preview_handle(h);
    if(at && value<MANAGE_EXPOSURE_PREVIEW_VALUES) {
        setting_store(h,at-1,value);
        manage_copy(h);
    }
}
static const u16 *exposure_preview_label(volatile u32 *h) { return text(h,TEXT_EXPOSURE_PREVIEW); }
/* The focus settings (runtime/focus.h). focus_changed applies a change at
   once. */
static void focus_changed(volatile u32 *h);
#define FOCUS_SETTING_ACCESS(name,offset,label) \
    static u32 name##_handle(volatile u32 *h) { return h[GRKIT_HOST_MANAGE/4] ? manage_word(h,offset) : 0; } \
    static u32 name##_on(volatile u32 *h) { u32 at=name##_handle(h); return at && setting_value(h,at-1)==1U; } \
    static void name##_set(volatile u32 *h,u32 value) { \
        u32 at=name##_handle(h); \
        if(!at || value>=MANAGE_FOCUS_VALUES) return; \
        setting_store(h,at-1,value); manage_copy(h); focus_changed(h); } \
    static const u16 *name##_label(volatile u32 *h) { return text(h,TEXT_FOCUS+(label)); }
FOCUS_SETTING_ACCESS(low_af,MANAGE_LOW_AF,1U)
FOCUS_SETTING_ACCESS(afc_fast,MANAGE_AFC_FAST,2U)
FOCUS_SETTING_ACCESS(af_snap,MANAGE_AF_SNAP,3U)
FOCUS_SETTING_ACCESS(snap_set,MANAGE_SNAP_SET,4U)
FOCUS_SETTING_ACCESS(snap_dial,MANAGE_SNAP_DIAL,7U)
#undef FOCUS_SETTING_ACCESS
/* Snap Distances lists Native, then Close. */
static u32 snap_set_values(volatile u32 *h) { (void)h; return MANAGE_FOCUS_VALUES; }
static u32 snap_set_value(volatile u32 *h) { return snap_set_on(h); }
static const u16 *snap_set_value_text(volatile u32 *h,u32 value) { return text(h,TEXT_FOCUS+5U+(value?1U:0U)); }
static u32 utc_offset_handle(volatile u32 *h) {
    return h[GRKIT_HOST_MANAGE/4] ? manage_word(h,MANAGE_UTC_OFFSET) : 0;
}
static u32 utc_offset_value(volatile u32 *h) {
    u32 at=utc_offset_handle(h), value;
    if(!at) return MANAGE_UTC_OFFSET_OFF;
    value=setting_value(h,at-1);
    return value<MANAGE_UTC_OFFSET_VALUES ? value : MANAGE_UTC_OFFSET_OFF;
}
static void utc_offset_set(volatile u32 *h,u32 value) {
    u32 at=utc_offset_handle(h);
    if(at && value<MANAGE_UTC_OFFSET_VALUES) {
        setting_store(h,at-1,value);
        manage_copy(h);
    }
}
static const u16 *utc_offset_label(volatile u32 *h) { return text(h,TEXT_UTC_OFFSET); }
static u32 utc_offset_values(volatile u32 *h) { (void)h; return MANAGE_UTC_OFFSET_VALUES; }
/* The text of value `value`: Off, else "UTC+05:30", in the entry of the
   value of a long value page (runtime/menu_listed.h: value_entry), from
   where the page shows it. */
static volatile u32 *value_entry(volatile u32 *h,u32 k);
static const u16 *utc_offset_value_text(volatile u32 *h,u32 value) {
    volatile u16 *to;
    char offset[UTC_OFFSET_CHARS];
    u32 i;
    if(value==MANAGE_UTC_OFFSET_OFF || value>=MANAGE_UTC_OFFSET_VALUES || !h[GRKIT_HOST_SERVICES/4])
        return switch_value_text(h,1);
    utc_offset_format(utc_offsets[value-1U],offset);
    to=(volatile u16 *)(value_entry(h,value)+MENU_VALUE_TEXT/4);
    to[0]='U'; to[1]='T'; to[2]='C';
    for(i=0;i<UTC_OFFSET_CHARS;++i) to[3U+i]=(u16)offset[i];
    return (const u16 *)to;
}
_Static_assert(MANAGE_UTC_OFFSET_VALUES<=MENU_VALUES_MAX,"A long value page holds each offset");
#define START_SETTING {start_label,start_values,start_value_text,start_value,start_set}
#define UNIT_SETTING {unit_label,unit_values,unit_value_text,unit_value,unit_set}
#define KEEP_LOOK_SETTING {keep_look_label,keep_look_values,keep_look_value_text,keep_look_value,keep_look_set}
/* The value page of an On/Off setting lists On, then Off, as Enable GRKit:
   row 0 is On. Each stores 1 for On. */
static u32 onoff_values(volatile u32 *h) { (void)h; return 2; }
#define ONOFF_ROWS(name,on) \
    static u32 name##_row(volatile u32 *h) { return !on(h); } \
    static void name##_choose(volatile u32 *h,u32 row) { if(row<2U) name##_set(h,!row); }
ONOFF_ROWS(raw,raw_value)
ONOFF_ROWS(battery,battery_simple)
ONOFF_ROWS(goodbye,goodbye_custom)
ONOFF_ROWS(goodbye_text,goodbye_text_shown)
ONOFF_ROWS(playback_info,playback_info_on)
ONOFF_ROWS(battery_percent,battery_percent_on)
ONOFF_ROWS(follow,follow_on)
ONOFF_ROWS(exposure_preview,exposure_preview_on)
ONOFF_ROWS(low_af,low_af_on)
ONOFF_ROWS(afc_fast,afc_fast_on)
ONOFF_ROWS(af_snap,af_snap_on)
ONOFF_ROWS(snap_dial,snap_dial_on)
#define ONOFF_SETTING(name) {name##_label,onoff_values,switch_value_text,name##_row,name##_choose}
#define SNAP_SET_SETTING {snap_set_label,snap_set_values,snap_set_value_text,snap_set_value,snap_set_set}
#define UTC_OFFSET_SETTING \
    {utc_offset_label,utc_offset_values,utc_offset_value_text,utc_offset_value,utc_offset_set}
static const Setting core_settings[16]={START_SETTING,UNIT_SETTING,ONOFF_SETTING(raw),ONOFF_SETTING(battery),
    ONOFF_SETTING(goodbye),ONOFF_SETTING(goodbye_text),ONOFF_SETTING(playback_info),ONOFF_SETTING(battery_percent),
    KEEP_LOOK_SETTING,ONOFF_SETTING(exposure_preview),ONOFF_SETTING(low_af),ONOFF_SETTING(afc_fast),
    ONOFF_SETTING(af_snap),SNAP_SET_SETTING,UTC_OFFSET_SETTING,ONOFF_SETTING(snap_dial)};
#endif
#endif
