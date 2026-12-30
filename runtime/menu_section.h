#ifndef GRKIT_MENU_SECTION_H
#define GRKIT_MENU_SECTION_H
/* The rows of the GRKit tab of the native MENU (runtime/menu.c), which
   runtime/menu_tab.h shows after Setup. The rows are made once, as MENU first
   shows after INSTALL.

   The rows: the GRKit switch, which turns each module off and on at once
   (runtime/manage.h); GRKit Settings, which opens Enable at Start, which
   decides the switch at each start, Distance Unit, Mode Dial, and ADJ
   Order, which orders the module pages in ADJ (runtime/menu_settings.h:
   CORE_PAGE); a row for each listed module, which opens its Enable row, its
   Options row, and the settings of its module page; the number of module
   files that did not load, which opens nothing; then About GRKit, which
   shows the GRKit version and the project address.

   A row targets MENU_ROW_TARGET + its slot, which no controller has: the
   controller change becomes a change to the borrowed settings submenu with
   the settings of the row. MENU on the submenu returns to MENU. A filler
   gives the row the text IDs MENU_ROW_LABEL_TEXT and MENU_ROW_VALUE_TEXT,
   and the text hook gives the label and the value of the row for its
   views. The title of the tab and of its sections has the text ID
   MENU_ROW_LABEL_TEXT too, which no native MENU row or title has: the text
   hook shows GRKit for it while no submenu or value page that borrows the ID
   shows. */
#define MENU_ROW_TARGET 0x2000f00U
#define MENU_ROW_GRKIT 1U
#define MENU_ROW_LISTED 2U
#define MENU_ROW_SWITCH 4U
#define MENU_ROW_CORE 5U
#define MENU_ROW_NOT_LOADED 6U
/* The model snapshot that a cancel of the parameter page restores, as
   open_parameters takes it from ADJ. FW_ADJ_SNAPSHOT reads only the movie
   flag of its controller: GR III the byte ADJ_MOVIE_FIELD, GR IV a global
   setting. So MENU passes a stand-in whose flag reads still: a constant 0
   byte at the field. */
static const u8 adj_still[1]={0};
static void menu_still_snapshot(void) {
#ifdef ADJ_MOVIE_FIELD
    CALL1(FW_ADJ_SNAPSHOT)((u32)adj_still-ADJ_MOVIE_FIELD);
#else
    CALL1(FW_ADJ_SNAPSHOT)((u32)adj_still);
#endif
}
/* The text IDs of the label and the value of a MENU row, and of the titles
   of the tab: those of the first two rows of the borrowed submenu. No view of
   a native tab shows them, so the text hook can claim them there; it gives
   the texts of one screen at a time (menu_text_override). */
#define MENU_ROW_LABEL_TEXT (settings_row_texts[0])
#define MENU_ROW_VALUE_TEXT (settings_row_texts[1])
_Static_assert(MENU_TOP_BLOCK_SIZE<=MENU_ROWS_TAB_SIZE,"The services block holds a MENU tab");
static volatile u32 *menu_row(volatile u32 *h,u32 slot) {
    return services_word(h,SERVICES_MENU+MENU_ROWS_FIRST+slot*MENU_ROW_SIZE);
}
/* The fillers of the rows (below). */
static void (*const fillers[MENU_ROWS_SLOTS])(u32,u32);
static u32 menu_rows_add(volatile u32 *h,u32 slots,u32 kind,u32 module) {
    u32 tab=(u32)services_word(h,SERVICES_MENU+MENU_ROWS_TAB);
    WORD(tab,MENU_TAB_FILLERS+8*slots)=(u32)fillers[slots];
    WORD(tab,MENU_TAB_TARGETS+4*slots)=kind==MENU_ROW_NOT_LOADED ? MENU_TAB_NO_PAGE : MENU_ROW_TARGET+slots;
    menu_row(h,slots)[MENU_ROW_MODULE/4]=module;
    menu_row(h,slots)[MENU_ROW_KIND/4]=kind;
    return slots+1;
}
/* A section of the tab, from row `row`. */
static void menu_rows_section(volatile u32 *h,u32 row) {
    u32 tab=(u32)services_word(h,SERVICES_MENU+MENU_ROWS_TAB), n=BYTE(tab,MENU_TAB_SECTIONS);
    HALF(tab,MENU_TAB_TITLES+2*n)=MENU_ROW_LABEL_TEXT;
    BYTE(tab,MENU_TAB_STARTS+n)=(u8)row;
    BYTE(tab,MENU_TAB_SECTIONS)=(u8)(n+1);
}
_Static_assert(MENU_ROWS_SLOTS<=MENU_TAB_MAX_ROWS,"The tab has room for each row");
/* Make the rows, and the tab block with them, once. */
static void menu_rows_install(volatile u32 *h) {
    volatile u32 *state=services_word(h,SERVICES_MENU);
    u32 tab=(u32)services_word(h,SERVICES_MENU+MENU_ROWS_TAB), slots=0, i;
    if(state[MENU_ROWS_DONE/4]) return;
    state[MENU_ROWS_DONE/4]=1;
    for(i=0;i<MENU_ROWS_TAB_SIZE/4;++i) WORD(tab,4*i)=0;
    HALF(tab,MENU_TAB_TITLE)=MENU_ROW_LABEL_TEXT;
    descriptor(services_word(h,SERVICES_MENU+MENU_ROWS_TITLE_AT),grkit_title);
    /* The switch and GRKit Settings, which show with a setting, then the
       modules in their default order, which the ADJ Order row changes only in
       ADJ, then the rest, each in a section. */
    core_refresh(h);
    if(manage_switch_shown(h)) slots=menu_rows_add(h,slots,MENU_ROW_SWITCH,0);
    if(core_rows(h)) slots=menu_rows_add(h,slots,MENU_ROW_CORE,0);
    if(slots) menu_rows_section(h,0);
    /* A color-only module on a monochrome camera gets no row. */
    for(i=0;i<manage_count(h);++i) {
        if(manage_status(h,i)==MANAGE_COLOR_ONLY) continue;
        if(!slots || menu_row(h,slots-1)[MENU_ROW_KIND/4]!=MENU_ROW_LISTED) menu_rows_section(h,slots);
        slots=menu_rows_add(h,slots,MENU_ROW_LISTED,i);
    }
    menu_rows_section(h,slots);
    if(manage_word(h,MANAGE_OVERFLOW)) slots=menu_rows_add(h,slots,MENU_ROW_NOT_LOADED,0);
    slots=menu_rows_add(h,slots,MENU_ROW_GRKIT,0);
    BYTE(tab,MENU_TAB_ROWS)=(u8)slots;
#ifdef MENU_TAB_PAGES
    for(i=0;i*MENU_TAB_PAGE_ROWS<slots;++i) BYTE(tab,MENU_TAB_PAGES+1U+i)=(u8)(i*MENU_TAB_PAGE_ROWS);
    BYTE(tab,MENU_TAB_PAGES)=(u8)i;
#endif
    state[MENU_ROWS_COUNT/4]=slots;
}
/* Open the page of listed module `module`. */
static u32 menu_listed_opens(volatile u32 *h,u32 module) {
    services_word(h,SERVICES_MENU+MENU_ROWS_LISTED)[0]=module;
    services_word(h,SERVICES_MENU+MENU_ROWS_PAGE)[0]=listed_page(h,module);
    settings_start(h,LISTED_PAGE);
    wireless_opens(h);
    return SETTINGS_SUBMENU;
}
static u32 menu_rows_controller(volatile u32 *h,u32 id) {
    u32 slot=id-MENU_ROW_TARGET, kind, module;
    if(!h[GRKIT_HOST_SERVICES/4]) return id;
    /* Parent and child share one native submenu. MENU can therefore return
       to that same controller. Check the incoming target before translating
       a child link; a value page returning to the submenu is not a Back. */
    u32 self_back=id==SETTINGS_SUBMENU && services_word(h,SERVICES_MENU+MENU_ROWS_CURRENT)[0]==SETTINGS_SUBMENU;
    /* Only a return to a parent page keeps a row for the cursor. */
    services_word(h,SERVICES_MENU+MENU_ROWS_BACK_ROW)[0]=0;
    /* A child returns to its group, and a group of the core and ADJ Order to
       GRKit Settings, with the cursor on the row that opened it
       (menu_settings_transition). */
    if((id==menu_return(h) || self_back) && (h[GRKIT_HOST_SETTINGS/4]&SETTINGS_PARENT)) {
        u32 child=(h[GRKIT_HOST_SETTINGS/4]&0xffffU)-1U, row;
        settings_start(h,LISTED_PAGE);
        for(row=0;row<listed_rows(h) && listed_child(h,row)!=child;++row) {}
        if(row<listed_rows(h)) services_word(h,SERVICES_MENU+MENU_ROWS_BACK_ROW)[0]=row+1U;
        return SETTINGS_SUBMENU;
    }
    if((id==menu_return(h) || self_back) && (h[GRKIT_HOST_SETTINGS/4]&SETTINGS_IN_CORE)) {
        u32 g=core_group_open(h);
        const Setting *from=g<CORE_GROUPS ? core_group_settings+g : &adj_order_setting;
        u32 row;
        settings_start(h,CORE_PAGE);
        for(row=0;row<core_rows(h) && core_row_setting(h,row)!=from;++row) {}
        if(row<core_rows(h)) services_word(h,SERVICES_MENU+MENU_ROWS_BACK_ROW)[0]=row+1U;
        return SETTINGS_SUBMENU;
    }
    if((id==MENU_ADJ_TARGET || (id>=MENU_GROUP_PAGE_TARGET && id<MENU_GROUP_PAGE_TARGET+CORE_GROUPS)) &&
       settings_page(h)==core_page_settings) {
        settings_start(h,id==MENU_ADJ_TARGET ? MANAGE_MODULE : GROUP_PAGE(id-MENU_GROUP_PAGE_TARGET));
        h[GRKIT_HOST_SETTINGS/4]|=SETTINGS_IN_CORE;
        return SETTINGS_SUBMENU;
    }
    if(self_back && (h[GRKIT_HOST_SETTINGS/4]&0xffffU)==LISTED_PAGE+1 &&
       listed_slot(h)<module_pages(h) && menu_page(h,listed_slot(h))==&group_module) return menu_return(h);
    if(id>=MENU_GROUP_TARGET && id<MENU_GROUP_TARGET+SETTING_ROWS && settings_page(h)==listed_settings) {
        u32 child=listed_child(h,id-MENU_GROUP_TARGET);
        if(child<module_pages(h)) {
            settings_start(h,child);
            h[GRKIT_HOST_SETTINGS/4]|=SETTINGS_PARENT;
            return SETTINGS_SUBMENU;
        }
    }
    /* The Fn adjustments row of the page of Image Control. Without a
       committed effect, it opens nothing. */
    if(id==MENU_FN_TARGET) {
        if(!h[GRKIT_HOST_ACTIVE/4]) return SETTINGS_SUBMENU;
        menu_still_snapshot();
        h[GRKIT_HOST_PARAMETERS/4]=h[GRKIT_HOST_ACTIVE/4]|1U;
        h[GRKIT_HOST_SETTINGS/4]|=SETTINGS_FN;
        return IC_PARAMETERS_CONTROLLER;
    }
    if(slot>=services_word(h,SERVICES_MENU)[MENU_ROWS_COUNT/4]) return id;
    kind=menu_row(h,slot)[MENU_ROW_KIND/4];
    module=menu_row(h,slot)[MENU_ROW_MODULE/4];
    /* Enable GRKit opens its value page at once: On or Off. */
    if(kind==MENU_ROW_SWITCH) {
        settings_start(h,SWITCH_MODULE);
        return settings_pages[0];
    }
    /* GRKit Settings opens its page (CORE_PAGE). */
    if(kind==MENU_ROW_CORE) {
        settings_start(h,CORE_PAGE);
        return SETTINGS_SUBMENU;
    }
    if(kind==MENU_ROW_LISTED) return menu_listed_opens(h,module);
    /* About GRKit opens the page of an update over Wi-Fi that waits, the
       first row of GRKit Settings (runtime/menu_settings.h: update_setting),
       else the camera information page (menu_info_fill). */
    if(update_waiting(h)) {
        settings_start(h,CORE_PAGE);
        return settings_pages[0];
    }
    services_word(h,SERVICES_MENU+MENU_ROWS_ABOUT)[0]=MENU_ABOUT_GRKIT;
    return INFO_CONTROLLER;
}
static const u16 no_text[]={0};
/* The value of the About GRKit row: safe mode, an update over Wi-Fi that
   waits, an effects choice or a confirmed update for the next start, or the
   version. */
static const u16 *grkit_value(volatile u32 *h) {
    if(manage_word(h,MANAGE_FLAGS)&MANAGE_SAFE_MODE) return text(h,TEXT_SAFE_MODE);
    if(update_waiting(h)) return update_title(h);
    if(effects_changed(h) || h[GRKIT_HOST_UPDATE/4]==GRKIT_UPDATE_CONFIRMED ||
       h[GRKIT_HOST_UPDATE/4]==GRKIT_UPDATE_READY) return text(h,TEXT_RESTART);
    return text(h,TEXT_ABOUT+2);
}
/* The label and the value of the row of listed module `module`, and whether
   it is Wireless Transfer. A loaded page shows the value that it gives
   (MenuListing), such as the children of a group that are on, else a choice
   page its value, and a settings-only page the value of its first row, as
   Flash its compensation. Each shows Off while the module or switch is Off.
   Another module shows its Enable value. */
static u32 listed_texts(volatile u32 *h,u32 module,const u16 **label,const u16 **value) {
    u32 page=listed_page(h,module);
    const MenuPage *m;
    if(page>=module_pages(h)) {
        *label=manage_name(h,module);
        *value=on_off_text(h,manage_off(h,module));
        return 0;
    }
    m=menu_page(h,page);
    *label=m->title(h);
    *value=manage_halted(h,module) ? on_off_text(h,1) : m->menu && m->menu->value ? m->menu->value(h) :
           choice_direct(h) ? child_summary(h) : m->label(h,m->committed(h));
    return m==&wireless_module;
}
/* A filler: the label and the value of row view `row`. The views are known
   first, because a setter asks the text hook at once. A view measures its
   text only when its ID changes, so each gets ID 0 first. */
static void menu_row_fill(u32 slot,u32 row) {
    volatile u32 *h=menu_header(), *at=menu_row(h,slot);
    u32 kind, module, wireless=0;
    const u16 *label, *value;
    if(!h[GRKIT_HOST_SERVICES/4] || slot>=services_word(h,SERVICES_MENU)[MENU_ROWS_COUNT/4]) return;
    /* The text hook finds a row by the address of its view, and a row view
       can move to another slot when the list scrolls: a view is in one slot. */
    {
        u32 label_view=MENU_OBJECT_WORD(row,MENU_ROW_LABEL_VIEW), value_view=MENU_OBJECT_WORD(row,MENU_ROW_VALUE_VIEW), s;
        for(s=0;s<MENU_ROWS_SLOTS;++s) {
            volatile u32 *other=menu_row(h,s);
            if(other[MENU_ROW_LABEL/4]==label_view || other[MENU_ROW_LABEL/4]==value_view) other[MENU_ROW_LABEL/4]=0;
            if(other[MENU_ROW_VALUE/4]==label_view || other[MENU_ROW_VALUE/4]==value_view) other[MENU_ROW_VALUE/4]=0;
        }
        at[MENU_ROW_LABEL/4]=label_view;
        at[MENU_ROW_VALUE/4]=value_view;
    }
    kind=at[MENU_ROW_KIND/4];
    module=at[MENU_ROW_MODULE/4];
    if(kind==MENU_ROW_SWITCH) { label=switch_menu_label(h); value=on_off_text(h,manage_all_off(h)); }
    else if(kind==MENU_ROW_CORE) { label=core_settings_title(h); value=no_text; }
    else if(kind==MENU_ROW_NOT_LOADED) {
        u32 n=manage_word(h,MANAGE_OVERFLOW);
        label=text(h,TEXT_NOT_LOADED);
        value=n && n<=MANAGE_MODULES ? manage_positions[n-1U] : no_text;
    }
    else if(kind==MENU_ROW_LISTED) wireless=listed_texts(h,module,&label,&value);
    else { label=text(h,TEXT_ABOUT); value=grkit_value(h); }
    descriptor(at+MENU_ROW_LABEL_TEXT_AT/4,label);
    descriptor(at+MENU_ROW_VALUE_TEXT_AT/4,value);
    MENU_VIEW3(FW_STRING_VIEW_RESET,at[MENU_ROW_LABEL/4],0,0);
    MENU_VIEW3(FW_MENU_ROW_LABEL,row,MENU_ROW_LABEL_TEXT,MENU_ROW_LABEL_TEXT);
    MENU_VIEW3(FW_STRING_VIEW_RESET,at[MENU_ROW_VALUE/4],0,0);
    MENU_VIEW2(FW_MENU_ROW_VALUE,row,MENU_ROW_VALUE_TEXT);
    if(wireless) wireless_word(h,WIRELESS_COLUMN)[0]=MENU_OBJECT_WORD(at[MENU_ROW_VALUE/4],VIEW_FRAME);
    fit_value(at[MENU_ROW_VALUE/4]);
}
#define MENU_ROW_FILLER(n) \
    A32_ENTRY void menu_row_fill_##n(u32 menu,u32 row) { (void)menu; menu_row_fill(n,row); }
MENU_ROW_FILLER(0) MENU_ROW_FILLER(1) MENU_ROW_FILLER(2) MENU_ROW_FILLER(3)
MENU_ROW_FILLER(4) MENU_ROW_FILLER(5) MENU_ROW_FILLER(6) MENU_ROW_FILLER(7)
MENU_ROW_FILLER(8) MENU_ROW_FILLER(9) MENU_ROW_FILLER(10) MENU_ROW_FILLER(11)
MENU_ROW_FILLER(12) MENU_ROW_FILLER(13) MENU_ROW_FILLER(14) MENU_ROW_FILLER(15)
MENU_ROW_FILLER(16) MENU_ROW_FILLER(17) MENU_ROW_FILLER(18) MENU_ROW_FILLER(19)
_Static_assert(MENU_ROWS_SLOTS==20,"A filler for each row");
static void (*const fillers[MENU_ROWS_SLOTS])(u32,u32)={
    menu_row_fill_0,menu_row_fill_1,menu_row_fill_2,menu_row_fill_3,
    menu_row_fill_4,menu_row_fill_5,menu_row_fill_6,menu_row_fill_7,
    menu_row_fill_8,menu_row_fill_9,menu_row_fill_10,menu_row_fill_11,
    menu_row_fill_12,menu_row_fill_13,menu_row_fill_14,menu_row_fill_15,
    menu_row_fill_16,menu_row_fill_17,menu_row_fill_18,menu_row_fill_19};
/* Draw the value of the row of Wireless Transfer again while its MENU tab
   shows: a send changes it without a key. After a scroll the view can hold a
   row of the camera, which stays as it is. The view starts at its column
   again and measures the new text, as in menu_row_fill. */
static void menu_wireless_row(volatile u32 *h) {
    u32 current=services_word(h,SERVICES_MENU+MENU_ROWS_CURRENT)[0], slot, page, view;
    if(current!=MENU_OPEN_SHOOTING && current!=MENU_OPEN_PLAYBACK && current!=menu_return(h)) return;
    for(slot=0;slot<services_word(h,SERVICES_MENU)[MENU_ROWS_COUNT/4] && slot<MENU_ROWS_SLOTS;++slot) {
        volatile u32 *at=menu_row(h,slot);
        view=at[MENU_ROW_VALUE/4];
        if(at[MENU_ROW_KIND/4]!=MENU_ROW_LISTED || !view || MENU_OBJECT_HALF(view,STRING_VIEW_TEXT)!=MENU_ROW_VALUE_TEXT) continue;
        page=listed_page(h,at[MENU_ROW_MODULE/4]);
        if(page>=module_pages(h) || menu_page(h,page)!=&wireless_module || manage_halted(h,at[MENU_ROW_MODULE/4])) continue;
        descriptor(at+MENU_ROW_VALUE_TEXT_AT/4,wireless_listed_value(h));
        MENU_VIEW3(FW_STRING_VIEW_RESET,view,0,0);
        MENU_VIEW3(FW_STRING_VIEW_RESET,view,MENU_ROW_VALUE_TEXT,0);
        MENU_VALUE_MOVE(view,(int)wireless_word(h,WIRELESS_COLUMN)[0],VALUE_COLUMN);
        fit_value(view);
        MENU_VIEW1(FW_VIEW_INVALIDATE,view);
    }
}
/* The text of a view of a MENU row or of a title of the tab, or 0. */
static u32 menu_rows_text(volatile u32 *h,u32 view,u32 id) {
    u32 slot, n;
    if(!h[GRKIT_HOST_SERVICES/4]) return 0;
    n=services_word(h,SERVICES_MENU)[MENU_ROWS_COUNT/4];
    for(slot=0;slot<n && slot<MENU_ROWS_SLOTS;++slot) {
        volatile u32 *at=menu_row(h,slot);
        if(id==MENU_ROW_LABEL_TEXT && view==at[MENU_ROW_LABEL/4]) return (u32)(at+MENU_ROW_LABEL_TEXT_AT/4)|1U;
        if(id==MENU_ROW_VALUE_TEXT && view==at[MENU_ROW_VALUE/4]) return (u32)(at+MENU_ROW_VALUE_TEXT_AT/4)|1U;
    }
    if(n && id==MENU_ROW_LABEL_TEXT)
        return (u32)services_word(h,SERVICES_MENU+MENU_ROWS_TITLE_AT)|1U;
    return 0;
}
#endif /* GRKIT_MENU_SECTION_H */
