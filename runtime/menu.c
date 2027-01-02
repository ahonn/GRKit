/* The target header, then the shared layout. */
#include "firmware.h"
#include "abi.h"
/* Private ADJ menu. All state belongs to the module host. */
typedef unsigned int u32;
typedef unsigned short u16;
typedef unsigned char u8;
extern volatile u32 *menu_header(void);
extern u32 menu_event_original(u32, const u16 *);
extern void menu_exit_original(u32);
extern void menu_changed_original(u32);
extern void menu_apply_original(u32);
extern void menu_refresh_original(u32);
extern u32 menu_destroy_original(u32);
/* A call of a firmware function. A host test defines them to call its own
   function for a method that it put in a vtable. */
#ifndef CALL0
#define CALL0(a) ((u32 (*)(void))(a))
#define CALL1(a) ((u32 (*)(u32))(a))
#define CALL2(a) ((u32 (*)(u32,u32))(a))
#define CALL4(a) ((u32 (*)(u32,u32,u32,u32))(a))
#define CALL5(a) ((u32 (*)(u32,u32,u32,u32,u32))(a))
#define CALL3(a) ((u32 (*)(u32,u32,u32))(a))
#endif
/* A firmware call on a view or a controller of a MENU page: a settings page,
   an options page, the GRKit tab, or About GRKit. A host test defines
   them to record the calls. */
#ifndef MENU_VIEW1
#define MENU_VIEW1(fn,a) CALL1(fn)(a)
#define MENU_VIEW2(fn,a,b) CALL2(fn)(a,b)
#define MENU_VIEW3(fn,a,b,c) CALL3(fn)(a,b,c)
#define MENU_VIEW4(fn,a,b,c,d) CALL4(fn)(a,b,c,d)
#endif
/* A word of a firmware object that a MENU page reads: a row, a controller,
   or the stock submenu entry. A host test maps the objects. */
#ifndef MENU_OBJECT_WORD
#define MENU_OBJECT_WORD(a,o) WORD(a,o)
#define MENU_OBJECT_BYTE(a,o) BYTE(a,o)
#define MENU_OBJECT_HALF(a,o) HALF(a,o)
#endif
/* Memory access. A host test maps it to its own buffers. */
#ifndef WORD
#define WORD(a,o) (*(u32 *)((a)+(o)))
#endif
#ifndef BYTE
#define BYTE(a,o) (*(u8 *)((a)+(o)))
#endif
#ifndef HALF
#define HALF(a,o) (*(volatile u16 *)((a)+(o)))
#endif
/* The shared types of the core, before the services that it declares. */
#include "core.h"
#include "profile.h"
#define PAGE 6U
/* GRKIT_HOST_RETURN: a native page (the parameter page or a settings page)
   is opening (1) or open (2). ADJ exited while GRKit was open (3), so the next
   ADJ opens GRKit. MENU or OK on GRKit passes the event that closes ADJ to the
   native list (4); the exit then sets 3. Only an exit sets 3, because leaving
   GRKit refreshes ADJ. INSTALL sets 5 when ADJ closed on GRKit before the last
   power-off (CORE.ADJ). An ADJ that opened before INSTALL keeps 5 and stays
   native, also after a half-press. The change that opens ADJ turns 5 into 3,
   so only an ADJ that opens after INSTALL opens GRKit (controller_return).
   RETURN_ROOT marks a page that opened from the root, so the page returns to
   the root instead of the page of the module. */
#define RETURN_OPENING 1U
#define RETURN_PARAMETERS 2U
#define RETURN_GRKIT 3U
#define RETURN_CLOSING 4U
#define RETURN_POWERON 5U
#define RETURN_ROOT 0x10U
#define RETURN_STATE(value) ((value)&~RETURN_ROOT)
/* The controller of ADJ, where a native page that GRKit opened returns. */
#define ADJ_CONTROLLER 0x2000000U
/* The return state after an ADJ exit. `in_grkit` is set for an exit while
   GRKit was open. */
static u32 exit_return(u32 value,u32 in_grkit) {
    if(RETURN_STATE(value)==RETURN_OPENING) return RETURN_PARAMETERS|(value&RETURN_ROOT);
    if(in_grkit || value==RETURN_CLOSING) return RETURN_GRKIT;
    /* A native exit of an ADJ that opened before INSTALL keeps CORE.ADJ. */
    return value==RETURN_POWERON ? RETURN_POWERON : 0;
}
/* The third argument of ChangeController for a return to the previous
   controller. The release of a half-press returns to ADJ with it; the ADJ
   button opens ADJ with the shooting screen as the argument. */
#define CONTROLLER_BACK 0x10000000U
/* The return state when the screen changes to the controller `id` with the
   argument `arg`. Only an ADJ that opens, not a return to an open ADJ after
   a half-press, takes RETURN_POWERON. */
static u32 controller_return(u32 value,u32 id,u32 arg) {
    return value==RETURN_POWERON && id==ADJ_CONTROLLER && arg!=CONTROLLER_BACK ? RETURN_GRKIT : value;
}
#if !defined(MENU_NATIVE_IC_TYPE) || !defined(MENU_WLAN_ON)
/* The payload of the native settings, or 0 before the settings exist:
   settings domain +0x518 -> control -> payload (runtime/targets). */
static u32 native_settings(void) {
    u32 domain=WORD(FW_SETTINGS_DOMAIN,0), control;
    if(!domain) return 0;
    control=WORD(domain,0x518);
    return control ? WORD(control,0) : 0;
}
#endif
#ifndef MENU_NATIVE_IC_TYPE
/* The native Image Control type plus 1, or 0 before the settings exist. */
static u32 native_ic_type(void) {
    u32 payload=native_settings();
    return payload ? BYTE(payload,SETTINGS_IC_TYPE)+1U : 0;
}
#define MENU_NATIVE_IC_TYPE() native_ic_type()
#endif
#ifndef MENU_WLAN_ON
/* Whether the Wi-Fi access point of the camera is on. */
static u32 wlan_on(void) {
    u32 payload=native_settings();
    return payload && BYTE(payload,SETTINGS_WLAN_ENABLED);
}
#define MENU_WLAN_ON() wlan_on()
#endif
#ifndef MENU_WLAN_SET
/* Turn the access point on or off, as the switch of the camera does. */
#define MENU_WLAN_SET(on) CALL2(FW_WLAN_SET)(CALL0(FW_SETTINGS)(),(on))
#endif
/* Whether a native ADJ exit selects the native Image Control type under the
   cursor. The native slot writes the type under its cursor at each cursor
   change, and a half-press keeps it. So an exit to the shooting screen on
   that slot, with another type than when ADJ opened, selects the type, as OK
   does. `opened` and `current` are types plus 1 (MENU_NATIVE_IC_TYPE);
   `opened` follows a type that a recipe of ADJ wrote (runtime/recipe_page.h). */
static u32 native_ic_chosen(u32 opened,u32 current,u32 ic_slot,u32 shooting) {
    return opened && current && current!=opened && ic_slot && shooting;
}
/* Menu C is Thumb-2 for size. Firmware hooks and thunks enter with A32 B/BL,
   which cannot change state, so their targets stay A32. */
#ifdef __arm__
#define A32_ENTRY __attribute__((target("arm")))
#else
#define A32_ENTRY
#endif
static void grkit_touch(u32 controller);
static void render(u32 controller);
static void render_step(u32 controller,u32 step);
static void enter(u32 controller,u32 edge);
static void enter_pin(u32 controller,u32 k);
static const u16 grkit_title[] = {'G','R','K','i','t',0};
#ifndef MENU_TEXT
/* The menu text at a camera address. Host tests map the address. */
#define MENU_TEXT(address) ((const u16 *)(address))
#endif
#ifndef MENU_LANGUAGE
/* The camera's UI language byte (runtime/targets): 0 is English, 3
   Spanish, 17 Korean, 18 Traditional Chinese, 19 Simplified Chinese, and 20
   Japanese. */
static u32 camera_language(void) {
#if defined(UI_SETTINGS_SLOT)
    u32 settings=WORD(UI_SETTINGS_SLOT,0);
    return settings ? BYTE(settings,LANGUAGE_SETTING) : 0;
#elif defined(LANGUAGE_SETTING_BYTE)
    return BYTE(LANGUAGE_SETTING_BYTE,0);
#else
#error "The build header defines LANGUAGE_SETTING_BYTE, or UI_SETTINGS_SLOT and LANGUAGE_SETTING"
#endif
}
/* The camera language as a menu language (runtime/abi.h), or English. */
static u32 camera_menu_language(void) {
    switch (camera_language()) {
    case 19: return 1;
    case 18: return 2;
    case 20: return 3;
    case 17: return 4;
    case 3: return 5;
    default: return 0;
    }
}
#define MENU_LANGUAGE() camera_menu_language()
#endif
static u32 menu_language(void) {
    u32 language=MENU_LANGUAGE();
    return language<GRKIT_TEXT_LANGUAGES ? language : 0;
}
/* Whether the menu language puts spaces between words and uses ASCII
   parentheses, as English, Korean, and Spanish do. Chinese and Japanese do
   not. */
static u32 menu_spaced(void) {
    u32 language=menu_language();
    return language==0 || language>=4;
}
/* The language table index that the text hooks of menu.S pass on for GRKit
   text. It selects the font: a Chinese, Japanese, or Korean font draws that
   text, and the Latin table index 1 draws English. Such text with index 1
   shows "?" glyphs. The firmware maps the UI language byte to this index:
   Korean and Chinese keep their bytes 17, 18, and 19, Japanese (byte 20)
   uses index 0, and Spanish (byte 3) index 4.
   The Korean font draws ASCII and the Hangul of KS X 1001 only
   (Language::undrawable). */
A32_ENTRY u32 menu_table_index(void) {
    switch (menu_language()) {
    case 1: return 19;
    case 2: return 18;
    case 3: return 0;
    case 4: return 17;
    case 5: return 4;
    default: return 1;
    }
}
/* One string of the label table in the menu language. */
static const u16 *text(volatile u32 *h,u32 id) {
    u32 base=GRKIT_TEXT(h);
    return MENU_TEXT(base+MENU_TEXT(base)[menu_language()*GRKIT_TEXT_STRINGS+id]);
}

/* A wrapped stock navigation result places the private entry across that edge. */
static u32 wrapped_edge(u32 kind,u32 old,u32 next) {
    if(kind==EV_RIGHT && next<=old) return 2;
    if(kind==EV_LEFT && next>=old) return 1;
    return 0;
}
static u32 advance_from_private(u32 kind,u32 edge) {
    return (kind==EV_RIGHT && edge==1) || (kind==EV_LEFT && edge==2);
}
/* The edge of an ADJ that reopens GRKit. After a power-on (CORE.ADJ) no edge
   is known, and the native slot can be any slot, so Left and Right find the
   neighbor slots as after a touch on the GRKit icon (3). */
static u32 reopen_edge(u32 edge) { return edge ? edge : 3; }
/* Match the native ActionModel: only the initial press starts an action. */
static u32 menu_press(u32 phase,u32 repeats) { return phase==2 && repeats==0; }
/* MENU emits a switch event followed by the same confirm used by OK. */
static u32 back_event(volatile u32 *h,u32 kind,u32 enabled) {
    if(kind==EV_SWITCH_END) h[GRKIT_HOST_BACK_PENDING/4]=0;
    if(kind==EV_SWITCH && enabled) {
        if(h[GRKIT_HOST_BACK_PENDING/4]) return 2;
        h[GRKIT_HOST_BACK_PENDING/4]=1;
        return 1;
    }
    if(kind==EV_CONFIRM && h[GRKIT_HOST_BACK_PENDING/4]) {
        h[GRKIT_HOST_BACK_PENDING/4]=0;
        return 2;
    }
    return 0;
}
/* MENU closes native ADJ with its switch event (5) followed by the OK confirm. */
static u32 after_menu_switch(volatile u32 *h) {
    return (h[GRKIT_HOST_MENU_EVENT_RING/4+((h[GRKIT_HOST_MENU_EVENTS/4]-2)&(GRKIT_HOST_MENU_EVENT_RING_WORDS-1))]&0xffff)==EV_SWITCH;
}
/* An ADJ press emits EV_ADJ_PRESS followed by the confirm that OK also sends. */
static u32 after_adj_press(volatile u32 *h) {
    return (h[GRKIT_HOST_MENU_EVENT_RING/4+((h[GRKIT_HOST_MENU_EVENTS/4]-2)&(GRKIT_HOST_MENU_EVENT_RING_WORDS-1))]&0xffff)==EV_ADJ_PRESS;
}
static u32 native_action_release(u32 action,u32 active) {
    return action==10 && active;
}
#ifndef MENU_LEVEL_ALARM
#define MENU_LEVEL_ALARM(screen,mode) CALL2(FW_LEVEL_ALARM)(screen,mode)
#endif
/* The live-view highlight warning takes its threshold from the effect when
   the camera sets the warning (runtime/level.h: framing_level_value). A
   change of the effect sets the warning again with its last screen and mode,
   while the warning is on. */
static void level_reapply(volatile u32 *h) {
    if(h[GRKIT_HOST_LEVEL_SCREEN/4] && h[GRKIT_HOST_LEVEL_MODE/4])
        MENU_LEVEL_ALARM(h[GRKIT_HOST_LEVEL_SCREEN/4],h[GRKIT_HOST_LEVEL_MODE/4]);
}
#include "tone.h"
/* A native Image Control type is selected on the native ADJ slot, of still
   pictures or of movies: the GRKit effect ends. */
static void native_ic_selected(volatile u32 *h) {
    h[GRKIT_HOST_ACTIVE/4]=0;
    GRKIT_STATE_CHANGED(h);
    level_reapply(h);
}
/* Whether `id` is the native parameter page of an Image Control, which the Fn
   adjustments open, of still pictures or of movies. */
static u32 parameters_page(u32 id) { return id==IC_PARAMETERS_CONTROLLER || id==IC_MOVIE_PARAMETERS_CONTROLLER; }
/* Before runtime/develop.h, which includes toning.h for Toning in a
   development. */
#define TONING_HALF(address) HALF(address,0)
#include "toning.h"
#define KEEP_HALF(address) HALF(address,0)
#define KEEP_BYTE(address) BYTE(address,0)
#define KEEP_WORD(address) WORD(address,0)
#include "keep_color.h"
#include "develop.h"
#ifndef MENU_FRAMING_REQUEST
/* The family header sends the native aspect request again after a Framing
   change, so the capture hook maps it to the new ratio. */
#error "The family header defines MENU_FRAMING_REQUEST"
#endif
#if !defined(MENU_NATIVE_ASPECT) || !defined(MENU_SET_NATIVE_ASPECT) || !defined(MENU_STOP_LIVE_VIEW)
/* Framing sets the native aspect for a ratio that the camera has natively. */
#error "The family header defines MENU_NATIVE_ASPECT, MENU_SET_NATIVE_ASPECT, and MENU_STOP_LIVE_VIEW"
#endif
#ifndef TOOLBAR_CREATED
/* The first full ADJ draw follows the toolbar creation. */
#define TOOLBAR_CREATED(widget,icon) ((void)0)
#endif
/* Menu services (runtime/core.h). */
/* The Image Control summary of effect n. The installer writes one for each
   record in each language (runtime/abi.h). */
static const u16 *effect_summary(volatile u32 *h,u32 n) {
    return MENU_TEXT(GRKIT_TEXT(h)+GRKIT_TEXT_SUMMARY+
        (menu_language()*GRKIT_TEXT_RECORDS+n)*GRKIT_SUMMARY_UNITS*2);
}
/* The capture aspect (CORE.ASPECT). A native aspect change stops the live
   view first where the family needs that, as the native MENU does. */
static u32 aspect_native(void) { return MENU_NATIVE_ASPECT(); }
static void aspect_set_native(u32 id) { MENU_STOP_LIVE_VIEW(); MENU_SET_NATIVE_ASPECT(id); }
static void aspect_request(void) { MENU_FRAMING_REQUEST(); }
/* A new effect sets the highlight warning again. */
static void tone_stored(volatile u32 *h) { level_reapply(h); }
/* The text descriptor of a text view: the length with its NUL, the number of
   its lines in the second byte, and the text. */
static void descriptor_most(volatile u32 *at, const u16 *name, u32 most) {
    u32 length=0, lines=1;
    for(;length<most-1 && name[length];++length) lines+=name[length]=='\n';
    at[0]=(length+1)|lines<<8; at[1]=(u32)name;
}
static void descriptor(volatile u32 *at, const u16 *name) { descriptor_most(at,name,GRKIT_SUMMARY_UNITS); }
/* The timer and UI services for modules and the pages of the core. */
#include "ui.h"
/* Whether the GRKit menu of ADJ closes for a change of the Wi-Fi service
   (runtime/control.h: control_blocked). The exit or the destroy of ADJ ends
   the close. */
static u32 menu_closing(volatile u32 *h) {
    return h[GRKIT_HOST_SERVICES/4] && services_word(h,SERVICES_MENU+MENU_ROWS_CLOSING)[0];
}
static void menu_closed(volatile u32 *h) {
    if(h[GRKIT_HOST_SERVICES/4]) services_word(h,SERVICES_MENU+MENU_ROWS_CLOSING)[0]=0;
}
#include "ui_keyboard.h"
#include "modules.h"
/* Only the viewfinder slot consults module state. Playback continues to
   resolve the icon recorded in the photo metadata. */
static u32 selected_icon(volatile u32 *h) {
    return viewfinder_slot_icon(h,INDICATOR_IMAGE_CONTROL,GRKIT_ICON_OFF);
}
/* The movie live view shows the same icon, as movies take the same effect. */
A32_ENTRY u32 menu_viewfinder_icon_select(u32 native_icon,u32 movie) {
    volatile u32 *h=menu_header();
    u32 start=profile_begin(h),icon=viewfinder_slot_icon(h,INDICATOR_IMAGE_CONTROL,native_icon);
    (void)movie;
    profile_end(h,start,GRKIT_PROFILE_MENU_ICON);
    return icon;
}
/* The core exports this service to modules (runtime/sdk/grkit.h). It runs
   in the context of its caller. */
__attribute__((used)) void grkit_export_setting_set(u32 handle,u32 value) { setting_store(menu_header(),handle,value); }
static u32 private_mode(u32 controller) {
    volatile u32 *h=menu_header();
    return h[GRKIT_HOST_MENU_CONTROLLER/4] == controller && h[GRKIT_HOST_MENU_LEVEL/4] != 0;
}
/* The entries of a module in the ADJ toolbar, before the GRKit entry
   (runtime/modules.h: toolbar_pages): each shows the page of its module
   without the GRKit root, as a native entry shows its values. MENU_ROWS_PIN
   holds the entry that shows, k + 1, or 0 for the GRKit entry. */
static volatile u32 *pin_word(volatile u32 *h,u32 at) { return services_word(h,SERVICES_MENU+at); }
static u32 pins(volatile u32 *h,u32 *pages) { return h[GRKIT_HOST_SERVICES/4] ? toolbar_pages(h,pages) : 0; }
/* The entry that shows in `controller`, k + 1, or 0. */
static u32 pin_shown(u32 controller) {
    volatile u32 *h=menu_header();
    return private_mode(controller) && h[GRKIT_HOST_SERVICES/4] ? pin_word(h,MENU_ROWS_PIN)[0] : 0;
}
/* The page of the entry that shows, or MODULE_TOTAL. */
static u32 pin_page(u32 controller) {
    volatile u32 *h=menu_header();
    u32 pages[MANAGE_PINS], n=pins(h,pages), pin=pin_shown(controller);
    return pin && pin<=n ? pages[pin-1] : MODULE_TOTAL;
}
/* A native Image Control preview lasts while its ADJ slot has focus. */
static void native_focus(u32 controller) {
    if(CALL2(FW_ADJ_SLOT_TYPE)(controller,BYTE(controller,ADJ_SLOT))!=ADJ_IC_SLOT_TYPE)
        menu_header()[GRKIT_HOST_PREVIEW/4]=0;
}
/* ADJ shows in movie mode or in still mode: movie mode shows only the pages
   that movies have (runtime/modules.h: visible_modules). */
static void menu_mode(volatile u32 *h,u32 controller) { h[GRKIT_HOST_MENU_MOVIE/4]=ADJ_MOVIE(controller)==1; }
/* Native slot indices stay in 0..4. The toolbar of a GRKit session has six
   cells: the native ones, then GRKit, and a cell before GRKit for each
   entry of a module (`entries`), so it starts further left. */
static u32 toolbar_x(u32 entries,u32 slot) { return 415 - 50 * entries + 50 * slot; }
/* How far the title and the detail lines of ADJ move down below the cells
   (title_fit), and the room that the title keeps before the first cell. */
#define TITLE_LOWER 60
#define TITLE_GAP 5
static void toolbar_destroy(u32 widget) {
    /* Both sibling objects share an allocation; only LineView releases it. */
    CALL1(FW_ICON_VIEW_DESTROY)(widget+0xf0);
    CALL1(FW_LINE_VIEW_DESTROY)(widget);
}
static void toolbar_visible(u32 widget,u32 visible) {
    CALL2(FW_VIEW_SET_VISIBLE)(widget,visible);
    CALL2(FW_VIEW_SET_VISIBLE)(widget+0xf0,visible);
}
static void toolbar_layout(u32 controller,u32 expanded,u32 entries) {
    u32 i, origin=expanded ? toolbar_x(entries,0) : 425, pitch=expanded ? 50 : 60, pin=pin_shown(controller);
    for(i=0;i<5;++i) {
        CALL2(FW_VIEW_SET_X)(WORD(controller,ADJ_CELLS+i*4),origin+pitch*i);
        CALL2(FW_VIEW_SET_X)(WORD(controller,ADJ_ICONS+i*4),origin+pitch*i+5);
    }
    CALL2(FW_VIEW_SET_X)(WORD(controller,ADJ_FRAME),expanded ?
        toolbar_x(entries,private_mode(controller) ? (pin ? 4+pin : 5+entries) : BYTE(controller,ADJ_SLOT)) :
        425+60*BYTE(controller,ADJ_SLOT));
}
static void pin_touch_0(u32 controller);
static void pin_touch_1(u32 controller);
static void pin_touch_2(u32 controller);
static void pin_touch_3(u32 controller);
_Static_assert(MANAGE_PINS==4U,"A touch callback for each entry of a module");
static void (*const pin_touches[MANAGE_PINS])(u32)={pin_touch_0,pin_touch_1,pin_touch_2,pin_touch_3};
/* Make a cell of the toolbar: a line view and an icon view in one
   allocation, the line drawn before the selection frame and the icon after
   it, as the native cells. 0 when the camera has no room. */
static u32 toolbar_cell(u32 controller,void (*touch)(u32),u32 icon_id) {
    u32 parent=WORD(WORD(controller,ADJ_ICONS),4);
    u32 position=WORD(parent,0xc), end=WORD(parent,0x10), widget, icon, offset;
    u32 binding[3]={(u32)touch,0,controller};
    u32 callback[4]={(u32)binding,0,FW_ADJ_TOUCH_ENTER,FW_ADJ_TOUCH_LEAVE};
    /* Draw the native background before the shared selection frame. */
    while(position!=end && WORD(position,0)!=WORD(controller,ADJ_FRAME)) position+=4;
    if(position==end) return 0;
    offset=position-WORD(parent,0xc);
    widget=CALL1(FW_ALLOCATE)(0x1e8);
    if(!widget) return 0;
    icon=widget+0xf0;
    CALL5(FW_LINE_VIEW_INIT)(widget,toolbar_x(0,5),5,50,50);
    CALL2(FW_LINE_VIEW_SET_STYLE)(widget,0x10);
    CALL5(FW_ICON_VIEW_INIT)(icon,toolbar_x(0,5)+5,10,40,40);
    CALL2(FW_ICON_VIEW_SET_ICON)(icon,icon_id);
    CALL2(FW_VIEW_SET_TOUCH)(icon,(u32)callback);
    CALL2(FW_VIEW_SET_TOUCHABLE)(icon,1);
    /* Use the same vector insertion as View::AddChild, at the marker. */
    if(!CALL3(FW_VECTOR_INSERT)(parent+8,position,(u32)&widget)) {
        toolbar_destroy(widget);
        return 0;
    }
    /* The icon must draw after the frame, which fills the entire cell. */
    if(!CALL3(FW_VECTOR_INSERT)(parent+8,WORD(parent,0x10),(u32)&icon)) {
        CALL2(FW_VECTOR_ERASE)(parent+8,WORD(parent,0xc)+offset);
        toolbar_destroy(widget);
        return 0;
    }
    CALL2(FW_VIEW_SET_PARENT)(widget,parent);
    CALL2(FW_VIEW_SET_PARENT)(icon,parent);
    TOOLBAR_CREATED(widget,icon);
    return widget;
}
/* The icon of the entry of page `page`: the tile of its module. */
static u32 pin_icon(volatile u32 *h,u32 page) {
    u32 listed=page_listed(h,page), tile;
    if(listed>=MANAGE_MODULES) return GRKIT_ICON_MODULES;
    tile=MANAGE_MAP(manage_entry(h,listed)+MANAGE_TILE)[0];
    return tile!=MANAGE_NO_TILE ? GRKIT_ICON_MODULE_TILE(tile) : GRKIT_ICON_MODULES;
}
/* Show the cells of the entries of modules, at their places, and hide the
   others. */
static void pin_cells(volatile u32 *h,u32 controller,u32 shown) {
    u32 pages[MANAGE_PINS], n=shown ? pins(h,pages) : 0, k, widget;
    if(!h[GRKIT_HOST_SERVICES/4]) return;
    for(k=0;k<MANAGE_PINS;++k) {
        widget=pin_word(h,MENU_ROWS_PIN_WIDGETS+4*k)[0];
        if(k>=n) { if(widget) toolbar_visible(widget,0); continue; }
        if(!widget) {
            widget=toolbar_cell(controller,pin_touches[k],pin_icon(h,pages[k]));
            if(!widget) continue;
            pin_word(h,MENU_ROWS_PIN_WIDGETS+4*k)[0]=widget;
        }
        CALL2(FW_ICON_VIEW_SET_ICON)(widget+0xf0,pin_icon(h,pages[k]));
        CALL2(FW_VIEW_SET_X)(widget,toolbar_x(n,5+k));
        CALL2(FW_VIEW_SET_X)(widget+0xf0,toolbar_x(n,5+k)+5);
        toolbar_visible(widget,1);
    }
}
/* The title of ADJ and its detail lines start at the left edge, in the row
   of the toolbar and below it. A long title, such as Outdoor View Setting,
   can reach under the first cell of the toolbar once entries of modules
   move the toolbar left. The title and the detail lines then move down by
   TITLE_LOWER, below the toolbar, and move back once the title fits. */
static void title_move(u32 view,int dy) {
    volatile int *frame=(volatile int *)(view+VIEW_FRAME);
    int rect[4];
    if(!view) return;
    rect[0]=frame[0]; rect[1]=frame[1]+dy; rect[2]=frame[2]; rect[3]=frame[3];
    CALL2(WORD(WORD(view,0),VIEW_SET_FRAME))(view,(u32)rect);
}
static void title_fit(u32 controller,u32 entries) {
    volatile u32 *h=menu_header();
    u32 title=WORD(controller,ADJ_TITLE), low, lower;
    volatile int *frame=(volatile int *)(title+VIEW_FRAME);
    if(!h[GRKIT_HOST_SERVICES/4] || !title) return;
    low=pin_word(h,MENU_ROWS_TITLE_LOW)[0];
    lower=entries && frame[0]+(int)MENU_VIEW1(FW_STRING_VIEW_WIDTH,title)+TITLE_GAP>(int)toolbar_x(entries,0);
    if(lower==low) return;
    title_move(title,lower ? TITLE_LOWER : -TITLE_LOWER);
    title_move(WORD(controller,ADJ_DETAIL),lower ? TITLE_LOWER : -TITLE_LOWER);
    title_move(WORD(controller,ADJ_DETAIL_VALUE),lower ? TITLE_LOWER : -TITLE_LOWER);
    pin_word(h,MENU_ROWS_TITLE_LOW)[0]=lower;
}
static void toolbar(u32 controller) {
    volatile u32 *h=menu_header();
    u32 widget=h[GRKIT_HOST_TOOLBAR_WIDGET/4], pages[MANAGE_PINS], entries;
    if(widget && h[GRKIT_HOST_TOOLBAR_OWNER/4]!=controller) return;
    if(!widget) {
        widget=toolbar_cell(controller,grkit_touch,GRKIT_ICON_GRKIT);
        if(!widget) return;
        h[GRKIT_HOST_TOOLBAR_WIDGET/4]=widget;
        h[GRKIT_HOST_TOOLBAR_OWNER/4]=controller;
    }
    entries=pins(h,pages);
    pin_cells(h,controller,1);
    CALL2(FW_VIEW_SET_X)(widget,toolbar_x(entries,5+entries));
    CALL2(FW_VIEW_SET_X)(widget+0xf0,toolbar_x(entries,5+entries)+5);
    toolbar_visible(widget,1);
    toolbar_layout(controller,1,entries);
    title_fit(controller,entries);
    CALL2(FW_VIEW_SET_VISIBLE)(WORD(controller,ADJ_FRAME),1);
}
/* The parameter page title of a GRKit session (GRKIT_TEXT_PARAMETER_TITLE). */
static volatile u32 *parameter_title(volatile u32 *h) {
    return (volatile u32 *)(GRKIT_TEXT(h)+GRKIT_TEXT_PARAMETER_TITLE);
}
A32_ENTRY void menu_refresh(u32 controller) {
    volatile u32 *h=menu_header();
    menu_mode(h,controller);
    /* ADJ runs, so no parameter page shows its title. */
    parameter_title(h)[0]=0;
    if(private_mode(controller)) { render(controller); return; }
    if(RETURN_STATE(h[GRKIT_HOST_RETURN/4])==RETURN_PARAMETERS) {
        u32 root=h[GRKIT_HOST_RETURN/4]&RETURN_ROOT, row=h[GRKIT_HOST_MENU_CURSOR/4];
        h[GRKIT_HOST_RETURN/4]=0;
        /* The page has ended. A record that no page started stays unused. */
        if(h[GRKIT_HOST_PARAMETERS/4]&1U) h[GRKIT_HOST_PARAMETERS/4]=0;
        /* GRKit reopens at the root row of the module (menu_reopen). A page
           that opened from a page returns to that page: Fn on a module
           page. The page is visible, because it opened the other page. */
        {
            /* A page of an entry of a module returns to that entry. */
            u32 pin=h[GRKIT_HOST_SERVICES/4] ? pin_word(h,MENU_ROWS_PIN)[0] : 0, page=h[GRKIT_HOST_MODULE/4];
            enter(controller,3);
            if(!root) {
                if(pin) {
                    pin_word(h,MENU_ROWS_PIN)[0]=pin;
                    h[GRKIT_HOST_MODULE/4]=page;
                }
                menu_return_page(h,row);
                render(controller);
            }
        }
        ui_native_returned(h);
        return;
    }
    if(h[GRKIT_HOST_RETURN/4]==RETURN_GRKIT) {
        h[GRKIT_HOST_RETURN/4]=0;
        /* ADJ opens on GRKit, as a native ADJ opens on its last entry. The
           native refresh first sets the list of the native slot, so that
           leaving GRKit restores the value of that slot. */
        {
            u32 open=h[GRKIT_HOST_ADJ_OPEN/4], pages[MANAGE_PINS];
            menu_refresh_original(controller);
            /* CORE.ADJ 2 + k: the entry k of a module was open. */
            if(open>=2 && open-2<pins(h,pages)) enter_pin(controller,open-2);
            else enter(controller,reopen_edge(h[GRKIT_HOST_MENU_EDGE/4]));
            return;
        }
    }
    menu_refresh_original(controller);
    toolbar(controller);
    frame_preview(h,controller,ADJ_MOVIE(controller)==1);
}
/* First row of the cursor's page. The reciprocal equals row/6 for rows below 2^15
   and avoids a division helper, which the freestanding link does not provide. */
static u32 page_start(u32 row) { return (row*0xaaabU>>18)*PAGE; }
/* The list has a row view for each row of the longest native slot of the
   controller (32 on GR III), and list_grow adds more for a longer page. It
   holds all rows of the root or page when they fit, and scrolls them as a
   native list does. Otherwise (more than ADJ_ROWS_MAX rows) it holds the
   page of six rows around the cursor. Each native ADJ list holds more than
   six rows. */
static u32 list_capacity(u32 view) { return (WORD(view,LIST_ROWS+4)-WORD(view,LIST_ROWS))>>2; }
/* Film Look can have more rows than the longest native slot: Off and each
   effect. The Image Control list of the development has its native rows
   (17 on GR IV 1.21) and each effect: ADJ_ROWS_MAX holds them with the
   most effects that GRKit installs, 50. Append row views of the native kind (style 0x19, height 0x3a,
   as the native list init makes them) until the list has `rows`, so that it
   scrolls them as a native list does. The native fill and marks run over
   the native capacity only (controller byte +0x271 on GR III, the row count
   of the slot on GR IV), so the added rows stay with GRKit. The controller
   lives as long as the camera runs, so the rows are added once. */
#define ADJ_ROW_STYLE 0x19U
#define ADJ_ROW_HEIGHT 0x3aU
#define ADJ_ROWS_MAX 96U
/* Append row views of `style` and `height` until the list has `rows`. */
static void list_grow_rows(u32 view,u32 rows,u32 style,u32 height) {
    u8 styles[ADJ_ROWS_MAX];
    u32 have=list_capacity(view), i;
    if(rows>ADJ_ROWS_MAX) rows=ADJ_ROWS_MAX;
    if(!have || rows<=have) return;
    for(i=0;i<rows-have;++i) styles[i]=(u8)style;
    CALL4(FW_LIST_INIT)(view,(u32)styles,rows-have,height);
#ifdef FW_LIST_ROWS_VALUE
    /* GR IV gives the value of the native init to each row: the added rows
       need it too, else they draw with separators. */
    CALL2(FW_LIST_ROWS_VALUE)(view,0x10);
#endif
}
static void list_grow(u32 view,u32 rows) { list_grow_rows(view,rows,ADJ_ROW_STYLE,ADJ_ROW_HEIGHT); }
static u32 list_start(volatile u32 *h,u32 view) {
    return count(h)>list_capacity(view) ? page_start(h[GRKIT_HOST_MENU_CURSOR/4]) : 0;
}
static void label(u32 object) {
    CALL3(FW_STRING_VIEW_RESET)(object,0,0);
    BYTE(object,0xf3)=1;
    CALL1(FW_VIEW_INVALIDATE)(object);
    CALL2(FW_VIEW_SET_VISIBLE)(object,1);
}
/* The detail line sits at y=50, or lower with the title (title_fit). */
static __attribute__((noinline)) void detail_width(u32 controller,u32 width) {
    volatile u32 *h=menu_header();
    u32 object=WORD(controller,ADJ_DETAIL), low=h[GRKIT_HOST_SERVICES/4] && pin_word(h,MENU_ROWS_TITLE_LOW)[0];
    u32 rectangle[4]={0,50U+(low ? (u32)TITLE_LOWER : 0U),width,40};
    CALL2(WORD(WORD(object,0),0x18))(object,(u32)rectangle);
}
/* Size the list for `rows` rows, as the native refresh does for the values of
   a slot: rows are 60 pixels high, a short list ends at y=420, and six or more
   rows fill y=60..420 and scroll. The private menu replaces the native
   refresh, so without this the list keeps the size of the last native slot. */
static void list_frame(u32 view,u32 rows) {
    u32 width=CALL1(FW_LIST_WIDTH)(view), rectangle[4];
    if(rows>PAGE) rows=PAGE;
    rectangle[0]=720-width; rectangle[1]=60+60*(PAGE-rows);
    rectangle[2]=width; rectangle[3]=60*rows;
    CALL2(WORD(WORD(view,0),0x18))(view,(u32)rectangle);
}
/* Show the Fn hint where Fn opens the parameter page or the settings of a
   module, or turns the setting of the row. The native refresh fills the
   hint only on a native slot that offers Fn, so a hint that GRKit shows
   could be empty. Fill it as the native Image Control slot does, with the
   rotate icon where Fn turns a setting. */
static u32 settings_target(volatile u32 *h,u32 controller);
static u32 fn_setting(volatile u32 *h,u32 controller);
static void fn_guide(u32 controller) {
    volatile u32 *h=menu_header();
    u32 guide=WORD(controller,ADJ_FN_GUIDE), turns=!parameters_row(h) && fn_setting(h,controller)!=PAGE_NO_FN;
    u32 shown=parameters_row(h) ? 1 :
        turns || settings_target(h,controller)!=MODULE_TOTAL;
    if(shown) {
        CALL4(FW_GUIDE_SET_CONTENT)(guide,FN_GUIDE_TEXT,10,turns ? GRKIT_ICON_ROTATE : FN_GUIDE_ICON);
#ifdef FN_GUIDE_X
        CALL2(FW_VIEW_SET_X)(guide,FN_GUIDE_X);
#endif
    }
    CALL2(FW_VIEW_SET_VISIBLE)(guide,shown);
}
/* Put the list cursor on the cursor row. After one Up or Down step (`step`
   is 1 or -1), move it as the native list does: the list keeps one row of
   context, animates the scroll, and wraps at the ends. If the list keeps its
   rows and is already on the row, as after a touch or a refresh, it keeps its
   scroll. Otherwise a jump scrolls the row into view without animation. */
static void list_cursor(u32 view,u32 row,u32 rows,u32 step,u32 kept) {
    u32 at=CALL1(FW_LIST_CURSOR)(view);
    u32 before=step==1 ? (row ? row-1 : rows-1) : (row+1==rows ? 0 : row+1);
    if(kept && step && at==before) CALL3(FW_LIST_MOVE)(view,step,1);
    else if(!kept || at!=row) CALL2(FW_LIST_SET_CURSOR)(view,row);
}
static void render(u32 controller) { render_step(controller,0); }
static void render_step(u32 controller,u32 step) {
    volatile u32 *h=menu_header();
    u32 cursor, start, n, i, total, kept;
    u32 view=WORD(controller,ADJ_LIST);
    const MenuPage *module;
    menu_normalize(h);
    /* An entry whose page no longer shows becomes the GRKit root. */
    if(h[GRKIT_HOST_SERVICES/4] && h[GRKIT_HOST_MENU_LEVEL/4]==MENU_ROOT) pin_word(h,MENU_ROWS_PIN)[0]=0;
    cursor=h[GRKIT_HOST_MENU_CURSOR/4]; total=count(h);
    list_grow(view,total);
    start=list_start(h,view); n=total-start;
    module=current_module(h);
    if(total>list_capacity(view)) {
        /* Paged rows move one page at a time. */
        step=0;
        if(n>PAGE) n=PAGE;
    }
    kept=BYTE(view,LIST_COUNT)==n;
    /* Suppress the native list callback while replacing private rows. */
    h[GRKIT_HOST_MENU_REBUILDING/4]=1;
    /* An Up or Down step keeps the rows: a row's icon depends on its index,
       and its check on committed values, which a step does not change. */
    if(!(kept && step)) {
        CALL2(FW_LIST_SET_COUNT)(view,n);
        for(i=0;i<n;++i) {
            u32 row=CALL2(FW_LIST_ROW)(view,i);
            u32 index=start+i;
            /* Private icon IDs are resolved by the host's guarded icon adapter. */
            u32 owner=h[GRKIT_HOST_MENU_LEVEL/4]==MENU_ROOT ? root_module(h,index) : h[GRKIT_HOST_MODULE/4];
            const MenuPage *page=h[GRKIT_HOST_MENU_LEVEL/4]==MENU_ROOT ? menu_page(h,owner) : open_page(h,owner);
            u32 icon=module_icon(owner,page->icon(h,index));
            CALL2(FW_ROW_SET_ICON)(row,icon);
            CALL2(FW_ROW_SET_CHECK)(row,h[GRKIT_HOST_MENU_LEVEL/4]!=MENU_ROOT && module->checked(h,index));
        }
    }
    /* The rows selected other module pages (menu_page). */
    module=current_module(h);
    /* The size comes from all rows, so that a short last page keeps the
       position of the full pages. The cursor needs the new size. */
    list_frame(view,total);
    list_cursor(view,cursor-start,n,step,kept);
    descriptor(h+GRKIT_HOST_MENU_TITLE/4,h[GRKIT_HOST_MENU_LEVEL/4]==MENU_ROOT ? grkit_title : module->title(h));
    /* A summary holds the title, a name, and a mark, so it can be longer than
       descriptor() takes. */
    if(h[GRKIT_HOST_MENU_LEVEL/4]==MENU_ROOT) descriptor_most(h+GRKIT_HOST_MENU_DETAIL/4,module->summary(h),RECIPE_UNITS);
    else descriptor(h+GRKIT_HOST_MENU_DETAIL/4,module->label(h,cursor));
    label(WORD(controller,ADJ_TITLE));
    /* The summary ends before the list at x=620; native labels use 400 pixels. */
    detail_width(controller,h[GRKIT_HOST_MENU_LEVEL/4]==MENU_ROOT ? 620 : 400);
    label(WORD(controller,ADJ_DETAIL));
    /* Native detail controls do not describe private modules, except the Fn
       hint (+0x1ac) where Fn opens the native parameters. */
    CALL2(FW_VIEW_SET_VISIBLE)(WORD(controller,ADJ_DETAIL_VALUE),0);
    fn_guide(controller);
    toolbar(controller);
    /* Slot zero's canvas is at +4, as in the live view. */
    frame_preview(h,controller,ADJ_MOVIE(controller)==1);
    h[GRKIT_HOST_MENU_REBUILDING/4]=0;
}
/* The next ADJ session opens at the row of this module (menu_reopen).
   STATE.TXT keeps the module across power-off (CORE.ADJ_MODULE). The pages
   of a session set the module without a count (menu_open), and the resident
   loader saves only after a count. So the count follows the module of the
   last export, which the loader saved or saves next: a session that ends on
   another module counts once. */
static void leave_module(volatile u32 *h) {
    u32 before=h[GRKIT_HOST_MODULE/4];
    if(h[GRKIT_HOST_MENU_LEVEL/4]==MENU_ROOT) h[GRKIT_HOST_MODULE/4]=root_module(h,h[GRKIT_HOST_MENU_CURSOR/4]);
    if(h[GRKIT_HOST_PERSIST_WORD/4])
        before=services_word(h,SERVICES_PERSIST)[(GRKIT_PERSIST_CORE+4U*(GRKIT_CORE_ADJ_MODULE-GRKIT_CORE_SETTING_BASE))/4];
    if(h[GRKIT_HOST_MODULE/4]!=before) GRKIT_STATE_CHANGED(h);
}
static void leave(u32 controller) {
    volatile u32 *h=menu_header();
    if(!private_mode(controller)) return;
    leave_module(h);
    h[GRKIT_HOST_MENU_LEVEL/4]=0; h[GRKIT_HOST_MENU_REBUILDING/4]=1;
    /* The preview of a recipe ends: GRKit leaves without OK. */
    recipe_preview_show(h,RECIPE_NONE);
    h[GRKIT_HOST_PREVIEW/4]=0;
    detail_width(controller,400);
    /* Rebuild the original list before its exit callback saves a cursor. */
    CALL1(FW_ADJ_REFRESH)(controller);
    CALL2(FW_VIEW_SET_VISIBLE)(WORD(controller,ADJ_FRAME),1);
    CALL3(FW_LIST_RESTORE)(WORD(controller,ADJ_LIST),h[GRKIT_HOST_MENU_LIST/4],h[GRKIT_HOST_MENU_LIST/4+1]);
    h[GRKIT_HOST_MENU_CONTROLLER/4]=0; h[GRKIT_HOST_MENU_REBUILDING/4]=0;
    {
        /* The refresh gave the native entry its own title. */
        u32 pages[MANAGE_PINS];
        title_fit(controller,pins(h,pages));
    }
}
static void enter(u32 controller,u32 edge) {
    volatile u32 *h=menu_header();
    u32 view=WORD(controller,ADJ_LIST), native=!private_mode(controller);
    /* After an entry of a module, the root opens where it was before. */
    if(h[GRKIT_HOST_SERVICES/4] && pin_word(h,MENU_ROWS_PIN)[0]) {
        h[GRKIT_HOST_MODULE/4]=pin_word(h,MENU_ROWS_PIN_MODULE)[0];
        pin_word(h,MENU_ROWS_PIN)[0]=0;
    }
    h[GRKIT_HOST_MENU_CONTROLLER/4]=controller; menu_reopen(h);
    h[GRKIT_HOST_MENU_EDGE/4]=edge;
    h[GRKIT_HOST_PREVIEW/4]=0;
    /* The native list is saved once, when GRKit takes it. */
    if(native) CALL3(FW_LIST_SAVE)(view,(u32)(h+GRKIT_HOST_MENU_LIST/4),(u32)(h+GRKIT_HOST_MENU_LIST/4+1));
    render(controller);
}
/* Show entry `k` of a module: the page of its module, at its committed row.
   The root keeps the module where it was (enter). */
static void enter_pin(u32 controller,u32 k) {
    volatile u32 *h=menu_header();
    u32 pages[MANAGE_PINS], n=pins(h,pages), view=WORD(controller,ADJ_LIST), native=!private_mode(controller);
    if(k>=n) return;
    if(!pin_word(h,MENU_ROWS_PIN)[0])
        pin_word(h,MENU_ROWS_PIN_MODULE)[0]=!native && h[GRKIT_HOST_MENU_LEVEL/4]==MENU_ROOT ?
            root_module(h,h[GRKIT_HOST_MENU_CURSOR/4]) : h[GRKIT_HOST_MODULE/4];
    if(native) CALL3(FW_LIST_SAVE)(view,(u32)(h+GRKIT_HOST_MENU_LIST/4),(u32)(h+GRKIT_HOST_MENU_LIST/4+1));
    h[GRKIT_HOST_MENU_CONTROLLER/4]=controller;
    pin_word(h,MENU_ROWS_PIN)[0]=k+1;
    menu_open(h,pages[k]);
    h[GRKIT_HOST_PREVIEW/4]=0;
    render(controller);
}
static void grkit_touch(u32 controller) {
    if(!private_mode(controller) || pin_shown(controller)) enter(controller,3);
}
static void pin_touch(u32 controller,u32 k) {
    if(pin_shown(controller)!=k+1) enter_pin(controller,k);
}
static void pin_touch_0(u32 controller) { pin_touch(controller,0); }
static void pin_touch_1(u32 controller) { pin_touch(controller,1); }
static void pin_touch_2(u32 controller) { pin_touch(controller,2); }
static void pin_touch_3(u32 controller) { pin_touch(controller,3); }
/* Fn adjustments. While GRKIT_HOST_PARAMETERS holds a record, the native
   parameter page reads and writes the adjustments of that record
   (GRKIT_RECORD_PARAMETERS) instead of the native settings, and shows the
   Standard rows for any native type. The page snapshot holds the record's
   values, so a cancel writes them back to the record. Native settings do not
   change. Only the page calls the hooked model getters and setters. */
static const u8 parameter_kinds[]=PARAMETER_KINDS;
_Static_assert(sizeof(parameter_kinds)==9, "GRKIT_RECORD_PARAMETERS holds nine adjustments");
/* The record of a started page, or 0. */
A32_ENTRY u32 menu_parameter_session(void) {
    u32 record=menu_header()[GRKIT_HOST_PARAMETERS/4];
    return record&1U ? 0 : record;
}
/* value mod 9 for a value below 27, without a division, which core has no
   helper for. */
static u32 mod9(u32 value) {
    if(value>=18) value-=18;
    if(value>=9) value-=9;
    return value;
}
/* Toning (runtime/toning.h) is the adjustment after the nine of
   GRKIT_RECORD_PARAMETERS. The parameter page of a native look with its own
   curves (GRKIT_RECORD_TONE_SLOT) shows the rows of the native base kind
   PARAMETER_TONING_BASE: the nine adjustments and Toning, row kind
   PARAMETER_TONING_KIND. Its default is the look's own toning, the middle of
   its PARAMETER_TONING_LEVELS levels: the page value of Toning t is t + 1. */
#define PARAMETER_TONING 9
/* The record of a started page with Toning, or 0. */
static u32 toning_record(u32 record) {
#ifdef PARAMETER_TONING_BASE
    return record && BYTE(record,GRKIT_RECORD_TONE_SLOT) ? record : 0;
#else
    (void)record;
    return 0;
#endif
}
/* The record curves for Toning stored byte `stored`, from the look's own red
   and blue curves in its tail slot. The next live-view frame composes them
   again: a cleared key never matches (runtime/processing.h). */
static void toning_apply(volatile u32 *h,u32 record,u32 stored) {
    u32 slot=h[GRKIT_HOST_TAIL/4]+GRKIT_TONE_CURVES+(BYTE(record,GRKIT_RECORD_TONE_SLOT)-1U)*GRKIT_TONE_SLOT_SIZE;
    BYTE(record,GRKIT_RECORD_TONING)=(u8)stored;
    toning_curves(record+GRKIT_RECORD_CURVES,slot,toning_value(stored));
    ++h[GRKIT_HOST_CURVE_CHANGES/4];
    h[GRKIT_HOST_GAMMA_KEY/4]=0;
}
/* Partial Color (runtime/keep_color.h) is the adjustment after Toning. A
   monochrome effect keeps it in the byte of Toning, which it has no use
   for. For a monochrome effect, the parameter page shows Partial Color on the
   Filter Effect row of the native Monotone type, row kind
   PARAMETER_KEEP_KIND: a page value is a stored color. */
#define PARAMETER_KEEP 10
static u32 keep_record(u32 record) {
    return record && WORD(record,GRKIT_RECORD_MONOCHROME)&2U ? record : 0;
}
/* The record of a started page with the Partial Color row, or 0. */
static u32 keep_page_record(u32 record) {
#ifdef PARAMETER_KEEP_KIND
    return keep_record(record);
#else
    (void)record;
    return 0;
#endif
}
/* Set the stored byte of Toning of `record`: the Toning of a native look,
   the kept color of a monochrome effect, else the byte. */
static void record_toning_set(volatile u32 *h,u32 record,u32 stored) {
    if(toning_record(record)) toning_apply(h,record,stored);
    else if(keep_record(record)) keep_color_set(h,record,stored);
    else BYTE(record,GRKIT_RECORD_TONING)=(u8)stored;
}
/* The native value plus 1, or 0 to run the native getter. */
A32_ENTRY u32 menu_parameter_get(u32 index) {
    u32 record=menu_parameter_session();
    if(index==PARAMETER_TONING) {
        record=toning_record(record);
        return record ? (u32)(toning_value(BYTE(record,GRKIT_RECORD_TONING))+1)+1 : 0;
    }
    if(index==PARAMETER_KEEP) {
        record=keep_page_record(record);
        return record ? BYTE(record,GRKIT_RECORD_TONING)+1U : 0;
    }
    return record ? record_parameter(record,index)+1 : 0;
}
/* Nonzero when the value went to the record. */
A32_ENTRY u32 menu_parameter_set(u32 index,u32 value) {
    volatile u32 *h=menu_header();
    u32 record=menu_parameter_session();
    if(index==PARAMETER_TONING) record=toning_record(record);
    if(index==PARAMETER_KEEP) record=keep_page_record(record);
    if(!record) return 0;
    if(value<=8) {
        if(index==PARAMETER_TONING) toning_apply(h,record,mod9((value>2U ? 2U : value)+8U));
        else if(index==PARAMETER_KEEP) keep_color_set(h,record,value);
        else BYTE(record,GRKIT_RECORD_PARAMETERS+index)=(u8)mod9(value+14-BYTE(record,GRKIT_RECORD_FN_DEFAULTS+index));
        ++h[GRKIT_HOST_PARAMETER_CHANGES/4];
        GRKIT_STATE_CHANGED(h);
    }
    return 1;
}
/* The marker of a slider shows the default of its adjustment. The page reads
   it from the native defaults of its type, which is Standard for a record:
   give the default of the record as a native value plus 1, or 0 for the
   native marker. The default of Toning is its middle level. */
static u32 parameter_mark(u32 record,u32 index) {
    if(index==PARAMETER_TONING) return toning_record(record) ? 1U+1U : 0;
    if(index==PARAMETER_KEEP) return keep_page_record(record) ? 0U+1U : 0;
    return record ? mod9(BYTE(record,GRKIT_RECORD_FN_DEFAULTS+index)+4U)+1U : 0;
}
A32_ENTRY u32 menu_parameter_mark(u32 index) {
    return parameter_mark(menu_parameter_session(),index);
}
#ifdef PARAMETER_TONING_STEP
/* The Toning track runs from a near gray to the tint of the look. The tint is
   the strongest difference of the look's own red and blue curves from green
   up to mid-gray (TONING_TINT_SAMPLES): a Cinema look can turn the other way
   in its highlights. The colors are an approximation of the GR IV tracks. */
#define TONING_TINT_SAMPLES 128U
#define TONING_TRACK_GRAY 195U
#define TONING_TRACK_START 19U
#define TONING_TRACK_END 115U
/* The channel of a track end: `amount` toward the sign of `delta`, at the
   share delta / peak. */
static u32 toning_track_channel(int delta,u32 peak,u32 amount) {
    u32 size=ui_divide((u32)(delta<0 ? -delta : delta)*amount,peak);
    if(delta<0) return TONING_TRACK_GRAY-size;
    return TONING_TRACK_GRAY+size>255U ? 255U : TONING_TRACK_GRAY+size;
}
/* The RGB of the left end, then of the right end, of the track of a look:
   `curves` are the record curves and `own` the look's own red and blue curves
   (runtime/toning.h). 0 for a look without a tint up to mid-gray. */
static u32 toning_track_colors(u32 curves,u32 own,u32 *colors) {
    int red=0, blue=0;
    u32 peak=0, i;
    for(i=0;i<TONING_TINT_SAMPLES;++i) {
        int green=HALF(curves,512U+i*2U), r=(int)HALF(own,i*2U)-green, b=(int)HALF(own,512U+i*2U)-green;
        u32 size=(u32)(r<0 ? -r : r), other=(u32)(b<0 ? -b : b);
        if(other>size) size=other;
        if(size>peak) { peak=size; red=r; blue=b; }
    }
    if(!peak) return 0;
    colors[0]=toning_track_channel(red,peak,TONING_TRACK_START);
    colors[1]=TONING_TRACK_GRAY;
    colors[2]=toning_track_channel(blue,peak,TONING_TRACK_START);
    colors[3]=toning_track_channel(red,peak,TONING_TRACK_END);
    colors[4]=TONING_TRACK_GRAY;
    colors[5]=toning_track_channel(blue,peak,TONING_TRACK_END);
    return 1;
}
/* The track of the Toning slider of `record`, as GR IV draws the track of a
   Cinema look: the native track of the Retro row (TONING_TRACK_ICON) with a
   gradient between the colors of toning_track_colors. The core copies the
   native track once into a firmware block after an icon descriptor
   (GRKIT_HOST_TONING_TRACK), and paints the gradient of the look for each
   page. The descriptor gives the pixels as an offset in words from the base
   of the icon drawer, which the descriptor of the GRKit icon shows
   (runtime/viewfinder.h: native_icon). The icon ID, or 0 for a look without a
   tint or a native track of another size: the page keeps the native one. */
static u32 toning_track(volatile u32 *h,u32 record) {
    const u32 size=TONING_TRACK_WIDTH*TONING_TRACK_HEIGHT*4U, span=TONING_TRACK_RIGHT-TONING_TRACK_LEFT;
    u32 track=h[GRKIT_HOST_TONING_TRACK/4], own=h[GRKIT_HOST_GRKIT_ICON/4], base, d, x, y, c, i, colors[6];
    u32 slot=h[GRKIT_HOST_TAIL/4]+GRKIT_TONE_CURVES+(BYTE(record,GRKIT_RECORD_TONE_SLOT)-1U)*GRKIT_TONE_SLOT_SIZE;
    if(!own || !toning_track_colors(record+GRKIT_RECORD_CURVES,slot,colors)) return 0;
    base=own+8U-WORD(own,4)*4U;
    if(!track) {
        d=WORD(FW_ICON_TABLE,TONING_TRACK_ICON*4U);
        if(!d || WORD(d,0)!=(TONING_TRACK_WIDTH|TONING_TRACK_HEIGHT<<16)) return 0;
        track=CALL1(FW_ALLOCATE)(8U+size);
        if(!track) return 0;
        for(i=0;i<size;i+=4) WORD(track,8U+i)=WORD(base+WORD(d,4)*4U,i);
        WORD(track,0)=TONING_TRACK_WIDTH|TONING_TRACK_HEIGHT<<16;
        WORD(track,4)=(track+8U-base)>>2;
        h[GRKIT_HOST_TONING_TRACK/4]=track;
    }
    for(x=TONING_TRACK_LEFT;x<=TONING_TRACK_RIGHT;++x) {
        u32 t=x-TONING_TRACK_LEFT, pixel=0xff000000U;
        if(x-TONING_TRACK_MARK_LEFT<=TONING_TRACK_MARK_RIGHT-TONING_TRACK_MARK_LEFT) continue;
        for(c=0;c<3;++c)
            pixel|=ui_divide(colors[c]*(span-t)+colors[3U+c]*t+span/2U,span)<<(8U*c);
        for(y=TONING_TRACK_TOP;y<=TONING_TRACK_BOTTOM;++y) WORD(track,8U+(y*TONING_TRACK_WIDTH+x)*4U)=pixel;
    }
    return GRKIT_ICON_SLIDER_TRACK(0);
}
/* The setup of the Toning slider (FW_SLIDER_INIT) of a page: for `record`, a
   look with Toning, the three levels of GR IV, PARAMETER_TONING_STEP pixels
   apart, on the track of the look; for 0, the native slider. The other
   arguments are those of the setup. */
static void toning_slider(u32 record,u32 config,u32 low,u32 high,u32 step,u32 base,u32 a,u32 b,u32 c,
                          u32 track,u32 knob,u32 held) {
    u32 own;
    if(record) {
        high=PARAMETER_TONING_LEVELS-1U;
        step=PARAMETER_TONING_STEP;
        own=toning_track(menu_header(),record);
        if(own) track=own;
    }
    ((void (*)(u32,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32))FW_SLIDER_INIT)(config,low,high,step,base,a,b,c,track,knob,held);
}
A32_ENTRY void menu_parameter_toning_slider(u32 config,u32 low,u32 high,u32 step,u32 base,u32 a,u32 b,u32 c,
                                            u32 track,u32 knob,u32 held) {
    toning_slider(toning_record(menu_parameter_session()),config,low,high,step,base,a,b,c,track,knob,held);
}
/* Write level 1, 2, or 3 of page value `value` (0..2) at `text` (3 bytes), as
   GR IV shows Toning. The length. */
static u32 toning_label(u32 text,u32 value) {
    BYTE(text,0)=(u8)('1'+(value>2U ? 2U : value));
    BYTE(text,1)=0;
    return 1;
}
/* The text of the Toning row of a record. The length, or 0 for the native
   text. */
A32_ENTRY u32 menu_parameter_toning_label(u32 text) {
    u32 record=toning_record(menu_parameter_session());
    return record ? toning_label(text,(u32)(toning_value(BYTE(record,GRKIT_RECORD_TONING))+1)) : 0;
}
#endif
/* A page that GRKit opened starts its session. A start while the session
   runs is the same page again: a half-press changes from the page to the
   shooting screen and back (menu_parameter_controller). A controller change
   to any other screen ends the session, so a native page starts without
   one. */
static void menu_parameter_started(volatile u32 *h) {
    u32 record=h[GRKIT_HOST_PARAMETERS/4];
    if(record&1U) h[GRKIT_HOST_PARAMETERS/4]=record&~1U;
}
A32_ENTRY void menu_parameter_page_start(void) {
    volatile u32 *h=menu_header();
    menu_parameter_started(h);
    parameter_title(h)[0]=0;
}
/* A controller change to `id` while a session runs: it stays for the page
   and for the shooting screen that a half-press shows over the page, and
   ends for any other controller. A record that waits for its page to start
   (bit 0) stays: ADJ opens the page with it. */
static void develop_keep_done(volatile u32 *h,u32 id);
static void menu_parameter_controller(volatile u32 *h,u32 id) {
    u32 record=h[GRKIT_HOST_PARAMETERS/4];
    develop_keep_done(h,id);
    if(!record || record&1U || parameters_page(id) || id==SHOOTING_CONTROLLER) return;
    h[GRKIT_HOST_PARAMETERS/4]=0;
}
/* Show the Standard rows of the base set, or the rows with Toning
   (toning_record). The type is Standard, so the native title would read its
   name. Keep the page and the effect name, so
   that the text hooks draw the name in the title (menu_parameter_title). */
A32_ENTRY void menu_parameter_page_kinds(u32 page) {
    u32 record=menu_parameter_session();
    volatile u32 *title;
    /* The title view keeps its measured width while its text ID stays the
       same, which clipped a longer effect name. Clear the text, so that the
       title measures the text that the page sets next. */
    CALL3(FW_STRING_VIEW_RESET)(WORD(page,DETAIL_TITLE),0,0);
    if(!record) return;
    BYTE(page,DETAIL_TYPE)=11;
    BYTE(page,DETAIL_SET_KIND)=0;
    BYTE(page,DETAIL_BASE_KIND)=0;
#ifdef PARAMETER_TONING_BASE
    if(toning_record(record)) BYTE(page,DETAIL_BASE_KIND)=PARAMETER_TONING_BASE;
#endif
    title=parameter_title(menu_header());
    descriptor(title+2,(const u16 *)(record+GRKIT_RECORD_NAME));
    title[1]=WORD(page,0);
    title[0]=page;
}
/* Replace the snapshot of the Standard adjustments with the record's values. */
A32_ENTRY void menu_parameter_page_snapshot(u32 model) {
    u32 record=menu_parameter_session(),i;
    if(!record) return;
    for(i=0;i<sizeof(parameter_kinds);++i)
        BYTE(model,MODEL_SNAPSHOT+parameter_kinds[i])=(u8)record_parameter(record,i);
#ifdef PARAMETER_TONING_KIND
    if(toning_record(record))
        BYTE(model,MODEL_SNAPSHOT+PARAMETER_TONING_KIND)=(u8)(toning_value(BYTE(record,GRKIT_RECORD_TONING))+1);
#endif
#ifdef PARAMETER_KEEP_KIND
    if(keep_page_record(record))
        BYTE(model,MODEL_SNAPSHOT+PARAMETER_KEEP_KIND)=BYTE(record,GRKIT_RECORD_TONING);
#endif
}
#ifdef PARAMETER_KEEP_KIND
/* The rows of the page of a monochrome effect: those of the native Monotone
   type without its Toning and its grain, as (flags, row kind) pairs. Its
   one entry of the row table: the rows and their count. */
static const u8 keep_rows[]=PARAMETER_KEEP_ROWS;
static const struct { const u8 *rows; u32 count; } keep_row_table={keep_rows,sizeof(keep_rows)/2U};
/* Those of a Solarized look, which takes only the adjustments of
   GRKIT_SOLARIZED_FN, as its native type: PARAMETER_SOLARIZED_ROWS. */
static const u8 solarized_rows[]=PARAMETER_SOLARIZED_ROWS;
static const struct { const u8 *rows; u32 count; } solarized_row_table={solarized_rows,sizeof(solarized_rows)/2U};
/* The row table of the page: the native `table`, or for a monochrome effect
   a table whose entry of the Standard rows, the first, holds the rows of
   keep_rows or solarized_rows. The page of a record shows the Standard base
   set (menu_parameter_page_kinds), so it reads only that entry. */
A32_ENTRY u32 menu_parameter_rows(u32 table) {
    u32 record=keep_page_record(menu_parameter_session());
    if(!record) return table;
    return WORD(record,GRKIT_RECORD_MONOCHROME)&4U ? (u32)&solarized_row_table : (u32)&keep_row_table;
}
/* Nonzero while the page of a monochrome effect runs: its Partial Color row has
   a level for each color, and the value of a level is the level
   (runtime/menu.S: menu_parameter_keep_level, menu_parameter_keep_value). */
A32_ENTRY u32 menu_parameter_keep_session(void) {
    return keep_page_record(menu_parameter_session())!=0;
}
/* The labels of the colors after Off on the track, as glyphs 10 rows high
   and at most 8 columns wide, the first column the high bit: R, O, Y, G, B,
   P. */
static const u8 keep_glyphs[GRKIT_KEEP_COLORS-1U][10]={
    {0xf8,0xcc,0xcc,0xcc,0xf8,0xd8,0xcc,0xcc,0xc6,0xc6},
    {0x7c,0xc6,0xc6,0xc6,0xc6,0xc6,0xc6,0xc6,0xc6,0x7c},
    {0xc3,0xc3,0x66,0x66,0x3c,0x18,0x18,0x18,0x18,0x18},
    {0x7c,0xc6,0xc0,0xc0,0xc0,0xde,0xc6,0xc6,0xc6,0x7c},
    {0xfc,0xc6,0xc6,0xc6,0xfc,0xc6,0xc6,0xc6,0xc6,0xfc},
    {0xfc,0xc6,0xc6,0xc6,0xfc,0xc0,0xc0,0xc0,0xc0,0xc0},
};
static const u8 keep_glyph_widths[GRKIT_KEEP_COLORS-1U]={7,7,8,7,7,7};
/* The pixel offsets of the black edge around a pixel of a glyph. */
static const int keep_edge[9]={
    -(int)KEEP_TRACK_WIDTH-1,-(int)KEEP_TRACK_WIDTH,-(int)KEEP_TRACK_WIDTH+1,
    -1,0,1,(int)KEEP_TRACK_WIDTH-1,(int)KEEP_TRACK_WIDTH,(int)KEEP_TRACK_WIDTH+1,
};
/* Paint the label of color k + 1 on the pixels of a track, centered on
   column `center`: in pass 0 the black edge, in pass 1 the white glyph. */
static void keep_track_label(u32 pixels,u32 k,u32 center,u32 pass) {
    u32 left=center-keep_glyph_widths[k]/2U, x, y, d;
    for(y=0;y<10U;++y)
        for(x=0;x<keep_glyph_widths[k];++x) {
            if(!(keep_glyphs[k][y]>>(7U-x)&1U)) continue;
            u32 at=(KEEP_TRACK_LABEL_TOP+y)*KEEP_TRACK_WIDTH+left+x;
            if(pass) WORD(pixels,at*4U)=0xffffffffU;
            else for(d=0;d<9U;++d) WORD(pixels,(at+keep_edge[d])*4U)=0xff000000U;
        }
}
/* The track of the Partial Color slider of a monochrome effect: the native
   track of the row, `icon`, with the label of each color in the place of
   its number. The core copies the native track once into a firmware block
   after a copy of its descriptor (GRKIT_HOST_KEEP_TRACK), which gives the
   pixels as an offset in words from the base of the icon drawer, as the
   descriptor of the GRKit icon shows (runtime/viewfinder.h: native_icon).
   The icon ID, or 0 for a native track of another size: the page keeps the
   native one. */
static u32 keep_track(volatile u32 *h,u32 icon) {
    const u32 size=KEEP_TRACK_WIDTH*KEEP_TRACK_HEIGHT*4U;
    u32 track=h[GRKIT_HOST_KEEP_TRACK/4], own=h[GRKIT_HOST_GRKIT_ICON/4], d, base, pixels, offset, i, x, y, k, pass;
    if(track) return GRKIT_ICON_SLIDER_TRACK(1);
    d=WORD(FW_ICON_TABLE,icon*4U);
    if(!own || !d) return 0;
#if GRKIT_ICON_STRIDE-GRKIT_GRF_ICON_SIZE==12
#define KEEP_TRACK_DESCRIPTOR 12U
    if(WORD(d,0)>>16!=KEEP_TRACK_WIDTH || WORD(d,4)!=KEEP_TRACK_HEIGHT) return 0;
    base=own+12U-WORD(own,8)*4U; offset=WORD(d,8);
#else
#define KEEP_TRACK_DESCRIPTOR 8U
    if(WORD(d,0)!=(KEEP_TRACK_WIDTH|KEEP_TRACK_HEIGHT<<16)) return 0;
    base=own+8U-WORD(own,4)*4U; offset=WORD(d,4);
#endif
    track=CALL1(FW_ALLOCATE)(KEEP_TRACK_DESCRIPTOR+size);
    if(!track) return 0;
    pixels=track+KEEP_TRACK_DESCRIPTOR;
    for(i=0;i<size;i+=4) WORD(pixels,i)=WORD(base+offset*4U,i);
    /* Clear the numbers: each row of the labels takes the pixel of the
       track left of them. */
    for(y=KEEP_TRACK_LABEL_TOP-1U;y<=KEEP_TRACK_LABEL_TOP+10U;++y)
        for(x=KEEP_TRACK_CLEAR;x<KEEP_TRACK_WIDTH;++x)
            WORD(pixels,(y*KEEP_TRACK_WIDTH+x)*4U)=WORD(pixels,(y*KEEP_TRACK_WIDTH+KEEP_TRACK_CLEAR-1U)*4U);
    for(pass=0;pass<2U;++pass)
        for(k=0;k<GRKIT_KEEP_COLORS-1U;++k)
            keep_track_label(pixels,k,KEEP_TRACK_ORIGIN+(k+1U)*PARAMETER_KEEP_STEP,pass);
    for(i=0;i<KEEP_TRACK_DESCRIPTOR;i+=4) WORD(track,i)=WORD(d,i);
    WORD(track,KEEP_TRACK_DESCRIPTOR-4U)=(pixels-base)>>2;
    h[GRKIT_HOST_KEEP_TRACK/4]=track;
    return GRKIT_ICON_SLIDER_TRACK(1);
}
/* The setup of the Partial Color slider (FW_SLIDER_INIT) of a page: for
   `keep`, a level for each color, PARAMETER_KEEP_STEP pixels apart, on the
   track with their labels; else the native slider. The other arguments are
   those of the setup. */
static void keep_slider(u32 keep,u32 config,u32 low,u32 high,u32 step,u32 base,u32 a,u32 b,u32 c,
                        u32 track,u32 knob,u32 held) {
    if(keep) {
        u32 own=keep_track(menu_header(),track);
        high=GRKIT_KEEP_COLORS-1U;
        step=PARAMETER_KEEP_STEP;
        if(own) track=own;
    }
    ((void (*)(u32,u32,u32,u32,u32,u32,u32,u32,u32,u32,u32))FW_SLIDER_INIT)(config,low,high,step,base,a,b,c,track,knob,held);
}
A32_ENTRY void menu_parameter_filter_slider(u32 config,u32 low,u32 high,u32 step,u32 base,u32 a,u32 b,u32 c,
                                            u32 track,u32 knob,u32 held) {
    keep_slider(keep_page_record(menu_parameter_session())!=0,config,low,high,step,base,a,b,c,track,knob,held);
}
/* Write the label of kept color `stored` at `text`, which holds three
   bytes. The length. */
static u32 keep_label(u32 text,u32 stored) {
    static const char labels[GRKIT_KEEP_COLORS][3]={GRKIT_KEEP_COLOR_LABELS};
    u32 i;
    if(stored>=GRKIT_KEEP_COLORS) stored=0;
    for(i=0;labels[stored][i];++i) BYTE(text,i)=(u8)labels[stored][i];
    BYTE(text,i)=0;
    return i;
}
/* The text of the row of a monochrome effect at `text`: the label of its
   kept color. The length, or 0 for the native text. */
A32_ENTRY u32 menu_parameter_filter_label(u32 text) {
    u32 record=keep_page_record(menu_parameter_session());
    return record ? keep_label(text,BYTE(record,GRKIT_RECORD_TONING)) : 0;
}
#endif
/* The text descriptor for `view`: the effect name for the title of a page
   that GRKit started, or 0 for native text. A page whose first word is no
   longer its vtable has ended, and its memory may hold another object. */
static u32 menu_parameter_title(u32 view) {
    volatile u32 *title;
    u32 page;
    if(!menu_parameter_session()) return 0;
    title=parameter_title(menu_header());
    page=title[0];
    if(page && WORD(page,0)==title[1] && WORD(page,DETAIL_TITLE)==view) return (u32)(title+2);
    return 0;
}
static void move_value(u32 view,int x,int width) {
    volatile int *frame=(volatile int *)(view+VIEW_FRAME);
    int rect[4];
    rect[0]=x; rect[1]=frame[1]; rect[2]=width; rect[3]=frame[3];
    CALL2(WORD(WORD(view,0),VIEW_SET_FRAME))(view,(u32)rect);
}
#ifndef MENU_VALUE_MOVE
#define MENU_VALUE_MOVE(view,x,width) move_value(view,x,width)
#endif
/* The value view of a MENU or submenu row starts its column of VALUE_COLUMN
   pixels: a MENU row view is that wide, and a submenu row view as wide as
   its text, which the row clips. Call after the native value setter, which
   sets the frame. A longer text moves the view left, so that the text ends
   VALUE_GAP pixels before the column ends, which leaves room for the arrow
   of a submenu row. It moves at most VALUE_SHIFT pixels: the labels of
   GRKit rows end before that. */
#define VALUE_GAP 8
#define VALUE_SHIFT 190
static void fit_value(u32 view) {
    int width=(int)MENU_VIEW1(FW_STRING_VIEW_WIDTH,view), room=VALUE_COLUMN-VALUE_GAP;
    if(width<=room) return;
    if(width>room+VALUE_SHIFT) width=room+VALUE_SHIFT;
    MENU_VALUE_MOVE(view,(int)MENU_OBJECT_WORD(view,VIEW_FRAME)+room-width,width);
}
/* The text view of a value page row ends well before the row does, which
   cuts a long text, such as the name of a user mode. The text views of the
   rows of a long value page, which have nothing at their right, end
   ROW_TEXT_END pixels from the left edge instead. Call after the native row
   setter. */
#define ROW_TEXT_END 700
static void fit_row_text(u32 view) {
    volatile int *frame=(volatile int *)(view+VIEW_FRAME);
    int rect[4];
    if(!view || frame[0]+frame[2]>=ROW_TEXT_END) return;
    rect[0]=frame[0]; rect[1]=frame[1]; rect[2]=ROW_TEXT_END-frame[0]; rect[3]=frame[3];
    CALL2(WORD(WORD(view,0),VIEW_SET_FRAME))(view,(u32)rect);
}
#ifndef MENU_ROW_TEXT_FIT
#define MENU_ROW_TEXT_FIT(view) fit_row_text(view)
#endif
/* The steps of the GRKit list of a RAW development (develop_list_next). */
#ifdef DEVELOP_TONE_LIST
static u32 develop_list_next(volatile u32 *h,u32 controller,u32 id);
#else
#define develop_list_next(h,controller,id) (id)
#endif
/* Snap Dial (runtime/snap_dial.h), which only GR III and GR IIIx have. */
#ifdef FW_SHOT_PROGRAM
static void snap_dial_end(volatile u32 *h);
static void snap_dial_close(volatile u32 *h);
static void snap_dial_applied(volatile u32 *h);
static void snap_dial_lock(volatile u32 *h,u32 cm,int lens);
static void snap_dial_sync(volatile u32 *h);
static int snap_dial_take(volatile u32 *h,u32 cm,int mm);
static int snap_dial_distance(volatile u32 *h,u32 cm);
static u32 snap_dial_infinity_text(volatile u32 *h);
#else
#define snap_dial_end(h) ((void)(h))
#define snap_dial_close(h) ((void)(h))
#define snap_dial_applied(h) ((void)(h))
#define snap_dial_lock(h,cm,lens) ((void)(h))
#define snap_dial_sync(h) ((void)(h))
#define snap_dial_take(h,cm,mm) (mm)
#define snap_dial_distance(h,cm) 0
#endif
#include "menu_settings.h"
#include "mode_dial.h"
static void control_poll(volatile u32 *h);
static u32 control_pending(volatile u32 *h);
static void control_publish(volatile u32 *h);
#include "persist.h"
#include "menu_dial.h"
#include "menu_recipes.h"
/* Before control.h, whose GRKIT_CONTROL_GOODBYE_CHECK checks the file. */
#include "goodbye.h"
#include "control.h"
#include "menu_section.h"
#include "menu_tab.h"
#include "menu_about.h"
#include "focus.h"
#include "snap_dial.h"
#include "distance.h"
/* Whether the simple information of the live view shows the battery icon as
   the full information does (runtime/menu.S: menu_battery_mode). */
A32_ENTRY u32 menu_battery_simple(void) { return battery_simple(menu_header()); }
/* The shooting screen: the framing component calls this entry, whose
   address INSTALL writes (SERVICES_CORE_VIEWFINDER), in the App task with
   an event (runtime/services.h): the first shooting screen after INSTALL,
   where the mode dial starts (runtime/mode_dial.h) and the shutdown
   picture is checked (runtime/goodbye.h). */
A32_ENTRY void menu_viewfinder(u32 event) {
    volatile u32 *h=menu_header();
    if(!h[GRKIT_HOST_SERVICES/4]) return;
    if(event==VIEWFINDER_READY) {
        /* No controller change shows the first shooting screen. */
        volatile u32 *current=services_word(h,SERVICES_MENU+MENU_ROWS_CURRENT);
        if(!current[0]) current[0]=SHOOTING_CONTROLLER;
        persist_ready(h);
        dial_ready(h);
        goodbye_ready(h);
        focus_sync(h);
    }
}
/* The App task dispatches its expired timers (menu.S: menu_timer_dispatch)
   in each start: on the shooting screen, in playback, and in the standby of
   a Bluetooth start, where no shooting screen shows. A dispatch copies the
   count of setting changes into the mailbox of the Wi-Fi service, and starts
   the poll of the saved state and of that mailbox (runtime/persist.h) only
   when it has work; the poll then runs on its own timer while the work
   lasts. It also copies whether the Wi-Fi access point is on
   (GRKIT_HOST_WLAN), with which the resident loader starts and stops the
   service, and applies the focus settings (runtime/focus.h: focus_sync). */
A32_ENTRY void menu_timers_due(void) {
    volatile u32 *h=menu_header();
    u32 wlan=MENU_WLAN_ON() ? 1U : 0U;
    if(h[GRKIT_HOST_WLAN/4]!=wlan) {
        h[GRKIT_HOST_WLAN/4]=wlan;
        if(!wlan && h[GRKIT_HOST_SERVICES/4]) wireless_lan_ends(h);
    }
    if(h[GRKIT_HOST_SERVICES/4]) persist_due(h);
    focus_sync(h);
}
/* The text descriptor for `view` and text ID `id`, or 0 for the native text.
   Bit 0 selects the font of the menu language. GRKit gives the texts of one
   screen, which the last controller change selects (MENU_ROWS_CURRENT): the
   camera information page shows About GRKit, the borrowed submenu and its
   value pages show a settings page, and another screen can show the rows of
   the GRKit tab. So the screens can use the same text IDs: the rows of
   the GRKit tab use those of the borrowed rows (MENU_ROW_LABEL_TEXT).
   The Snap focus distances show in feet on each screen (distance_text). */
static u32 develop_keep_titled(volatile u32 *h);
#ifdef DEVELOP_TONE_LIST
static u32 develop_text(volatile u32 *h,u32 view,u32 id);
#else
#define develop_text(h,view,id) 0U
#endif
A32_ENTRY u32 menu_text_override(u32 view,u32 id) {
    volatile u32 *h=menu_header();
    u32 title=menu_parameter_title(view);
    if(title) return title;
#ifdef PARAMETER_KEEP_TITLE_TEXT
    /* The page of a monochrome effect names its Filter Effect row Keep
       Color. */
    if(id==PARAMETER_KEEP_TITLE_TEXT && (keep_page_record(menu_parameter_session()) || develop_keep_titled(h))) {
        volatile u32 *at=parameter_title(h)+4;
        descriptor(at,text(h,TEXT_KEEP_COLOR));
        return (u32)at|1U;
    }
#endif
    title=distance_text(h,id);
    if(title) return title;
    title=develop_text(h,view,id);
    if(title) return title;
    title=ui_text_override(h,view,id);
    if(title) return title;
    if(h[GRKIT_HOST_SERVICES/4]) {
        u32 current=services_word(h,SERVICES_MENU+MENU_ROWS_CURRENT)[0];
        title=wireless_option_text(h,id);
        if(title) return title;
        if(current==INFO_CONTROLLER) return info_text(h,id);
        if(settings_shows(current)) return settings_text(h,view,id);
        return menu_rows_text(h,view,id);
    }
    return settings_text(h,view,id);
}
/* Fn on a root row or a module page with settings opens the native
   settings page where the target has one. The page returns to where it
   opened (menu_refresh). */
/* The module whose settings Fn opens at the cursor, or MODULE_TOTAL: Fn on
   a root row or on a module page. */
static u32 settings_target(volatile u32 *h,u32 controller) {
    u32 module, level=h[GRKIT_HOST_MENU_LEVEL/4];
    const MenuPage *page;
    if(ADJ_MOVIE(controller)==1) return MODULE_TOTAL;
    if(level==MENU_ROOT) module=root_module(h,h[GRKIT_HOST_MENU_CURSOR/4]);
    else if(level==MENU_MODULE) module=h[GRKIT_HOST_MODULE/4];
    else return MODULE_TOTAL;
    page=menu_page(h,module);
    if(level==MENU_MODULE && page==&group_module) {
        module=group_child(h,h[GRKIT_HOST_MENU_CURSOR/4]);
        if(module>=module_pages(h)) return MODULE_TOTAL;
        page=menu_page(h,module);
    }
    if(!page->settings) return MODULE_TOTAL;
    /* A page with one settings row has it in MENU only: it is the page. */
    if(page->settings==choice_settings && !choice_direct(h) && PAGE_WORD(CHOICE_ENTRY(h)[0],PAGE_SETTING_ROWS)<2) return MODULE_TOTAL;
    return module;
}
/* The Fn setting of the highlighted row of a choice page (ABI 2.5), or
   PAGE_NO_FN. Fn turns it only in the still context, and only when it has
   two values or more. */
static u32 fn_setting(volatile u32 *h,u32 controller) {
    u32 module=h[GRKIT_HOST_MODULE/4], handle;
    if(h[GRKIT_HOST_MENU_LEVEL/4]!=MENU_MODULE || module>=module_pages(h) || ADJ_MOVIE(controller)==1) return PAGE_NO_FN;
    menu_page(h,module);
    handle=choice_fn_setting(h,h[GRKIT_HOST_MENU_CURSOR/4]);
    return handle!=PAGE_NO_FN && setting_limit(h,handle)>=2 ? handle : PAGE_NO_FN;
}
/* Fn on a row with an Fn setting: the setting takes its next value, and 0
   after the last one. ADJ stays on the row, and the live view redraws with
   the new value. */
static u32 fn_step(volatile u32 *h,u32 controller) {
    u32 handle=fn_setting(h,controller), values, value;
    if(handle==PAGE_NO_FN) return 0;
    values=setting_limit(h,handle);
    value=setting_value(h,handle)+1;
    setting_store(h,handle,value<values ? value : 0);
    MENU_PREVIEW_INVALIDATE(WORD(controller,ADJ_CANVAS));
    return 1;
}
static u32 open_settings(u32 controller) {
    volatile u32 *h=menu_header();
    u32 module=settings_target(h,controller), root=h[GRKIT_HOST_MENU_LEVEL/4]==MENU_ROOT;
    if(module==MODULE_TOTAL) return 0;
    leave(controller);
    settings_start(h,module);
    h[GRKIT_HOST_RETURN/4]=RETURN_OPENING|(root ? RETURN_ROOT : 0);
    CALL3(FW_CHANGE_CONTROLLER)(controller,SETTINGS_SUBMENU,0x2000000);
    return 1;
}
/* A settings entry has no intermediate choice page. */
static u32 direct_settings_root(volatile u32 *h) {
    u32 module;
    if(h[GRKIT_HOST_MENU_LEVEL/4]!=MENU_ROOT) return 0;
    module=current_index(h);
    if(module>=module_pages(h)) return 0;
    menu_page(h,module);
    return choice_direct(h);
}
static u32 group_settings_row(volatile u32 *h) {
    return h[GRKIT_HOST_MENU_LEVEL/4]==MENU_MODULE && current_module(h)==&group_module;
}
static u32 direct_settings_event(volatile u32 *h,u32 kind) {
    return (kind==EV_RIGHT || (kind==EV_CONFIRM && !after_adj_press(h))) && direct_settings_root(h);
}
/* Whether OK on the highlighted row keeps ADJ open (MenuPage::stays). An
   ADJ press closes ADJ still. */
static u32 row_stays(volatile u32 *h) {
    const MenuPage *page;
    if(h[GRKIT_HOST_MENU_LEVEL/4]!=MENU_MODULE || after_adj_press(h)) return 0;
    page=current_module(h);
    return page->stays && page->stays(h,h[GRKIT_HOST_MENU_CURSOR/4]);
}
/* Whether OK on a page that would close ADJ returns one level up instead: to
   the GRKit list, or to the row of the group. The GRKit entry has one or two
   levels more than a native entry, so a close after each value would start
   each further change from the toolbar again. The page of an entry of a
   module has no list behind it and closes, as a native entry does. An ADJ
   press still closes, for a quick single change. */
static u32 confirm_returns(volatile u32 *h,u32 controller) {
    u32 pinned=pin_page(controller);
    return h[GRKIT_HOST_MENU_LEVEL/4]==MENU_MODULE && !after_adj_press(h) &&
           !(pinned<MODULE_TOTAL && h[GRKIT_HOST_MODULE/4]==pinned);
}
/* Confirm the current selection and return whether ADJ should close.
   Group OK toggles a child in place; an ADJ press only closes its list. An
   ADJ press on a page of actions does what an ADJ exit does (exit_commit):
   only OK acts on a row. */
static void exit_commit(volatile u32 *h);
static u32 confirm_selection(volatile u32 *h) {
    u32 page=h[GRKIT_HOST_MENU_LEVEL/4]==MENU_MODULE, group=group_settings_row(h), adj=after_adj_press(h);
    u32 close=page && h[GRKIT_HOST_MODULE/4]!=MANAGE_MODULE && !group;
    if(adj) close=1;
    if(adj && page && current_module(h)->flags&MENU_PAGE_ACTIONS) { exit_commit(h); return close; }
    if((page || !close) && !(group && close)) menu_confirm(h);
    return close;
}
/* Open the native parameter page, as the native ADJ Image Control slot does
   for event 0x1b with argument 2. Refresh the model snapshot first: a cancel
   restores its type persistently. */
static u32 open_parameters(u32 controller) {
    volatile u32 *h=menu_header();
    u32 page=tone_movie(h) ? IC_MOVIE_PARAMETERS_CONTROLLER : IC_PARAMETERS_CONTROLLER;
    if(!parameters_row(h)) return 0;
    /* leave() clears the level, so read it first. */
    u32 root=h[GRKIT_HOST_MENU_LEVEL/4]==MENU_ROOT ? RETURN_ROOT : 0;
    CALL1(FW_ADJ_SNAPSHOT)(controller);
    /* The page edits the adjustments of the committed effect. Bit 0 marks a
       page that has not started yet. */
    h[GRKIT_HOST_PARAMETERS/4]=h[GRKIT_HOST_ACTIVE/4]|1U;
    leave(controller);
    /* The page returns to ADJ (0x2000000) with the native Image Control slot
       focused, where OK would confirm Standard. Come back to GRKit instead. */
    h[GRKIT_HOST_RETURN/4]=RETURN_OPENING|root;
    CALL3(FW_CHANGE_CONTROLLER)(controller,page,0x2000000);
    return 1;
}
/* A page keeps its highlighted row when ADJ leaves it for another entry or
   exits: Left, Right, a touch on another entry, or an exit that GRKit did not
   start, such as a half-press of the shutter. A native ADJ writes the value
   under its cursor at each step, so it keeps that value in the same cases.
   OK commits and returns (confirm_returns); only MENU leaves a page without
   a commit, as the one way back on GRKit's own levels. The Modules page
   opens settings on OK, so it commits nothing. The GRKit switch and group
   toggles commit only on OK or a touch: leaving their pages must not change
   an Enable setting. A page of actions acts only on OK, and can keep the
   row that it previews (MenuPage::exit), as the camera recipes do. */
static void exit_commit(volatile u32 *h) {
    u32 module=h[GRKIT_HOST_MODULE/4];
    const MenuPage *page;
    if(h[GRKIT_HOST_MENU_LEVEL/4]!=MENU_MODULE || module==MANAGE_MODULE || module==SWITCH_MODULE) return;
    page=menu_page(h,module);
    if(page->flags&MENU_PAGE_ACTIONS) { if(page->exit) page->exit(h); }
    else if(page!=&group_module) menu_confirm(h);
}
/* Select native slot `slot` from GRKit. */
static void native_slot(u32 controller,u32 slot) {
    u32 pages[MANAGE_PINS];
    leave(controller);
    if(BYTE(controller,ADJ_SLOT)!=slot) CALL2(FW_ADJ_SELECT_SLOT)(controller,slot);
    native_focus(controller);
    /* The native entry shows its own title. */
    title_fit(controller,pins(menu_header(),pages));
}
/* A touch on a native entry. */
A32_ENTRY void menu_native_touch(u32 controller,u32 slot) {
    if(private_mode(controller)) exit_commit(menu_header());
    native_slot(controller,slot);
}
A32_ENTRY void menu_exit(u32 controller) {
    volatile u32 *h=menu_header();
    u32 in_grkit=private_mode(controller);
    /* The entry that showed: MENU on its page left it before the exit. */
    u32 pin=h[GRKIT_HOST_SERVICES/4] ? pin_word(h,MENU_ROWS_PIN)[0] : 0;
    /* ADJ that closes for a change of the Wi-Fi service stores no
       highlighted row (runtime/control.h: control_blocked). */
    if(in_grkit) { if(!menu_closing(h)) exit_commit(h); }
    else if(h[GRKIT_HOST_ACTIVE/4] && h[GRKIT_HOST_SERVICES/4] &&
            native_ic_chosen(h[GRKIT_HOST_ADJ_IC_TYPE/4],MENU_NATIVE_IC_TYPE(),
                             CALL2(FW_ADJ_SLOT_TYPE)(controller,BYTE(controller,ADJ_SLOT))==ADJ_IC_SLOT_TYPE,
                             services_word(h,SERVICES_MENU+MENU_ROWS_CURRENT)[0]==SHOOTING_CONTROLLER))
        native_ic_selected(h);
    /* A box of the UI service closes with ADJ, and a native screen that
       waits to open does not open. */
    ui_close(h);
    ui_native_cancel(h);
    leave(controller);
    h[GRKIT_HOST_BACK_PENDING/4]=0;
    h[GRKIT_HOST_PREVIEW/4]=0;
    h[GRKIT_HOST_FRAME_PREVIEW/4]=0;
    /* The next ADJ returns to the parameter page's GRKit page, opens on
       GRKit, or opens as native ADJ does (exit_return). CORE.ADJ keeps the
       sticky preference across power-off; a transient return to the
       parameter page does not change it. */
    h[GRKIT_HOST_RETURN/4]=exit_return(h[GRKIT_HOST_RETURN/4],in_grkit);
    if(RETURN_STATE(h[GRKIT_HOST_RETURN/4])!=RETURN_PARAMETERS &&
       h[GRKIT_HOST_RETURN/4]!=RETURN_POWERON) {
        u32 open=h[GRKIT_HOST_RETURN/4]==RETURN_GRKIT ? (pin ? 1U+pin : 1U) : 0U;
        if(h[GRKIT_HOST_ADJ_OPEN/4]!=open) {
            h[GRKIT_HOST_ADJ_OPEN/4]=open;
            GRKIT_STATE_CHANGED(h);
        }
        if(h[GRKIT_HOST_PARAMETERS/4]&1U) h[GRKIT_HOST_PARAMETERS/4]=0;
    }
    parameter_title(h)[0]=0;
    menu_exit_original(controller);
    if(menu_header()[GRKIT_HOST_TOOLBAR_OWNER/4]==controller) {
        toolbar_visible(menu_header()[GRKIT_HOST_TOOLBAR_WIDGET/4],0);
        pin_cells(menu_header(),controller,0);
        toolbar_layout(controller,0,0);
        title_fit(controller,0);
    }
    h[GRKIT_HOST_MENU_MOVIE/4]=0;
    menu_closed(menu_header());
}
A32_ENTRY u32 menu_destroy(u32 controller) {
    volatile u32 *h=menu_header();
    u32 widget=0, result, cells[MANAGE_PINS]={0}, k;
    ui_close(h);
    ui_native_cancel(h);
    if(h[GRKIT_HOST_TOOLBAR_OWNER/4]==controller) {
        widget=h[GRKIT_HOST_TOOLBAR_WIDGET/4];
        h[GRKIT_HOST_TOOLBAR_WIDGET/4]=0;
        h[GRKIT_HOST_TOOLBAR_OWNER/4]=0;
        /* The root clears its child vector without deleting its children. */
        CALL2(WORD(WORD(widget,0),0x2c))(widget,0);
        CALL2(FW_VIEW_SET_PARENT)(widget+0xf0,0);
        /* The cells of the entries of modules go with it. */
        for(k=0;h[GRKIT_HOST_SERVICES/4] && k<MANAGE_PINS;++k) {
            cells[k]=pin_word(h,MENU_ROWS_PIN_WIDGETS+4*k)[0];
            pin_word(h,MENU_ROWS_PIN_WIDGETS+4*k)[0]=0;
            if(!cells[k]) continue;
            CALL2(WORD(WORD(cells[k],0),0x2c))(cells[k],0);
            CALL2(FW_VIEW_SET_PARENT)(cells[k]+0xf0,0);
        }
    }
    if(h[GRKIT_HOST_MENU_CONTROLLER/4]==controller) {
        /* A destroy without an exit keeps the highlighted row too, unless
           ADJ closes for a change of the Wi-Fi service. */
        if(!menu_closing(h)) exit_commit(h);
        h[GRKIT_HOST_MENU_CONTROLLER/4]=0; h[GRKIT_HOST_MENU_LEVEL/4]=0;
    }
    h[GRKIT_HOST_MENU_MOVIE/4]=0;
    menu_closed(h);
    recipe_preview_show(h,RECIPE_NONE);
    h[GRKIT_HOST_PREVIEW/4]=0;
    h[GRKIT_HOST_FRAME_PREVIEW/4]=0;
    h[GRKIT_HOST_FRAME_PREVIEW_ADJ/4]=0;
    result=menu_destroy_original(controller);
    if(widget) toolbar_destroy(widget);
    for(k=0;k<MANAGE_PINS;++k) if(cells[k]) toolbar_destroy(cells[k]);
    return result;
}
A32_ENTRY void menu_changed(u32 controller) {
    volatile u32 *h=menu_header();
    /* Restoration sets the level to native before rebuilding the list. */
    if(h[GRKIT_HOST_MENU_REBUILDING/4]) return;
    if(private_mode(controller)) {
        u32 view=WORD(controller,ADJ_LIST);
        u32 next=list_start(h,view)+CALL1(FW_LIST_CURSOR)(view);
        if(next<count(h) && next!=h[GRKIT_HOST_MENU_CURSOR/4]) { h[GRKIT_HOST_MENU_CURSOR/4]=next; highlight(h); render(controller); }
        return;
    }
    menu_changed_original(controller);
}
/* The native ADJ writes the value under the list cursor to the setting of its
   slot: on a cursor change, a slot change, and a touch on a row. A GRKit page
   shows its own rows in that list, so it must not write the setting of the
   native slot that was selected before GRKit. On a GRKit page only a touch on
   a row reaches here: menu_changed does not run the native change, and a slot
   change leaves the page first. The touch selects the row as OK does, and ADJ
   stays open, as after a touch on a native row. */
A32_ENTRY void menu_apply(u32 controller) {
    volatile u32 *h=menu_header();
    if(!private_mode(controller)) { menu_apply_original(controller); return; }
    if(ui_modal(h)) return;
    if(update_ask_adj(h,controller)) return;
    if(direct_settings_root(h) && open_settings(controller)) return;
    menu_confirm(h);
    render(controller);
}
/* ADJ updates the exposure box of some slot types (ISO Setting) every 50 ms
   while their slot is selected. On a GRKit page the type of no slot shows,
   so the update hides the box and draws nothing. */
A32_ENTRY u32 menu_tick_type(u32 controller,u32 slot) {
    return private_mode(controller) ? 0 : CALL2(FW_ADJ_SLOT_TYPE)(controller,slot);
}
A32_ENTRY u32 menu_event(u32 controller,const u16 *event) {
    volatile u32 *h=menu_header();
    u32 kind=*event, back;
    h[GRKIT_HOST_MENU_EVENT_RING/4+(h[GRKIT_HOST_MENU_EVENTS/4]&(GRKIT_HOST_MENU_EVENT_RING_WORDS-1))]=kind | ((kind==EV_FN || kind==EV_SWITCH || kind==EV_SWITCH_END) ? ((u32)*(u8 *)WORD((u32)event,4)<<16) :
        kind==EV_TOUCH ? (u32)BYTE(WORD((u32)event,4),0x50)<<16 : 0);
    ++h[GRKIT_HOST_MENU_EVENTS/4];
    menu_mode(h,controller);
    /* The request that closes ADJ for the Wi-Fi service is no OK of GRKit. */
    if(kind==EV_OK_REQUEST && menu_closing(h)) return 0;
    /* An ADJ that opened before INSTALL drew its slots without GRKit: the
       first event after INSTALL refreshes it. */
    if(h[GRKIT_HOST_SERVICES/4] && !services_word(h,SERVICES_MENU+MENU_ROWS_ADJ)[0]) {
        services_word(h,SERVICES_MENU+MENU_ROWS_ADJ)[0]=1;
        if(!private_mode(controller)) CALL1(FW_ADJ_REFRESH)(controller);
    }
    if(kind==EV_SWITCH && !menu_press(BYTE(WORD((u32)event,4),0),WORD(WORD((u32)event,4),4))) return 0;
    back=back_event(h,kind,private_mode(controller));
    if(back==2) return 0;
    /* A message, a confirm, or a progress box takes each key. */
    if(private_mode(controller) && ui_modal(h)) {
        u32 waiting=update_waiting(h);
        ui_event(h,kind,back==1);
        /* Execute on the confirm of an update closes ADJ, as OK on a row
           that closes it does. */
        if(waiting && kind==EV_CONFIRM && h[GRKIT_HOST_UPDATE/4]==GRKIT_UPDATE_CONFIRMED) {
            leave(controller);
            h[GRKIT_HOST_RETURN/4]=RETURN_CLOSING;
            return menu_event_original(controller,event);
        }
        return 0;
    }
    if(back==1) {
        /* The page of an entry of a module has no root behind it: MENU
           there closes ADJ, as on a native entry. A child of a group still
           returns to the group. */
        u32 pinned=pin_page(controller);
        if(!(pinned<MODULE_TOTAL && h[GRKIT_HOST_MODULE/4]==pinned) && menu_back(h)) { render(controller); return 0; }
        /* MENU on the root closes ADJ, as on a native entry: the restored
           native list gets this switch event and the confirm after it. */
        h[GRKIT_HOST_BACK_PENDING/4]=0;
        leave(controller);
        h[GRKIT_HOST_RETURN/4]=RETURN_CLOSING;
        return menu_event_original(controller,event);
    }
#ifdef EV_FN_ACTION
    /* The Fn press that opened a GRKit parameter page also sends its native
       action. The native page must not open for it. */
    if(kind==EV_FN_ACTION && (RETURN_STATE(h[GRKIT_HOST_RETURN/4])==RETURN_OPENING ||
                              RETURN_STATE(h[GRKIT_HOST_RETURN/4])==RETURN_PARAMETERS)) return 0;
#endif
    if(!private_mode(controller)) {
        /* OK or ADJ press on the native Image Control slot confirms a native value.
           Confirming the existing native type can omit its setter entirely. */
        if(kind==EV_CONFIRM && !after_menu_switch(h) &&
           CALL2(FW_ADJ_SLOT_TYPE)(controller,BYTE(controller,ADJ_SLOT))==ADJ_IC_SLOT_TYPE)
            native_ic_selected(h);
        /* Right from the last native entry shows the first entry of a
           module, else GRKit; Left from the first one shows GRKit. */
        if(((kind==EV_RIGHT && BYTE(controller,ADJ_SLOT)==4) ||
            (kind==EV_LEFT && BYTE(controller,ADJ_SLOT)==0))) {
            u32 pages[MANAGE_PINS];
            if(kind==EV_RIGHT && pins(h,pages)) enter_pin(controller,0);
            else enter(controller,kind==EV_RIGHT ? 1 : 2);
            return 0;
        }
        {
            u32 old=BYTE(controller,ADJ_SLOT), pages[MANAGE_PINS];
            u32 result=menu_event_original(controller,event);
            u32 next=BYTE(controller,ADJ_SLOT);
            u32 edge=wrapped_edge(kind,old,next);
            if(edge==1 && pins(h,pages)) enter_pin(controller,0);
            else if(edge) enter(controller,edge);
            else if(next!=old) {
                native_focus(controller);
                /* The native entry shows its own title. */
                title_fit(controller,pins(h,pages));
            }
            return result;
        }
    }
    menu_normalize(h);
    /* Fn on a row of a page that takes it, such as a delete on the page of
       recipes. */
    if(kind==EV_FN && *(u8 *)WORD((u32)event,4)==FN_PRESS_ARG && h[GRKIT_HOST_MENU_LEVEL/4]==MENU_MODULE &&
       current_module(h)->fn && current_module(h)->fn(h,h[GRKIT_HOST_MENU_CURSOR/4])) {
        render(controller);
        return 0;
    }
    /* On an effect row, commit the highlighted row, then adjust its parameters.
       On the root row, adjust the committed effect. Fn on Off does nothing. */
    if(kind==EV_FN && *(u8 *)WORD((u32)event,4)==FN_PRESS_ARG && parameters_row(h)) {
        if(h[GRKIT_HOST_MENU_LEVEL/4]==MENU_MODULE) current_module(h)->apply(h,h[GRKIT_HOST_MENU_CURSOR/4]);
        if(!open_parameters(controller)) render(controller);
        return 0;
    }
    /* Fn on the row of a page value with an Fn setting steps that setting. */
    if(kind==EV_FN && *(u8 *)WORD((u32)event,4)==FN_PRESS_ARG && fn_step(h,controller)) return 0;
    /* Fn elsewhere opens the detail settings of the module, if it has any. */
    if(kind==EV_FN && *(u8 *)WORD((u32)event,4)==FN_PRESS_ARG && open_settings(controller)) return 0;
    /* OK and Right on a settings entry open its native controls. */
    if(direct_settings_event(h,kind) && open_settings(controller)) return 0;
    /* Left and Right otherwise move to the next ADJ entry from the root
       and from a page; a page keeps its highlighted row (exit_commit). MENU
       returns from a page to the root. */
    if(kind==EV_LEFT || kind==EV_RIGHT) {
        u32 edge=h[GRKIT_HOST_MENU_EDGE/4], advance=advance_from_private(kind,edge), pages[MANAGE_PINS];
        u32 n=pins(h,pages), pin=pin_shown(controller);
        exit_commit(h);
        /* The entries of modules sit between the native entries and GRKit:
           Right from the last one shows GRKit, Left from the first one the
           last native entry, and Left from GRKit the last entry of a module.
           The native slot can be any slot when an entry shows (Left from
           GRKit keeps it), so GRKit finds its neighbors as after a touch. */
        if(pin && kind==EV_RIGHT) {
            if(pin<n) enter_pin(controller,pin);
            else enter(controller,3);
            return 0;
        }
        if(pin && pin>1) { enter_pin(controller,pin-2); return 0; }
        if(!pin && kind==EV_LEFT && n) { enter_pin(controller,n-1); return 0; }
        if(pin) {
            u32 i;
            for(i=0;i<5;++i) {
                if(!CALL2(FW_ADJ_SLOT_TYPE)(controller,4-i)) continue;
                native_slot(controller,4-i);
                if(BYTE(controller,ADJ_SLOT)==4-i) break;
            }
            return 0;
        }
        leave(controller);
        if(edge==3) {
            u32 i;
            for(i=0;i<5;++i) {
                u32 slot=kind==EV_LEFT ? 4-i : i;
                if(!CALL2(FW_ADJ_SLOT_TYPE)(controller,slot)) continue;
                native_slot(controller,slot);
                if(BYTE(controller,ADJ_SLOT)==slot) break;
            }
            return 0;
        }
        return advance ? menu_event_original(controller,event) : 0;
    }
    if(kind==EV_UP || kind==EV_DIAL_UP || kind==EV_DOWN || kind==EV_DIAL_DOWN) {
        u32 n=count(h);
        if(kind==EV_UP || kind==EV_DIAL_UP) h[GRKIT_HOST_MENU_CURSOR/4]=h[GRKIT_HOST_MENU_CURSOR/4] ? h[GRKIT_HOST_MENU_CURSOR/4]-1 : n-1;
        else { ++h[GRKIT_HOST_MENU_CURSOR/4]; if(h[GRKIT_HOST_MENU_CURSOR/4]>=n) h[GRKIT_HOST_MENU_CURSOR/4]=0; }
        highlight(h);
        render_step(controller,kind==EV_UP || kind==EV_DIAL_UP ? (u32)-1 : 1); return 0;
    }
    /* Confirm is 0xd8. Press and release events do not activate a profile.
       OK on a root row opens its page. OK on a page row commits it and
       returns to the GRKit list, or to the row of the group (confirm_returns).
       On the page of an entry of a module it closes ADJ, as OK on a native
       value does: the restored native list gets the confirm, as after MENU
       on the root. Group OK opens a child and keeps the list open. An ADJ
       press closes ADJ: on a group without opening a child, on other pages
       after it commits the row, and on a page of actions as an exit does
       (confirm_selection).
       If the commit made a module show a UI box or ask for a native screen,
       ADJ stays open on the page instead (ui_holds_page), as it does for a
       row whose page keeps it open (row_stays). */
    if(kind==EV_CONFIRM && !after_adj_press(h) && update_ask_adj(h,controller)) return 0;
    if(kind==EV_CONFIRM) {
        u32 stays=row_stays(h), returns=confirm_returns(h,controller), close=confirm_selection(h);
        if(close && (stays || ui_holds_page(h))) close=0;
        else if(close && returns && menu_back(h)) close=0;
        if(close) {
            leave(controller);
            h[GRKIT_HOST_RETURN/4]=RETURN_CLOSING;
            return menu_event_original(controller,event);
        }
        render(controller); return 0;
    }
    /* Ordinary touch notifications must not dismiss a private page. */
    if(kind==EV_TOUCH && native_action_release(BYTE(WORD((u32)event,4),0x50),BYTE(controller,ADJ_FN_HELD))) {
        leave(controller);
        return menu_event_original(controller,event);
    }
    return 0;
}
/* Playback keeps a non-native Image Control tag as 0x10000 | (tag - 0x100) in
   metadata key 0x25. Return the private icon for a recorded effect code, or 0. */
static u32 playback_icon(volatile u32 *h,u32 value) {
    u32 code=(value+0x100)&0xffff, i;
    if(value>>16!=1 || !(code&0x8000)) return 0;
    for(i=0;i<h[GRKIT_HOST_COUNT/4];++i)
        if(HALF(h[GRKIT_HOST_RECORDS/4]+i*GRKIT_RECORD_SIZE,GRKIT_RECORD_CODE)==code)
            return GRKIT_ICON_EFFECT(i);
    return 0;
}
/* The playback metadata singleton holds key 0x25 at METADATA_TONE. */
u32 menu_playback_private(void) {
    return playback_icon(menu_header(),WORD(CALL0(FW_PLAYBACK_METADATA)(),METADATA_TONE));
}
#include "playback_info.h"
#include "wireless_playback.h"
#include "battery_percent.h"
_Static_assert(GRKIT_ICONS_PER_CHUNK==40 && (GRKIT_HOST_ICON_CHUNKS_WORDS*40)*1639U>>16==GRKIT_HOST_ICON_CHUNKS_WORDS*40/40,
               "The module tile chunk uses slot / 40");
/* IDs stay in transient private widgets and never enter native settings. */
static u32 icon_address(volatile u32 *h,u32 id) {
    u32 index=id-GRKIT_ICON_EFFECT(0), slot=GRKIT_HOST_ICON_TOP-id;
    /* Module tiles follow the effect icons in the chunks. slot * 1639 >> 16
       is slot / 40 for each slot of the chunks. */
    if(id-GRKIT_ICON_MODULE_TILE(0)<GRKIT_MODULE_TILES_MAX) {
        return module_tile_address(h,id);
    }
    if(id-GRKIT_ICON_RECIPE(0)<GRKIT_RECIPE_SLOTS) return recipe_card_address(h,id-GRKIT_ICON_RECIPE(0));
    if(id==GRKIT_ICON_OFF) return h[GRKIT_HOST_OFF_ICON/4] ? h[GRKIT_HOST_OFF_ICON/4] : NATIVE_OFF_ICON();
    /* Host slot s has the ID GRKIT_HOST_ICON_TOP - s. */
    if(slot<GRKIT_HOST_ICON_COUNT) return GRKIT_HOST_ICON(h,slot);
    if(id==GRKIT_ICON_SLIDER_TRACK(0)) return h[GRKIT_HOST_TONING_TRACK/4];
    if(id==GRKIT_ICON_SLIDER_TRACK(1)) return h[GRKIT_HOST_KEEP_TRACK/4];
    if(index>=h[GRKIT_HOST_COUNT/4]) return 0;
    return WORD(h[GRKIT_HOST_RECORDS/4]+index*GRKIT_RECORD_SIZE,GRKIT_RECORD_ICON);
}
A32_ENTRY u32 menu_icon(u32 id) {
    volatile u32 *h=menu_header();
    u32 start=profile_begin(h), icon=icon_address(h,id);
    profile_end(h,start,GRKIT_PROFILE_MENU_ICON);
    return icon;
}

#ifdef DEVELOP_TONE_LIST
/* ---- RAW development: the effects in its Image Control list --------------
   The development applies GRKIT_HOST_DEVELOP (runtime/processing.h): the
   effect that its DNG records, or 1 for native processing. Its Image Control
   list keeps its native rows and lists the effects after them. An effect row
   is the native Standard to the model (the effects are built on Standard),
   with GRKIT_HOST_DEVELOP its record. A native row sets native processing.
   The list applies the highlighted row at once for the preview, and Cancel
   restores the value of the list start. */
#define DEVELOP_NONE 0xffffffffU
static u32 develop_running(void) {
    return (BYTE(FW_DEVELOP_GUARD,0)&1U) && BYTE(FW_DEVELOP_MODEL,DEVELOP_STATE);
}
static u32 develop_effects(volatile u32 *h) {
    return h[GRKIT_HOST_CAPABILITIES/4]&GRKIT_CORE_TONE_BIT ? h[GRKIT_HOST_COUNT/4] : 0;
}
static u32 develop_record(volatile u32 *h,u32 i) { return h[GRKIT_HOST_RECORDS/4]+i*GRKIT_RECORD_SIZE; }
/* The index of the effect of the development, or DEVELOP_NONE. */
static u32 develop_index(volatile u32 *h) {
    u32 record=h[GRKIT_HOST_DEVELOP/4], i;
    if(!develop_running() || record<=1) return DEVELOP_NONE;
    for(i=0;i<develop_effects(h);++i) if(develop_record(h,i)==record) return i;
    return DEVELOP_NONE;
}
static u32 develop_list(u32 controller) { return WORD(controller,CONTROLLER_ID)==DEVELOP_TONE_LIST; }
/* ---- RAW development: its GRKit list ---------------------------------------
   The GRKit row of the development (DEVELOP_TOP_ROWS) opens the Image
   Control list of the development as its GRKit list. A list of the
   development keeps the development as it is, which a MENU page would
   start again from the DNG. The list has these levels:
   - the modules: each module of develop_names that loaded and is on, with
     the icon of its value, as the root of ADJ shows it;
   - the children of a group, with the icon of the value of each;
   - the settings of a page that change the picture (develop_row_shows),
     for a page with two of them or more;
   - the values of one setting. Those of Recipes are Off and the recipes
     that ADJ shows (runtime/develop_recipe.h), and those of Film Look its
     rows in ADJ (runtime/develop_film.h).
   OK on a module or a child shows its settings, or the values of its page
   setting for a page with one such setting. OK on a setting shows its
   values, and OK on a value sets it for the development
   (runtime/develop_settings.h); then the level before the values shows
   again, with the cursor on the setting, child, or module of the values.
   MENU shows the level before without a change, and MENU on the modules
   returns to the development. The level before a child is the children of
   its group, as in ADJ. The rows show only icons; the subtitle names the
   highlighted row. The native OK and MENU of the list return to the
   development (develop_list_next), which opens the list again for the
   next step (menu_develop_top_shown): each step is a native return and a
   native open, as the controller history of the development expects. A
   row gives the Image Control of the model (menu_develop_category_answer),
   and MENU skips the native restore, so the model keeps its values. A value
   row sets its value at once for the preview, as in ADJ. MENU then gives back
   what the development had (runtime/develop_kept.h, and for the rows of
   Film Look runtime/develop_film.h). */
#define DEVELOP_LIST_OFF 0U
#define DEVELOP_LIST_MODULES 1U
/* The children or the settings of module page n: DEVELOP_LIST_PAGE + n. */
#define DEVELOP_LIST_PAGE 0x100U
/* The values of settings row r of module page n:
   DEVELOP_LIST_VALUES + (r << 8) + n. */
#define DEVELOP_LIST_VALUES 0x1000U
_Static_assert(GRKIT_MODULE_PAGES_MAX<=0x100U && SETTING_ROWS<=0x10U,
    "A state of the GRKit list holds a page slot and a settings row");
/* DEVELOP_COPY_CANCEL: 1 after MENU on the list, DEVELOP_STEP while the
   development opens the list again (menu_develop_top_shown). */
#define DEVELOP_STEP 2U
/* A byte of RawDevelopmentModel. */
#ifndef DEVELOP_FIELD
#define DEVELOP_FIELD(at) BYTE(FW_DEVELOP_MODEL,(at))
#endif
#define DEVELOP_NAMES 7U
static const char develop_names[DEVELOP_NAMES][9]={"RECIPES","FILMLOOK","GRAIN","DUST","GLOW","BORDER","DATE"};
_Static_assert(DEVELOP_NAMES<=DEVELOP_COPY_MODULE_BYTES,"a byte for each module of the list");
static volatile u32 *develop_word(volatile u32 *h,u32 at) { return services_word(h,SERVICES_DEVELOP+at); }
static u32 develop_state(volatile u32 *h) {
    return h[GRKIT_HOST_SERVICES/4] ? develop_word(h,DEVELOP_COPY_LIST)[0] : DEVELOP_LIST_OFF;
}
/* The level of the list (DEVELOP_LIST_MODULES, DEVELOP_LIST_PAGE, or
   DEVELOP_LIST_VALUES), with its page slot and its settings row. A slot
   past the module pages shows the modules. */
static u32 develop_view(volatile u32 *h,u32 *slot,u32 *setting) {
    u32 state=develop_state(h), level=state>=DEVELOP_LIST_VALUES ? DEVELOP_LIST_VALUES :
        state>=DEVELOP_LIST_PAGE ? DEVELOP_LIST_PAGE : DEVELOP_LIST_MODULES;
    *slot=state&0xffU;
    *setting=level==DEVELOP_LIST_VALUES ? (state-DEVELOP_LIST_VALUES)>>8 : 0;
    if(*slot>=module_pages(h) || *setting>=SETTING_ROWS-1U) return DEVELOP_LIST_MODULES;
    return level;
}
static u32 develop_grkit(volatile u32 *h,u32 controller) {
    return develop_list(controller) && develop_state(h)!=DEVELOP_LIST_OFF;
}
static u32 develop_rows(volatile u32 *h) { return develop_word(h,DEVELOP_COPY_ROWS)[0]; }
static u32 develop_module(volatile u32 *h,u32 row) {
    return develop_word(h,DEVELOP_COPY_MODULES+(row&4U))[0]>>(8U*(row&3U))&0xffU;
}
/* Whether the file name of listed module `module` is `name`. */
static u32 develop_named(volatile u32 *h,u32 module,const char *name) {
    const volatile u16 *file=(const volatile u16 *)MANAGE_MAP(manage_entry(h,module)+MANAGE_NAME);
    u32 i;
    for(i=0;i<MANAGE_NAME_UNITS;++i) {
        if(file[i]!=(u8)name[i]) return 0;
        if(!name[i]) return 1;
    }
    return 0;
}
static void develop_refresh(volatile u32 *h) {
    u32 modules[DEVELOP_COPY_MODULE_BYTES/4U], n=0, k, m;
    modules[0]=modules[1]=0;
    for(k=0;k<DEVELOP_NAMES;++k)
        for(m=0;m<manage_count(h) && m<0x100U;++m)
            if(develop_named(h,m,develop_names[k])) {
                if(manage_status(h,m)==MANAGE_LOADED && !manage_halted(h,m) && listed_page(h,m)<module_pages(h)) {
                    modules[n>>2]|=m<<(8U*(n&3U));
                    ++n;
                }
                break;
            }
    develop_word(h,DEVELOP_COPY_MODULES)[0]=modules[0];
    develop_word(h,DEVELOP_COPY_MODULES)[1]=modules[1];
    develop_word(h,DEVELOP_COPY_ROWS)[0]=n;
}
/* The page that the list shows: the module page of a row of the modules,
   or that of the children, the settings, or the values. The page code
   reads the selection of ADJ, which develop_page_end gives back. Past the
   modules, a settings page shows as in ADJ (runtime/modules.h: open_page).
   The modules show the icon of the root of ADJ. */
typedef struct { u32 level, module, choice; } DevelopPage;
static const MenuPage *develop_page(volatile u32 *h,u32 slot,u32 level,DevelopPage *saved) {
    saved->level=h[GRKIT_HOST_MENU_LEVEL/4];
    saved->module=h[GRKIT_HOST_MODULE/4];
    saved->choice=h[GRKIT_HOST_MODULE_CHOICE/4];
    h[GRKIT_HOST_MENU_LEVEL/4]=level;
    h[GRKIT_HOST_MODULE/4]=slot;
    return level==MENU_MODULE ? open_page(h,slot) : menu_page(h,slot);
}
static void develop_page_end(volatile u32 *h,const DevelopPage *saved) {
    h[GRKIT_HOST_MENU_LEVEL/4]=saved->level;
    h[GRKIT_HOST_MODULE/4]=saved->module;
    h[GRKIT_HOST_MODULE_CHOICE/4]=saved->choice;
}
/* The Recipes page lists its rows in ADJ with Undo before them and Save
   after them. The list of the development shows only Off and the recipes:
   its row k is row develop_page_row of the page. */
static u32 develop_page_row(volatile u32 *h,const MenuPage *page,u32 k) {
    return page==&recipe_module ? k+recipe_off_row(h) : k;
}
/* The values of a page setting can have no row for the value that the
   development has: settings that match no recipe, a look or a value that is
   off in ADJ. The list then shows that value as its own first row, so that
   OK on the row that it opens on changes nothing: 1 + the record index of
   the look, or 1 + the value, or 1 for the recipes, else 0 (develop_go). The
   rows of the page follow it. */
static u32 develop_own(volatile u32 *h) { return develop_word(h,DEVELOP_COPY_OWN)[0]; }
#define DEVELOP_OWN_ROWS(h) (develop_own(h) ? 1U : 0U)
/* The icon of Recipes in the modules: the recipe of the development, else
   the tile of the module, as the root of ADJ shows the recipe of the
   shooting settings. */
static u32 develop_recipe_icon(volatile u32 *h) {
    u32 n=develop_word(h,DEVELOP_COPY_RECIPE)[0];
    return n>1U ? GRKIT_ICON_RECIPE(recipe_shown_at(h,n-2U)) : choice_tile(h,RECIPE_TILE_MODULE);
}
/* The icon of Film Look in the modules: the effect of the development, else
   tile 0 of the module. */
static u32 develop_film_icon(volatile u32 *h) {
    u32 i=develop_index(h);
    return i!=DEVELOP_NONE ? GRKIT_ICON_EFFECT(i) : choice_off_tile(h);
}
static u32 develop_slot(volatile u32 *h,u32 row) { return listed_page(h,develop_module(h,row)); }
/* Whether settings row `row` of the page that menu_page selected changes
   the picture, and so shows in the list. The first row, the page setting,
   always shows. A later row shows if the development copies its setting,
   as setting_store then changes the copy and not the shooting setting
   (runtime/setting_store.h), and if it is no switch of a viewfinder icon:
   a condition of an indicator that is not the setting of the icon of that
   indicator (runtime/viewfinder_indicators.h), as the ICON setting of
   Grain. The indicator of a module that a soft Off stopped shows no icon,
   so it switches none. INSTALL gives the conditions and the icons absolute
   handles (runtime/install_modules.h). It reads each indicator, so only a
   step of the list reads it (develop_mask), never a text or icon hook. */
static u32 develop_row_shows(volatile u32 *h,u32 row) {
    u32 handle, i, c, address, count, conditions, icon;
    if(!row) return 1;
    handle=choice_row_handle(h,row);
    if(!develop_copy_setting(h,handle)) return 0;
    for(i=0;i<viewfinder_indicators(h);++i) {
        address=INDICATOR_ENTRY(h,i)[0];
        if(!address || services_suspended(h,address) || INDICATOR_WORD(address,0)<GRM_INDICATOR) continue;
        count=INDICATOR_WORD(address,GRM_INDICATOR_CONDITION_COUNT_AT);
        conditions=INDICATOR_WORD(address,GRM_INDICATOR_CONDITIONS_AT);
        icon=INDICATOR_WORD(address,GRM_INDICATOR_ICON_AT);
        if(count>GRM_CONDITIONS_MAX || !conditions) continue;
        if(icon && MODULE_ICON_WORD(icon,0)>=MODULE_ICON_SIZE && MODULE_ICON_WORD(icon,MODULE_ICON_SETTING)==handle) continue;
        for(c=0;c<count;++c)
            if(INDICATOR_WORD(conditions+c*GRM_CONDITION,GRM_CONDITION_SETTING_AT)==handle) return 0;
    }
    return 1;
}
/* The settings rows of the selected page `page` that show
   (develop_row_shows), a bit each. The rows are those that INSTALL kept, as
   MENU counts them (runtime/menu_listed.h: listed_base). A page without
   native settings has its page setting only. */
static u32 develop_mask(volatile u32 *h,const MenuPage *page) {
    u32 n=page->settings==choice_settings ? PAGE_WORD(CHOICE_ENTRY(h)[0],PAGE_SETTING_ROWS) : 1U, row, mask=0;
    if(n>SETTING_ROWS-1U) n=SETTING_ROWS-1U;
    if(!n) n=1;
    for(row=0;row<n;++row) if(develop_row_shows(h,row)) mask|=1U<<row;
    return mask;
}
static u32 develop_count(u32 mask) {
    u32 n=0;
    for(;mask;mask&=mask-1U) ++n;
    return n;
}
/* Of the page of the step that the list shows (DEVELOP_COPY_SHOWN,
   develop_go): the number of the settings rows before row `before` that
   show, and the settings row of list row `k`. */
static u32 develop_shown(volatile u32 *h,u32 before) {
    return develop_count(develop_word(h,DEVELOP_COPY_SHOWN)[0]&((1U<<before)-1U));
}
static u32 develop_setting(volatile u32 *h,u32 k) {
    u32 mask=develop_word(h,DEVELOP_COPY_SHOWN)[0], row;
    for(row=0;row<SETTING_ROWS-1U;++row)
        if(mask>>row&1U && !k--) return row;
    return 0;
}
_Static_assert(SETTING_ROWS<32U && RECIPE_CARD_SLOTS<=32U,
    "DEVELOP_COPY_SHOWN and DEVELOP_COPY_TILES hold a bit for each row");
#define DEVELOP_SHOWN(h) develop_shown((h),SETTING_ROWS-1U)
/* The number of values of settings row `setting` of the selected page:
   the rows of the page for its page setting, which keep the order and the
   options of ADJ, else the values of the settings page
   (runtime/modules.h: choice_settings). */
static u32 develop_values(volatile u32 *h,const MenuPage *page,u32 setting) {
    if(setting) return choice_settings[setting].values(h);
    return DEVELOP_OWN_ROWS(h)+(page==&recipe_module ? recipe_shown_count(h)+1U : page->rows(h));
}
/* The rows of the list. */
static u32 develop_list_rows(volatile u32 *h) {
    u32 slot, setting, level=develop_view(h,&slot,&setting), n;
    const MenuPage *page;
    DevelopPage saved;
    if(level==DEVELOP_LIST_MODULES) return develop_rows(h);
    page=develop_page(h,slot,MENU_MODULE,&saved);
    if(level==DEVELOP_LIST_VALUES) n=develop_values(h,page,setting);
    else n=page==&group_module ? page->rows(h) : DEVELOP_SHOWN(h);
    develop_page_end(h,&saved);
    return n;
}
/* The icon of the own first row of the values (develop_own). */
static u32 develop_own_icon(volatile u32 *h,const MenuPage *page) {
    u32 value=develop_own(h)-1U;
    if(page==&recipe_module) return choice_tile(h,RECIPE_TILE_MODULE);
    if(page==&tone_module) return GRKIT_ICON_EFFECT(value);
    return page==&child_module ? child_value_icon(h,value) : choice_value_icon(h,value);
}
/* The icon of row `row`. A setting shows the icon of its value, and so
   does each value of a setting: the icon of the page for the page setting,
   else the tile of the abbreviation of the value, which the step wrote to
   the card slot of the row (develop_tiles), or tile 0 of the module for a
   row without abbreviations. The page setting shows the icon of its value
   also for a value that the options of the page leave out of ADJ, which
   has no row, as its subtitle shows its text (develop_value_text). Only a
   choice page or a child has settings rows. */
static u32 develop_list_icon(volatile u32 *h,u32 row) {
    u32 slot, setting, level=develop_view(h,&slot,&setting), icon;
    const MenuPage *page;
    DevelopPage saved;
    if(level==DEVELOP_LIST_MODULES) {
        page=develop_page(h,develop_slot(h,row),MENU_ROOT,&saved);
        icon=page==&recipe_module ? develop_recipe_icon(h) : page==&tone_module ? develop_film_icon(h) : page->icon(h,0);
    }
    else {
        page=develop_page(h,slot,MENU_MODULE,&saved);
        if(level==DEVELOP_LIST_PAGE && page!=&group_module) setting=develop_setting(h,row);
        if(setting)
            icon=row<RECIPE_CARD_SLOTS && develop_word(h,DEVELOP_COPY_TILES)[0]>>row&1U ?
                GRKIT_HOST_ICON_TOP-(GRKIT_ICON_SLOT_RECIPE_CARDS+row) : choice_tile(h,0);
        else if(level==DEVELOP_LIST_VALUES)
            icon=row<DEVELOP_OWN_ROWS(h) ? develop_own_icon(h,page) : page->icon(h,develop_page_row(h,page,row-DEVELOP_OWN_ROWS(h)));
        else if(page==&group_module) icon=page->icon(h,row);
        else icon=page==&child_module ? child_value_icon(h,choice_value(h)) : choice_value_icon(h,choice_value(h));
    }
    develop_page_end(h,&saved);
    return icon;
}
static u32 develop_film_row(volatile u32 *h);
/* The row of the page setting for the value that the development has, or
   DEVELOP_NONE when the page has no row for it. */
static u32 develop_value_row(volatile u32 *h,const MenuPage *page) {
    u32 row;
    if(page==&recipe_module) return develop_word(h,DEVELOP_COPY_RECIPE)[0]-1U;
    if(page==&tone_module) return develop_film_row(h);
    row=page->committed(h);
    return choice_row_value(h,row)==choice_value(h) ? row : DEVELOP_NONE;
}
/* The row that the list opens on: on the values, the row of the value. */
static u32 develop_list_current(volatile u32 *h) {
    u32 slot, setting, row;
    const MenuPage *page;
    DevelopPage saved;
    if(develop_view(h,&slot,&setting)!=DEVELOP_LIST_VALUES) return develop_word(h,DEVELOP_COPY_CURSOR)[0];
    page=develop_page(h,slot,MENU_MODULE,&saved);
    if(setting) row=choice_settings[setting].get(h);
    else row=(row=develop_value_row(h,page))==DEVELOP_NONE ? 0 : row+DEVELOP_OWN_ROWS(h);
    develop_page_end(h,&saved);
    return row;
}
/* Whether the list shows the rows of Film Look. */
static u32 develop_film_list(volatile u32 *h) {
    u32 slot, setting, film;
    DevelopPage saved;
    if(develop_view(h,&slot,&setting)!=DEVELOP_LIST_VALUES) return 0;
    film=develop_page(h,slot,MENU_MODULE,&saved)==&tone_module;
    develop_page_end(h,&saved);
    return film;
}
/* The title of the list: the title of the page, or on the values of a
   page with its settings, the label of the setting. */
static const u16 *develop_list_title(volatile u32 *h) {
    u32 slot, setting, level=develop_view(h,&slot,&setting);
    const u16 *title;
    const MenuPage *page;
    DevelopPage saved;
    if(level==DEVELOP_LIST_MODULES) return grkit_title;
    page=develop_page(h,slot,MENU_MODULE,&saved);
    if(level==DEVELOP_LIST_VALUES && DEVELOP_SHOWN(h)>1U) title=choice_settings[setting].label(h);
    else title=page->title(h);
    develop_page_end(h,&saved);
    return title;
}
/* The text of `value` of the page setting of the selected page, also of
   a value that the options of the page leave out of ADJ, which has no row
   (runtime/modules.h: choice_rows). */
static const u16 *develop_value_text(volatile u32 *h,const MenuPage *page,u32 value) {
    return page==&child_module ? choice_row_text(h,0,ROW_VALUES,value) : choice_text(h,PAGE_LABELS,value);
}
/* The text of row `row` of the values of the page setting. */
static const u16 *develop_row_label(volatile u32 *h,const MenuPage *page,u32 row) {
    u32 value=develop_own(h)-1U;
    if(row>=DEVELOP_OWN_ROWS(h)) return page->label(h,develop_page_row(h,page,row-DEVELOP_OWN_ROWS(h)));
    if(page==&recipe_module) return text(h,TEXT_DEVELOP_CURRENT);
    if(page==&tone_module) return (const u16 *)(develop_record(h,value)+GRKIT_RECORD_NAME);
    return develop_value_text(h,page,value);
}
/* The text of the value of module page `page`: the recipe that the
   development matches, or 0 without one, and its look. */
static const u16 *develop_module_text(volatile u32 *h,const MenuPage *page) {
    u32 i;
    if(page==&recipe_module) {
        i=develop_word(h,DEVELOP_COPY_RECIPE)[0];
        return i ? page->label(h,develop_page_row(h,page,i-1U)) : 0;
    }
    if(page!=&tone_module) return develop_value_text(h,page,choice_value(h));
    i=develop_index(h);
    return i!=DEVELOP_NONE ? (const u16 *)(develop_record(h,i)+GRKIT_RECORD_NAME) : text(h,TEXT_OFF);
}
/* Why the recipe of the highlighted row changes nothing on this camera, or
   the first setting that it leaves out, or 0. The name of a recipe says
   itself that its effect is missing (runtime/recipe_page.h: recipe_label). */
static const u16 *develop_recipe_note(volatile u32 *h) {
    u32 result=develop_word(h,DEVELOP_COPY_RESULT)[0], skipped=RECIPE_SKIPPED(result);
    if(result==RECIPE_UNSUPPORTED) return text(h,RECIPE_TEXT_UNSUPPORTED);
    return skipped ? text(h,recipe_skipped_text(&skipped)) : 0;
}
/* The subtitle of the list in the descriptor `at`: the label of the
   highlighted row. A module and a setting show their label and value, as the
   summary of a group (runtime/modules.h: group_summary), and a recipe its
   note (develop_recipe_note), in the value buffer of a
   group, which no page of the development shows. Such a text can be longer
   than descriptor() takes. The length of a descriptor stays below 0x100,
   its flag. */
#define DEVELOP_SUBTITLE_UNITS 0xfeU
static void develop_list_subtitle(volatile u32 *h,volatile u32 *at) {
    u32 slot, setting, level=develop_view(h,&slot,&setting), row=develop_word(h,DEVELOP_COPY_CURSOR)[0], n;
    const u16 *label=no_text, *value=0;
    const MenuPage *page;
    volatile u16 *out=(volatile u16 *)MENU_TEXT(GRKIT_TEXT(h)+GRKIT_TEXT_GROUP_VALUE);
    DevelopPage saved;
    if(level==DEVELOP_LIST_MODULES) {
        if(row>=develop_rows(h)) { descriptor(at,no_text); return; }
        page=develop_page(h,develop_slot(h,row),MENU_MODULE,&saved);
        label=manage_name(h,develop_module(h,row));
        if(page==&group_module) {
            n=group_copy(out,0,label);
            n=group_copy(out,n,text(h,TEXT_SEPARATOR));
            group_join(h,n);
            develop_page_end(h,&saved);
            while(out[n]) ++n;
            at[0]=(n+1)|0x100; at[1]=(u32)out;
            return;
        }
        value=develop_module_text(h,page);
    }
    else page=develop_page(h,slot,MENU_MODULE,&saved);
    if(level==DEVELOP_LIST_VALUES) {
        if(row<develop_values(h,page,setting))
            label=setting ? choice_settings[setting].value_text(h,row) : develop_row_label(h,page,row);
        if(page==&recipe_module) value=develop_recipe_note(h);
    }
    else if(level==DEVELOP_LIST_PAGE && page==&group_module) {
        if(row<page->rows(h)) label=page->label(h,row);
    }
    else if(level==DEVELOP_LIST_PAGE && row<DEVELOP_SHOWN(h)) {
        setting=develop_setting(h,row);
        label=choice_settings[setting].label(h);
        value=setting ? choice_settings[setting].value_text(h,choice_settings[setting].get(h)) :
            develop_value_text(h,page,choice_value(h));
    }
    if(value) {
        n=group_copy(out,0,label);
        n=group_copy(out,n,text(h,TEXT_SEPARATOR));
        n=group_copy(out,n,value);
        if(n>DEVELOP_SUBTITLE_UNITS) n=DEVELOP_SUBTITLE_UNITS;
        out[n]=0;
        develop_page_end(h,&saved);
        at[0]=(n+1)|0x100; at[1]=(u32)out;
        return;
    }
    develop_page_end(h,&saved);
    descriptor(at,label);
}
/* A change from the list (`controller`) to `id`: the return to the
   development, after which the list may open again for its next step
   (develop_list_step). Preview and the parameter page of an effect return
   to the list, which keeps its level and opens on the row that it shows as
   current. A change to another controller, also from these two, ends the
   list. */
static u32 develop_list_step(volatile u32 *h,u32 top);
/* The title view of the list keeps its measured width while its text ID
   stays the same. Each step of the GRKit list, and the Image Control list
   after it, has the same ID, so a longer title was cut to the width of the
   title before it. Clear the text of the view that drew the title, so that
   the title measures the text of the next step. The list keeps its views
   while it is open, so the view is forgotten when the list ends. */
static void develop_title_reset(volatile u32 *h) {
    volatile u32 *view=develop_word(h,DEVELOP_COPY_TITLE_VIEW);
    if(view[0]) CALL3(FW_STRING_VIEW_RESET)(view[0],0,0);
    if(develop_state(h)==DEVELOP_LIST_OFF) view[0]=0;
}
/* MENU on the list skips the restore of the model (menu_develop_restored),
   so the model and its preview stay the same. The Cancel of the list still
   asks for a new preview (DEVELOP_PREVIEW_AGAIN), which only MENU on the
   rows of Film Look, or on another value than the one that the list opened
   on, needs, as it restores the development. */
static u32 develop_previewed(volatile u32 *h);
static void develop_preview_kept(volatile u32 *h) {
#ifdef DEVELOP_PREVIEW_AGAIN
    if(develop_word(h,DEVELOP_COPY_CANCEL)[0]==1U && !develop_film_list(h) && !develop_previewed(h))
        DEVELOP_FIELD(DEVELOP_PREVIEW_AGAIN)=0;
#else
    (void)h;
#endif
}
/* The next controller of the development takes the request for a new preview
   (DEVELOP_PREVIEW_AGAIN). The development shows its rows, and opens the list
   again for the next step, only after that preview, and before it a second
   MENU ends the development. The list too would show its rows only after
   that preview. So the request waits for the list, which asks for the preview
   as after a cursor move, and shows its rows at once (develop_preview_now). */
static void develop_preview_later(volatile u32 *h) {
#ifdef DEVELOP_PREVIEW_AGAIN
    if(develop_state(h)==DEVELOP_LIST_OFF || !DEVELOP_FIELD(DEVELOP_PREVIEW_AGAIN)) return;
    DEVELOP_FIELD(DEVELOP_PREVIEW_AGAIN)=0;
    develop_word(h,DEVELOP_COPY_PREVIEW)[0]=1;
#else
    (void)h;
#endif
}
#if defined(DEVELOP_PREVIEW_AGAIN) && !defined(DEVELOP_LIST_PREVIEW)
#define DEVELOP_LIST_PREVIEW(controller) ((void)CALL1(FW_DEVELOP_LIST_PREVIEW)(controller))
#endif
static void develop_preview_now(volatile u32 *h,u32 controller) {
#ifdef DEVELOP_PREVIEW_AGAIN
    if(develop_state(h)==DEVELOP_LIST_OFF || !develop_word(h,DEVELOP_COPY_PREVIEW)[0]) return;
    develop_word(h,DEVELOP_COPY_PREVIEW)[0]=0;
    DEVELOP_LIST_PREVIEW(controller);
#else
    (void)h;
    (void)controller;
#endif
}
/* The parameter page of the development keeps its title view, which measures
   its text only when the text ID changes. An effect has the title ID of
   Standard, so a longer name was cut to the width of the title before it.
   Clear the title when the page closes. Preview returns to the page, which
   then does not set its title again. */
static void develop_parameters_closed(u32 controller,u32 id) {
    if(controller && id!=DEVELOP_PREVIEW && develop_running() && WORD(controller,CONTROLLER_ID)==DEVELOP_PARAMETER_PAGE)
        MENU_VIEW3(FW_STRING_VIEW_RESET,WORD(controller,DEVELOP_PARAMETER_TITLE),0,0);
}
/* The controllers that the list opens over itself. */
static u32 develop_over_list(u32 id) { return id==DEVELOP_PREVIEW || id==DEVELOP_PARAMETER_PAGE; }
static u32 develop_list_next(volatile u32 *h,u32 controller,u32 id) {
    u32 state=develop_state(h), top;
    develop_parameters_closed(controller,id);
    if(state==DEVELOP_LIST_OFF || !controller) return id;
    if(develop_over_list(WORD(controller,CONTROLLER_ID))) {
        if(id!=DEVELOP_TONE_LIST && !develop_over_list(id)) develop_word(h,DEVELOP_COPY_LIST)[0]=DEVELOP_LIST_OFF;
        return id;
    }
    if(!develop_list(controller)) return id;
    top=develop_word(h,DEVELOP_COPY_TOP)[0];
    if(develop_over_list(id)) develop_word(h,DEVELOP_COPY_CURSOR)[0]=develop_list_current(h);
    else if(id!=top && id!=DEVELOP_TONE_LIST) develop_word(h,DEVELOP_COPY_LIST)[0]=DEVELOP_LIST_OFF;
    else { develop_preview_kept(h); develop_list_step(h,top); develop_preview_later(h); id=top; }
    develop_title_reset(h);
    return id;
}
/* For the step that the list shows: the settings rows of its page that
   show (DEVELOP_COPY_SHOWN), and the tile of each of its rows that has an
   abbreviation, which card slot k holds for row k (DEVELOP_COPY_TILES,
   runtime/recipe_card.h: card_value_id): of each setting of a page, the
   tile of its value, and of the values of a later setting, the tile of
   each. The hooks of the list read them only. A row past the card slots
   shows tile 0. */
static void develop_tiles(volatile u32 *h) {
    u32 slot, setting, level=develop_view(h,&slot,&setting), tiles=0, k, n, row, value;
    const MenuPage *page;
    DevelopPage saved;
    develop_word(h,DEVELOP_COPY_SHOWN)[0]=0;
    if(level!=DEVELOP_LIST_MODULES) {
        page=develop_page(h,slot,MENU_MODULE,&saved);
        if(page!=&group_module) {
            develop_word(h,DEVELOP_COPY_SHOWN)[0]=develop_mask(h,page);
            n=level==DEVELOP_LIST_VALUES ? setting ? develop_values(h,page,setting) : 0 : DEVELOP_SHOWN(h);
            for(k=0;k<n && k<RECIPE_CARD_SLOTS;++k) {
                row=level==DEVELOP_LIST_VALUES ? setting : develop_setting(h,k);
                if(!row) continue;
                value=level==DEVELOP_LIST_VALUES ? settings_row_value(h,row,k) : setting_value(h,choice_row_handle(h,row));
                if(card_value_id(h,k,settings_row_abbreviation(h,row,value))) tiles|=1U<<k;
            }
        }
        develop_page_end(h,&saved);
    }
    develop_word(h,DEVELOP_COPY_TILES)[0]=tiles;
}
static void develop_values_keep(volatile u32 *h);
static u32 develop_value_opened(volatile u32 *h);
static void develop_recipe_find(volatile u32 *h);
/* The own first row of the values that the list shows (develop_own). */
static void develop_own_find(volatile u32 *h) {
    u32 slot, setting, own=0;
    const MenuPage *page;
    DevelopPage saved;
    if(develop_view(h,&slot,&setting)==DEVELOP_LIST_VALUES && !setting) {
        page=develop_page(h,slot,MENU_MODULE,&saved);
        if(develop_value_row(h,page)==DEVELOP_NONE)
            own=1U+(page==&recipe_module ? 0 : page==&tone_module ? develop_index(h) : choice_value(h));
        develop_page_end(h,&saved);
    }
    develop_word(h,DEVELOP_COPY_OWN)[0]=own;
}
/* The next step of the list shows `state`, with the cursor on row
   `cursor`, or on the values on the row of the value. */
static u32 develop_go(volatile u32 *h,u32 state,u32 cursor) {
    develop_word(h,DEVELOP_COPY_LIST)[0]=state;
    develop_word(h,DEVELOP_COPY_RESULT)[0]=0;
    develop_recipe_find(h);
    develop_own_find(h);
    develop_tiles(h);
    develop_word(h,DEVELOP_COPY_CURSOR)[0]=cursor;
    develop_word(h,DEVELOP_COPY_CURSOR)[0]=develop_list_current(h);
    develop_word(h,DEVELOP_COPY_CANCEL)[0]=DEVELOP_STEP;
    develop_values_keep(h);
    return DEVELOP_TONE_LIST;
}
/* The level that OK on module page `slot` shows: the children of a group,
   the settings of a page with two settings or more that show, else the
   values of the page setting. */
static u32 develop_open(volatile u32 *h,u32 slot) {
    DevelopPage saved;
    const MenuPage *page=develop_page(h,slot,MENU_MODULE,&saved);
    u32 state=page==&group_module || develop_count(develop_mask(h,page))>1U ? DEVELOP_LIST_PAGE+slot : DEVELOP_LIST_VALUES+slot;
    develop_page_end(h,&saved);
    return state;
}
/* The level before module page `slot`: the children of its group with the
   cursor on it (runtime/modules.h: group_parent), else the modules with
   the cursor on its module. */
static u32 develop_back(volatile u32 *h,u32 slot) {
    u32 row=0, parent=group_parent(h,slot,&row);
    if(parent<module_pages(h)) return develop_go(h,DEVELOP_LIST_PAGE+parent,row);
    return develop_go(h,DEVELOP_LIST_MODULES,develop_word(h,DEVELOP_COPY_MODULE_ROW)[0]);
}
/* The step of the list after its OK or MENU: DEVELOP_TONE_LIST when the
   list opens again, with DEVELOP_STEP in DEVELOP_COPY_CANCEL, or `top`
   when it ends. */
static void develop_recipe_apply(volatile u32 *h,u32 n);
static void develop_film_apply(volatile u32 *h,u32 row);
/* Set value row `row` of settings row `setting` of the selected page. */
static void develop_value_set(volatile u32 *h,const MenuPage *page,u32 setting,u32 row) {
    if(row>=develop_values(h,page,setting)) return;
    if(setting) { choice_settings[setting].set(h,row); return; }
    if(page==&tone_module) { develop_film_apply(h,row); return; }
    if(row<DEVELOP_OWN_ROWS(h)) return;
    row-=DEVELOP_OWN_ROWS(h);
    if(page==&recipe_module) develop_recipe_apply(h,row+1U);
    else page->apply(h,row);
}
static u32 develop_list_step(volatile u32 *h,u32 top) {
    u32 slot, setting, level=develop_view(h,&slot,&setting), cancel, row, shown, next=DEVELOP_LIST_OFF, child=MODULE_TOTAL;
    const MenuPage *page;
    DevelopPage saved;
    cancel=develop_word(h,DEVELOP_COPY_CANCEL)[0]==1U;
    develop_word(h,DEVELOP_COPY_CANCEL)[0]=0;
    row=develop_word(h,DEVELOP_COPY_CURSOR)[0];
    if(level==DEVELOP_LIST_MODULES) {
        if(cancel || row>=develop_rows(h)) {
            develop_word(h,DEVELOP_COPY_LIST)[0]=DEVELOP_LIST_OFF;
            return top;
        }
        develop_word(h,DEVELOP_COPY_MODULE_ROW)[0]=row;
        return develop_go(h,develop_open(h,develop_slot(h,row)),0);
    }
    page=develop_page(h,slot,MENU_MODULE,&saved);
    shown=DEVELOP_SHOWN(h);
    if(level==DEVELOP_LIST_PAGE) {
        /* OK on a child shows it, and OK on a setting its values. */
        if(!cancel && page==&group_module) child=group_child(h,row);
        else if(!cancel && row<shown) next=DEVELOP_LIST_VALUES+(develop_setting(h,row)<<8)+slot;
        develop_page_end(h,&saved);
        if(child<module_pages(h)) next=develop_open(h,child);
        return next!=DEVELOP_LIST_OFF ? develop_go(h,next,0) : develop_back(h,slot);
    }
    /* OK on a value sets it. On the row that the values opened on it changes
       nothing, and on a recipe that cannot apply the list stays. */
    if(!cancel && !develop_value_opened(h)) {
        develop_value_set(h,page,setting,row);
        if(page==&recipe_module && develop_word(h,DEVELOP_COPY_RESULT)[0]&0xffU) {
            develop_page_end(h,&saved);
            return develop_go(h,develop_state(h),0);
        }
    }
    row=develop_shown(h,setting);
    develop_page_end(h,&saved);
    return shown>1U ? develop_go(h,DEVELOP_LIST_PAGE+slot,row) : develop_back(h,slot);
}
/* A GRKit row of a list of the development: `icon`, no text, no mark. */
static u32 develop_fill(u32 view,u32 icon) {
    static const u8 empty[1]={0};
    if(!CALL2(FW_ROW_CHILD)(view,2)) return DEVELOP_NONE;
    CALL2(FW_ICON_VIEW_SET_ICON)(CALL2(FW_ROW_CHILD)(view,0),icon);
    CALL2(FW_STRING_VIEW_SET_ASCII)(CALL2(FW_ROW_CHILD)(view,1),(u32)empty);
    CALL2(FW_ICON_VIEW_SET_ICON)(CALL2(FW_ROW_CHILD)(view,2),0);
    return 0;
}
#ifdef DEVELOP_ASPECT_LIST
/* ---- RAW development: the Framing ratios in its aspect list -------------
   The development develops GRKIT_HOST_DEVELOP_RATIO, a Framing ratio, or 0
   for its native aspect (runtime/framing.c). Its aspect list keeps its
   native rows and lists after them the ratios that the development can
   crop (develop_ratio_row, runtime/aspect.h). A ratio row is a native value
   to the model: the native row of the capture aspect of the ratio, else 3:2.
   So the native conversions accept it, and the development sends the
   capture aspect and the geometry of the ratio. The list applies the
   highlighted row at once for the preview, and Cancel restores the ratio of
   the list start. The rows show the tiles of the Framing page, and a label
   of the aspect shows the row label of the ratio on that page. */
#define ASPECT_MODEL FW_DEVELOP_MODEL
static u32 aspect_list(u32 controller) { return WORD(controller,CONTROLLER_ID)==DEVELOP_ASPECT_LIST; }
static u32 aspect_row_value(u32 row) { return CALL2(FW_DEVELOP_ASPECT_VALUE)(ASPECT_MODEL,row); }
static u32 aspect_row_capture(u32 value) { return CALL2(FW_DEVELOP_ASPECT_CAPTURE)(ASPECT_MODEL,value); }
/* The module page entry of CORE.ASPECT (the Framing page), or 0. */
static volatile u32 *aspect_page(volatile u32 *h) {
    volatile u32 *entry;
    u32 slot;
    if(!CAPABILITY_USED(h,GRKIT_CORE_ASPECT)) return 0;
    for(slot=0;slot<module_pages(h);++slot) {
        entry=h+GRKIT_HOST_MODULE_PAGES/4+slot*GRKIT_MODULE_PAGE_WORDS;
        if(entry[1]==GRKIT_CORE_ASPECT && PAGE_WORD(entry[0],PAGE_KIND)!=PAGE_GROUP) return entry;
    }
    return 0;
}
/* The ratios that the Framing page names: each, or fewer for a page of a
   module before ABI 2.7 (runtime/modules.h: choice_named). */
static u32 aspect_named(volatile u32 *h) { return PAGE_WORD(aspect_page(h)[0],PAGE_ROWS); }
/* Bit n for each native row that develops capture aspect n. The row of the
   recorded aspect (value 0) does not count. */
static u32 aspect_captures(volatile u32 *h) {
    u32 rows=h[GRKIT_HOST_DEVELOP_ASPECT_ROWS/4], row, value, captures=0;
    for(row=0;row<rows;++row)
        if((value=aspect_row_value(row))) captures|=1U<<(aspect_row_capture(value)&31U);
    return captures;
}
/* The ratio of a list row, or 0 for a native row. */
static u32 aspect_ratio(volatile u32 *h,u32 row) {
    u32 rows=h[GRKIT_HOST_DEVELOP_ASPECT_ROWS/4];
    if(!rows || row<rows || !aspect_page(h)) return 0;
    return develop_ratio_row(aspect_captures(h),aspect_named(h),row-rows);
}
/* The native value of a ratio row. */
static u32 aspect_native_value(volatile u32 *h,u32 ratio) {
    u32 rows=h[GRKIT_HOST_DEVELOP_ASPECT_ROWS/4], row, value, capture, stock=0;
    for(row=0;row<rows;++row) {
        if(!(value=aspect_row_value(row))) continue;
        capture=aspect_row_capture(value);
        if(capture==develop_capture(ratio)) return value;
        if(!capture && !stock) stock=value;
    }
    return stock;
}
/* The ratio that a label or an icon of native `value` shows, or 0. */
static u32 aspect_shown(volatile u32 *h,u32 value) {
    u32 ratio=h[GRKIT_HOST_DEVELOP_RATIO/4];
    return ratio && aspect_page(h) && value==aspect_native_value(h,ratio) ? ratio : 0;
}
static u32 aspect_icon(volatile u32 *h,u32 ratio) {
    volatile u32 *entry=aspect_page(h);
    return entry && entry[2]!=MANAGE_NO_TILE ? GRKIT_ICON_MODULE_TILE(entry[2]+ratio) : GRKIT_ICON_OFF;
}
/* The row label of a ratio on the Framing page, in the menu language. */
static const u16 *aspect_name(volatile u32 *h,u32 ratio) {
    volatile u32 *entry=aspect_page(h);
    return MENU_TEXT(module_text(PAGE_WORD(entry[0],PAGE_LABELS),entry[3],ratio,menu_language()));
}
/* The text of the label that shows a ratio. */
static u32 aspect_text(volatile u32 *h,u32 id) {
    return id && id==h[GRKIT_HOST_DEVELOP_RATIO_TEXT/4] && h[GRKIT_HOST_DEVELOP_RATIO/4] ? (u32)(h+GRKIT_HOST_DEVELOP_RATIO_NAME/4) : 0;
}
#else
#define aspect_list(controller) 0
#define aspect_text(h,id) 0U
#endif
/* The effect of a row of the Image Control list, or DEVELOP_NONE for a native
   row. */
static u32 develop_row(volatile u32 *h,u32 row) {
    u32 rows=h[GRKIT_HOST_SERVICES/4] ? develop_word(h,DEVELOP_COPY_TYPES)[0] : 0;
    return rows && row>=rows && row-rows<develop_effects(h) ? row-rows : DEVELOP_NONE;
}
/* Add row views until the list has `rows`. The list init of the controller
   gives each row view its children, an icon, a text, and a mark, as here. */
static void develop_grow(u32 list,u32 rows) {
    u32 have=list_capacity(list), i, row;
    list_grow_rows(list,rows,DEVELOP_ROW_STYLE,DEVELOP_ROW_HEIGHT);
    for(i=have;have && i<list_capacity(list);++i) {
        row=CALL2(FW_LIST_ROW)(list,i);
        CALL3(FW_ROW_CHILDREN)(row,3,DEVELOP_ROW_LAYOUT);
        CALL2(FW_ICON_VIEW_STYLE)(CALL2(FW_ROW_CHILD)(row,0),1);
        CALL2(FW_STRING_VIEW_STYLE)(CALL2(FW_ROW_CHILD)(row,1),0);
    }
}
/* The row count of a list of the development. The Image Control list has a
   row for each effect after its native rows. The two lists share their row
   views, which the list keeps. */
A32_ENTRY u32 menu_develop_count_after(u32 count,u32 controller) {
    volatile u32 *h=menu_header();
#ifdef DEVELOP_ASPECT_LIST
    u32 ratios;
    if(aspect_list(controller)) {
        h[GRKIT_HOST_DEVELOP_ASPECT_ROWS/4]=count;
        ratios=aspect_page(h) ? develop_ratio_rows(aspect_captures(h),aspect_named(h)) : 0;
        develop_grow(WORD(controller,DEVELOP_LIST_VIEW),count+ratios);
        return count+ratios;
    }
#endif
    if(!develop_list(controller) || !h[GRKIT_HOST_SERVICES/4]) return count;
    {
        /* The list asserts on more rows than it has row views. */
        u32 list=WORD(controller,DEVELOP_LIST_VIEW), rows, views;
        if(develop_grkit(h,controller)) rows=develop_list_rows(h);
        else {
            develop_word(h,DEVELOP_COPY_TYPES)[0]=count;
            rows=count+develop_effects(h);
        }
        develop_grow(list,rows);
        views=list_capacity(list);
        return views && rows>views ? views : rows;
    }
}
/* The category and the value of an effect row: Standard; of a row of the
   GRKit list, the Image Control of the model. */
A32_ENTRY u32 menu_develop_category_answer(u32 model,u32 row) {
    volatile u32 *h=menu_header();
    if(develop_state(h)!=DEVELOP_LIST_OFF) return BYTE(model,DEVELOP_CATEGORY);
    return develop_row(h,row)==DEVELOP_NONE ? DEVELOP_NONE : 0;
}
A32_ENTRY u32 menu_develop_value_answer(u32 model,u32 row) {
    volatile u32 *h=menu_header();
    if(develop_state(h)!=DEVELOP_LIST_OFF) return BYTE(model,DEVELOP_VALUES);
    return develop_row(h,row)==DEVELOP_NONE ? DEVELOP_NONE : DEVELOP_STANDARD;
}
/* The fill of an effect row, a GRKit row, or a ratio row: its icon, no text,
   no mark. */
A32_ENTRY u32 menu_develop_row_answer(u32 controller,u32 view,u32 row) {
    volatile u32 *h=menu_header();
    u32 i;
#ifdef DEVELOP_ASPECT_LIST
    if(aspect_list(controller)) return (i=aspect_ratio(h,row)) ? develop_fill(view,aspect_icon(h,i)) : DEVELOP_NONE;
#endif
    if(develop_grkit(h,controller)) return develop_fill(view,develop_list_icon(h,row));
    if(!develop_list(controller) || (i=develop_row(h,row))==DEVELOP_NONE) return DEVELOP_NONE;
    return develop_fill(view,GRKIT_ICON_EFFECT(i));
}
/* The current row: on the Image Control list, the row of the effect of the
   development, else the native row of the native value. */
A32_ENTRY u32 menu_develop_current_answer(u32 controller,u32 row) {
    volatile u32 *h=menu_header();
    u32 effect;
#ifdef DEVELOP_ASPECT_LIST
    /* The row of the ratio of the development, else the native row of the
       native value. */
    if(aspect_list(controller)) {
        u32 ratio=h[GRKIT_HOST_DEVELOP_RATIO/4];
        if(ratio) return aspect_ratio(h,row)==ratio;
        return aspect_ratio(h,row) ? 0 : DEVELOP_NONE;
    }
#endif
    if(!develop_list(controller)) return DEVELOP_NONE;
    if(develop_grkit(h,controller)) return row==develop_list_current(h);
    effect=develop_index(h);
    if(effect!=DEVELOP_NONE) return develop_row(h,row)==effect;
    return develop_row(h,row)==DEVELOP_NONE ? DEVELOP_NONE : 0;
}
/* Fill the Standard set of the model for the effect of the development, or
   give it its own values back for native processing (runtime/develop.h). */
#if defined(DEVELOP_PARAMETERS) && defined(PARAMETER_TONING_STEP)
/* The record of the development whose Toning the parameter page of the
   development edits: the effect whose adjustments the Standard set holds,
   if it has Toning, else 0. */
static u32 develop_toning_record(volatile u32 *h) {
    u32 record=h[GRKIT_HOST_DEVELOP_FILLED/4];
    return record>1U && BYTE(record,GRKIT_RECORD_TONE_SLOT) ? record : 0;
}
/* The builds of a development take the curves of the Toning of the set
   (runtime/develop.h): when it differs from the Toning of the record, the
   curves of the record with its own red and blue curves toned to the level
   of the set, at GRKIT_DEVELOP_CURVES of the tail, which
   GRKIT_HOST_DEVELOP_TONED gives to the builds (runtime/processing.S:
   module_gamma_curves). The next build composes them again: a cleared key
   never matches. */
static void develop_toning_curves(volatile u32 *h) {
    u32 record=develop_toning_record(h), curves=h[GRKIT_HOST_TAIL/4]+GRKIT_DEVELOP_CURVES, value, slot, i;
    int level;
    h[GRKIT_HOST_DEVELOP_TONED/4]=0;
    if(record) {
        value=DEVELOP_SET(PARAMETER_TONING_KIND);
        level=value>=2U ? 1 : (int)value-1;
        if(level!=toning_value(BYTE(record,GRKIT_RECORD_TONING))) {
            slot=h[GRKIT_HOST_TAIL/4]+GRKIT_TONE_CURVES+(BYTE(record,GRKIT_RECORD_TONE_SLOT)-1U)*GRKIT_TONE_SLOT_SIZE;
            for(i=0;i<GRKIT_DEVELOP_CURVES_SIZE;i+=4) WORD(curves,i)=WORD(record+GRKIT_RECORD_CURVES,i);
            toning_curves(curves,slot,level);
            ++h[GRKIT_HOST_CURVE_CHANGES/4];
            h[GRKIT_HOST_DEVELOP_TONED/4]=record;
        }
    }
    /* Last: a build during the change cannot keep a key of older curves. */
    h[GRKIT_HOST_GAMMA_KEY/4]=0;
}
#endif
static void develop_keep(volatile u32 *h);
/* The effect of the development changed. The next build composes its curves
   again (develop_toning_curves). The parametric curve of some native
   types fills the gamma table without a mark, so after one of them the key of
   an earlier effect would match (runtime/picture.S: module_gamma_dirty). */
static void develop_set(volatile u32 *h) {
#ifdef DEVELOP_PARAMETERS
    develop_hold(h,h[GRKIT_HOST_DEVELOP/4]);
#ifdef PARAMETER_TONING_STEP
    develop_toning_curves(h);
#endif
#endif
    develop_keep(h);
    h[GRKIT_HOST_GAMMA_KEY/4]=0;
}
#if defined(DEVELOP_PARAMETERS) && defined(PARAMETER_TONING_STEP)
/* The parameter page of the development (RawDevelopmentImageControlDetail-
   SetController) shows native Standard for an effect, and edits the
   Standard set. For an effect with Toning, it shows the rows with Toning
   (PARAMETER_TONING_BASE) as the page of a record does, with the GR IV
   slider and levels; each slider marks the default of the effect. */
A32_ENTRY u32 menu_develop_toning_base(u32 base) {
    return !base && develop_toning_record(menu_header()) ? PARAMETER_TONING_BASE : base;
}
A32_ENTRY u32 menu_develop_mark(u32 index) {
    u32 record=menu_header()[GRKIT_HOST_DEVELOP_FILLED/4];
    return parameter_mark(record>1U ? record : 0,index);
}
A32_ENTRY void menu_develop_toning_slider(u32 config,u32 low,u32 high,u32 step,u32 base,u32 a,u32 b,u32 c,
                                          u32 track,u32 knob,u32 held) {
    toning_slider(develop_toning_record(menu_header()),config,low,high,step,base,a,b,c,track,knob,held);
}
/* The model setter of Toning refuses Standard. While Standard is selected
   for an effect with Toning, store `value` in the set: 1, or 0 for the
   native setter. */
A32_ENTRY u32 menu_develop_toning_store(u32 model,u32 value) {
    if(!develop_toning_record(menu_header()) || BYTE(model,DEVELOP_CATEGORY) ||
       BYTE(model,DEVELOP_VALUES)!=DEVELOP_STANDARD) return 0;
    DEVELOP_SET(PARAMETER_TONING_KIND)=(u8)value;
    return 1;
}
/* After the model setter of Toning: a change, or the restore of a cancel. */
A32_ENTRY void menu_develop_toning_changed(void) {
    develop_toning_curves(menu_header());
}
/* The text of the Toning row of the development for set value `value`. The
   length, or 0 for the native text. */
A32_ENTRY u32 menu_develop_toning_label(u32 text,u32 value) {
    return develop_toning_record(menu_header()) ? toning_label(text,value) : 0;
}
#endif
#if defined(DEVELOP_PARAMETERS) && defined(DEVELOP_KEEP_ROWS)
/* Partial Color in the development (runtime/develop.h). The record of the
   development whose kept color the set holds: a monochrome effect, else 0. */
static u32 develop_keep_record(volatile u32 *h) {
    u32 record=h[GRKIT_HOST_DEVELOP_FILLED/4];
    return record>1U ? keep_record(record) : 0;
}
/* Give the record of the development the kept color of the set, and an
   effect that the development no longer shows its own color back. The first
   change keeps the color of the effect in GRKIT_HOST_DEVELOP_KEPT, which
   persist.h saves instead of the color of the record. Each change makes the
   live view and the builds take the record again. */
static void develop_keep_end(volatile u32 *h) {
    volatile u32 *kept=h+GRKIT_HOST_DEVELOP_KEPT/4;
    u32 record=kept[0];
    if(!record) return;
    keep_color_set(h,record,kept[1]);
    kept[0]=0;
    ++h[GRKIT_HOST_PARAMETER_CHANGES/4];
    h[GRKIT_HOST_GAMMA_KEY/4]=0;
}
static void develop_keep(volatile u32 *h) {
    volatile u32 *kept=h+GRKIT_HOST_DEVELOP_KEPT/4;
    u32 record=develop_keep_record(h), color;
    if(kept[0] && kept[0]!=record) develop_keep_end(h);
    if(!record) return;
    color=DEVELOP_SET(PARAMETER_KEEP_KIND);
    if(color>=GRKIT_KEEP_COLORS) color=0;
    if(color==BYTE(record,GRKIT_RECORD_TONING)) return;
    if(!kept[0]) {
        kept[1]=BYTE(record,GRKIT_RECORD_TONING);
        kept[0]=record;
    }
    if(color==kept[1]) {
        develop_keep_end(h);
        return;
    }
    keep_color_set(h,record,color);
    ++h[GRKIT_HOST_PARAMETER_CHANGES/4];
    h[GRKIT_HOST_GAMMA_KEY/4]=0;
}
/* The effect gets its own kept color back when the development no longer
   shows it: after the development, at a change to a controller of another
   family than those of the development (`id`; 0 for none), and when the next
   development starts, which takes the effect of its DNG
   (runtime/picture.c: picture_develop_start). The change to the shooting
   screen comes before the end of the development. */
static void develop_keep_done(volatile u32 *h,u32 id) {
    u32 kept=h[GRKIT_HOST_DEVELOP_KEPT/4];
    if(kept && (!develop_running() || (id && id>>24!=DEVELOP_TONE_LIST>>24) || h[GRKIT_HOST_DEVELOP_FILLED/4]!=kept))
        develop_keep_end(h);
}
/* The parameter page of the development shows the rows of the page of a
   record for a monochrome effect: Partial Color on the Filter Effect row
   (PARAMETER_KEEP_KIND), a level for each color. Its model getter and
   setter of the filter take the byte of the set while Standard holds the
   effect; the native ones have no filter for Standard. */
static u32 develop_keep_model(u32 model) {
    return !BYTE(model,DEVELOP_CATEGORY) && BYTE(model,DEVELOP_VALUES)==DEVELOP_STANDARD ?
        develop_keep_record(menu_header()) : 0;
}
/* Nonzero while the page shows Partial Color: the value of a level is the level
   (runtime/menu.S: menu_develop_keep_level, menu_develop_keep_value). */
A32_ENTRY u32 menu_develop_keep_session(void) {
    return develop_keep_record(menu_header())!=0;
}
/* The entry of the row table that the page reads at `entry`: for a
   monochrome effect, the rows of DEVELOP_KEEP_ROWS, or of a Solarized look
   DEVELOP_SOLARIZED_ROWS, with its first row only for a set of rows that
   starts with that row. */
A32_ENTRY u32 menu_develop_rows(u32 entry) {
    static const u8 rows[]=DEVELOP_KEEP_ROWS, solarized[]=DEVELOP_SOLARIZED_ROWS;
    static const struct { const u8 *rows; u32 count; } entries[4]={
        {rows+1,sizeof(rows)-1U},{rows,sizeof(rows)},{solarized+1,sizeof(solarized)-1U},{solarized,sizeof(solarized)}};
    u32 record=develop_keep_record(menu_header());
    if(!record) return entry;
    return (u32)&entries[(WORD(record,GRKIT_RECORD_MONOCHROME)&4U ? 2U : 0U)+(BYTE(WORD(entry,0),0)==rows[0])];
}
/* The kept color of the set plus 1, or 0 for the native getter. */
A32_ENTRY u32 menu_develop_keep_get(u32 model) {
    return develop_keep_model(model) ? DEVELOP_SET(PARAMETER_KEEP_KIND)+1U : 0;
}
/* Store kept color `value` in the set: 1, or 0 for the native setter. */
A32_ENTRY u32 menu_develop_keep_store(u32 model,u32 value) {
    if(!develop_keep_model(model)) return 0;
    DEVELOP_SET(PARAMETER_KEEP_KIND)=(u8)(value<GRKIT_KEEP_COLORS ? value : 0U);
    return 1;
}
/* After the model setter of the filter: a change, or the restore of a
   cancel. */
A32_ENTRY void menu_develop_keep_changed(void) {
    develop_keep(menu_header());
}
A32_ENTRY void menu_develop_filter_slider(u32 config,u32 low,u32 high,u32 step,u32 base,u32 a,u32 b,u32 c,
                                          u32 track,u32 knob,u32 held) {
    keep_slider(develop_keep_record(menu_header())!=0,config,low,high,step,base,a,b,c,track,knob,held);
}
/* The text of the Filter Effect row for set value `value`. The length, or 0
   for the native text. */
A32_ENTRY u32 menu_develop_filter_label(u32 text,u32 value) {
    return develop_keep_record(menu_header()) ? keep_label(text,value) : 0;
}
/* The row of the page names Partial Color, as on the page of a record. The
   effect stays in the set after the development, so the name needs the
   development to run. */
static u32 develop_keep_titled(volatile u32 *h) {
    return develop_running() && develop_keep_record(h);
}
#else
static void develop_keep(volatile u32 *h) { (void)h; }
static void develop_keep_done(volatile u32 *h,u32 id) { (void)h; (void)id; }
static u32 develop_keep_titled(volatile u32 *h) { (void)h; return 0; }
#endif
#include "develop_film.h"
#include "develop_recipe.h"
#include "develop_kept.h"
/* The choice of a row, also of each highlighted row for the preview. It runs
   before the native choice, which passes the parameter set of the row on. On
   the Image Control list, an effect row sets its effect, and a native row
   turns the effect of the development off. */
A32_ENTRY void menu_develop_choose(u32 controller,u32 row) {
    volatile u32 *h=menu_header();
    u32 i;
    if(develop_grkit(h,controller)) {
        i=develop_word(h,DEVELOP_COPY_CURSOR)[0];
        develop_word(h,DEVELOP_COPY_CURSOR)[0]=row;
        if(develop_film_list(h)) develop_film_set(h,row);
        else if(row!=i) develop_value_preview(h,row);
        return;
    }
    i=develop_row(h,row);
    h[GRKIT_HOST_DEVELOP/4]=i==DEVELOP_NONE ? 1 : develop_record(h,i);
    develop_set(h);
}
/* The list keeps the effect for MENU, and the Image Control for Off of Film
   Look: the highlight passes native rows on its way to an effect row. */
A32_ENTRY void menu_develop_opened(u32 controller) {
    volatile u32 *h=menu_header();
    if(develop_list(controller)) {
        h[GRKIT_HOST_DEVELOP_SAVED/4]=h[GRKIT_HOST_DEVELOP/4];
        develop_type_keep(h);
        develop_preview_now(h,controller);
    }
    if(aspect_list(controller)) h[GRKIT_HOST_DEVELOP_RATIO_SAVED/4]=h[GRKIT_HOST_DEVELOP_RATIO/4];
}
/* MENU on a list of the development: 1 for the native restore of the
   model, which gives back the Image Control that the native list saved. MENU
   on the GRKit list goes one step back (develop_list_next). It gives back
   what the step opened with itself, as the list opens again for each step
   and the saved Image Control can be older. */
A32_ENTRY u32 menu_develop_restored(void) {
    volatile u32 *h=menu_header();
    if(develop_state(h)!=DEVELOP_LIST_OFF) {
        develop_word(h,DEVELOP_COPY_CANCEL)[0]=1;
        if(develop_film_list(h)) develop_film_back(h);
        else if(develop_previewed(h)) develop_values_back(h);
        return 0;
    }
    h[GRKIT_HOST_DEVELOP/4]=h[GRKIT_HOST_DEVELOP_SAVED/4];
    develop_set(h);
    return 1;
}
/* Fn on the row of an effect, in either list, opens the parameter page of the
   development for native Standard, whose set then holds the Fn adjustments
   of the effect (runtime/develop.h). The list may open on the effect that
   the DNG records without a native choice, so the model selects Standard
   first. The builds of an effect read the set, not the processing that a
   selection passes it to. A target without the set has no page for an
   effect: Fn does nothing on its row. */
A32_ENTRY u32 menu_develop_fn_answer(u32 controller) {
    volatile u32 *h=menu_header();
    if(!develop_list(controller)) return DEVELOP_NONE;
    if(develop_grkit(h,controller) && !develop_film_list(h)) return 0;
    if(develop_index(h)==DEVELOP_NONE) return develop_grkit(h,controller) ? 0 : DEVELOP_NONE;
#ifdef DEVELOP_PARAMETERS
    develop_set(h);
    develop_type_select(0,DEVELOP_STANDARD);
    return 1;
#else
    return 0;
#endif
}
/* The label of an Image Control in a subtitle. For the effect of the
   development it is the Standard label, which menu_text_override shows as
   the effect name. A subtitle draws only a changed text ID, so the view
   forgets its text first. */
A32_ENTRY u32 menu_develop_label(u32 model,u32 category,u32 value,u32 view) {
    volatile u32 *h=menu_header();
    u32 id=CALL3(FW_DEVELOP_TONE_TEXT)(model,category,value), i=develop_index(h);
    /* The GRKit list shows its own subtitle (develop_list_subtitle). */
    if(develop_state(h)!=DEVELOP_LIST_OFF) {
        h[GRKIT_HOST_DEVELOP_TEXT/4]=id;
        develop_list_subtitle(h,h+GRKIT_HOST_DEVELOP_NAME/4);
        MENU_VIEW3(FW_STRING_VIEW_RESET,view,0,0);
        return id;
    }
    if(i!=DEVELOP_NONE && !category && value==DEVELOP_STANDARD) {
        h[GRKIT_HOST_DEVELOP_TEXT/4]=id;
        descriptor(h+GRKIT_HOST_DEVELOP_NAME/4,(const u16 *)(develop_record(h,i)+GRKIT_RECORD_NAME));
        MENU_VIEW3(FW_STRING_VIEW_RESET,view,0,0);
    }
    /* The view can still hold the width of a GRKit text with the same ID. */
    else if(id && id==h[GRKIT_HOST_DEVELOP_TEXT/4]) MENU_VIEW3(FW_STRING_VIEW_RESET,view,0,0);
    return id;
}
/* The icon of an Image Control in the rows of the development, which show
   when a development starts. */
A32_ENTRY u32 menu_develop_top_icon(u32 model,u32 category,u32 value) {
    u32 i;
    develop_keep_done(menu_header(),0);
    i=develop_index(menu_header());
    if(i!=DEVELOP_NONE && !category && value==DEVELOP_STANDARD) return GRKIT_ICON_EFFECT(i);
    return CALL3(FW_DEVELOP_TONE_ICON)(model,category,value);
}
#ifdef DEVELOP_ASPECT_LIST
/* The native value of a ratio row. */
A32_ENTRY u32 menu_develop_aspect_value_answer(u32 model,u32 row) {
    volatile u32 *h=menu_header();
    u32 ratio=aspect_ratio(h,row);
    (void)model;
    return ratio ? aspect_native_value(h,ratio) : DEVELOP_NONE;
}
/* The choice of a row, also of each highlighted row for the preview: a
   ratio row selects its ratio, a native row the native aspect. */
A32_ENTRY void menu_develop_aspect_choose(u32 controller,u32 row) {
    volatile u32 *h=menu_header();
    (void)controller;
    h[GRKIT_HOST_DEVELOP_RATIO/4]=aspect_ratio(h,row);
}
A32_ENTRY void menu_develop_aspect_restored(void) {
    volatile u32 *h=menu_header();
    h[GRKIT_HOST_DEVELOP_RATIO/4]=h[GRKIT_HOST_DEVELOP_RATIO_SAVED/4];
}
/* The label of an aspect (model, value) in a subtitle. For the native value
   of the ratio of the development, menu_text_override shows the row label
   of the ratio. A subtitle draws only a changed text ID, so the view forgets
   its text whenever it shows that text ID. */
A32_ENTRY u32 menu_develop_aspect_label(u32 model,u32 value,u32 unused,u32 view) {
    volatile u32 *h=menu_header();
    u32 id=CALL2(FW_DEVELOP_ASPECT_TEXT)(model,value), ratio=aspect_shown(h,value);
    (void)unused;
    if(ratio) {
        h[GRKIT_HOST_DEVELOP_RATIO_TEXT/4]=id;
        descriptor(h+GRKIT_HOST_DEVELOP_RATIO_NAME/4,aspect_name(h,ratio));
    }
    if(id && id==h[GRKIT_HOST_DEVELOP_RATIO_TEXT/4]) CALL3(FW_STRING_VIEW_RESET)(view,0,0);
    return id;
}
/* The icon of an aspect in the rows of RawDevelopmentTopController. */
A32_ENTRY u32 menu_develop_aspect_top_icon(u32 model,u32 value) {
    volatile u32 *h=menu_header();
    u32 ratio=aspect_shown(h,value);
    return ratio ? aspect_icon(h,ratio) : CALL2(FW_DEVELOP_ASPECT_ICON)(model,value);
}
#endif
#ifdef DEVELOP_TOP_ROWS
/* The GRKit row before the native rows of RawDevelopmentTopController
   (runtime/menu.S): its icon, no text, no mark. */
A32_ENTRY void menu_develop_top_row(u32 view) {
    static const u8 empty[1]={0};
    u32 row=CALL2(FW_LIST_ROW)(view,0);
    CALL2(FW_ICON_VIEW_SET_ICON)(CALL2(FW_ROW_CHILD)(row,0),GRKIT_ICON_GRKIT);
    CALL2(FW_STRING_VIEW_SET_ASCII)(CALL2(FW_ROW_CHILD)(row,1),(u32)empty);
    CALL2(FW_ICON_VIEW_SET_ICON)(CALL2(FW_ROW_CHILD)(row,2),0);
}
/* The text ID of the name of the GRKit row: a camera text, as the text
   views draw only those, which no view of the development shows
   (develop_text). */
#define DEVELOP_TOP_TEXT MENU_ROW_LABEL_TEXT
A32_ENTRY u32 menu_develop_top_text_id(void) { return DEVELOP_TOP_TEXT; }
/* The subtitle of the GRKit row (runtime/menu.S: menu_develop_top_value),
   which shows when the list returns: the list opens again for its next
   step. */
A32_ENTRY void menu_develop_top_shown(u32 controller) {
    volatile u32 *h=menu_header();
    if(develop_state(h)==DEVELOP_LIST_OFF || develop_word(h,DEVELOP_COPY_CANCEL)[0]!=DEVELOP_STEP) return;
    develop_word(h,DEVELOP_COPY_CANCEL)[0]=0;
    CALL3(FW_CHANGE_CONTROLLER)(controller,DEVELOP_TONE_LIST,WORD(controller,CONTROLLER_ID));
}
/* Right on the GRKit row: the modules of the GRKit list of the
   development. */
A32_ENTRY void menu_develop_top_open(u32 controller) {
    volatile u32 *h=menu_header();
    if(!h[GRKIT_HOST_SERVICES/4]) return;
    develop_refresh(h);
    develop_word(h,DEVELOP_COPY_LIST)[0]=DEVELOP_LIST_MODULES;
    develop_word(h,DEVELOP_COPY_TOP)[0]=WORD(controller,CONTROLLER_ID);
    develop_word(h,DEVELOP_COPY_CURSOR)[0]=0;
    develop_word(h,DEVELOP_COPY_CANCEL)[0]=0;
    develop_word(h,DEVELOP_COPY_TITLE_VIEW)[0]=0;
    develop_recipe_find(h);
    CALL3(FW_CHANGE_CONTROLLER)(controller,DEVELOP_TONE_LIST,WORD(controller,CONTROLLER_ID));
}
#endif
static u32 develop_text(volatile u32 *h,u32 view,u32 id) {
#ifdef DEVELOP_TOP_ROWS
    /* The row name of the GRKit row of the development. The value of the
       row has no text, so the name of an effect has its place. */
    if(id==DEVELOP_TOP_TEXT && develop_running()) {
        descriptor(h+GRKIT_HOST_DEVELOP_NAME/4,grkit_title);
        return (u32)(h+GRKIT_HOST_DEVELOP_NAME/4);
    }
#endif
    /* The title and the subtitle of the GRKit list. */
    if(develop_state(h)!=DEVELOP_LIST_OFF) {
#ifdef DEVELOP_TONE_TITLE
        if(id==DEVELOP_TONE_TITLE) {
            develop_word(h,DEVELOP_COPY_TITLE_VIEW)[0]=view;
            descriptor(develop_word(h,DEVELOP_COPY_TITLE),develop_list_title(h));
            return (u32)develop_word(h,DEVELOP_COPY_TITLE);
        }
#endif
        if(id && id==h[GRKIT_HOST_DEVELOP_TEXT/4]) return (u32)(h+GRKIT_HOST_DEVELOP_NAME/4);
    }
    if(id && id==h[GRKIT_HOST_DEVELOP_TEXT/4] && develop_index(h)!=DEVELOP_NONE) return (u32)(h+GRKIT_HOST_DEVELOP_NAME/4);
    return aspect_text(h,id);
}
#endif
#ifndef DEVELOP_TONE_LIST
static void develop_keep_done(volatile u32 *h,u32 id) { (void)h; (void)id; }
static u32 develop_keep_titled(volatile u32 *h) { (void)h; return 0; }
#endif
#ifdef CROP_NATIVE_BITS
/* The camera's crop button (runtime/menu.S: crop_button). With CORE.CROP
   in use, the button steps it to its next crop that ADJ shows, then to Off,
   and sets the camera's crop factor at once. Returns 0 without CORE.CROP,
   so that the camera steps its own crops. */
u32 crop_button_press(void) {
    volatile u32 *h=menu_header();
    u32 slot, hidden=0, value, i;
    if(!CAPABILITY_USED(h,GRKIT_CORE_CROP)) return 0;
    for(slot=0;slot<module_pages(h);++slot) {
        menu_page(h,slot);
        if(CHOICE_ENTRY(h)[1]==GRKIT_CORE_CROP && !choice_group(h)) { hidden=choice_hidden(h); break; }
    }
    value=crop_selection(h);
    for(i=0;i<GRKIT_CORE_CROP_VALUES;++i) {
        if(++value>=GRKIT_CORE_CROP_VALUES) value=0;
        if(!value || !(hidden>>value&1U)) break;
    }
    setting_store(h,GRKIT_CORE_CROP,value);
    crop_follow(h);
    return 1;
}
#endif
