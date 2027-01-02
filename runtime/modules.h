#ifndef GRKIT_MODULES_H
#define GRKIT_MODULES_H
/* The menu modules: GRKIT_MODULE_PAGES_MAX slots for the pages of modules
   (GRKIT_HOST_MODULE_PAGES), then the core Modules row (runtime/manage.h),
   the core About row (runtime/about.h), and the GRKit switch
   (runtime/manage.h), which the root shows after the module pages. */
#include "about.h"
#include "setting_store.h"
#include "effects.h"
#include "tone_page.h"
#include "grm_format.h"


#define MODULE_PAGE(slot) (slot)
#define MANAGE_MODULE MODULE_PAGE(GRKIT_MODULE_PAGES_MAX)
#define ABOUT_MODULE (MANAGE_MODULE+1U)
#define SWITCH_MODULE (ABOUT_MODULE+1U)
#define MODULE_TOTAL (SWITCH_MODULE+1U)
_Static_assert(MODULE_TOTAL<=32U,"The masks of visible modules are one word");

static const MenuPage about_module = ABOUT_PAGE;

/* ---- Module pages ----------------------------------------------------------
   One generic choice page serves each module page (runtime/sdk/grkit.h).
   menu_page() selects the slot in GRKIT_HOST_MODULE_CHOICE before it returns
   the page, so get a page again after you get another one. */
#define CHOICE_ENTRY(h) ((h)+GRKIT_HOST_MODULE_PAGES/4+(h)[GRKIT_HOST_MODULE_CHOICE/4]*GRKIT_MODULE_PAGE_WORDS)
/* GrkitPage fields, its kinds and flags, and GRKIT_CHOICE_OFF_ROW, from the
   module format, which tests/runtime/layout_contract.c checks against the
   SDK structs. */
#define PAGE_KIND GRM_PAGE_KIND_AT
#define PAGE_SETTINGS GRM_PAGE_SETTINGS
#define PAGE_GROUP GRM_PAGE_GROUP
#define PAGE_MENU_ONLY GRM_PAGE_MENU_ONLY
#define PAGE_ROWS GRM_PAGE_ROWS_AT
#define PAGE_CHILDREN GRM_PAGE_CHILDREN_AT
#define PAGE_SETTING GRM_PAGE_SETTING_AT
#define PAGE_FLAGS GRM_PAGE_FLAGS_AT
#define PAGE_TITLE GRM_PAGE_TITLE_AT
#define PAGE_SUMMARIES GRM_PAGE_SUMMARIES_AT
#define PAGE_LABELS GRM_PAGE_LABELS_AT
#define PAGE_SETTING_ROWS GRM_PAGE_SETTING_ROWS_AT
#define PAGE_SETTING_LIST GRM_PAGE_SETTINGS_AT
#define CHOICE_OFF_ROW GRM_CHOICE_OFF_ROW
/* GrkitSettingRow fields. */
#define ROW_SETTING GRM_ROW_SETTING_AT
#define ROW_LABEL GRM_ROW_LABEL_AT
#define ROW_VALUES GRM_ROW_VALUES_AT
#define ROW_SIZE GRM_ROW
/* A word of a module page in the module code. A host test maps it. */
#ifndef PAGE_WORD
#define PAGE_WORD(p,o) WORD(p,o)
#endif
/* The address of text `index` of a text list of a module whose texts have
   `languages` languages (the fourth word of the entry of its page), in
   `language`: the English text in a language that the module does not
   have. */
static u32 module_text(u32 list,u32 languages,u32 index,u32 language) {
    return PAGE_WORD(list,(index*languages+(language<languages ? language : 0))*4);
}
#ifndef MODULE_ICON_WORD
#define MODULE_ICON_WORD(address,offset) PAGE_WORD(address,offset)
#endif
#ifndef INDICATOR_WORD
#define INDICATOR_WORD(address,offset) PAGE_WORD(address,offset)
#endif
#include "viewfinder_indicators.h"
#include "manage.h"
static const MenuPage manage_module_page = MANAGE_PAGE;
static const MenuPage switch_module_page = SWITCH_PAGE;
static u32 module_pages(volatile u32 *h) {
    u32 n=h[GRKIT_HOST_MODULE_PAGE_COUNT/4];
    return n<=GRKIT_MODULE_PAGES_MAX ? n : 0;
}
static u32 choice_direct(volatile u32 *h) { return PAGE_WORD(CHOICE_ENTRY(h)[0],PAGE_KIND)==PAGE_SETTINGS; }
static u32 choice_group(volatile u32 *h) { return PAGE_WORD(CHOICE_ENTRY(h)[0],PAGE_KIND)==PAGE_GROUP; }
static u32 choice_menu_only(volatile u32 *h) { return PAGE_WORD(CHOICE_ENTRY(h)[0],PAGE_FLAGS)&PAGE_MENU_ONLY; }
static u32 choice_value(volatile u32 *h) { return setting_value(h,CHOICE_ENTRY(h)[1]); }
/* Whether the page has options (GRKIT_CHOICE_OPTIONS). */
#define CHOICE_OPTIONS GRM_CHOICE_OPTIONS
static u32 choice_options(volatile u32 *h) { return PAGE_WORD(CHOICE_ENTRY(h)[0],PAGE_FLAGS)&CHOICE_OPTIONS; }
static u32 page_listed(volatile u32 *h,u32 slot);
/* The values of the page that are off in ADJ: a bit each (CORE.ROWS of its
   module, runtime/manage.h). Off stays on. */
static u32 choice_hidden(volatile u32 *h) {
    u32 listed;
    if(!choice_options(h)) return 0;
    listed=page_listed(h,h[GRKIT_HOST_MODULE_CHOICE/4]);
    return listed<MANAGE_MODULES ? manage_hidden_values(h,listed)&~1U : 0;
}
/* The values that the open page names. A page of CORE.ASPECT of a module
   before ABI 2.7 has rows only for the ratios of its time, and a later
   ratio, such as 3:4, has no text and shows no row
   (runtime/install_modules.h). Every other page names each value. */
static u32 choice_named(volatile u32 *h) {
    return CHOICE_ENTRY(h)[1]==GRKIT_CORE_ASPECT ? PAGE_WORD(CHOICE_ENTRY(h)[0],PAGE_ROWS) : 0xffffffffU;
}
/* Whether a value of the setting of the open page shows a row. */
static u32 choice_shows(volatile u32 *h,u32 value,u32 hidden) {
    return value<choice_named(h) && (value>=32 || !(hidden>>value&1));
}
/* Whether the values of the page have an order of their own in ADJ: a page
   with options whose values are not the steps of one scale, as the focal
   lengths of CORE.CROP and the widths of CORE.BORDER are. The pages of
   CORE.TONE and CORE.RECIPE order their own rows (runtime/menu_listed.h). */
static u32 choice_orders(volatile u32 *h) {
    u32 handle=CHOICE_ENTRY(h)[1];
    return choice_options(h) && handle!=GRKIT_CORE_CROP && handle!=GRKIT_CORE_BORDER;
}
/* Value i of the setting of the open page in the order of its values: the
   order of the page (GrkitPage.order, ABI 2.9), a byte for each value, or
   the order of the setting (runtime/settings.h: setting_rows). A page of a
   used setting has an order since ABI 2.12 (runtime/module_link.h). */
#define PAGE_ORDER GRM_PAGE_ORDER
#define PAGE_ORDER_AT GRM_PAGE_ORDER_AT
/* Byte i of an order. */
static u32 order_value(u32 order,u32 i) {
    u32 at=order+i;
    return PAGE_WORD(at&~3U,0)>>8U*(at&3U)&0xffU;
}
static u32 choice_order_value(volatile u32 *h,u32 i) {
    u32 page=CHOICE_ENTRY(h)[0], order=PAGE_WORD(page,0)>=PAGE_ORDER ? PAGE_WORD(page,PAGE_ORDER_AT) : 0;
    if(!order) return setting_row_value(h,CHOICE_ENTRY(h)[1],i);
    return order_value(order,i);
}
/* The values of the setting of the open page that the camera offers, in
   the order of ADJ, and their number: the order of its values
   (choice_order_value), or on a page with an order of ADJ, its first row,
   then the values of CORE.ORDER of its module, then the other values in the
   order of its values (runtime/manage.h). */
#define CHOICE_SEQUENCE GRM_PAGE_ROWS
static u32 choice_sequence(volatile u32 *h,u8 *values) {
    u32 handle=CHOICE_ENTRY(h)[1], n=setting_rows(h,handle), listed=MANAGE_MODULES, seen=0, k=0, i, v;
    if(n>CHOICE_SEQUENCE) n=CHOICE_SEQUENCE;
    if(n && choice_orders(h)) listed=page_listed(h,h[GRKIT_HOST_MODULE_CHOICE/4]);
    if(listed<MANAGE_MODULES) {
        v=choice_order_value(h,0);
        values[k++]=(u8)v;
        if(v<32) seen|=1U<<v;
        for(i=0;i<MANAGE_ORDER_VALUES && k<n;++i) {
            v=manage_order_value(h,listed,i);
            if(!v || seen>>v&1 || !setting_offered(h,handle,v)) continue;
            values[k++]=(u8)v;
            seen|=1U<<v;
        }
    }
    for(i=0;i<n && k<n;++i) {
        v=choice_order_value(h,i);
        if(v<32 && seen>>v&1) continue;
        values[k++]=(u8)v;
    }
    return k;
}
/* The values of the setting that the open page names, in the order of ADJ,
   and the value of each. */
static u32 choice_setting_rows(volatile u32 *h) {
    u32 handle=CHOICE_ENTRY(h)[1], n=setting_rows(h,handle), row, rows=0;
    for(row=0;row<n;++row) rows+=setting_row_value(h,handle,row)<choice_named(h);
    return rows;
}
static u32 choice_setting_row_value(volatile u32 *h,u32 row) {
    u8 values[CHOICE_SEQUENCE];
    u32 n=choice_sequence(h,values), base;
    for(base=0;base<n;++base)
        if(values[base]<choice_named(h) && !row--) return values[base];
    return 0;
}
/* The rows of a choice page are the values that the camera offers and the
   page names, in the order of ADJ, without the values that are off in
   ADJ. */
static u32 choice_rows(volatile u32 *h) {
    u32 handle=CHOICE_ENTRY(h)[1], hidden=choice_hidden(h), n=setting_rows(h,handle), row, rows=0;
    for(row=0;row<n;++row) rows+=choice_shows(h,setting_row_value(h,handle,row),hidden);
    return rows;
}
static u32 choice_row_value(volatile u32 *h,u32 row) {
    u8 values[CHOICE_SEQUENCE];
    u32 hidden=choice_hidden(h), n=choice_sequence(h,values), base;
    for(base=0;base<n;++base) {
        if(!choice_shows(h,values[base],hidden)) continue;
        if(!row--) return values[base];
    }
    return 0;
}
/* The row of a value, or row 0 for a value that does not show. */
static u32 choice_value_row(volatile u32 *h,u32 value) {
    u8 values[CHOICE_SEQUENCE];
    u32 hidden=choice_hidden(h), n=choice_sequence(h,values), base, row=0;
    if(!choice_shows(h,value,hidden)) return 0;
    for(base=0;base<n;++base) {
        if(values[base]==value) return row;
        row+=choice_shows(h,values[base],hidden);
    }
    return 0;
}
/* The text of a crop on GR IIIx (runtime/crop.h), or 0 for the module text. */
static const u16 *crop_text(u32 handle,u32 value) {
    return handle==GRKIT_CORE_CROP ? crop_lens_text(value) : 0;
}
/* The tile of a value of a page: on GR IIIx, a crop shows the tile of its
   own focal length, which follows the tiles of the other cameras
   (modules/crop/module.toml). */
static u32 crop_tile(u32 handle,u32 value) {
    if(handle!=GRKIT_CORE_CROP || !value || value>=GRKIT_CORE_CROP_VALUES || !CROP_LENS_40MM()) return value;
    return value+GRKIT_CORE_CROP_VALUES-1U;
}
/* Text `index` of a text list of the page, in the menu language. */
static const u16 *choice_text(volatile u32 *h,u32 field,u32 index) {
    const u16 *crop=field!=PAGE_TITLE ? crop_text(CHOICE_ENTRY(h)[1],index) : 0;
    if(crop) return crop;
    return MENU_TEXT(module_text(PAGE_WORD(CHOICE_ENTRY(h)[0],field),CHOICE_ENTRY(h)[3],index,menu_language()));
}
/* Tile n of the module of the page. A module without tiles shows Off. */
static u32 choice_tile(volatile u32 *h,u32 n) {
    return CHOICE_ENTRY(h)[2]!=MANAGE_NO_TILE ? GRKIT_ICON_MODULE_TILE(CHOICE_ENTRY(h)[2]+n) : GRKIT_ICON_OFF;
}
static u32 choice_off_tile(volatile u32 *h) { return choice_tile(h,0); }
/* The optional icon after children (ABI 2.2): a child's icon, or for a
   choice page without an Off row, the icon of its Off row. */
static u32 page_icon(u32 page) { return page && PAGE_WORD(page,0)>=48 ? PAGE_WORD(page,44) : 0; }
/* The Fn setting of row `row` of a choice page (ABI 2.5), or PAGE_NO_FN:
   INSTALL writes its handle, and clears the value of a setting that the
   camera does not have. */
#define PAGE_NO_FN 0xffffffffU
#define PAGE_FN 56U
#define PAGE_FN_VALUE 48U
#define PAGE_FN_SETTING 52U
static u32 choice_fn_setting(volatile u32 *h,u32 row) {
    u32 page=CHOICE_ENTRY(h)[0], value;
    if(PAGE_WORD(page,0)<PAGE_FN || choice_direct(h) || choice_group(h)) return PAGE_NO_FN;
    value=PAGE_WORD(page,PAGE_FN_VALUE);
    return value && choice_row_value(h,row)==value ? PAGE_WORD(page,PAGE_FN_SETTING) : PAGE_NO_FN;
}
static const u16 *choice_title(volatile u32 *h) { return choice_text(h,PAGE_TITLE,0); }
static const u16 *choice_summary(volatile u32 *h) { return choice_direct(h) ? choice_title(h) : choice_text(h,PAGE_SUMMARIES,choice_value(h)); }
static const u16 *choice_label(volatile u32 *h,u32 row) { return choice_text(h,PAGE_LABELS,choice_row_value(h,row)); }
/* The root row shows the tile of the value, and a row the tile of its
   value (choice_value_icon). Value 0 shows the core Off icon on a page with
   an Off row, else the Off icon of the page, else tile 0. */
static u32 choice_value_icon(volatile u32 *h,u32 value) {
    u32 icon;
    if(value) return choice_tile(h,crop_tile(CHOICE_ENTRY(h)[1],value));
    if(PAGE_WORD(CHOICE_ENTRY(h)[0],PAGE_FLAGS)&CHOICE_OFF_ROW) return GRKIT_ICON_OFF;
    icon=page_icon(CHOICE_ENTRY(h)[0]);
    return icon ? module_icon_value(h,icon,CHOICE_ENTRY(h)[2]) : choice_tile(h,0);
}
static u32 choice_icon(volatile u32 *h,u32 row) {
    if(h[GRKIT_HOST_MENU_LEVEL/4]==MENU_ROOT) return choice_tile(h,choice_direct(h) ? 0 : crop_tile(CHOICE_ENTRY(h)[1],choice_value(h)));
    return choice_value_icon(h,choice_row_value(h,row));
}
static u32 choice_checked(volatile u32 *h,u32 row) { return choice_row_value(h,row)==choice_value(h); }
static void choice_apply(volatile u32 *h,u32 row) { setting_store(h,CHOICE_ENTRY(h)[1],choice_row_value(h,row)); }
static u32 choice_committed(volatile u32 *h) { return choice_value_row(h,choice_value(h)); }
static const MenuPage choice_module={choice_title,choice_summary,choice_rows,choice_label,choice_icon,
    choice_checked,choice_apply,choice_committed,0,0,0};

/* The rows of the native settings page of a module page. INSTALL writes
   the setting handle of each row into the row (runtime/install_modules.h). Row 0
   is the page setting, which can be a used setting such as CORE.ASPECT: its
   values are the rows of the page. The other rows are settings of the
   module. */
static u32 choice_row(volatile u32 *h,u32 row) {
    return PAGE_WORD(CHOICE_ENTRY(h)[0],PAGE_SETTING_LIST)+row*ROW_SIZE;
}
static u32 choice_row_handle(volatile u32 *h,u32 row) {
    return PAGE_WORD(choice_row(h,row),ROW_SETTING);
}
static const u16 *choice_row_text(volatile u32 *h,u32 row,u32 field,u32 index) {
    const u16 *crop=field==ROW_VALUES ? crop_text(choice_row_handle(h,row),index) : 0;
    if(crop) return crop;
    return MENU_TEXT(module_text(PAGE_WORD(choice_row(h,row),field),CHOICE_ENTRY(h)[3],index,menu_language()));
}
/* Value i of settings row `row` after the first, in the order of the row
   (GrkitPage.row_orders, ABI 2.11), and the place of a value in it. A row
   without an order lists its values in order. */
#define PAGE_ROW_ORDERS GRM_PAGE_ROW_ORDERS
#define PAGE_ROW_ORDERS_AT GRM_PAGE_ROW_ORDERS_AT
static u32 settings_row_order(volatile u32 *h,u32 row) {
    u32 page=CHOICE_ENTRY(h)[0], orders=PAGE_WORD(page,0)>=PAGE_ROW_ORDERS ? PAGE_WORD(page,PAGE_ROW_ORDERS_AT) : 0;
    return orders ? PAGE_WORD(orders,row*4U) : 0;
}
static u32 settings_row_value(volatile u32 *h,u32 row,u32 i) {
    u32 order=settings_row_order(h,row);
    return order ? order_value(order,i) : setting_row_value(h,choice_row_handle(h,row),i);
}
static u32 settings_row_place(volatile u32 *h,u32 row,u32 value) {
    u32 order=settings_row_order(h,row), n=setting_limit(h,choice_row_handle(h,row)), i;
    if(!order) return value;
    for(i=0;i<n;++i) if(order_value(order,i)==value) return i;
    return 0;
}
/* The abbreviation of value `value` of settings row `row` after the first
   (GrkitPage.row_abbreviations, ABI 2.12), or 0 for a row without
   abbreviations. The row has a word for each value of its setting: INSTALL
   checked them and moved them with the rows that it kept
   (runtime/install_modules.h). */
#define PAGE_ROW_ABBREVIATIONS GRM_PAGE_ROW_ABBREVIATIONS
#define PAGE_ROW_ABBREVIATIONS_AT GRM_PAGE_ROW_ABBREVIATIONS_AT
static u32 settings_row_abbreviation(volatile u32 *h,u32 row,u32 value) {
    u32 page=CHOICE_ENTRY(h)[0];
    u32 table=PAGE_WORD(page,0)>=PAGE_ROW_ABBREVIATIONS ? PAGE_WORD(page,PAGE_ROW_ABBREVIATIONS_AT) : 0;
    u32 words=table && row ? PAGE_WORD(table,row*4U) : 0;
    return words && value<setting_limit(h,choice_row_handle(h,row)) ? PAGE_WORD(words,value*4U) : 0;
}
#define CHOICE_SETTING(row) \
    static const u16 *choice_label_##row(volatile u32 *h) { return choice_row_text(h,row,ROW_LABEL,0); } \
    static u32 choice_values_##row(volatile u32 *h) { return setting_limit(h,choice_row_handle(h,row)); } \
    static const u16 *choice_value_##row(volatile u32 *h,u32 i) { return choice_row_text(h,row,ROW_VALUES,settings_row_value(h,row,i)); } \
    static u32 choice_get_##row(volatile u32 *h) { return settings_row_place(h,row,setting_value(h,choice_row_handle(h,row))); } \
    static void choice_set_##row(volatile u32 *h,u32 i) { setting_store(h,choice_row_handle(h,row),settings_row_value(h,row,i)); }
static const u16 *choice_label_0(volatile u32 *h) { return choice_row_text(h,0,ROW_LABEL,0); }
static const u16 *choice_value_0(volatile u32 *h,u32 row) {
    return choice_row_text(h,0,ROW_VALUES,choice_row_value(h,row));
}
CHOICE_SETTING(1)
CHOICE_SETTING(2)
CHOICE_SETTING(3)
CHOICE_SETTING(4)
CHOICE_SETTING(5)
CHOICE_SETTING(6)
CHOICE_SETTING(7)
CHOICE_SETTING(8)
/* A row for each settings row of a module, then the empty end. The array
   has no size, so the assert below finds a missing row. */
static const Setting choice_settings[]={
    {choice_label_0,choice_rows,choice_value_0,choice_committed,choice_apply},
    {choice_label_1,choice_values_1,choice_value_1,choice_get_1,choice_set_1},
    {choice_label_2,choice_values_2,choice_value_2,choice_get_2,choice_set_2},
    {choice_label_3,choice_values_3,choice_value_3,choice_get_3,choice_set_3},
    {choice_label_4,choice_values_4,choice_value_4,choice_get_4,choice_set_4},
    {choice_label_5,choice_values_5,choice_value_5,choice_get_5,choice_set_5},
    {choice_label_6,choice_values_6,choice_value_6,choice_get_6,choice_set_6},
    {choice_label_7,choice_values_7,choice_value_7,choice_get_7,choice_set_7},
    {choice_label_8,choice_values_8,choice_value_8,choice_get_8,choice_set_8},
    {0},
};
_Static_assert(sizeof choice_settings/sizeof *choice_settings==SETTING_ROWS && SETTING_ROWS==GRM_SETTING_ROWS+1U,
               "A function set for each settings row of a module");
/* The page setting as the one row of a native value page, for the MENU row
   of a page without settings rows. Its values are the rows of the page. */
static const u16 *choice_one_label(volatile u32 *h) { return choice_title(h); }
static const u16 *choice_one_text(volatile u32 *h,u32 row) { return choice_label(h,row); }
static const Setting choice_one[SETTING_ROWS]={
    {choice_one_label,choice_rows,choice_one_text,choice_committed,choice_apply},
};
static const MenuPage choice_settings_module={choice_title,choice_summary,choice_rows,choice_label,choice_icon,
    choice_checked,choice_apply,choice_committed,0,0,choice_settings};

/* A group lists its children. OK opens a child: a row for each value of
   the child's first setting, 0 being Off. Fn on a child opens its native
   settings page; the group itself has no setting to preview. */
static u32 group_rows(volatile u32 *h) { return PAGE_WORD(CHOICE_ENTRY(h)[0],PAGE_ROWS); }
static u32 group_child_address(volatile u32 *h,u32 row) {
    return row<group_rows(h) ? PAGE_WORD(PAGE_WORD(CHOICE_ENTRY(h)[0],PAGE_CHILDREN),row*4) : 0;
}
static u32 group_child(volatile u32 *h,u32 row) {
    u32 address=group_child_address(h,row), i;
    for(i=0;i<module_pages(h);++i)
        if(h[GRKIT_HOST_MODULE_PAGES/4+i*GRKIT_MODULE_PAGE_WORDS]==address) return i;
    return MODULE_TOTAL;
}
static const u16 *group_label(volatile u32 *h,u32 row) {
    u32 child=group_child_address(h,row);
    return MENU_TEXT(module_text(PAGE_WORD(child,PAGE_TITLE),CHOICE_ENTRY(h)[3],0,menu_language()));
}
static u32 group_setting(volatile u32 *h,u32 row) {
    u32 child=group_child(h,row);
    return child<module_pages(h) ? h[GRKIT_HOST_MODULE_PAGES/4+child*GRKIT_MODULE_PAGE_WORDS+1] : 0xffffffffU;
}
static u32 group_checked(volatile u32 *h,u32 row) { return setting_value(h,group_setting(h,row))!=0; }
static u32 group_icon(volatile u32 *h,u32 row) {
    u32 icon;
    if(h[GRKIT_HOST_MENU_LEVEL/4]==MENU_ROOT) return choice_tile(h,0);
    if((icon=page_icon(group_child_address(h,row)))) return module_icon_value(h,icon,CHOICE_ENTRY(h)[2]);
    return choice_tile(h,row+1);
}
/* Copies `from` to the group value buffer after `n` units, and returns
   the new length. The NUL stays inside the buffer. */
static u32 group_copy(volatile u16 *out,u32 n,const u16 *from) {
    u32 i;
    for(i=0;from[i] && n<GRKIT_TEXT_GROUP_UNITS-1;++i) out[n++]=from[i];
    return n;
}
/* Writes the titles of the children that are on, joined by a slash, or
   Off, after `n` units of the group value buffer, with the NUL. */
static const u16 *group_join(volatile u32 *h,u32 n) {
    volatile u16 *out=(volatile u16 *)MENU_TEXT(GRKIT_TEXT(h)+GRKIT_TEXT_GROUP_VALUE);
    u32 row, start=n;
    for(row=0;row<group_rows(h) && row<4;++row) {
        if(!group_checked(h,row)) continue;
        if(n>start && n<GRKIT_TEXT_GROUP_UNITS-1) out[n++]='/';
        n=group_copy(out,n,group_label(h,row));
    }
    if(n==start) n=group_copy(out,n,text(h,TEXT_OFF));
    out[n]=0;
    return (const u16 *)out;
}
/* The value of a group in MENU. */
static const u16 *group_value_text(volatile u32 *h) { return group_join(h,0); }
/* The summary of a group on the ADJ root: the title, then the value, as
   the summary of a choice page. */
static const u16 *group_summary(volatile u32 *h) {
    volatile u16 *out=(volatile u16 *)MENU_TEXT(GRKIT_TEXT(h)+GRKIT_TEXT_GROUP_VALUE);
    u32 n=group_copy(out,0,choice_title(h));
    return group_join(h,group_copy(out,n,text(h,TEXT_SEPARATOR)));
}
static void menu_open(volatile u32 *h,u32 module);
static void group_apply(volatile u32 *h,u32 row) {
    u32 child=group_child(h,row);
    if(child<module_pages(h)) menu_open(h,child);
}
static u32 group_committed(volatile u32 *h) { (void)h; return 0; }
/* The MENU parts of the pages of the core follow in runtime/menu_listed.h. */
static const MenuListing group_listing;
static const MenuPage group_module={choice_title,group_summary,group_rows,group_label,group_icon,
    group_checked,group_apply,group_committed,0,0,0,0,0,&group_listing};
/* The group that lists page `slot` as a child, with the child's row in
   `row`, or MODULE_TOTAL. */
static u32 group_parent(volatile u32 *h,u32 slot,u32 *row) {
    u32 choice=h[GRKIT_HOST_MODULE_CHOICE/4], parent=MODULE_TOTAL, address, i, r;
    if(slot<module_pages(h)) {
        address=h[GRKIT_HOST_MODULE_PAGES/4+slot*GRKIT_MODULE_PAGE_WORDS];
        for(i=0;i<module_pages(h) && parent==MODULE_TOTAL;++i) {
            h[GRKIT_HOST_MODULE_CHOICE/4]=i;
            if(!choice_group(h)) continue;
            for(r=0;r<group_rows(h) && r<4;++r)
                if(group_child_address(h,r)==address) { parent=i; *row=r; break; }
        }
    }
    h[GRKIT_HOST_MODULE_CHOICE/4]=choice;
    return parent;
}
/* A child in ADJ: its rows are the values of its first setting, with the
   value texts of its settings page and the child icon of each value. */
static const u16 *child_summary(volatile u32 *h) { return choice_row_text(h,0,ROW_VALUES,choice_value(h)); }
static u32 child_value_icon(volatile u32 *h,u32 value) {
    u32 icon=page_icon(CHOICE_ENTRY(h)[0]);
    if(icon) return module_icon_row(h,icon,CHOICE_ENTRY(h)[2],CHOICE_ENTRY(h)[1],value);
    return value ? choice_tile(h,0) : GRKIT_ICON_OFF;
}
static u32 child_icon(volatile u32 *h,u32 row) { return child_value_icon(h,choice_row_value(h,row)); }
static const MenuPage child_module={choice_title,child_summary,choice_rows,choice_value_0,child_icon,
    choice_checked,choice_apply,choice_committed,0,0,choice_settings};

/* A page of CORE.TONE gets its rows from the core (runtime/tone.h), and its
   title from the module. */
static const MenuListing tone_listing;
static const MenuPage tone_module={choice_title,tone_summary,tone_rows,tone_label,tone_icon,
    tone_checked,tone_apply,tone_committed,tone_preview,tone_parameters,0,0,0,&tone_listing};
/* A page of CORE.RECIPE too (runtime/recipes.h). */
#include "recipe_page.h"
#include "follow_film.h"
/* A page of CORE.WIRELESS shows only in MENU (runtime/wireless.h). */
static const MenuListing wireless_listing;
static u32 wireless_none(volatile u32 *h) { (void)h; return 0; }
static const u16 *wireless_blank(volatile u32 *h) { static const u16 blank[1]={0}; (void)h; return blank; }
static const u16 *wireless_no_label(volatile u32 *h,u32 row) { (void)row; return wireless_blank(h); }
static u32 wireless_no_row(volatile u32 *h,u32 row) { (void)h; (void)row; return 0; }
static void wireless_no_apply(volatile u32 *h,u32 row) { (void)h; (void)row; }
static const MenuPage wireless_module={choice_title,wireless_blank,wireless_none,wireless_no_label,wireless_no_row,
    wireless_no_row,wireless_no_apply,wireless_none,0,0,0,0,MENU_PAGE_ACTIONS,&wireless_listing};
/* The pages of the core settings whose rows the core gives. */
static const struct { u32 handle; const MenuPage *page; } core_pages[]={
    {GRKIT_CORE_TONE,&tone_module},{GRKIT_CORE_RECIPE,&recipe_module},{GRKIT_CORE_WIRELESS,&wireless_module},
};

/* The page of module `index`. */
static const MenuPage *menu_page(volatile u32 *h,u32 index) {
    u32 i;
    if(index==SWITCH_MODULE) return &switch_module_page;
    if(index>=ABOUT_MODULE) return &about_module;
    if(index==MANAGE_MODULE) return &manage_module_page;
    h[GRKIT_HOST_MODULE_CHOICE/4]=index;
    /* Only a registered page has a GrkitPage to read. */
    if(index>=module_pages(h)) return &choice_module;
    if(choice_group(h)) return &group_module;
    if(choice_direct(h) && choice_menu_only(h)) return &child_module;
    for(i=0;i<sizeof(core_pages)/sizeof(core_pages[0]);++i)
        if(CHOICE_ENTRY(h)[1]==core_pages[i].handle) return core_pages[i].page;
    if(PAGE_WORD(CHOICE_ENTRY(h)[0],PAGE_SETTING_ROWS)) return &choice_settings_module;
    return &choice_module;
}

/* The global icon ID of a page's icon result. Module pages give global IDs. */
static u32 module_icon(u32 module,u32 icon) { (void)module; return icon; }
/* Whether a module layer paints its committed value on the ADJ canvas. */
static u32 module_layers_on(volatile u32 *h) {
    u32 i, n=h[GRKIT_HOST_MODULE_LAYER_COUNT/4];
    for(i=0;i<n && i<GRKIT_MODULE_LAYERS_MAX;++i) {
        u32 handle=h[GRKIT_HOST_MODULE_LAYERS/4+i*4+1];
        if(services_suspended(h,h[GRKIT_HOST_MODULE_LAYERS/4+i*4]) ||
           !viewfinder_layer_enabled(h,h[GRKIT_HOST_MODULE_LAYERS/4+i*4+3],0)) continue;
        if(handle==0xffffffffU || setting_value(h,handle)) return 1;
    }
    return 0;
}

/* ADJ covers the live-view drawing, so ADJ draws the module layers on its
   own canvas. A module page shows its highlighted value with the committed
   values of the others. The page of CORE.ASPECT shows the area of its
   highlighted ratio, and other pages show the crop that the live view draws.
   Off ends the drawing, and the canvas stays until a full draw has erased
   it. The preview names the ADJ controller, not its canvas: when ADJ opens
   on GRKit, its only refresh runs before ADJ makes the canvas. A change of
   the preview redraws the canvas, if it exists: a return from a native
   settings page draws nothing more. */
#ifndef MENU_PREVIEW_INVALIDATE
#define MENU_PREVIEW_INVALIDATE(view) CALL1(FW_VIEW_INVALIDATE)(view)
#endif
/* The status icon of the module of setting `setting` for `value`, as the
   live view shows it, or 0. Also of a module that Off stopped: the icon
   describes a recipe or a photo, and its descriptor is data of the module,
   which no code of it reads. 0 for RECIPE_NO_SETTING, which an icon without
   a setting, as that of Flash, holds too. */
static u32 detail_module_icon(volatile u32 *h,u32 setting,u32 value) {
    u32 i, address, icon;
    if(setting==RECIPE_NO_SETTING) return 0;
    for(i=0;i<viewfinder_indicators(h);++i) {
        address=INDICATOR_ENTRY(h,i)[0];
        if(!address || INDICATOR_WORD(address,0)<24 ||
           INDICATOR_WORD(address,4)!=INDICATOR_STATUS_ROW) continue;
        icon=INDICATOR_WORD(address,20);
        if(!icon || MODULE_ICON_WORD(icon,0)<MODULE_ICON_SIZE || MODULE_ICON_WORD(icon,MODULE_ICON_SETTING)!=setting) continue;
        icon=module_icon_row(h,icon,INDICATOR_ENTRY(h,i)[1],setting,value);
        return icon!=GRKIT_ICON_OFF ? icon : 0;
    }
    return 0;
}
/* The settings of recipe e as the items of the details block
   (runtime/recipe_details.h), for the View page of MENU and the panel of
   ADJ (runtime/viewfinder.h). A module item gets the status icon of its
   module for its value, as the live view shows it, or none. The icon takes
   the place of a short value, which names a setting without one. */
static void recipe_details_build(volatile u32 *h,u32 e) {
    volatile u32 *base=services_word(h,SERVICES_DETAILS), *item;
    u32 w[GRKIT_RECIPE_WORDS], i, k, n, meta, setting, icon;
    for(i=0;i<GRKIT_RECIPE_WORDS;++i) w[i]=recipe_words(h,e)[i];
    n=recipe_details(h,w,base);
    for(k=0;k<n;++k) {
        item=detail_item(base,k);
        meta=item[DETAIL_ITEM_META/4];
        if(DETAIL_GROUP(meta)!=DETAIL_GROUP_MODULES) continue;
        setting=DETAIL_SETTING(meta)==DETAIL_GRAIN ? GRKIT_CORE_GRAIN : recipe_setting_handle(h,DETAIL_SETTING(meta)-1U);
        if((icon=detail_module_icon(h,setting,DETAIL_SETTING_VALUE(meta)))!=0) {
            item[DETAIL_ITEM_ICON/4]=icon;
            ((volatile u16 *)(item+DETAIL_ITEM_SHORT/4))[0]=0;
        }
    }
}
/* The live view of movies has no Framing ratio: its preview has ratio 0
   and shows the layers on that view (runtime/viewfinder.h: movie_view). */
static void frame_preview_set(volatile u32 *h,u32 controller,u32 movie) {
    u32 module=h[GRKIT_HOST_MENU_LEVEL/4]==MENU_MODULE ? h[GRKIT_HOST_MODULE/4] : 0;
    u32 slot=module, choice=h[GRKIT_HOST_MENU_LEVEL/4]==MENU_MODULE && slot<module_pages(h);
    u32 ratio=movie ? 0 : framing_selection(h), handle, value;
    h[GRKIT_HOST_MODULE_PREVIEW/4]=0;
    if(choice) {
        menu_page(h,module);
        if(choice_group(h)) choice=0;
        else {
            handle=CHOICE_ENTRY(h)[1];
            value=choice_row_value(h,h[GRKIT_HOST_MENU_CURSOR/4]);
            h[GRKIT_HOST_MODULE_PREVIEW/4]=handle+1;
            h[GRKIT_HOST_MODULE_PREVIEW/4+1]=value;
            if(handle==GRKIT_CORE_ASPECT && !movie) ratio=value;
        }
    }
    /* A highlighted Off keeps the canvas for the next row. */
    h[GRKIT_HOST_FRAME_PREVIEW/4]=ratio || choice || module_layers_on(h) ? ratio+1 : 0;
    /* On a recipe of the Recipes page, the panel of its settings. */
    if(choice && menu_page(h,module)==&recipe_module && h[GRKIT_HOST_SERVICES/4]) {
        u32 e=recipe_row_slot(h,h[GRKIT_HOST_MENU_CURSOR/4]);
        if(e<GRKIT_RECIPE_SLOTS) {
            recipe_details_build(h,e);
            h[GRKIT_HOST_FRAME_PREVIEW/4]|=(e+1U)<<FRAME_PREVIEW_PANEL_SHIFT;
        }
    }
    h[GRKIT_HOST_FRAME_PREVIEW_ADJ/4]=controller;
}
/* A preview of a recipe (runtime/recipe_preview.h) follows the cursor of
   the Recipes page at each draw, as after a delete, and ends on another
   page or level. Only a move of the cursor starts it (recipe_highlight), as
   on the page of CORE.TONE: the page opens without one. */
static void recipe_preview_follow(volatile u32 *h,u32 movie) {
    u32 module=h[GRKIT_HOST_MODULE/4], e=RECIPE_NONE;
    if(!recipe_preview_on(h)) return;
    if(!movie && h[GRKIT_HOST_MENU_CONTROLLER/4] && h[GRKIT_HOST_MENU_LEVEL/4]==MENU_MODULE &&
       module<module_pages(h) && menu_page(h,module)==&recipe_module)
        e=recipe_row_slot(h,h[GRKIT_HOST_MENU_CURSOR/4]);
    recipe_preview_show(h,e);
}
#ifdef CROP_NATIVE_BITS
/* A change of the camera's crop factor waits during a half-press and, on
   GR IV, while the back end makes a shot (runtime/crop.h: crop_wait). ADJ
   may not bind the live view again after the shot, so an App-task timer
   tries again every CROP_WAIT_MS until the change applies. */
#ifndef CROP_WAIT_TIMER_START
#define CROP_WAIT_TIMER_START(ms) ui_timer_start(ms)
#endif
#define CROP_WAIT_MS 50U
static void crop_follow(volatile u32 *h) {
    volatile u32 *timer;
    crop_sync(h);
    if(!crop_wait(h)) return;
    timer=services_word(h,SERVICES_CROP_TIMER);
    if(!timer[0]) timer[0]=CROP_WAIT_TIMER_START(CROP_WAIT_MS);
}
#endif
static u32 crop_wait_fired(volatile u32 *h,u32 id) {
#ifdef CROP_NATIVE_BITS
    volatile u32 *timer=services_word(h,SERVICES_CROP_TIMER);
    u32 owner=h[GRKIT_HOST_FRAME_OWNER/4], adj=h[GRKIT_HOST_FRAME_PREVIEW_ADJ/4];
    if(!id || id!=timer[0]) return 0;
    timer[0]=0;
    /* The live view of movies takes the camera's factor, and a change of
       the factor there could block the App task. The next bind of the
       still live view applies the change (runtime/framing.c: bind_canvas). */
    if(!owner || !BYTE(owner,LIVEVIEW_MOVIE)) crop_follow(h);
    /* The change applied, here or at a bind: the ADJ preview painted its
       frame in the view of the factor before. */
    if(!timer[0] && adj && WORD(adj,ADJ_CANVAS)) MENU_PREVIEW_INVALIDATE(WORD(adj,ADJ_CANVAS));
    return 1;
#else
    (void)h; (void)id;
    return 0;
#endif
}
static void frame_preview(volatile u32 *h,u32 controller,u32 movie) {
    u32 frame=h[GRKIT_HOST_FRAME_PREVIEW/4], at=h[GRKIT_HOST_FRAME_PREVIEW_ADJ/4];
    u32 handle=h[GRKIT_HOST_MODULE_PREVIEW/4], value=h[GRKIT_HOST_MODULE_PREVIEW/4+1];
    u32 canvas=controller ? WORD(controller,ADJ_CANVAS) : 0;
    recipe_preview_follow(h,movie);
    frame_preview_set(h,controller,movie);
    if(canvas && (frame!=h[GRKIT_HOST_FRAME_PREVIEW/4] || at!=controller ||
                  handle!=h[GRKIT_HOST_MODULE_PREVIEW/4] || value!=h[GRKIT_HOST_MODULE_PREVIEW/4+1]))
        MENU_PREVIEW_INVALIDATE(canvas);
#ifdef CROP_NATIVE_BITS
    /* The live view follows the highlighted crop at once (crop_shown), or
       after the shot that the back end makes (crop_follow); the next bind
       of the live view would too, a little later. */
    if(!movie && (handle-1U==GRKIT_CORE_CROP || h[GRKIT_HOST_MODULE_PREVIEW/4]-1U==GRKIT_CORE_CROP) &&
       (handle!=h[GRKIT_HOST_MODULE_PREVIEW/4] || value!=h[GRKIT_HOST_MODULE_PREVIEW/4+1] ||
        frame!=h[GRKIT_HOST_FRAME_PREVIEW/4]))
        crop_follow(h);
#endif
}

/* The listed module of page `slot` (runtime/manage.h), or MANAGE_MODULES. */
static u32 page_listed(volatile u32 *h,u32 slot) {
    u32 choice=h[GRKIT_HOST_MODULE_CHOICE/4], listed=MANAGE_MODULES;
    if(slot<module_pages(h)) {
        h[GRKIT_HOST_MODULE_CHOICE/4]=slot;
        listed=manage_of_title(h,PAGE_WORD(CHOICE_ENTRY(h)[0],PAGE_TITLE));
    }
    h[GRKIT_HOST_MODULE_CHOICE/4]=choice;
    return listed;
}
/* Whether ADJ shows `page`, the selected module page: two rows or more, one
   row for a page of actions, or a page of settings or of a group. */
static u32 page_shown(volatile u32 *h,const MenuPage *page) {
    return page->rows(h)>=(page->flags&MENU_PAGE_ACTIONS ? 1U : 2U) || choice_direct(h) || choice_group(h);
}
/* The listed modules that the root of ADJ can show (runtime/manage.h): each
   with a module page that ADJ shows (page_shown), also while a soft Off
   stops it. The search reads each module page, so only the menu runs it,
   when the GRKit tab is added and when ADJ Order opens. The text hooks
   of the page read the result (GRKIT_HOST_ADJ_MODULES). */
static void manage_adj_refresh(volatile u32 *h) {
    u32 choice=h[GRKIT_HOST_MODULE_CHOICE/4], mask=0, slot, listed;
    for(slot=0;slot<module_pages(h);++slot) {
        menu_page(h,MODULE_PAGE(slot));
        if(choice_menu_only(h)) continue;
        listed=page_listed(h,slot);
        if(listed<MANAGE_MODULES && page_shown(h,menu_page(h,MODULE_PAGE(slot)))) mask|=1U<<listed;
    }
    /* menu_page selects a page: keep the page of the caller. */
    h[GRKIT_HOST_MODULE_CHOICE/4]=choice;
    h[GRKIT_HOST_ADJ_MODULES/4]=mask;
}
static u32 manage_adj_modules(volatile u32 *h) { return h[GRKIT_HOST_ADJ_MODULES/4]; }
/* Visible modules as a bit mask: each module page with two rows or more,
   or one row for a page of actions, unless a soft Off stopped its module,
   and the GRKit switch while a module loaded. A page of CORE.TONE has rows
   only with effects. Without such a page, About shows alone, so that the
   root has a row. In movie mode ADJ is the same, but a module page shows
   only for a setting that movies have: CORE.TONE, CORE.RECIPE, whose
   recipes give movies their effect, Image Control, and white balance
   (runtime/recipe_page.h), and the setting of a layer on the live view of
   movies (movie_layer_setting). */
static u32 movie_layer_setting(volatile u32 *h,u32 handle) {
    u32 n=h[GRKIT_HOST_MODULE_LAYER_COUNT/4], i;
    if(n>GRKIT_MODULE_LAYERS_MAX) return 0;
    for(i=0;i<n;++i) {
        volatile u32 *l=h+GRKIT_HOST_MODULE_LAYERS/4+i*4;
        if(l[1]==handle && (l[2]&GRM_LAYER_MOVIE)) return 1;
    }
    return 0;
}
static u32 visible_modules(volatile u32 *h) {
    u32 choice=h[GRKIT_HOST_MODULE_CHOICE/4], mask=0, slot, listed, movie=tone_movie(h);
    for(slot=0;slot<module_pages(h);++slot) {
        menu_page(h,MODULE_PAGE(slot));
        if(choice_menu_only(h)) continue;
        listed=page_listed(h,slot);
        if(listed<MANAGE_MODULES && manage_stopped(h,listed)) continue;
        if(movie && CHOICE_ENTRY(h)[1]!=GRKIT_CORE_TONE && CHOICE_ENTRY(h)[1]!=GRKIT_CORE_RECIPE &&
           !movie_layer_setting(h,CHOICE_ENTRY(h)[1])) continue;
        if(page_shown(h,menu_page(h,MODULE_PAGE(slot)))) mask|=1U<<MODULE_PAGE(slot);
    }
    if(manage_switch_shown(h)) mask|=1U<<SWITCH_MODULE;
    /* Module management and the version are in the native MENU (runtime/menu.c).
       About shows only so that the root has a row. */
    if(!mask) mask=1U<<ABOUT_MODULE;
    /* menu_page selects a page: keep the page of the caller. */
    h[GRKIT_HOST_MODULE_CHOICE/4]=choice;
    return mask;
}
/* Whether the root of ADJ shows page `index` among the visible pages: a page
   of a listed module whose place is the root (runtime/manage.h:
   manage_place), and each other row. The toolbar shows a page that has an
   entry of its own (toolbar_pages), and ADJ shows no hidden page. */
static u32 root_place(volatile u32 *h,u32 index) {
    u32 listed;
    if(index>=module_pages(h)) return 1;
    listed=page_listed(h,index);
    return listed>=MANAGE_MODULES || manage_place(h,listed)==MANAGE_PLACE_ROOT;
}
/* The pages of the entries of the ADJ toolbar before GRKit in their order,
   and their number: each visible page whose listed module has an entry. */
static u32 toolbar_pages(volatile u32 *h,u32 *pages) {
    u32 mask=visible_modules(h), at[MANAGE_PINS], slot, listed, place, k, n=0;
    for(k=0;k<MANAGE_PINS;++k) at[k]=MODULE_TOTAL;
    for(slot=0;slot<module_pages(h);++slot) {
        if(!(mask>>slot&1)) continue;
        listed=page_listed(h,slot);
        if(listed>=MANAGE_MODULES) continue;
        place=manage_place(h,listed);
        if(place>=MANAGE_PLACE_PIN && at[place-MANAGE_PLACE_PIN]==MODULE_TOTAL) at[place-MANAGE_PLACE_PIN]=slot;
    }
    for(k=0;k<MANAGE_PINS;++k) if(at[k]<MODULE_TOTAL) pages[n++]=at[k];
    return n;
}
/* The root order in `order`, and its length: the module pages in the order
   of their modules (CORE.POS, runtime/manage.h), which applies at once, then
   the GRKit switch and the core rows. */
static u32 root_order(volatile u32 *h,u32 *order) {
    u32 n=module_pages(h), keys[GRKIT_MODULE_PAGES_MAX], i, j, t;
    for(i=0;i<n;++i) {
        u32 listed=page_listed(h,i);
        keys[i]=listed<MANAGE_MODULES ? manage_key(h,listed) : 3*MANAGE_DEFAULT_KEY+i;
        order[i]=MODULE_PAGE(i);
        for(j=i;j && keys[j-1]>keys[j];--j) {
            t=keys[j]; keys[j]=keys[j-1]; keys[j-1]=t;
            t=order[j]; order[j]=order[j-1]; order[j-1]=t;
        }
    }
    order[n]=SWITCH_MODULE; order[n+1]=MANAGE_MODULE; order[n+2]=ABOUT_MODULE;
    return n+3;
}
/* The module of a root row, or of the last row for a row past the end. */
static u32 root_module(volatile u32 *h,u32 row) {
    u32 mask=visible_modules(h), order[GRKIT_MODULE_PAGES_MAX+3], n=root_order(h,order), i, last=0;
    for(i=0;i<n;++i) {
        if(!(mask>>order[i]&1) || !root_place(h,order[i])) continue;
        if(!row--) return order[i];
        last=order[i];
    }
    return last;
}
/* The root row of a module, or the number of root rows for MODULE_TOTAL. */
static u32 root_row(volatile u32 *h,u32 module) {
    u32 mask=visible_modules(h), order[GRKIT_MODULE_PAGES_MAX+3], n=root_order(h,order), row=0, i;
    for(i=0;i<n && order[i]!=module;++i) row+=(mask>>order[i]&1) && root_place(h,order[i]);
    return row;
}
static u32 root_count(volatile u32 *h) { return root_row(h,MODULE_TOTAL); }
/* The module of the current row: the row's module at the root, else the open page. */
static u32 current_index(volatile u32 *h) {
    return h[GRKIT_HOST_MENU_LEVEL/4]==MENU_ROOT ? root_module(h,h[GRKIT_HOST_MENU_CURSOR/4]) : h[GRKIT_HOST_MODULE/4];
}
/* The page of module `index` past the root. A settings page
   (GRKIT_PAGE_SETTINGS) has no labels of its own, so it shows as a child of a
   group (child_module): the values of its first setting, with their texts
   and icons. An entry of the toolbar and the development list show it. */
static const MenuPage *open_page(volatile u32 *h,u32 index) {
    const MenuPage *page=menu_page(h,index);
    return page==&choice_settings_module && choice_direct(h) ? &child_module : page;
}
static const MenuPage *current_module(volatile u32 *h) {
    u32 index=current_index(h);
    return h[GRKIT_HOST_MENU_LEVEL/4]==MENU_MODULE ? open_page(h,index) : menu_page(h,index);
}
static u32 count(volatile u32 *h) {
    return h[GRKIT_HOST_MENU_LEVEL/4]==MENU_ROOT ? root_count(h) : current_module(h)->rows(h);
}
/* The page learns that its highlighted row changed, so the page of CORE.TONE
   can preview the row in the live view. */
static void highlight(volatile u32 *h) {
    const MenuPage *module;
    if(h[GRKIT_HOST_MENU_LEVEL/4]!=MENU_MODULE || h[GRKIT_HOST_MODULE/4]>=MODULE_TOTAL) return;
    module=menu_page(h,h[GRKIT_HOST_MODULE/4]);
    if(module->highlight) module->highlight(h);
}
/* Fn applies to the highlighted row of a page that has native parameters,
   and to the root row of such a page for its committed row. */
static u32 parameters_row(volatile u32 *h) {
    const MenuPage *module;
    u32 row=h[GRKIT_HOST_MENU_CURSOR/4];
    if(h[GRKIT_HOST_MENU_LEVEL/4]==MENU_ROOT) {
        module=menu_page(h,root_module(h,row));
        row=module->committed(h);
    }
    else if(h[GRKIT_HOST_MENU_LEVEL/4]!=MENU_MODULE || h[GRKIT_HOST_MODULE/4]>=MODULE_TOTAL) return 0;
    else module=menu_page(h,h[GRKIT_HOST_MODULE/4]);
    return module->parameters && module->parameters(h,row);
}
/* Each module opens at its committed row. Image Control previews from there. */
static void menu_open(volatile u32 *h,u32 module) {
    h[GRKIT_HOST_MODULE/4]=module;
    h[GRKIT_HOST_MENU_LEVEL/4]=MENU_MODULE;
    h[GRKIT_HOST_MENU_CURSOR/4]=menu_page(h,module)->committed(h);
}
/* A child settings page returns to the group row that opened it. Choice
   pages still return to their committed value, which may have changed. */
static void menu_return_page(volatile u32 *h,u32 row) {
    menu_open(h,h[GRKIT_HOST_MODULE/4]);
    if(current_module(h)==&group_module && row<count(h)) h[GRKIT_HOST_MENU_CURSOR/4]=row;
}
/* ADJ opens at the root. About always shows there, so the root has a row even
   when no module page is visible. */
static void menu_start(volatile u32 *h) {
    h[GRKIT_HOST_MENU_LEVEL/4]=MENU_ROOT;
    h[GRKIT_HOST_MENU_CURSOR/4]=0;
    h[GRKIT_HOST_MODULE/4]=0;
}
/* Each ADJ session opens at the root, on the row of the module that was
   highlighted or open when the last session ended. */
static void menu_normalize(volatile u32 *h);
static void menu_reopen(volatile u32 *h) {
    u32 module=h[GRKIT_HOST_MODULE/4], row, parent=group_parent(h,module,&row);
    if(parent<MODULE_TOTAL) module=parent;
    h[GRKIT_HOST_MENU_LEVEL/4]=MENU_ROOT;
    h[GRKIT_HOST_MENU_CURSOR/4]=module<MODULE_TOTAL && visible_modules(h)>>module&1 && root_place(h,module) ?
        root_row(h,module) : 0;
    menu_normalize(h);
}
/* Whether a page can be open: a visible module, or a child of a visible group. */
static u32 page_reachable(volatile u32 *h,u32 module) {
    u32 row, parent=group_parent(h,module,&row);
    return visible_modules(h)>>(parent<MODULE_TOTAL ? parent : module)&1;
}
static void menu_normalize(volatile u32 *h) {
    u32 module=h[GRKIT_HOST_MODULE/4];
    if(h[GRKIT_HOST_MENU_LEVEL/4]<MENU_ROOT || h[GRKIT_HOST_MENU_LEVEL/4]>MENU_MODULE || module>=MODULE_TOTAL ||
       (h[GRKIT_HOST_MENU_LEVEL/4]==MENU_MODULE && (!page_reachable(h,module) || !menu_page(h,module)->rows(h))))
        menu_start(h);
    if(h[GRKIT_HOST_MENU_CURSOR/4]>=count(h)) h[GRKIT_HOST_MENU_CURSOR/4]=0;
}
/* OK on a root row opens its page. A row without a page, such as About, does nothing. */
static void menu_confirm(volatile u32 *h) {
    menu_normalize(h);
    if(h[GRKIT_HOST_MENU_LEVEL/4]==MENU_ROOT) {
        u32 module=root_module(h,h[GRKIT_HOST_MENU_CURSOR/4]);
        const MenuPage *page=menu_page(h,module);
        if(page->rows(h) && (module>=module_pages(h) || !choice_direct(h))) menu_open(h,module);
    }
    else current_module(h)->apply(h,h[GRKIT_HOST_MENU_CURSOR/4]);
}
/* Return false at the top level so the caller can restore the stock ADJ page. */
static u32 menu_back(volatile u32 *h) {
    /* Leaving a level without OK restores the committed effect in the live view. */
    h[GRKIT_HOST_PREVIEW/4]=0;
    menu_normalize(h);
    if(h[GRKIT_HOST_MENU_LEVEL/4]==MENU_ROOT) return 0;
    /* A child returns to its row of the group. */
    {
        u32 row, parent=group_parent(h,h[GRKIT_HOST_MODULE/4],&row);
        if(parent<MODULE_TOTAL) {
            menu_open(h,parent);
            h[GRKIT_HOST_MENU_CURSOR/4]=row;
            return 1;
        }
    }
    h[GRKIT_HOST_MENU_LEVEL/4]=MENU_ROOT;
    h[GRKIT_HOST_MENU_CURSOR/4]=root_row(h,h[GRKIT_HOST_MODULE/4]);
    return 1;
}
#endif
