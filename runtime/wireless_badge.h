#ifndef GRKIT_WIRELESS_BADGE_H
#define GRKIT_WIRELESS_BADGE_H
/* The state of a send of Wireless Transfer (runtime/wireless.h) on the Wi-Fi
   icon of the camera, in the native information of the still live view. The icon has
   drawn when the badge paints (paint_after): the badge clears the lower right
   of the icon and draws its mark there: an arrow while photos go, a check
   mark, or an exclamation mark. While the camera joins the network, the icon
   blinks instead, once in two seconds.

   The includer is runtime/viewfinder.h. */
#ifndef WIRELESS_ICON_LEFT
#define WIRELESS_ICON_LEFT 400U
#define WIRELESS_ICON_TOP 0U
#endif
#define WIRELESS_ICON_SIZE 40U
#define WIRELESS_BADGE_LEFT 22U
#define WIRELESS_BADGE_TOP 20U
#define WIRELESS_BADGE_SIZE 18U
#define WIRELESS_MARK_SIZE 16U
#define WIRELESS_DRAWN_BLANK 0x100U
/* What the icon shows now: the state of the send, or 0 for the icon of the
   camera alone. */
static GRKIT_ICON_COMPACT u32 wireless_badge_shown(volatile u32 *h) {
    u32 owner=h[GRKIT_HOST_FRAME_OWNER/4], state;
    /* Without the wireless LAN, the camera draws no icon. */
    if(!h[GRKIT_HOST_SERVICES/4] || !h[GRKIT_HOST_WLAN/4] || !owner || BYTE(owner,LIVEVIEW_MOVIE) || native_display()!=DISPLAY_FULL) return 0;
    state=wireless_word(h,WIRELESS_STATE)[0];
    /* A search shows its page. */
    if(state==GRKIT_WIRELESS_SEARCHING || (state==GRKIT_WIRELESS_FAILED && wireless_word(h,WIRELESS_SEEN)[0])) return 0;
    return state;
}
/* A half-press ends the mark of a send that failed. The page keeps the
   reason. */
static GRKIT_ICON_COMPACT void wireless_failure_ends(volatile u32 *h) {
    if(wireless_word(h,WIRELESS_STATE)[0]==GRKIT_WIRELESS_FAILED && SHUTTER_HALF_PRESSED()) wireless_word(h,WIRELESS_SEEN)[0]=1;
}
/* At each bind: whether the icon changes. */
static GRKIT_ICON_COMPACT u32 wireless_badge_update(volatile u32 *h) {
    u32 state,drawn;
    if(!h[GRKIT_HOST_SERVICES/4]) return 0;
    wireless_failure_ends(h);
    state=wireless_badge_shown(h);
    drawn=state==GRKIT_WIRELESS_CONNECTING && (FRAMING_SECOND()&1U) ? state|WIRELESS_DRAWN_BLANK : state;
    if(wireless_word(h,WIRELESS_DRAWN)[0]==drawn) return 0;
    wireless_word(h,WIRELESS_DRAWN)[0]=drawn;
    return 1;
}
static GRKIT_ICON_COMPACT void wireless_clear(const Surface *s,u32 left,u32 top,u32 size) {
    u32 x,y;
    for(y=top;y<top+size;++y) {
        volatile u32 *row=OVERLAY_PIXELS(s->data+y*s->stride*4);
        for(x=left;x<left+size;++x) row[x]=0;
    }
}
static GRKIT_ICON_COMPACT void wireless_badge_paint(volatile u32 *h,const Surface *s) {
    /* 16 rows of 16 pixels, the left pixel in the high bit: sending, done,
       failed. */
    static const u16 marks[3][WIRELESS_MARK_SIZE]={
        {0x0180,0x03c0,0x07e0,0x0ff0,0x1ff8,0x3ffc,0x7ffe,0x03c0,0x03c0,0x03c0,0x03c0,0x03c0,0x03c0,0x03c0,0x03c0,0x0000},
        {0x0000,0x0000,0x0006,0x000f,0x001f,0x003e,0x007c,0x60f8,0xf1f0,0xfbe0,0x7fc0,0x3f80,0x1f00,0x0e00,0x0400,0x0000},
        {0x03c0,0x03c0,0x03c0,0x03c0,0x03c0,0x03c0,0x03c0,0x03c0,0x0180,0x0180,0x0000,0x0180,0x03c0,0x03c0,0x0180,0x0000},
    };
    u32 state=wireless_badge_shown(h),left=WIRELESS_ICON_LEFT+WIRELESS_BADGE_LEFT,top=WIRELESS_ICON_TOP+WIRELESS_BADGE_TOP,x,y;
    if(state==GRKIT_WIRELESS_CONNECTING) {
        if(wireless_word(h,WIRELESS_DRAWN)[0]&WIRELESS_DRAWN_BLANK) wireless_clear(s,WIRELESS_ICON_LEFT,WIRELESS_ICON_TOP,WIRELESS_ICON_SIZE);
        return;
    }
    if(state<GRKIT_WIRELESS_SENDING || state>GRKIT_WIRELESS_FAILED) return;
    wireless_clear(s,left,top,WIRELESS_BADGE_SIZE);
    for(y=0;y<WIRELESS_MARK_SIZE;++y) {
        volatile u32 *row=OVERLAY_PIXELS(s->data+(top+2U+y)*s->stride*4)+left+2U;
        for(x=0;x<WIRELESS_MARK_SIZE;++x) if(marks[state-GRKIT_WIRELESS_SENDING][y]>>(15U-x)&1U) row[x]=0xffffffffU;
    }
}
#endif
