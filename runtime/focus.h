#ifndef GRKIT_FOCUS_H
#define GRKIT_FOCUS_H
/* The focus settings of the core (runtime/manage.h), with the AF hooks of
   runtime/focus.S. GRKit never starts an AF, never posts an event, and keeps
   the native Snap distances in the camera settings. Only Snap Dial
   (runtime/snap_dial.h) makes the camera apply its Snap distance, at a turn
   of the dial and where its distance starts or stops to count. Each setting applies
   at once, and only while GRKit is on.

   The AF state hook (menu_focus_state) sees the start (state 1) and the end
   (state 2) of each AF. An end with the lock byte of the firmware set is a
   lock: GRKIT_HOST_FOCUS_LOCK keeps its number, its time, and the lens
   distance then. GRKIT_HOST_FOCUS_LOG keeps the time of each AF in a ring,
   for the diagnostics.

   Low-Light AF and AF-C Fast change the AF data only while the shutter
   button is up and no AF runs, such as one of touch AF (focus_sync), so
   that one AF has one set of data. While GRKit is Off, the AF state hook
   keeps no lock. Low-Light
   AF gives the AF table hooks the tuned copies of the tables in the header
   (GRKIT_HOST_FOCUS_DELTAS), and the margin and drive level hooks read
   GRKIT_HOST_FOCUS_LOW. AF-C Fast sets GRKIT_HOST_FOCUS_AFC.

   AF to Snap: at the junction of ApplySnapDistance (menu_focus_snap), which
   the camera reaches in Snap and Infinity only, the first Snap after a lock
   takes the distance of the lock, at most the hyperfocal distance at f/2.8,
   instead of the distance of the Snap setting. The lock must be the last
   AF, and with the shutter button down no AF must run and the focus
   setting must be Snap (FOCUS_SETTING_SNAP): Full Press Snap applies its
   distance with the button down, before or while the AF of its press
   runs, and keeps the distance of its setting. In Snap the camera holds a
   lock, such as one of touch AF, until the shutter button goes up or a
   menu opens, and applies the Snap distance then, with the button still
   down in the first case and no AF. The focus mode getter does not tell
   the two apart, as Full Press Snap makes Snap the mode for its time: the
   stored focus setting does, as Full Press Snap is of the AF settings.
   The distance is the one that the lock kept, not the one of the lens
   then: the camera can move the lens before the apply.
   A change of a focus setting uses up the lock, so that AF to Snap takes no
   lock from before it was On. A
   lock closer than FOCUS_SNAP_LEAST_MM, which is one of macro, leaves the
   Snap setting: the lens does not go there without macro.
   GRKIT_HOST_FOCUS_SNAP keeps the Snap setting in cm, the number of the
   lock, and that distance, so that a later apply of the same setting, such
   as after a shot, keeps it. Another Snap setting, Infinity, a new lock,
   and GRKit Off end it. The texts of that Snap setting show the distance
   (runtime/distance.h). Snap Distances Near gives the Snap settings the
   distances of focus_close.

   The live view shows the lens distance after a lock while the shutter
   button stays half-pressed, in an AF mode and with the native information
   only (runtime/viewfinder.h): in MF, Snap, and Infinity the camera shows
   its own distance there. It has no setting: DISP hides it with the other
   information. */
#include "focus_text.h"

#define FOCUS_RUNNING 1U
#define FOCUS_DONE 2U
/* The offsets of the tuned tables in GRKIT_HOST_FOCUS_TABLE. */
#define FOCUS_COPY_BASE 0U
#define FOCUS_COPY_FALLS 128U
#define FOCUS_COPY_FLOOR 144U
_Static_assert(FOCUS_BASE_BYTES<=FOCUS_COPY_FALLS && FOCUS_COPY_FALLS+FOCUS_FALLS_BYTES<=FOCUS_COPY_FLOOR &&
               FOCUS_COPY_FLOOR+FOCUS_FLOOR_BYTES<=GRKIT_FOCUS_TABLE_BYTES && FOCUS_BASE_TUNED*4U<=FOCUS_BASE_BYTES &&
               FOCUS_FALLS_TUNED*4U<=FOCUS_FALLS_BYTES && FOCUS_FLOOR_TUNED*4U<=FOCUS_FLOOR_BYTES,
               "The tuned tables fit their copies");
/* 0.014 as a float: the tuned rise floor. */
#define FOCUS_FLOOR_VALUE 0x3c656042U
/* The Snap distance texts: 0.3, 0.4, 1, 1.5, 2, 2.5, 3.5, and 5 m. 0.4 m is
   the text of the 0.3 m setting in some states. */
#define FOCUS_SNAP_SLOTS 8U
_Static_assert(GRKIT_HOST_FOCUS_TEXT_WORDS*4U==FOCUS_SNAP_SLOTS*FOCUS_TEXT_UNITS*2U,"A text for each Snap distance");

/* runtime/focus.S */
extern void focus_scale(u32 at,u32 count);

/* The Snap distances of Snap Distances Near in mm, for each Snap distance
   text, for the 28 mm and the 40 mm lens. 0.5 and 0.7 m fill the gap of the
   native distances below 1 m. With Infinity, the depth of field of the
   distances joins from about 0.45 m on with the 28 mm lens at f/2.8, and
   from about 0.9 m on with the 40 mm lens at f/5.6 (circle of confusion
   0.02 mm). */
static const u16 focus_close[2][FOCUS_SNAP_SLOTS]={
    {300,300,500,700,1000,1400,2000,3000},
    {300,300,500,700,1000,1400,2000,4000},
};
static u32 focus_close_mm(u32 i) { return focus_close[CROP_LENS_40MM() ? 1 : 0][i]; }
/* The Snap distance text of a Snap setting in cm, the same for 30 and 40,
   or FOCUS_SNAP_SLOTS. */
static const u16 focus_slots[FOCUS_SNAP_SLOTS]={30,40,100,150,200,250,350,500};
static u32 focus_slot(u32 cm) {
    u32 i;
    for(i=0;i<FOCUS_SNAP_SLOTS;++i) if(focus_slots[i]==cm) return i==1U ? 0U : i;
    return FOCUS_SNAP_SLOTS;
}
static u32 focus_ms(void) { return WORD(FOCUS_TICKS,0); }
static volatile u32 *focus_field(volatile u32 *h,u32 at) { return h+at/4; }

/* A view of the Snap distance texts lays out its text again after a change
   of the texts (runtime/distance.h: menu_string_text). */
static void focus_texts_changed(volatile u32 *h) {
    volatile u32 *views;
    u32 i;
    if(!h[GRKIT_HOST_SERVICES/4]) return;
    views=services_word(h,SERVICES_DISTANCE+DISTANCE_VIEWS);
    for(i=0;i<DISTANCE_VIEW_SLOTS;++i) views[i]=0;
}
/* End the distance that AF to Snap gave a Snap setting. */
static void focus_snap_end(volatile u32 *h) {
    volatile u32 *snap=focus_field(h,GRKIT_HOST_FOCUS_SNAP);
    if(!snap[0]) return;
    snap[0]=0;
    focus_texts_changed(h);
}
/* Whether an AF runs: it started less than FOCUS_AF_MOST_MS ago and has not
   ended. The age covers an AF that the hook did not see end. */
#define FOCUS_AF_MOST_MS 4000U
static u32 focus_af_running(volatile u32 *h) {
    u32 start=focus_field(h,GRKIT_HOST_FOCUS_START)[0];
    return start && focus_ms()-start<FOCUS_AF_MOST_MS;
}
static void focus_copy(u32 to,u32 from,u32 bytes) {
    u32 i;
    for(i=0;i<bytes;i+=4U) *(volatile u32 *)(to+i)=WORD(from,i);
}
/* Make the tuned copies of the AF tables and give them to the hooks. */
static void focus_tune(volatile u32 *h) {
    u32 copy=(u32)h+GRKIT_HOST_FOCUS_TABLE,i;
    volatile u32 *delta=focus_field(h,GRKIT_HOST_FOCUS_DELTAS);
    focus_copy(copy+FOCUS_COPY_BASE,FOCUS_BASE_TABLE,FOCUS_BASE_BYTES);
    focus_scale(copy+FOCUS_COPY_BASE,FOCUS_BASE_TUNED);
    focus_copy(copy+FOCUS_COPY_FALLS,FOCUS_FALLS_TABLE,FOCUS_FALLS_BYTES);
    for(i=0;i<FOCUS_FALLS_TUNED;++i) ((volatile u32 *)(copy+FOCUS_COPY_FALLS))[i]=2U;
    focus_copy(copy+FOCUS_COPY_FLOOR,FOCUS_FLOOR_TABLE,FOCUS_FLOOR_BYTES);
    for(i=0;i<FOCUS_FLOOR_TUNED;++i) ((volatile u32 *)(copy+FOCUS_COPY_FLOOR))[i]=FOCUS_FLOOR_VALUE;
    delta[0]=copy+FOCUS_COPY_BASE-FOCUS_BASE_TABLE;
    delta[1]=copy+FOCUS_COPY_FALLS-FOCUS_FALLS_TABLE;
    delta[2]=copy+FOCUS_COPY_FLOOR-FOCUS_FLOOR_TABLE;
}
/* Apply the focus settings: the focus distance at once, the AF data only while
   the shutter button is up and no AF runs. GRKit Off ends the distance of
   AF to Snap, and a change of GRKit Off lays out the Snap distance texts
   again. The App task calls this after a change of a setting, at the first
   shooting screen, and at each timer dispatch, which also follows the
   switch and the mode dial. */
static void focus_sync(volatile u32 *h) {
    volatile u32 *shown=focus_field(h,GRKIT_HOST_FOCUS_SHOWN),*low=focus_field(h,GRKIT_HOST_FOCUS_LOW);
    volatile u32 *afc=focus_field(h,GRKIT_HOST_FOCUS_AFC),*delta=focus_field(h,GRKIT_HOST_FOCUS_DELTAS);
    u32 off,on,i;
    if(!h[GRKIT_HOST_MANAGE/4]) return;
    snap_dial_sync(h);
    off=manage_grkit_off(h) ? FOCUS_SHOWN_OFF : 0;
    if((shown[0]&FOCUS_SHOWN_OFF)!=off) {
        shown[0]=(shown[0]&~FOCUS_SHOWN_OFF)|off;
        if(off) focus_field(h,GRKIT_HOST_FOCUS_SNAP)[0]=0;
        focus_texts_changed(h);
    }
    /* Without the AF hooks no lock comes, and INSTALL lists no focus
       setting (runtime/install_modules.h). */
    on=!off && low_af_handle(h) && FOCUS_MODE_AF() ? FOCUS_SHOWN_ON : 0;
    if((shown[0]&FOCUS_SHOWN_ON)!=on) shown[0]=(shown[0]&~FOCUS_SHOWN_ON)|on;
    if(SHUTTER_HALF_PRESSED() || focus_af_running(h)) return;
    on=!off && low_af_on(h);
    if(on!=low[0]) {
        if(on) { focus_tune(h); low[0]=1; }
        else { low[0]=0; for(i=0;i<GRKIT_FOCUS_TABLES;++i) delta[i]=0; }
    }
    on=!off && afc_fast_on(h);
    if(on!=afc[0]) afc[0]=on;
}
/* A change of a focus setting (runtime/manage.h). */
static void focus_changed(volatile u32 *h) {
    focus_field(h,GRKIT_HOST_FOCUS_SNAP)[1]=focus_field(h,GRKIT_HOST_FOCUS_LOCK)[0];
    if(!af_snap_on(h)) focus_field(h,GRKIT_HOST_FOCUS_SNAP)[0]=0;
    snap_dial_end(h);
    focus_sync(h);
    focus_texts_changed(h);
}
/* The AF state hook (runtime/focus.S: focus_state): the new state. */
A32_ENTRY void menu_focus_state(u32 state) {
    volatile u32 *h=menu_header();
    volatile u32 *log=focus_field(h,GRKIT_HOST_FOCUS_LOG),*lock=focus_field(h,GRKIT_HOST_FOCUS_LOCK);
    volatile u32 *start=focus_field(h,GRKIT_HOST_FOCUS_START);
    volatile u8 *at;
    u32 now=focus_ms(),began=start[0],n,hit,time;
    int mm;
    if(h[GRKIT_HOST_MANAGE/4] && manage_grkit_off(h)) { start[0]=0; return; }
    if(state==FOCUS_RUNNING) { start[0]=now ? now : 1U; return; }
    if(!began) return;
    start[0]=0;
    hit=state==FOCUS_DONE && BYTE(FOCUS_HIT,0)!=0;
    mm=focus_lens_mm();
    n=log[0]+1U;
    at=(volatile u8 *)(log+1)+((n-1U)&(GRKIT_FOCUS_LOG_ENTRIES-1U))*GRKIT_FOCUS_LOG_ENTRY;
    time=now-began;
    *(volatile u32 *)at=began;
    *(volatile u16 *)(at+4)=(u16)(time>0xffffU ? 0xffffU : time);
    at[6]=(u8)hit;
    at[7]=(u8)(h[GRKIT_HOST_FOCUS_LOW/4]|h[GRKIT_HOST_FOCUS_AFC/4]<<1);
    *(volatile u32 *)(at+8)=(u32)mm;
    *(volatile u32 *)(at+12)=n;
    if(hit) { lock[0]=n; lock[1]=now; lock[2]=(u32)mm; }
    log[0]=n;
}
_Static_assert(GRKIT_FOCUS_LOG_ENTRY==16U && (GRKIT_FOCUS_LOG_ENTRIES&(GRKIT_FOCUS_LOG_ENTRIES-1U))==0U,
               "The log entry of menu_focus_state");
/* The junction of ApplySnapDistance (runtime/focus.S: focus_snap): the Snap
   setting in cm and its distance in mm (-1 for Infinity). The distance that
   the lens takes. */
A32_ENTRY int menu_focus_snap(u32 cm,int mm) {
    volatile u32 *h=menu_header();
    volatile u32 *snap=focus_field(h,GRKIT_HOST_FOCUS_SNAP),*lock=focus_field(h,GRKIT_HOST_FOCUS_LOCK);
    u32 slot=focus_slot(cm),fresh,done;
    int lens,most;
    snap_dial_applied(h);
    if(!h[GRKIT_HOST_MANAGE/4] || manage_grkit_off(h)) return mm;
    fresh=af_snap_on(h) && lock[0] && lock[0]!=snap[1] && lock[0]==focus_field(h,GRKIT_HOST_FOCUS_LOG)[0];
    /* Whether no AF of a half-press runs, which would give another lock. */
    done=!SHUTTER_HALF_PRESSED() || (!focus_field(h,GRKIT_HOST_FOCUS_START)[0] && FOCUS_SETTING_SNAP());
    if(mm<0 || slot>=FOCUS_SNAP_SLOTS) {
        /* Infinity uses up the lock too. A distance of the dial takes it. */
        if(fresh && (done || !snap_dial_distance(h,cm))) {
            snap[1]=lock[0];
            snap_dial_lock(h,cm,(int)lock[2]);
        }
        focus_snap_end(h);
        return snap_dial_take(h,cm,mm);
    }
    if(fresh && done) {
        lens=(int)lock[2];
        snap[1]=lock[0];
        focus_snap_end(h);
        if(lens>=FOCUS_SNAP_LEAST_MM()) {
            snap_dial_end(h);
            most=FOCUS_HYPERFOCAL_MM();
            snap[2]=(u32)(lens>most ? most : lens);
            snap[0]=cm;
            focus_texts_changed(h);
            return (int)snap[2];
        }
    }
    lens=snap_dial_take(h,cm,0);
    if(lens) return lens;
    if(snap[0]) {
        if(focus_slot(snap[0])==slot) return (int)snap[2];
        focus_snap_end(h);
    }
    return snap_set_on(h) ? (int)focus_close_mm(slot) : mm;
}
/* The distance in mm that Snap distance text `i` shows, -1 for Infinity, or 0
   for its own text. */
static int focus_label_mm(volatile u32 *h,u32 i) {
    volatile u32 *snap=focus_field(h,GRKIT_HOST_FOCUS_SNAP);
    u32 slot=i==1U ? 0U : i;
    int dial;
    if(i>=FOCUS_SNAP_SLOTS || !h[GRKIT_HOST_MANAGE/4] || manage_grkit_off(h)) return 0;
    dial=snap_dial_distance(h,focus_slots[slot]);
    if(dial) return dial;
    if(snap[0] && focus_slot(snap[0])==slot) return (int)snap[2];
    return snap_set_on(h) ? (int)focus_close_mm(i) : 0;
}

#endif
