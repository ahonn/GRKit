#ifndef GRKIT_MENU_SETTINGS_H
#define GRKIT_MENU_SETTINGS_H
/* The native settings page: a borrowed MENU submenu and its value pages,
   which show the settings of a module page (runtime/menu.c). */
/* The native settings page of a root row (MenuPage::settings). GRKit opens the
   MENU submenu SETTINGS_SUBMENU from ADJ, as the Fn page opens. While
   GRKIT_HOST_SETTINGS holds the module + 1, the submenu reads a private copy
   of its kind table entry with the rows of the module (1 to SUBMENU_ROWS),
   and the value pages of the rows show and set the settings of the module.
   Row i opens the borrowed value page SETTINGS_PAGES[i], whose title is the
   row label SETTINGS_ROW_TEXTS[i]. The text hooks show the
   module title, the row labels, and the values. A value view, and the label
   of a row past the labels of the entry, shows the text ID
   SETTINGS_TITLE_TEXT, so that the text hooks find the view.

   The settings block (GRKIT_TEXT_SETTINGS): the entry and the value methods
   of its rows, the descriptors of the title and of the row labels, then for
   each view the view and its descriptor: the submenu value of each row, the
   value page rows, then the labels past those of the entry.

   The return to ADJ is a controller change, which ends the page. ADJ
   refreshes also while GRKit opens the page (leave), so its refresh must not
   end the page. */
#ifndef SETTINGS_MAP
#define SETTINGS_MAP(address) ((volatile u32 *)MENU_TEXT(address))
#endif
/* The rows whose labels the kind table entry has room for. */
#define SETTINGS_LABEL_ROWS ((SUBMENU_KIND_CONTROLLERS-SUBMENU_KIND_LABELS)/2U)
#define SETTINGS_LABELS ((SUBMENU_KIND_VALUES+8*SUBMENU_ROWS+7)&~7U)
#define SETTINGS_VIEWS (SETTINGS_LABELS+(1+SUBMENU_ROWS)*8)
/* The view slots: the value of each row, the value page rows, then the
   labels past SETTINGS_LABEL_ROWS. */
#define SETTINGS_LABEL_SLOT(row) (SUBMENU_ROWS+SETTING_VALUES+(row)-SETTINGS_LABEL_ROWS)
#define SETTINGS_VIEW_SLOTS SETTINGS_LABEL_SLOT(SUBMENU_ROWS)
_Static_assert(SUBMENU_KIND_SIZE<=SETTINGS_LABELS &&
               SETTINGS_VIEWS+SETTINGS_VIEW_SLOTS*12<=GRKIT_TEXT_PARAMETER_TITLE-GRKIT_TEXT_SETTINGS,
               "The settings page fits its block");
/* The kind table entry has room for the labels of SETTINGS_LABEL_ROWS rows
   and the controllers of SETTINGS_BORROWED rows: a later label shows in a
   view slot (menu_settings_row_label), and a later row opens the value page
   of row SETTINGS_ALIAS (menu_settings_row_controller), which then shows
   that row (SETTINGS_OPEN_ROW). The value methods of all rows follow the
   entry in the private copy. */
#define SETTINGS_BORROWED 5U
#define SETTINGS_ALIAS 0U
_Static_assert(SETTINGS_LABEL_ROWS<=SETTING_ROWS &&
               SUBMENU_KIND_CONTROLLERS+4*SETTINGS_BORROWED<=SUBMENU_KIND_ROW_KINDS,
               "The entry holds the labels and controllers");
static const u32 settings_pages[SETTINGS_BORROWED]=SETTINGS_PAGES;
static const u16 settings_row_texts[SETTINGS_LABEL_ROWS]=SETTINGS_ROW_TEXTS;
/* Whether controller `current` is the borrowed submenu or one of its value
   pages, whose texts a settings page gives (menu_text_override). */
static u32 settings_shows(u32 current) {
    u32 i;
    if(current==SETTINGS_SUBMENU) return 1;
    for(i=0;i<SETTINGS_BORROWED;++i) if(current==settings_pages[i]) return 1;
    return 0;
}
static volatile u32 *settings_block(volatile u32 *h) { return SETTINGS_MAP(GRKIT_TEXT(h)+GRKIT_TEXT_SETTINGS); }
/* GRKIT_HOST_SETTINGS: the module + 1, SETTINGS_ONE for the one value page
   of a page setting (choice_one), and SETTINGS_FN while the Fn adjustments
   that a row of the page opened show (menu_settings_controller). */
#define SETTINGS_ONE 0x10000U
#define SETTINGS_FN 0x20000U
/* A child opened from a module in MENU returns to that module page. */
#define SETTINGS_PARENT 0x40000U
/* A page that GRKit Settings opens, a group or ADJ Order, returns to GRKit
   Settings. */
#define SETTINGS_IN_CORE 0x80000U
/* A module that the More Modules page opens returns to that page. */
#define SETTINGS_IN_MORE 0x100000U
#define SETTINGS_PARENTS (SETTINGS_PARENT|SETTINGS_IN_CORE|SETTINGS_IN_MORE)
#define MENU_GROUP_TARGET 0x2000f60U
#define MENU_RETURN_CONTROLLER 0x200004aU
/* The MENU controller that a module page returns to, as the submenu holds
   it (settings_note_return): the ID differs between the cameras.
   MENU_RETURN_CONTROLLER, the one of GR III, serves until a change from a
   page of MENU. */
static u32 menu_return(volatile u32 *h) {
    u32 id=h[GRKIT_HOST_SERVICES/4] ? services_word(h,SERVICES_MENU+MENU_ROWS_RETURN)[0] : 0;
    return id ? id : MENU_RETURN_CONTROLLER;
}
/* BaseController fields shared by the four supported firmware builds. Back
   sets the flag before ChangeController; its asynchronous completion clears
   the old instance's return target when that flag is still set. */
#define SETTINGS_RETURN_TARGET 0x150U
#define SETTINGS_BACK_PENDING 0x154U
/* SubMenuController fields shared by the supported builds: OK saves the
   cursor of the page in the halfword at SUBMENU_CURSORS + 2 * the byte at
   SUBMENU_CURSOR_SLOT, and the draw of the page puts the cursor on that row.
   A parent page and its child share the submenu, so the child's OK leaves
   its own row there. */
#define SUBMENU_CURSOR_SLOT 0x175U
#define SUBMENU_CURSORS 0x176U
/* The row past SETTINGS_BORROWED whose value page SETTINGS_ALIAS shows, or
   0: bits 24 to 31. */
#define SETTINGS_OPEN_ROW 24U
#define SETTINGS_OPEN_ROWS 0xff000000U
static void settings_value_leave(volatile u32 *h);
static u32 settings_value_row(volatile u32 *h);
static u32 settings_alias(volatile u32 *h,u32 page);
static volatile u32 *check_list(volatile u32 *h,u32 which);
static u32 ui_keyboard_on(volatile u32 *h,u32 controller,const volatile u16 *text,u32 limit,void (*done)(u32),u32 arg);
static void settings_value_again(volatile u32 *h,u32 back);
#include "menu_listed.h"
#include "wireless.h"
/* The page of GRKit Settings in the GRKit section of MENU, which has no ADJ
   page. Its rows: Update while an update over Wi-Fi waits (update_setting),
   Enable at Start while the switch shows, the groups of the settings of
   the core that have a setting (core_groups), Mode Dial
   (runtime/menu_dial.h), and ADJ Order while ADJ shows a module. A group and
   ADJ Order open their pages
   (MENU_GROUP_PAGE_TARGET, MENU_ADJ_TARGET, runtime/menu_section.h), whose
   MENU returns here. The rows are the rows of the page as it opened
   (MENU_ROWS_CORE_KINDS), as a text hook must not read the module pages.
   A group page holds settings only, no page. It can have more rows than
   SETTINGS_BORROWED: a later row opens the value page of SETTINGS_ALIAS. A
   submenu that the firmware built before INSTALL shows only its first
   rows until the next start. */
#define CORE_PAGE (LISTED_PAGE+1U)
/* The groups, in the order of GRKit Settings, and the page of group g. */
#define CORE_GROUP_SHOOTING 0U
#define CORE_GROUP_DISPLAY 1U
#define CORE_GROUP_FOCUS 2U
#define CORE_GROUP_SHUTDOWN 3U
#define CORE_GROUPS 4U
#define GROUP_PAGE(g) (CORE_PAGE+1U+(g))
#define CORE_ROW_DIAL 0U
#define CORE_ROW_ADJ 1U
#define CORE_ROW_START 2U
#define CORE_ROW_UPDATE 3U
/* Group g is the row kind CORE_ROW_GROUP + g. */
#define CORE_ROW_GROUP 4U
/* The most rows of GRKit Settings: Update, Enable at Start, each group, Mode
   Dial, and ADJ Order. MENU_ROWS_CORE_KINDS holds CORE_ROW_BITS for each. */
#define CORE_ROWS (CORE_GROUPS+4U)
#define CORE_ROW_BITS 3U
_Static_assert(CORE_ROWS<=SUBMENU_ROWS && CORE_ROWS*CORE_ROW_BITS<=24U &&
               CORE_ROW_GROUP+CORE_GROUPS<=1U<<CORE_ROW_BITS,
               "The submenu and MENU_ROWS_CORE_KINDS hold each row of GRKit Settings");
#define MENU_ADJ_TARGET 0x2000fa0U
#define MENU_GROUP_PAGE_TARGET 0x2000fc0U
static const Setting *dial_menu_setting(void);
static void dial_page_opens(volatile u32 *h);
static const u16 *adj_order_label(volatile u32 *h) { return text(h,TEXT_ADJ); }
static const u16 *adj_order_text(volatile u32 *h,u32 value) { (void)h; (void)value; return no_value_text; }
static u32 adj_order_select(volatile u32 *h,u32 controller,u32 value) {
    (void)h; (void)controller; (void)value;
    return MENU_ADJ_TARGET;
}
static const Setting adj_order_setting={adj_order_label,one_value,adj_order_text,no_value,no_set,adj_order_select,
    SETTING_ACTION};
/* The settings of each group, as indexes of core_settings
   (runtime/manage.h), in the order of its page. */
#define CORE_GROUP_MAX 5U
static const u8 core_groups[CORE_GROUPS][CORE_GROUP_MAX]={
    /* Shooting Settings: Uncropped RAW, Partial Color Base, Exposure
       Preview, UTC Offset. */
    {2U,8U,9U,14U,0xffU},
    /* Display Settings: Distance Unit, Simplified Info. Battery, Battery
       Percentage, Effect Icons in Playback. */
    {1U,3U,7U,6U,0xffU},
    /* Focus Settings: Low-Light AF, AF-C Fast, AF to Snap, Snap Distances,
       Snap Dial. */
    {10U,11U,12U,13U,15U},
    /* Shutdown Screen: Custom Picture, Show Text. */
    {4U,5U,0xffU,0xffU,0xffU},
};
/* Whether setting `index` of core_settings shows: the module list has it,
   and Enable at Start shows with the switch. Enable at Start is a row of
   GRKit Settings, not of a group. The module list has Exposure Preview
   only on a build with its hooks (runtime/install_modules.h). */
static u32 core_setting_shown(volatile u32 *h,u32 index) {
    switch(index) {
    case 0U: return manage_switch_shown(h) && start_handle(h);
    case 1U: return unit_handle(h)!=0;
    case 2U: return raw_handle(h)!=0;
    case 3U: return battery_handle(h)!=0;
    case 4U: return goodbye_handle(h)!=0;
    case 5U: return goodbye_text_handle(h)!=0;
    case 6U: return playback_info_handle(h)!=0;
    case 7U: return battery_percent_handle(h)!=0;
    case 8U: return keep_look_handle(h)!=0;
    case 9U: return exposure_preview_handle(h)!=0;
    case 10U: return low_af_handle(h)!=0;
    case 11U: return afc_fast_handle(h)!=0;
    case 12U: return af_snap_handle(h)!=0;
    case 13U: return snap_set_handle(h)!=0;
    case 14U: return utc_offset_handle(h)!=0;
    case 15U: return snap_dial_handle(h)!=0;
    default: return 0;
    }
}
/* The setting of row `row` of group g, or 0 past its rows. */
static const Setting *core_group_row(volatile u32 *h,u32 g,u32 row) {
    u32 i, index;
    if(g>=CORE_GROUPS) return 0;
    for(i=0;i<CORE_GROUP_MAX;++i) {
        index=core_groups[g][i];
        if(index==0xffU || !core_setting_shown(h,index)) continue;
        if(!row) return core_settings+index;
        --row;
    }
    return 0;
}
static u32 core_group_rows(volatile u32 *h,u32 g) {
    u32 n=0;
    while(core_group_row(h,g,n)) ++n;
    return n;
}
_Static_assert(CORE_GROUP_MAX<=SETTING_ROWS,"A group page has a row for each setting");
/* The name of group g: TEXT_DISPLAY holds Display Settings, then Shooting
   Settings and Shutdown Screen, and TEXT_FOCUS Focus Settings. */
static const u16 *core_group_label(volatile u32 *h,u32 g) {
    static const u8 names[CORE_GROUPS]={1U,0U,0U,2U};
    if(g==CORE_GROUP_FOCUS) return text(h,TEXT_FOCUS);
    return text(h,TEXT_DISPLAY+names[g<CORE_GROUPS ? g : 0U]);
}
/* The group whose page is open, or CORE_GROUPS. */
static u32 core_group_open(volatile u32 *h) {
    u32 page=(h[GRKIT_HOST_SETTINGS/4]&0xffffU)-1U;
    return page>=GROUP_PAGE(0) && page<GROUP_PAGE(CORE_GROUPS) ? page-GROUP_PAGE(0) : CORE_GROUPS;
}
#define CORE_GROUP_SETTING(g) \
    static const u16 *core_group_label_##g(volatile u32 *h) { return core_group_label(h,g); } \
    static u32 core_group_select_##g(volatile u32 *h,u32 controller,u32 value) { \
        (void)h; (void)controller; (void)value; return MENU_GROUP_PAGE_TARGET+(g); }
CORE_GROUP_SETTING(0) CORE_GROUP_SETTING(1) CORE_GROUP_SETTING(2) CORE_GROUP_SETTING(3)
_Static_assert(CORE_GROUPS==4U,"A setting for each group");
static const Setting core_group_settings[CORE_GROUPS]={
    {core_group_label_0,one_value,adj_order_text,no_value,no_set,core_group_select_0,SETTING_ACTION},
    {core_group_label_1,one_value,adj_order_text,no_value,no_set,core_group_select_1,SETTING_ACTION},
    {core_group_label_2,one_value,adj_order_text,no_value,no_set,core_group_select_2,SETTING_ACTION},
    {core_group_label_3,one_value,adj_order_text,no_value,no_set,core_group_select_3,SETTING_ACTION},
};
/* Update: an update over Wi-Fi waits for the confirmation on the camera
   (GRKIT_HOST_UPDATE). The row shows from the resident loader's notice of
   the update until the next power-on; About GRKit opens its page too
   (runtime/menu_section.h). The page opens with the confirm box over it
   (menu_select_start). Execute confirms the update, and the resident loader
   then makes it run at the next power-on. Execute and Cancel both return to
   the page that opened it, as MENU does: About GRKit or GRKit Settings. After
   the confirmation, the row reads Restart to apply. */
#include "menu_update.h"
static const u16 *update_label(volatile u32 *h) { return text(h,TEXT_UPDATE); }
static u32 update_values(volatile u32 *h) { (void)h; return 1; }
static const u16 *update_value_text(volatile u32 *h,u32 value) {
    (void)value;
    return update_confirmed(h) ? text(h,TEXT_RESTART) : text(h,TEXT_UPDATE+1);
}
static u32 update_value(volatile u32 *h) { (void)h; return 0; }
/* OK on the page asks again if its box could not open. MENU returns. */
static u32 update_select(volatile u32 *h,u32 controller,u32 value) {
    if(value==SETTING_BACK || !update_waiting(h)) return 0;
    update_ask_menu(h,controller);
    return 1;
}
static const Setting update_setting={update_label,update_values,update_value_text,update_value,no_set,update_select,
    SETTING_OWN_PAGE,update_value,update_title};
static volatile u32 *core_kinds(volatile u32 *h) { return services_word(h,SERVICES_MENU+MENU_ROWS_CORE_KINDS); }
static void core_refresh(volatile u32 *h) {
    u32 kinds=0, n=0, g;
    manage_adj_refresh(h);
    if(update_shown(h)) kinds|=CORE_ROW_UPDATE<<(CORE_ROW_BITS*n++);
    if(core_setting_shown(h,0U)) kinds|=CORE_ROW_START<<(CORE_ROW_BITS*n++);
    for(g=0;g<CORE_GROUPS;++g) if(core_group_rows(h,g)) kinds|=(CORE_ROW_GROUP+g)<<(CORE_ROW_BITS*n++);
    kinds|=CORE_ROW_DIAL<<(CORE_ROW_BITS*n++);
    if(manage_adj_count(h)>0) kinds|=CORE_ROW_ADJ<<(CORE_ROW_BITS*n++);
    core_kinds(h)[0]=kinds|n<<24;
}
static u32 core_rows(volatile u32 *h) { return core_kinds(h)[0]>>24; }
/* The setting of row `row` of GRKit Settings, or 0. */
static const Setting *core_row_setting(volatile u32 *h,u32 row) {
    u32 kind;
    if(row>=core_rows(h)) return 0;
    kind=core_kinds(h)[0]>>(CORE_ROW_BITS*row)&((1U<<CORE_ROW_BITS)-1U);
    if(kind>=CORE_ROW_GROUP) return kind-CORE_ROW_GROUP<CORE_GROUPS ? core_group_settings+(kind-CORE_ROW_GROUP) : 0;
    if(kind==CORE_ROW_START) return core_settings;
    if(kind==CORE_ROW_UPDATE) return &update_setting;
    return kind==CORE_ROW_DIAL ? dial_menu_setting() : &adj_order_setting;
}
#define CORE_ROW(n) \
    static const u16 *core_label_##n(volatile u32 *h) { const Setting *s=core_row_setting(h,n); return s ? s->label(h) : no_value_text; } \
    static u32 core_values_##n(volatile u32 *h) { const Setting *s=core_row_setting(h,n); return s ? s->values(h) : 0; } \
    static const u16 *core_text_##n(volatile u32 *h,u32 value) { \
        const Setting *s=core_row_setting(h,n); return s ? s->value_text(h,value) : no_value_text; } \
    static u32 core_get_##n(volatile u32 *h) { const Setting *s=core_row_setting(h,n); return s ? s->get(h) : 0; } \
    static void core_set_##n(volatile u32 *h,u32 value) { const Setting *s=core_row_setting(h,n); if(s) s->set(h,value); }
CORE_ROW(0) CORE_ROW(1) CORE_ROW(2) CORE_ROW(3) CORE_ROW(4) CORE_ROW(5) CORE_ROW(6) CORE_ROW(7)
_Static_assert(CORE_ROWS==8U,"A row of the page for each row of GRKit Settings");
static const Setting core_page_settings[CORE_ROWS]={
    {core_label_0,core_values_0,core_text_0,core_get_0,core_set_0},
    {core_label_1,core_values_1,core_text_1,core_get_1,core_set_1},
    {core_label_2,core_values_2,core_text_2,core_get_2,core_set_2},
    {core_label_3,core_values_3,core_text_3,core_get_3,core_set_3},
    {core_label_4,core_values_4,core_text_4,core_get_4,core_set_4},
    {core_label_5,core_values_5,core_text_5,core_get_5,core_set_5},
    {core_label_6,core_values_6,core_text_6,core_get_6,core_set_6},
    {core_label_7,core_values_7,core_text_7,core_get_7,core_set_7},
};
/* The rows of the page of the open group (core_group_open). */
#define CORE_GROUP_ROW(n) \
    static const u16 *core_group_row_label_##n(volatile u32 *h) { \
        const Setting *s=core_group_row(h,core_group_open(h),n); return s ? s->label(h) : no_value_text; } \
    static u32 core_group_row_values_##n(volatile u32 *h) { \
        const Setting *s=core_group_row(h,core_group_open(h),n); return s ? s->values(h) : 0; } \
    static const u16 *core_group_row_text_##n(volatile u32 *h,u32 value) { \
        const Setting *s=core_group_row(h,core_group_open(h),n); return s ? s->value_text(h,value) : no_value_text; } \
    static u32 core_group_row_get_##n(volatile u32 *h) { \
        const Setting *s=core_group_row(h,core_group_open(h),n); return s ? s->get(h) : 0; } \
    static void core_group_row_set_##n(volatile u32 *h,u32 value) { \
        const Setting *s=core_group_row(h,core_group_open(h),n); if(s) s->set(h,value); }
CORE_GROUP_ROW(0) CORE_GROUP_ROW(1) CORE_GROUP_ROW(2) CORE_GROUP_ROW(3) CORE_GROUP_ROW(4)
static const Setting core_group_page_settings[CORE_GROUP_MAX]={
    {core_group_row_label_0,core_group_row_values_0,core_group_row_text_0,core_group_row_get_0,core_group_row_set_0},
    {core_group_row_label_1,core_group_row_values_1,core_group_row_text_1,core_group_row_get_1,core_group_row_set_1},
    {core_group_row_label_2,core_group_row_values_2,core_group_row_text_2,core_group_row_get_2,core_group_row_set_2},
    {core_group_row_label_3,core_group_row_values_3,core_group_row_text_3,core_group_row_get_3,core_group_row_set_3},
    {core_group_row_label_4,core_group_row_values_4,core_group_row_text_4,core_group_row_get_4,core_group_row_set_4},
};
_Static_assert(CORE_GROUP_MAX==5U,"A row of the group page for each setting of a group");
/* The More Modules page: a row for each listed module past the
   MENU_ROWS_SHOWN modules with an own row in MENU (menu_rows_install), in
   the default order, as its row in MENU (listed_texts). OK opens the page
   of the module, whose MENU returns here. After them, a row counts the
   module files that GRKit did not load, as it loads MANAGE_MODULES at most.
   It does nothing. */
#define MORE_PAGE GROUP_PAGE(CORE_GROUPS)
#define MENU_MORE_TARGET 0x2000fd0U
_Static_assert(MENU_GROUP_PAGE_TARGET+CORE_GROUPS<=MENU_MORE_TARGET && SUBMENU_ROWS<=16U,"The targets have own IDs");
static u32 listed_texts(volatile u32 *h,u32 module,const u16 **label,const u16 **value);
/* The listed module of row `row`, or MANAGE_MODULES past the modules. */
static u32 more_module(volatile u32 *h,u32 row) {
    u32 i, skip=services_word(h,SERVICES_MENU+MENU_ROWS_SHOWN)[0]+row;
    for(i=0;i<manage_count(h);++i) if(manage_status(h,i)!=MANAGE_COLOR_ONLY && !skip--) return i;
    return MANAGE_MODULES;
}
static u32 more_rows(volatile u32 *h) {
    u32 n=0;
    while(more_module(h,n)<MANAGE_MODULES) ++n;
    return n+(manage_word(h,MANAGE_OVERFLOW)!=0);
}
static const u16 *more_title(volatile u32 *h) { return text(h,TEXT_MORE); }
static const u16 *more_label(volatile u32 *h,u32 row) {
    const u16 *label, *value;
    u32 module=more_module(h,row);
    if(module>=MANAGE_MODULES) return text(h,TEXT_MORE+1);
    listed_texts(h,module,&label,&value);
    return label;
}
static const u16 *more_text(volatile u32 *h,u32 row) {
    const u16 *label, *value;
    u32 module=more_module(h,row), n=manage_word(h,MANAGE_OVERFLOW);
    if(module>=MANAGE_MODULES) return n && n<=MANAGE_MODULES ? manage_positions[n-1U] : no_value_text;
    listed_texts(h,module,&label,&value);
    return value;
}
static u32 more_select(volatile u32 *h,u32 row) { return more_module(h,row)<MANAGE_MODULES ? MENU_MORE_TARGET+row : 0; }
#define MORE_ROW(n) \
    static const u16 *more_label_##n(volatile u32 *h) { return more_label(h,n); } \
    static const u16 *more_text_##n(volatile u32 *h,u32 value) { (void)value; return more_text(h,n); } \
    static u32 more_select_##n(volatile u32 *h,u32 controller,u32 value) { \
        (void)controller; (void)value; return more_select(h,n); }
MORE_ROW(0) MORE_ROW(1) MORE_ROW(2) MORE_ROW(3) MORE_ROW(4) MORE_ROW(5) MORE_ROW(6) MORE_ROW(7)
MORE_ROW(8) MORE_ROW(9) MORE_ROW(10) MORE_ROW(11) MORE_ROW(12) MORE_ROW(13) MORE_ROW(14) MORE_ROW(15)
static const Setting more_settings[SUBMENU_ROWS]={
    {more_label_0,one_value,more_text_0,no_value,no_set,more_select_0,SETTING_ACTION},
    {more_label_1,one_value,more_text_1,no_value,no_set,more_select_1,SETTING_ACTION},
    {more_label_2,one_value,more_text_2,no_value,no_set,more_select_2,SETTING_ACTION},
    {more_label_3,one_value,more_text_3,no_value,no_set,more_select_3,SETTING_ACTION},
    {more_label_4,one_value,more_text_4,no_value,no_set,more_select_4,SETTING_ACTION},
    {more_label_5,one_value,more_text_5,no_value,no_set,more_select_5,SETTING_ACTION},
    {more_label_6,one_value,more_text_6,no_value,no_set,more_select_6,SETTING_ACTION},
    {more_label_7,one_value,more_text_7,no_value,no_set,more_select_7,SETTING_ACTION},
    {more_label_8,one_value,more_text_8,no_value,no_set,more_select_8,SETTING_ACTION},
    {more_label_9,one_value,more_text_9,no_value,no_set,more_select_9,SETTING_ACTION},
    {more_label_10,one_value,more_text_10,no_value,no_set,more_select_10,SETTING_ACTION},
    {more_label_11,one_value,more_text_11,no_value,no_set,more_select_11,SETTING_ACTION},
    {more_label_12,one_value,more_text_12,no_value,no_set,more_select_12,SETTING_ACTION},
    {more_label_13,one_value,more_text_13,no_value,no_set,more_select_13,SETTING_ACTION},
    {more_label_14,one_value,more_text_14,no_value,no_set,more_select_14,SETTING_ACTION},
    {more_label_15,one_value,more_text_15,no_value,no_set,more_select_15,SETTING_ACTION},
};
/* The settings of page `module`, or 0. */
static const Setting *settings_of(volatile u32 *h,u32 module,u32 one) {
    if(module==LISTED_PAGE) return listed_settings;
    if(module==SWITCH_MODULE) return switch_settings;
    if(module==CORE_PAGE) return core_page_settings;
    if(module>=GROUP_PAGE(0) && module<GROUP_PAGE(CORE_GROUPS)) return core_group_page_settings;
    if(module==MORE_PAGE) return more_settings;
    if(module>=MODULE_TOTAL) return 0;
    if(one) { menu_page(h,module); return choice_one; }
    return menu_page(h,module)->settings;
}
/* The settings of the open page, or 0. */
static const Setting *settings_page(volatile u32 *h) {
    return settings_of(h,(h[GRKIT_HOST_SETTINGS/4]&0xffffU)-1,h[GRKIT_HOST_SETTINGS/4]&SETTINGS_ONE);
}
/* The rows of the open page: the row count of the private entry. */
static u32 settings_rows(volatile u32 *h) { return ((volatile u8 *)settings_block(h))[SUBMENU_KIND_ROWS]; }
/* The settings of the open page for row `setting`, or 0 for a row that the
   page does not have: the native code also asks the value pages of rows
   past the count, and a short page has no entry for them. */
static const Setting *settings_row_page(volatile u32 *h,u32 setting) {
    const Setting *page=settings_page(h);
    return page && setting<settings_rows(h) ? page : 0;
}
static u32 menu_rows_controller(volatile u32 *h,u32 id);
static void settings_open(volatile u32 *h,u32 module,u32 one);
/* The row of the value page of borrowed page `page`: a later row after it
   opened the page of SETTINGS_ALIAS. */
static u32 settings_alias(volatile u32 *h,u32 page) {
    u32 open=h[GRKIT_HOST_SETTINGS/4]>>SETTINGS_OPEN_ROW;
    return page==SETTINGS_ALIAS && open ? open : page;
}
/* The borrowed page that shows the value page of row `row`. */
static u32 settings_borrowed(u32 row) { return row<SETTINGS_BORROWED ? row : SETTINGS_ALIAS; }
/* Whether row `setting` of the open page is long: its value page keeps each
   value in an entry (value_entry), up to MENU_VALUES_MAX values. An Options
   row is long, and a row with more values than the value slots, such as Film
   Stock. A long value page shows on an own controller with a row view for
   each value (menu_check_controller). */
_Static_assert(GRKIT_TEXT_RECORDS+1<=MENU_VALUES_MAX,"Film Stock shows Off and each effect");
static u32 settings_options(volatile u32 *h,const Setting *page,u32 setting) {
    const Setting *b;
    return page==listed_settings && listed_kind(h,setting,&b)==LISTED_OPTIONS;
}
/* The setting that row `setting` of `page` shows: listed_setting on the
   listed page, which delegates its rows. */
static const Setting *settings_row_setting(volatile u32 *h,const Setting *page,u32 setting) {
    if(!page) return 0;
    if(page==listed_settings) return listed_setting(h,setting);
    if(page==core_page_settings) return core_row_setting(h,setting);
    if(page==core_group_page_settings) return core_group_row(h,core_group_open(h),setting);
    return page+setting;
}
static u32 settings_flags(volatile u32 *h,const Setting *page,u32 setting) {
    const Setting *s=settings_row_setting(h,page,setting);
    return s ? s->flags : 0;
}
static u32 settings_long(volatile u32 *h,const Setting *page,u32 setting) {
    return settings_options(h,page,setting) || page[setting].values(h)>SETTING_VALUES ||
           settings_flags(h,page,setting)&SETTING_OWN_PAGE;
}
/* Each SelectMenu of the camera shares one SelectMenuController. Its
   constructor builds a radio row view for each row of the longest native
   kind (SELECT_MENU_ROWS), maybe before INSTALL. A long value page shows on
   an own controller instead: the controller factory gives the open long
   value page (CHECK_ID) the checkbox page for an options page, else the
   radio page. Each is built once, with checkbox rows (CheckBoxListLineView)
   or radio rows, and the list init of the constructor appends rows: the
   factory appends more until the page has a row view for each value. So
   each native list keeps its own rows. */
static volatile u32 *check_word(volatile u32 *h,u32 at) { return services_word(h,SERVICES_CHECK+at); }
static volatile u32 *check_list(volatile u32 *h,u32 which) { return check_word(h,CHECK_LISTS+which*8); }
static u32 check_row(u32 line) { return line && MENU_OBJECT_WORD(line,0)==CHECK_LINE_VTABLE; }
/* The row views that the value page of row `setting` has: those of the own
   page that shows it, or the rows of the shared controller. */
static u32 settings_long_rows(volatile u32 *h,u32 setting) {
    u32 which;
    if(!h[GRKIT_HOST_SERVICES/4] || !check_word(h,CHECK_ID)[0] || check_word(h,CHECK_SETTING)[0]!=setting)
        return SELECT_MENU_ROWS;
    which=settings_options(h,settings_page(h),setting) ? CHECK_PAGE_CHECKBOX : CHECK_PAGE_RADIO;
    return check_word(h,which==CHECK_PAGE_RADIO ? CHECK_RADIO : CHECK_PAGE)[0] ? check_list(h,which)[1] : SELECT_MENU_ROWS;
}
static u32 settings_values(volatile u32 *h,const Setting *page,u32 setting) {
    u32 n=page[setting].values(h), most=SETTING_VALUES;
    if(settings_long(h,page,setting)) {
        most=settings_long_rows(h,setting);
        if(most>MENU_VALUES_MAX) most=MENU_VALUES_MAX;
    }
    return n<most ? n : most;
}
static void settings_forget_all(volatile u32 *h);
/* Append rows to page `which` until it has `need` row views. */
static void check_rows(volatile u32 *h,u32 which,u32 need) {
    volatile u32 *list=check_list(h,which);
    u8 types[MENU_VALUES_MAX];
    u32 i,add;
    if(need>MENU_VALUES_MAX) need=MENU_VALUES_MAX;
    if(!list[0] || list[1]>=need) return;
    add=need-list[1];
    for(i=0;i<add;++i)
        types[i]=(u8)(which==CHECK_PAGE_RADIO ? check_word(h,CHECK_RADIO_TYPE)[0] : CHECK_LINE_TYPE);
    MENU_VIEW4(FW_LIST_INIT,list[0],(u32)types,add,check_word(h,CHECK_HEIGHT)[0]);
    list[1]=need;
}
/* The event method of an own page is menu_select_event: the vtable of the
   page is a copy with slot SELECT_EVENT_SLOT replaced, so a box can show on
   the page and the page can take OK. The copy also replaces Start and Stop
   (menu_select_start). The vtable layout of the controllers is the same on
   each build of a family. */
#define SELECT_EVENT_SLOT 10U
/* The rows of an action target MENU_ACTION_TARGET + the row, which no
   controller has. */
#define MENU_ACTION_TARGET 0x2000f80U
/* Start the open own value page again, as its values changed, or return to
   the settings page (`back`). Both keep the return of the value page. */
static void settings_value_again(volatile u32 *h,u32 back) {
    u32 setting=check_word(h,CHECK_SETTING)[0];
    u32 page=check_word(h,settings_options(h,settings_page(h),setting) ? CHECK_PAGE : CHECK_RADIO)[0];
    if(!page || !check_word(h,CHECK_ID)[0]) return;
    CALL3(FW_CHANGE_CONTROLLER)(page,back ? SETTINGS_SUBMENU : check_word(h,CHECK_ID)[0],0x10000000);
}
/* Return from the open own value page to the controller that opened it,
   as MENU does: a page that a row of MENU opens returns to MENU, and a row
   of a settings page to that page. */
static void settings_value_leave(volatile u32 *h) {
    u32 setting=check_word(h,CHECK_SETTING)[0];
    u32 page=check_word(h,settings_options(h,settings_page(h),setting) ? CHECK_PAGE : CHECK_RADIO)[0], target;
    if(!page || !check_word(h,CHECK_ID)[0]) return;
    target=MENU_OBJECT_WORD(page,SETTINGS_RETURN_TARGET);
    CALL3(FW_CHANGE_CONTROLLER)(page,target ? target : SETTINGS_SUBMENU,0x10000000);
}
/* Open the keyboard from the own value page `controller` of MENU, which
   the keyboard returns to, with `text` of at most `limit` characters: 1, or
   0 as ui_keyboard_prepare refuses. */
static u32 ui_keyboard_on(volatile u32 *h,u32 controller,const volatile u16 *text,u32 limit,void (*done)(u32),u32 arg) {
    if(!ui_keyboard_prepare(h,text,limit,done,arg)) return 0;
    CALL3(FW_CHANGE_CONTROLLER)(controller,KEYBOARD_CONTROLLER,check_word(h,CHECK_ID)[0]);
    return 1;
}
/* A controller change to `id`: a box on an own page ends unless the page
   stays, as a half-press leaves it. */
static void ui_page_box_leave(volatile u32 *h,u32 id) {
    u32 i, page;
    if(!h[GRKIT_HOST_SERVICES/4]) return;
    wireless_page_ends(h,id);
    /* A change to another controller, as to the keyboard, ends the wait for
       the events that follow a taken OK: until the change runs and stops
       the page, the page takes each event (menu_select_event). A start of
       the same page again (settings_value_again) keeps the wait: the events
       reach the page after it starts again. */
    if(id!=check_word(h,CHECK_ID)[0]) check_word(h,CHECK_EAT)[0]=0;
    for(i=0;i<2;++i) {
        page=check_word(h,i==CHECK_PAGE_RADIO ? CHECK_RADIO : CHECK_PAGE)[0];
        if(ui_box_on(h,page) && id!=check_word(h,CHECK_ID)[0]) ui_close(h);
    }
}
/* The events of an own value page. While a box of the core shows on the
   page, the box takes the keys; MENU is Cancel. The page can take OK for a
   row (Setting::select). The firmware gives an event that the method
   returns 0 for to its default handler, so a taken event returns 1. After
   OK and MENU, the page also gets SELECT_EV_CANCEL (MENU only) and
   SELECT_EV_DONE, which would return the page: after a taken OK or MENU,
   they are taken too. A half-press sends EV_HALF_PRESS, the same confirm,
   and EV_OK_REQUEST, which leaves MENU with the value under the cursor, as
   on a native page: they are not OK, so the page and its box do nothing with
   them, and a box on the page closes without its action as the page ends
   (ui_page_box_leave). A new key ends the wait for them. */
#define EAT_HALF_PRESS 2U
static void view_events_end(volatile u32 *h);
A32_ENTRY u32 menu_select_event(u32 controller,const u16 *event) {
    volatile u32 *h=menu_header();
    u32 kind=*event, which=controller==check_word(h,CHECK_RADIO)[0] ? CHECK_PAGE_RADIO : CHECK_PAGE_CHECKBOX;
    u32 native=check_word(h,CHECK_VTABLES+which*CHECK_VTABLE_SIZE)[0], back;
    volatile u32 *eat=check_word(h,CHECK_EAT);
    const Setting *setting;
    if(h[GRKIT_HOST_SERVICES/4]) {
        /* The post of a change to another controller changed CHECK_ID, and
           the change has not run: the page takes each event until it
           stops. */
        if(controller==check_word(h,CHECK_SHOWN)[0] && check_word(h,CHECK_ID)[0]!=check_word(h,CHECK_SHOWN_ID)[0])
            return 1;
        if(kind==EV_HALF_PRESS) {
            eat[0]=EAT_HALF_PRESS;
            return CALL2(WORD(native,4U*SELECT_EVENT_SLOT))(controller,(u32)event);
        }
        if(eat[0]==EAT_HALF_PRESS) {
            if(kind==EV_SWITCH || kind==EV_SWITCH_END || kind==EV_OK_REQUEST) eat[0]=0;
            if(kind==EV_CONFIRM || kind==EV_OK_REQUEST) return CALL2(WORD(native,4U*SELECT_EVENT_SLOT))(controller,(u32)event);
        }
        if(eat[0]==1U && (kind==SELECT_EV_CANCEL || kind==SELECT_EV_DONE)) {
            if(kind==SELECT_EV_DONE) eat[0]=0;
            return 1;
        }
        back=kind==EV_SWITCH && menu_press(BYTE(WORD((u32)event,4),0),WORD(WORD((u32)event,4),4));
        if((kind!=EV_SWITCH || back) && wireless_key(h,controller,kind,back)) {
            if(kind==EV_CONFIRM || back) eat[0]=1;
            return 1;
        }
        if(ui_box_on(h,controller)) {
            back=kind==EV_SWITCH && menu_press(BYTE(WORD((u32)event,4),0),WORD(WORD((u32)event,4),4));
            /* Another switch leaves the page. */
            if(kind==EV_SWITCH && !back) return CALL2(WORD(native,4U*SELECT_EVENT_SLOT))(controller,(u32)event);
            /* After the box acts: a done that changes to another
               controller ends the wait (ui_page_box_leave), and the DONE
               that follows would then return the page a second time, over
               the cursor that the change set. */
            if(ui_modal(h)) ui_event(h,kind,back);
            if(kind==EV_CONFIRM || back) eat[0]=1;
            return 1;
        }
        /* OK on a value, or MENU, of a setting that takes it
           (Setting::select). */
        back=kind==EV_SWITCH && menu_press(BYTE(WORD((u32)event,4),0),WORD(WORD((u32)event,4),4));
        if(kind==EV_CONFIRM || back) {
            if(!back) eat[0]=0;
            setting=settings_row_setting(h,settings_page(h),check_word(h,CHECK_SETTING)[0]);
            if(setting && setting->flags&SETTING_OWN_PAGE && setting->select &&
               setting->select(h,controller,back ? SETTING_BACK : CALL1(FW_LIST_CURSOR)(check_list(h,which)[0]))) {
                eat[0]=1;
                return 1;
            }
        }
    }
    return CALL2(WORD(native,4U*SELECT_EVENT_SLOT))(controller,(u32)event);
}
_Static_assert(SELECT_VTABLE_SLOTS<=CHECK_VTABLE_SLOTS,"The services block holds the vtable copy");
_Static_assert(SELECT_STOP_SLOT<SELECT_VTABLE_SLOTS,"The copy holds Stop");
/* The native method `slot` of the own page `controller`. */
static u32 check_native(volatile u32 *h,u32 controller,u32 slot) {
    u32 which=controller==check_word(h,CHECK_RADIO)[0] ? CHECK_PAGE_RADIO : CHECK_PAGE_CHECKBOX;
    return WORD(check_word(h,CHECK_VTABLES+which*CHECK_VTABLE_SIZE)[0],4U*slot);
}
/* The firmware gives each event to the controller that the factory gives
   for the current ID. A controller change runs after its post: it stops the
   controller that the factory gives for the ID that leaves, then starts the
   controller of the new ID. CHECK_ID changes at the post
   (menu_settings_controller), so the own page that shows stays the
   controller of its ID until it stops (menu_check_controller). Its Stop
   then unregisters its canvases, so that its next Start can register them
   again. */
A32_ENTRY u32 menu_select_start(u32 controller,u32 id,u32 arg,u32 more) {
    volatile u32 *h=menu_header();
    u32 r=CALL4(check_native(h,controller,SELECT_START_SLOT))(controller,id,arg,more);
    check_word(h,CHECK_SHOWN)[0]=controller;
    check_word(h,CHECK_SHOWN_ID)[0]=id;
    /* The page of an update that waits is its confirm box. */
    if(id==check_word(h,CHECK_ID)[0] && update_waiting(h) &&
       settings_page(h)==core_page_settings &&
       settings_row_setting(h,core_page_settings,check_word(h,CHECK_SETTING)[0])==&update_setting)
        update_ask_menu(h,controller);
    if(id==check_word(h,CHECK_ID)[0]) wireless_page_starts(h,controller);
    return r;
}
A32_ENTRY u32 menu_select_stop(u32 controller) {
    volatile u32 *h=menu_header();
    u32 r=CALL1(check_native(h,controller,SELECT_STOP_SLOT))(controller);
    if(check_word(h,CHECK_SHOWN)[0]==controller) check_word(h,CHECK_SHOWN)[0]=0;
    return r;
}
static void check_override(volatile u32 *h,u32 which,u32 controller) {
    volatile u32 *at=check_word(h,CHECK_VTABLES+which*CHECK_VTABLE_SIZE);
    u32 vtable=MENU_OBJECT_WORD(controller,0), i;
    if(!vtable) return;
    at[0]=vtable;
    for(i=0;i<1U+SELECT_VTABLE_SLOTS;++i) at[1+i]=WORD(vtable-4U,4U*i);
    at[2+SELECT_EVENT_SLOT]=(u32)menu_select_event;
    at[2+SELECT_START_SLOT]=(u32)menu_select_start;
    at[2+SELECT_STOP_SLOT]=(u32)menu_select_stop;
    MENU_OBJECT_WORD(controller,0)=(u32)(at+2);
}
/* The controller of `id` (menu.S: menu_check_factory): the own page that
   shows for `id` until it stops, else the own page of the open long value
   page, else 0 for the native one. */
A32_ENTRY u32 menu_check_controller(u32 factory,u32 id) {
    volatile u32 *h=menu_header();
    const Setting *page;
    u32 which,setting,controller,title;
    volatile u32 *slot;
    (void)factory;
    if(!h[GRKIT_HOST_SERVICES/4] || !id) return 0;
    if(check_word(h,CHECK_SHOWN)[0] && id==check_word(h,CHECK_SHOWN_ID)[0]) return check_word(h,CHECK_SHOWN)[0];
    if(id!=check_word(h,CHECK_ID)[0]) return 0;
    page=settings_page(h);
    setting=check_word(h,CHECK_SETTING)[0];
    if(!page || setting>=settings_rows(h)) return 0;
    which=settings_options(h,page,setting) ? CHECK_PAGE_CHECKBOX : CHECK_PAGE_RADIO;
    slot=check_word(h,which==CHECK_PAGE_RADIO ? CHECK_RADIO : CHECK_PAGE);
    controller=slot[0];
    if(!controller) {
        controller=MENU_VIEW1(FW_ALLOCATE,SELECT_MENU_SIZE);
        if(!controller) return 0;
        check_word(h,CHECK_BUILD)[0]=1+which;
        MENU_VIEW1(FW_SELECT_MENU_NEW,controller);
        check_word(h,CHECK_BUILD)[0]=0;
        check_override(h,which,controller);
        slot[0]=controller;
    }
    /* The controller keeps its views and the text ID of its title, and its
       title view measures its text only when that ID changes. Each own page
       has the same title ID, so a longer title was cut to the width of the
       title before it, as the name of a recipe after Recipes. Set the ID
       again, so that the title measures the text of this page. */
    title=MENU_OBJECT_WORD(controller,SELECT_TITLE_STRING);
    if(title) {
        u32 text=MENU_OBJECT_HALF(title,STRING_VIEW_TEXT);
        MENU_VIEW3(FW_STRING_VIEW_RESET,title,0,0);
        MENU_VIEW3(FW_STRING_VIEW_RESET,title,text,0);
    }
    check_rows(h,which,page[setting].values(h));
    return controller;
}
/* The rows of a SelectMenuController list: while an own page is built, its
   list, its rows, and the row height, with checkbox rows for the checkbox
   page. */
A32_ENTRY void menu_check_lines(u32 list,u32 types,u32 count,u32 height) {
    volatile u32 *h=menu_header();
    u32 i,build=h[GRKIT_HOST_SERVICES/4] ? check_word(h,CHECK_BUILD)[0] : 0;
    if(build) {
        volatile u32 *at=check_list(h,build-1);
        if(build-1==CHECK_PAGE_CHECKBOX)
            for(i=0;i<count;++i) MENU_OBJECT_BYTE(types,i)=CHECK_LINE_TYPE;
        else if(count) check_word(h,CHECK_RADIO_TYPE)[0]=MENU_OBJECT_BYTE(types,0);
        check_word(h,CHECK_HEIGHT)[0]=height;
        at[0]=list;
        at[1]=count;
    }
    MENU_VIEW4(FW_LIST_INIT,list,types,count,height);
}
/* The start shows the radio dot of the current value only: a checkbox row
   keeps its checkbox. */
A32_ENTRY void menu_check_dot(u32 line,u32 shown) {
    volatile u32 *h=menu_header();
    if(check_row(line)) return;
    /* The cursor of a page with its own cursor (Setting::cursor) shows the
       mark only on the stored value. */
    if(shown && h[GRKIT_HOST_SERVICES/4] && check_word(h,CHECK_ID)[0]) {
        const Setting *s=settings_row_setting(h,settings_page(h),check_word(h,CHECK_SETTING)[0]);
        if(s && s->cursor && s->cursor(h)!=s->get(h)) shown=0;
    }
    MENU_VIEW2(FW_ROW_DOT,line,shown);
}
/* The title view of the shared native value page (CHECK_TITLE), or 0. The
   view must still show the title ID of a borrowed page, so that a view that
   the menu freed and reused is never reset. */
static u32 settings_title_view(volatile u32 *h) {
    u32 view=check_word(h,CHECK_TITLE)[0], id, i;
    if(!view) return 0;
    id=MENU_OBJECT_HALF(view,STRING_VIEW_TEXT);
    for(i=0;i<SETTINGS_BORROWED;++i) if(id==settings_row_texts[i]) return view;
    return 0;
}
/* A controller change to `id`: returns the controller to change to. A MENU
   row of a module opens its settings page (menu_rows_controller). The page
   ends at any controller outside it. */
/* Playback starts the poll of Effect Icons in Playback (runtime/playback_info.h). */
static void playback_info_controller(volatile u32 *h,u32 id);
/* The row of Wireless Transfer in its MENU tab (runtime/menu_section.h). */
static void menu_wireless_row(volatile u32 *h);
/* The option of Wireless Transfer in playback (runtime/wireless_playback.h). */
static u32 wireless_option_text(volatile u32 *h,u32 id);
A32_ENTRY u32 menu_settings_controller(u32 id) {
    volatile u32 *h=menu_header();
    u32 i;
    /* A change to another controller ends a borrow of the keyboard
       (runtime/ui_keyboard.h). */
    ui_keyboard_change(h,id);
    if(h[GRKIT_HOST_SERVICES/4]) id=wireless_redirect(h,id);
    /* OK on an option: the value page stays, so the change does not happen. */
    if(h[GRKIT_HOST_SERVICES/4] && services_word(h,SERVICES_MENU+MENU_ROWS_STAY)[0]) {
        services_word(h,SERVICES_MENU+MENU_ROWS_STAY)[0]=0;
        return 0;
    }
    /* A box on an own value page ends when the page does. */
    ui_page_box_leave(h,id);
    /* OK on a row of an action: Setting::select gives the controller to
       change to, or 0, and the page stays. */
    if(h[GRKIT_HOST_SERVICES/4] && id>=MENU_ACTION_TARGET && id<MENU_ACTION_TARGET+SUBMENU_ROWS) {
        const Setting *s=settings_row_setting(h,settings_page(h),id-MENU_ACTION_TARGET);
        id=s && s->flags&SETTING_ACTION && s->select ? s->select(h,0,0) : 0;
        if(!id) return 0;
    }
    id=menu_rows_controller(h,id);
    menu_parameter_controller(h,id);
    /* An own page serves the long value page that opens now. The return to
       the settings page keeps it, as the submenu finds the row to put its
       cursor on from the page that returns. Any other controller gets the
       native one. */
    if(h[GRKIT_HOST_SERVICES/4] && id!=SETTINGS_SUBMENU) {
        check_word(h,CHECK_ID)[0]=0;
        for(i=0;i<SETTINGS_BORROWED;++i)
            if(id==settings_pages[i] && settings_page(h) && settings_alias(h,i)<settings_rows(h) &&
               settings_long(h,settings_page(h),settings_alias(h,i))) {
                check_word(h,CHECK_ID)[0]=id;
                check_word(h,CHECK_SETTING)[0]=settings_alias(h,i);
            }
    }
    /* The section title of MENU needs the controller that shows. The camera
       information page shows About GRKit only after the About GRKit row. */
    if(h[GRKIT_HOST_SERVICES/4]) {
        services_word(h,SERVICES_MENU+MENU_ROWS_CURRENT)[0]=id;
        if(id!=SHOOTING_CONTROLLER) snap_dial_close(h);
        if(id!=INFO_CONTROLLER) services_word(h,SERVICES_MENU+MENU_ROWS_ABOUT)[0]=0;
        view_events_end(h);
        playback_info_controller(h,id);
    }
    if(id==SETTINGS_SUBMENU) {
        h[GRKIT_HOST_SETTINGS/4]&=~(SETTINGS_FN|SETTINGS_OPEN_ROWS);
        /* A value page that opens from the settings page starts without
           the state of the last one. */
        if(h[GRKIT_HOST_SERVICES/4]) services_word(h,SERVICES_MENU+MENU_ROWS_PAGE_STATE)[0]=0;
        if(settings_page(h)) settings_forget_all(h);
        /* The page shows its rows and labels again on each start, as a value
           page can change them: Film Stock adds Parameters once an effect is
           committed, and an ADJ Order choice moves the modules. */
        if(settings_page(h)) {
            u32 parent=h[GRKIT_HOST_SETTINGS/4]&SETTINGS_PARENTS;
            settings_open(h,(h[GRKIT_HOST_SETTINGS/4]&0xffffU)-1,h[GRKIT_HOST_SETTINGS/4]&SETTINGS_ONE);
            h[GRKIT_HOST_SETTINGS/4]|=parent;
        }
        /* A module that ADJ Order moved keeps the cursor at its new row
           (settings_row). */
        if(h[GRKIT_HOST_SERVICES/4]) {
            u32 moved=services_word(h,SERVICES_MENU+MENU_ROWS_MOVED)[0];
            services_word(h,SERVICES_MENU+MENU_ROWS_MOVED)[0]=0;
            if(moved && moved<MENU_MOVED_SETTING && settings_page(h)==manage_settings)
                services_word(h,SERVICES_MENU+MENU_ROWS_BACK_ROW)[0]=manage_adj_row(h,moved-1U)+1U;
            /* The row of a setting keeps the cursor when the rows before it
               changed. */
            if(moved>=MENU_MOVED_SETTING && settings_page(h)==listed_settings) {
                const Setting *b;
                u32 row;
                for(row=0;row<listed_rows(h);++row)
                    if(listed_kind(h,row,&b)==moved-MENU_MOVED_SETTING)
                        services_word(h,SERVICES_MENU+MENU_ROWS_BACK_ROW)[0]=row+1U;
            }
        }
        return id;
    }
    for(i=0;i<SETTINGS_BORROWED;++i) if(id==settings_pages[i]) {
        if(settings_page(h)) settings_forget_all(h);
        /* Each value page that shows on the shared native controller has the
           title ID of its borrowed page, and the title view measures its text
           only when that ID changes. So a title was cut to the width of an
           earlier title with the same ID: Strength of Grain (row 1) after
           Color of Halation showed "Stren". Reset the view, so that the start
           of the page measures its title. An own page resets its own
           (menu_check_controller). */
        if(h[GRKIT_HOST_SERVICES/4] && check_word(h,CHECK_ID)[0]!=id) {
            u32 title=settings_title_view(h);
            if(title) MENU_VIEW3(FW_STRING_VIEW_RESET,title,0,0);
        }
        /* The Mode Dial page checks the native slots of the user modes
           before it shows (runtime/menu_dial.h). */
        if(h[GRKIT_HOST_SERVICES/4] && settings_page(h)==core_page_settings && settings_alias(h,i)<settings_rows(h) &&
           core_row_setting(h,settings_alias(h,i))==dial_menu_setting())
            dial_page_opens(h);
        /* An options page starts with its cursor on the first option. */
        if(h[GRKIT_HOST_SERVICES/4] && settings_page(h) && settings_alias(h,i)<settings_rows(h) &&
           settings_long(h,settings_page(h),settings_alias(h,i)))
            services_word(h,SERVICES_MENU+MENU_ROWS_STAY_ROW)[0]=0;
        return id;
    }
    /* The Fn adjustments that a row of the page opened return to the page,
       also after a half-press, which shows the shooting screen over them. */
    if((parameters_page(id) || (id==SHOOTING_CONTROLLER && menu_parameter_session())) &&
       h[GRKIT_HOST_SETTINGS/4]&SETTINGS_FN) return id;
    /* The keyboard that a page opened returns to it (ui_keyboard_prepare). */
    if(id==KEYBOARD_CONTROLLER && h[GRKIT_HOST_SERVICES/4] && ui_keyboard_borrowed(h)) return id;
    /* So does the View of a recipe (runtime/menu_recipes.h). */
    if(id==INFO_CONTROLLER && h[GRKIT_HOST_SERVICES/4] &&
       services_word(h,SERVICES_MENU+MENU_ROWS_ABOUT)[0]==MENU_ABOUT_RECIPE) return id;
    h[GRKIT_HOST_SETTINGS/4]=0;
    /* A native page that GRKit opened from ADJ returns to GRKit at the next
       ADJ (RETURN_PARAMETERS). The page, the shooting screen of a half-press,
       and ADJ keep that return. Any other screen, such as playback or MENU,
       ends it, so the next ADJ opens as a native ADJ does and its Fn works. */
    if(RETURN_STATE(h[GRKIT_HOST_RETURN/4])==RETURN_PARAMETERS && id!=ADJ_CONTROLLER &&
       !parameters_page(id) && id!=SHOOTING_CONTROLLER) h[GRKIT_HOST_RETURN/4]=0;
    return id;
}
/* A MENU group and its child reuse the same SubMenuController instance.
   Native Back would clear that instance's return target after starting the
   parent, leaving its next MENU press with nowhere to go. Treat only this
   self transition as a fresh start and restore the parent's top-level MENU
   target. ADJ and value-page returns keep their native Back semantics. */
/* A change from the submenu while it shows a page of MENU: keep the MENU
   controller that the submenu returns to (menu_return). A page that ADJ
   opened returns to ADJ, and a child to its parent, which is the submenu. */
static void settings_note_return(volatile u32 *h,u32 controller) {
    u32 module=h[GRKIT_HOST_SETTINGS/4]&0xffffU, target;
    if(!controller || !h[GRKIT_HOST_SERVICES/4] ||
       services_word(h,SERVICES_MENU+MENU_ROWS_CURRENT)[0]!=SETTINGS_SUBMENU) return;
    if(module!=LISTED_PAGE+1 && module!=CORE_PAGE+1 && module!=MORE_PAGE+1 && !(h[GRKIT_HOST_SETTINGS/4]&SETTINGS_PARENTS)) return;
    target=MENU_OBJECT_WORD(controller,SETTINGS_RETURN_TARGET);
    /* The targets of GRKit rows (0x2000f00 and later) are no controller. */
    if(target>>12!=SETTINGS_SUBMENU>>12 || (target&0xf00U)==0xf00U || settings_shows(target) ||
       target==ADJ_CONTROLLER || target==KEYBOARD_CONTROLLER || parameters_page(target)) return;
    services_word(h,SERVICES_MENU+MENU_ROWS_RETURN)[0]=target;
}
/* `arg` is the third argument of ChangeController (CONTROLLER_BACK for a
   return to the previous controller). */
A32_ENTRY u32 menu_settings_transition(u32 controller,u32 id,u32 arg) {
    volatile u32 *h=menu_header();
    u32 parent_back;
    settings_note_return(h,controller);
    parent_back=controller && h[GRKIT_HOST_SERVICES/4] &&
        (id==SETTINGS_SUBMENU || id==menu_return(h)) &&
        (h[GRKIT_HOST_SETTINGS/4]&SETTINGS_PARENTS) &&
        services_word(h,SERVICES_MENU+MENU_ROWS_CURRENT)[0]==SETTINGS_SUBMENU &&
        MENU_OBJECT_BYTE(controller,SETTINGS_BACK_PENDING);
    /* A step of the GRKit list of a RAW development (runtime/menu.c). */
    id=develop_list_next(h,controller,id);
    id=menu_settings_controller(id);
    /* ADJ opens after INSTALL: it opens GRKit (RETURN_POWERON). */
    h[GRKIT_HOST_RETURN/4]=controller_return(h[GRKIT_HOST_RETURN/4],id,arg);
    /* The type that a half-press on the native Image Control slot compares
       with (native_ic_chosen). */
    if(id==ADJ_CONTROLLER) h[GRKIT_HOST_ADJ_IC_TYPE/4]=MENU_NATIVE_IC_TYPE();
    if(parent_back && id==SETTINGS_SUBMENU) {
        MENU_OBJECT_BYTE(controller,SETTINGS_BACK_PENDING)=0;
        MENU_OBJECT_WORD(controller,SETTINGS_RETURN_TARGET)=menu_return(h);
    }
    return id;
}
/* The kind table that the submenu reads: the private entry at the index of
   the borrowed entry, or the native table. */
A32_ENTRY u32 menu_settings_kinds(void) {
    volatile u32 *h=menu_header();
    if(!settings_page(h)) return FW_SUBMENU_KINDS;
    return (u32)settings_block(h)-SETTINGS_SUBMENU_KIND*SUBMENU_KIND_SIZE;
}
/* The title view of a submenu page, before the page sets its title
   (menu.S: menu_settings_kinds_r3_1). The title setter sets the text ID of
   its string view (SUBMENU_TITLE_STRING), which measures its text only when
   the ID changes. Each GRKit page has the title ID of the borrowed entry
   (SETTINGS_TITLE_TEXT), so a longer title was cut to the width of the title
   before it. Reset the string view, as the Fn page does with its title
   (runtime/menu.c: menu_parameter_page_kinds). */
A32_ENTRY void menu_settings_title(u32 view) {
    u32 string=view ? MENU_OBJECT_WORD(view,SUBMENU_TITLE_STRING) : 0;
    if(string) MENU_VIEW3(FW_STRING_VIEW_RESET,string,0,0);
}
/* The kind table of the submenu draw, whose row list is `list`. The firmware
   builds one submenu and keeps it until power-off. A submenu that it built
   before INSTALL has the five row views of the stock constructor, not
   SUBMENU_ROWS (menu.S: menu_settings_build). So a page shows at most the
   rows that the list has views for: the draw, Down, and OK read the row count
   of the entry, and no row past the views of the list. */
A32_ENTRY u32 menu_settings_kinds_draw(u32 list) {
    volatile u32 *h=menu_header();
    if(settings_page(h)) {
        volatile u8 *rows=(volatile u8 *)settings_block(h)+SUBMENU_KIND_ROWS;
        u32 views=list_capacity(list);
        if(*rows>views) *rows=(u8)views;
    }
    return menu_settings_kinds();
}
/* The text hook finds the text of a view by its address. The native menu
   frees its views at each page change and reuses their addresses, so a view
   is in one slot or entry at most, and a page change forgets each view. */
static void settings_forget(volatile u32 *h,u32 view) {
    volatile u32 *block=settings_block(h);
    u32 i;
    for(i=0;i<SETTINGS_VIEW_SLOTS;++i) if(block[SETTINGS_VIEWS/4+i*3]==view) block[SETTINGS_VIEWS/4+i*3]=0;
    if(h[GRKIT_HOST_SERVICES/4])
        for(i=0;i<MENU_VALUES_MAX;++i)
            if(value_entry(h,i)[MENU_VALUE_VIEW/4]==view) value_entry(h,i)[MENU_VALUE_ROW/4]=value_entry(h,i)[MENU_VALUE_VIEW/4]=0;
}
static void settings_forget_all(volatile u32 *h) {
    volatile u32 *block=settings_block(h);
    u32 i;
    for(i=0;i<SETTINGS_VIEW_SLOTS;++i) block[SETTINGS_VIEWS/4+i*3]=0;
    if(h[GRKIT_HOST_SERVICES/4])
        for(i=0;i<MENU_VALUES_MAX;++i) value_entry(h,i)[MENU_VALUE_ROW/4]=value_entry(h,i)[MENU_VALUE_VIEW/4]=0;
}
/* Show `name` in `view` of value slot `slot`. Reset the text ID first: the
   view measures its text only when its ID changes. */
static void settings_view(volatile u32 *h,u32 slot,u32 view,const u16 *name) {
    volatile u32 *at=settings_block(h)+SETTINGS_VIEWS/4+slot*3;
    settings_forget(h,view);
    at[0]=view;
    descriptor(at+1,name);
    MENU_VIEW3(FW_STRING_VIEW_RESET,view,0,0);
}
/* OK on row `row` of the submenu: the controller that the row opens, which
   the entry gives (`native`) for a row up to SETTINGS_BORROWED. A later row
   opens its Fn adjustments, or the value page of SETTINGS_ALIAS for that
   row. A row of an action targets MENU_ACTION_TARGET + the row instead
   (menu_settings_controller). */
A32_ENTRY u32 menu_settings_row_controller(u32 native,u32 row) {
    volatile u32 *h=menu_header();
    const Setting *page=settings_page(h);
    u32 target;
    if(!page) return native;
    h[GRKIT_HOST_SETTINGS/4]&=~SETTINGS_OPEN_ROWS;
    if(row>=settings_rows(h)) return native;
    /* A row of an action has no value page (SETTING_ACTION). */
    target=settings_flags(h,page,row)&SETTING_ACTION ? MENU_ACTION_TARGET+row : 0;
    if(target) return target;
    if(row<SETTINGS_BORROWED) return native;
    h[GRKIT_HOST_SETTINGS/4]|=row<<SETTINGS_OPEN_ROW;
    return settings_fn_row(h,page,row) ? MENU_FN_TARGET : settings_pages[SETTINGS_ALIAS];
}
/* The label text ID of row `row` of the submenu, whose row view is `line`:
   the entry gives it (`native`) for a row up to SETTINGS_LABEL_ROWS. The
   label view measures its text only when its ID changes, and a GRKit page
   shows its labels with the IDs of the borrowed entry. So reset the label
   view of each row: of a GRKit page, as its text can change while its ID
   stays (ADJ Order moves the modules), and of a native page, which can have
   the IDs of the last GRKit page with other texts (Instant Review). */
A32_ENTRY u32 menu_settings_row_label(u32 native,u32 line,u32 row) {
    volatile u32 *h=menu_header();
    const Setting *page=settings_page(h);
    u32 view=MENU_OBJECT_WORD(line,ROW_LABEL_VIEW);
    if(!page) {
        if(view) MENU_VIEW3(FW_STRING_VIEW_RESET,view,0,0);
        return native;
    }
    if(row>=settings_rows(h)) return native;
    if(row<SETTINGS_LABEL_ROWS) {
        settings_forget(h,view);
        MENU_VIEW3(FW_STRING_VIEW_RESET,view,0,0);
        return native;
    }
    settings_view(h,SETTINGS_LABEL_SLOT(row),view,page[row].label(h));
    return SETTINGS_TITLE_TEXT;
}
/* The row of the open value page of the settings page, or SUBMENU_ROWS. */
static u32 settings_value_row(volatile u32 *h) {
    u32 current=services_word(h,SERVICES_MENU+MENU_ROWS_CURRENT)[0], i;
    for(i=0;i<SETTINGS_BORROWED;++i) if(current==settings_pages[i]) return settings_alias(h,i);
    return SUBMENU_ROWS;
}
/* The descriptor `n` of the texts of an options page with `name`. */
static u32 options_page_text(volatile u32 *h,u32 n,const u16 *name) {
    volatile u32 *at=services_word(h,SERVICES_MENU+MENU_ROWS_PAGE_TEXTS+n*8);
    descriptor(at,name);
    return (u32)at|1U;
}
/* The title of an options page: the page title, then Options, as
   "Framing Options", "프레이밍 옵션", or "画幅选项"; and of the list of an
   Order page, with Order. */
static const u16 *page_title_with(volatile u32 *h,u32 word) {
    volatile u16 *to=(volatile u16 *)services_word(h,SERVICES_MENU+MENU_ROWS_PAGE_TITLE);
    const u16 *title=listed_slot(h)<module_pages(h) ? menu_page(h,listed_slot(h))->title(h) : manage_name(h,listed(h));
    const u16 *options=text(h,word);
    u32 n=0;
    while(n<MENU_PAGE_TITLE_UNITS-20 && *title) to[n++]=*title++;
    if(menu_spaced()) to[n++]=' ';
    while(n<MENU_PAGE_TITLE_UNITS-1 && *options) to[n++]=*options++;
    to[n]=0;
    return (const u16 *)to;
}
static const u16 *options_title(volatile u32 *h) { return page_title_with(h,TEXT_OPTIONS); }
/* The text descriptor of a settings page text, with bit 0 set (the text hooks
   then select the font of the menu language), or 0. */
static u32 settings_text(volatile u32 *h,u32 view,u32 id) {
    volatile u32 *block=settings_block(h);
    const Setting *page=settings_page(h);
    u32 i;
    if(!page) return 0;
    if(h[GRKIT_HOST_SERVICES/4]) {
        u32 row=settings_value_row(h);
        /* The values of an open long value page. */
        if(id==SETTINGS_TITLE_TEXT && row<settings_rows(h) && settings_long(h,page,row))
            for(i=0;i<MENU_VALUES_MAX;++i)
                if(value_entry(h,i)[MENU_VALUE_VIEW/4]==view) return (u32)(value_entry(h,i)+MENU_VALUE_TEXT_AT/4)|1U;
        /* An options page: its title names the module, OK turns an option
           on or off, and MENU returns with the changes. */
        if(row<settings_rows(h) && settings_options(h,page,row)) {
            if(id==settings_row_texts[settings_borrowed(row)]) return options_page_text(h,0,options_title(h));
            /* The OK guide keeps the width of the native word. */
            if(id==SELECT_GUIDE_OK_TEXT && *text(h,TEXT_GUIDE)) return options_page_text(h,1,text(h,TEXT_GUIDE));
            if(id==SELECT_GUIDE_BACK_TEXT) return options_page_text(h,2,text(h,TEXT_GUIDE+1));
        }
        if(id==SELECT_GUIDE_OK_TEXT && row<settings_rows(h) && wireless_open(h) && wireless_guide_text(h))
            return options_page_text(h,1,wireless_guide_text(h));
        /* An own page with its own title (Setting::title). */
        if(row<settings_rows(h) && id==settings_row_texts[settings_borrowed(row)]) {
            const Setting *s=settings_row_setting(h,page,row);
            const u16 *title=s && s->title ? s->title(h) : 0;
            if(title) return options_page_text(h,0,title);
            /* The title of a native value page: keep its view, so that the
               next value page measures its title (menu_settings_controller). */
            if(!settings_long(h,page,row)) check_word(h,CHECK_TITLE)[0]=view;
        }
    }
    if(id==SETTINGS_TITLE_TEXT)
        for(i=0;i<SETTINGS_VIEW_SLOTS;++i)
            if(block[SETTINGS_VIEWS/4+i*3]==view) return (u32)(block+SETTINGS_VIEWS/4+i*3+1)|1U;
    if(id==SETTINGS_TITLE_TEXT) return (u32)(block+SETTINGS_LABELS/4)|1U;
    /* A row label, or the title of its value page. */
    for(i=0;i<SETTINGS_LABEL_ROWS && i<settings_rows(h);++i)
        if(id==settings_row_texts[i]) {
            u32 row=i<SETTINGS_BORROWED ? settings_alias(h,i) : i;
            return (u32)(block+SETTINGS_LABELS/4+(row+1)*2)|1U;
        }
    return 0;
}
/* The value method of submenu row `setting`, from the private entry. */
static void settings_row(u32 submenu,u32 row,u32 setting) {
    volatile u32 *h=menu_header();
    const Setting *page=settings_row_page(h,setting);
    if(!page) return;
    /* A return to a parent page puts the cursor on the row that opened the
       child (menu_rows_controller). The draw calls the value method of each
       row, then puts the cursor on the row that the saved cursor names, so
       the first value method writes it: a start of the page sets it before
       the draw. */
    if(h[GRKIT_HOST_SERVICES/4] && services_word(h,SERVICES_MENU+MENU_ROWS_BACK_ROW)[0]) {
        u32 back=services_word(h,SERVICES_MENU+MENU_ROWS_BACK_ROW)[0];
        services_word(h,SERVICES_MENU+MENU_ROWS_BACK_ROW)[0]=0;
        if(submenu) MENU_OBJECT_HALF(submenu,SUBMENU_CURSORS+2U*MENU_OBJECT_BYTE(submenu,SUBMENU_CURSOR_SLOT))=(u16)(back-1U);
    }
    settings_view(h,setting,MENU_OBJECT_WORD(row,ROW_VALUE_VIEW),page[setting].value_text(h,page[setting].get(h)));
    MENU_VIEW2(FW_ROW_VALUE,row,SETTINGS_TITLE_TEXT);
    fit_value(MENU_OBJECT_WORD(row,ROW_VALUE_VIEW));
    wireless_row_shows(h,setting,row);
}
/* The menu draws a row only when its page starts: show the news of the
   service on the open Wireless Transfer page. A page change forgets the views of
   the rows. */
static void wireless_redraw(volatile u32 *h) {
    u32 i, row, at;
    if(services_word(h,SERVICES_MENU+MENU_ROWS_CURRENT)[0]!=SETTINGS_SUBMENU || !wireless_open(h)) return;
    for(i=0;i<WIRELESS_ROWS;++i) {
        row=wireless_word(h,WIRELESS_ROW_VIEWS)[i];
        at=SETTINGS_VIEWS/4+(WIRELESS_FIRST_ROW+i)*3;
        if(row && settings_block(h)[at] && settings_block(h)[at]==MENU_OBJECT_WORD(row,ROW_VALUE_VIEW))
            settings_row(0,row,WIRELESS_FIRST_ROW+i);
    }
}
#define SETTINGS_VALUE(n) \
    A32_ENTRY void menu_settings_value_##n(u32 submenu,u32 row) { settings_row(submenu,row,n); }
SETTINGS_VALUE(0) SETTINGS_VALUE(1) SETTINGS_VALUE(2) SETTINGS_VALUE(3) SETTINGS_VALUE(4)
SETTINGS_VALUE(5) SETTINGS_VALUE(6) SETTINGS_VALUE(7) SETTINGS_VALUE(8) SETTINGS_VALUE(9)
SETTINGS_VALUE(10) SETTINGS_VALUE(11) SETTINGS_VALUE(12) SETTINGS_VALUE(13) SETTINGS_VALUE(14)
SETTINGS_VALUE(15)
/* The methods of the value page of borrowed page `setting`, which shows the
   value page of row settings_alias(setting). Each returns 0 for the native
   method, else its result + 1. The row count: */
A32_ENTRY u32 menu_settings_count(u32 unused,u32 unused2,u32 setting) {
    volatile u32 *h=menu_header();
    const Setting *page;
    (void)unused; (void)unused2;
    setting=settings_alias(h,setting);
    page=settings_row_page(h,setting);
    return page ? settings_values(h,page,setting)+1 : 0;
}
/* The text of value row `row` of the value page of row `setting`, which
   shows value `value`. The page draws each row at once: a long page keeps
   the view and the text of each value in its entry (value_entry), another
   page in its value slots. */
static u32 settings_draw(volatile u32 *h,u32 row,u32 value,u32 setting) {
    const Setting *page=settings_row_page(h,setting);
    if(!page) return 0;
    /* A checkbox row of an options page: the checkbox shows whether the
       option is on, and the text is its label. */
    if(settings_options(h,page,setting) && check_row(row)) {
        if(value<settings_values(h,page,setting)) {
            volatile u32 *at=value_entry(h,value);
            u32 view=MENU_OBJECT_WORD(row,CHECK_TEXT_VIEW), image=option_off(h,value) ? CHECK_IMAGE_OFF : CHECK_IMAGE_ON;
            settings_forget(h,view);
            at[MENU_VALUE_ROW/4]=row;
            at[MENU_VALUE_VIEW/4]=view;
            descriptor(at+MENU_VALUE_TEXT_AT/4,entry_text(h,value,option_label(h,value),0));
            MENU_VIEW3(FW_STRING_VIEW_RESET,view,0,0);
            MENU_VIEW4(FW_CHECK_ITEM,row,image,image,SETTINGS_TITLE_TEXT);
        }
        return 1;
    }
    if(settings_long(h,page,setting)) {
        if(value<settings_values(h,page,setting)) {
            volatile u32 *at=value_entry(h,value);
            settings_forget(h,MENU_OBJECT_WORD(row,ROW_TEXT_VIEW));
            at[MENU_VALUE_ROW/4]=row;
            at[MENU_VALUE_VIEW/4]=MENU_OBJECT_WORD(row,ROW_TEXT_VIEW);
            descriptor(at+MENU_VALUE_TEXT_AT/4,settings_options(h,page,setting) ? option_text(h,value) :
                       entry_text(h,value,page[setting].value_text(h,value),0));
            MENU_VIEW3(FW_STRING_VIEW_RESET,MENU_OBJECT_WORD(row,ROW_TEXT_VIEW),0,0);
        }
        MENU_VIEW2(FW_ROW_TEXT,row,SETTINGS_TITLE_TEXT);
        MENU_ROW_TEXT_FIT(MENU_OBJECT_WORD(row,ROW_TEXT_VIEW));
        return 1;
    }
    if(value<settings_values(h,page,setting))
        settings_view(h,SUBMENU_ROWS+value,MENU_OBJECT_WORD(row,ROW_TEXT_VIEW),page[setting].value_text(h,value));
    MENU_VIEW2(FW_ROW_TEXT,row,SETTINGS_TITLE_TEXT);
    return 1;
}
A32_ENTRY u32 menu_settings_draw(u32 row,u32 value,u32 setting) {
    volatile u32 *h=menu_header();
    return settings_draw(h,row,value,settings_alias(h,setting));
}
/* OK on value `value`: */
A32_ENTRY u32 menu_settings_apply(u32 value,u32 unused,u32 setting) {
    volatile u32 *h=menu_header();
    const Setting *page;
    (void)unused;
    setting=settings_alias(h,setting);
    page=settings_row_page(h,setting);
    if(!page) return 0;
    if(value<settings_values(h,page,setting)) page[setting].set(h,value);
    return 1;
}
/* Whether value `value` is the stored value, or for an option, whether it
   is On: */
A32_ENTRY u32 menu_settings_current(u32 value,u32 unused,u32 setting) {
    volatile u32 *h=menu_header();
    const Setting *page, *s;
    (void)unused;
    setting=settings_alias(h,setting);
    page=settings_row_page(h,setting);
    if(!page) return 0;
    if(settings_options(h,page,setting)) return (services_word(h,SERVICES_MENU+MENU_ROWS_STAY_ROW)[0]==value)+1;
    s=settings_row_setting(h,page,setting);
    if(s && s->cursor) return (s->cursor(h)==value)+1;
    return (page[setting].get(h)==value)+1;
}
/* The settings of a page: those of a module page give their count, the
   others end at the first entry without a label. */
static u32 settings_count(volatile u32 *h,const Setting *page) {
    u32 n=0;
    if(page==choice_settings) n=PAGE_WORD(CHOICE_ENTRY(h)[0],PAGE_SETTING_ROWS);
    else if(page==manage_settings) n=manage_adj_count(h);
    else if(page==listed_settings) n=listed_rows(h);
    else if(page==core_page_settings) n=core_rows(h);
    else if(page==more_settings) n=more_rows(h);
    else if(page==core_group_page_settings) n=core_group_rows(h,core_group_open(h));
    else while(n<SETTING_ROWS && page[n].label) ++n;
    return n<SUBMENU_ROWS ? n : SUBMENU_ROWS;
}
/* Start a page for `module`: copy the borrowed entry with the rows of the
   module, their labels, value pages, and private value methods, and fill
   the descriptors of the labels. The menu language does not change while
   the page is open. */
static void settings_open(volatile u32 *h,u32 module,u32 one) {
    static void (*const values[])(u32,u32)={menu_settings_value_0,menu_settings_value_1,
        menu_settings_value_2,menu_settings_value_3,menu_settings_value_4,menu_settings_value_5,
        menu_settings_value_6,menu_settings_value_7,menu_settings_value_8,menu_settings_value_9,
        menu_settings_value_10,menu_settings_value_11,menu_settings_value_12,menu_settings_value_13,
        menu_settings_value_14,menu_settings_value_15};
    volatile u32 *block=settings_block(h);
    const Setting *page;
    u32 stock=FW_SUBMENU_KINDS+SETTINGS_SUBMENU_KIND*SUBMENU_KIND_SIZE, i, rows;
    /* ADJ Order lists the modules that ADJ shows now, and GRKit Settings
       the rows that it has now. */
    if(module==MANAGE_MODULE) manage_adj_refresh(h);
    if(module==CORE_PAGE) core_refresh(h);
    /* The rows of a group page read the open group (core_group_open). */
    if(module>=GROUP_PAGE(0) && module<GROUP_PAGE(CORE_GROUPS)) h[GRKIT_HOST_SETTINGS/4]=module+1;
    page=settings_of(h,module,one);
    rows=page ? settings_count(h,page) : 0;
    for(i=0;i<SUBMENU_KIND_SIZE/4;++i) block[i]=MENU_OBJECT_WORD(stock,i*4);
    ((volatile u8 *)block)[SUBMENU_KIND_ROWS]=(u8)rows;
    _Static_assert(sizeof(values)/sizeof(values[0])==SUBMENU_ROWS,"A value method for each row");
    for(i=0;i<rows;++i) {
        if(i<SETTINGS_LABEL_ROWS)
            ((volatile u16 *)((volatile u8 *)block+SUBMENU_KIND_LABELS))[i]=settings_row_texts[i];
        /* A later row has no room for its controller and kind
           (menu_settings_row_controller, menu.S: menu_settings_row_kind). */
        if(i<SETTINGS_BORROWED) {
            block[SUBMENU_KIND_CONTROLLERS/4+i]=settings_pages[i];
            if(settings_fn_row(h,page,i)) block[SUBMENU_KIND_CONTROLLERS/4+i]=MENU_FN_TARGET;
            if(page==listed_settings && listed_child(h,i)<module_pages(h))
                block[SUBMENU_KIND_CONTROLLERS/4+i]=MENU_GROUP_TARGET+i;
            /* The stock entry has three rows: the others take the kind of the first. */
            block[SUBMENU_KIND_ROW_KINDS/4+i]=block[SUBMENU_KIND_ROW_KINDS/4];
        }
        /* A C++ member pointer: the function, then the adjustment of `this`. */
        block[SUBMENU_KIND_VALUES/4+i*2]=(u32)values[i];
        block[SUBMENU_KIND_VALUES/4+i*2+1]=0;
        descriptor(block+SETTINGS_LABELS/4+(i+1)*2,page[i].label(h));
    }
    /* The settings of a module or an effect have its name. */
    if(module==LISTED_PAGE)
        descriptor(block+SETTINGS_LABELS/4,listed_slot(h)<module_pages(h) ? menu_page(h,listed_slot(h))->title(h) :
                   manage_name(h,listed(h)));
    else
    descriptor(block+SETTINGS_LABELS/4,module==MANAGE_MODULE ? manage_title(h) :
               module==CORE_PAGE ? core_settings_title(h) :
               module==MORE_PAGE ? more_title(h) :
               module>=GROUP_PAGE(0) && module<GROUP_PAGE(CORE_GROUPS) ? core_group_label(h,module-GROUP_PAGE(0)) :
               module==SWITCH_MODULE ? grkit_title : menu_page(h,module)->title(h));
    for(i=0;i<SETTINGS_VIEW_SLOTS*3;++i) block[SETTINGS_VIEWS/4+i]=0;
    h[GRKIT_HOST_SETTINGS/4]=(module+1)|(one ? SETTINGS_ONE : 0);
}
static void settings_start(volatile u32 *h,u32 module) { settings_open(h,module,0); }
#endif /* GRKIT_MENU_SETTINGS_H */
