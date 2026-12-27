#ifndef GRKIT_SNAP_DIAL_H
#define GRKIT_SNAP_DIAL_H
/* Snap Dial: Up and the rear dial set the Snap distance, as they set the
   distance of manual focus. It works for still pictures in P, Av, Tv, and
   manual exposure, in Snap and in an AF mode with Full Press Snap, where the
   camera has its own gesture with Up too (snap_dial_ready). In the Snap
   distance priority program, the rear dial of the camera sets the distance.

   The release of Up opens the adjustment in place of a change of Macro Mode:
   the camera gets the command that ends its own Snap adjustment instead
   (KEY_COMMAND_SNAP_END). It opens and closes nothing without the press of Up
   in the same state: a press that leaves the ISO setting is used up. A turn
   of the front dial while Up is held is that native adjustment, and opens
   nothing. In manual exposure with ISO Auto, the rear dial compensates the exposure: the open adjustment borrows it, and drops that
   command. Another command of the dial stays and moves no distance. Each step
   of the rear dial then takes the next distance of snap_dial_list, and the
   camera applies the Snap distance again (KEY_FOCUS_APPLY), as it does after
   its own adjustment: menu_focus_snap gives the lens the distance
   (snap_dial_take). In an AF mode, the lens goes there at the full press. The
   next release of Up, a half-press, another screen, or
   a state where the dial has another use closes the adjustment and keeps the
   distance (snap_dial_opened). The ISO setting is such a state: the ISO button
   opens it over the shooting screen, with no change of the controller, so a
   hook of its command closes the adjustment too (menu_snap_dial_iso). The
   drive mode, the white balance, the lists of Fn, ADJ, and MENU are other
   screens (snap_dial_close).

   GRKIT_HOST_SNAP_DIAL keeps the distance with the Snap setting that it
   stands for: the native setting does not change. Snap and Full Press Snap
   have it in the programs above. In the other programs, in movies, and in the
   Snap distance priority program, Snap has the distance of the camera until
   one of them comes back. Another Snap setting, a new lock of AF to Snap, a
   change of a focus setting, and GRKit Off end it. The texts of the Snap
   setting show it (runtime/distance.h).

   Snap Dial, a row of Focus Settings, turns it on (CORE.SNAPDIAL,
   runtime/manage.h), Off by default. The hooks of runtime/snap_dial.S run in
   the App task. */
#ifdef FW_SHOT_PROGRAM
/* The words of GRKIT_HOST_SNAP_DIAL: whether the adjustment is open, the
   distance in mm (SNAP_DIAL_INFINITY, or 0 without one), the Snap setting in
   cm that it stands for, whether Snap had it at the last snap_dial_sync,
   whether the lens waits for an apply, whether Up was pressed while Snap Dial
   takes the keys, then the descriptor and the text for the Snap setting
   Infinity. */
#define SNAP_DIAL_OPEN 0U
#define SNAP_DIAL_MM 1U
#define SNAP_DIAL_CM 2U
#define SNAP_DIAL_USED 3U
#define SNAP_DIAL_APPLY 4U
#define SNAP_DIAL_PRESSED 5U
#define SNAP_DIAL_DESCRIPTOR 6U
#define SNAP_DIAL_TEXT 8U
#define SNAP_DIAL_INFINITY 0xffffffffU
_Static_assert(GRKIT_HOST_SNAP_DIAL_WORDS==SNAP_DIAL_TEXT+FOCUS_TEXT_UNITS/2U,"The words of Snap Dial");
/* The distances of the dial in mm. After the last one comes Infinity. */
static const u16 snap_dial_list[]={300,400,500,600,700,850,1000,1200,1400,1700,2000,2500,3000,4000,5000};
#define SNAP_DIAL_LISTED (sizeof(snap_dial_list)/sizeof(snap_dial_list[0]))

static volatile u32 *snap_dial_words(volatile u32 *h) { return h+GRKIT_HOST_SNAP_DIAL/4; }
/* Whether Snap Dial is on, with GRKit on. */
static u32 snap_dial_runs(volatile u32 *h) { return snap_dial_on(h) && !manage_grkit_off(h); }
/* Whether the exposure program is P, Tv, Av, or manual exposure, with a fixed
   ISO or with ISO Auto. */
static u32 snap_dial_program(void) {
    u32 program=KEY_PROGRAM();
    return program<=EXPOSURE_MODE_AV || program==EXPOSURE_MODE_M || program==EXPOSURE_MODE_M_AUTO_ISO;
}
/* Whether the camera is in the modes of Snap Dial. */
static u32 snap_dial_modes(void) {
    return snap_dial_program() && !KEY_MOVIE() && !KEY_SNAP_PRIORITY() &&
           (KEY_FOCUS_MODE()==NATIVE_FOCUS_SNAP || KEY_FULL_PRESS_SNAP());
}
/* Whether Snap Dial takes the keys now. */
static u32 snap_dial_ready(void) { return snap_dial_modes() && !KEY_ISO_SETTING() && !SHUTTER_HALF_PRESSED(); }
/* Close the adjustment, and use up a press of Up that still waits for its
   release: the release would open it again. */
static void snap_dial_close(volatile u32 *h) {
    volatile u32 *at=snap_dial_words(h);
    at[SNAP_DIAL_OPEN]=0;
    at[SNAP_DIAL_PRESSED]=0;
}
/* Whether the adjustment is open: a state where the keys have another use
   closes it. The live view asks at each update, so it sees a state that ends
   before the next snap_dial_sync. */
static u32 snap_dial_opened(volatile u32 *h) {
    volatile u32 *at=snap_dial_words(h);
    if((at[SNAP_DIAL_OPEN] || at[SNAP_DIAL_PRESSED]) && (!snap_dial_runs(h) || !snap_dial_ready())) snap_dial_close(h);
    return at[SNAP_DIAL_OPEN];
}
/* Whether two Snap settings in cm are the same: 30 and 40 are. */
static u32 snap_dial_same(u32 a,u32 b) { return a==b || (focus_slot(a)<FOCUS_SNAP_SLOTS && focus_slot(a)==focus_slot(b)); }
/* Whether Snap has the distance of the dial now. */
static u32 snap_dial_used(volatile u32 *h) {
    return snap_dial_words(h)[SNAP_DIAL_MM] && (FOCUS_SETTING_SNAP() || FOCUS_SETTING_FULL_PRESS_SNAP()) &&
           !KEY_MOVIE() && !KEY_SNAP_PRIORITY() && snap_dial_program();
}
/* The camera applies the Snap distance (runtime/focus.h: menu_focus_snap). */
static void snap_dial_applied(volatile u32 *h) { snap_dial_words(h)[SNAP_DIAL_APPLY]=0; }
static void snap_dial_end(volatile u32 *h) {
    volatile u32 *at=snap_dial_words(h);
    if(!at[SNAP_DIAL_MM]) return;
    at[SNAP_DIAL_MM]=0;
    focus_texts_changed(h);
}
/* The distance of the lens for the Snap setting `cm`: the distance of the
   dial, or `mm` without one. */
static int snap_dial_take(volatile u32 *h,u32 cm,int mm) {
    volatile u32 *at=snap_dial_words(h);
    if(!snap_dial_used(h)) return mm;
    if(snap_dial_same(cm,at[SNAP_DIAL_CM])) return (int)at[SNAP_DIAL_MM];
    snap_dial_end(h);
    return mm;
}
/* A new lock of AF to Snap at `lens` mm with the Snap setting Infinity, which
   takes no lock: a distance of the dial takes it. */
static void snap_dial_lock(volatile u32 *h,u32 cm,int lens) {
    volatile u32 *at=snap_dial_words(h);
    int most=FOCUS_HYPERFOCAL_MM();
    if(!snap_dial_used(h) || !snap_dial_same(cm,at[SNAP_DIAL_CM]) || lens<FOCUS_SNAP_LEAST_MM()) return;
    at[SNAP_DIAL_MM]=(u32)(lens>most ? most : lens);
    focus_texts_changed(h);
}
/* The distance that the text of the Snap setting `cm` shows: -1 for Infinity,
   or 0 for no distance of the dial. */
static int snap_dial_distance(volatile u32 *h,u32 cm) {
    return snap_dial_used(h) && snap_dial_same(cm,snap_dial_words(h)[SNAP_DIAL_CM]) ? (int)snap_dial_words(h)[SNAP_DIAL_MM] : 0;
}
/* The descriptor of the distance for the text of the Snap setting Infinity,
   or 0 for the native text. The menus show that text for more than Snap, so
   only the shooting screen takes it. */
static u32 snap_dial_infinity_text(volatile u32 *h) {
    volatile u32 *at=snap_dial_words(h);
    u16 *text=(u16 *)(at+SNAP_DIAL_TEXT);
    if(!snap_dial_runs(h) || services_word(h,SERVICES_MENU+MENU_ROWS_CURRENT)[0]!=SHOOTING_CONTROLLER ||
       !focus_distance_text(text,snap_dial_distance(h,SNAP_DIAL_INFINITY),unit_feet(h))) return 0;
    descriptor(at+SNAP_DIAL_DESCRIPTOR,text);
    return (u32)(at+SNAP_DIAL_DESCRIPTOR);
}
/* A step of the dial to the next distance, farther or closer than the one of
   the lens. */
static void snap_dial_step(volatile u32 *h,u32 farther) {
    volatile u32 *at=snap_dial_words(h),*snap=focus_field(h,GRKIT_HOST_FOCUS_SNAP);
    u32 cm=KEY_SNAP_CM(),slot=focus_slot(cm),now=(u32)snap_dial_distance(h,cm),i,next;
    if(!now) {
        if(slot>=FOCUS_SNAP_SLOTS) now=SNAP_DIAL_INFINITY;
        else if(snap[0] && focus_slot(snap[0])==slot) now=snap[2];
        else now=snap_set_on(h) ? focus_close_mm(slot) : cm*10U;
    }
    if(farther) {
        for(i=0;i<SNAP_DIAL_LISTED && snap_dial_list[i]<=now;++i) {}
        next=i<SNAP_DIAL_LISTED ? snap_dial_list[i] : SNAP_DIAL_INFINITY;
    } else {
        for(i=SNAP_DIAL_LISTED;i && snap_dial_list[i-1U]>=now;--i) {}
        if(!i) return;
        next=snap_dial_list[i-1U];
    }
    if(next==now) return;
    /* The dial is the last word: it uses up a lock of AF to Snap. */
    snap[1]=focus_field(h,GRKIT_HOST_FOCUS_LOCK)[0];
    snap[0]=0;
    at[SNAP_DIAL_CM]=cm;
    /* Back at the Snap setting Infinity, the camera has its own distance. */
    at[SNAP_DIAL_MM]=slot>=FOCUS_SNAP_SLOTS && next==SNAP_DIAL_INFINITY ? 0 : next;
    at[SNAP_DIAL_USED]=snap_dial_used(h);
    at[SNAP_DIAL_APPLY]=1;
    focus_texts_changed(h);
    /* In an AF mode, the full press applies the distance: an apply before it
       would only move the lens to its rest position. */
    if(KEY_FOCUS_MODE()==NATIVE_FOCUS_SNAP) KEY_FOCUS_APPLY();
    else at[SNAP_DIAL_APPLY]=0;
}
/* Close the adjustment in a state where the keys have another use. When Snap
   gets or loses the distance of the dial, such as in another program or with
   Snap Dial Off, lay out the texts again and move the lens: on the shooting
   screen, with the shutter button up, until the camera applies the distance,
   as it does nothing while it takes a picture. The App task calls this at each
   timer dispatch (focus_sync). */
static void snap_dial_sync(volatile u32 *h) {
    volatile u32 *at=snap_dial_words(h);
    u32 used;
    snap_dial_opened(h);
    if(!snap_dial_runs(h)) snap_dial_end(h);
    used=snap_dial_used(h);
    if(at[SNAP_DIAL_USED]!=used) {
        at[SNAP_DIAL_USED]=used;
        at[SNAP_DIAL_APPLY]=1;
        focus_texts_changed(h);
    }
    if(!at[SNAP_DIAL_APPLY] || SHUTTER_HALF_PRESSED() || !h[GRKIT_HOST_SERVICES/4] ||
       services_word(h,SERVICES_MENU+MENU_ROWS_CURRENT)[0]!=SHOOTING_CONTROLLER) return;
    if(KEY_FOCUS_MODE()==NATIVE_FOCUS_SNAP && !KEY_MOVIE()) KEY_FOCUS_APPLY();
    else at[SNAP_DIAL_APPLY]=0;
}
/* The keys of runtime/snap_dial.S. */
#define SNAP_DIAL_KEY_UP 0U
#define SNAP_DIAL_KEY_PLUS 1U
#define SNAP_DIAL_KEY_PRESS 3U
/* An event of a key, before the camera runs its commands: its command list.
   SNAP_DIAL_KEY_UP is the release of Up, SNAP_DIAL_KEY_PRESS its press. */
A32_ENTRY void menu_snap_dial_key(u32 key,u32 list) {
    volatile u32 *h=menu_header(),*at=snap_dial_words(h);
    u32 opened=snap_dial_opened(h),ready=snap_dial_runs(h) && snap_dial_ready(),pressed=at[SNAP_DIAL_PRESSED],command;
    if(key==SNAP_DIAL_KEY_PRESS) { at[SNAP_DIAL_PRESSED]=ready; return; }
    if(key==SNAP_DIAL_KEY_UP) at[SNAP_DIAL_PRESSED]=0;
    if(!ready) return;
    command=KEY_COMMAND(list);
    if(key!=SNAP_DIAL_KEY_UP) {
        if(!opened) return;
        if(command==KEY_COMMAND_EXPOSURE_PLUS || command==KEY_COMMAND_EXPOSURE_MINUS) KEY_COMMAND_DROP(list);
        else if(command && command!=KEY_COMMAND_NONE) return;
        snap_dial_step(h,key==SNAP_DIAL_KEY_PLUS);
    } else if(command==KEY_COMMAND_MACRO) {
        KEY_COMMAND_REPLACE(list,KEY_COMMAND_SNAP_END);
        at[SNAP_DIAL_OPEN]=opened^pressed;
    }
}
/* The state of the native Snap adjustment for its mark and its distance text
   in the live view, which show during the adjustment of the dial too. The
   camera shows them while Up is held. A press of Up that opens nothing, such
   as one that leaves the ISO setting, would make them blink: they show then
   only once the front dial turns. */
A32_ENTRY u32 menu_snap_dial_shown(u32 state) {
    volatile u32 *h=menu_header();
    u32 opened=snap_dial_opened(h);
    if(state==KEY_SNAP_ADJUST_HELD && !snap_dial_words(h)[SNAP_DIAL_PRESSED] && snap_dial_runs(h) && snap_dial_modes()) state=0;
    return state ? state : opened;
}
/* The command of the ISO button, which opens and closes the ISO setting: the
   state of that setting before it. The adjustment closes with no need of the
   live view, which can be off. */
A32_ENTRY u32 menu_snap_dial_iso(u32 state) {
    snap_dial_close(menu_header());
    return state;
}
/* Before the live view asks for the icon of the dial beside the aperture or
   the shutter speed. The camera hides the one of the front dial while Up is
   held, as the front dial then changes the Snap distance, so each press of Up
   would make it blink. The camera gives the icon as with Up released, for the
   dial of that value in each program, until the front dial turns with Up
   held. Returns whether menu_snap_dial_hold has to set the state again, right
   after the getter: both run in the App task, which alone uses the state. */
A32_ENTRY u32 menu_snap_dial_free(void) {
    if(!snap_dial_runs(menu_header()) || KEY_SNAP_ADJUST()!=KEY_SNAP_ADJUST_HELD || !snap_dial_ready()) return 0;
    KEY_SNAP_ADJUST_SET(0);
    return 1;
}
A32_ENTRY void menu_snap_dial_hold(u32 freed) { if(freed) KEY_SNAP_ADJUST_SET(KEY_SNAP_ADJUST_HELD); }
/* The icon of the rear dial beside the exposure compensation, which hides
   while the adjustment borrows the dial. */
A32_ENTRY u32 menu_snap_dial_exposure(u32 icon) {
    volatile u32 *h=menu_header();
    return icon==KEY_REAR_DIAL_ICON && snap_dial_opened(h) ? 0 : icon;
}
#endif
#endif
