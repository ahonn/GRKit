#ifndef GRKIT_MENU_TAB_H
#define GRKIT_MENU_TAB_H
/* The GRKit tab of the native MENU (runtime/menu.c), after Setup.

   The TopMenu object has room for its five tabs only. So GRKit shares the
   place of Setup: while GRKit shows, its tab block and its position record
   (runtime/services.h: MENU_ROWS_TAB) are in the object as those of Setup,
   and the services block keeps those of Setup. Each native method then reads
   the rows of GRKit as it reads those of a native tab. The title text ID of
   the block tells which of the two is in place.

   The camera saves the current tab and the positions as MENU ends, and loads
   them as MENU returns from a page. Setup is in its place before the save, so
   the camera saves only its own tabs. GRKit takes its place again after the
   load. After a restart, MENU that was left on GRKit opens on Setup. */
#define MENU_TABS_NATIVE (MENU_TAB_SETUP+1U)
#define MENU_TAB_GRKIT MENU_TABS_NATIVE
#define MENU_TOP_RECORD_SIZE 12U
#define MENU_LEVEL_TABS 0U
#define MENU_LEVEL_ROWS 2U
static u32 menu_tab_shared(volatile u32 *h) {
    return h[GRKIT_HOST_SERVICES/4] && services_word(h,SERVICES_MENU)[MENU_ROWS_COUNT/4];
}
/* Whether GRKit is in the place of Setup. */
static u32 menu_tab_in(u32 top) {
    return HALF(top,MENU_TOP_BLOCKS+MENU_TAB_SETUP*MENU_TOP_BLOCK_SIZE+MENU_TAB_TITLE)==MENU_ROW_LABEL_TEXT;
}
static u32 menu_tab_current(u32 top) {
    u32 tab=BYTE(top,MENU_TOP_TAB);
    return tab==MENU_TAB_SETUP && menu_tab_in(top) ? MENU_TAB_GRKIT : tab;
}
/* Exchange GRKit and Setup in the object and the services block. */
static void menu_tab_swap(volatile u32 *h,u32 top) {
    volatile u32 *other=services_word(h,SERVICES_MENU+MENU_ROWS_TAB);
    u32 at=top+MENU_TOP_BLOCKS+MENU_TAB_SETUP*MENU_TOP_BLOCK_SIZE, i, word;
    for(i=0;i<MENU_TOP_BLOCK_SIZE/4;++i) { word=WORD(at,4*i); WORD(at,4*i)=other[i]; other[i]=word; }
    other=services_word(h,SERVICES_MENU+MENU_ROWS_TAB_RECORD);
    at=top+MENU_TOP_RECORDS+MENU_TAB_SETUP*MENU_TOP_RECORD_SIZE;
    for(i=0;i<MENU_TOP_RECORD_SIZE/4;++i) { word=WORD(at,4*i); WORD(at,4*i)=other[i]; other[i]=word; }
}
/* Change to tab `tab`. FW_MENU_TAB_SET stores the position of the tab that it
   leaves, or clears it when the camera keeps no position, so a swap comes
   after it when the current tab is in the shared place. */
static void menu_tab_go(volatile u32 *h,u32 top,u32 tab) {
    u32 place=tab<MENU_TAB_SETUP ? tab : MENU_TAB_SETUP, now=menu_tab_current(top);
    if(tab==now) return;
    if(now>=MENU_TAB_SETUP && place==MENU_TAB_SETUP) {
        CALL2(FW_MENU_TAB_SET)(top,place);
        menu_tab_swap(h,top);
        CALL1(FW_MENU_TAB_HEADER)(top);
        CALL1(FW_MENU_TAB_FILL)(top);
        return;
    }
    if(tab==MENU_TAB_GRKIT) menu_tab_swap(h,top);
    CALL2(FW_MENU_TAB_SET)(top,place);
    if(now==MENU_TAB_GRKIT) menu_tab_swap(h,top);
}
/* The change to the next or the previous tab, in place of the native ones. A
   key repeat stops at the last or the first tab. */
A32_ENTRY void menu_tab_next(u32 top,u32 repeat) {
    volatile u32 *h=menu_header();
    u32 now=menu_tab_current(top), last=menu_tab_shared(h) ? MENU_TAB_GRKIT : MENU_TAB_SETUP;
    if(now<last) menu_tab_go(h,top,now+1U);
    else if(!repeat) menu_tab_go(h,top,0);
}
A32_ENTRY void menu_tab_prev(u32 top,u32 repeat) {
    volatile u32 *h=menu_header();
    u32 now=menu_tab_current(top), last=menu_tab_shared(h) ? MENU_TAB_GRKIT : MENU_TAB_SETUP;
    if(now) menu_tab_go(h,top,now-1U);
    else if(!repeat) menu_tab_go(h,top,last);
}
/* A touch of the icon of tab `tab`. A touch of the current tab shows its next
   section, which the native method does for the place of the tab: the result
   is that place, or -1 when the touch is done. */
__attribute__((used)) int menu_tab_touched(u32 top,u32 tab) {
    volatile u32 *h=menu_header();
    if(tab==menu_tab_current(top)) return (int)BYTE(top,MENU_TOP_TAB);
    menu_tab_go(h,top,tab);
    if(BYTE(top,MENU_TOP_LEVEL)!=MENU_LEVEL_ROWS) CALL2(FW_MENU_TAB_LEVEL)(top,MENU_LEVEL_ROWS);
    return -1;
}
extern void menu_tab_tap(u32 top,u32 tab);
static void menu_tab_icon_touch(u32 top) { menu_tab_tap(top,MENU_TAB_GRKIT); }
/* The icon view of GRKit, a view as those of the native tabs. */
#define MENU_TAB_ICON_SIDE 80U
#define MENU_TAB_ICON_CENTER 1U
static u32 menu_tab_icon(volatile u32 *h,u32 top) {
    volatile u32 *view=services_word(h,SERVICES_MENU+MENU_ROWS_TAB_ICON), *owner=services_word(h,SERVICES_MENU+MENU_ROWS_TAB_TOP);
    u32 binding[3]={(u32)menu_tab_icon_touch,0,top};
    u32 callback[4]={(u32)binding,0,FW_ADJ_TOUCH_ENTER,FW_ADJ_TOUCH_LEAVE};
    if(owner[0]==top) return view[0];
    owner[0]=top;
    view[0]=ui_create(UI_VIEW_ICON,0,0,MENU_TAB_ICON_SIDE,MENU_TAB_ICON_SIDE);
    if(!view[0]) return 0;
    CALL2(FW_ICON_VIEW_STYLE)(view[0],MENU_TAB_ICON_CENTER);
    CALL2(FW_ICON_VIEW_STYLE_Y)(view[0],MENU_TAB_ICON_CENTER);
    CALL2(FW_VIEW_SET_TOUCH)(view[0],(u32)callback);
    CALL2(FW_VIEW_SET_TOUCHABLE)(view[0],1);
    ui_attach(WORD(top,MENU_TOP_ROOT),view[0]);
    return view[0];
}
/* Draw the tab icons, in place of the native method. The native icons are
   80 pixels apart. Six icons are 70 pixels apart, from 10 pixels higher, so
   the mark of the first one stays below the title line and that of the last
   one on the screen. */
A32_ENTRY void menu_tab_strip(u32 top) {
    volatile u32 *h=menu_header();
    u32 focus=BYTE(top,MENU_TOP_LEVEL)==MENU_LEVEL_TABS, tab, now, tabs, first, pitch;
    if(h[GRKIT_HOST_SERVICES/4]) menu_rows_install(h);
    tabs=menu_tab_shared(h) ? MENU_TABS_NATIVE+1U : MENU_TABS_NATIVE;
    first=tabs>MENU_TABS_NATIVE ? 50 : 60;
    pitch=tabs>MENU_TABS_NATIVE ? 70 : 80;
    now=menu_tab_current(top);
    for(tab=0;tab<tabs;++tab) {
        u32 view=tab<MENU_TABS_NATIVE ? WORD(top,MENU_TOP_ICONS+4*tab) : menu_tab_icon(h,top), icon;
        if(!view) continue;
        /* The descriptor, and not the block, has the icons of Setup while
           GRKit is in its place. */
        if(tab==MENU_TAB_GRKIT) icon=tab!=now ? GRKIT_ICON_TAB(2) : focus ? GRKIT_ICON_TAB(1) : GRKIT_ICON_TAB(0);
        else icon=HALF(WORD(FW_MENU_TABS+4*tab,0),tab!=now ? MENU_TAB_ICON_OTHER : focus ? MENU_TAB_ICON_FOCUS : MENU_TAB_ICON);
        CALL2(FW_ICON_VIEW_SET_ICON)(view,icon);
        CALL2(FW_VIEW_SET_Y)(view,first+pitch*tab);
        CALL2(FW_VIEW_SET_VISIBLE)(view,1);
    }
    if(focus) CALL2(FW_VIEW_SET_Y)(WORD(top,MENU_TOP_MARKER),first+pitch*now+10U);
    CALL2(FW_VIEW_SET_VISIBLE)(WORD(top,MENU_TOP_MARKER),focus);
}
/* The end of MENU stored the position of the current tab, before the camera
   saves the tab and the positions. */
A32_ENTRY void menu_tab_store(u32 top) {
    volatile u32 *h=menu_header();
    CALL1(FW_MENU_TAB_STORE)(top);
    if(!menu_tab_in(top)) return;
    menu_tab_swap(h,top);
    services_word(h,SERVICES_MENU+MENU_ROWS_TAB_RESUME)[0]=1;
}
/* MENU starts from controller `id`: the camera loaded the tab and the
   positions, or cleared them. A start with cleared positions clears that of
   GRKit too. */
A32_ENTRY void menu_tab_enter(u32 top,u32 id) {
    volatile u32 *h=menu_header(), *resume;
    u32 i;
    CALL2(FW_MENU_TAB_ENTER)(top,id);
    if(!menu_tab_shared(h)) return;
    resume=services_word(h,SERVICES_MENU+MENU_ROWS_TAB_RESUME);
    if(!resume[0]) return;
    resume[0]=0;
    if(BYTE(top,MENU_TOP_TAB)==MENU_TAB_SETUP) menu_tab_swap(h,top);
    else for(i=0;i<MENU_TOP_RECORD_SIZE/4;++i) services_word(h,SERVICES_MENU+MENU_ROWS_TAB_RECORD)[i]=0;
}
#endif /* GRKIT_MENU_TAB_H */
