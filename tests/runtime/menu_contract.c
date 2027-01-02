#include <assert.h>
#include <stdio.h>
#include <string.h>
#include <stdint.h>
#include "abi.h"
/* The build's label table, which the Rust test writes for this harness. */
#include "menu_text.h"
/* The family header sends the aspect request; the harness counts requests. */
#include "firmware.h"
#undef ADJ_MOVIE
static unsigned test_movie;
#define ADJ_MOVIE(controller) ((void)(controller), test_movie)
#undef MENU_FRAMING_REQUEST
static unsigned framing_requests, requested_crop;
static unsigned record_framing_request(void);
#define MENU_FRAMING_REQUEST() record_framing_request()
/* The native aspect that the camera applies, and the native setter calls. */
#undef MENU_NATIVE_ASPECT
#undef MENU_SET_NATIVE_ASPECT
#undef MENU_STOP_LIVE_VIEW
static unsigned native_aspect_value, native_sets, native_requested_crop, live_view_stops;
static void record_native_aspect(unsigned id);
#define MENU_NATIVE_ASPECT() (native_aspect_value)
#define MENU_SET_NATIVE_ASPECT(id) record_native_aspect(id)
#define MENU_STOP_LIVE_VIEW() (++live_view_stops)
/* The native Image Control type plus 1 (runtime/menu.c). */
static unsigned native_ic_value;
#define MENU_NATIVE_IC_TYPE() (native_ic_value)
/* Whether the Wi-Fi access point of the camera is on (runtime/menu.c). */
static unsigned wlan_on_value;
#define MENU_WLAN_ON() (wlan_on_value)
/* The wireless LAN that the page of Wireless Transfer turned on or off, plus
   1 (runtime/wireless.h), the timers of that page, and the button of its
   confirm box. */
static unsigned wlan_set, wireless_timers, wireless_executes;
#define MENU_WLAN_SET(on) (wlan_set = 1U + (on))
#define WIRELESS_TIMER_START(ms) ((void)(ms), 0x50000U + ++wireless_timers)
#define WIRELESS_EXECUTES(h) ((void)(h), wireless_executes)
#define WIRELESS_NAME_GET(to) strcpy((char *)(to), "My GR")
/* The cursor of the device list. */
static unsigned wireless_test_row;
#define WIRELESS_LIST_CURSOR(list) wireless_test_row
/* The guides at the bottom of that page. */
static unsigned wireless_test_guides;
#define WIRELESS_GUIDES_SHOW(h, controller, guides) ((void)(controller), wireless_test_guides = (guides))
/* GR IIIx: the lens of 40 mm that the GR III family runtime asks for. */
#undef CROP_LENS_40MM
static unsigned test_lens_40mm;
#define CROP_LENS_40MM() (test_lens_40mm)
/* The camera's crop factor that the crop button sets (runtime/crop.h). */
static unsigned test_crop_bits = 0x3f800000U, test_crop_sets;
#define CROP_NATIVE_BITS() (test_crop_bits)
#define CROP_NATIVE_SET(bits) (test_crop_bits = (bits), ++test_crop_sets)
/* The half-press of the shutter (family header). */
#undef SHUTTER_HALF_PRESSED
static unsigned test_half_pressed;
#define SHUTTER_HALF_PRESSED() (test_half_pressed)
#undef FOCUS_SETTING_SNAP
static unsigned test_focus_setting_snap;
#define FOCUS_SETTING_SNAP() (test_focus_setting_snap)
/* The state of the camera at a key of the shooting screen (family header). */
#ifdef FW_SHOT_PROGRAM
#undef KEY_PROGRAM
#undef KEY_COMMAND
#undef KEY_FOCUS_MODE
#undef KEY_MOVIE
#undef KEY_SNAP_PRIORITY
#undef KEY_ISO_SETTING
#undef KEY_FULL_PRESS_SNAP
#undef FOCUS_SETTING_FULL_PRESS_SNAP
#undef KEY_SNAP_ADJUST_SET
/* A program that Snap Dial leaves alone, such as Bulb. */
#define TEST_PROGRAM_OTHER 7U
static unsigned test_full_press_snap;
#define KEY_FULL_PRESS_SNAP() (test_full_press_snap && !test_half_pressed)
#define FOCUS_SETTING_FULL_PRESS_SNAP() (test_full_press_snap)
#define KEY_SNAP_ADJUST_SET(state) (test_snap_adjust = (state))
static unsigned test_shot_program, test_shot_focus, test_shot_movie, test_shot_priority, test_iso_setting;
#define KEY_PROGRAM() (test_shot_program)
#define KEY_COMMAND(list) (list)
#undef KEY_COMMAND_REPLACE
#undef KEY_COMMAND_DROP
#define KEY_COMMAND_DROP(list) ((void)(list), test_key_command = 0)
#undef KEY_SNAP_CM
#undef KEY_FOCUS_APPLY
#undef KEY_SNAP_ADJUST
#define KEY_SNAP_ADJUST() (test_snap_adjust)
static unsigned test_key_command, test_snap_cm;
static unsigned test_applies, test_snap_adjust, test_camera_busy;
static int test_lens;
static void test_focus_apply(void);
#define KEY_COMMAND_REPLACE(list, command) ((void)(list), test_key_command = (command))
#define KEY_SNAP_CM() (test_snap_cm)
#define KEY_FOCUS_APPLY() test_focus_apply()
#define KEY_FOCUS_MODE() (test_shot_focus)
#define KEY_MOVIE() (test_shot_movie)
#define KEY_SNAP_PRIORITY() (test_shot_priority)
#define KEY_ISO_SETTING() (test_iso_setting)
#endif
/* The TopMenu methods of the GRKit tab (runtime/menu_tab.h). */
#undef FW_MENU_TAB_SET
#undef FW_MENU_TAB_HEADER
#undef FW_MENU_TAB_FILL
#undef FW_MENU_TAB_LEVEL
#undef FW_MENU_TAB_STORE
#undef FW_MENU_TAB_ENTER
static unsigned tab_set(unsigned top, unsigned tab);
static unsigned tab_header(unsigned top);
static unsigned tab_fill(unsigned top);
static unsigned tab_level(unsigned top, unsigned level);
static unsigned tab_store(unsigned top);
static unsigned tab_enter(unsigned top, unsigned id);
#define FW_MENU_TAB_SET tab_set
#define FW_MENU_TAB_HEADER tab_header
#define FW_MENU_TAB_FILL tab_fill
#define FW_MENU_TAB_LEVEL tab_level
#define FW_MENU_TAB_STORE tab_store
#define FW_MENU_TAB_ENTER tab_enter
/* The icon setup of a manual focus scale (runtime/distance.h). */
#undef FW_FOCUS_SCALE_ICONS
static unsigned scale_icon_setups, scale_icon_last;
static unsigned scale_icons(unsigned scale)
{
    ++scale_icon_setups;
    scale_icon_last = scale;
    return 0;
}
#define FW_FOCUS_SCALE_ICONS scale_icons
/* Camera addresses of the menu text map to text_arena, relative to the text
   start of the header, so the count of records can change during the test. */
static const unsigned short *text_at(unsigned int address);
#define MENU_TEXT(address) text_at(address)
static unsigned test_language;
#define MENU_LANGUAGE() test_language
/* Module pages in mapped module memory: the page of slot n at TEST_PAGE +
   n * TEST_PAGE_SIZE, then its text lists. Text n of all pages is at
   TEST_PAGE_TEXT + n * 128. */
#define TEST_PAGE 0x5d000000U
#define TEST_PAGE_SIZE 0x400U
#define TEST_PAGE_SLOTS 16U
#define TEST_PAGE_TEXT 0x5d800000U
static unsigned page_memory[TEST_PAGE_SLOTS * TEST_PAGE_SIZE / 4];
static unsigned short page_texts[1024][64];
static unsigned *page_at(unsigned address)
{
    assert(address >= TEST_PAGE && address < TEST_PAGE + sizeof(page_memory) && !(address & 3));
    return &page_memory[(address - TEST_PAGE) / 4];
}
#define PAGE_WORD(p,o) (*page_at((p)+(o)))
#define TEST_SETTINGS 0x5f000000U
/* Three module settings, the Off and Position settings of three listed
   modules (runtime/manage.h), the choices of three listed effects
   (runtime/effects.h), then COLOR, OPACITY, and DISP of Guides for the MENU
   page tests. A list of ten modules has its settings after the three
   module settings instead. */
static unsigned settings_memory[2 + 3 * GRKIT_MODULE_SETTINGS_MAX];
static volatile unsigned *mapped_settings(unsigned address)
{
    assert(address == TEST_SETTINGS);
    return settings_memory;
}
#define MODULE_SETTINGS_MAP(address) mapped_settings(address)
/* The module list of the Modules page, then at TEST_EFFECTS the effect list
   of the Effects page. */
#define TEST_MANAGE 0x5e000000U
#define TEST_EFFECTS (TEST_MANAGE + 0x480U)
static unsigned manage_memory[(TEST_EFFECTS - TEST_MANAGE + 12 + 3 * 44) / 4];
/* The module list: the header, then module i at word MANAGE_ENTRY(i). */
#define MANAGE_ENTRY(i) (MANAGE_HEADER / 4 + (i) * (MANAGE_STRIDE / 4))
static volatile unsigned *mapped_manage(unsigned address)
{
    assert(address >= TEST_MANAGE && address < TEST_MANAGE + sizeof(manage_memory) && !(address & 3));
    return &manage_memory[(address - TEST_MANAGE) / 4];
}
#define MANAGE_MAP(address) mapped_manage(address)
/* The settings of the modules: Guides STYLE (handle 0, 6 values), then Date
   Imprint STYLE (handle 1, 6 values) and LOOK (handle 2, 3 values). */
#define GUIDE_STYLE settings_memory[3]
#define DATE_STYLE settings_memory[6]
#define DATE_LOOK settings_memory[9]
/* The services block of the core (runtime/services.h). */
#define TEST_SERVICES 0x5c000000U
static unsigned services_memory[0x4000];
static volatile unsigned *mapped_services(unsigned address)
{
    assert(address >= TEST_SERVICES && address < TEST_SERVICES + sizeof(services_memory) && !(address & 3));
    return &services_memory[(address - TEST_SERVICES) / 4];
}
#define SERVICES_MAP(address) mapped_services(address)
/* The firmware objects that the MENU pages read: rows and controllers at
   TEST_OBJECTS, and the stock submenu kind table and the MENU tab table at
   their firmware addresses. */
#define TEST_OBJECTS 0x5b000000U
static unsigned object_memory[GRKIT_TEXT_RECORDS * GRKIT_RECORD_SIZE / 4];
static unsigned stock_kinds[17 * 0x64 / 4];
static unsigned *object_at(unsigned address);
#define MENU_OBJECT_WORD(a,o) (*object_at((a)+(o)))
#define MENU_OBJECT_BYTE(a,o) (((unsigned char *)object_at(((a)+(o)) & ~3U))[((a)+(o)) & 3U])
#define MENU_OBJECT_HALF(a,o) (((unsigned short *)object_at(((a)+(o)) & ~3U))[(((a)+(o)) & 3U) >> 1])
/* The memory of WORD, HALF, and BYTE: the services block by the address that
   services_word gives, or a firmware object. */
static unsigned char *mapped(unsigned address);
#define WORD(a,o) (*(volatile unsigned *)mapped((a)+(o)))
#define HALF(a,o) (*(volatile unsigned short *)mapped((a)+(o)))
#define BYTE(a,o) (*(volatile unsigned char *)mapped((a)+(o)))
/* The firmware view calls of the MENU pages: the function and the arguments
   of each, in order. A string view measures 0 wide. */
static unsigned view_calls, view_functions[16], view_args[16][4];
static unsigned view_call(unsigned fn, unsigned a, unsigned b, unsigned c, unsigned d);
static unsigned view_record(unsigned fn, unsigned a, unsigned b, unsigned c, unsigned d)
{
    if (view_calls < 16) {
        view_functions[view_calls] = fn;
        view_args[view_calls][0] = a; view_args[view_calls][1] = b;
        view_args[view_calls][2] = c; view_args[view_calls][3] = d;
    }
    ++view_calls;
    return view_call(fn, a, b, c, d);
}
/* The index of the first call of `fn`, or -1. */
static int view_index(unsigned fn)
{
    for (unsigned i = 0; i < view_calls && i < 16; ++i) if (view_functions[i] == fn) return (int)i;
    return -1;
}
static int view_called(unsigned fn) { return view_index(fn) >= 0; }
#define MENU_VIEW1(fn,a) view_record((fn), (a), 0, 0, 0)
#define MENU_VIEW2(fn,a,b) view_record((fn), (a), (b), 0, 0)
#define MENU_VIEW3(fn,a,b,c) view_record((fn), (a), (b), (c), 0)
#define MENU_VIEW4(fn,a,b,c,d) view_record((fn), (a), (b), (c), (d))
static unsigned level_calls, level_screen, level_mode;
#define MENU_LEVEL_ALARM(screen,mode) (++level_calls, level_screen = (screen), level_mode = (mode))
static unsigned preview_invalidations, preview_invalidated;
#define MENU_PREVIEW_INVALIDATE(view) (++preview_invalidations, preview_invalidated = (view))
/* The text view of each row of a long value page widens after its draw. */
static unsigned row_text_fitted;
#define MENU_ROW_TEXT_FIT(view) (row_text_fitted = (view))
/* The last move of the value view of a row, which has no frame object. */
static int value_moved[3];
#define MENU_VALUE_MOVE(view,x,width) (value_moved[0] = (int)(view), value_moved[1] = (x), value_moved[2] = (width), (void)move_value)
/* The native settings of recipes (runtime/native_look.h): no settings
   record, and each UserData Set counted. A set of the native type makes
   native_type_shown the type that the camera shows (MENU_NATIVE_IC_TYPE). */
static unsigned native_sets_count, native_type_shown;
static void native_set_record(const char *const *argv);
#define NATIVE_SETTINGS() 0U
#define NATIVE_SET(argv) native_set_record(argv)
#define NATIVE_MONOCHROME() 0U
#define NATIVE_SET_TYPE(code) ((void)(code), ++native_sets_count)
#define NATIVE_SET_EV(n) ((void)(n), ++native_sets_count)
#define NATIVE_SET_EV_BITS(b) ((void)(b), ++native_sets_count)
/* On GR IV, a model holds the use of the keyboard: an object of the test
   holds it. */
#ifdef FW_KEYBOARD_MODEL
#undef FW_KEYBOARD_MODEL
#undef FW_KEYBOARD_SET_FUNCTION
#define TEST_KEYBOARD_MODEL (TEST_OBJECTS + 0x600U)
static unsigned keyboard_model(void) { return TEST_KEYBOARD_MODEL; }
static unsigned keyboard_set_function(unsigned model, unsigned function) { BYTE(model, KEYBOARD_MODEL_FUNCTION) = (unsigned char)function; return 0; }
#define FW_KEYBOARD_MODEL keyboard_model
#define FW_KEYBOARD_SET_FUNCTION keyboard_set_function
#endif
/* The mode dial (runtime/mode_dial.h): the dial position and whether the
   firmware has loaded its settings, which a test sets, and the timers of the
   dial, which a test fires by their ID. */
#undef DIAL_POSITION
#undef DIAL_NATIVE_SETTLED
static unsigned dial_code, dial_loaded, dial_timer_ids, dial_timer_ms, dial_timer_cancels;
#define DIAL_POSITION() (dial_code)
/* The row of user mode u on the Mode Dial page, after the positions that
   share their settings; P is row 0. */
#define DIAL_ROW_P 0U
#define DIAL_ROW_U(u) (DIAL_SHARED_COUNT + (u) - 1U)
#define DIAL_NATIVE_SETTLED(position) ((void)(position), dial_loaded)
static unsigned dial_timer_start(unsigned ms)
{
    dial_timer_ms = ms;
    return ++dial_timer_ids;
}
#define DIAL_TIMER_START(ms) dial_timer_start(ms)
#define DIAL_TIMER_CANCEL(id) ((void)((id) && ++dial_timer_cancels))
/* Persistence has its own App timer; firing it must work while a menu is
   open and must not consume or replace the dial's timer. */
static unsigned persist_timer_ids, persist_timer_ms, persist_barriers;
#define PERSIST_TIMER_START(ms) (persist_timer_ms = (ms), 0x10000U + ++persist_timer_ids)
#define PERSIST_BARRIER() (++persist_barriers)
/* GR IV: the App timer of a crop change that waits for a shot. */
static unsigned crop_wait_ids, crop_wait_ms;
#define CROP_WAIT_TIMER_START(ms) (crop_wait_ms = (ms), 0x20000U + ++crop_wait_ids)
/* The App timer of the wait after Execute on the Update page. */
static unsigned update_wait_ids;
#define UPDATE_WAIT_TIMER_START(ms) ((void)(ms), 0x30000U + ++update_wait_ids)
/* The native slots of the user modes (runtime/mode_dial.h): a settings
   record of the test at TEST_RECORD, whose byte 0 marks its content and
   which holds the name of slot n at TEST_NAME(n) and its registered flag at
   TEST_REGIST(n); the slot of each user mode; and the content that a save
   gave each slot (the mark of the record), with the saves and the names.
   The save runs the hook of the save first (menu_dial_saved), as the
   firmware does for the core and for the native menu (native_save). As on
   GR III, there are six slots, and the setter of the slot of a user mode
   records how many saves came before it. */
#undef DIAL_SLOTS
#undef DIAL_SLOT_ASSIGN
#undef DIAL_SLOT_OF
#undef DIAL_SLOT_SAVE
#undef DIAL_SLOT_NAME_SET
#undef DIAL_SLOT_NAME_AT
#undef DIAL_SLOT_REGIST_AT
#undef DIAL_BOX_ASSIGN
#undef DIAL_NAME_RECORDS
#define TEST_RECORD 0x59000000U
#define TEST_NAME(n) (0x300U + 0x22U * ((n) - 1U))
#define TEST_REGIST(n) (0x400U + (n))
static unsigned char record_memory[0xc00];
static unsigned slot_of[4] = {0, 1, 2, 3}, slot_mark[7];
static unsigned slot_saves, slot_names, slot_assigns, slot_assign_saves;
static void slot_name_set(unsigned slot, unsigned name, unsigned registered)
{
    unsigned i;
    for (i = 0; i < 32 && *mapped(name + i); ++i) record_memory[TEST_NAME(slot) + i] = *mapped(name + i);
    for (; i < 32; ++i) record_memory[TEST_NAME(slot) + i] = 0;
    record_memory[TEST_REGIST(slot)] = (unsigned char)registered;
    ++slot_names;
}
#define DIAL_SLOT_OF(u) (slot_of[(u)])
#define DIAL_SLOT_SAVE(slot) (menu_dial_saved(0, (slot)), ++slot_saves, slot_mark[(slot)] = record_memory[0])
#define DIAL_SLOT_NAME_SET(slot,name,registered) slot_name_set((slot), (name), (registered))
#define DIAL_SLOT_NAME_AT(slot) (TEST_RECORD + TEST_NAME(slot))
#define DIAL_SLOT_REGIST_AT(slot) (TEST_RECORD + TEST_REGIST(slot))
#define DIAL_SLOTS 6U
#define DIAL_SLOT_ASSIGN(u,slot) (++slot_assigns, slot_assign_saves = slot_saves, slot_of[(u)] = (slot))
/* A change of the controller, as to the keyboard, which the test records. */
/* The label of an Image Control in the development (menu_develop_label): text
   ID 0x300 + value. */
#ifdef FW_DEVELOP_TONE_TEXT
#undef FW_DEVELOP_TONE_TEXT
static unsigned develop_tone_text(unsigned model, unsigned category, unsigned value) { (void)model; (void)category; return 0x300 + value; }
#define FW_DEVELOP_TONE_TEXT develop_tone_text
#endif
#undef FW_CHANGE_CONTROLLER
static unsigned controller_changes, controller_from, controller_to, controller_arg;
static unsigned change_controller(unsigned from, unsigned to, unsigned arg)
{
    ++controller_changes;
    controller_from = from;
    controller_to = to;
    controller_arg = arg;
    return 0;
}
#define FW_CHANGE_CONTROLLER change_controller
/* The OK method of ADJ, which posts the request that closes ADJ. */
#undef FW_ADJ_OK
static unsigned adj_ok_posts;
static unsigned adj_ok(unsigned controller)
{
    (void)controller;
    ++adj_ok_posts;
    return 0;
}
#define FW_ADJ_OK adj_ok
/* A vtable that the test puts in object memory has the method addresses
   TEST_METHODS + 4 * slot: a call of one runs test_select_method. */
#define TEST_METHODS 0x5a800000U
static uintptr_t test_select_method(uintptr_t address);
#define CALL0(a) ((unsigned (*)(void))test_select_method((uintptr_t)(a)))
#define CALL1(a) ((unsigned (*)(unsigned))test_select_method((uintptr_t)(a)))
#define CALL2(a) ((unsigned (*)(unsigned,unsigned))test_select_method((uintptr_t)(a)))
#define CALL3(a) ((unsigned (*)(unsigned,unsigned,unsigned))test_select_method((uintptr_t)(a)))
#define CALL4(a) ((unsigned (*)(unsigned,unsigned,unsigned,unsigned))test_select_method((uintptr_t)(a)))
#define CALL5(a) ((unsigned (*)(unsigned,unsigned,unsigned,unsigned,unsigned))test_select_method((uintptr_t)(a)))
/* The file of the shutdown picture on the test card: its bytes, its length
   (0 without the file), the place of the next read, and the number of
   checks of the file. goodbye_picture.h, which the harness writes, holds a
   picture of the site (grkit_core::goodbye::encode). */
#include "goodbye_picture.h"
static unsigned char goodbye_card[sizeof test_goodbye_picture + 64];
static unsigned goodbye_length, goodbye_at, goodbye_reads;
static unsigned test_goodbye_size(const char *path)
{
    assert(!strcmp(path, "C:\\GRKIT\\GOODBYE.JPG"));
    ++goodbye_reads;
    return goodbye_length;
}
static int test_goodbye_read(unsigned file, unsigned char *buf, unsigned size, unsigned *len)
{
    assert(file == 7);
    *len = goodbye_length - goodbye_at < size ? goodbye_length - goodbye_at : size;
    memcpy(buf, goodbye_card + goodbye_at, *len);
    goodbye_at += *len;
    return 0;
}
#define GOODBYE_FILE_SIZE(path) test_goodbye_size(path)
#define GOODBYE_FILE_OPEN(path) (goodbye_at = 0, 7)
#define GOODBYE_FILE_READ(file, buf, size, len) test_goodbye_read((file), (buf), (size), (len))
#define GOODBYE_FILE_CLOSE(file) ((void)(file))
/* The picture of the site on the card, `length` bytes of it. */
static void goodbye_card_picture(unsigned length)
{
    memcpy(goodbye_card, test_goodbye_picture, sizeof test_goodbye_picture);
    goodbye_length = length;
}
/* The place of the bytes `marker` in the picture of the card. */
static unsigned goodbye_card_find(unsigned char a, unsigned char b)
{
    for (unsigned i = 0; i + 1 < goodbye_length; ++i)
        if (goodbye_card[i] == a && goodbye_card[i + 1] == b) return i;
    assert(0);
    return 0;
}
/* The photo that playback shows (runtime/playback_info.h): its path, the
   path in the contents of playback when it differs, its file, and the
   controller of playback; the reads of the file, the redraws of the canvas,
   and the timers of the poll. */
static const char *playback_test_path, *playback_test_contents;
static unsigned char playback_test_file[8192];
static unsigned playback_test_bytes, playback_test_controller;
static unsigned playback_reads, playback_redraws, playback_timers;
static unsigned test_playback_file(const unsigned char *path, unsigned offset, unsigned char *buf, unsigned size)
{
    unsigned n = offset < playback_test_bytes ? playback_test_bytes - offset : 0;
    assert(!strcmp((const char *)path, playback_test_path));
    ++playback_reads;
    if (n > size) n = size;
    memcpy(buf, playback_test_file + offset, n);
    return n;
}
#define PLAYBACK_FILE(path, offset, buf, size) test_playback_file((path), (offset), (buf), (size))
#define PLAYBACK_PATH_SHOWN(path) (strcpy((char *)(path), playback_test_contents ? playback_test_contents : playback_test_path), 1U)
/* The folder and file number of the playback metadata: those of the photo. */
static unsigned test_digits(const char *text, unsigned count)
{
    unsigned value = 0;
    while (count--) value = value * 10 + (unsigned)(*text++ - '0');
    return value;
}
static unsigned test_shown_number(void)
{
    size_t n = strlen(playback_test_path);
    return test_digits(playback_test_path + 8, 3) << 16 | test_digits(playback_test_path + n - 8, 4);
}
#define PLAYBACK_SHOWN_NUMBER() test_shown_number()
#define PLAYBACK_CONTROLLER_OF() (playback_test_controller)
#define PLAYBACK_INVALIDATE(view) ((void)(view), ++playback_redraws)
#define PLAYBACK_TIMER_START(ms) ((void)(ms), 0x20000U + ++playback_timers)
#define PLAYBACK_BARRIER() ((void)0)
/* The Standard parameter set of the development model (runtime/develop.h),
   one byte for each parameter kind. */
static uint8_t develop_model_set[17];
#define DEVELOP_SET(kind) develop_model_set[(kind)]
/* The fields of the development model that a recipe changes, and the number
   of times that the model passed its settings on
   (runtime/develop_recipe.h). */
static uint8_t develop_model_fields[0x900];
static unsigned develop_pushes;
#define DEVELOP_FIELD(at) develop_model_fields[(at)]
#define DEVELOP_PUSH() ((void)++develop_pushes)
/* The previews that the list asked for (runtime/menu.c: develop_preview_now). */
static __attribute__((unused)) unsigned develop_list_previews;
#define DEVELOP_LIST_PREVIEW(controller) ((void)(controller), (void)++develop_list_previews)
/* Whether a RAW development runs, for its copy of the settings
   (runtime/develop_settings.h). Only the tests of the GRKit list of the
   development turn it on. */
static unsigned develop_copy_running;
#define DEVELOP_COPY_RUNNING() (develop_copy_running)
/* The host icons at the address of the reset header, and a label table of
   zeros, in which each caption glyph is 0 wide and has no rows
   (runtime/recipe_card.h: CARD_MAP). */
#define TEST_HOST_ICONS 0x59003000U
static volatile unsigned *card_at(unsigned address);
#define CARD_MAP(address) card_at(address)
#include "menu.c"
static unsigned card_icons[GRKIT_HOST_ICON_COUNT * GRKIT_ICON_STRIDE / 4];
static unsigned card_labels[GRKIT_LABELS_SIZE / 4];
static volatile unsigned *card_at(unsigned address)
{
    if (address >= TEST_HOST_ICONS && address < TEST_HOST_ICONS + sizeof(card_icons)) {
        assert(!(address & 3));
        return &card_icons[(address - TEST_HOST_ICONS) / 4];
    }
    return card_labels;
}
static u32 control_words[GRKIT_CONTROL_PAYLOAD_BYTES / 4];
_Static_assert(SERVICES_SIZE <= sizeof(services_memory), "The test maps the services block");
static void native_set_record(const char *const *argv)
{
    ++native_sets_count;
    if (!strcmp(argv[2], NATIVE_TYPE_SETTING)) native_ic_value = native_type_shown;
}
/* The firmware side of the checkbox page (runtime/menu_settings.h): the
   allocation gives TEST_CHECK_PAGE, and the SelectMenuController constructor
   initializes its list of three rows, whose row kinds are at
   TEST_CHECK_KINDS. */
#define TEST_CHECK_PAGE (TEST_OBJECTS + 0x3000U)
#define TEST_CHECK_KINDS (TEST_OBJECTS + 0x3800U)
/* The native SelectMenuController methods of the test vtable. Start
   registers the canvases of the own page and fails when they are
   registered, as the firmware asserts in RegistCanvas; Stop unregisters
   them. */
#define TEST_SELECT_VTABLE (TEST_OBJECTS + 0x3e04U)
static unsigned own_registered, own_starts, own_stops, own_events;
static unsigned test_select_start(unsigned controller, unsigned id, unsigned arg, unsigned more)
{
    (void)id; (void)arg; (void)more;
    assert(controller == TEST_CHECK_PAGE && !own_registered);
    own_registered = 1;
    ++own_starts;
    return 0;
}
static unsigned test_select_stop(unsigned controller)
{
    assert(controller == TEST_CHECK_PAGE);
    own_registered = 0;
    ++own_stops;
    return 0;
}
static unsigned test_select_event(unsigned controller, unsigned event)
{
    (void)controller; (void)event;
    ++own_events;
    return 0;
}
static uintptr_t test_select_method(uintptr_t address)
{
    if (address - TEST_METHODS >= 4U * CHECK_VTABLE_SLOTS) return address;
    switch ((address - TEST_METHODS) / 4) {
    case SELECT_START_SLOT: return (uintptr_t)test_select_start;
    case SELECT_STOP_SLOT: return (uintptr_t)test_select_stop;
    case SELECT_EVENT_SLOT: return (uintptr_t)test_select_event;
    }
    assert(!"A native method that the test has not");
    return 0;
}
static unsigned view_call(unsigned fn, unsigned a, unsigned b, unsigned c, unsigned d)
{
    (void)b; (void)c; (void)d;
#if defined(FW_CHECK_ITEM) && defined(FW_MENU_TABS)
    if (fn == FW_ALLOCATE) return TEST_CHECK_PAGE;
    if (fn == FW_SELECT_MENU_NEW) menu_check_lines(a + 0x100, TEST_CHECK_KINDS, 3, 50);
#else
    (void)fn; (void)a;
#endif
    return 0;
}
/* The flag word of a running RAW development (runtime/menu.c:
   develop_running) and the state of its model: no development runs. */
static unsigned develop_guard, develop_model_state;
/* The guard and the service of the power report (runtime/battery_percent.h). */
static unsigned power_guard, power_service;
/* The AF of the camera (runtime/focus.h): the settings domain, its control
   and payload with the lens distance at TEST_FOCUS, the millisecond ticks,
   and the lock byte of the last AF. */
#define TEST_FOCUS 0x5c000000U
static unsigned focus_memory[0x1000 / 4], focus_domain, focus_ticks, focus_hit;
static void test_focus_lens(int mm)
{
    focus_domain = TEST_FOCUS;
    focus_memory[0x518 / 4] = TEST_FOCUS + 0x600;
    focus_memory[0x600 / 4] = TEST_FOCUS + 0x700;
    focus_memory[(0x700 + FOCUS_LENS_MM) / 4] = (unsigned)mm;
}
/* An AF that ends with a lock or without one. */
static void test_focus_af(unsigned hit)
{
    focus_ticks += 100;
    menu_focus_state(FOCUS_RUNNING);
    ((unsigned char *)&focus_hit)[FOCUS_HIT & 3U] = (unsigned char)hit;
    focus_ticks += 300;
    menu_focus_state(FOCUS_DONE);
}
static unsigned *object_at(unsigned address)
{
    if (address == FW_SETTINGS_DOMAIN) return &focus_domain;
    if (address == (FOCUS_TICKS & ~3U)) return &focus_ticks;
    if (address == (FOCUS_HIT & ~3U)) return &focus_hit;
    if (address - TEST_FOCUS < sizeof focus_memory) return &focus_memory[(address - TEST_FOCUS) / 4];
    if (address == (FW_POWER_GUARD & ~3U)) return &power_guard;
    if (address == FW_POWER_HOLDER + POWER_SERVICE) return &power_service;
#ifdef FW_DEVELOP_GUARD
    if (address == (FW_DEVELOP_GUARD & ~3U)) return &develop_guard;
    if (address == FW_DEVELOP_MODEL + DEVELOP_STATE) return &develop_model_state;
#endif
    if (address >= FW_SUBMENU_KINDS && address < FW_SUBMENU_KINDS + sizeof(stock_kinds))
        return &stock_kinds[(address - FW_SUBMENU_KINDS) / 4];
    assert(address >= TEST_OBJECTS && address < TEST_OBJECTS + sizeof(object_memory) && !(address & 3));
    return &object_memory[(address - TEST_OBJECTS) / 4];
}
static unsigned char *mapped(unsigned address)
{
    unsigned services = (unsigned)(unsigned long)services_memory;
    if (address - TEST_RECORD < sizeof(record_memory)) return record_memory + (address - TEST_RECORD);
    if (address - services < sizeof(services_memory)) return (unsigned char *)services_memory + (address - services);
    return (unsigned char *)object_at(address & ~3U) + (address & 3U);
}
/* The page of module i (runtime/modules.h). */
#define MODULE(i) (*menu_page(test_header, (i)))
/* XPan, a crop on every camera. */
#define CROP_RATIO 1U
/* A page icon as its global ID. */
#define PAGE_ICON(module, row) module_icon((module), MODULE((module)).icon(test_header, (row)))
#define CURRENT_ICON(row) module_icon(current_index(test_header), current_module(test_header)->icon(test_header, (row)))

static volatile u32 test_header[GRKIT_HOST_HEADER_SIZE / 4];
static void record_native_aspect(unsigned id)
{
    native_requested_crop = test_header[GRKIT_HOST_FRAME_CROP / 4];
    ++native_sets;
    native_aspect_value = id;
}
static unsigned record_framing_request(void)
{
    requested_crop = test_header[GRKIT_HOST_FRAME_CROP / 4];
    return ++framing_requests;
}
static u16 text_arena[GRKIT_TEXT_SIZE / 2] __attribute__((aligned(4)));
static const u16 *text_at(u32 address)
{
    if (address >= TEST_PAGE_TEXT && address < TEST_PAGE_TEXT + sizeof(page_texts) / 64 * 128)
        return page_texts[(address - TEST_PAGE_TEXT) / 128];
    u32 offset = address - GRKIT_TEXT(test_header);
    assert(offset < GRKIT_TEXT_SIZE && !(offset & 1));
    return text_arena + offset / 2;
}
/* A menu string equals an ASCII string. */
static int same(const u16 *actual, const char *expected)
{
    u32 i = 0;
    for (; expected[i]; ++i) if (actual[i] != (u8)expected[i]) return 0;
    return actual[i] == 0;
}
/* Framing labels and summaries by ratio value, and the ratio value of each
   row of the target. */
static const char *const ratio_names[] = {"Off", "XPan 65:24", "16:9", "4:3", "2.35:1", "1:1", "5:4", "7:6", "3:4"};
static const char *const ratio_summaries[] = {"Framing: Off", "Framing: XPan", "Framing: 16:9", "Framing: 4:3",
                                              "Framing: 2.35:1", "Framing: 1:1", "Framing: 5:4", "Framing: 7:6",
                                              "Framing: 3:4"};
/* A value that no target offers. */
#define UNKNOWN_RATIO 9
_Static_assert(UNKNOWN_RATIO==GRKIT_CORE_ASPECT_VALUES,"a name for each ratio value");
static const u32 ratio_rows[] = {FRAMING_RATIO_ROWS};
#define ROW_COUNT ((u32)(sizeof(ratio_rows) / sizeof(ratio_rows[0])))
/* XPan: row 1, and a crop on every camera. */
#define CROP_ROW 1U
static const char *const guide_names[] = {"Off", "Thirds", "Center", "Golden Ratio", "Diagonals", "Thirds + Center"};
static void ascii(unsigned short *to, const char *from)
{
    while ((*to++ = (u8)*from++)) {}
}
static u32 text_count;
/* The bytes of one text list: a pointer for each language. */
#define TEXT_LIST (GRKIT_TEXT_LANGUAGES * 4U)
/* The camera address of a new page text. */
static u32 page_text(const char *text)
{
    assert(text_count < sizeof(page_texts) / sizeof(page_texts[0]));
    ascii(page_texts[text_count], text);
    return TEST_PAGE_TEXT + text_count++ * 128;
}
/* Register the choice page of module page slot `slot`, as INSTALL does: the
   page with its text in each language, its setting handle, and the global
   index of its tile 0. A page without rows (`names` 0) gets its rows from
   the core. */
/* The title list of a test page, after the 56 bytes of a page of ABI 2.5. */
#define PAGE_TITLES 0x38U
static void install_page(u32 slot, const char *title, const char *const *names, u32 rows, u32 handle, u32 tile)
{
    u32 page = TEST_PAGE + slot * TEST_PAGE_SIZE, titles = page + PAGE_TITLES, summaries = titles + TEXT_LIST,
        labels = summaries + rows * TEXT_LIST;
    char summary[64];
    assert(slot < TEST_PAGE_SLOTS && labels + rows * TEXT_LIST <= page + 0x200);
    const unsigned fields[] = {40, 1, 0, names ? 1 : 2, titles, names ? summaries : 0, names ? labels : 0, rows, 0, 0};
    for (u32 i = 0; i < 10; ++i) *page_at(page + i * 4) = fields[i];
    for (u32 language = 0; language < GRKIT_TEXT_LANGUAGES; ++language) {
        *page_at(titles + language * 4) = page_text(title);
        for (u32 value = 0; value < rows; ++value) {
            strcpy(summary, title);
            strcat(summary, ": ");
            strcat(summary, names[value]);
            *page_at(summaries + (value * GRKIT_TEXT_LANGUAGES + language) * 4) = page_text(summary);
            *page_at(labels + (value * GRKIT_TEXT_LANGUAGES + language) * 4) = page_text(names[value]);
        }
    }
    if (test_header[GRKIT_HOST_MODULE_PAGE_COUNT / 4] <= slot) test_header[GRKIT_HOST_MODULE_PAGE_COUNT / 4] = slot + 1;
    test_header[GRKIT_HOST_MODULE_PAGES / 4 + slot * GRKIT_MODULE_PAGE_WORDS] = page;
    test_header[GRKIT_HOST_MODULE_PAGES / 4 + slot * GRKIT_MODULE_PAGE_WORDS + 1] = handle;
    test_header[GRKIT_HOST_MODULE_PAGES / 4 + slot * GRKIT_MODULE_PAGE_WORDS + 2] = tile;
    test_header[GRKIT_HOST_MODULE_PAGES / 4 + slot * GRKIT_MODULE_PAGE_WORDS + 3] = GRKIT_TEXT_LANGUAGES;
}
static const char *const grain_names[] = {"Off", "Weak", "Medium", "Strong", "Extra Strong"};
/* The summaries of Framing, which name the ratios shorter. */
static const char *const ratio_values[] = {"Off", "XPan", "16:9", "4:3", "2.35:1", "1:1", "5:4", "7:6", "3:4"};
static const char *const stamp_names[] = {"Off", "'YY M D", "'YY M D H:MM", "M D 'YY", "D M 'YY", "D M 'YY H:MM"};
static const char *const look_names[] = {"Classic", "GR1s", "GR II"};
/* The rows of the native settings page of Date Imprint: STYLE, then LOOK. */
static void install_setting_rows(u32 slot)
{
    u32 page = TEST_PAGE + slot * TEST_PAGE_SIZE, rows = page + 0x200, texts = rows + 32;
    const char *const labels[2] = {"Date Style", "Date Look"};
    const char *const *values[2] = {stamp_names, look_names};
    const u32 counts[2] = {6, 3};
    *page_at(page + PAGE_SETTING_ROWS) = 2;
    *page_at(page + PAGE_SETTING_LIST) = rows;
    for (u32 r = 0; r < 2; ++r) {
        *page_at(rows + r * 16) = 16;
        /* INSTALL writes the handle of each row: STYLE is handle 1. */
        *page_at(rows + r * 16 + ROW_SETTING) = r + 1;
        *page_at(rows + r * 16 + ROW_LABEL) = texts;
        for (u32 language = 0; language < GRKIT_TEXT_LANGUAGES; ++language) *page_at(texts + language * 4) = page_text(labels[r]);
        texts += TEXT_LIST;
        *page_at(rows + r * 16 + ROW_VALUES) = texts;
        for (u32 value = 0; value < counts[r]; ++value)
            for (u32 language = 0; language < GRKIT_TEXT_LANGUAGES; ++language)
                *page_at(texts + (value * GRKIT_TEXT_LANGUAGES + language) * 4) = page_text(values[r][value]);
        texts += counts[r] * TEXT_LIST;
    }
    assert(texts <= page + TEST_PAGE_SIZE);
}
/* The settings rows of a Guides page modeled on modules/guides: STYLE (handle 0),
   COLOR (15), OPACITY (16), and DISP (17). */
static void install_guide_rows(u32 slot)
{
    u32 page = TEST_PAGE + slot * TEST_PAGE_SIZE, rows = page + 0x200, texts = rows + 64;
    static const char *const colors[] = {"Black", "White", "Yellow"}, *const opacities[] = {"50%", "100%"},
                             *const disp[] = {"On", "Off"};
    const char *const labels[4] = {"Style", "Color", "Opacity", "Hide with DISP"};
    const char *const *values[4] = {guide_names, colors, opacities, disp};
    const u32 counts[4] = {6, 3, 2, 2}, handles[4] = {0, 15, 16, 17};
    *page_at(page + PAGE_SETTING_ROWS) = 4;
    *page_at(page + PAGE_SETTING_LIST) = rows;
    for (u32 r = 0; r < 4; ++r) {
        *page_at(rows + r * 16) = 16;
        *page_at(rows + r * 16 + ROW_SETTING) = handles[r];
        *page_at(rows + r * 16 + ROW_LABEL) = texts;
        for (u32 language = 0; language < GRKIT_TEXT_LANGUAGES; ++language) *page_at(texts + language * 4) = page_text(labels[r]);
        texts += TEXT_LIST;
        *page_at(rows + r * 16 + ROW_VALUES) = texts;
        for (u32 value = 0; value < counts[r]; ++value)
            for (u32 language = 0; language < GRKIT_TEXT_LANGUAGES; ++language)
                *page_at(texts + (value * GRKIT_TEXT_LANGUAGES + language) * 4) = page_text(values[r][value]);
        texts += counts[r] * TEXT_LIST;
    }
    assert(texts <= page + TEST_PAGE_SIZE);
}
/* The official modules (modules/), as INSTALL registers them in their root
   order: Film Look, a page of CORE.TONE with rows from the core;
   Framing, a page and layers of CORE.ASPECT; Guides, its STYLE setting and
   a layer; Date Imprint, its STYLE and LOOK settings, a page with native
   settings rows, and a filter; Grain, a page of CORE.GRAIN. */
static void install_modules(void)
{
    install_page(0, "Film Look", 0, 0, GRKIT_CORE_TONE, 0);
    install_page(1, "Framing", ratio_values, 9, GRKIT_CORE_ASPECT, 0);
    install_page(2, "Guides", guide_names, 6, 0, 7);
    install_page(3, "Date Imprint", stamp_names, 6, 1, 13);
    install_setting_rows(3);
    install_page(4, "Grain", grain_names, 5, GRKIT_CORE_GRAIN, 19);
    /* The labels of Framing name the ratios in full. */
    for (u32 value = 0; value < 9; ++value)
        for (u32 language = 0; language < GRKIT_TEXT_LANGUAGES; ++language)
            *page_at(PAGE_WORD(TEST_PAGE + TEST_PAGE_SIZE, PAGE_LABELS) + (value * GRKIT_TEXT_LANGUAGES + language) * 4) =
                page_text(ratio_names[value]);
    memset(settings_memory, 0, sizeof settings_memory);
    settings_memory[0] = 3; settings_memory[4] = 6; settings_memory[7] = 6; settings_memory[10] = 3;
    test_header[GRKIT_HOST_MODULE_SETTINGS / 4] = TEST_SETTINGS;
    test_header[GRKIT_HOST_CAPABILITIES / 4] = 1U << (GRKIT_CORE_TONE - GRKIT_CORE_SETTING_BASE) |
                                               1U << (GRKIT_CORE_ASPECT - GRKIT_CORE_SETTING_BASE) |
                                               1U << (GRKIT_CORE_GRAIN - GRKIT_CORE_SETTING_BASE);
    test_header[GRKIT_HOST_MODULE_LAYER_COUNT / 4] = 1;
    test_header[GRKIT_HOST_MODULE_LAYERS / 4] = 0x5e000001;
    test_header[GRKIT_HOST_MODULE_LAYERS / 4 + 1] = 0;
    test_header[GRKIT_HOST_MODULE_LAYERS / 4 + 2] = 20U << 16 | 1;
}
/* The root rows of the module pages, then About. */
#define IMAGE_ROW 0U
#define IMAGE_MODULE MODULE_PAGE(0)
#define FRAMING_ROW 1U
#define FRAMING_MODULE MODULE_PAGE(1)
#define FRAMING_TILE(n) GRKIT_ICON_MODULE_TILE(n)
#define GUIDES_ROW 2U
#define GUIDES_MODULE MODULE_PAGE(2)
#define GUIDE_TILE(n) GRKIT_ICON_MODULE_TILE(7 + (n))
#define DATE_ROW 3U
#define DATE_MODULE MODULE_PAGE(3)
#define DATE_TILE(n) GRKIT_ICON_MODULE_TILE(13 + (n))
#define GRAIN_ROW 4U
#define GRAIN_MODULE MODULE_PAGE(4)
#define GRAIN_TILE(n) GRKIT_ICON_MODULE_TILE(19 + (n))
#define ALL_PAGES 5U
static u32 native_changes;
static u32 native_applies;
static u32 native_events;
volatile u32 *menu_header(void) { return test_header; }
u32 menu_event_original(u32 controller, const u16 *event)
{ (void)controller; (void)event; ++native_events; return 42; }
void menu_exit_original(u32 controller) { (void)controller; }
u32 menu_destroy_original(u32 controller) { return controller; }
void menu_refresh_original(u32 controller) { (void)controller; }
void menu_changed_original(u32 controller) { (void)controller; ++native_changes; }
void menu_apply_original(u32 controller) { (void)controller; ++native_applies; }
/* The firmware AF tables are not in host memory: no test turns on Low-Light AF. */
void focus_scale(u32 at, u32 count) { (void)at; (void)count; }

/* Each block starts from this state: the label table, the official modules,
   five effect records with their icons, and no other memory, setting, call,
   or header field. */
static void reset(void)
{
    memset((void *)test_header, 0, sizeof test_header);
    memset(text_arena, 0, sizeof text_arena);
    memset(services_memory, 0, sizeof services_memory);
    memset(object_memory, 0, sizeof object_memory);
    memset(stock_kinds, 0, sizeof stock_kinds);
    memset(settings_memory, 0, sizeof settings_memory);
    memset(manage_memory, 0, sizeof manage_memory);
    memset(page_memory, 0, sizeof page_memory);
    memset(page_texts, 0, sizeof page_texts);
    text_count = 0;
    view_calls = 0;
    framing_requests = requested_crop = native_aspect_value = native_sets = native_requested_crop = live_view_stops = 0;
    native_changes = native_applies = native_events = 0;
    test_language = test_movie = 0;
    develop_copy_running = 0;
    assert(sizeof(menu_text_table) <= GRKIT_TEXT_SUMMARY);
    memcpy(text_arena, menu_text_table, sizeof(menu_text_table));
    test_header[GRKIT_HOST_COUNT / 4] = 5;
    /* Older modules keep their implicit tone slot. Explicit registrations
       are exercised separately below. */
    test_header[GRKIT_HOST_LEGACY_TONE_OWNER / 4] = TEST_PAGE;
    /* The official modules are loaded. */
    install_modules();
    test_header[GRKIT_HOST_OFF_ICON / 4] = 0x59001000;
    test_header[GRKIT_HOST_GRKIT_ICON / 4] = TEST_HOST_ICONS;
    test_header[GRKIT_HOST_RECORDS / 4] = 0x59005000;
}

static void the_root_reads_off_without_a_committed_effect(void)
{
    volatile u32 slot[2];
    reset();
    descriptor(slot, grkit_title);
    assert(slot[0] == 0x106);
    assert(selected_icon(test_header) == GRKIT_ICON_OFF);
    descriptor(slot, MODULE(0).summary(test_header));
    assert(same(MODULE(0).summary(test_header), "Film Look: Off") && slot[0] == 0x10f);
    assert(same(MODULE(0).title(test_header), "Film Look"));
    /* The root row shows tile 0 of the module for Off; the Off row of the
       page keeps the Off icon. A module without tiles shows Off. */
    test_header[GRKIT_HOST_MENU_LEVEL / 4] = MENU_ROOT;
    assert(MODULE(0).icon(test_header, 0) == GRKIT_ICON_MODULE_TILE(0));
    test_header[GRKIT_HOST_MODULE_PAGES / 4 + 2] = MANAGE_NO_TILE;
    assert(MODULE(0).icon(test_header, 0) == GRKIT_ICON_OFF);
    test_header[GRKIT_HOST_MODULE_PAGES / 4 + 2] = 0;
    test_header[GRKIT_HOST_MENU_LEVEL / 4] = MENU_MODULE;
    assert(MODULE(0).icon(test_header, 0) == GRKIT_ICON_OFF);
    test_header[GRKIT_HOST_MENU_LEVEL / 4] = 0;
}

static void each_language_reads_its_own_texts_and_font(void)
{
    reset();
    /* Each language reads its own strings, and an unknown language reads English. */
    for (u32 language = 0; language < GRKIT_TEXT_LANGUAGES + 2; ++language) {
        u32 table = language < GRKIT_TEXT_LANGUAGES ? language : 0;
        test_language = language;
        for (u32 id = 0; id < GRKIT_TEXT_STRINGS; ++id)
            assert(text(test_header, id) == text_arena + text_arena[table * GRKIT_TEXT_STRINGS + id] / 2);
    }
    test_language = 2;
    assert(!same(text(test_header, TEXT_IMAGE_OFF_SUMMARY), "Film Look: Off"));
    /* The text hooks select the font of the text language. */
    assert(menu_table_index() == 18);
    test_language = 1;
    assert(menu_table_index() == 19);
    test_language = 3;
    assert(menu_table_index() == 0);
    test_language = 4;
    assert(menu_table_index() == 17);
    test_language = 5;
    assert(menu_table_index() == 4);
    test_language = 7;
    assert(menu_table_index() == 1);
    test_language = 0;
    assert(menu_table_index() == 1);
}

/* A module of ABI 2.7 or earlier has 5 languages: a later menu language
   shows its English text, and its lists have 5 texts for each value. The UI
   texts follow the languages of the module whose code calls the service. */
static void a_module_without_the_menu_language_shows_english(void)
{
    static const char *const titles[] = {"en", "zh-Hans", "zh-Hant", "ja", "ko", "es"};
    volatile u32 *h = test_header;
    const u32 page = TEST_PAGE + GUIDES_MODULE * TEST_PAGE_SIZE, list = page + 0x300;
    reset();
    for (u32 l = 0; l < GRKIT_TEXT_LANGUAGES; ++l) *page_at(page + PAGE_TITLES + l * 4) = page_text(titles[l]);
    test_language = 5;
    assert(same(MODULE(GUIDES_MODULE).title(h), "es"));
    h[GRKIT_HOST_MODULE_PAGES / 4 + GUIDES_MODULE * GRKIT_MODULE_PAGE_WORDS + 3] = GRM_LANGUAGES_BEFORE;
    assert(same(MODULE(GUIDES_MODULE).title(h), "en"));
    for (u32 i = 0; i < 2 * GRM_LANGUAGES_BEFORE; ++i) *page_at(list + i * 4) = page_text(i < GRM_LANGUAGES_BEFORE ? "zero" : "one");
    *page_at(page + PAGE_LABELS) = list;
    assert(same(MODULE(GUIDES_MODULE).label(h, 1), "one"));
    test_language = 4;
    assert(same(MODULE(GUIDES_MODULE).title(h), "ko"));
    test_language = 0;
    h[GRKIT_HOST_MANAGE / 4] = TEST_MANAGE;
    manage_memory[0] = 1;
    manage_memory[MANAGE_ENTRY(0) + MANAGE_CODE / 4] = 0x5e000000;
    manage_memory[MANAGE_ENTRY(0) + MANAGE_CODE_END / 4] = 0x5e001000;
    manage_memory[MANAGE_ENTRY(0) + MANAGE_LANGUAGES / 4] = GRM_LANGUAGES_BEFORE;
    assert(manage_languages_at(h, 0x5e000800) == GRM_LANGUAGES_BEFORE);
    assert(manage_languages_at(h, 0x5e001000) == GRKIT_TEXT_LANGUAGES);
    assert(manage_languages_at(h, 0) == GRKIT_TEXT_LANGUAGES);
}

static void the_viewfinder_shows_the_committed_record(void)
{
    reset();
    assert(menu_viewfinder_icon_select(0x166, 0) == 0x166);
    assert(menu_viewfinder_icon_select(0, 0) == 0);
    test_header[GRKIT_HOST_ACTIVE / 4] = 0x59005000 + 3 * GRKIT_RECORD_SIZE;
    assert(selected_icon(test_header) == 0x8003);
    /* The summary of record 3 is its slot in the menu language. */
    for (u32 language = 0; language < GRKIT_TEXT_LANGUAGES; ++language) {
        test_language = language;
        assert(MODULE(0).summary(test_header) ==
               text_arena + (GRKIT_TEXT_SUMMARY + (language * GRKIT_TEXT_RECORDS + 3) * GRKIT_SUMMARY_UNITS * 2) / 2);
    }
    test_language = 0;
    assert(menu_viewfinder_icon_select(0x166, 0) == 0x8003);
    assert(menu_viewfinder_icon_select(0x166, 1) == 0x8003);
    test_header[GRKIT_HOST_ACTIVE / 4] += 4;
    assert(menu_viewfinder_icon_select(0x167, 0) == 0x167);
    test_header[GRKIT_HOST_ACTIVE / 4] = 0;
}

static void fn_applies_to_effect_rows_of_film_look(void)
{
    reset();
    /* Fn and its hint apply to effect rows of Film Look only. */
    test_header[GRKIT_HOST_MENU_LEVEL / 4] = MENU_MODULE;
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = 0;
    assert(!parameters_row(test_header));
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = 2;
    assert(parameters_row(test_header));
    test_header[GRKIT_HOST_MODULE / 4] = 1;
    assert(!parameters_row(test_header));
    test_header[GRKIT_HOST_MODULE / 4] = 0;
    test_header[GRKIT_HOST_MENU_LEVEL / 4] = MENU_ROOT;
    assert(!parameters_row(test_header));
    /* On the root, Fn applies to the Film Look row while an effect is
       committed. Off and the rows of other modules have no parameters. */
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = 0;
    assert(!parameters_row(test_header));
    test_header[GRKIT_HOST_ACTIVE / 4] = 0x59005000 + 2 * GRKIT_RECORD_SIZE;
    assert(parameters_row(test_header));
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = 1;
    assert(!parameters_row(test_header));
    test_header[GRKIT_HOST_ACTIVE / 4] = 0;
    test_header[GRKIT_HOST_MENU_LEVEL / 4] = 0;
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = 0;
    assert(!parameters_row(test_header));
}

static void switch_presses_and_back_events_are_filtered(void)
{
    reset();
    assert(menu_press(2, 0));
    assert(!menu_press(1, 0));
    assert(!menu_press(2, 1));
    assert(!menu_press(2, 100));
    assert(back_event(test_header, EV_SWITCH, 1) == 1);
    assert(back_event(test_header, EV_SWITCH, 1) == 2);
    assert(back_event(test_header, 0x19d, 1) == 0);
    assert(back_event(test_header, EV_CONFIRM, 0) == 2);
    assert(back_event(test_header, EV_CONFIRM, 0) == 0);
    assert(back_event(test_header, EV_SWITCH, 0) == 0);
    assert(back_event(test_header, EV_SWITCH, 1) == 1);
    assert(back_event(test_header, EV_SWITCH_END, 1) == 0);
    assert(back_event(test_header, EV_CONFIRM, 1) == 0);
}

static void list_restoration_keeps_the_committed_effect(void)
{
    reset();
    /* List restoration changes level to native before rebuilding the rows. */
    test_header[GRKIT_HOST_ACTIVE / 4] = 0x59005000;
    test_header[GRKIT_HOST_MENU_CONTROLLER / 4] = 0x1000;
    test_header[GRKIT_HOST_MENU_REBUILDING / 4] = 1;
    menu_changed(0x1000);
    assert(native_changes == 0);
    assert(test_header[GRKIT_HOST_ACTIVE / 4] == 0x59005000);
    test_header[GRKIT_HOST_MENU_LEVEL / 4] = 1;
    menu_changed(0x1000);
    assert(native_changes == 0);
    test_header[GRKIT_HOST_MENU_LEVEL / 4] = 0;
    test_header[GRKIT_HOST_MENU_REBUILDING / 4] = 0;
    menu_changed(0x1000);
    assert(native_changes == 1);
    {
        const u16 confirm[] = {EV_CONFIRM};
        test_header[GRKIT_HOST_MENU_LEVEL / 4] = 0;
        test_header[GRKIT_HOST_BACK_PENDING / 4] = 1;
        assert(menu_event(0x1000, confirm) == 0);
        assert(native_events == 0);
        assert(test_header[GRKIT_HOST_BACK_PENDING / 4] == 0);
        assert(test_header[GRKIT_HOST_ACTIVE / 4] == 0x59005000);
    }
}

static void a_touch_on_a_grkit_row_keeps_the_native_slot_value(void)
{
    reset();
    /* A touch on a row of the ADJ list applies its row to the slot setting.
       On a GRKit page it selects the GRKit row instead; while a UI box is
       open, it does nothing. Neither writes the native slot. */
    test_header[GRKIT_HOST_SERVICES / 4] = TEST_SERVICES;
    test_header[GRKIT_HOST_MENU_CONTROLLER / 4] = 0x1000;
    test_header[GRKIT_HOST_MENU_LEVEL / 4] = MENU_ROOT;
    ui_word(test_header, UI_MODE)[0] = UI_MESSAGE;
    menu_apply(0x1000);
    assert(native_applies == 0);
    assert(test_header[GRKIT_HOST_MENU_LEVEL / 4] == MENU_ROOT);
    /* Another controller, and the native rows, apply as before. */
    menu_apply(0x2000);
    assert(native_applies == 1);
    test_header[GRKIT_HOST_MENU_LEVEL / 4] = 0;
    menu_apply(0x1000);
    assert(native_applies == 2);
}

static void the_adj_update_shows_no_slot_type_on_a_grkit_page(void)
{
    reset();
    /* The periodic ADJ update reads the slot type to show the exposure box.
       On a GRKit page it reads type 0: no box. */
    test_header[GRKIT_HOST_MENU_CONTROLLER / 4] = 0x1000;
    test_header[GRKIT_HOST_MENU_LEVEL / 4] = MENU_MODULE;
    assert(menu_tick_type(0x1000, 4) == 0);
}

static void the_event_ring_tells_menu_from_ok_and_adj(void)
{
    reset();
    /* The event ring distinguishes MENU's confirm from OK and ADJ press confirms. */
    test_header[GRKIT_HOST_MENU_EVENTS / 4] = 18;
    test_header[GRKIT_HOST_MENU_EVENT_RING / 4] = EV_SWITCH | (2 << 16);
    test_header[GRKIT_HOST_MENU_EVENT_RING / 4 + 1] = EV_CONFIRM;
    assert(after_menu_switch(test_header));
    test_header[GRKIT_HOST_MENU_EVENT_RING / 4] = EV_SWITCH_END;
    assert(!after_menu_switch(test_header));
    test_header[GRKIT_HOST_MENU_EVENT_RING / 4] = EV_ADJ_PRESS;
    assert(!after_menu_switch(test_header));
    /* An ADJ press is EV_ADJ_PRESS, then the confirm. OK and MENU are not. */
    assert(after_adj_press(test_header));
    test_header[GRKIT_HOST_MENU_EVENT_RING / 4] = EV_SWITCH_END | (2 << 16);
    assert(!after_adj_press(test_header));
    test_header[GRKIT_HOST_MENU_EVENT_RING / 4] = EV_SWITCH | (2 << 16);
    assert(!after_adj_press(test_header));
    test_header[GRKIT_HOST_MENU_EVENTS / 4] = 0;
    test_header[GRKIT_HOST_MENU_EVENT_RING / 4] = test_header[GRKIT_HOST_MENU_EVENT_RING / 4 + 1] = 0;
#ifdef EV_FN_ACTION
    /* GR IV: the Fn press that opens a GRKit parameter page also sends the
       native Fn action, which must not open the native page. */
    {
        const u16 action[] = {EV_FN_ACTION};
        u32 events = native_events;
        test_header[GRKIT_HOST_RETURN / 4] = RETURN_OPENING;
        assert(menu_event(0x1000, action) == 0);
        test_header[GRKIT_HOST_RETURN / 4] = RETURN_PARAMETERS | RETURN_ROOT;
        assert(menu_event(0x1000, action) == 0);
        assert(native_events == events);
        test_header[GRKIT_HOST_RETURN / 4] = 0;
        test_header[GRKIT_HOST_MENU_EVENTS / 4] = 0;
        test_header[GRKIT_HOST_MENU_EVENT_RING / 4] = test_header[GRKIT_HOST_MENU_EVENT_RING / 4 + 1] = 0;
    }
#endif
}

static void playback_matches_private_tags_only(void)
{
    reset();
    /* Playback matches only extracted non-native tags with the private code bit. */
    u32 count = test_header[GRKIT_HOST_COUNT / 4];
    assert(playback_icon(test_header, 0) == 0);
    assert(playback_icon(test_header, 5) == 0);
    assert(playback_icon(test_header, 0x10000 | 0x7eff) == 0);
    assert(playback_icon(test_header, 0x20000 | 0x7f00) == 0);
    test_header[GRKIT_HOST_COUNT / 4] = 0;
    assert(playback_icon(test_header, 0x10000 | 0x7f00) == 0);
    test_header[GRKIT_HOST_COUNT / 4] = count;
}

static void icons_toolbar_and_edges_map_their_ids(void)
{
    reset();
    assert(!native_action_release(10, 0));
    assert(!native_action_release(0, 1));
    assert(native_action_release(10, 1));
    assert(menu_icon(GRKIT_ICON_GRKIT) == 0x59003000);
    /* The Version icon follows the GRKit icon in chunk 0. */
    assert(menu_icon(GRKIT_ICON_VERSION) == 0x59003000 + GRKIT_ICON_STRIDE);
    assert(toolbar_x(0, 0) == 415 && toolbar_x(0, 5) == 665);
    /* Two entries of modules move the native cells left by two cells: the
       entries take x 565 and 615, and GRKit stays at the right edge. */
    assert(toolbar_x(2, 0) == 315 && toolbar_x(2, 5) == 565 && toolbar_x(2, 6) == 615 && toolbar_x(2, 7) == 665);
    assert(menu_icon(GRKIT_ICON_OFF) == 0x59001000);
    assert(menu_icon(0x166) == 0);
    assert(menu_icon(0x8005) == 0);
    assert(menu_icon(0xffff) == 0);
    assert(wrapped_edge(EV_RIGHT, 3, 0) == 2);
    assert(wrapped_edge(EV_LEFT, 1, 4) == 1);
    assert(wrapped_edge(EV_RIGHT, 1, 2) == 0);
    assert(wrapped_edge(EV_LEFT, 3, 2) == 0);
    assert(wrapped_edge(0x35, 4, 0) == 0);
    assert(advance_from_private(EV_RIGHT, 1) == 1);
    assert(advance_from_private(EV_LEFT, 1) == 0);
    assert(advance_from_private(EV_RIGHT, 2) == 0);
    assert(advance_from_private(EV_LEFT, 2) == 1);
    /* ADJ that reopens GRKit after a power-on has no edge: Left and Right
       find the neighbor slots as after a touch. A known edge stays. */
    assert(reopen_edge(0) == 3);
    assert(reopen_edge(1) == 1 && reopen_edge(2) == 2 && reopen_edge(3) == 3);
}

/* A half-press on the Fn adjustments page changes to the shooting screen,
   and the release changes back and starts the page again. The page must
   still edit the effect, not the native Image Control settings. Any other
   screen ends the session, so a later native page edits the native ones. */
static void a_half_press_keeps_the_parameter_session(void)
{
    const u32 record = 0x59005000;
    reset();
    test_header[GRKIT_HOST_PARAMETERS / 4] = record | 1U;
    menu_parameter_controller(test_header, IC_PARAMETERS_CONTROLLER);
    menu_parameter_started(test_header);
    assert(menu_parameter_session() == record);
    menu_parameter_controller(test_header, SHOOTING_CONTROLLER);
    assert(menu_parameter_session() == record);
    menu_parameter_controller(test_header, IC_PARAMETERS_CONTROLLER);
    menu_parameter_started(test_header);
    assert(menu_parameter_session() == record);
    /* The page ends at ADJ (menu_settings_controller calls this on each
       controller change): a native page that ADJ opens later has no
       session. */
    menu_parameter_controller(test_header, 0x2000000);
    assert(menu_parameter_session() == 0 && test_header[GRKIT_HOST_PARAMETERS / 4] == 0);
    menu_parameter_started(test_header);
    assert(menu_parameter_session() == 0);
    /* A native page with no session stays native through a half-press. */
    menu_parameter_controller(test_header, SHOOTING_CONTROLLER);
    menu_parameter_controller(test_header, IC_PARAMETERS_CONTROLLER);
    menu_parameter_started(test_header);
    assert(menu_parameter_session() == 0);
    /* A record that waits for its page stays through the change to it. */
    test_header[GRKIT_HOST_PARAMETERS / 4] = record | 1U;
    menu_parameter_controller(test_header, IC_PARAMETERS_CONTROLLER);
    assert(test_header[GRKIT_HOST_PARAMETERS / 4] == (record | 1U));
    test_header[GRKIT_HOST_PARAMETERS / 4] = 0;
}

/* A native look keeps its Fn defaults in the record: the page shows the
   default plus the stored change, and a stored zero is the default. */
static void fn_values_add_the_defaults_of_a_native_look(void)
{
    const u32 record = TEST_OBJECTS + 0x2000U;
    reset();
    for (u32 k = 0; k < 9; ++k) {
        BYTE(record, GRKIT_RECORD_PARAMETERS + k) = 0;
        BYTE(record, GRKIT_RECORD_FN_DEFAULTS + k) = 0;
    }
    /* Contrast +3 and shadow -2, each its shown value mod 9. */
    BYTE(record, GRKIT_RECORD_FN_DEFAULTS + 3) = 3;
    BYTE(record, GRKIT_RECORD_FN_DEFAULTS + 5) = 7;
    test_header[GRKIT_HOST_PARAMETERS / 4] = record;
    /* The getter gives the native value 0..8 plus 1. */
    assert(menu_parameter_get(0) == 4 + 1);
    assert(menu_parameter_get(3) == 7 + 1);
    assert(menu_parameter_get(5) == 2 + 1);
    /* The default stores zero; the ends of the native range store their change. */
    assert(menu_parameter_set(3, 7) && BYTE(record, GRKIT_RECORD_PARAMETERS + 3) == 0);
    assert(menu_parameter_set(3, 8) && BYTE(record, GRKIT_RECORD_PARAMETERS + 3) == 1);
    assert(menu_parameter_get(3) == 8 + 1);
    assert(menu_parameter_set(3, 0) && BYTE(record, GRKIT_RECORD_PARAMETERS + 3) == 2);
    assert(menu_parameter_get(3) == 0 + 1);
    assert(menu_parameter_set(5, 8) && BYTE(record, GRKIT_RECORD_PARAMETERS + 5) == 6);
    assert(menu_parameter_get(5) == 8 + 1);
    /* A stored byte above 8 counts as no change. */
    BYTE(record, GRKIT_RECORD_PARAMETERS + 5) = 200;
    assert(menu_parameter_get(5) == 2 + 1);
    test_header[GRKIT_HOST_PARAMETERS / 4] = 0;
}

/* Toning (runtime/toning.h): adjustment 9 of a native look with its own red and
   blue curves in a tail slot. The page shows the three GR IV levels as values
   0 to 2, the look's own toning in the middle. A change makes the record
   curves from the slot, green + (own - green) x (2 + t) / 2, and clears the
   gamma key. */
static void toning_moves_red_and_blue_from_green(void)
{
#ifdef PARAMETER_TONING_BASE
    const u32 record = TEST_OBJECTS + 0x2000U, slot = TEST_OBJECTS + 0x3400U;
    reset();
    for (u32 k = 0; k < 9; ++k) {
        BYTE(record, GRKIT_RECORD_PARAMETERS + k) = 0;
        BYTE(record, GRKIT_RECORD_FN_DEFAULTS + k) = 0;
    }
    test_header[GRKIT_HOST_TAIL / 4] = slot - GRKIT_TONE_CURVES;
    BYTE(record, GRKIT_RECORD_TONE_SLOT) = 1;
    BYTE(record, GRKIT_RECORD_TONING) = 0;
    for (u32 i = 0; i < 256; ++i) {
        u32 green = 1000 + i * 40;
        HALF(record, GRKIT_RECORD_CURVES + 512 + i * 2) = (u16)green;
        HALF(slot, i * 2) = (u16)(green + 100);
        HALF(slot, 512 + i * 2) = (u16)(green - 200);
    }
    test_header[GRKIT_HOST_PARAMETERS / 4] = record;
    /* Its own toning reads as the middle level. */
    assert(menu_parameter_get(PARAMETER_TONING) == 1 + 1);
    /* The track follows the strongest tint up to mid-gray, not a highlight. */
    u32 colors[6];
    HALF(slot, 200 * 2) = (u16)(1000 + 200 * 40 - 4000);
    assert(toning_track_colors(record + GRKIT_RECORD_CURVES, slot, colors));
    const u32 track_colors[6] = {204, 195, 176, 252, 195, 80};
    assert(!memcmp(colors, track_colors, sizeof(colors)));
    HALF(slot, 200 * 2) = (u16)(1000 + 200 * 40 + 100);
    const struct { u32 value; u8 stored; u32 shown; int red, blue; } steps[] = {
        {2, 1, 2, 150, -300}, /* +1, the GR IV level 3 */
        {0, 8, 0, 50, -100},  /* -1, the GR IV level 1 */
        {5, 1, 2, 150, -300}, /* beyond the levels: the last one */
        {1, 0, 1, 100, -200}, /* its own toning again */
    };
    for (u32 s = 0; s < sizeof(steps) / sizeof(steps[0]); ++s) {
        test_header[GRKIT_HOST_GAMMA_KEY / 4] = 0x1234567U;
        assert(menu_parameter_set(PARAMETER_TONING, steps[s].value));
        assert(BYTE(record, GRKIT_RECORD_TONING) == steps[s].stored);
        assert(menu_parameter_get(PARAMETER_TONING) == steps[s].shown + 1);
        assert(test_header[GRKIT_HOST_GAMMA_KEY / 4] == 0);
        for (u32 i = 0; i < 256; i += 51) {
            int green = 1000 + (int)i * 40;
            assert(HALF(record, GRKIT_RECORD_CURVES + i * 2) == green + steps[s].red);
            assert(HALF(record, GRKIT_RECORD_CURVES + 1024 + i * 2) == green + steps[s].blue);
            assert(HALF(record, GRKIT_RECORD_CURVES + 512 + i * 2) == green);
        }
    }
    /* A value that an earlier GRKit stored beyond the levels takes the nearest one. */
    BYTE(record, GRKIT_RECORD_TONING) = 4;
    assert(menu_parameter_get(PARAMETER_TONING) == 2 + 1);
    BYTE(record, GRKIT_RECORD_TONING) = 5;
    assert(menu_parameter_get(PARAMETER_TONING) == 0 + 1);
    /* The row text gives the level as GR IV shows it. */
    const u32 text = TEST_OBJECTS + 0x3900U;
    WORD(text, 0) = 0xffffffffU;
    BYTE(record, GRKIT_RECORD_TONING) = 8;
    assert(menu_parameter_toning_label(text) == 1 && BYTE(text, 0) == '1' && !BYTE(text, 1));
    BYTE(record, GRKIT_RECORD_TONING) = 0;
    assert(menu_parameter_toning_label(text) == 1 && BYTE(text, 0) == '2');
    BYTE(record, GRKIT_RECORD_TONING) = 1;
    assert(menu_parameter_toning_label(text) == 1 && BYTE(text, 0) == '3');
    /* The marker of each slider shows the default: the middle level of Toning,
       and the Fn default of an adjustment as a native value. */
    assert(menu_parameter_mark(PARAMETER_TONING) == 1 + 1);
    BYTE(record, GRKIT_RECORD_FN_DEFAULTS + 3) = 1;     /* Contrast +1 */
    BYTE(record, GRKIT_RECORD_FN_DEFAULTS + 5) = 9 - 3; /* Shadow -3 */
    assert(menu_parameter_mark(3) == 5 + 1);
    assert(menu_parameter_mark(5) == 1 + 1);
    assert(menu_parameter_mark(0) == 4 + 1);
    BYTE(record, GRKIT_RECORD_FN_DEFAULTS + 3) = 0;
    BYTE(record, GRKIT_RECORD_FN_DEFAULTS + 5) = 0;
    /* The snapshot holds Toning in its row kind. */
    const u32 model = TEST_OBJECTS + 0x3800U;
    BYTE(record, GRKIT_RECORD_TONING) = 1;
    menu_parameter_page_snapshot(model);
    assert(BYTE(model, MODEL_SNAPSHOT + PARAMETER_TONING_KIND) == 2);
    /* Without a slot, the native getter, setter, marker, and text run. */
    BYTE(record, GRKIT_RECORD_TONE_SLOT) = 0;
    assert(menu_parameter_get(PARAMETER_TONING) == 0);
    assert(!menu_parameter_set(PARAMETER_TONING, 2));
    assert(BYTE(record, GRKIT_RECORD_TONING) == 1);
    assert(menu_parameter_mark(PARAMETER_TONING) == 0);
    assert(menu_parameter_toning_label(text) == 0);
    /* Without a session, every marker is native. */
    test_header[GRKIT_HOST_PARAMETERS / 4] = 0;
    assert(menu_parameter_mark(3) == 0);
#endif
}

/* The parameter page of a RAW development, while the Standard set holds an
   effect with Toning (runtime/develop.h): the rows with Toning, the markers
   of the effect, the levels 1 to 3, and curves of the development that
   follow the Toning of the set, while the record keeps its own. */
static void develop_toning_follows_the_set(void)
{
#if defined(DEVELOP_PARAMETERS) && defined(PARAMETER_TONING_STEP)
    const u32 record = TEST_OBJECTS + 0x2000U, slot = TEST_OBJECTS + 0x3400U;
    const u32 curves = slot - GRKIT_TONE_CURVES + GRKIT_DEVELOP_CURVES;
    reset();
    for (u32 k = 0; k < 9; ++k) BYTE(record, GRKIT_RECORD_FN_DEFAULTS + k) = 0;
    test_header[GRKIT_HOST_TAIL / 4] = slot - GRKIT_TONE_CURVES;
    BYTE(record, GRKIT_RECORD_TONE_SLOT) = 1;
    BYTE(record, GRKIT_RECORD_TONING) = 0;
    for (u32 i = 0; i < 256; ++i) {
        u32 green = 1000 + i * 40;
        HALF(record, GRKIT_RECORD_CURVES + i * 2) = (u16)(green + 100);
        HALF(record, GRKIT_RECORD_CURVES + 512 + i * 2) = (u16)green;
        HALF(record, GRKIT_RECORD_CURVES + 1024 + i * 2) = (u16)(green - 200);
        HALF(slot, i * 2) = (u16)(green + 100);
        HALF(slot, 512 + i * 2) = (u16)(green - 200);
    }
    test_header[GRKIT_HOST_DEVELOP_FILLED / 4] = record;
    /* The rows with Toning replace the Standard rows only. */
    assert(menu_develop_toning_base(0) == PARAMETER_TONING_BASE);
    assert(menu_develop_toning_base(3) == 3);
    /* The markers of the effect. */
    BYTE(record, GRKIT_RECORD_FN_DEFAULTS + 6) = 9 - 3; /* Sharpness -3 */
    assert(menu_develop_mark(6) == 1 + 1 && menu_develop_mark(0) == 4 + 1);
    assert(menu_develop_mark(PARAMETER_TONING) == 1 + 1);
    BYTE(record, GRKIT_RECORD_FN_DEFAULTS + 6) = 0;
    /* The text of a set value. */
    const u32 text = TEST_OBJECTS + 0x3900U;
    assert(menu_develop_toning_label(text, 2) == 1 && BYTE(text, 0) == '3' && !BYTE(text, 1));
    assert(menu_develop_toning_label(text, 0) == 1 && BYTE(text, 0) == '1');
    /* The own level of the record needs no curves of the development. */
    develop_model_set[PARAMETER_TONING_KIND] = 1;
    test_header[GRKIT_HOST_GAMMA_KEY / 4] = 0x1234567U;
    menu_develop_toning_changed();
    assert(test_header[GRKIT_HOST_DEVELOP_TONED / 4] == 0 && test_header[GRKIT_HOST_GAMMA_KEY / 4] == 0);
    /* Levels 3 and 1: the curves of the development tone red and blue, and
       the record keeps its own curves. */
    const struct { u8 value; int red, blue; } levels[] = {{2, 150, -300}, {0, 50, -100}};
    for (u32 l = 0; l < 2; ++l) {
        develop_model_set[PARAMETER_TONING_KIND] = levels[l].value;
        test_header[GRKIT_HOST_GAMMA_KEY / 4] = 0x1234567U;
        menu_develop_toning_changed();
        assert(test_header[GRKIT_HOST_DEVELOP_TONED / 4] == record && test_header[GRKIT_HOST_GAMMA_KEY / 4] == 0);
        for (u32 i = 0; i < 256; i += 51) {
            int green = 1000 + (int)i * 40;
            assert(HALF(curves, i * 2) == green + levels[l].red);
            assert(HALF(curves, 512 + i * 2) == green);
            assert(HALF(curves, 1024 + i * 2) == green + levels[l].blue);
            assert(HALF(record, GRKIT_RECORD_CURVES + i * 2) == green + 100);
        }
    }
    assert(BYTE(record, GRKIT_RECORD_TONING) == 0);
    /* The core stores Toning for Standard only, which the native setter
       refuses. */
    const u32 model = TEST_OBJECTS + 0x3a00U;
    BYTE(model, DEVELOP_CATEGORY) = 0;
    BYTE(model, DEVELOP_VALUES) = DEVELOP_STANDARD;
    develop_model_set[PARAMETER_TONING_KIND] = 1;
    assert(menu_develop_toning_store(model, 2) == 1 && develop_model_set[PARAMETER_TONING_KIND] == 2);
    BYTE(model, DEVELOP_VALUES) = DEVELOP_STANDARD + 1;
    assert(menu_develop_toning_store(model, 0) == 0 && develop_model_set[PARAMETER_TONING_KIND] == 2);
    BYTE(model, DEVELOP_VALUES) = DEVELOP_STANDARD;
    BYTE(model, DEVELOP_CATEGORY) = 1;
    assert(menu_develop_toning_store(model, 0) == 0 && develop_model_set[PARAMETER_TONING_KIND] == 2);
    BYTE(model, DEVELOP_CATEGORY) = 0;
    /* Without Toning, or without an effect in the set, the page is native. */
    BYTE(record, GRKIT_RECORD_TONE_SLOT) = 0;
    assert(menu_develop_toning_store(model, 0) == 0 && develop_model_set[PARAMETER_TONING_KIND] == 2);
    assert(menu_develop_toning_base(0) == 0 && menu_develop_toning_label(text, 2) == 0);
    menu_develop_toning_changed();
    assert(test_header[GRKIT_HOST_DEVELOP_TONED / 4] == 0);
    assert(menu_develop_mark(0) == 4 + 1);
    test_header[GRKIT_HOST_DEVELOP_FILLED / 4] = 0;
    assert(menu_develop_mark(0) == 0 && menu_develop_toning_base(0) == 0);
#endif
}

static void adj_exits_return_once_for_the_parameter_page(void)
{
    reset();
    /* ADJ exits once for the parameter page. An exit from GRKit, or MENU or OK
       that closed ADJ from GRKit, opens GRKit at the next ADJ. Any other exit
       ends the return. */
    assert(exit_return(RETURN_OPENING, 0) == RETURN_PARAMETERS);
    assert(exit_return(RETURN_CLOSING, 0) == RETURN_GRKIT);
    assert(exit_return(0, 1) == RETURN_GRKIT);
    assert(exit_return(0, 0) == 0);
    assert(exit_return(RETURN_GRKIT, 0) == 0);
    assert(exit_return(RETURN_PARAMETERS, 0) == 0);
    /* A page that Fn opened from the root keeps its mark until it returns. */
    assert(exit_return(RETURN_OPENING | RETURN_ROOT, 0) == (RETURN_PARAMETERS | RETURN_ROOT));
    assert(exit_return(RETURN_PARAMETERS | RETURN_ROOT, 0) == 0);
    assert(RETURN_STATE(RETURN_PARAMETERS | RETURN_ROOT) == RETURN_PARAMETERS);
    /* The page, the shooting screen of a half-press, and ADJ keep the return
       of an open page. Any other screen, such as playback, ends it. */
    test_header[GRKIT_HOST_RETURN / 4] = RETURN_PARAMETERS | RETURN_ROOT;
    menu_settings_controller(IC_PARAMETERS_CONTROLLER);
    menu_settings_controller(SHOOTING_CONTROLLER);
    menu_settings_controller(IC_PARAMETERS_CONTROLLER);
    assert(test_header[GRKIT_HOST_RETURN / 4] == (RETURN_PARAMETERS | RETURN_ROOT));
    menu_settings_controller(ADJ_CONTROLLER);
    assert(test_header[GRKIT_HOST_RETURN / 4] == (RETURN_PARAMETERS | RETURN_ROOT));
    menu_settings_controller(0x4000000);
    assert(!test_header[GRKIT_HOST_RETURN / 4]);
    /* ADJ that opens GRKit after an exit from GRKit keeps its return. */
    test_header[GRKIT_HOST_RETURN / 4] = RETURN_GRKIT;
    menu_settings_controller(0x4000000);
    assert(test_header[GRKIT_HOST_RETURN / 4] == RETURN_GRKIT);
    test_header[GRKIT_HOST_RETURN / 4] = 0;
    /* CORE.ADJ mirrors the sticky preference that menu_exit writes: 1 when
       the next ADJ opens GRKit, 0 when it opens as a native entry. A
       transient return to the parameter page does not change it. */
    assert(exit_return(0, 1) == RETURN_GRKIT);
    assert(exit_return(0, 0) == 0);
    assert(RETURN_STATE(exit_return(RETURN_OPENING, 0)) == RETURN_PARAMETERS);
    /* INSTALL restored CORE.ADJ = 1 (RETURN_POWERON). An ADJ that opened
       before INSTALL stays native, and its native exit keeps the return. An
       exit from GRKit sets RETURN_GRKIT. */
    assert(exit_return(RETURN_POWERON, 0) == RETURN_POWERON);
    assert(exit_return(RETURN_POWERON, 1) == RETURN_GRKIT);
    /* Only a change that opens ADJ turns it into RETURN_GRKIT, so that the
       ADJ refresh opens GRKit. The return to an open ADJ after a half-press
       (CONTROLLER_BACK) and other screens keep it. */
    test_header[GRKIT_HOST_RETURN / 4] = RETURN_POWERON;
    menu_settings_transition(0, SHOOTING_CONTROLLER, CONTROLLER_BACK);
    menu_settings_transition(0, ADJ_CONTROLLER, CONTROLLER_BACK);
    menu_settings_transition(0, 0x4000000, SHOOTING_CONTROLLER);
    assert(test_header[GRKIT_HOST_RETURN / 4] == RETURN_POWERON);
    menu_settings_transition(0, ADJ_CONTROLLER, SHOOTING_CONTROLLER);
    assert(test_header[GRKIT_HOST_RETURN / 4] == RETURN_GRKIT);
    assert(controller_return(RETURN_GRKIT, ADJ_CONTROLLER, SHOOTING_CONTROLLER) == RETURN_GRKIT);
    assert(controller_return(RETURN_PARAMETERS, ADJ_CONTROLLER, SHOOTING_CONTROLLER) == RETURN_PARAMETERS);
    test_header[GRKIT_HOST_RETURN / 4] = 0;
}

static void a_half_press_on_the_native_slot_selects_its_type(void)
{
    reset();
    /* ADJ keeps the native type when it opens, also when it returns after
       a half-press. Other screens do not change it. */
    native_ic_value = 12;
    menu_settings_transition(0, ADJ_CONTROLLER, SHOOTING_CONTROLLER);
    assert(test_header[GRKIT_HOST_ADJ_IC_TYPE / 4] == 12);
    native_ic_value = 3;
    menu_settings_transition(0, SHOOTING_CONTROLLER, CONTROLLER_BACK);
    assert(test_header[GRKIT_HOST_ADJ_IC_TYPE / 4] == 12);
    menu_settings_transition(0, ADJ_CONTROLLER, CONTROLLER_BACK);
    assert(test_header[GRKIT_HOST_ADJ_IC_TYPE / 4] == 3);
    native_ic_value = 0;
    /* A half-press on the native Image Control slot with another type
       selects it, as the native slot keeps the type under its cursor. */
    assert(native_ic_chosen(12, 3, 1, 1));
    /* The same type, which the slot writes again when it is selected, keeps
       the GRKit effect. */
    assert(!native_ic_chosen(12, 12, 1, 1));
    /* Another slot, a screen other than the shooting screen (playback, a
       mode change), or a type that was not readable keeps it. */
    assert(!native_ic_chosen(12, 3, 0, 1));
    assert(!native_ic_chosen(12, 3, 1, 0));
    assert(!native_ic_chosen(0, 3, 1, 1));
    assert(!native_ic_chosen(12, 0, 1, 1));
}

static void the_root_lists_the_official_modules(void)
{
    reset();
    /* The root lists the five official modules. Module management and the
       version are in the native MENU. Without effects, the page of Image
       Control does not show. */
    test_header[GRKIT_HOST_MENU_LEVEL / 4] = 1;
    assert(count(test_header) == 5);
    test_header[GRKIT_HOST_MENU_LEVEL / 4] = 2;
    assert(count(test_header) == 6);
    test_header[GRKIT_HOST_COUNT / 4] = 0;
    assert(count(test_header) == 1);
}

static void module_tiles_follow_the_effect_icons(void)
{
    reset();
    /* Registry routing leaves the existing effect record untouched. */
    test_header[GRKIT_HOST_ACTIVE / 4] = 0x59005000;
    test_header[GRKIT_HOST_COUNT / 4] = 5;
    /* Module tiles follow the effect icons in the chunks: slot
       GRKIT_HOST_ICON_COUNT + effects + n. */
    test_header[GRKIT_HOST_ICON_CHUNKS / 4] = 0x59100000;
    test_header[GRKIT_HOST_ICON_CHUNKS / 4 + 1] = 0x59200000;
    {
        u32 first = GRKIT_HOST_ICON_COUNT + 5;
        assert(menu_icon(GRKIT_ICON_MODULE_TILE(0)) == 0x59100000 + first * GRKIT_ICON_STRIDE);
        assert(menu_icon(GRKIT_ICON_MODULE_TILE(40 - first)) == 0x59200000);
        assert(menu_icon(GRKIT_ICON_MODULE_TILE(41 - first)) == 0x59200000 + GRKIT_ICON_STRIDE);
        /* A chunk that the installer did not allocate. */
        assert(menu_icon(GRKIT_ICON_MODULE_TILE(80 - first)) == 0);
        assert(menu_icon(GRKIT_ICON_MODULE_TILE(GRKIT_MODULE_TILES_MAX)) == 0);
    }
    /* The Modules tile follows the Version tile, and the icon IDs below it
       are not tiles. */
    assert(menu_icon(GRKIT_ICON_MODULES) == test_header[GRKIT_HOST_GRKIT_ICON / 4] + 2 * GRKIT_ICON_STRIDE);
    assert(menu_icon(GRKIT_ICON_MODULES_OFF) == test_header[GRKIT_HOST_GRKIT_ICON / 4] + 3 * GRKIT_ICON_STRIDE);
    assert(menu_icon(GRKIT_ICON_ROTATE) == test_header[GRKIT_HOST_GRKIT_ICON / 4] + 4 * GRKIT_ICON_STRIDE);
    /* The labels of the manual focus scale in feet follow the Fn hint. */
    assert(menu_icon(GRKIT_ICON_SCALE_FEET) == test_header[GRKIT_HOST_GRKIT_ICON / 4] + 5 * GRKIT_ICON_STRIDE);
    assert(menu_icon(GRKIT_ICON_SCALE_SIXTEEN) == test_header[GRKIT_HOST_GRKIT_ICON / 4] + 6 * GRKIT_ICON_STRIDE);
    /* Each host slot has its own ID, from the table of abi.h. */
    assert(menu_icon(BATTERY_ICON(1)) ==
           test_header[GRKIT_HOST_GRKIT_ICON / 4] + (GRKIT_ICON_SLOT_BATTERY + 1U) * GRKIT_ICON_STRIDE);
    assert(menu_icon(GRKIT_ICON_UPDATE) ==
           test_header[GRKIT_HOST_GRKIT_ICON / 4] + (GRKIT_ICON_SLOT_UPDATE - 1U) * GRKIT_ICON_STRIDE);
    assert(menu_icon(GRKIT_HOST_ICON_TOP - GRKIT_HOST_ICON_COUNT) == 0);
}

/* The ADJ page blocks start with record 0 committed, as ADJ has it, and
   Framing at `ratio`. */
/* ADJ controllers of the preview tests: their ADJ_CANVAS words name the
   canvases 0x5a000000, 0x5b000000, and 0x5c000000. */
#define ADJ_A (TEST_OBJECTS + 0x3800U)
#define ADJ_B (TEST_OBJECTS + 0x3900U)
#define ADJ_C (TEST_OBJECTS + 0x3a00U)
static void adj_controllers(void)
{
    object_memory[(0x3800U + ADJ_CANVAS) / 4] = 0x5a000000U;
    object_memory[(0x3900U + ADJ_CANVAS) / 4] = 0x5b000000U;
    object_memory[(0x3a00U + ADJ_CANVAS) / 4] = 0x5c000000U;
}
static void adj_pages_start(u32 ratio)
{
    reset();
    adj_controllers();
    test_header[GRKIT_HOST_ACTIVE / 4] = 0x59005000;
    test_header[GRKIT_HOST_FRAME_RATIO / 4] = ratio;
}

static void the_framing_page_sets_the_ratios_of_the_target(void)
{
    adj_pages_start(0);
    /* The Framing page of CORE.ASPECT: its root row shows the ratio that the
       camera applies. */
    test_header[GRKIT_HOST_MENU_LEVEL / 4] = MENU_ROOT;
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = FRAMING_ROW;
    assert(root_module(test_header, FRAMING_ROW) == FRAMING_MODULE);
    assert(same(current_module(test_header)->summary(test_header), "Framing: Off"));
    assert(PAGE_ICON(FRAMING_MODULE, FRAMING_ROW) == FRAMING_TILE(0));
    test_header[GRKIT_HOST_FRAME_RATIO / 4] = CROP_RATIO;
    assert(PAGE_ICON(FRAMING_MODULE, FRAMING_ROW) == FRAMING_TILE(CROP_RATIO));
    /* A ratio that the target does not offer reads as Off. */
    test_header[GRKIT_HOST_FRAME_RATIO / 4] = UNKNOWN_RATIO;
    assert(PAGE_ICON(FRAMING_MODULE, FRAMING_ROW) == FRAMING_TILE(0));
    /* Without a module that uses CORE.ASPECT, a stored crop is no crop. */
    test_header[GRKIT_HOST_FRAME_RATIO / 4] = CROP_RATIO;
    test_header[GRKIT_HOST_CAPABILITIES / 4] &= ~(1U << (GRKIT_CORE_ASPECT - GRKIT_CORE_SETTING_BASE));
    assert(setting_value(test_header, GRKIT_CORE_ASPECT) == 0 && framing_crop(test_header) == 0);
    test_header[GRKIT_HOST_CAPABILITIES / 4] |= 1U << (GRKIT_CORE_ASPECT - GRKIT_CORE_SETTING_BASE);
    /* Framing lists the ratios of the target in its row order and opens at
       the row of the selected one. */
    menu_confirm(test_header);
    assert(test_header[GRKIT_HOST_MENU_LEVEL / 4] == MENU_MODULE && test_header[GRKIT_HOST_MODULE / 4] == FRAMING_MODULE);
    assert(test_header[GRKIT_HOST_MENU_CURSOR / 4] == CROP_ROW);
    assert(count(test_header) == ROW_COUNT && ROW_COUNT == 9);
    assert(same(current_module(test_header)->title(test_header), "Framing"));
    for (u32 row = 0; row < ROW_COUNT; ++row) {
        u32 value = ratio_rows[row];
        u32 requests = framing_requests, sets = native_sets, stops = live_view_stops;
        test_header[GRKIT_HOST_MENU_CURSOR / 4] = row;
        menu_confirm(test_header);
        assert(test_header[GRKIT_HOST_MENU_LEVEL / 4] == MENU_MODULE);
        /* Each ratio, also one that the camera has, is a crop of native 3:2.
           Off clears the crop. Each choice sends one request. */
        assert(test_header[GRKIT_HOST_FRAME_RATIO / 4] == value && native_aspect_value == 0);
        assert(native_sets == sets && framing_requests == requests + 1);
        /* Each native aspect change stops the live view first. */
        assert(live_view_stops - stops == native_sets - sets);
        assert(setting_value(test_header, GRKIT_CORE_ASPECT) == value);
        assert(current_module(test_header)->checked(test_header, row));
        assert(!current_module(test_header)->checked(test_header, (row + 1) % ROW_COUNT));
        assert(same(current_module(test_header)->label(test_header, row), ratio_names[value]));
        assert(CURRENT_ICON(row) == (row ? FRAMING_TILE(value) : GRKIT_ICON_OFF));
        assert(same(current_module(test_header)->summary(test_header), ratio_summaries[value]));
        assert(test_header[GRKIT_HOST_ACTIVE / 4] == 0x59005000);
    }
    /* 3:4, the narrowest ratio, is the last row, and a crop. */
    assert(ratio_rows[ROW_COUNT - 1] == 8 && test_header[GRKIT_HOST_FRAME_RATIO / 4] == 8);
    /* A native aspect from the camera menu is not a Framing ratio, so the
       page shows Off. A crop applies only in native 3:2, except XPan and
       2.35:1 in GR IV native 16:9. */
    test_header[GRKIT_HOST_FRAME_RATIO / 4] = CROP_RATIO;
    native_aspect_value = 3;
    assert(current_module(test_header)->committed(test_header) == 0);
#ifdef FRAMING_XPAN_NATIVE
    native_aspect_value = FRAMING_XPAN_NATIVE;
    assert(current_module(test_header)->committed(test_header) == CROP_ROW);
    test_header[GRKIT_HOST_FRAME_RATIO / 4] = 6;
    assert(current_module(test_header)->committed(test_header) == 0);
    native_aspect_value = 1;
    assert(current_module(test_header)->committed(test_header) == 0);
#endif
    native_aspect_value = 0;
    /* Off clears the GRKit ratio without changing the native aspect. */
    {
        u32 sets = native_sets;
        native_aspect_value = 3;
        test_header[GRKIT_HOST_MENU_CURSOR / 4] = 0;
        menu_confirm(test_header);
        assert(native_sets == sets && native_aspect_value == 3);
        assert(test_header[GRKIT_HOST_FRAME_RATIO / 4] == 0);
    }
    native_aspect_value = 0;
    /* A saved value that the target does not offer reads as Off. */
    test_header[GRKIT_HOST_FRAME_RATIO / 4] = UNKNOWN_RATIO;
    assert(current_module(test_header)->committed(test_header) == 0);
    /* A saved 1:1 is a crop. */
    test_header[GRKIT_HOST_FRAME_RATIO / 4] = 5;
    assert(current_module(test_header)->committed(test_header) == framing_row(5));
    /* A module sets only a value that the target offers. */
    setting_store(test_header, GRKIT_CORE_ASPECT, UNKNOWN_RATIO);
    assert(test_header[GRKIT_HOST_FRAME_RATIO / 4] == 5);
    test_header[GRKIT_HOST_FRAME_RATIO / 4] = CROP_RATIO;
    /* The Framing page shows its highlighted row on the ADJ canvas: the area
       of the ratio, and the ratio as the value of the CORE.ASPECT layers. */
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = 1;
    preview_invalidations = 0;
    frame_preview(test_header, ADJ_A, 0);
    assert(test_header[GRKIT_HOST_FRAME_PREVIEW / 4] == 2);
    assert(test_header[GRKIT_HOST_MODULE_PREVIEW / 4] == GRKIT_CORE_ASPECT + 1 && test_header[GRKIT_HOST_MODULE_PREVIEW / 4 + 1] == 1);
    /* A new preview redraws the ADJ canvas once. The same preview does not. */
    assert(preview_invalidations == 1 && preview_invalidated == 0x5a000000);
    frame_preview(test_header, ADJ_A, 0);
    assert(preview_invalidations == 1);
    /* The preview holds the value of the row: row 2 is 2.35:1 (value 4). */
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = 2;
    frame_preview(test_header, ADJ_A, 0);
    assert(test_header[GRKIT_HOST_FRAME_PREVIEW / 4] == 5 && test_header[GRKIT_HOST_MODULE_PREVIEW / 4 + 1] == 4);
    assert(test_header[GRKIT_HOST_FRAME_PREVIEW_ADJ / 4] == ADJ_A);
    assert(preview_invalidations == 2);
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = 0;
    frame_preview(test_header, ADJ_A, 0);
    assert(test_header[GRKIT_HOST_FRAME_PREVIEW / 4] == 1);
    assert(preview_invalidations == 3);
    /* The movie ADJ previews without a ratio: 2.35:1 stays a module value. */
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = 2;
    frame_preview(test_header, ADJ_A, 1);
    assert(test_header[GRKIT_HOST_FRAME_PREVIEW / 4] == 1 && test_header[GRKIT_HOST_MODULE_PREVIEW / 4 + 1] == 4);
    assert(preview_invalidations == 4);
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = CROP_ROW;
    assert(menu_back(test_header));
    assert(test_header[GRKIT_HOST_MENU_LEVEL / 4] == MENU_ROOT && test_header[GRKIT_HOST_MENU_CURSOR / 4] == FRAMING_ROW);
    /* Other ADJ pages show the committed crop. */
    frame_preview(test_header, ADJ_B, 0);
    assert(test_header[GRKIT_HOST_FRAME_PREVIEW / 4] == CROP_RATIO + 1);
    assert(test_header[GRKIT_HOST_FRAME_PREVIEW_ADJ / 4] == ADJ_B);
    assert(preview_invalidated == 0x5b000000);
    /* An ADJ that opens again, also after a native settings page, has drawn
       its canvas before the preview: the exit cleared the preview, so the
       canvas redraws with the crop. */
    {
        unsigned before = preview_invalidations;
        test_header[GRKIT_HOST_FRAME_PREVIEW / 4] = 0;
        frame_preview(test_header, ADJ_B, 0);
        assert(preview_invalidations == before + 1 && test_header[GRKIT_HOST_FRAME_PREVIEW / 4] == CROP_RATIO + 1);
    }
    /* A committed Off ends the mask but keeps the canvas for one erasing
       draw. The Guides layer is off too. */
    test_header[GRKIT_HOST_FRAME_RATIO / 4] = 0;
    frame_preview(test_header, ADJ_B, 0);
    assert(test_header[GRKIT_HOST_FRAME_PREVIEW / 4] == 0);
    assert(test_header[GRKIT_HOST_FRAME_PREVIEW_ADJ / 4] == ADJ_B);
    test_header[GRKIT_HOST_FRAME_RATIO / 4] = CROP_RATIO;
    test_header[GRKIT_HOST_FRAME_PREVIEW_ADJ / 4] = 0;
    assert(!menu_back(test_header));
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = FRAMING_ROW;
    assert(same(current_module(test_header)->summary(test_header), ratio_summaries[CROP_RATIO]));
}

static void framing_modes_publish_capture_geometry_before_the_next_frame(void)
{
    volatile u32 *h = test_header;
    reset();
    h[GRKIT_HOST_CAPABILITIES / 4] |= GRKIT_CORE_ASPECT_MODE_BIT;
    for (u32 row = 1; row < ROW_COUNT; ++row) {
        u32 ratio = ratio_rows[row], requests;
        setting_store(h, GRKIT_CORE_ASPECT, ratio);
        assert(requested_crop == ratio && h[GRKIT_HOST_FRAME_CROP / 4] == ratio);
        requests = framing_requests;
        setting_store(h, GRKIT_CORE_ASPECT_MODE, 1);
        assert(framing_requests == requests + 1 && requested_crop == 0);
        assert(h[GRKIT_HOST_FRAME_CROP / 4] == 0 && framing_crop(h) == 0);
        assert(h[GRKIT_HOST_FRAME_RATIO / 4] == ratio && setting_value(h, GRKIT_CORE_ASPECT) == ratio);
        /* No live-view bind occurs between the setting and these assertions. */
        setting_store(h, GRKIT_CORE_ASPECT_MODE, 0);
        assert(framing_requests == requests + 2 && requested_crop == ratio);
        assert(h[GRKIT_HOST_FRAME_CROP / 4] == ratio);
    }
#ifdef FRAMING_XPAN_NATIVE
    /* GR IV keeps capture id 2 while its geometry changes between XPan and 16:9. */
    setting_store(h, GRKIT_CORE_ASPECT, 1);
    native_aspect_value = FRAMING_XPAN_NATIVE;
    setting_store(h, GRKIT_CORE_ASPECT_MODE, 0);
    assert(native_aspect_value == FRAMING_XPAN_NATIVE && requested_crop == 1);
    setting_store(h, GRKIT_CORE_ASPECT_MODE, 1);
    assert(native_aspect_value == FRAMING_XPAN_NATIVE && requested_crop == 0);
#endif
}

static void selected_framing_ratios_start_from_native_three_two(void)
{
    volatile u32 *h = test_header;
    for (u32 mode = 0; mode < 2; ++mode) for (u32 native = 0; native < 4; ++native)
        for (u32 row = 1; row < ROW_COUNT; ++row) {
            u32 ratio = ratio_rows[row], crop = mode ? 0 : ratio;
            reset();
            h[GRKIT_HOST_CAPABILITIES / 4] |= GRKIT_CORE_ASPECT_MODE_BIT;
            native_aspect_value = native;
            /* Changing Mode alone preserves the native aspect. */
            setting_store(h, GRKIT_CORE_ASPECT_MODE, mode);
            assert(native_aspect_value == native && native_sets == 0 && live_view_stops == 0);
            h[GRKIT_HOST_FRAME_CROP / 4] = 999;
            setting_store(h, GRKIT_CORE_ASPECT, ratio);
            assert(native_aspect_value == 0 && h[GRKIT_HOST_FRAME_RATIO / 4] == ratio);
            assert(h[GRKIT_HOST_FRAME_CROP / 4] == crop && requested_crop == crop);
            assert(native_sets == (native != 0) && live_view_stops == native_sets);
            /* Geometry is ready before the native setter can request a
               capture change, not only before the following refresh. */
            if (native) assert(native_requested_crop == crop);
            assert(setting_value(h, GRKIT_CORE_ASPECT) == ratio);
            /* A later native choice survives Off in either mode. */
            native_aspect_value = native;
            u32 sets = native_sets, stops = live_view_stops, changes = h[GRKIT_HOST_STATE_CHANGES / 4];
            setting_store(h, GRKIT_CORE_ASPECT, 0);
            assert(native_aspect_value == native && native_sets == sets && live_view_stops == stops);
            assert(h[GRKIT_HOST_FRAME_RATIO / 4] == 0 && h[GRKIT_HOST_FRAME_CROP / 4] == 0 && requested_crop == 0);
            /* Clearing a selection hidden by the native aspect is saved. */
            assert(h[GRKIT_HOST_STATE_CHANGES / 4] == changes + 1);
        }
}

/* Left, Right, a touch on another entry, and an ADJ exit that GRKit did not
   start, such as a half-press of the shutter, commit the highlighted row of
   a page, as native ADJ keeps the value under its cursor. An exit from the
   root commits nothing. */
static void an_exit_from_a_page_commits_the_highlighted_row(void)
{
    u32 value;
    adj_pages_start(0);
    test_header[GRKIT_HOST_MENU_LEVEL / 4] = MENU_ROOT;
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = GUIDES_ROW;
    GUIDE_STYLE = 1;
    menu_confirm(test_header);
    assert(test_header[GRKIT_HOST_MENU_LEVEL / 4] == MENU_MODULE && test_header[GRKIT_HOST_MODULE / 4] == GUIDES_MODULE);
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = 3;
    value = choice_row_value(test_header, 3);
    assert(value != 1);
    exit_commit(test_header);
    assert(GUIDE_STYLE == value);
    /* From the root, the exit keeps the committed values. */
    GUIDE_STYLE = 1;
    test_header[GRKIT_HOST_MENU_LEVEL / 4] = MENU_ROOT;
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = GUIDES_ROW;
    exit_commit(test_header);
    assert(GUIDE_STYLE == 1);
}

static void the_guides_page_commits_only_its_style(void)
{
    adj_pages_start(CROP_RATIO);
    /* The Guides module page opens at the committed style and commits only
       its own setting. */
    test_header[GRKIT_HOST_MENU_LEVEL / 4] = MENU_ROOT;
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = GUIDES_ROW;
    assert(root_module(test_header, GUIDES_ROW) == GUIDES_MODULE);
    assert(same(current_module(test_header)->summary(test_header), "Guides: Off"));
    assert(PAGE_ICON(GUIDES_MODULE, GUIDES_ROW) == GUIDE_TILE(0));
    GUIDE_STYLE = 3;
    assert(PAGE_ICON(GUIDES_MODULE, GUIDES_ROW) == GUIDE_TILE(3));
    {
        u32 requests = framing_requests, changes = settings_memory[1];
        menu_confirm(test_header);
        assert(test_header[GRKIT_HOST_MENU_LEVEL / 4] == MENU_MODULE && test_header[GRKIT_HOST_MODULE / 4] == GUIDES_MODULE);
        assert(test_header[GRKIT_HOST_MENU_CURSOR / 4] == 3);
        assert(count(test_header) == 6);
        assert(same(current_module(test_header)->title(test_header), "Guides"));
        for (u32 row = 0; row < 6; ++row) {
            test_header[GRKIT_HOST_MENU_CURSOR / 4] = row;
            menu_confirm(test_header);
            assert(GUIDE_STYLE == row);
            assert(current_module(test_header)->checked(test_header, row));
            assert(!current_module(test_header)->checked(test_header, (row + 1) % 6));
            assert(same(current_module(test_header)->label(test_header, row), guide_names[row]));
            assert(CURRENT_ICON(row) == (row ? GUIDE_TILE(row) : GRKIT_ICON_OFF));
            assert(test_header[GRKIT_HOST_FRAME_RATIO / 4] == CROP_RATIO);
            assert(test_header[GRKIT_HOST_ACTIVE / 4] == 0x59005000);
        }
        assert(framing_requests == requests);
        /* Each change counts once, for the resident loader. */
        assert(settings_memory[1] == changes + 6);
        /* OK on the committed row changes nothing. */
        menu_confirm(test_header);
        assert(settings_memory[1] == changes + 6);
    }
    /* The page previews its highlighted style inside the committed ratio. */
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = 2;
    frame_preview(test_header, ADJ_A, 0);
    assert(test_header[GRKIT_HOST_FRAME_PREVIEW / 4] == CROP_RATIO + 1);
    assert(test_header[GRKIT_HOST_MODULE_PREVIEW / 4] == 1 && test_header[GRKIT_HOST_MODULE_PREVIEW / 4 + 1] == 2);
    assert(test_header[GRKIT_HOST_FRAME_PREVIEW_ADJ / 4] == ADJ_A);
    /* A highlighted Off with no ratio keeps the canvas for the next row. */
    test_header[GRKIT_HOST_FRAME_RATIO / 4] = 0;
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = 0;
    GUIDE_STYLE = 0;
    frame_preview(test_header, ADJ_A, 0);
    assert(test_header[GRKIT_HOST_FRAME_PREVIEW / 4] == 1);
    assert(test_header[GRKIT_HOST_MODULE_PREVIEW / 4] == 1 && test_header[GRKIT_HOST_MODULE_PREVIEW / 4 + 1] == 0);
    /* The movie ADJ previews the highlighted style too, without a ratio. */
    test_header[GRKIT_HOST_FRAME_RATIO / 4] = CROP_RATIO;
    frame_preview(test_header, ADJ_A, 1);
    assert(test_header[GRKIT_HOST_FRAME_PREVIEW / 4] == 1);
    assert(test_header[GRKIT_HOST_MODULE_PREVIEW / 4] == 1 && test_header[GRKIT_HOST_MODULE_PREVIEW / 4 + 1] == 0);
    test_header[GRKIT_HOST_FRAME_RATIO / 4] = 0;
    assert(menu_back(test_header));
    assert(test_header[GRKIT_HOST_MENU_LEVEL / 4] == MENU_ROOT && test_header[GRKIT_HOST_MENU_CURSOR / 4] == GUIDES_ROW);
    /* Other ADJ pages keep the committed style on the canvas, even without a
       ratio, and preview no module value. */
    GUIDE_STYLE = 4;
    frame_preview(test_header, ADJ_B, 0);
    assert(test_header[GRKIT_HOST_FRAME_PREVIEW / 4] == 1 && !test_header[GRKIT_HOST_MODULE_PREVIEW / 4]);
    /* The Framing page keeps the committed style with its highlighted ratio
       (row 1, XPan). */
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = FRAMING_ROW;
    menu_confirm(test_header);
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = 1;
    frame_preview(test_header, ADJ_B, 0);
    assert(test_header[GRKIT_HOST_FRAME_PREVIEW / 4] == 2 && test_header[GRKIT_HOST_MODULE_PREVIEW / 4] == GRKIT_CORE_ASPECT + 1);
    /* Committed Off for both ends the drawing. */
    assert(menu_back(test_header));
    GUIDE_STYLE = 0;
    frame_preview(test_header, ADJ_B, 0);
    assert(test_header[GRKIT_HOST_FRAME_PREVIEW / 4] == 0);
    /* A value out of range of its setting reads as 0. */
    GUIDE_STYLE = 999;
    assert(setting_value(test_header, 0) == 0);
}

static void the_date_imprint_page_lists_its_styles(void)
{
    adj_pages_start(CROP_RATIO);
    /* Date Imprint lists its styles, opens at the committed one, and changes
       nothing else. */
    test_header[GRKIT_HOST_MENU_LEVEL / 4] = MENU_ROOT;
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = DATE_ROW;
    assert(root_module(test_header, DATE_ROW) == DATE_MODULE);
    assert(same(current_module(test_header)->summary(test_header), "Date Imprint: Off"));
    assert(PAGE_ICON(DATE_MODULE, DATE_ROW) == DATE_TILE(0));
    DATE_STYLE = 2;
    assert(PAGE_ICON(DATE_MODULE, DATE_ROW) == DATE_TILE(2));
    menu_confirm(test_header);
    assert(test_header[GRKIT_HOST_MENU_LEVEL / 4] == MENU_MODULE && test_header[GRKIT_HOST_MODULE / 4] == DATE_MODULE);
    assert(test_header[GRKIT_HOST_MENU_CURSOR / 4] == 2 && count(test_header) == 6);
    assert(same(current_module(test_header)->title(test_header), "Date Imprint"));
    for (u32 row = 0; row < 6; ++row) {
        test_header[GRKIT_HOST_MENU_CURSOR / 4] = row;
        menu_confirm(test_header);
        assert(DATE_STYLE == row);
        assert(current_module(test_header)->checked(test_header, row));
        assert(same(current_module(test_header)->label(test_header, row), stamp_names[row]));
        assert(CURRENT_ICON(row) == (row ? DATE_TILE(row) : GRKIT_ICON_OFF));
        assert(test_header[GRKIT_HOST_FRAME_RATIO / 4] == CROP_RATIO && GUIDE_STYLE == 0 && DATE_LOOK == 0);
        assert(test_header[GRKIT_HOST_ACTIVE / 4] == 0x59005000);
    }
    /* The Date Imprint page keeps the committed mask on the ADJ canvas, and
       previews its highlighted style for its layers, which it has none of. */
    frame_preview(test_header, ADJ_C, 0);
    assert(test_header[GRKIT_HOST_FRAME_PREVIEW / 4] == CROP_RATIO + 1 && test_header[GRKIT_HOST_MODULE_PREVIEW / 4] == 2);
    assert(menu_back(test_header) && test_header[GRKIT_HOST_MENU_CURSOR / 4] == DATE_ROW);
    assert(same(current_module(test_header)->summary(test_header), "Date Imprint: D M 'YY H:MM"));
    DATE_STYLE = 999;
    assert(setting_value(test_header, 1) == 0);
}

static void the_grain_page_changes_only_the_grain_word(void)
{
    adj_pages_start(CROP_RATIO);
    /* The Grain page of the capability CORE.GRAIN lists its levels, opens at
       the committed one, and changes only the Grain word of the core. */
    test_header[GRKIT_HOST_MENU_LEVEL / 4] = MENU_ROOT;
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = GRAIN_ROW;
    assert(root_module(test_header, GRAIN_ROW) == GRAIN_MODULE);
    assert(same(current_module(test_header)->summary(test_header), "Grain: Off"));
    assert(PAGE_ICON(GRAIN_MODULE, GRAIN_ROW) == GRAIN_TILE(0));
    test_header[GRKIT_HOST_GRAIN / 4] = 2;
    assert(PAGE_ICON(GRAIN_MODULE, GRAIN_ROW) == GRAIN_TILE(2));
    menu_confirm(test_header);
    assert(test_header[GRKIT_HOST_MENU_LEVEL / 4] == MENU_MODULE && test_header[GRKIT_HOST_MODULE / 4] == GRAIN_MODULE);
    assert(test_header[GRKIT_HOST_MENU_CURSOR / 4] == 2 && count(test_header) == 5);
    assert(same(current_module(test_header)->title(test_header), "Grain"));
    const u32 guide_style = GUIDE_STYLE, module_changes = settings_memory[1];
    for (u32 row = 0; row < 5; ++row) {
        test_header[GRKIT_HOST_MENU_CURSOR / 4] = row;
        menu_confirm(test_header);
        assert(test_header[GRKIT_HOST_GRAIN / 4] == row);
        assert(current_module(test_header)->checked(test_header, row));
        assert(same(current_module(test_header)->label(test_header, row), grain_names[row]));
        assert(CURRENT_ICON(row) == (row ? GRAIN_TILE(row) : GRKIT_ICON_OFF));
        assert(test_header[GRKIT_HOST_FRAME_RATIO / 4] == CROP_RATIO && DATE_STYLE == 0);
        assert(test_header[GRKIT_HOST_ACTIVE / 4] == 0x59005000);
        assert(GUIDE_STYLE == guide_style && settings_memory[1] == module_changes);
    }
    assert(menu_back(test_header) && test_header[GRKIT_HOST_MENU_CURSOR / 4] == GRAIN_ROW);
    assert(same(current_module(test_header)->summary(test_header), "Grain: Extra Strong"));
    /* A value out of range reads as Off, and a store out of range does nothing. */
    test_header[GRKIT_HOST_GRAIN / 4] = 999;
    assert(setting_value(test_header, GRKIT_CORE_GRAIN) == 0 && setting_limit(test_header, GRKIT_CORE_GRAIN) == 5);
    setting_store(test_header, GRKIT_CORE_GRAIN, 5);
    assert(test_header[GRKIT_HOST_GRAIN / 4] == 999);
    setting_store(test_header, GRKIT_CORE_GRAIN, 1);
    assert(test_header[GRKIT_HOST_GRAIN / 4] == 1);
    /* A handle after the capabilities is no setting. */
    assert(setting_limit(test_header, GRKIT_CORE_SETTING_BASE + GRKIT_CORE_SETTING_COUNT) == 0);
}

/* The page of CORE.RECIPE in place of Grain: Undo while an undo step
   exists, Off, the camera recipes, then Save. The rows are actions: an ADJ
   exit applies none, and the page shows with Off and Save alone. The recipes here hold
   Film Look Off and the grain, so no record is read. */
static void the_recipe_page_saves_applies_and_deletes(void)
{
    reset();
    install_page(4, "Recipes", 0, 0, GRKIT_CORE_RECIPE, 19);
    test_header[GRKIT_HOST_CAPABILITIES / 4] |= GRKIT_CORE_RECIPE_BIT;
    test_header[GRKIT_HOST_SERVICES / 4] = TEST_SERVICES;
    test_header[GRKIT_HOST_ACTIVE / 4] = 0;
    test_header[GRKIT_HOST_GRAIN / 4] = 0;
    assert(MODULE(GRAIN_MODULE).rows(test_header) == 2);
    assert(visible_modules(test_header) >> GRAIN_MODULE & 1);
    test_header[GRKIT_HOST_MENU_LEVEL / 4] = MENU_ROOT;
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = GRAIN_ROW;
    assert(same(current_module(test_header)->summary(test_header), "Recipes"));
    assert(PAGE_ICON(GRAIN_MODULE, GRAIN_ROW) == GRAIN_TILE(0));
    menu_confirm(test_header);
    assert(test_header[GRKIT_HOST_MENU_LEVEL / 4] == MENU_MODULE && test_header[GRKIT_HOST_MENU_CURSOR / 4] == 1);
    assert(same(current_module(test_header)->label(test_header, 0), "Default"));
    assert(same(current_module(test_header)->label(test_header, 1), "Save Settings"));
    assert(CURRENT_ICON(0) == GRAIN_TILE(3) && CURRENT_ICON(1) == GRAIN_TILE(2));
    /* OK on Save adds a recipe and puts the cursor on it. The second of a
       look gets a number. */
    menu_confirm(test_header);
    assert(recipe_count(test_header) == 1 && test_header[GRKIT_HOST_MENU_CURSOR / 4] == 1);
    test_header[GRKIT_HOST_GRAIN / 4] = 3;
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = 2;
    menu_confirm(test_header);
    assert(recipe_count(test_header) == 2 && test_header[GRKIT_HOST_MENU_CURSOR / 4] == 2);
    assert(count(test_header) == 4);
    assert(same(current_module(test_header)->label(test_header, 1), "Film Look: Off"));
    assert(same(current_module(test_header)->label(test_header, 2), "Film Look: Off 2"));
    /* A recipe shows its tile (runtime/recipe_card.h). */
    assert(CURRENT_ICON(1) == GRKIT_ICON_RECIPE(0) && CURRENT_ICON(2) == GRKIT_ICON_RECIPE(1));
    assert(!current_module(test_header)->checked(test_header, 0));
    assert(!current_module(test_header)->checked(test_header, 1) && current_module(test_header)->checked(test_header, 2));
    assert(same(current_module(test_header)->summary(test_header), "Recipes: Film Look: Off 2"));
    /* OK on a recipe applies it and stores an undo step, which adds the Undo
       row first. */
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = 1;
    menu_confirm(test_header);
    assert(test_header[GRKIT_HOST_GRAIN / 4] == 0 && recipe_undo_count(test_header) == 1);
    assert(count(test_header) == 5);
    assert(same(current_module(test_header)->label(test_header, 0), "Restore Previous Settings"));
    assert(CURRENT_ICON(0) == GRAIN_TILE(1));
    assert(same(current_module(test_header)->label(test_header, 1), "Default"));
    assert(same(current_module(test_header)->label(test_header, 3), "Film Look: Off 2"));
    assert(current_module(test_header)->committed(test_header) == 2);
    /* An ADJ exit on a recipe applies nothing, and an ADJ press closes ADJ
       without applying it: its confirm is not OK. */
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = 3;
    exit_commit(test_header);
    assert(test_header[GRKIT_HOST_GRAIN / 4] == 0 && recipe_undo_count(test_header) == 1);
    test_header[GRKIT_HOST_MENU_EVENTS / 4] = 2;
    test_header[GRKIT_HOST_MENU_EVENT_RING / 4] = EV_ADJ_PRESS;
    assert(confirm_selection(test_header));
    assert(test_header[GRKIT_HOST_GRAIN / 4] == 0 && recipe_undo_count(test_header) == 1);
    assert(recipe_count(test_header) == 2 && test_header[GRKIT_HOST_MENU_LEVEL / 4] == MENU_MODULE);
    test_header[GRKIT_HOST_MENU_EVENT_RING / 4] = 0;
    test_header[GRKIT_HOST_MENU_EVENTS / 4] = 0;
    {
        /* Movie mode: the page shows without Save, a move of the cursor
           previews nothing, Fn does nothing, and OK applies. */
        test_movie = 1;
        menu_mode(test_header, TEST_OBJECTS);
        assert(visible_modules(test_header) >> GRAIN_MODULE & 1 && count(test_header) == 4);
        current_module(test_header)->highlight(test_header);
        assert(!recipe_preview_on(test_header) && !current_module(test_header)->fn(test_header, 3));
        current_module(test_header)->apply(test_header, 3);
        assert(test_header[GRKIT_HOST_GRAIN / 4] == 3 && recipe_undo_count(test_header) == 2);
        current_module(test_header)->apply(test_header, 0);
        assert(test_header[GRKIT_HOST_GRAIN / 4] == 0 && recipe_undo_count(test_header) == 1);
        test_movie = 0;
        menu_mode(test_header, TEST_OBJECTS);
        test_header[GRKIT_HOST_MENU_CURSOR / 4] = 3;
    }
    /* Fn on a recipe shows its name with Rename and Delete; Fn on Undo,
       Off, or Save does nothing. Delete asks to delete it. */
    assert(current_module(test_header)->fn(test_header, 3));
    assert(same((const u16 *)recipe_text_at(test_header, RECIPE_BOX_AT), "Film Look: Off 2"));
    assert(same(text(test_header, RECIPE_TEXT_RENAME), "Rename") && same(text(test_header, RECIPE_TEXT_REMOVE), "Delete"));
    assert(!current_module(test_header)->fn(test_header, 0) && !current_module(test_header)->fn(test_header, 1));
    assert(!current_module(test_header)->fn(test_header, 4));
    recipe_action_done(2, 1);
    assert(same((const u16 *)recipe_text_at(test_header, RECIPE_BOX_AT), "Film Look: Off 2"));
    recipe_action_done(1, 1);
    assert(same((const u16 *)recipe_text_at(test_header, RECIPE_BOX_AT), "Delete Film Look: Off 2?"));
    /* A typed name replaces the automatic name in the label, the summary,
       and the texts of the boxes. */
    recipe_name_set(test_header, 1, (const volatile u8 *)"  Street  Nega  ");
    assert(same(current_module(test_header)->label(test_header, 3), "Street  Nega"));
    recipe_action_done(1, 1);
    assert(same((const u16 *)recipe_text_at(test_header, RECIPE_BOX_AT), "Delete Street  Nega?"));
    recipe_name_set(test_header, 1, (const volatile u8 *)"   ");
    assert(same(current_module(test_header)->label(test_header, 3), "Film Look: Off 2"));
    recipe_name_set(test_header, 1, (const volatile u8 *)"Street Nega");
    recipe_delete_done(0, 1);
    assert(recipe_count(test_header) == 2);
    /* The name of a deleted recipe goes with it, and the names after it
       move up. */
    recipe_name_set(test_header, 0, (const volatile u8 *)"First");
    recipe_delete_done(1, 1);
    assert(recipe_count(test_header) == 1 && count(test_header) == 4);
    assert(test_header[GRKIT_HOST_MENU_CURSOR / 4] == 3);
    assert(same(current_module(test_header)->label(test_header, 2), "First"));
    assert(!recipe_name_length(test_header, 1) && !test_header[GRKIT_HOST_RECIPE_NAMES / 4 + GRKIT_RECIPE_NAME_WORDS]);
    recipe_delete_done(1, 0);
    assert(!recipe_count(test_header) && !recipe_name_length(test_header, 0));
    menu_confirm(test_header);
    assert(recipe_count(test_header) == 1 && !recipe_name_length(test_header, 0));
    /* OK on Undo keeps ADJ open, and on a recipe closes it. */
    assert(current_module(test_header)->stays(test_header, 0));
    assert(!current_module(test_header)->stays(test_header, 1) && !current_module(test_header)->stays(test_header, 2));
    /* OK on Undo restores the grain before the apply. The last undo step
       takes the Undo row away, and the cursor moves to the page's row. */
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = 0;
    menu_confirm(test_header);
    assert(test_header[GRKIT_HOST_GRAIN / 4] == 3 && recipe_undo_count(test_header) == 0);
    assert(count(test_header) == 3);
    assert(test_header[GRKIT_HOST_MENU_CURSOR / 4] == current_module(test_header)->committed(test_header));
    /* With undo steps left, the cursor stays on Undo for the next one. */
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = 1;
    menu_confirm(test_header);
    assert(recipe_undo_count(test_header) == 1 && test_header[GRKIT_HOST_MENU_CURSOR / 4] == 2);
    /* OK on the recipe that is on changes nothing and takes no step. */
    menu_confirm(test_header);
    assert(recipe_undo_count(test_header) == 1);
    test_header[GRKIT_HOST_GRAIN / 4] ^= 1U;
    menu_confirm(test_header);
    assert(recipe_undo_count(test_header) == 2);
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = 0;
    menu_confirm(test_header);
    assert(recipe_undo_count(test_header) == 1 && test_header[GRKIT_HOST_MENU_CURSOR / 4] == 0);
    menu_confirm(test_header);
    assert(recipe_undo_count(test_header) == 0);
    assert(test_header[GRKIT_HOST_MENU_CURSOR / 4] == current_module(test_header)->committed(test_header));
    /* CORE.RECIPE has no value, and a store does nothing. */
    assert(setting_value(test_header, GRKIT_CORE_RECIPE) == 0 && setting_limit(test_header, GRKIT_CORE_RECIPE) == 0);
    setting_store(test_header, GRKIT_CORE_RECIPE, 0);
    assert(recipe_count(test_header) == 1);
}

/* Recipe i in the header (runtime/recipes.h), with its name. */
static void header_recipe(u32 i, const char *name, u32 first)
{
    volatile u32 *w = test_header + GRKIT_HOST_RECIPES / 4 + i * GRKIT_RECIPE_WORDS;
    volatile u32 *n = test_header + GRKIT_HOST_RECIPE_NAMES / 4 + i * GRKIT_RECIPE_NAME_WORDS;
    for (u32 k = 0; k < GRKIT_RECIPE_WORDS; ++k) w[k] = 0;
    for (u32 k = 0; k < GRKIT_RECIPE_NAME_WORDS; ++k) n[k] = 0;
    w[0] = first;
    for (u32 c = 0; name[c] && c < GRKIT_RECIPE_NAME_CHARS; ++c) n[c / 4] |= (u32)name[c] << (7U * (c % 4));
}

/* A move of the cursor of the Recipes page shows the recipe under it in
   the live view, as on the Film Look page: an effect with the Fn
   adjustments of the recipe, Film Look Off as native processing. The page
   opens without a preview, a recipe that cannot apply ends it, and so do
   another level and the movie ADJ. The rows keep the marks of the settings before the preview, and OK
   applies the recipe and ends the preview. (The native settings of the
   preview are in tests/runtime/recipes_contract.c.) */
static void the_recipe_page_previews_the_highlighted_recipe(void)
{
    volatile u32 *h = test_header;
    reset();
    install_page(4, "Recipes", 0, 0, GRKIT_CORE_RECIPE, 19);
    h[GRKIT_HOST_CAPABILITIES / 4] |= GRKIT_CORE_RECIPE_BIT | GRKIT_CORE_TONE_BIT;
    h[GRKIT_HOST_SERVICES / 4] = TEST_SERVICES;
    h[GRKIT_HOST_RECORDS / 4] = TEST_OBJECTS;
    h[GRKIT_HOST_COUNT / 4] = 2;
    h[GRKIT_HOST_ACTIVE / 4] = 0;
    const u32 a = TEST_OBJECTS, b = TEST_OBJECTS + GRKIT_RECORD_SIZE;
    BYTE(a, GRKIT_RECORD_ID) = 'a';
    BYTE(b, GRKIT_RECORD_ID) = 'b';
    BYTE(b, GRKIT_RECORD_ID + 1) = 0;
    const u32 code_b = recipe_effect_code(b);
    /* 0 and 1: effect b with saturation +3 and -3 (stored 3 and 6); 2: Film
       Look Off; 3: an effect that is not installed. */
    header_recipe(0, "", RECIPE_USED | RECIPE_LOOK_EFFECT | code_b << RECIPE_CODE_SHIFT);
    h[GRKIT_HOST_RECIPES / 4 + RECIPE_FN_WORD] = 3;
    header_recipe(1, "", RECIPE_USED | RECIPE_LOOK_EFFECT | code_b << RECIPE_CODE_SHIFT | 2U << RECIPE_NUMBER_SHIFT);
    h[GRKIT_HOST_RECIPES / 4 + GRKIT_RECIPE_WORDS + RECIPE_FN_WORD] = 6;
    header_recipe(2, "", RECIPE_USED | RECIPE_LOOK_OFF);
    header_recipe(3, "", RECIPE_USED | RECIPE_LOOK_EFFECT | ((code_b + 1U) & RECIPE_CODE_MASK) << RECIPE_CODE_SHIFT);
    h[GRKIT_HOST_MENU_CONTROLLER / 4] = ADJ_C;
    h[GRKIT_HOST_MENU_LEVEL / 4] = MENU_ROOT;
    h[GRKIT_HOST_MENU_CURSOR / 4] = GRAIN_ROW;
    menu_confirm(h);
    /* The rows: Off, the recipes 0 to 3, and Save. The page opens on recipe
       2, which the settings match, and its draw starts no preview: the live
       view keeps the committed look. */
    assert(h[GRKIT_HOST_MENU_LEVEL / 4] == MENU_MODULE && h[GRKIT_HOST_MENU_CURSOR / 4] == 3);
    frame_preview(h, ADJ_C, 0);
    assert(!recipe_preview_on(h) && !h[GRKIT_HOST_PREVIEW / 4]);
    const u32 built = h[GRKIT_HOST_PARAMETER_CHANGES / 4], state = h[GRKIT_HOST_STATE_CHANGES / 4];
    h[GRKIT_HOST_MENU_CURSOR / 4] = 1;
    highlight(h);
    assert(h[GRKIT_HOST_PREVIEW / 4] == b && h[GRKIT_HOST_PREVIEW_FN / 4] == b);
    assert((h[GRKIT_HOST_PREVIEW_FN_BYTES / 4] & 0xff) == 3 && BYTE(b, GRKIT_RECORD_PARAMETERS) == 0);
    assert(h[GRKIT_HOST_PARAMETER_CHANGES / 4] != built && h[GRKIT_HOST_STATE_CHANGES / 4] == state);
    assert(h[GRKIT_HOST_ACTIVE / 4] == 0);
    assert(current_module(h)->checked(h, 3) && !current_module(h)->checked(h, 1));
    /* The other recipe of effect b builds the live view again. */
    u32 before = h[GRKIT_HOST_PARAMETER_CHANGES / 4];
    h[GRKIT_HOST_MENU_CURSOR / 4] = 2;
    highlight(h);
    assert(h[GRKIT_HOST_PREVIEW / 4] == b && (h[GRKIT_HOST_PREVIEW_FN_BYTES / 4] & 0xff) == 6);
    assert(h[GRKIT_HOST_PARAMETER_CHANGES / 4] != before);
    h[GRKIT_HOST_MENU_CURSOR / 4] = 3;
    highlight(h);
    assert(h[GRKIT_HOST_PREVIEW / 4] == 1 && !h[GRKIT_HOST_PREVIEW_FN / 4]);
    /* Off shows Film Look Off as native processing too. */
    h[GRKIT_HOST_MENU_CURSOR / 4] = 0;
    highlight(h);
    assert(recipe_preview_shows(h, RECIPE_ENTRY_OFF));
    assert(h[GRKIT_HOST_PREVIEW / 4] == 1 && !h[GRKIT_HOST_PREVIEW_FN / 4]);
    /* A recipe that cannot apply, and Save, end the preview. */
    h[GRKIT_HOST_MENU_CURSOR / 4] = 4;
    highlight(h);
    assert(!recipe_preview_on(h) && !h[GRKIT_HOST_PREVIEW / 4]);
    h[GRKIT_HOST_MENU_CURSOR / 4] = 1;
    highlight(h);
    assert(recipe_preview_on(h));
    h[GRKIT_HOST_MENU_CURSOR / 4] = 5;
    highlight(h);
    assert(!recipe_preview_on(h) && !h[GRKIT_HOST_PREVIEW / 4]);
    /* A draw keeps the preview, and follows a recipe that moved under the
       cursor, as after a delete. */
    h[GRKIT_HOST_MENU_CURSOR / 4] = 1;
    highlight(h);
    frame_preview(h, ADJ_C, 0);
    assert(recipe_preview_shows(h, 0));
    recipe_delete(h, 0);
    frame_preview(h, ADJ_C, 0);
    assert(recipe_preview_shows(h, 0) && (h[GRKIT_HOST_PREVIEW_FN_BYTES / 4] & 0xff) == 6);
    /* The movie ADJ and MENU end it. */
    frame_preview(h, ADJ_C, 1);
    assert(!recipe_preview_on(h) && !h[GRKIT_HOST_PREVIEW / 4]);
    highlight(h);
    assert(recipe_preview_on(h));
    assert(menu_back(h));
    frame_preview(h, ADJ_C, 0);
    assert(!recipe_preview_on(h) && !h[GRKIT_HOST_PREVIEW / 4] && !h[GRKIT_HOST_PREVIEW_FN / 4]);
    /* OK applies the recipe of the preview, which ends. */
    menu_confirm(h);
    h[GRKIT_HOST_MENU_CURSOR / 4] = 1;
    highlight(h);
    assert(recipe_preview_shows(h, 0));
    menu_confirm(h);
    assert(h[GRKIT_HOST_ACTIVE / 4] == b && BYTE(b, GRKIT_RECORD_PARAMETERS) == 6);
    assert(!recipe_preview_on(h) && !h[GRKIT_HOST_PREVIEW / 4] && !h[GRKIT_HOST_PREVIEW_FN / 4]);
    assert(recipe_undo_count(h) == 1 && RECIPE_LOOK(recipe_at(h, GRKIT_RECIPE_SLOTS)[0]) == RECIPE_LOOK_OFF);
    /* A message after the apply keeps the page: its draw starts no preview
       again. */
    frame_preview(h, ADJ_C, 0);
    assert(!recipe_preview_on(h) && current_module(h)->checked(h, h[GRKIT_HOST_MENU_CURSOR / 4]));
}

/* A change of the look after an apply leaves no recipe that the settings
   match. The page then opens on Save, not on the first recipe, whose name
   and panel would show it as the current one. The settings of a recipe
   select it, however they were set. Movies have no Save: Off. */
static void the_recipe_page_opens_on_save_without_a_match(void)
{
    volatile u32 *h = test_header;
    reset();
    install_page(4, "Recipes", 0, 0, GRKIT_CORE_RECIPE, 19);
    h[GRKIT_HOST_CAPABILITIES / 4] |= GRKIT_CORE_RECIPE_BIT | GRKIT_CORE_TONE_BIT;
    h[GRKIT_HOST_SERVICES / 4] = TEST_SERVICES;
    h[GRKIT_HOST_RECORDS / 4] = TEST_OBJECTS;
    h[GRKIT_HOST_COUNT / 4] = 2;
    const u32 a = TEST_OBJECTS, b = TEST_OBJECTS + GRKIT_RECORD_SIZE;
    BYTE(a, GRKIT_RECORD_ID) = 'a';
    BYTE(b, GRKIT_RECORD_ID) = 'b';
    header_recipe(0, "A", RECIPE_USED | RECIPE_LOOK_EFFECT | recipe_effect_code(a) << RECIPE_CODE_SHIFT);
    header_recipe(1, "B", RECIPE_USED | RECIPE_LOOK_OFF);
    h[GRKIT_HOST_ACTIVE / 4] = b;
    assert(recipe_apply(h, 1) == RECIPE_READY);
    h[GRKIT_HOST_MENU_CONTROLLER / 4] = ADJ_C;
    /* The rows: Undo, Off, A, B, and Save. */
    const struct { u32 active, movie, row, panel; } cases[] = {
        {0, 0, 3, 2}, {b, 0, 4, 0}, {a, 0, 2, 1}, {b, 1, 1, 0}, {a, 1, 2, 1},
    };
    for (u32 i = 0; i < sizeof cases / sizeof *cases; ++i) {
        h[GRKIT_HOST_ACTIVE / 4] = cases[i].active;
        test_movie = cases[i].movie;
        menu_mode(h, TEST_OBJECTS);
        menu_open(h, GRAIN_MODULE);
        frame_preview(h, ADJ_C, test_movie);
        assert(h[GRKIT_HOST_MENU_CURSOR / 4] == cases[i].row);
        assert((h[GRKIT_HOST_FRAME_PREVIEW / 4] >> FRAME_PREVIEW_PANEL_SHIFT & 0xff) == cases[i].panel);
    }
    test_movie = 0;
    menu_mode(h, TEST_OBJECTS);
}

/* A page keeps the row that it shows when ADJ closes, so a half-press
   applies the recipe that the live view previews, with an undo step. A
   cursor that did not move, or that is back on the current recipe, applies
   nothing, and neither does MENU. */
static void an_exit_applies_the_previewed_recipe(void)
{
    volatile u32 *h = test_header;
    reset();
    install_page(4, "Recipes", 0, 0, GRKIT_CORE_RECIPE, 19);
    h[GRKIT_HOST_CAPABILITIES / 4] |= GRKIT_CORE_RECIPE_BIT | GRKIT_CORE_TONE_BIT;
    h[GRKIT_HOST_SERVICES / 4] = TEST_SERVICES;
    h[GRKIT_HOST_RECORDS / 4] = TEST_OBJECTS;
    h[GRKIT_HOST_COUNT / 4] = 2;
    const u32 a = TEST_OBJECTS, b = TEST_OBJECTS + GRKIT_RECORD_SIZE;
    BYTE(a, GRKIT_RECORD_ID) = 'a';
    BYTE(b, GRKIT_RECORD_ID) = 'b';
    header_recipe(0, "A", RECIPE_USED | RECIPE_LOOK_EFFECT | recipe_effect_code(a) << RECIPE_CODE_SHIFT);
    header_recipe(1, "B", RECIPE_USED | RECIPE_LOOK_EFFECT | recipe_effect_code(b) << RECIPE_CODE_SHIFT);
    h[GRKIT_HOST_ACTIVE / 4] = b;
    h[GRKIT_HOST_MENU_CONTROLLER / 4] = ADJ_C;
    /* The rows: Off, A, B, and Save. */
    menu_open(h, GRAIN_MODULE);
    assert(h[GRKIT_HOST_MENU_CURSOR / 4] == 2);
    exit_commit(h);
    assert(h[GRKIT_HOST_ACTIVE / 4] == b && !recipe_undo_count(h));
    h[GRKIT_HOST_MENU_CURSOR / 4] = 1;
    highlight(h);
    h[GRKIT_HOST_MENU_CURSOR / 4] = 2;
    highlight(h);
    exit_commit(h);
    assert(h[GRKIT_HOST_ACTIVE / 4] == b && !recipe_undo_count(h));
    h[GRKIT_HOST_MENU_CURSOR / 4] = 1;
    highlight(h);
    exit_commit(h);
    assert(h[GRKIT_HOST_ACTIVE / 4] == a && recipe_undo_count(h) == 1 && !recipe_preview_on(h));
    recipe_undo(h);
    assert(h[GRKIT_HOST_ACTIVE / 4] == b);
    /* An ADJ press closes ADJ and keeps the row too. */
    menu_open(h, GRAIN_MODULE);
    h[GRKIT_HOST_MENU_CURSOR / 4] = 1;
    highlight(h);
    h[GRKIT_HOST_MENU_EVENTS / 4] = 2;
    h[GRKIT_HOST_MENU_EVENT_RING / 4] = EV_ADJ_PRESS;
    assert(confirm_selection(h) && h[GRKIT_HOST_ACTIVE / 4] == a && recipe_undo_count(h) == 1);
    /* MENU leaves the page first, and the exit after it applies nothing. */
    h[GRKIT_HOST_MENU_EVENT_RING / 4] = 0;
    menu_open(h, GRAIN_MODULE);
    h[GRKIT_HOST_MENU_CURSOR / 4] = 3;
    highlight(h);
    assert(recipe_preview_on(h) && menu_back(h));
    exit_commit(h);
    assert(h[GRKIT_HOST_ACTIVE / 4] == a && recipe_undo_count(h) == 1);
}

/* The root row names the current recipe also when ADJ does not list it. */
static void the_root_row_names_a_hidden_recipe(void)
{
    volatile u32 *h = test_header;
    reset();
    install_page(4, "Recipes", 0, 0, GRKIT_CORE_RECIPE, 19);
    h[GRKIT_HOST_CAPABILITIES / 4] |= GRKIT_CORE_RECIPE_BIT;
    h[GRKIT_HOST_SERVICES / 4] = TEST_SERVICES;
    h[GRKIT_HOST_GRAIN / 4] = 2;
    header_recipe(0, "Street", RECIPE_USED | RECIPE_HIDDEN | RECIPE_LOOK_OFF | RECIPE_GRAIN | 2U << RECIPE_GRAIN_LEVEL_SHIFT);
    assert(same(menu_page(h, GRAIN_MODULE)->summary(h), "Recipes: Street"));
    h[GRKIT_HOST_GRAIN / 4] = 3;
    assert(same(menu_page(h, GRAIN_MODULE)->summary(h), "Recipes"));
}

/* The root row marks the last recipe once its look changes. */
static void the_root_row_marks_a_modified_recipe(void)
{
    volatile u32 *h = test_header;
    reset();
    install_page(4, "Recipes", 0, 0, GRKIT_CORE_RECIPE, 19);
    h[GRKIT_HOST_CAPABILITIES / 4] |= GRKIT_CORE_RECIPE_BIT;
    h[GRKIT_HOST_SERVICES / 4] = TEST_SERVICES;
    header_recipe(0, "Street", RECIPE_USED | RECIPE_LOOK_OFF | RECIPE_GRAIN | 2U << RECIPE_GRAIN_LEVEL_SHIFT);
    *recipe_id_at(h, 0) = 7;
    assert(recipe_apply(h, 0) == RECIPE_READY);
    assert(same(menu_page(h, GRAIN_MODULE)->summary(h), "Recipes: Street"));
    h[GRKIT_HOST_GRAIN / 4] = 3;
    assert(same(menu_page(h, GRAIN_MODULE)->summary(h), "Recipes: Street (Modified)"));
}

/* OK on the Recipes page writes the native type itself: an apply the type
   of its recipe, an undo the type from before the apply. Neither is a
   choice on the native Image Control slot, so an exit on that slot keeps
   the effect that an undo gave back (native_ic_chosen). */
static void recipe_type_writes_are_no_native_choice(void)
{
    volatile u32 *h = test_header;
    reset();
    install_page(4, "Recipes", 0, 0, GRKIT_CORE_RECIPE, 19);
    h[GRKIT_HOST_CAPABILITIES / 4] |= GRKIT_CORE_RECIPE_BIT | GRKIT_CORE_TONE_BIT;
    h[GRKIT_HOST_SERVICES / 4] = TEST_SERVICES;
    h[GRKIT_HOST_RECORDS / 4] = TEST_OBJECTS;
    h[GRKIT_HOST_COUNT / 4] = 1;
    const u32 a = TEST_OBJECTS;
    BYTE(a, GRKIT_RECORD_ID) = 'a';
    h[GRKIT_HOST_ACTIVE / 4] = a;
    /* Recipe 0: Film Look Off and the first native type. */
    header_recipe(0, "", RECIPE_USED | RECIPE_LOOK_OFF);
    h[GRKIT_HOST_RECIPES / 4 + RECIPE_NATIVE_WORD] = 1U << NATIVE_TYPE_SHIFT;
    /* ADJ opens on type 12 (plus 1), with effect a. OK on the recipe
       applies it, and the camera shows type 3. */
    native_ic_value = 12;
    menu_settings_transition(0, ADJ_CONTROLLER, SHOOTING_CONTROLLER);
    h[GRKIT_HOST_MENU_CONTROLLER / 4] = ADJ_C;
    h[GRKIT_HOST_MENU_LEVEL / 4] = MENU_ROOT;
    h[GRKIT_HOST_MENU_CURSOR / 4] = GRAIN_ROW;
    menu_confirm(h);
    h[GRKIT_HOST_MENU_CURSOR / 4] = 0;
    native_type_shown = 3;
    menu_confirm(h);
    assert(!h[GRKIT_HOST_ACTIVE / 4] && recipe_undo_count(h) == 1 && native_ic_value == 3);
    assert(!native_ic_chosen(h[GRKIT_HOST_ADJ_IC_TYPE / 4], MENU_NATIVE_IC_TYPE(), 1, 1));
    /* ADJ opens again on type 3. Undo gives effect a back and the type of
       the settings before the apply, which the step holds here: the test
       has no settings record (runtime/recipe_undo.h). */
    menu_settings_transition(0, ADJ_CONTROLLER, SHOOTING_CONTROLLER);
    recipe_at(h, GRKIT_RECIPE_SLOTS)[RECIPE_NATIVE_WORD] = 2U << NATIVE_TYPE_SHIFT;
    h[GRKIT_HOST_MENU_CURSOR / 4] = 0;
    native_type_shown = 12;
    menu_confirm(h);
    assert(h[GRKIT_HOST_ACTIVE / 4] == a && !recipe_undo_count(h) && native_ic_value == 12);
    assert(!native_ic_chosen(h[GRKIT_HOST_ADJ_IC_TYPE / 4], MENU_NATIVE_IC_TYPE(), 1, 1));
    /* A type that the user then selects on the native slot still counts. */
    native_ic_value = 5;
    assert(native_ic_chosen(h[GRKIT_HOST_ADJ_IC_TYPE / 4], MENU_NATIVE_IC_TYPE(), 1, 1));
    native_ic_value = native_type_shown = 0;
}

/* The keyboard of the camera (runtime/ui_keyboard.h): its hooks serve the GRKit text
   only while GRKit borrows the keyboard, so the copyright text never meets
   a GRKit text. OK gives the typed text to the call after the return, which
   names the recipe. */
static void the_keyboard_serves_the_grkit_text_only_while_borrowed(void)
{
    const u32 keyboard = TEST_OBJECTS + 0x100U, buffer = TEST_OBJECTS + 0x200U;
    volatile u8 *grkit;
    reset();
    install_page(4, "Recipes", 0, 0, GRKIT_CORE_RECIPE, 19);
    test_header[GRKIT_HOST_CAPABILITIES / 4] |= GRKIT_CORE_RECIPE_BIT;
    test_header[GRKIT_HOST_SERVICES / 4] = TEST_SERVICES;
    grkit = (volatile u8 *)ui_word(test_header, UI_KEYBOARD_TEXT);
    BYTE(keyboard, KEYBOARD_FUNCTION) = KEYBOARD_COPYRIGHT;
    for (u32 i = 0; i < 6; ++i) BYTE(buffer, i) = (u8)"Owner"[i];
    /* Not borrowed: the native getter, setter, and length run. */
    assert(!menu_keyboard_text_in(0, buffer) && !menu_keyboard_text_out(0, buffer) && !menu_keyboard_limit(keyboard));
    assert(BYTE(buffer, 0) == 'O' && !ui_keyboard_result(test_header));
    /* Borrowed: the keyboard shows the GRKit text, with at most 16
       characters, and only for its copyright use. */
    ui_word(test_header, UI_KEYBOARD)[0] = UI_KEYBOARD_ARMED;
    strcpy((char *)grkit, "Nega");
    assert(menu_keyboard_text_in(0, buffer) && BYTE(buffer, 0) == 'N' && BYTE(buffer, 4) == 0);
    assert(ui_word(test_header, UI_KEYBOARD)[0] == UI_KEYBOARD_SHOWN);
    assert(menu_keyboard_limit(keyboard) == GRKIT_RECIPE_NAME_CHARS);
    BYTE(keyboard, KEYBOARD_FUNCTION) = KEYBOARD_COPYRIGHT + 1U;
    assert(!menu_keyboard_limit(keyboard));
    BYTE(keyboard, KEYBOARD_FUNCTION) = KEYBOARD_COPYRIGHT;
    /* OK: GRKit takes the text, and the borrow ends. */
    for (u32 i = 0; i < 9; ++i) BYTE(buffer, i) = (u8)"Nega Two"[i];
    assert(menu_keyboard_text_out(0, buffer));
    assert(!ui_word(test_header, UI_KEYBOARD)[0] && ui_keyboard_result(test_header));
    assert(!strcmp((const char *)ui_keyboard_result(test_header), "Nega Two"));
    assert(!menu_keyboard_text_out(0, buffer) && !menu_keyboard_text_in(0, buffer) && !menu_keyboard_limit(keyboard));
    /* The call after the return names the new recipe. */
    test_header[GRKIT_HOST_MENU_LEVEL / 4] = MENU_ROOT;
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = GRAIN_ROW;
    menu_confirm(test_header);
    menu_confirm(test_header);
    assert(recipe_count(test_header) == 1);
    recipe_saved_back(0);
    assert(same(current_module(test_header)->label(test_header, 1), "Nega Two"));
    /* MENU on the keyboard keeps the name. */
    ui_word(test_header, UI_KEYBOARD_RESULT)[0] = 0;
    recipe_renamed_back(0);
    assert(same(current_module(test_header)->label(test_header, 1), "Nega Two"));
    strcpy((char *)grkit, "Rio");
    ui_word(test_header, UI_KEYBOARD_RESULT)[0] = 1;
    recipe_renamed_back(0);
    assert(same(current_module(test_header)->label(test_header, 1), "Rio"));
    /* A change to another controller ends a borrow; the change to the
       keyboard keeps it. */
    ui_word(test_header, UI_KEYBOARD)[0] = UI_KEYBOARD_SHOWN;
    ui_keyboard_change(test_header, KEYBOARD_CONTROLLER);
    assert(ui_word(test_header, UI_KEYBOARD)[0] == UI_KEYBOARD_SHOWN);
    ui_keyboard_change(test_header, KEYBOARD_CONTROLLER + 1U);
    assert(!ui_word(test_header, UI_KEYBOARD)[0] && !menu_keyboard_text_in(0, buffer));
}


/* OK on the keyboard with the text that it started with keeps the automatic
   name of a recipe, so the name follows its look and is not cut to the
   keyboard length. A changed text names the recipe, in ADJ and in MENU. */
static void the_keyboard_keeps_an_unchanged_automatic_name(void)
{
    volatile u8 *grkit;
    reset();
    install_page(4, "Recipes", 0, 0, GRKIT_CORE_RECIPE, 19);
    test_header[GRKIT_HOST_CAPABILITIES / 4] |= GRKIT_CORE_RECIPE_BIT;
    test_header[GRKIT_HOST_SERVICES / 4] = TEST_SERVICES;
    grkit = (volatile u8 *)ui_word(test_header, UI_KEYBOARD_TEXT);
    header_recipe(0, "", RECIPE_USED | RECIPE_LOOK_OFF | 12U << RECIPE_NUMBER_SHIFT);
    header_recipe(1, "", RECIPE_USED | RECIPE_LOOK_OFF | 2U << RECIPE_NUMBER_SHIFT);
    /* The keyboard starts with the automatic name, cut to its length. */
    ui_keyboard_text(test_header, recipe_keyboard_text(test_header, 0), UI_KEYBOARD_SHORT);
    assert(!strcmp((const char *)grkit, "Film Look: Off 1"));
    /* OK without a change: after Save and Rename in ADJ, and in MENU. */
    ui_word(test_header, UI_KEYBOARD_RESULT)[0] = 1;
    recipe_saved_back(0);
    recipe_renamed_back(0);
    recipe_named(0);
    assert(!recipe_name_length(test_header, 0));
    assert(same(menu_recipe_name(test_header, 0), "Film Look: Off 12"));
    ui_keyboard_text(test_header, recipe_keyboard_text(test_header, 1), UI_KEYBOARD_SHORT);
    assert(!strcmp((const char *)grkit, "Film Look: Off 2"));
    ui_word(test_header, UI_KEYBOARD_RESULT)[0] = 1;
    recipe_named(1);
    assert(!recipe_name_length(test_header, 1));
    /* A keyboard that another use held gives no text and keeps the new
       recipe with its automatic name. */
    ui_word(test_header, UI_KEYBOARD_RESULT)[0] = 0;
    strcpy((char *)grkit, "Other");
    recipe_named(1);
    assert(recipe_entries(test_header) == 2 && !recipe_name_length(test_header, 1));
    /* A changed text names the recipe; a shorter one too. */
    ui_word(test_header, UI_KEYBOARD_RESULT)[0] = 1;
    recipe_named(1);
    assert(same(menu_recipe_name(test_header, 1), "Other"));
    strcpy((char *)grkit, "Film Look: Off");
    recipe_saved_back(0);
    assert(same(menu_recipe_name(test_header, 0), "Film Look: Off") && recipe_name_length(test_header, 0) == 14);
    /* A recipe with a typed name keeps the text as its name. */
    ui_keyboard_text(test_header, recipe_keyboard_text(test_header, 1), UI_KEYBOARD_SHORT);
    ui_word(test_header, UI_KEYBOARD_RESULT)[0] = 1;
    recipe_renamed_back(1);
    assert(same(menu_recipe_name(test_header, 1), "Other") && recipe_name_length(test_header, 1) == 5);
}

/* Save keeps the new recipe only with OK on its keyboard: MENU there, which
   changes to another controller while the keyboard shows, takes the recipe
   back, after Save in ADJ and in MENU. Rename keeps the recipe. */
static void a_save_left_without_ok_keeps_no_recipe(void)
{
    reset();
    install_page(4, "Recipes", 0, 0, GRKIT_CORE_RECIPE, 19);
    test_header[GRKIT_HOST_CAPABILITIES / 4] |= GRKIT_CORE_RECIPE_BIT;
    test_header[GRKIT_HOST_SERVICES / 4] = TEST_SERVICES;
    header_recipe(0, "", RECIPE_USED | RECIPE_LOOK_OFF);
    header_recipe(1, "", RECIPE_USED | RECIPE_LOOK_OFF | 2U << RECIPE_NUMBER_SHIFT);
    for (u32 adj = 0; adj < 2; ++adj) {
        u32 n = recipe_entries(test_header);
        ui_word(test_header, UI_KEYBOARD)[0] = UI_KEYBOARD_SHOWN;
        ui_keyboard_change(test_header, KEYBOARD_CONTROLLER + 1U);
        assert(ui_keyboard_left(test_header) && !ui_keyboard_result(test_header));
        if (adj) recipe_saved_back(n - 1U);
        else recipe_named(n - 1U);
        assert(recipe_entries(test_header) == n - 1U);
    }
    header_recipe(0, "", RECIPE_USED | RECIPE_LOOK_OFF);
    ui_word(test_header, UI_KEYBOARD)[0] = UI_KEYBOARD_SHOWN;
    ui_keyboard_change(test_header, KEYBOARD_CONTROLLER + 1U);
    recipe_renamed_back(0);
    assert(recipe_entries(test_header) == 1);
    /* The loader saves a new recipe only after OK, so a camera that turns
       off with the keyboard open keeps no recipe. */
    u32 changes = test_header[GRKIT_HOST_RECIPE_CHANGES / 4], e = recipe_save(test_header);
    assert(test_header[GRKIT_HOST_RECIPE_CHANGES / 4] == changes);
    ui_keyboard_text(test_header, recipe_keyboard_text(test_header, e), UI_KEYBOARD_SHORT);
    ui_word(test_header, UI_KEYBOARD_RESULT)[0] = UI_KEYBOARD_OK;
    recipe_named(e);
    assert(recipe_entries(test_header) == 2 && test_header[GRKIT_HOST_RECIPE_CHANGES / 4] == changes + 1);
}

/* The page lists the recipes that show in ADJ, by their names. OK on one
   applies it, and Fn offers Rename and Delete. */
static void the_recipe_page_lists_the_shown_recipes(void)
{
    reset();
    install_page(4, "Recipes", 0, 0, GRKIT_CORE_RECIPE, 19);
    test_header[GRKIT_HOST_CAPABILITIES / 4] |= GRKIT_CORE_RECIPE_BIT;
    test_header[GRKIT_HOST_SERVICES / 4] = TEST_SERVICES;
    test_header[GRKIT_HOST_ACTIVE / 4] = 0;
    test_header[GRKIT_HOST_GRAIN / 4] = 3;
    /* Film Look Off and Grain 0; a hidden one. */
    header_recipe(0, "Far Away", RECIPE_USED | RECIPE_HIDDEN | RECIPE_LOOK_OFF);
    header_recipe(1, "Street", RECIPE_USED | RECIPE_LOOK_OFF | RECIPE_GRAIN);
    test_header[GRKIT_HOST_MENU_LEVEL / 4] = MENU_ROOT;
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = GRAIN_ROW;
    menu_confirm(test_header);
    assert(count(test_header) == 3);
    assert(same(current_module(test_header)->label(test_header, 0), "Default"));
    assert(same(current_module(test_header)->label(test_header, 1), "Street"));
    assert(same(current_module(test_header)->label(test_header, 2), "Save Settings"));
    /* Save goes after the recipes, and the cursor shows it. */
    u32 recipes = test_header[GRKIT_HOST_RECIPE_CHANGES / 4];
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = 2;
    menu_confirm(test_header);
    assert(recipe_count(test_header) == 3 && test_header[GRKIT_HOST_MENU_CURSOR / 4] == 2);
    assert(test_header[GRKIT_HOST_RECIPE_CHANGES / 4] == recipes + 1);
    assert(current_module(test_header)->checked(test_header, 2) && !current_module(test_header)->checked(test_header, 1));
    /* Street: applied. An apply saves no recipe. */
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = 1;
    menu_confirm(test_header);
    assert(test_header[GRKIT_HOST_GRAIN / 4] == 0 && recipe_undo_count(test_header) == 1);
    assert(test_header[GRKIT_HOST_RECIPE_CHANGES / 4] == recipes + 1);
    /* The Undo row came first, and the cursor stays on the recipe. */
    assert(test_header[GRKIT_HOST_MENU_CURSOR / 4] == 2);
    assert(same(current_module(test_header)->summary(test_header), "Recipes: Street"));
    /* Undo, Off, Street, the saved recipe, Save. */
    assert(count(test_header) == 5 && current_module(test_header)->committed(test_header) == 2);
}

/* A recipe with a name whose effect is not installed shows a mark after its
   name, before OK tells why it does not apply. */
static void the_recipe_page_marks_a_missing_effect(void)
{
    reset();
    install_page(4, "Recipes", 0, 0, GRKIT_CORE_RECIPE, 19);
    test_header[GRKIT_HOST_CAPABILITIES / 4] |= GRKIT_CORE_RECIPE_BIT;
    test_header[GRKIT_HOST_SERVICES / 4] = TEST_SERVICES;
    /* Film Look does not run, so the effect is missing. */
    test_header[GRKIT_HOST_CAPABILITIES / 4] &= ~(u32)GRKIT_CORE_TONE_BIT;
    header_recipe(0, "Street", RECIPE_USED | RECIPE_LOOK_OFF);
    header_recipe(1, "Gone", RECIPE_USED | RECIPE_LOOK_EFFECT | 0x7777U << RECIPE_CODE_SHIFT);
    test_header[GRKIT_HOST_MENU_LEVEL / 4] = MENU_ROOT;
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = GRAIN_ROW;
    menu_confirm(test_header);
    assert(same(current_module(test_header)->label(test_header, 1), "Street"));
    assert(same(current_module(test_header)->label(test_header, 2), "Gone (effect missing)"));
}

/* Each recipe shows its own tile (runtime/recipe_card.h), whatever its
   look: a native type with an icon on the camera, a type without one, and
   Film Look Off. The panel shows the icon of the look. */
static void the_recipe_page_shows_recipe_tiles(void)
{
    static const u16 icons[NATIVE_TYPES] = {NATIVE_TYPE_ICONS};
    u32 missing = NATIVE_TYPES;
    reset();
    install_page(4, "Recipes", 0, 0, GRKIT_CORE_RECIPE, 19);
    test_header[GRKIT_HOST_CAPABILITIES / 4] |= GRKIT_CORE_RECIPE_BIT;
    test_header[GRKIT_HOST_SERVICES / 4] = TEST_SERVICES;
    test_header[GRKIT_HOST_ACTIVE / 4] = 0;
    /* GR III has no Cinema types, GR IV 1.11 no Solarization; GR IV 1.20
       has an icon for each type. */
    for (u32 t = 0; t < NATIVE_TYPES; ++t)
        if (!icons[t] && missing == NATIVE_TYPES) missing = t;
    header_recipe(0, "Standard", RECIPE_USED);
    header_recipe(1, "Missing", RECIPE_USED);
    header_recipe(2, "Off", RECIPE_USED | RECIPE_LOOK_OFF);
    for (u32 i = 0; i < 2; ++i)
        test_header[GRKIT_HOST_RECIPES / 4 + i * GRKIT_RECIPE_WORDS + RECIPE_NATIVE_WORD] =
            ((i ? missing : 0U) + 1U) << NATIVE_TYPE_SHIFT;
    test_header[GRKIT_HOST_MENU_LEVEL / 4] = MENU_ROOT;
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = GRAIN_ROW;
    menu_confirm(test_header);
    assert(count(test_header) == 5);
    assert(icons[0] && icons[0] < GRKIT_ICON_FIRST);
    /* The Off row shows the icon of Off. */
    assert(CURRENT_ICON(0) == GRAIN_TILE(3));
    assert(CURRENT_ICON(1) == GRKIT_ICON_RECIPE(0));
    assert(CURRENT_ICON(2) == GRKIT_ICON_RECIPE(1));
    assert(CURRENT_ICON(3) == GRKIT_ICON_RECIPE(2));
    assert(CURRENT_ICON(4) == GRAIN_TILE(2));
}

static void invalid_cursors_form_no_effect_pointer(void)
{
    adj_pages_start(CROP_RATIO);
    test_header[GRKIT_HOST_MENU_LEVEL / 4] = MENU_ROOT;
    /* Invalid public navigation cursors cannot form an effect pointer. */
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = 999;
    menu_confirm(test_header);
    assert(test_header[GRKIT_HOST_MENU_LEVEL / 4] == MENU_MODULE && test_header[GRKIT_HOST_MODULE / 4] == 0);
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = 999;
    menu_confirm(test_header);
    assert(test_header[GRKIT_HOST_ACTIVE / 4] == 0);
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = 5;
    menu_confirm(test_header);
    assert(test_header[GRKIT_HOST_ACTIVE / 4] == 0x59005000 + 4 * GRKIT_RECORD_SIZE);
    assert(test_header[GRKIT_HOST_FRAME_RATIO / 4] == CROP_RATIO);
    assert(menu_back(test_header));
    assert(test_header[GRKIT_HOST_MENU_CURSOR / 4] == 0);
    test_header[GRKIT_HOST_MODULE / 4] = 999;
    test_header[GRKIT_HOST_MENU_LEVEL / 4] = MENU_MODULE + 1;
    menu_normalize(test_header);
    assert(test_header[GRKIT_HOST_MENU_LEVEL / 4] == MENU_ROOT && test_header[GRKIT_HOST_MODULE / 4] == 0);
    test_header[GRKIT_HOST_FRAME_RATIO / 4] = 999;
    assert(setting_value(test_header, GRKIT_CORE_ASPECT) == 0);
    /* Pages start at multiples of PAGE for every supported catalog row. */
    for (u32 row = 0; row <= 146; ++row) assert(page_start(row) == row / PAGE * PAGE);
}

static void film_look_previews_and_commits_the_highlighted_effect(void)
{
    reset();
    /* Film Look opens at the committed row. */
    test_header[GRKIT_HOST_PREVIEW / 4] = 0;
    test_header[GRKIT_HOST_ACTIVE / 4] = 0x59005000 + 3 * GRKIT_RECORD_SIZE;
    test_header[GRKIT_HOST_MENU_LEVEL / 4] = MENU_ROOT;
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = 0;
    menu_confirm(test_header);
    assert(test_header[GRKIT_HOST_MENU_LEVEL / 4] == MENU_MODULE && test_header[GRKIT_HOST_MODULE / 4] == 0);
    assert(test_header[GRKIT_HOST_MENU_CURSOR / 4] == 4);
    assert(test_header[GRKIT_HOST_PREVIEW / 4] == 0);
    /* Highlighting previews in the live view without committing. Off previews native. */
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = 2;
    highlight(test_header);
    assert(test_header[GRKIT_HOST_PREVIEW / 4] == 0x59005000 + GRKIT_RECORD_SIZE);
    assert(test_header[GRKIT_HOST_ACTIVE / 4] == 0x59005000 + 3 * GRKIT_RECORD_SIZE);
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = 0;
    highlight(test_header);
    assert(test_header[GRKIT_HOST_PREVIEW / 4] == 1);
    assert(test_header[GRKIT_HOST_ACTIVE / 4] == 0x59005000 + 3 * GRKIT_RECORD_SIZE);
    /* MENU restores the committed effect. */
    assert(menu_back(test_header));
    assert(test_header[GRKIT_HOST_PREVIEW / 4] == 0);
    assert(test_header[GRKIT_HOST_ACTIVE / 4] == 0x59005000 + 3 * GRKIT_RECORD_SIZE);
    /* OK commits the highlighted row and ends the preview. */
    menu_confirm(test_header);
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = 1;
    highlight(test_header);
    assert(test_header[GRKIT_HOST_PREVIEW / 4] == 0x59005000);
    menu_confirm(test_header);
    assert(test_header[GRKIT_HOST_ACTIVE / 4] == 0x59005000);
    assert(test_header[GRKIT_HOST_PREVIEW / 4] == 0);
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = 0;
    highlight(test_header);
    menu_confirm(test_header);
    assert(test_header[GRKIT_HOST_ACTIVE / 4] == 0);
    assert(test_header[GRKIT_HOST_PREVIEW / 4] == 0);
    /* Off opens Film Look at the Off row. */
    assert(menu_back(test_header));
    menu_confirm(test_header);
    assert(test_header[GRKIT_HOST_MENU_CURSOR / 4] == 0);
    /* Other levels and modules do not preview effects. */
    assert(menu_back(test_header));
    highlight(test_header);
    assert(test_header[GRKIT_HOST_PREVIEW / 4] == 0);
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = 1;
    menu_confirm(test_header);
    highlight(test_header);
    assert(test_header[GRKIT_HOST_PREVIEW / 4] == 0);
}

static void the_root_has_no_about_row(void)
{
    reset();
    /* With module pages, the root has no About row: the version is in the
       native MENU. */
    test_header[GRKIT_HOST_COUNT / 4] = 5;
    test_header[GRKIT_HOST_PREVIEW / 4] = 0;
    menu_start(test_header);
    assert(count(test_header) == 5 && !(visible_modules(test_header) >> ABOUT_MODULE & 1));
    assert(same(MODULE(ABOUT_MODULE).summary(test_header), "Version 0.0.0"));
    /* An About page cannot stay open: it has no rows. */
    test_header[GRKIT_HOST_MENU_LEVEL / 4] = MENU_MODULE;
    test_header[GRKIT_HOST_MODULE / 4] = ABOUT_MODULE;
    menu_normalize(test_header);
    assert(test_header[GRKIT_HOST_MENU_LEVEL / 4] == MENU_ROOT && test_header[GRKIT_HOST_MENU_CURSOR / 4] == 0);
}

static void a_page_past_the_page_count_has_no_root_row(void)
{
    reset();
    /* A module page after GRKIT_HOST_MODULE_PAGE_COUNT has no root row. The
       others keep their order. */
    test_header[GRKIT_HOST_PREVIEW / 4] = 0;
    test_header[GRKIT_HOST_FRAME_RATIO / 4] = 0;
    test_header[GRKIT_HOST_MODULE_PAGE_COUNT / 4] = 3;
    menu_start(test_header);
    assert(test_header[GRKIT_HOST_MENU_LEVEL / 4] == MENU_ROOT && test_header[GRKIT_HOST_MENU_CURSOR / 4] == 0 && count(test_header) == 3);
    assert(current_module(test_header) == &MODULE(IMAGE_MODULE));
    assert(root_module(test_header, 1) == FRAMING_MODULE);
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = 1;
    assert(same(current_module(test_header)->summary(test_header), "Framing: Off"));
    menu_confirm(test_header);
    assert(test_header[GRKIT_HOST_MENU_LEVEL / 4] == MENU_MODULE && test_header[GRKIT_HOST_MODULE / 4] == FRAMING_MODULE);
    assert(menu_back(test_header));
    assert(test_header[GRKIT_HOST_MENU_LEVEL / 4] == MENU_ROOT && test_header[GRKIT_HOST_MENU_CURSOR / 4] == 1);
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = 2;
    menu_confirm(test_header);
    assert(test_header[GRKIT_HOST_MODULE / 4] == GUIDES_MODULE);
    assert(menu_back(test_header) && test_header[GRKIT_HOST_MENU_CURSOR / 4] == 2);
    /* The page of a module page that is gone does not stay open. */
    test_header[GRKIT_HOST_MENU_LEVEL / 4] = MENU_MODULE;
    test_header[GRKIT_HOST_MODULE / 4] = DATE_MODULE;
    menu_normalize(test_header);
    assert(test_header[GRKIT_HOST_MENU_LEVEL / 4] == MENU_ROOT && test_header[GRKIT_HOST_MENU_CURSOR / 4] == 0);
    test_header[GRKIT_HOST_MENU_LEVEL / 4] = MENU_MODULE;
    test_header[GRKIT_HOST_MODULE / 4] = GRAIN_MODULE;
    menu_normalize(test_header);
    assert(test_header[GRKIT_HOST_MENU_LEVEL / 4] == MENU_ROOT && test_header[GRKIT_HOST_MENU_CURSOR / 4] == 0);
    test_header[GRKIT_HOST_MODULE_PAGE_COUNT / 4] = ALL_PAGES;
}

static void the_root_shows_only_visible_module_pages(void)
{
    reset();
    /* Without effects, the page of Film Look does not show. */
    test_header[GRKIT_HOST_COUNT / 4] = 0;
    assert(visible_modules(test_header) == (1U << FRAMING_MODULE | 1U << GUIDES_MODULE | 1U << DATE_MODULE |
                                            1U << GRAIN_MODULE));
    menu_start(test_header);
    assert(test_header[GRKIT_HOST_MENU_LEVEL / 4] == MENU_ROOT && count(test_header) == 4);
    assert(root_module(test_header, 0) == FRAMING_MODULE);
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = 2;
    menu_confirm(test_header);
    assert(test_header[GRKIT_HOST_MODULE / 4] == DATE_MODULE);
    assert(menu_back(test_header) && test_header[GRKIT_HOST_MENU_CURSOR / 4] == 2);
    /* visible_modules keeps the page that the caller selected. */
    menu_page(test_header, GUIDES_MODULE);
    visible_modules(test_header);
    assert(test_header[GRKIT_HOST_MODULE_CHOICE / 4] == GUIDES_MODULE);
    /* A module page without its slot in GRKIT_HOST_MODULE_PAGE_COUNT does not
       show. Without a module page, the root shows About alone. The installer
       installs no menu hook then, so only an inconsistent header gets here. */
    test_header[GRKIT_HOST_MODULE_PAGE_COUNT / 4] = 0;
    assert(!(visible_modules(test_header) >> GUIDES_MODULE & 1));
    menu_start(test_header);
    assert(test_header[GRKIT_HOST_MENU_LEVEL / 4] == MENU_ROOT && count(test_header) == 1);
    assert(current_module(test_header) == &MODULE(ABOUT_MODULE));
    menu_confirm(test_header);
    assert(test_header[GRKIT_HOST_MENU_LEVEL / 4] == MENU_ROOT && !menu_back(test_header));
    /* Film Look alone keeps the root level. Its page opens at the committed
       effect, where Fn applies. */
    test_header[GRKIT_HOST_MODULE_PAGE_COUNT / 4] = 1;
    test_header[GRKIT_HOST_COUNT / 4] = 5;
    test_header[GRKIT_HOST_ACTIVE / 4] = 0x59005000 + 2 * GRKIT_RECORD_SIZE;
    menu_start(test_header);
    assert(test_header[GRKIT_HOST_MENU_LEVEL / 4] == MENU_ROOT && count(test_header) == 1);
    menu_confirm(test_header);
    assert(test_header[GRKIT_HOST_MENU_LEVEL / 4] == MENU_MODULE && test_header[GRKIT_HOST_MODULE / 4] == IMAGE_MODULE);
    assert(test_header[GRKIT_HOST_MENU_CURSOR / 4] == 3 && parameters_row(test_header));
    test_header[GRKIT_HOST_MENU_CURSOR / 4] = 1;
    highlight(test_header);
    assert(test_header[GRKIT_HOST_PREVIEW / 4] == 0x59005000);
    assert(menu_back(test_header));
    assert(test_header[GRKIT_HOST_PREVIEW / 4] == 0 && test_header[GRKIT_HOST_MENU_LEVEL / 4] == MENU_ROOT);
    test_header[GRKIT_HOST_MODULE_PAGE_COUNT / 4] = ALL_PAGES;
}

static void adj_reopens_on_the_row_of_the_last_module(void)
{
    reset();
    /* ADJ reopens at the root, on the row of the last module. A module without
       a row, or a module that is not valid, reopens at the first row. */
    test_header[GRKIT_HOST_MENU_LEVEL / 4] = MENU_MODULE;
    test_header[GRKIT_HOST_MODULE / 4] = GRAIN_MODULE;
    menu_reopen(test_header);
    assert(test_header[GRKIT_HOST_MENU_LEVEL / 4] == MENU_ROOT && test_header[GRKIT_HOST_MENU_CURSOR / 4] == GRAIN_ROW);
    test_header[GRKIT_HOST_MODULE / 4] = ABOUT_MODULE;
    menu_reopen(test_header);
    assert(test_header[GRKIT_HOST_MENU_CURSOR / 4] == 0);
    test_header[GRKIT_HOST_MODULE / 4] = GUIDES_MODULE;
    menu_reopen(test_header);
    assert(test_header[GRKIT_HOST_MENU_CURSOR / 4] == GUIDES_ROW);
    test_header[GRKIT_HOST_MODULE_PAGE_COUNT / 4] = 3;
    test_header[GRKIT_HOST_MODULE / 4] = DATE_MODULE;
    menu_reopen(test_header);
    assert(test_header[GRKIT_HOST_MENU_CURSOR / 4] == 0);
    test_header[GRKIT_HOST_MODULE_PAGE_COUNT / 4] = ALL_PAGES;
    test_header[GRKIT_HOST_MODULE / 4] = 999;
    menu_reopen(test_header);
    assert(test_header[GRKIT_HOST_MENU_LEVEL / 4] == MENU_ROOT && test_header[GRKIT_HOST_MENU_CURSOR / 4] == 0);
}

/* A settings entry opens the native rows from the ADJ root. Each row changes
   only its setting; the root title and tile do not follow the first value. */
static void direct_settings_have_independent_rows(void)
{
    reset();
    volatile u32 *h = test_header;
    const u32 address = TEST_PAGE + DATE_MODULE * TEST_PAGE_SIZE;
    *page_at(address + PAGE_KIND) = PAGE_SETTINGS;
    *page_at(address + PAGE_FLAGS) = 0;
    *page_at(address + PAGE_SUMMARIES) = 0;
    *page_at(address + PAGE_LABELS) = 0;
    menu_start(h);
    h[GRKIT_HOST_MENU_CURSOR / 4] = DATE_ROW;
    assert(settings_target(h, TEST_OBJECTS) == DATE_MODULE);
    assert(direct_settings_event(h, EV_CONFIRM) && direct_settings_event(h, EV_RIGHT));
    assert(!direct_settings_event(h, EV_LEFT) && !direct_settings_event(h, EV_UP));
    h[GRKIT_HOST_MENU_EVENTS / 4] = 2;
    h[GRKIT_HOST_MENU_EVENT_RING / 4] = EV_ADJ_PRESS;
    assert(!direct_settings_event(h, EV_CONFIRM));
    h[GRKIT_HOST_MENU_EVENT_RING / 4] = 0;
    test_movie = 1;
    assert(settings_target(h, TEST_OBJECTS) == MODULE_TOTAL);
    test_movie = 0;
    const MenuPage *module = menu_page(h, DATE_MODULE);
    assert(same(module->summary(h), "Date Imprint"));
    DATE_STYLE = 4;
    assert(module->icon(h, 0) == DATE_TILE(0));
    menu_confirm(h);
    assert(h[GRKIT_HOST_MENU_LEVEL / 4] == MENU_ROOT);
    const Setting *rows = menu_page(h, DATE_MODULE)->settings;
    rows[0].set(h, 2);
    rows[1].set(h, 1);
    assert(DATE_STYLE == 2 && DATE_LOOK == 1);
    rows[0].set(h, 0);
    assert(DATE_STYLE == 0 && DATE_LOOK == 1);
    h[GRKIT_HOST_MODULE / 4] = DATE_MODULE;
    menu_reopen(h);
    assert(h[GRKIT_HOST_MENU_LEVEL / 4] == MENU_ROOT && h[GRKIT_HOST_MENU_CURSOR / 4] == DATE_ROW);
    assert(DATE_STYLE == 0 && DATE_LOOK == 1);
    menu_page(h, DATE_MODULE);
    rows[1].set(h, 0);
    assert(DATE_STYLE == 0 && DATE_LOOK == 0);
    /* A single row with a single value remains an ADJ settings entry. */
    settings_memory[2 + 1 * 3 + 2] = 1;
    *page_at(address + PAGE_SETTING_ROWS) = 1;
    assert(visible_modules(h) & (1U << DATE_MODULE));
    assert(settings_target(h, TEST_OBJECTS) == DATE_MODULE);
}
/* A later settings row lists its values in the order of the row
   (GrkitPage.row_orders, ABI 2.11): Date Look as GR II, Classic, GR1s. The
   page shows, marks, and stores the value of each place. */
static void a_later_settings_row_lists_its_values_in_its_order(void)
{
    reset();
    volatile u32 *h = test_header;
    const u32 address = TEST_PAGE + DATE_MODULE * TEST_PAGE_SIZE, titles = address + 0x100, orders = titles + TEXT_LIST,
              order = orders + 8;
    /* The title list of the fixture starts at byte 56, where a longer page
       has its orders: it moves, and the fields after the 40 bytes are 0. */
    for (u32 language = 0; language < GRKIT_TEXT_LANGUAGES; ++language)
        *page_at(titles + language * 4) = *page_at(address + PAGE_TITLES + language * 4);
    *page_at(address + PAGE_TITLE) = titles;
    for (u32 at = 40; at < PAGE_ROW_ORDERS; at += 4) *page_at(address + at) = 0;
    *page_at(address) = PAGE_ROW_ORDERS;
    *page_at(address + PAGE_ROW_ORDERS_AT) = orders;
    *page_at(orders) = 0;
    *page_at(orders + 4) = order;
    *page_at(order) = 2U | 0U << 8 | 1U << 16;
    const Setting *rows = menu_page(h, DATE_MODULE)->settings;
    assert(rows[1].values(h) == 3 && same(rows[1].value_text(h, 0), "GR II") &&
           same(rows[1].value_text(h, 1), "Classic") && same(rows[1].value_text(h, 2), "GR1s"));
    DATE_LOOK = 0;
    assert(rows[1].get(h) == 1);
    rows[1].set(h, 0);
    assert(DATE_LOOK == 2 && rows[1].get(h) == 0);
    /* The first row keeps the order of its values. */
    assert(same(rows[0].value_text(h, 1), "'YY M D"));
}

static void a_native_value_page_measures_its_own_title(void)
{
    reset();
    test_header[GRKIT_HOST_SERVICES / 4] = TEST_SERVICES;
    /* Each native value page shows on the shared SelectMenuController with
       the title ID of its borrowed page, and the title view measures its text
       only when that ID changes. Strength of Grain after Color of Halation
       (both row 1) showed "Stren". The page keeps the title view that it
       showed, and the next value page resets it before its start. */
    static const u32 row_texts[] = SETTINGS_ROW_TEXTS, pages[] = SETTINGS_PAGES;
    volatile u32 *block = settings_block(test_header);
    const u32 title = TEST_OBJECTS + 0x2c00;
    test_header[GRKIT_HOST_SETTINGS / 4] = DATE_MODULE + 1;
    ((volatile u8 *)block)[SUBMENU_KIND_ROWS] = 2;
    assert(!check_word(test_header, CHECK_TITLE)[0]);
    /* Before a value page showed its title, nothing is reset. */
    view_calls = 0;
    assert(menu_settings_controller(pages[1]) == pages[1]);
    assert(!view_called(FW_STRING_VIEW_RESET));
    /* The title of the open value page keeps its view. */
    assert(menu_text_override(title, row_texts[1]) == ((u32)(block + SETTINGS_LABELS / 4 + 4) | 1U));
    assert(check_word(test_header, CHECK_TITLE)[0] == title);
    /* A row label of the settings page is not the title. */
    assert(menu_settings_controller(SETTINGS_SUBMENU) == SETTINGS_SUBMENU);
    menu_text_override(title + 4, row_texts[1]);
    assert(check_word(test_header, CHECK_TITLE)[0] == title);
    /* The next value page resets the title view, which still shows the
       title ID of a borrowed page. */
    MENU_OBJECT_HALF(title, STRING_VIEW_TEXT) = (unsigned short)row_texts[1];
    view_calls = 0;
    assert(menu_settings_controller(pages[1]) == pages[1]);
    int at = view_index(FW_STRING_VIEW_RESET);
    assert(at >= 0 && view_args[at][0] == title && !view_args[at][1] && !view_args[at][2]);
    /* So does a native value page after it, which has the same title ID. */
    test_header[GRKIT_HOST_SETTINGS / 4] = 0;
    view_calls = 0;
    assert(menu_settings_controller(pages[1]) == pages[1]);
    at = view_index(FW_STRING_VIEW_RESET);
    assert(at >= 0 && view_args[at][0] == title);
    /* A view that shows another text ID is no longer the title: the menu
       freed it, and nothing resets it. */
    MENU_OBJECT_HALF(title, STRING_VIEW_TEXT) = 0x1234;
    view_calls = 0;
    assert(menu_settings_controller(pages[1]) == pages[1]);
    assert(!view_called(FW_STRING_VIEW_RESET));
    MENU_OBJECT_HALF(title, STRING_VIEW_TEXT) = 0;
    check_word(test_header, CHECK_TITLE)[0] = 0;
}

static void the_date_imprint_settings_page_reads_and_stores_values(void)
{
    reset();
    /* The settings page of Date Imprint: the date style, then the look. Only
       Date Imprint has one. */
    for (u32 module = 0; module < MODULE_TOTAL; ++module)
        assert(!MODULE(module).settings == (module != DATE_MODULE && module != MANAGE_MODULE));
    const Setting *page = MODULE(DATE_MODULE).settings;
    volatile u32 *block = settings_block(test_header);
    const u32 view = 0x59100000;
    static const u32 row_texts[] = SETTINGS_ROW_TEXTS, pages[] = SETTINGS_PAGES;
    assert(same(page[0].label(test_header), "Date Style") && same(page[1].label(test_header), "Date Look"));
    assert(page[0].values(test_header) == 6 && page[1].values(test_header) == 3);
    for (u32 value = 0; value < 6; ++value)
        assert(same(page[0].value_text(test_header, value), stamp_names[value]));
    assert(same(page[1].value_text(test_header, 0), "Classic") && same(page[1].value_text(test_header, 2), "GR II"));
    /* The title view of each submenu page is reset before the page sets its
       title ID, so the title measures its own text: GRKit pages share one
       title ID. */
    MENU_OBJECT_WORD(TEST_OBJECTS + 0x2c00, SUBMENU_TITLE_STRING) = view;
    view_calls = 0;
    menu_settings_title(TEST_OBJECTS + 0x2c00);
    assert(view_calls == 1 && view_functions[0] == FW_STRING_VIEW_RESET && view_args[0][0] == view &&
           !view_args[0][1] && !view_args[0][2]);
    MENU_OBJECT_WORD(TEST_OBJECTS + 0x2c00, SUBMENU_TITLE_STRING) = 0;
    view_calls = 0;
    menu_settings_title(TEST_OBJECTS + 0x2c00);
    menu_settings_title(0);
    assert(!view_calls);
    /* Without a page the native table, methods, and text stay. */
    test_header[GRKIT_HOST_SETTINGS / 4] = 0;
    assert(menu_settings_kinds() == FW_SUBMENU_KINDS);
    assert(!menu_settings_count(0, 0, 1) && !menu_settings_apply(1, 0, 0) && !menu_settings_current(0, 0, 0));
    assert(!menu_text_override(view, SETTINGS_TITLE_TEXT));
    /* A page reads the private entry at the index of the borrowed one.
       Date Imprint has two rows, which settings_start writes as the row
       count of the entry. */
    test_header[GRKIT_HOST_SETTINGS / 4] = DATE_MODULE + 1;
    assert(settings_count(test_header, page) == 2);
    ((volatile u8 *)block)[SUBMENU_KIND_ROWS] = 2;
    assert(settings_page(test_header) == page);
    assert(menu_settings_kinds() + SETTINGS_SUBMENU_KIND * SUBMENU_KIND_SIZE == (u32)block);
    assert(menu_settings_count(0, 0, 0) == 7 && menu_settings_count(0, 0, 1) == 4);
    /* OK stores a value of the row's setting, and the page marks it. */
    DATE_STYLE = 0;
    DATE_LOOK = 0;
    assert(menu_settings_apply(4, 0, 0) == 1 && DATE_STYLE == 4);
    assert(menu_settings_apply(2, 0, 1) == 1 && DATE_LOOK == 2);
    assert(menu_settings_apply(3, 0, 1) == 1 && DATE_LOOK == 2);
    assert(menu_settings_current(4, 0, 0) == 2 && menu_settings_current(3, 0, 0) == 1);
    assert(menu_settings_current(2, 0, 1) == 2 && menu_settings_current(0, 0, 1) == 1);
    /* A stored look out of range reads as classic. */
    DATE_LOOK = 7;
    assert(menu_settings_current(0, 0, 1) == 2);
    /* The title and the row labels replace their text IDs, in the font of
       the menu language. A value view shows its value for the title ID. */
    for (u32 i = 0; i < SETTINGS_VIEW_SLOTS * 3; ++i) block[SETTINGS_VIEWS / 4 + i] = 0;
    block[SETTINGS_VIEWS / 4 + 3] = view;
    block[SETTINGS_VIEWS / 4 + 4] = 0x104;
    assert(menu_text_override(view, SETTINGS_TITLE_TEXT) == ((u32)(block + SETTINGS_VIEWS / 4 + 4) | 1U));
    assert(menu_text_override(view + 4, SETTINGS_TITLE_TEXT) == ((u32)(block + SETTINGS_LABELS / 4) | 1U));
    assert(menu_text_override(view, row_texts[0]) == ((u32)(block + SETTINGS_LABELS / 4 + 2) | 1U));
    assert(menu_text_override(view, row_texts[1]) == ((u32)(block + SETTINGS_LABELS / 4 + 4) | 1U));
    /* The label of a row past the rows of the page keeps its text. */
    assert(!menu_text_override(view, row_texts[2]));
    /* A change to the submenu or to its value pages keeps the page. Any
       other controller, such as ADJ (0x2000000), ends it. */
    menu_settings_controller(SETTINGS_SUBMENU);
    menu_settings_controller(pages[0]);
    menu_settings_controller(pages[1]);
    assert(test_header[GRKIT_HOST_SETTINGS / 4] == DATE_MODULE + 1);
    menu_settings_controller(0x2000000);
    assert(!test_header[GRKIT_HOST_SETTINGS / 4] && !menu_text_override(view, SETTINGS_TITLE_TEXT));
    /* A stored module without settings, or out of range, has no page. */
    test_header[GRKIT_HOST_SETTINGS / 4] = FRAMING_MODULE + 1;
    assert(!settings_page(test_header));
    test_header[GRKIT_HOST_SETTINGS / 4] = 99;
    assert(!settings_page(test_header) && menu_settings_kinds() == FW_SUBMENU_KINDS);
}

/* The module list holds Guides and Date Imprint, which loaded, and a
   module that did not link. Its settings follow the three module
   settings: CORE.OFF, CORE.POS, and CORE.ROWS of each. */
static void install_module_list(void)
{
    u32 entry;
    _Static_assert(MANAGE_STRIDE == 60 && MANAGE_HEADER == 96, "The test list matches manage.h");
    settings_memory[0] = 12;
    for (u32 i = 0; i < 3; ++i) {
        settings_memory[2 + (3 + 3 * i) * 3 + 1] = 0;
        settings_memory[2 + (3 + 3 * i) * 3 + 2] = 2;
        settings_memory[2 + (4 + 3 * i) * 3 + 1] = 0;
        settings_memory[2 + (4 + 3 * i) * 3 + 2] = MANAGE_POS_VALUES;
        settings_memory[2 + (5 + 3 * i) * 3 + 1] = 0;
        settings_memory[2 + (5 + 3 * i) * 3 + 2] = 1U << MANAGE_OPTION_VALUES;
    }
    manage_memory[0] = 3;
    manage_memory[1] = 3;
    entry = MANAGE_ENTRY(0);
    manage_memory[entry] = MANAGE_LOADED;
    manage_memory[entry + 1] = TEST_PAGE + 2 * TEST_PAGE_SIZE + PAGE_TITLES;
    manage_memory[entry + 2] = 7;
    manage_memory[entry + MANAGE_LANGUAGES / 4] = GRKIT_TEXT_LANGUAGES;
    entry += MANAGE_STRIDE / 4;
    manage_memory[entry] = MANAGE_LOADED;
    manage_memory[entry + 1] = TEST_PAGE + 3 * TEST_PAGE_SIZE + PAGE_TITLES;
    manage_memory[entry + 2] = MANAGE_NO_TILE;
    manage_memory[entry + MANAGE_LANGUAGES / 4] = GRKIT_TEXT_LANGUAGES;
    entry += MANAGE_STRIDE / 4;
    manage_memory[entry] = 52;
    manage_memory[entry + 2] = MANAGE_NO_TILE;
    ascii((unsigned short *)&manage_memory[entry + MANAGE_NAME / 4], "BROKEN (52)");
    test_header[GRKIT_HOST_MANAGE / 4] = TEST_MANAGE;
}

/* The rows of the GRKit root of ADJ. */
static u32 count_root(volatile u32 *h)
{
    u32 level = h[GRKIT_HOST_MENU_LEVEL / 4], n;
    h[GRKIT_HOST_MENU_LEVEL / 4] = MENU_ROOT;
    n = count(h);
    h[GRKIT_HOST_MENU_LEVEL / 4] = level;
    return n;
}
static void the_adj_order_page_moves_modules(void)
{
    const Setting *page;
    u32 roots;
    reset();
    /* The value page records a moved module in the services block. */
    test_header[GRKIT_HOST_SERVICES / 4] = TEST_SERVICES;
    test_header[GRKIT_HOST_MENU_LEVEL / 4] = MENU_ROOT;
    roots = count(test_header);
    assert(!(visible_modules(test_header) >> MANAGE_MODULE & 1));
    install_module_list();
    /* The root has no ADJ Order row: it is in the GRKit tab of MENU.
       A loaded page finds its listed module by its title, and each loaded
       page shows. */
    assert(count(test_header) == roots && !(visible_modules(test_header) >> MANAGE_MODULE & 1));
    assert(page_listed(test_header, 2) == 0 && page_listed(test_header, 3) == 1 && page_listed(test_header, 0) == MANAGE_MODULES);
    assert(visible_modules(test_header) >> 3 & 1);
    /* ADJ Order lists the modules that ADJ can show, by their page titles.
       BROKEN (52) did not link, so it has no page and no row. */
    test_header[GRKIT_HOST_MENU_LEVEL / 4] = MENU_MODULE;
    test_header[GRKIT_HOST_MODULE / 4] = MANAGE_MODULE;
    assert(same(current_module(test_header)->title(test_header), "ADJ Order"));
    /* The menu finds these modules when ADJ Order opens or the section is
       added. The text hooks read only the result. */
    assert(!manage_adj_modules(test_header) && !count(test_header));
    manage_adj_refresh(test_header);
    assert(test_header[GRKIT_HOST_ADJ_MODULES / 4] == 3);
    assert(manage_adj_modules(test_header) == 3 && count(test_header) == 2);
    assert(same(MODULE(MANAGE_MODULE).label(test_header, 0), "Guides"));
    assert(same(MODULE(MANAGE_MODULE).label(test_header, 1), "Date Imprint"));
    /* The settings page: a row for each of these modules, in order, whose
       values are the positions 1 and 2. */
    test_header[GRKIT_HOST_SETTINGS / 4] = MANAGE_MODULE + 1;
    page = settings_page(test_header);
    assert(page == MODULE(MANAGE_MODULE).settings && settings_count(test_header, page) == 2);
    /* settings_start writes the row count; a row past it gets no hook. */
    ((volatile u8 *)settings_block(test_header))[SUBMENU_KIND_ROWS] = 2;
    assert(!menu_settings_count(0, 0, 2) && !menu_settings_apply(0, 0, 4));
    assert(same(page[0].label(test_header), "Guides") && same(page[1].label(test_header), "Date Imprint"));
    /* The places of a row: Top 1 to Top 4, the positions 1 and 2 of the
       root, then Hidden. Date Imprint is at position 2. */
    const u32 P = MANAGE_PINS;
    assert(P == 4 && menu_settings_count(0, 0, 1) == P + 3 + 1);
    assert(same(page[1].value_text(test_header, 0), "Top 1") && same(page[1].value_text(test_header, P - 1), "Top 4"));
    assert(same(page[1].value_text(test_header, P), "1") && same(page[1].value_text(test_header, P + 1), "2"));
    assert(same(page[1].value_text(test_header, P + 2), "Hidden"));
    assert(menu_settings_current(P + 1, 0, 1) == 2 && menu_settings_current(P, 0, 1) == 1);
    /* Position 1 moves Date Imprint first. Each module of the page gets its
       position, and BROKEN (52) keeps its own. */
    assert(menu_settings_apply(P, 0, 1) == 1);
    assert(settings_memory[2 + 7 * 3 + 1] == 1 && settings_memory[2 + 4 * 3 + 1] == 2 && settings_memory[2 + 10 * 3 + 1] == 0);
    assert(same(page[0].label(test_header), "Date Imprint") && same(page[1].label(test_header), "Guides"));
    assert(menu_settings_current(P, 0, 0) == 2);
    /* The return from the value page labels the rows in the new order:
       "Date Imprint", then "Guides", with the cursor on Date Imprint. */
    assert(menu_settings_controller(SETTINGS_SUBMENU) == SETTINGS_SUBMENU);
    assert(test_header[GRKIT_HOST_SETTINGS / 4] == MANAGE_MODULE + 1);
    assert(services_word(test_header, SERVICES_MENU + MENU_ROWS_BACK_ROW)[0] == 1);
    services_word(test_header, SERVICES_MENU + MENU_ROWS_BACK_ROW)[0] = 0;
    assert(settings_block(test_header)[SETTINGS_LABELS / 4 + 2] == ((12 + 1) | 0x100));
    assert(settings_block(test_header)[SETTINGS_LABELS / 4 + 4] == ((6 + 1) | 0x100));
    /* The order applies at once: the page of Date Imprint comes first in
       the root of ADJ, and no restart is due. */
    assert(root_row(test_header, 3) + 1 == root_row(test_header, 2) && root_module(test_header, root_row(test_header, 3)) == 3);
    assert(same(MODULE(MANAGE_MODULE).summary(test_header), "Modules"));
    /* Position 2 moves it last again: the order of this start. */
    assert(menu_settings_apply(P + 1, 0, 0) == 1);
    assert(same(page[0].label(test_header), "Guides") && same(page[1].label(test_header), "Date Imprint"));
    assert(settings_memory[2 + 10 * 3 + 1] == 0);
    assert(same(MODULE(MANAGE_MODULE).summary(test_header), "Modules"));
    assert(root_row(test_header, 2) + 1 == root_row(test_header, 3));
    {
        u32 pages[MANAGE_PINS], roots_before = count_root(test_header);
        /* Top 1 gives Date Imprint the first entry of the toolbar: the page
           lists it first, the root no longer shows it, and the toolbar has
           its page. The module keeps working. */
        assert(menu_settings_apply(0, 0, 1) == 1);
        assert(settings_memory[2 + 7 * 3 + 1] == MANAGE_POS_PIN && settings_memory[2 + 4 * 3 + 1] == 1);
        assert(same(page[0].label(test_header), "Date Imprint") && menu_settings_current(0, 0, 0) == 2);
        assert(count_root(test_header) == roots_before - 1 && root_module(test_header, 0) == 2);
        assert(toolbar_pages(test_header, pages) == 1 && pages[0] == 3);
        {
            /* Movie mode keeps the entry while movies have the page, as
               with a layer on their live view, and hides it otherwise. */
            u32 *layer = (u32 *)&test_header[GRKIT_HOST_MODULE_LAYERS / 4];
            u32 setting = layer[1], flags = layer[2];
            test_movie = 1;
            menu_mode(test_header, TEST_OBJECTS);
            assert(!toolbar_pages(test_header, pages));
            layer[1] = test_header[GRKIT_HOST_MODULE_PAGES / 4 + 3 * 4 + 1];
            layer[2] = flags | GRM_LAYER_MOVIE;
            assert(toolbar_pages(test_header, pages) == 1 && pages[0] == 3);
            layer[1] = setting; layer[2] = flags;
            test_movie = 0;
            menu_mode(test_header, TEST_OBJECTS);
        }
        {
            /* The entry of Date Imprint has no GRKit list behind it: OK on a
               value closes ADJ, as on a native entry. The same page from the
               GRKit list returns there. */
            u32 controller = test_header[GRKIT_HOST_MENU_CONTROLLER / 4], level = test_header[GRKIT_HOST_MENU_LEVEL / 4];
            u32 module = test_header[GRKIT_HOST_MODULE / 4];
            test_header[GRKIT_HOST_MENU_CONTROLLER / 4] = 0x1000;
            test_header[GRKIT_HOST_MENU_LEVEL / 4] = MENU_MODULE;
            test_header[GRKIT_HOST_MODULE / 4] = 3;
            pin_word(test_header, MENU_ROWS_PIN)[0] = 1;
            assert(pin_page(0x1000) == 3 && !confirm_returns(test_header, 0x1000));
            pin_word(test_header, MENU_ROWS_PIN)[0] = 0;
            assert(confirm_returns(test_header, 0x1000));
            test_header[GRKIT_HOST_MENU_CONTROLLER / 4] = controller;
            test_header[GRKIT_HOST_MENU_LEVEL / 4] = level;
            test_header[GRKIT_HOST_MODULE / 4] = module;
        }
        /* Hidden: Guides leaves the root, and the page lists it last. Its
           places: Top 1, Top 2, position 1 of the empty root, Hidden. */
        assert(same(page[1].label(test_header), "Guides") && menu_settings_count(0, 0, 1) == P + 2 + 1);
        assert(menu_settings_apply(P + 1, 0, 1) == 1 && settings_memory[2 + 4 * 3 + 1] == MANAGE_POS_HIDDEN);
        /* The row shows Hidden, and the value page has its mark there. */
        assert(same(page[1].value_text(test_header, page[1].get(test_header)), "Hidden"));
        assert(menu_settings_current(P + 1, 0, 1) == 2);
        assert(count_root(test_header) == roots_before - 2 && toolbar_pages(test_header, pages) == 1);
        /* Top 1 for Guides: Date Imprint takes the place that Guides left. */
        assert(menu_settings_apply(0, 0, 1) == 1);
        assert(settings_memory[2 + 4 * 3 + 1] == MANAGE_POS_PIN && settings_memory[2 + 7 * 3 + 1] == MANAGE_POS_HIDDEN);
        assert(toolbar_pages(test_header, pages) == 1 && pages[0] == 2);
        /* Back to the order of this start. */
        settings_memory[2 + 4 * 3 + 1] = 1;
        settings_memory[2 + 7 * 3 + 1] = 2;
        assert(count_root(test_header) == roots_before && !toolbar_pages(test_header, pages));
    }
    /* A page of six rows: the entry has no room for the controller of the
       last row, so OK on it opens the value page of SETTINGS_ALIAS for the
       last row: its title is the label of the last row, and its methods
       are those of the last row. The submenu shows its own labels again. */
    {
        volatile u32 *block = settings_block(test_header);
        static const u32 row_texts[] = SETTINGS_ROW_TEXTS, pages[] = SETTINGS_PAGES;
        const u32 kind = 0x21c, view = TEST_OBJECTS + 0x2c00;
        _Static_assert(sizeof(row_texts) / sizeof(row_texts[0]) == SETTINGS_LABEL_ROWS, "A label for each row");
        ((volatile u8 *)block)[SUBMENU_KIND_ROWS] = SETTINGS_LABEL_ROWS;
        block[SUBMENU_KIND_ROW_KINDS / 4] = kind;
        assert(menu_settings_row_controller(kind, SETTINGS_LABEL_ROWS - 1) == pages[SETTINGS_ALIAS]);
        assert(menu_settings_controller(pages[SETTINGS_ALIAS]) == pages[SETTINGS_ALIAS]);
        assert(test_header[GRKIT_HOST_SETTINGS / 4] == (MANAGE_MODULE + 1 | (SETTINGS_LABEL_ROWS - 1) << SETTINGS_OPEN_ROW));
        assert(settings_alias(test_header, SETTINGS_ALIAS) == SETTINGS_LABEL_ROWS - 1 && settings_alias(test_header, 1) == 1);
        assert(menu_text_override(view, row_texts[SETTINGS_ALIAS]) ==
               ((u32)(block + SETTINGS_LABELS / 4 + SETTINGS_LABEL_ROWS * 2) | 1U));
        /* The last row is past the modules of the group: its value page
           moves no module, where that of the first row would. */
        assert(menu_settings_apply(2, 0, SETTINGS_ALIAS) == 1);
        assert(same(page[0].label(test_header), "Guides") && same(page[1].label(test_header), "Date Imprint"));
        assert(menu_settings_controller(SETTINGS_SUBMENU) == SETTINGS_SUBMENU);
        assert(test_header[GRKIT_HOST_SETTINGS / 4] == MANAGE_MODULE + 1);
        /* The return reads the rows of the page again: its two modules.
           The six rows of this case are set again. */
        assert(((volatile u8 *)block)[SUBMENU_KIND_ROWS] == 2);
        ((volatile u8 *)block)[SUBMENU_KIND_ROWS] = SETTINGS_LABEL_ROWS;
        assert(menu_text_override(view, row_texts[SETTINGS_ALIAS]) == ((u32)(block + SETTINGS_LABELS / 4 + 2) | 1U));
        assert(menu_text_override(view, row_texts[SETTINGS_LABEL_ROWS - 1]) ==
               ((u32)(block + SETTINGS_LABELS / 4 + SETTINGS_LABEL_ROWS * 2) | 1U));
        /* The value page of the first row is its own. */
        assert(menu_settings_row_controller(pages[SETTINGS_ALIAS], 0) == pages[SETTINGS_ALIAS]);
        assert(menu_settings_controller(pages[SETTINGS_ALIAS]) == pages[SETTINGS_ALIAS]);
        assert(!(test_header[GRKIT_HOST_SETTINGS / 4] & SETTINGS_OPEN_ROWS));
        ((volatile u8 *)block)[SUBMENU_KIND_ROWS] = 2;
    }
}

static void options_hide_values_that_are_off_in_adj(void)
{
    reset();
    install_module_list();
    /* A page with options hides the values that are off in ADJ: the bits
       of CORE.ROWS of its module. Off stays. A hidden value of the
       setting shows no checked row. */
    *page_at(TEST_PAGE + 2 * TEST_PAGE_SIZE + PAGE_FLAGS) |= CHOICE_OPTIONS;
    test_header[GRKIT_HOST_MENU_LEVEL / 4] = MENU_MODULE;
    test_header[GRKIT_HOST_MODULE / 4] = GUIDES_MODULE;
    settings_memory[2 + 1] = 1;
    assert(count(test_header) == 6 && MODULE(GUIDES_MODULE).committed(test_header) == 1);
    settings_memory[2 + 5 * 3 + 1] = 1U << 1 | 1U;
    assert(count(test_header) == 5 && same(MODULE(GUIDES_MODULE).label(test_header, 0), "Off"));
    assert(same(MODULE(GUIDES_MODULE).label(test_header, 1), "Center") && !MODULE(GUIDES_MODULE).committed(test_header));
    assert(!MODULE(GUIDES_MODULE).checked(test_header, 0) && !MODULE(GUIDES_MODULE).checked(test_header, 1));
    settings_memory[2 + 5 * 3 + 1] = 0;
    settings_memory[2 + 1] = 0;
    *page_at(TEST_PAGE + 2 * TEST_PAGE_SIZE + PAGE_FLAGS) &= ~CHOICE_OPTIONS;
}

static void enable_applies_at_once(void)
{
    reset();
    install_module_list();
    test_header[GRKIT_HOST_MENU_LEVEL / 4] = MENU_MODULE;
    test_header[GRKIT_HOST_MODULE / 4] = MANAGE_MODULE;
    /* Enable Off of a loaded module applies at once, as a soft Off: its
       page leaves the root of ADJ, and no restart is due. */
    settings_memory[2 + 6 * 3 + 1] = 1;
    assert(manage_stopped(test_header, 1));
    assert(!(visible_modules(test_header) >> 3 & 1));
    assert(same(MODULE(MANAGE_MODULE).summary(test_header), "Modules"));
    /* On applies at once too. */
    settings_memory[2 + 6 * 3 + 1] = 0;
    assert(!manage_stopped(test_header, 1) && visible_modules(test_header) >> 3 & 1);
    /* Safe mode shows in the summary. */
    manage_memory[2] = MANAGE_SAFE_MODE;
    assert(same(MODULE(MANAGE_MODULE).summary(test_header), "Modules: Safe mode"));
    /* A count past the list lists nothing. */
    manage_memory[0] = MANAGE_MODULES + 1;
    test_header[GRKIT_HOST_MENU_LEVEL / 4] = MENU_ROOT;
    assert(!manage_count(test_header));
}

/* The GRKit switch stops each module at once, as a soft Off does, and keeps
   the Enable of each: On starts again each module whose Enable is On. In
   ADJ, it is a root row after the module pages, with a page of On and Off. */
static void the_switch_stops_each_module_at_once(void)
{
    volatile u32 *h = test_header;
    const u32 tone = 1U << (GRKIT_CORE_TONE - GRKIT_CORE_SETTING_BASE),
              aspect = 1U << (GRKIT_CORE_ASPECT - GRKIT_CORE_SETTING_BASE);
    u32 roots, n;
    reset();
    install_module_list();
    h[GRKIT_HOST_SERVICES / 4] = TEST_SERVICES;
    h[GRKIT_HOST_MENU_LEVEL / 4] = MENU_ROOT;
    /* Without a switch in the module list, the root has no switch row. */
    roots = count(h);
    assert(!manage_switch(h) && !manage_all_off(h) && !(visible_modules(h) >> SWITCH_MODULE & 1));
    /* The switch, CORE.OFF, follows the choices of the modules. Guides
       uses Film Look and Framing here. */
    settings_memory[0] = 13;
    settings_memory[2 + 12 * 3 + 2] = 2;
    manage_memory[MANAGE_SWITCH / 4] = 12 + 1;
    manage_memory[MANAGE_ENTRY(0) + MANAGE_USES / 4] = tone | aspect;
    assert(count(h) == roots + 1 && root_module(h, roots) == SWITCH_MODULE);
    /* Under the GRKit title of the root, the row is Enable. */
    assert(same(MODULE(SWITCH_MODULE).summary(h), "Enable: On"));
    assert(MODULE(SWITCH_MODULE).icon(h, roots) == GRKIT_ICON_MODULES);
    assert(!MODULE(SWITCH_MODULE).settings);
    /* The page: Off first, as on each module page, then On; it opens at the
       value. */
    menu_open(h, SWITCH_MODULE);
    assert(count(h) == 2 && h[GRKIT_HOST_MENU_CURSOR / 4] == 1 && same(current_module(h)->title(h), "Enable"));
    assert(same(MODULE(SWITCH_MODULE).label(h, 0), "Off") && same(MODULE(SWITCH_MODULE).label(h, 1), "On"));
    assert(!MODULE(SWITCH_MODULE).checked(h, 0) && MODULE(SWITCH_MODULE).checked(h, 1));
    assert(MODULE(SWITCH_MODULE).icon(h, 0) == GRKIT_ICON_OFF && MODULE(SWITCH_MODULE).icon(h, 1) == GRKIT_ICON_MODULES);
    /* An update that waits adds its row, which asks on OK and changes
       nothing else. */
    h[GRKIT_HOST_UPDATE / 4] = GRKIT_UPDATE_WAITING;
    assert(count(h) == 3 && MODULE(SWITCH_MODULE).icon(h, SWITCH_ROW_UPDATE) == GRKIT_ICON_UPDATE &&
           !MODULE(SWITCH_MODULE).checked(h, SWITCH_ROW_UPDATE));
    assert(same(current_module(h)->title(h), "Enable"));
    /* The root row then has the dot, and the page opens on the update under
       the GRKit title. */
    h[GRKIT_HOST_MENU_LEVEL / 4] = MENU_ROOT;
    assert(MODULE(SWITCH_MODULE).icon(h, roots) == GRKIT_ICON_MODULES_UPDATE);
    menu_open(h, SWITCH_MODULE);
    assert(update_row(h) && same(current_module(h)->title(h), "GRKit"));
    MODULE(SWITCH_MODULE).apply(h, SWITCH_ROW_UPDATE);
    assert(!manage_all_off(h));
    /* Execute confirms it and asks for the cue of the live view. */
    update_adj_done(1, 0);
    assert(h[GRKIT_HOST_UPDATE / 4] == GRKIT_UPDATE_CONFIRMED && count(h) == 2 && !update_row(h) &&
           h[GRKIT_HOST_MENU_CURSOR / 4] == 1 && h[GRKIT_HOST_CUE_LABEL / 4] == GRKIT_CUE_UPDATE_RESTART &&
           h[GRKIT_HOST_LOAD_CUE / 4] == GRKIT_CUE_PENDING);
    h[GRKIT_HOST_CUE_LABEL / 4] = h[GRKIT_HOST_LOAD_CUE / 4] = 0;
    h[GRKIT_HOST_UPDATE / 4] = 0;
    h[GRKIT_HOST_MENU_CURSOR / 4] = 1;
    /* An ADJ exit on the page, such as a half-press with Off highlighted,
       keeps the switch On. */
    h[GRKIT_HOST_MENU_CURSOR / 4] = 0;
    exit_commit(h);
    assert(!manage_all_off(h) && h[GRKIT_HOST_MODULE / 4] == SWITCH_MODULE);
    /* Off stops each loaded module at once and counts as one change. The
       Enable of each keeps its value. No capability runs, and Framing
       sends the native 3:2 request again for the full area. */
    n = h[GRKIT_HOST_STATE_CHANGES / 4];
    h[GRKIT_HOST_MENU_CURSOR / 4] = 0;
    menu_confirm(h);
    assert(manage_all_off(h) && settings_memory[2 + 12 * 3 + 1] == 1 && h[GRKIT_HOST_STATE_CHANGES / 4] == n + 1);
    assert(manage_stopped(h, 0) && manage_stopped(h, 1) && !manage_off(h, 0) && !manage_off(h, 1));
    assert(services_word(h, SERVICES_SUSPENDED)[0] == 2);
    assert(!h[GRKIT_HOST_CAPABILITIES / 4] && framing_requests == 1);
    /* The pages of the modules leave the root, and the switch stays. */
    h[GRKIT_HOST_MENU_LEVEL / 4] = MENU_ROOT;
    assert(count(h) == roots - 1 && !(visible_modules(h) >> 2 & 1) && !(visible_modules(h) >> 3 & 1));
    assert(root_module(h, roots - 2) == SWITCH_MODULE);
    /* The root row shows the Modules tile with a line through it. */
    assert(same(MODULE(SWITCH_MODULE).summary(h), "Enable: Off") &&
           MODULE(SWITCH_MODULE).icon(h, 0) == GRKIT_ICON_MODULES_OFF);
    /* An update can wait while GRKit is off. Its confirm moves the cursor to
       Off, so the next OK does not turn GRKit on, and the dot goes away. */
    h[GRKIT_HOST_UPDATE / 4] = GRKIT_UPDATE_WAITING;
    assert(MODULE(SWITCH_MODULE).icon(h, 0) == GRKIT_ICON_MODULES_UPDATE);
    menu_open(h, SWITCH_MODULE);
    assert(update_row(h));
    update_adj_done(1, 0);
    assert(h[GRKIT_HOST_MENU_CURSOR / 4] == 0 && manage_all_off(h));
    h[GRKIT_HOST_MENU_LEVEL / 4] = MENU_ROOT;
    assert(MODULE(SWITCH_MODULE).icon(h, 0) == GRKIT_ICON_MODULES_OFF);
    h[GRKIT_HOST_UPDATE / 4] = h[GRKIT_HOST_CUE_LABEL / 4] = h[GRKIT_HOST_LOAD_CUE / 4] = 0;
    /* Film Look keeps its effect, and the viewfinder shows the native
       icon. */
    h[GRKIT_HOST_ACTIVE / 4] = 0x59005000;
    assert(selected_icon(h) == GRKIT_ICON_OFF);
    /* On starts the modules whose Enable is On: Date Imprint stays Off. */
    settings_memory[2 + 6 * 3 + 1] = 1;
    manage_set_all_off(h, 0);
    assert(!manage_all_off(h) && !manage_stopped(h, 0) && manage_stopped(h, 1));
    assert(h[GRKIT_HOST_CAPABILITIES / 4] == (tone | aspect) && framing_requests == 2);
    assert(selected_icon(h) == 0x8000);
    assert(visible_modules(h) >> 2 & 1 && !(visible_modules(h) >> 3 & 1));
    settings_memory[2 + 6 * 3 + 1] = 0;
    /* Refresh geometry in other native aspects too, without changing the native choice. */
    native_aspect_value = 1;
    manage_set_all_off(h, 1);
    assert(framing_requests == 3 && native_aspect_value == 1 && requested_crop == 0);
    manage_set_all_off(h, 0);
    assert(framing_requests == 4 && native_aspect_value == 1);
    native_aspect_value = 0;
    /* In safe mode no module loads, and the switch does not show. */
    for (u32 i = 0; i < 3; ++i) manage_memory[MANAGE_ENTRY(i)] = MANAGE_SAFE;
    assert(!manage_switch_shown(h) && !(visible_modules(h) >> SWITCH_MODULE & 1));
    h[GRKIT_HOST_ACTIVE / 4] = 0;
}

static void stopping_the_mode_provider_restores_legacy_capture_geometry(void)
{
    volatile u32 *h = test_header;
    reset();
    install_module_list();
    h[GRKIT_HOST_SERVICES / 4] = TEST_SERVICES;
    manage_memory[MANAGE_ENTRY(0) + MANAGE_USES / 4] = GRKIT_CORE_ASPECT_BIT;
    manage_memory[MANAGE_ENTRY(1) + MANAGE_USES / 4] = GRKIT_CORE_ASPECT_MODE_BIT;
    manage_suspend(h);
    setting_store(h, GRKIT_CORE_ASPECT, 1);
    setting_store(h, GRKIT_CORE_ASPECT_MODE, 1);
    assert(requested_crop == 0);
    for (u32 native = 0; native < 4; ++native) {
        u32 requests = framing_requests;
        u32 crop = !native || FRAMING_CROP_KEEPS(native, 1) ? 1 : 0;
        native_aspect_value = native;
        setting_store(h, manage_off_handle(h, 1), 1);
        manage_off_changed(h);
        assert(h[GRKIT_HOST_CAPABILITIES / 4] == GRKIT_CORE_ASPECT_BIT);
        assert(h[GRKIT_HOST_ASPECT_MODE / 4] == 1 && framing_crop(h) == 1);
        assert(framing_requests == requests + 1 && requested_crop == crop);
        assert(h[GRKIT_HOST_FRAME_CROP / 4] == crop && native_aspect_value == native);
        setting_store(h, manage_off_handle(h, 1), 0);
        manage_off_changed(h);
        assert(framing_requests == requests + 2 && requested_crop == 0);
        assert(h[GRKIT_HOST_FRAME_CROP / 4] == 0 && framing_crop(h) == 0);
    }
    /* Stopping Framing clears XPan geometry even when GR IV keeps native capture id 2. */
#ifdef FRAMING_XPAN_NATIVE
    native_aspect_value = FRAMING_XPAN_NATIVE;
#else
    native_aspect_value = 0;
#endif
    setting_store(h, GRKIT_CORE_ASPECT_MODE, 0);
    assert(requested_crop == 1);
    setting_store(h, manage_off_handle(h, 0), 1);
    manage_off_changed(h);
    assert(h[GRKIT_HOST_CAPABILITIES / 4] == GRKIT_CORE_ASPECT_MODE_BIT);
    assert(requested_crop == 0 && h[GRKIT_HOST_FRAME_CROP / 4] == 0 && framing_selection(h) == 0);
    setting_store(h, manage_off_handle(h, 0), 0);
    manage_off_changed(h);
    assert(requested_crop == 1 && h[GRKIT_HOST_FRAME_CROP / 4] == 1 && framing_selection(h) == 1);
}

/* ADJ Order has a row for each module that ADJ can show: here each listed
   module has a page of two rows. The kind table entry has room for the
   labels of six rows and the controllers of five: a later label shows in a
   view slot, and OK on a later row opens the value page of SETTINGS_ALIAS
   for that row. */
static void the_adj_order_page_has_a_row_for_each_module(void)
{
    static const u32 pages[] = SETTINGS_PAGES;
    volatile u32 *h = test_header, *block;
    const u32 last = MANAGE_MODULES - 1, native = 0x1234, view = 0x5b000000;
    _Static_assert(MANAGE_HEADER + MANAGE_MODULES * MANAGE_STRIDE <= TEST_EFFECTS - TEST_MANAGE &&
                   sizeof(settings_memory) >= 4 * (2 + 3 * (3 + 3 * MANAGE_MODULES)), "The test memory holds the list");
    _Static_assert(TEST_PAGE_SLOTS >= MANAGE_MODULES && GRKIT_MODULE_PAGES_MAX >= MANAGE_MODULES, "A page for each module");
    reset();
    settings_memory[0] = 3 + 3 * MANAGE_MODULES;
    for (u32 i = 0; i < MANAGE_MODULES; ++i) {
        u32 entry = MANAGE_ENTRY(i);
        char name[] = "Module A";
        settings_memory[2 + (3 + 3 * i) * 3 + 2] = 2;
        settings_memory[2 + (4 + 3 * i) * 3 + 2] = MANAGE_POS_VALUES;
        settings_memory[2 + (5 + 3 * i) * 3 + 2] = 1U << MANAGE_OPTION_VALUES;
        static const char *const two_rows[] = {"Off", "On"};
        name[7] = (char)('A' + i);
        install_page(i, name, two_rows, 2, 3 + 3 * i, 0);
        manage_memory[entry] = MANAGE_LOADED;
        manage_memory[entry + 1] = TEST_PAGE + i * TEST_PAGE_SIZE + PAGE_TITLES;
        manage_memory[entry + 2] = MANAGE_NO_TILE;
        manage_memory[entry + MANAGE_LANGUAGES / 4] = GRKIT_TEXT_LANGUAGES;
        ascii((unsigned short *)&manage_memory[entry + MANAGE_NAME / 4], name);
    }
    manage_memory[0] = MANAGE_MODULES;
    manage_memory[1] = 3;
    h[GRKIT_HOST_MANAGE / 4] = TEST_MANAGE;
    settings_start(h, MANAGE_MODULE);
    block = settings_block(h);
    assert(settings_rows(h) == MANAGE_MODULES);
    /* The entry holds the labels of the first rows. Their views measure
       the label again, as a move changes the label and keeps its ID. A
       later row shows its label in a view slot. */
    object_memory[ROW_LABEL_VIEW / 4] = view;
    for (u32 i = 0; i < SETTINGS_LABEL_ROWS; ++i) {
        view_calls = 0;
        assert(menu_settings_row_label(native, TEST_OBJECTS, i) == native && view_called(FW_STRING_VIEW_RESET));
    }
    assert(menu_settings_row_label(native, TEST_OBJECTS, last) == SETTINGS_TITLE_TEXT);
    assert(menu_text_override(view, SETTINGS_TITLE_TEXT) ==
           ((u32)(block + SETTINGS_VIEWS / 4 + SETTINGS_LABEL_SLOT(last) * 3 + 1) | 1U));
    assert(block[SUBMENU_KIND_VALUES / 4 + 2 * last] == (u32)(unsigned long)menu_settings_value_15);
    /* OK on a row of the entry opens its own value page. */
    assert(menu_settings_row_controller(pages[1], 1) == pages[1]);
    assert(!(h[GRKIT_HOST_SETTINGS / 4] & SETTINGS_OPEN_ROWS));
    /* OK on the last row opens the value page of SETTINGS_ALIAS, which
       shows each place: the two entries of the toolbar, each position, and
       Hidden. Position 1 moves the last module first. */
    assert(menu_settings_row_controller(native, last) == pages[SETTINGS_ALIAS]);
    assert(menu_settings_controller(pages[SETTINGS_ALIAS]) == pages[SETTINGS_ALIAS]);
    assert(settings_alias(h, SETTINGS_ALIAS) == last);
    assert(menu_settings_count(0, 0, SETTINGS_ALIAS) == MANAGE_PINS + MANAGE_MODULES + 1 + 1);
    assert(menu_settings_current(MANAGE_PINS + last, 0, SETTINGS_ALIAS) == 2);
    assert(menu_settings_apply(MANAGE_PINS, 0, SETTINGS_ALIAS) == 1);
    assert(same(manage_settings[0].label(h), "Module P") && same(manage_settings[1].label(h), "Module A"));
    /* The return to the page forgets the row. */
    assert(menu_settings_controller(SETTINGS_SUBMENU) == SETTINGS_SUBMENU);
    assert(settings_alias(h, SETTINGS_ALIAS) == SETTINGS_ALIAS);
    /* The draw of a submenu with SUBMENU_ROWS row views shows each row. The
       firmware keeps a submenu that it built before INSTALL, with the five
       views of the stock constructor: the page then shows five rows, so the
       draw, Down, and OK read no view past the list. */
    const u32 list = TEST_OBJECTS + 0x2800;
    WORD(list, LIST_ROWS) = 0x59200000;
    WORD(list, LIST_ROWS + 4) = 0x59200000 + 4 * SUBMENU_ROWS;
    assert(menu_settings_kinds_draw(list) + SETTINGS_SUBMENU_KIND * SUBMENU_KIND_SIZE == (u32)block);
    assert(settings_rows(h) == MANAGE_MODULES);
    WORD(list, LIST_ROWS + 4) = 0x59200000 + 4 * 5;
    assert(menu_settings_kinds_draw(list) + SETTINGS_SUBMENU_KIND * SUBMENU_KIND_SIZE == (u32)block);
    assert(settings_rows(h) == 5 && !settings_row_page(h, 5) && settings_row_page(h, 4));
    /* A native page keeps its entry. */
    h[GRKIT_HOST_SETTINGS / 4] = 0;
    assert(menu_settings_kinds_draw(list) == FW_SUBMENU_KINDS && settings_rows(h) == 5);
    WORD(list, LIST_ROWS) = WORD(list, LIST_ROWS + 4) = 0;
}

/* The state file keeps CORE.POS, so a release never changes its values: 1 to
   10 are positions of the root, 11 is Hidden, 12 to 15 are the entries of the
   toolbar, and the positions after 10 follow. */
static void the_saved_places_keep_their_values(void)
{
    volatile u32 *h = test_header;
    static const struct { u32 saved, place, key; } places[] = {
        {0, MANAGE_PLACE_ROOT, MANAGE_DEFAULT_KEY}, {1, MANAGE_PLACE_ROOT, MANAGE_PINS + 1},
        {10, MANAGE_PLACE_ROOT, MANAGE_PINS + 10}, {11, MANAGE_PLACE_HIDDEN, 2 * MANAGE_DEFAULT_KEY},
        {12, MANAGE_PLACE_PIN, 0}, {15, MANAGE_PLACE_PIN + 3, 3}, {16, MANAGE_PLACE_ROOT, MANAGE_PINS + 11},
    };
    reset();
    install_module_list();
    for (u32 i = 0; i < sizeof(places) / sizeof(places[0]); ++i) {
        settings_memory[2 + 4 * 3 + 1] = places[i].saved;
        assert(manage_place(h, 0) == places[i].place && manage_key(h, 0) == places[i].key);
    }
    assert(manage_root_value(1) == 1 && manage_root_value(10) == 10 && manage_root_value(11) == 16);
}

/* The effect list: Portra 400 and Velvia 100 installed as records 0 and
   1, and Gold 200 Off, not installed. Their choices follow the settings
   of the GRKit tab. The options rows of MENU (runtime/menu.c) turn
   them on or off with effects_turn. */
static void install_effect_list(void)
{
    _Static_assert(EFFECTS_STRIDE == 44 && EFFECTS_HEADER == 8, "The test list matches effects.h");
    static const char *const effect_names[] = {"Portra 400", "Velvia 100", "Gold 200"};
    volatile unsigned *list = &manage_memory[(TEST_EFFECTS - TEST_MANAGE) / 4];
    settings_memory[0] = 15;
    for (u32 i = 0; i < 3; ++i) {
        settings_memory[2 + (12 + i) * 3 + 1] = i == 2;
        settings_memory[2 + (12 + i) * 3 + 2] = EFFECT_CHOICE_VALUES;
        list[2 + i * 11] = i == 2 ? EFFECT_OFF : EFFECT_LOADED;
        list[2 + i * 11 + 1] = i == 2 ? EFFECTS_NO_RECORD : i;
        memset((void *)&list[2 + i * 11 + 2], 0, 36);
        ascii((unsigned short *)&list[2 + i * 11 + 2], effect_names[i]);
    }
    list[0] = 3; list[1] = 12;
}

static void film_look_lists_the_installed_effects_that_are_on(void)
{
    reset();
    install_effect_list();
    test_header[GRKIT_HOST_COUNT / 4] = 5;
    /* A module reads and sets CORE.TONE as a setting: n + 1 for record n. */
    assert(setting_limit(test_header, GRKIT_CORE_TONE) == 6);
    setting_store(test_header, GRKIT_CORE_TONE, 2);
    assert(setting_value(test_header, GRKIT_CORE_TONE) == 2 && tone_value(test_header) == 2);
    setting_store(test_header, GRKIT_CORE_TONE, 6);
    assert(setting_value(test_header, GRKIT_CORE_TONE) == 2);
    setting_store(test_header, GRKIT_CORE_TONE, 0);
    assert(!setting_value(test_header, GRKIT_CORE_TONE) && !test_header[GRKIT_HOST_ACTIVE / 4]);
    /* Without a list, Film Look shows Off and each record. */
    test_header[GRKIT_HOST_MENU_LEVEL / 4] = MENU_MODULE;
    test_header[GRKIT_HOST_MODULE / 4] = IMAGE_MODULE;
    assert(count(test_header) == 6);
    /* With the list, Film Look shows Off and the installed effects that
       are On, in the order of their choices, and no other row. */
    test_header[GRKIT_HOST_EFFECTS / 4] = TEST_EFFECTS;
    assert(count(test_header) == 3 && tone_page_values(test_header) == 3);
    assert(tone_row_index(test_header, 1) == 0 && tone_row_index(test_header, 2) == 1);
    assert(MODULE(IMAGE_MODULE).parameters(test_header, 2) && !MODULE(IMAGE_MODULE).parameters(test_header, 0));
    assert(PAGE_ICON(IMAGE_MODULE, 2) == GRKIT_ICON_EFFECT(1));
    /* A new order shows at once: Velvia 100 first. */
    settings_memory[2 + 13 * 3 + 1] = 1 << 1;
    settings_memory[2 + 12 * 3 + 1] = 2 << 1;
    assert(tone_row_index(test_header, 1) == 1 && tone_row_index(test_header, 2) == 0 && !effects_changed(test_header));
    MODULE(IMAGE_MODULE).apply(test_header, 2);
    assert(tone_value(test_header) == 1 && MODULE(IMAGE_MODULE).committed(test_header) == 2);
    /* Off of the committed Portra 400 hides it at once and commits Off. On
       shows it again. */
    effects_turn(test_header, 0, 1);
    assert(effects_off(test_header, 0) && !tone_value(test_header) && count(test_header) == 2);
    assert(tone_row_index(test_header, 1) == 1 && MODULE(IMAGE_MODULE).committed(test_header) == 0);
    effects_turn(test_header, 0, 0);
    assert(!effects_off(test_header, 0) && count(test_header) == 3);
    /* Gold 200, which did not install, waits for the next start when it
       turns On. */
    effects_turn(test_header, 2, 0);
    assert(!effects_off(test_header, 2) && effects_changed(test_header) && count(test_header) == 3);
    effects_turn(test_header, 2, 1);
    assert(!effects_changed(test_header));
}

/* Movies take the Film Look of still pictures. While ADJ shows in movie
   mode, GRKit shows only the pages that movies have, at the places of still
   mode. Its page of Film Look sets the same effect, and a native type that
   is selected in movie mode ends it, as in still mode. */
static void movies_take_the_film_look(void)
{
    volatile u32 *h = test_header;
    const u32 second = 0x59005000 + GRKIT_RECORD_SIZE;
    reset();
    install_effect_list();
    h[GRKIT_HOST_EFFECTS / 4] = TEST_EFFECTS;
    h[GRKIT_HOST_CAPABILITIES / 4] |= GRKIT_CORE_TONE_BIT;
    h[GRKIT_HOST_MENU_LEVEL / 4] = MENU_ROOT;
    test_movie = 1;
    menu_mode(h, TEST_OBJECTS);
    assert(count(h) == 1 && root_module(h, 0) == IMAGE_MODULE);
    /* Off: the native icon in the movie live view. */
    assert(!tone_committed(h) && menu_viewfinder_icon_select(0x166, 1) == 0x166);
    menu_confirm(h);
    h[GRKIT_HOST_MENU_CURSOR / 4] = 2;
    menu_confirm(h);
    assert(h[GRKIT_HOST_ACTIVE / 4] == second && tone_committed(h) == 2);
    assert(menu_viewfinder_icon_select(0x166, 1) == GRKIT_ICON_EFFECT(1));
    /* Still mode shows the same effect. */
    test_movie = 0;
    menu_mode(h, TEST_OBJECTS);
    assert(tone_committed(h) == 2);
    test_movie = 1;
    menu_mode(h, TEST_OBJECTS);
    native_ic_selected(h);
    assert(!h[GRKIT_HOST_ACTIVE / 4]);
    /* A page whose setting a layer on the live view of movies uses shows
       too: Guides, not Framing. */
    h[GRKIT_HOST_MODULE_LAYERS / 4 + 2] |= GRM_LAYER_MOVIE;
    assert(visible_modules(h) == (1U << IMAGE_MODULE | 1U << GUIDES_MODULE));
    h[GRKIT_HOST_MODULE_LAYERS / 4 + 2] &= ~GRM_LAYER_MOVIE;
    /* Without a page that movies have, About shows alone, as in still mode. */
    h[GRKIT_HOST_MODULE_PAGES / 4 + 1] = GRKIT_CORE_GRAIN;
    assert(visible_modules(h) == 1U << ABOUT_MODULE);
    test_movie = 0;
}

/* The Wi-Fi service reads the effect list and sets the choices through the
   mailbox (runtime/control.h), as the options rows and Order do. */
static u32 look_command(u32 command, const u32 *words, u32 count, u32 *length)
{
    static struct control_request request;
    request.command = command; request.length = 4 * count;
    if (count) memcpy(request.payload, words, 4 * count);
    *length = 0;
    u32 result = control_dispatch((void *)test_header, &request, length);
    memcpy(control_words, request.payload, sizeof(control_words));
    return result;
}
static void the_service_reads_and_sets_the_effect_choices(void)
{
    reset();
    install_effect_list();
    volatile u32 *h = test_header;
    u32 length, words[4];
    for (u32 i = 0; i < 3; ++i) settings_memory[2 + (12 + i) * 3] = 0x1000 + i;
    h[GRKIT_HOST_COUNT / 4] = 2;
    h[GRKIT_HOST_EFFECTS / 4] = TEST_EFFECTS;
    h[GRKIT_HOST_SERVICES / 4] = TEST_SERVICES;
    /* Without CORE.TONE, the camera has no effects. */
    h[GRKIT_HOST_CAPABILITIES / 4] &= ~GRKIT_CORE_TONE_BIT;
    assert(look_command(GRKIT_CONTROL_LOOKS_READ, 0, 0, &length) == GRKIT_CONTROL_UNSUPPORTED);
    h[GRKIT_HOST_CAPABILITIES / 4] |= GRKIT_CORE_TONE_BIT;
    /* Velvia 100 is committed. A recipe and a mode-dial set name effects. */
    setting_store(h, GRKIT_CORE_TONE, 2);
    /* Recipe slot 3, number 2, named "Odd", uses effect 0x123: the use
       names its slot + 1 and number, and the name words follow it. */
    h[GRKIT_HOST_RECIPES / 4 + 3 * GRKIT_RECIPE_WORDS] = RECIPE_USED | RECIPE_LOOK_EFFECT | 0x123U << RECIPE_CODE_SHIFT | 2U << RECIPE_NUMBER_SHIFT;
    h[GRKIT_HOST_RECIPE_NAMES / 4 + 3 * GRKIT_RECIPE_NAME_WORDS] = 'O' | 'd' << 7 | 'd' << 14;
    assert(look_command(GRKIT_CONTROL_LOOKS_READ, 0, 0, &length) == 0);
    assert(length == GRKIT_CONTROL_LOOKS_HEADER + 3 * GRKIT_CONTROL_LOOK_ENTRY + 4 + 4 * GRKIT_RECIPE_NAME_WORDS);
    assert(control_words[0] == 3 && control_words[1] == 0x1001 && control_words[2] == h[GRKIT_HOST_STATE_CHANGES / 4] && control_words[3] == 1);
    assert(control_words[4] == 0x1000 && control_words[5] == 0 && control_words[6] == 1);
    assert(control_words[10] == 0x1002 && control_words[11] == 1 && control_words[12] == 0);
    assert(control_words[13] == (0x123U | 4U << GRKIT_CONTROL_USE_ORIGIN_SHIFT | 2U << GRKIT_CONTROL_USE_NUMBER_SHIFT | GRKIT_CONTROL_USE_NAMED));
    assert(control_words[14] == ('O' | 'd' << 7 | 'd' << 14) && !control_words[15]);
    assert(look_command(GRKIT_CONTROL_LOOKS_READ, words, 1, &length) == GRKIT_CONTROL_BAD_LENGTH);
    /* Off of the committed effect commits Off, as its checkbox does. */
    words[0] = 0x1001; words[1] = 1;
    assert(look_command(GRKIT_CONTROL_LOOK_TURN, words, 2, &length) == 0 && !length);
    assert(effects_off(h, 1) && !tone_value(h));
    words[1] = 0;
    assert(look_command(GRKIT_CONTROL_LOOK_TURN, words, 2, &length) == 0 && !effects_off(h, 1));
    words[1] = 2;
    assert(look_command(GRKIT_CONTROL_LOOK_TURN, words, 2, &length) == GRKIT_CONTROL_INVALID);
    words[0] = 0x2000; words[1] = 1;
    assert(look_command(GRKIT_CONTROL_LOOK_TURN, words, 2, &length) == GRKIT_CONTROL_CHANGED);
    assert(look_command(GRKIT_CONTROL_LOOK_TURN, words, 1, &length) == GRKIT_CONTROL_BAD_LENGTH);
    /* A page that lists the effects is open: nothing changes. */
    words[0] = 0x1000;
    h[GRKIT_HOST_MENU_CONTROLLER / 4] = 0x54000000;
    assert(look_command(GRKIT_CONTROL_LOOK_TURN, words, 2, &length) == GRKIT_CONTROL_BUSY && !effects_off(h, 0));
    /* The GRKit menu of ADJ shows: the change closes ADJ with one request
       and applies when it goes again after the exit. */
    services_word(h, SERVICES_MENU + MENU_ROWS_CURRENT)[0] = ADJ_CONTROLLER;
    assert(look_command(GRKIT_CONTROL_LOOK_TURN, words, 2, &length) == GRKIT_CONTROL_CLOSING && !effects_off(h, 0));
    assert(look_command(GRKIT_CONTROL_LOOK_TURN, words, 2, &length) == GRKIT_CONTROL_CLOSING && adj_ok_posts == 1);
    /* A native page that GRKit opens from ADJ keeps the change waiting. */
    menu_closed(h);
    h[GRKIT_HOST_RETURN / 4] = RETURN_OPENING;
    assert(look_command(GRKIT_CONTROL_LOOK_TURN, words, 2, &length) == GRKIT_CONTROL_BUSY && adj_ok_posts == 1);
    h[GRKIT_HOST_RETURN / 4] = 0;
    h[GRKIT_HOST_MENU_CONTROLLER / 4] = 0;
    services_word(h, SERVICES_MENU + MENU_ROWS_CURRENT)[0] = SHOOTING_CONTROLLER;
    assert(look_command(GRKIT_CONTROL_LOOK_TURN, words, 2, &length) == 0 && effects_off(h, 0));
    words[1] = 0;
    assert(look_command(GRKIT_CONTROL_LOOK_TURN, words, 2, &length) == 0 && !effects_off(h, 0));
    /* A RAW development keeps a change waiting only while it runs. */
    h[GRKIT_HOST_DEVELOP / 4] = 1;
    develop_copy_running = 1;
    assert(look_command(GRKIT_CONTROL_LOOK_TURN, words, 2, &length) == GRKIT_CONTROL_BUSY);
    develop_copy_running = 0;
    assert(look_command(GRKIT_CONTROL_LOOK_TURN, words, 2, &length) == 0);
    h[GRKIT_HOST_DEVELOP / 4] = 0;
    words[1] = 1;
    services_word(h, SERVICES_MENU + MENU_ROWS_CURRENT)[0] = SETTINGS_SUBMENU;
    assert(look_command(GRKIT_CONTROL_LOOK_TURN, words, 2, &length) == GRKIT_CONTROL_BUSY);
    /* The information page shows a GRKit view: nothing changes. */
    services_word(h, SERVICES_MENU + MENU_ROWS_CURRENT)[0] = INFO_CONTROLLER;
    services_word(h, SERVICES_MENU + MENU_ROWS_ABOUT)[0] = MENU_ABOUT_GRKIT;
    assert(look_command(GRKIT_CONTROL_LOOK_TURN, words, 2, &length) == GRKIT_CONTROL_BUSY);
    services_word(h, SERVICES_MENU + MENU_ROWS_ABOUT)[0] = 0;
    /* Playback and the other pages of MENU take a change, as the shooting
       screen does. */
    services_word(h, SERVICES_MENU + MENU_ROWS_CURRENT)[0] = 0x4000000;
    assert(look_command(GRKIT_CONTROL_LOOK_TURN, words, 2, &length) == 0 && effects_off(h, 0));
    words[1] = 0;
    assert(look_command(GRKIT_CONTROL_LOOK_TURN, words, 2, &length) == 0 && !effects_off(h, 0));
    services_word(h, SERVICES_MENU + MENU_ROWS_CURRENT)[0] = SHOOTING_CONTROLLER;
    /* A new order: each effect once. */
    words[0] = 0x1002; words[1] = 0x1000; words[2] = 0x1001;
    assert(look_command(GRKIT_CONTROL_LOOKS_ORDER, words, 3, &length) == 0);
    assert(effects_choice(h, 2) == (1U << 1 | 1U) && effects_choice(h, 0) == 2U << 1 && effects_choice(h, 1) == 3U << 1);
    assert(effects_at(h, 0) == 2 && effects_at(h, 1) == 0 && effects_at(h, 2) == 1);
    assert(look_command(GRKIT_CONTROL_LOOKS_ORDER, words, 2, &length) == GRKIT_CONTROL_CHANGED);
    words[2] = 0x1000;
    assert(look_command(GRKIT_CONTROL_LOOKS_ORDER, words, 3, &length) == GRKIT_CONTROL_INVALID);
    words[2] = 0x2000;
    assert(look_command(GRKIT_CONTROL_LOOKS_ORDER, words, 3, &length) == GRKIT_CONTROL_CHANGED);
    /* Apply commits an effect as its row of Film Look in ADJ does. An
       effect that is Off, or that did not install (Gold 200), does not
       apply. */
    words[0] = 0x1000;
    assert(look_command(GRKIT_CONTROL_LOOK_APPLY, words, 1, &length) == 0 && !length && setting_value(h, GRKIT_CORE_TONE) == 1);
    words[0] = 0x1002;
    assert(look_command(GRKIT_CONTROL_LOOK_APPLY, words, 1, &length) == GRKIT_CONTROL_INVALID && setting_value(h, GRKIT_CORE_TONE) == 1);
    effects_turn(h, 1, 1);
    words[0] = 0x1001;
    assert(look_command(GRKIT_CONTROL_LOOK_APPLY, words, 1, &length) == GRKIT_CONTROL_INVALID && setting_value(h, GRKIT_CORE_TONE) == 1);
    effects_turn(h, 1, 0);
    assert(look_command(GRKIT_CONTROL_LOOK_APPLY, words, 1, &length) == 0 && setting_value(h, GRKIT_CORE_TONE) == 2);
    words[0] = 0x2000;
    assert(look_command(GRKIT_CONTROL_LOOK_APPLY, words, 1, &length) == GRKIT_CONTROL_CHANGED);
    assert(look_command(GRKIT_CONTROL_LOOK_APPLY, words, 2, &length) == GRKIT_CONTROL_BAD_LENGTH);
    assert(look_command(99, 0, 0, &length) == GRKIT_CONTROL_UNSUPPORTED);
    /* Each poll copies the count of changes into the mailbox, where
       the service reads it without a command. */
    volatile struct control_mailbox *box = (volatile struct control_mailbox *)SERVICES_MAP(SERVICES_CONTROL_ADDRESS(TEST_SERVICES));
    static const u32 epoch[4] = {0};
    control_init(box, epoch);
    h[GRKIT_HOST_CONTROL_WORD / 4] = 1;
    control_poll(h);
    assert(box->state_changes == h[GRKIT_HOST_STATE_CHANGES / 4]);
    u32 before = box->state_changes;
    GRKIT_STATE_CHANGED(h);
    assert(box->state_changes == before);
    control_poll(h);
    assert(box->state_changes == before + 1 && box->state_changes == h[GRKIT_HOST_STATE_CHANGES / 4]);
    /* A recipe saved, renamed, moved, or deleted on the camera changes no
       setting, and counts too. */
    GRKIT_RECIPES_CHANGED(h);
    control_poll(h);
    assert(box->state_changes == before + 2);
    h[GRKIT_HOST_CONTROL_WORD / 4] = 0;
}
/* A color effect on a camera with a monochrome sensor (EFFECT_COLOR) shows
   in no list: not in Film Look, its options, Order, or the Wi-Fi service. */
static void a_hidden_color_effect_shows_in_no_list(void)
{
    volatile unsigned *list = &manage_memory[(TEST_EFFECTS - TEST_MANAGE) / 4];
    volatile u32 *h = test_header;
    u32 length, words[2];
    reset();
    install_effect_list();
    for (u32 i = 0; i < 3; ++i) settings_memory[2 + (12 + i) * 3] = 0x1000 + i;
    list[2 + 11] = EFFECT_COLOR;
    list[2 + 11 + 1] = EFFECTS_NO_RECORD;
    h[GRKIT_HOST_COUNT / 4] = 2;
    h[GRKIT_HOST_EFFECTS / 4] = TEST_EFFECTS;
    h[GRKIT_HOST_SERVICES / 4] = TEST_SERVICES;
    h[GRKIT_HOST_CAPABILITIES / 4] |= GRKIT_CORE_TONE_BIT;
    assert(tone_page_values(h) == 2 && tone_row_index(h, 1) == 0);
    assert(effects_shown(h) == 2 && effects_at(h, 0) == 0 && effects_at(h, 1) == 2 && !effects_changed(h));
    /* Order moves the shown effects only. */
    effects_move(h, 1, 0);
    assert(effects_at(h, 0) == 2 && effects_at(h, 1) == 0 && effects_choice(h, 1) == 0);
    assert(look_command(GRKIT_CONTROL_LOOKS_READ, 0, 0, &length) == 0);
    assert(length == GRKIT_CONTROL_LOOKS_HEADER + 2 * GRKIT_CONTROL_LOOK_ENTRY && control_words[0] == 2);
    assert(control_words[4] == 0x1000 && control_words[7] == 0x1002);
    words[0] = 0x1001; words[1] = 1;
    assert(look_command(GRKIT_CONTROL_LOOK_TURN, words, 2, &length) == GRKIT_CONTROL_CHANGED);
    words[0] = 0x1000; words[1] = 0x1002;
    assert(look_command(GRKIT_CONTROL_LOOKS_ORDER, words, 2, &length) == 0 && effects_at(h, 0) == 0);
}

/* The Wi-Fi service reads and changes the recipes through the mailbox
   (runtime/control_recipes.h), by their IDs. */
static void put_recipe(volatile u32 *h, u32 slot, u32 id, u32 off)
{
    h[GRKIT_HOST_RECIPES / 4 + slot * GRKIT_RECIPE_WORDS] = RECIPE_USED | RECIPE_LOOK_OFF;
    h[GRKIT_HOST_RECIPES / 4 + slot * GRKIT_RECIPE_WORDS + RECIPE_MODULE_WORD] = off ? RECIPE_OFF : 0;
    h[GRKIT_HOST_RECIPE_IDS / 4 + slot] = id;
}
static u32 recipe_id_of(u32 slot) { return test_header[GRKIT_HOST_RECIPE_IDS / 4 + slot]; }
static void the_service_reads_and_changes_the_recipes(void)
{
    reset();
    install_effect_list();
    volatile u32 *h = test_header;
    u32 length, words[16];
    h[GRKIT_HOST_SERVICES / 4] = TEST_SERVICES;
    services_word(h, SERVICES_MENU + MENU_ROWS_CURRENT)[0] = SHOOTING_CONTROLLER;
    assert(look_command(GRKIT_CONTROL_RECIPES_READ, words, 1, &length) == GRKIT_CONTROL_UNSUPPORTED);
    h[GRKIT_HOST_CAPABILITIES / 4] |= GRKIT_CORE_RECIPE_BIT;
    /* Two recipes on, one off. */
    put_recipe(h, 0, 11, 0); put_recipe(h, 1, 12, 0); put_recipe(h, 2, 13, 1);
    words[0] = 0;
    /* Negative Film: the camera's code of portable type 6. */
    native_ic_value = native_type_codes[6] + 1U;
    assert(look_command(GRKIT_CONTROL_RECIPES_READ, words, 1, &length) == 0);
    assert(length == GRKIT_CONTROL_RECIPES_HEADER + 3 * GRKIT_CONTROL_RECIPE_ENTRY);
    assert(control_words[0] == 3 && control_words[1] == 2 && control_words[5] == 0 && control_words[6] == 3);
    /* The native Image Control type plus 1, for the phone. */
    assert(control_words[7] == 7);
    assert(control_words[8] == 11 && control_words[8 + 11] == 12 && control_words[8 + 22] == 13);
    native_ic_value = 0;
    words[0] = 4;
    assert(look_command(GRKIT_CONTROL_RECIPES_READ, words, 1, &length) == GRKIT_CONTROL_INVALID);
    /* Off goes before the others that are off; on, after the ones on. */
    words[0] = 11; words[1] = 1;
    assert(look_command(GRKIT_CONTROL_RECIPE_TURN, words, 2, &length) == 0);
    assert(recipe_entries(h) == 1 && recipe_id_of(0) == 12 && recipe_id_of(1) == 11 && recipe_id_of(2) == 13);
    words[0] = 13; words[1] = 0;
    assert(look_command(GRKIT_CONTROL_RECIPE_TURN, words, 2, &length) == 0);
    assert(recipe_entries(h) == 2 && recipe_id_of(1) == 13 && recipe_id_of(2) == 11);
    /* The order of the ones on, each once. */
    words[0] = 13; words[1] = 12;
    assert(look_command(GRKIT_CONTROL_RECIPES_ORDER, words, 2, &length) == 0);
    assert(recipe_id_of(0) == 13 && recipe_id_of(1) == 12);
    words[1] = 13;
    assert(look_command(GRKIT_CONTROL_RECIPES_ORDER, words, 2, &length) == GRKIT_CONTROL_INVALID);
    words[1] = 11;
    assert(look_command(GRKIT_CONTROL_RECIPES_ORDER, words, 2, &length) == GRKIT_CONTROL_CHANGED);
    /* A name of printable ASCII; none gives the automatic name. */
    words[0] = 12; memcpy(&words[1], "Odd", 3);
    {
        static struct control_request request;
        /* NUL-padded to whole words; an odd length is not one. */
        request.command = GRKIT_CONTROL_RECIPE_RENAME; request.length = 7;
        memcpy(request.payload, words, 7);
        assert(control_dispatch((void *)h, &request, &length) == GRKIT_CONTROL_BAD_LENGTH);
        request.length = 8; request.payload[7] = 0;
        assert(control_dispatch((void *)h, &request, &length) == 0);
    }
    assert(recipe_name_length(h, 1) == 3 && recipe_name_char(h, 1, 0) == 'O');
    /* A page of GRKit is open: nothing changes. */
    services_word(h, SERVICES_MENU + MENU_ROWS_CURRENT)[0] = SETTINGS_SUBMENU;
    words[0] = 12;
    assert(look_command(GRKIT_CONTROL_RECIPE_DELETE, words, 1, &length) == GRKIT_CONTROL_BUSY && recipe_count(h) == 3);
    services_word(h, SERVICES_MENU + MENU_ROWS_CURRENT)[0] = 0x4000000;
    /* Nor while GRKit borrows the keyboard, whose return acts on a slot. */
    ui_word(h, UI_KEYBOARD)[0] = UI_KEYBOARD_SHOWN;
    assert(look_command(GRKIT_CONTROL_RECIPE_DELETE, words, 1, &length) == GRKIT_CONTROL_BUSY && recipe_count(h) == 3);
    ui_word(h, UI_KEYBOARD)[0] = 0;
    assert(look_command(GRKIT_CONTROL_RECIPE_DELETE, words, 1, &length) == 0 && recipe_count(h) == 2);
    assert(look_command(GRKIT_CONTROL_RECIPE_DELETE, words, 1, &length) == GRKIT_CONTROL_CHANGED);
    /* An apply leaves an undo step, also when only the last recipe changes,
       and the undo removes it. */
    recipe_last_set(h, 12);
    words[0] = 13;
    assert(look_command(GRKIT_CONTROL_RECIPE_APPLY, words, 1, &length) == 0 && length == 4 && recipe_undo_count(h) == 1);
    /* The current recipe can be one that is off. */
    words[0] = 13; words[1] = 1;
    assert(look_command(GRKIT_CONTROL_RECIPE_TURN, words, 2, &length) == 0 && !recipe_entries(h));
    words[0] = 0;
    assert(look_command(GRKIT_CONTROL_RECIPES_READ, words, 1, &length) == 0 && control_words[2] == 0);
    words[0] = 13; words[1] = 0;
    assert(look_command(GRKIT_CONTROL_RECIPE_TURN, words, 2, &length) == 0);
    assert(look_command(GRKIT_CONTROL_RECIPE_UNDO, 0, 0, &length) == 0 && control_words[0] == 0);
    assert(look_command(GRKIT_CONTROL_RECIPE_UNDO, 0, 0, &length) == GRKIT_CONTROL_INVALID);
    /* Of recipes with equal looks, the applied one is current. */
    words[0] = 11;
    assert(look_command(GRKIT_CONTROL_RECIPE_APPLY, words, 1, &length) == 0);
    words[0] = 0;
    assert(look_command(GRKIT_CONTROL_RECIPES_READ, words, 1, &length) == 0 && control_words[2] == 1);
    assert(look_command(GRKIT_CONTROL_RECIPE_UNDO, 0, 0, &length) == 0);
    /* An added recipe is on after the ones on, with a new ID. */
    for (u32 i = 0; i < GRKIT_RECIPE_WORDS + GRKIT_RECIPE_NAME_WORDS; ++i) words[i] = 0;
    words[0] = RECIPE_USED | RECIPE_LOOK_OFF;
    assert(look_command(GRKIT_CONTROL_RECIPE_ADD, words, GRKIT_RECIPE_WORDS + GRKIT_RECIPE_NAME_WORDS, &length) == 0);
    assert(recipe_entries(h) == 2 && recipe_count(h) == 3 && recipe_id_of(1) == control_words[0] && control_words[0]);
    words[0] = 0;
    assert(look_command(GRKIT_CONTROL_RECIPE_ADD, words, GRKIT_RECIPE_WORDS + GRKIT_RECIPE_NAME_WORDS, &length) == GRKIT_CONTROL_INVALID);
}

/* The MENU pages: the settings page of a module in the GRKit tab,
   its options page, the GRKit tab rows, and About GRKit. The listed
   modules are Film Look, Framing, and Guides, with their pages in slots
   0 to 2; their CORE.OFF, CORE.POS, and CORE.ROWS are handles 3 to 11.
   Guides has the settings rows of modules/guides. */
static void install_menu_pages(void)
{
    const u32 guides = TEST_PAGE + 2 * TEST_PAGE_SIZE, kind = 0x21c;
    volatile u32 *h = test_header, *menu;
    u32 entry;
    reset();
    install_effect_list();
    h[GRKIT_HOST_SERVICES / 4] = TEST_SERVICES;
    menu = services_word(h, SERVICES_MENU);
    /* The rows are in place. */
    menu[MENU_ROWS_DONE / 4] = 1;
    stock_kinds[(SETTINGS_SUBMENU_KIND * SUBMENU_KIND_SIZE + SUBMENU_KIND_ROW_KINDS) / 4] = kind;
    settings_memory[0] = 18;
    for (u32 i = 0; i < 3; ++i) {
        settings_memory[2 + (3 + 3 * i) * 3 + 1] = 0;
        settings_memory[2 + (3 + 3 * i) * 3 + 2] = 2;
        settings_memory[2 + (4 + 3 * i) * 3 + 1] = 0;
        settings_memory[2 + (4 + 3 * i) * 3 + 2] = MANAGE_POS_VALUES;
        settings_memory[2 + (5 + 3 * i) * 3 + 1] = 0;
        settings_memory[2 + (5 + 3 * i) * 3 + 2] = 1U << MANAGE_OPTION_VALUES;
        settings_memory[2 + (12 + i) * 3 + 1] = i == 2;
        settings_memory[2 + (12 + i) * 3 + 2] = EFFECT_CHOICE_VALUES;
    }
    const u32 limits[3] = {3, 2, 2};
    for (u32 i = 0; i < 3; ++i) {
        settings_memory[2 + (15 + i) * 3 + 1] = 0;
        settings_memory[2 + (15 + i) * 3 + 2] = limits[i];
    }
    manage_memory[0] = 3;
    manage_memory[1] = 3;
    manage_memory[2] = 0;
    for (u32 i = 0; i < 3; ++i) {
        entry = MANAGE_ENTRY(i);
        memset(&manage_memory[entry], 0, MANAGE_STRIDE);
        manage_memory[entry] = MANAGE_LOADED;
        manage_memory[entry + 1] = TEST_PAGE + i * TEST_PAGE_SIZE + PAGE_TITLES;
        manage_memory[entry + 2] = MANAGE_NO_TILE;
        manage_memory[entry + MANAGE_LANGUAGES / 4] = GRKIT_TEXT_LANGUAGES;
    }
    h[GRKIT_HOST_MANAGE / 4] = TEST_MANAGE;
    h[GRKIT_HOST_EFFECTS / 4] = TEST_EFFECTS;
    install_guide_rows(2);
    *page_at(guides + PAGE_FLAGS) |= CHOICE_OPTIONS;
}

/* The Wi-Fi service reads and changes the module settings through the
   mailbox (runtime/control_modules.h), with the stores of the MENU rows. */
static void module_set(u32 *words, u32 module, u32 fields, u32 off, u32 hidden, u32 settings, u32 ordered)
{
    words[0] = module; words[1] = fields; words[2] = off; words[3] = hidden;
    words[4] = settings; words[5] = ordered;
}
static void the_service_reads_and_sets_module_settings(void)
{
    install_menu_pages();
    volatile u32 *h = test_header;
    const u32 style_key = 0x1234, guides = 2, off = 2 + (3 + 3 * guides) * 3 + 1,
              rows = 2 + (3 + 3 * guides + 2) * 3 + 1, order = 2 + (18 + MANAGE_ORDER_WORDS * guides) * 3 + 1;
    u32 length, words[32], before;
    settings_memory[0] = 24;
    for (u32 k = 18; k < 24; ++k) {
        settings_memory[2 + k * 3 + 1] = 0;
        settings_memory[2 + k * 3 + 2] = MANAGE_ORDER_LIMIT;
    }
    manage_memory[MANAGE_ORDERS / 4] = 18 + 1;
    settings_memory[2] = style_key;
    GUIDE_STYLE = 3;
    /* No Look or Recipe capability, and MENU never opened: the mask is 0. */
    h[GRKIT_HOST_CAPABILITIES / 4] = 0;
    h[GRKIT_HOST_ADJ_MODULES / 4] = 0;
    h[GRKIT_HOST_MODULE_CHOICE / 4] = 1;
    words[0] = 0;
    assert(look_command(GRKIT_CONTROL_MODULES_READ, words, 1, &length) == 0);
    assert(h[GRKIT_HOST_MODULE_CHOICE / 4] == 1 && h[GRKIT_HOST_ADJ_MODULES / 4]);
    assert(control_words[0] == 3 && control_words[3] == 0 && control_words[4] == 3);
    u32 at = GRKIT_CONTROL_MODULES_HEADER / 4, found = 0;
    for (u32 k = 0; k < 3; ++k) {
        u32 n = control_words[at + 4] & 0xff, m = control_words[at + 4] >> 8;
        if ((control_words[at] & 0xff) == guides) {
            found = 1;
            assert(control_words[at] & GRKIT_CONTROL_MODULE_ENABLED && control_words[at] & GRKIT_CONTROL_MODULE_ORDERABLE);
            assert(control_words[at + 5] == style_key && control_words[at + 6] == 3 && m == 6);
        }
        at += GRKIT_CONTROL_MODULE_ENTRY / 4 + 2 * n + (m + 3) / 4;
    }
    assert(found && 4 * at == length);
    assert(control_words[5] == h[GRKIT_HOST_CAPABILITIES / 4]);
    /* A color-only module on a monochrome camera is not listed. */
    u32 color_only = (guides + 1) % 3;
    volatile u32 *color_status = MANAGE_MAP(manage_entry(h, color_only) + MANAGE_STATUS);
    u32 color_before = *color_status;
    *color_status = MANAGE_COLOR_ONLY;
    words[0] = 0;
    assert(look_command(GRKIT_CONTROL_MODULES_READ, words, 1, &length) == 0);
    assert(control_words[0] == 2 && control_words[4] == 2);
    *color_status = color_before;
    /* The first record names the module, its options, and the page key. */
    words[0] = guides; words[1] = 0; words[2] = 0;
    assert(look_command(GRKIT_CONTROL_MODULE_TEXTS, words, 3, &length) == 0);
    assert(control_words[0] == GRKIT_CONTROL_MODULE_TEXTS_END && control_words[1] > 6);
    assert((control_words[2] & 0xff) == GRKIT_CONTROL_MODULE_RECORD_MODULE);
    assert(control_words[3] & GRKIT_CONTROL_MODULE_HAS_OPTIONS && control_words[3] & GRKIT_CONTROL_MODULE_ORDERED);
    assert(control_words[4] == style_key);
    words[1] = GRKIT_TEXT_LANGUAGES;
    assert(look_command(GRKIT_CONTROL_MODULE_TEXTS, words, 3, &length) == GRKIT_CONTROL_INVALID);
    /* A bad field changes nothing, also with a good field before it. */
    before = h[GRKIT_HOST_STATE_CHANGES / 4];
    module_set(words, guides, GRKIT_CONTROL_MODULE_SET_ENABLED | GRKIT_CONTROL_MODULE_SET_HIDDEN, 1, 1U << 0, 0, 0);
    assert(look_command(GRKIT_CONTROL_MODULE_SET, words, 6, &length) == GRKIT_CONTROL_INVALID);
    module_set(words, guides, GRKIT_CONTROL_MODULE_SET_ENABLED, 1, 0, 1, 0);
    words[6] = style_key; words[7] = 6;
    assert(look_command(GRKIT_CONTROL_MODULE_SET, words, 8, &length) == GRKIT_CONTROL_INVALID);
    /* Each value but the first row cannot go off together. */
    module_set(words, guides, GRKIT_CONTROL_MODULE_SET_HIDDEN, 0, 0x3e, 0, 0);
    assert(look_command(GRKIT_CONTROL_MODULE_SET, words, 6, &length) == GRKIT_CONTROL_INVALID);
    /* The first row stays first. */
    module_set(words, guides, GRKIT_CONTROL_MODULE_SET_ORDER, 0, 0, 0, 6);
    for (u32 k = 0; k < 6; ++k) words[6 + k] = 5 - k;
    assert(look_command(GRKIT_CONTROL_MODULE_SET, words, 12, &length) == GRKIT_CONTROL_INVALID);
    assert(h[GRKIT_HOST_STATE_CHANGES / 4] == before && !settings_memory[off] && GUIDE_STYLE == 3);
    /* While a GRKit page shows, a valid change waits. */
    h[GRKIT_HOST_MENU_CONTROLLER / 4] = 1;
    module_set(words, guides, GRKIT_CONTROL_MODULE_SET_ENABLED, 1, 0, 0, 0);
    assert(look_command(GRKIT_CONTROL_MODULE_SET, words, 6, &length) == GRKIT_CONTROL_BUSY && !settings_memory[off]);
    h[GRKIT_HOST_MENU_CONTROLLER / 4] = 0;
    /* Off, a new order, and the value that goes off in ADJ, in one step:
       the setting of the hidden value goes to Off, as in MENU. */
    module_set(words, guides, GRKIT_CONTROL_MODULE_SET_ENABLED | GRKIT_CONTROL_MODULE_SET_HIDDEN |
               GRKIT_CONTROL_MODULE_SET_ORDER, 1, 1U << 3, 0, 6);
    const u32 sequence[6] = {0, 2, 1, 3, 4, 5};
    memcpy(words + 6, sequence, sizeof sequence);
    assert(look_command(GRKIT_CONTROL_MODULE_SET, words, 12, &length) == 0);
    assert(settings_memory[off] == 1 && settings_memory[rows] == 1U << 3 && !GUIDE_STYLE);
    assert(settings_memory[order] == 0x54312U);
    /* ADJ Order: the root modules in a new order, each once. */
    words[0] = 2; words[1] = 1; words[2] = 0;
    assert(look_command(GRKIT_CONTROL_MODULES_ORDER, words, 3, &length) == 0);
    assert(manage_position(h, 2) == 1 && manage_position(h, 1) == 2 && manage_position(h, 0) == 3);
    words[1] = 2;
    assert(look_command(GRKIT_CONTROL_MODULES_ORDER, words, 3, &length) == GRKIT_CONTROL_INVALID);
    assert(look_command(GRKIT_CONTROL_MODULES_ORDER, words, 2, &length) == GRKIT_CONTROL_CHANGED);
    /* A module without a tile has no icon. */
    words[0] = guides; words[1] = 0;
    assert(look_command(GRKIT_CONTROL_MODULE_TILE, words, 2, &length) == GRKIT_CONTROL_INVALID);
}

/* The service places the modules of ADJ Order in one step, as the ADJ
   Order page does: the toolbar, the root, and the hidden modules. */
static void the_service_places_the_modules(void)
{
    install_menu_pages();
    volatile u32 *h = test_header;
    const u32 pin = GRKIT_CONTROL_MODULE_TOOLBAR << GRKIT_CONTROL_MODULE_PLACE_SHIFT,
              root = GRKIT_CONTROL_MODULE_ROOT << GRKIT_CONTROL_MODULE_PLACE_SHIFT,
              hidden = GRKIT_CONTROL_MODULE_HIDDEN << GRKIT_CONTROL_MODULE_PLACE_SHIFT;
    u32 length, words[4];
    ManagePlaces p;
    h[GRKIT_HOST_CAPABILITIES / 4] = 0;
    h[GRKIT_HOST_ADJ_MODULES / 4] = 0;
    words[0] = 0;
    assert(look_command(GRKIT_CONTROL_MODULES_READ, words, 1, &length) == 0);
    assert(manage_adj_count(h) == 3);
    assert(control_words[GRKIT_CONTROL_MODULES_HEADER / 4] & GRKIT_CONTROL_MODULE_PLACEABLE);
    /* A module twice, the groups out of order, or a module that ADJ does
       not show changes nothing. */
    words[0] = 2 | pin; words[1] = 2 | root; words[2] = 1 | hidden;
    assert(look_command(GRKIT_CONTROL_MODULES_LAYOUT, words, 3, &length) == GRKIT_CONTROL_INVALID);
    words[0] = 0 | root; words[1] = 2 | pin; words[2] = 1 | hidden;
    assert(look_command(GRKIT_CONTROL_MODULES_LAYOUT, words, 3, &length) == GRKIT_CONTROL_INVALID);
    words[0] = 7 | pin; words[1] = 0 | root; words[2] = 1 | hidden;
    assert(look_command(GRKIT_CONTROL_MODULES_LAYOUT, words, 3, &length) == GRKIT_CONTROL_CHANGED);
    assert(look_command(GRKIT_CONTROL_MODULES_LAYOUT, words, 2, &length) == GRKIT_CONTROL_CHANGED);
    words[0] = 2 | pin;
    h[GRKIT_HOST_MENU_CONTROLLER / 4] = 1;
    assert(look_command(GRKIT_CONTROL_MODULES_LAYOUT, words, 3, &length) == GRKIT_CONTROL_BUSY);
    h[GRKIT_HOST_MENU_CONTROLLER / 4] = 0;
    assert(!manage_position(h, 0) && !manage_position(h, 1) && !manage_position(h, 2));
    /* Guides goes to the toolbar, Film Look stays in the root, and Framing
       leaves ADJ: CORE.POS of each, which ADJ reads at once. */
    u32 before_changes = h[GRKIT_HOST_STATE_CHANGES / 4];
    assert(look_command(GRKIT_CONTROL_MODULES_LAYOUT, words, 3, &length) == 0 && !length);
    assert(manage_position(h, 2) == MANAGE_POS_PIN && manage_position(h, 0) == 1 &&
           manage_position(h, 1) == MANAGE_POS_HIDDEN && h[GRKIT_HOST_STATE_CHANGES / 4] != before_changes);
    manage_places(h, &p);
    assert(p.pins[0] == 2 && p.roots == 1 && p.root[0] == 0 && p.hiddens == 1 && p.hidden[0] == 1);
}

/* The service reads and sets the rows of GRKit Settings and Follow Film
   with their MENU stores. This camera has Enable at Start (setting 18),
   Distance Unit (19), Show Text (20), Follow Film (21), and Snap Distances
   (22), and no other row. */
static void the_service_reads_and_sets_grkit_settings(void)
{
    install_menu_pages();
    volatile u32 *h = test_header;
    u32 length, words[2];
    const u32 handles[14] = {MANAGE_START,          MANAGE_RAW,           MANAGE_UNIT,      MANAGE_BATTERY,
                             MANAGE_BATTERY_PERCENT, MANAGE_PLAYBACK_INFO, MANAGE_GOODBYE,   MANAGE_GOODBYE_TEXT,
                             MANAGE_FOLLOW,          MANAGE_EXPOSURE_PREVIEW, MANAGE_LOW_AF, MANAGE_AFC_FAST,
                             MANAGE_AF_SNAP,         MANAGE_SNAP_SET};
    for (u32 i = 0; i < 14; ++i) manage_memory[handles[i] / 4] = 0;
    settings_memory[0] = 23;
    settings_memory[2 + 18 * 3 + 1] = MANAGE_START_KEEP;
    settings_memory[2 + 18 * 3 + 2] = MANAGE_START_VALUES;
    settings_memory[2 + 19 * 3 + 1] = MANAGE_UNIT_METERS;
    settings_memory[2 + 19 * 3 + 2] = MANAGE_UNIT_VALUES;
    settings_memory[2 + 20 * 3 + 1] = MANAGE_GOODBYE_TEXT_ON;
    settings_memory[2 + 20 * 3 + 2] = MANAGE_GOODBYE_TEXT_VALUES;
    settings_memory[2 + 21 * 3 + 2] = MANAGE_FOLLOW_VALUES;
    settings_memory[2 + 22 * 3 + 1] = 0;
    settings_memory[2 + 22 * 3 + 2] = MANAGE_FOCUS_VALUES;
    manage_memory[MANAGE_START / 4] = 18 + 1;
    manage_memory[MANAGE_UNIT / 4] = 19 + 1;
    manage_memory[MANAGE_GOODBYE_TEXT / 4] = 20 + 1;
    manage_memory[MANAGE_FOLLOW / 4] = 21 + 1;
    manage_memory[MANAGE_SNAP_SET / 4] = 22 + 1;
    assert(look_command(GRKIT_CONTROL_SETTINGS_READ, 0, 0, &length) == 0 && length == 4 * GRKIT_CONTROL_SETTINGS);
    const u32 none = GRKIT_CONTROL_SETTING_NONE;
    const u32 read[14] = {MANAGE_START_KEEP, none, MANAGE_UNIT_METERS, none, none, none, none, 1, 0,
                          none, none, none, none, 0};
    for (u32 i = 0; i < 14; ++i) assert(control_words[i] == read[i]);
    words[0] = 0;
    assert(look_command(GRKIT_CONTROL_SETTINGS_READ, words, 1, &length) == GRKIT_CONTROL_BAD_LENGTH);
    /* A setting that the camera does not have, a value or an index out of
       range, or a page of GRKit on the screen changes nothing. */
    words[0] = GRKIT_CONTROL_SETTING_RAW; words[1] = 1;
    assert(look_command(GRKIT_CONTROL_SETTINGS_SET, words, 2, &length) == GRKIT_CONTROL_INVALID);
    words[0] = GRKIT_CONTROL_SETTING_UNIT; words[1] = MANAGE_UNIT_VALUES;
    assert(look_command(GRKIT_CONTROL_SETTINGS_SET, words, 2, &length) == GRKIT_CONTROL_INVALID);
    words[0] = GRKIT_CONTROL_SETTINGS; words[1] = 0;
    assert(look_command(GRKIT_CONTROL_SETTINGS_SET, words, 2, &length) == GRKIT_CONTROL_INVALID);
    assert(look_command(GRKIT_CONTROL_SETTINGS_SET, words, 1, &length) == GRKIT_CONTROL_BAD_LENGTH);
    words[0] = GRKIT_CONTROL_SETTING_UNIT; words[1] = MANAGE_UNIT_FEET;
    h[GRKIT_HOST_MENU_CONTROLLER / 4] = 1;
    assert(look_command(GRKIT_CONTROL_SETTINGS_SET, words, 2, &length) == GRKIT_CONTROL_BUSY);
    h[GRKIT_HOST_MENU_CONTROLLER / 4] = 0;
    assert(settings_memory[2 + 19 * 3 + 1] == MANAGE_UNIT_METERS);
    /* The store of the MENU row: the value, its copy, and a change count. */
    u32 before_changes = h[GRKIT_HOST_STATE_CHANGES / 4];
    assert(look_command(GRKIT_CONTROL_SETTINGS_SET, words, 2, &length) == 0 && !length);
    assert(unit_feet(h) && h[GRKIT_HOST_MANAGE_COPY / 4 + GRKIT_MANAGE_COPY_UNIT] == MANAGE_UNIT_FEET + 1 &&
           h[GRKIT_HOST_STATE_CHANGES / 4] != before_changes);
    words[0] = GRKIT_CONTROL_SETTING_START; words[1] = MANAGE_START_OFF;
    assert(look_command(GRKIT_CONTROL_SETTINGS_SET, words, 2, &length) == 0);
    words[0] = GRKIT_CONTROL_SETTING_GOODBYE_TEXT; words[1] = MANAGE_GOODBYE_TEXT_OFF;
    assert(look_command(GRKIT_CONTROL_SETTINGS_SET, words, 2, &length) == 0);
    assert(look_command(GRKIT_CONTROL_SETTINGS_READ, 0, 0, &length) == 0);
    assert(control_words[0] == MANAGE_START_OFF && control_words[2] == MANAGE_UNIT_FEET && control_words[7] == 0);
    /* Follow Film keeps its copy as its MENU row does, and is not there while
       no module uses CORE.TONE. */
    words[0] = GRKIT_CONTROL_SETTING_FOLLOW_FILM; words[1] = 1;
    assert(look_command(GRKIT_CONTROL_SETTINGS_SET, words, 2, &length) == 0);
    assert(follow_on(h) && h[GRKIT_HOST_MANAGE_COPY / 4 + GRKIT_MANAGE_COPY_FOLLOW_FILM] == 2);
    h[GRKIT_HOST_CAPABILITIES / 4] &= ~GRKIT_CORE_TONE_BIT;
    assert(look_command(GRKIT_CONTROL_SETTINGS_READ, 0, 0, &length) == 0);
    assert(control_words[8] == GRKIT_CONTROL_SETTING_NONE);
    assert(look_command(GRKIT_CONTROL_SETTINGS_SET, words, 2, &length) == GRKIT_CONTROL_INVALID);
    h[GRKIT_HOST_CAPABILITIES / 4] |= GRKIT_CORE_TONE_BIT;
    /* Snap Distances Close keeps its copy as its MENU row does. A focus
       setting that the camera does not have changes nothing. */
    words[0] = GRKIT_CONTROL_SETTING_SNAP_DISTANCES; words[1] = 1;
    assert(look_command(GRKIT_CONTROL_SETTINGS_SET, words, 2, &length) == 0);
    assert(snap_set_on(h) && h[GRKIT_HOST_MANAGE_COPY / 4 + GRKIT_MANAGE_COPY_SNAP_SET] == 2);
    words[0] = GRKIT_CONTROL_SETTING_LOW_LIGHT_AF;
    assert(look_command(GRKIT_CONTROL_SETTINGS_SET, words, 2, &length) == GRKIT_CONTROL_INVALID);
    snap_set_set(h, 0);
    manage_memory[MANAGE_SNAP_SET / 4] = 0;
}

static void settings_entry_enable_preserves_each_value(void)
{
    install_menu_pages();
    volatile u32 *h = test_header, *menu = services_word(h, SERVICES_MENU);
    const u32 address = TEST_PAGE + GUIDES_MODULE * TEST_PAGE_SIZE;
    *page_at(address + PAGE_KIND) = PAGE_SETTINGS;
    *page_at(address + PAGE_FLAGS) = 0;
    *page_at(address + PAGE_SETTING_ROWS) = 2;
    menu[MENU_ROWS_LISTED / 4] = 2;
    menu[MENU_ROWS_PAGE / 4] = GUIDES_MODULE;
    assert(listed_rows(h) == 3);
    assert(same(listed_label(h, 0), "Enable"));
    assert(same(listed_label(h, 1), "Style") && same(listed_label(h, 2), "Color"));
    listed_set(h, 1, 2);
    listed_set(h, 2, 1);
    assert(listed_get(h, 1) == 2 && listed_get(h, 2) == 1);
    listed_set(h, 0, 1);
    assert(listed_get(h, 1) == 2 && listed_get(h, 2) == 1);
    listed_set(h, 0, 0);
    assert(listed_get(h, 1) == 2 && listed_get(h, 2) == 1);
}

/* A settings page (GRKIT_PAGE_SETTINGS) with an entry in the toolbar has no
   labels: ADJ shows the values of its first setting, with their texts and
   the icons of a child. The root keeps its tile. */
static void a_toolbar_entry_shows_a_settings_page_as_a_child(void)
{
    install_menu_pages();
    volatile u32 *h = test_header;
    const u32 address = TEST_PAGE + GUIDES_MODULE * TEST_PAGE_SIZE;
    const u32 level = h[GRKIT_HOST_MENU_LEVEL / 4];
    *page_at(address + PAGE_KIND) = PAGE_SETTINGS;
    *page_at(address + PAGE_FLAGS) = 0;
    *page_at(address + PAGE_LABELS) = 0;
    *page_at(address + PAGE_SUMMARIES) = 0;
    GUIDE_STYLE = 2;
    menu_open(h, GUIDES_MODULE);
    const MenuPage *page = current_module(h);
    const u32 row = h[GRKIT_HOST_MENU_CURSOR / 4];
    assert(count(h) > 1 && page->checked(h, row));
    assert(same(page->label(h, row), "Center"));
    assert(page->icon(h, row) == choice_tile(h, 0) && page->icon(h, 0) == GRKIT_ICON_OFF);
    page->apply(h, 0);
    assert(GUIDE_STYLE == 0);
    h[GRKIT_HOST_MENU_LEVEL / 4] = level;
}

/* A settings-only page has no choice labels. MENU still fills its actual
   section row: a title with the value of its first row, or Off while
   disabled. */
static void a_settings_section_row_shows_its_first_value(void)
{
    install_menu_pages();
    volatile u32 *h = test_header, *menu = services_word(h, SERVICES_MENU), *row = menu_row(h, 0);
    const u32 address = TEST_PAGE + GUIDES_MODULE * TEST_PAGE_SIZE;
    *page_at(address + PAGE_KIND) = PAGE_SETTINGS;
    *page_at(address + PAGE_FLAGS) = 0;
    *page_at(address + PAGE_LABELS) = 0;
    *page_at(address + PAGE_SUMMARIES) = 0;
    *page_at(address + PAGE_SETTING_ROWS) = 2;
    menu[MENU_ROWS_COUNT / 4] = 1;
    row[MENU_ROW_KIND / 4] = MENU_ROW_LISTED;
    row[MENU_ROW_MODULE / 4] = 2;
    object_memory[(0x800 + MENU_ROW_LABEL_VIEW) / 4] = 0x5a000030;
    object_memory[(0x800 + MENU_ROW_VALUE_VIEW) / 4] = 0x5a000031;
    GUIDE_STYLE = 2;
    for (u32 disabled = 0; disabled < 2; ++disabled) {
        settings_memory[2 + 9 * 3 + 1] = disabled;
        menu_row_fill(0, TEST_OBJECTS + 0x800);
        assert(row[MENU_ROW_LABEL_TEXT_AT / 4] == ((6 + 1) | 0x100));
        assert(row[MENU_ROW_LABEL_TEXT_AT / 4 + 1] == (u32)menu_page(h, GUIDES_MODULE)->title(h));
        assert(row[MENU_ROW_VALUE_TEXT_AT / 4] == ((disabled ? 4U : 7U) | 0x100));
        assert(row[MENU_ROW_VALUE_TEXT_AT / 4 + 1] == (u32)(disabled ? on_off_text(h, 1) : child_summary(h)));
        assert(same(child_summary(h), "Center"));
        assert(GUIDE_STYLE == 2);
    }
}

/* Three registered pages form one ADJ group and one module in MENU.
   Child settings remain editable when their first (Enable) value is zero. */
static void install_group_pages(void)
{
    install_menu_pages();
    volatile u32 *h = test_header;
    const u32 main = TEST_PAGE + GUIDES_MODULE * TEST_PAGE_SIZE, titles = main + 0x380;
    for (u32 l = 0; l < GRKIT_TEXT_LANGUAGES; ++l)
        *page_at(titles + l * 4) = *page_at(*page_at(main + PAGE_TITLE) + l * 4);
    *page_at(main) = 44;
    *page_at(main + PAGE_KIND) = PAGE_GROUP;
    *page_at(main + PAGE_FLAGS) = 0;
    *page_at(main + PAGE_TITLE) = titles;
    *page_at(main + PAGE_LABELS) = *page_at(main + PAGE_SUMMARIES) = 0;
    *page_at(main + PAGE_ROWS) = 2;
    *page_at(main + PAGE_SETTING_ROWS) = 0;
    *page_at(main + PAGE_CHILDREN) = main + 0x3c0;
    manage_memory[MANAGE_ENTRY(2) + 1] = titles;
    h[GRKIT_HOST_MODULE_PAGES / 4 + GUIDES_MODULE * GRKIT_MODULE_PAGE_WORDS + 1] = 0xffffffffU;
    static const char *const enabled[] = {"Off", "On"}, *const strength[] = {"Weak", "Medium", "Strong"};
    for (u32 child = 0; child < 2; ++child) {
        u32 slot = 5 + child, handle = child ? 16 : 0, power = child ? 17 : 15;
        u32 address = TEST_PAGE + slot * TEST_PAGE_SIZE, rows = address + 0x200, texts = rows + 32;
        install_page(slot, child ? "Second" : "First", enabled, 2, handle, 7);
        *page_at(main + 0x3c0 + child * 4) = address;
        *page_at(address + PAGE_KIND) = PAGE_SETTINGS;
        *page_at(address + PAGE_FLAGS) = PAGE_MENU_ONLY;
        *page_at(address + PAGE_LABELS) = *page_at(address + PAGE_SUMMARIES) = 0;
        *page_at(address + PAGE_SETTING_ROWS) = 2;
        *page_at(address + PAGE_SETTING_LIST) = rows;
        settings_memory[2 + handle * 3 + 1] = 0;
        settings_memory[2 + handle * 3 + 2] = 2;
        settings_memory[2 + power * 3 + 1] = 1;
        settings_memory[2 + power * 3 + 2] = 3;
        for (u32 row = 0; row < 2; ++row) {
            *page_at(rows + row * ROW_SIZE) = ROW_SIZE;
            *page_at(rows + row * ROW_SIZE + ROW_SETTING) = row ? power : handle;
            *page_at(rows + row * ROW_SIZE + ROW_LABEL) = texts;
            for (u32 l = 0; l < GRKIT_TEXT_LANGUAGES; ++l)
                *page_at(texts + l * 4) = page_text(row ? "Strength" : "Enable");
            texts += TEXT_LIST;
            *page_at(rows + row * ROW_SIZE + ROW_VALUES) = texts;
            for (u32 v = 0; v < (row ? 3U : 2U); ++v)
                for (u32 l = 0; l < GRKIT_TEXT_LANGUAGES; ++l)
                    *page_at(texts + (v * GRKIT_TEXT_LANGUAGES + l) * 4) = page_text(row ? strength[v] : enabled[v]);
            texts += (row ? 3U : 2U) * TEXT_LIST;
        }
    }
}

/* A child row shows its icon for the value of its setting, and the list
   that OK opens shows each value with the icon of that value. The root
   keeps tile 0. */
static void group_icons_follow_child_values(void)
{
    install_group_pages();
    volatile u32 *h=test_header;
    u32 child=TEST_PAGE+5*TEST_PAGE_SIZE,icon=child+0x40;
    PAGE_WORD(child,0)=48; PAGE_WORD(child,44)=icon;
    PAGE_WORD(icon,0)=16; PAGE_WORD(icon,4)=1; PAGE_WORD(icon,8)=0; PAGE_WORD(icon,12)=1;
    h[GRKIT_HOST_MODULE_CHOICE/4]=GUIDES_MODULE;
    h[GRKIT_HOST_MENU_LEVEL/4]=MENU_MODULE;
    for(u32 value=0;value<2;++value) {
        settings_memory[SETTINGS_ENTRY(0)+1]=value;
        assert(group_icon(h,0)==GRKIT_ICON_MODULE_TILE(7+1+value));
        assert(group_checked(h,0)==value);
    }
    /* The value list of the child: each row the icon of its own value. */
    settings_memory[SETTINGS_ENTRY(0)+1]=0;
    assert(menu_page(h,5)==&child_module);
    assert(child_icon(h,0)==GRKIT_ICON_MODULE_TILE(8) && child_icon(h,1)==GRKIT_ICON_MODULE_TILE(9));
    /* Without an icon, Off shows the core Off icon and a value tile 0. */
    assert(menu_page(h,6)==&child_module);
    assert(child_icon(h,0)==GRKIT_ICON_OFF && child_icon(h,1)==GRKIT_ICON_MODULE_TILE(7));
    h[GRKIT_HOST_MODULE_CHOICE/4]=GUIDES_MODULE;
    h[GRKIT_HOST_MENU_LEVEL/4]=MENU_ROOT;
    assert(group_icon(h,0)==GRKIT_ICON_MODULE_TILE(7));
}

/* ABI 2.9: a page with an order lists the values of its setting in that
   order in ADJ and in MENU, and each value keeps its number. The first
   child gets three values, 0 to 2, listed 0, 2, 1. */
static void page_order_lists_values_in_its_order(void)
{
    install_group_pages();
    volatile u32 *h=test_header;
    u32 child=TEST_PAGE+5*TEST_PAGE_SIZE, rows=child+0x200, order=child+0x3f0;
    PAGE_WORD(rows,ROW_VALUES)=PAGE_WORD(rows+ROW_SIZE,ROW_VALUES);
    settings_memory[SETTINGS_ENTRY(0)+2]=3;
    settings_memory[SETTINGS_ENTRY(0)+1]=2;
    PAGE_WORD(child,0)=PAGE_ORDER; PAGE_WORD(child,PAGE_ORDER_AT)=order+1; PAGE_WORD(order,0)=0x01020000U;
    h[GRKIT_HOST_MENU_LEVEL/4]=MENU_MODULE;
    assert(menu_page(h,5)==&child_module && child_module.rows(h)==3);
    assert(same(child_module.label(h,0),"Weak") && same(child_module.label(h,1),"Strong") &&
           same(child_module.label(h,2),"Medium"));
    assert(child_module.committed(h)==1 && child_module.checked(h,1));
    child_module.apply(h,2);
    assert(settings_memory[SETTINGS_ENTRY(0)+1]==1 && child_module.committed(h)==2);
    /* The first row of the native settings page of MENU. */
    assert(choice_settings[0].values(h)==3 && same(choice_settings[0].value_text(h,1),"Strong") &&
           choice_settings[0].get(h)==2);
    choice_settings[0].set(h,1);
    assert(settings_memory[SETTINGS_ENTRY(0)+1]==2);
}

#ifdef DEVELOP_TOP_ROWS
/* The GRKit list of a RAW development (runtime/menu.c: develop_list_step).
   Its modules are Date Imprint, a page with the settings rows STYLE (1)
   and LOOK (2), and the group of install_group_pages: First, whose second
   row (15) is the switch of the icon of an indicator, so that First has one
   setting that changes the picture, and Second, whose second row (17) is
   the icon setting of an indicator. A development runs with a copy of the
   settings. */
#define DEVELOP_TEST_TOP 0x1234U
static void develop_list_install(void)
{
    volatile u32 *h = test_header;
    const u32 indicator = TEST_PAGE + 9 * TEST_PAGE_SIZE;
    install_group_pages();
    manage_memory[MANAGE_ENTRY(0) + 1] = TEST_PAGE + DATE_MODULE * TEST_PAGE_SIZE + PAGE_TITLES;
    for (u32 i = 0; i < 2; ++i) {
        const u32 descriptor = indicator + i * 128, conditions = descriptor + 32, icon = descriptor + 64;
        PAGE_WORD(descriptor, 0) = GRM_INDICATOR; PAGE_WORD(descriptor, GRM_INDICATOR_PLACEMENT_AT) = 2;
        PAGE_WORD(descriptor, GRM_INDICATOR_CONDITION_COUNT_AT) = 2;
        PAGE_WORD(descriptor, GRM_INDICATOR_CONDITIONS_AT) = conditions;
        PAGE_WORD(descriptor, GRM_INDICATOR_ICON_AT) = icon;
        PAGE_WORD(conditions, GRM_CONDITION_SETTING_AT) = i ? 16 : 0;
        PAGE_WORD(conditions, GRM_CONDITION_COMPARISON_AT) = GRM_CONDITION_NOT_EQUALS;
        PAGE_WORD(conditions + GRM_CONDITION, GRM_CONDITION_SETTING_AT) = i ? 17 : 15;
        PAGE_WORD(conditions + GRM_CONDITION, GRM_CONDITION_COMPARISON_AT) = GRM_CONDITION_EQUALS;
        PAGE_WORD(icon, 0) = MODULE_ICON_SIZE; PAGE_WORD(icon, MODULE_ICON_KIND) = 1;
        PAGE_WORD(icon, MODULE_ICON_SETTING) = i ? 17 : 0;
        h[GRKIT_HOST_INDICATORS / 4 + i * 2] = descriptor;
        h[GRKIT_HOST_INDICATORS / 4 + i * 2 + 1] = 0;
    }
    h[GRKIT_HOST_INDICATOR_COUNT / 4] = 2;
    DATE_STYLE = 2; DATE_LOOK = 1;
    settings_memory[SETTINGS_ENTRY(17) + 1] = 2;
    develop_copy_running = 1;
    develop_copy_start(h, (volatile u32 *)settings_memory);
    develop_word(h, DEVELOP_COPY_MODULES)[0] = 0U | 2U << 8;
    develop_word(h, DEVELOP_COPY_ROWS)[0] = 2;
    develop_word(h, DEVELOP_COPY_LIST)[0] = DEVELOP_LIST_MODULES;
    develop_word(h, DEVELOP_COPY_TOP)[0] = DEVELOP_TEST_TOP;
    develop_word(h, DEVELOP_COPY_CURSOR)[0] = 0;
}
/* A recipe or a photo with a setting whose module is missing gets no icon,
   while the icon of another module has no setting, as that of Flash. */
static void a_setting_without_its_module_has_no_icon(void)
{
    const u32 icon = TEST_PAGE + 9 * TEST_PAGE_SIZE + 64;
    develop_list_install();
    PAGE_WORD(icon, MODULE_ICON_SETTING) = RECIPE_NO_SETTING;
    assert(!detail_module_icon(test_header, RECIPE_NO_SETTING, 3));
}
/* OK on row `row` of the list, or MENU: the next step, which opens the list
   again. */
static void develop_ok(u32 row)
{
    develop_word(test_header, DEVELOP_COPY_CURSOR)[0] = row;
    assert(develop_list_step(test_header, DEVELOP_TEST_TOP) == DEVELOP_TONE_LIST);
    assert(develop_word(test_header, DEVELOP_COPY_CANCEL)[0] == DEVELOP_STEP);
}
static void develop_menu(void)
{
    assert(menu_develop_restored() == 0 && develop_word(test_header, DEVELOP_COPY_CANCEL)[0] == 1);
    assert(develop_list_step(test_header, DEVELOP_TEST_TOP) == DEVELOP_TONE_LIST);
    assert(develop_word(test_header, DEVELOP_COPY_CANCEL)[0] == DEVELOP_STEP);
}
/* The list shows `state` with the cursor on row `cursor`. */
static int develop_shows(u32 state, u32 cursor)
{
    return develop_state(test_header) == state && develop_word(test_header, DEVELOP_COPY_CURSOR)[0] == cursor &&
           develop_list_current(test_header) == cursor;
}
/* The subtitle of the highlighted row: `text`, or the label of a setting,
   the separator, and the value. */
static int develop_subtitle_is(const char *label, const char *value)
{
    volatile u32 at[2];
    const u16 *separator = text(test_header, TEXT_SEPARATOR);
    const u16 *out = MENU_TEXT(GRKIT_TEXT(test_header) + GRKIT_TEXT_GROUP_VALUE);
    u32 n = 0;
    develop_list_subtitle(test_header, at);
    if (at[1] != (u32)(uintptr_t)out) return 0;
    for (u32 i = 0; label[i]; ++i, ++n) if (out[n] != (u8)label[i]) return 0;
    for (u32 i = 0; separator[i]; ++i, ++n) if (out[n] != separator[i]) return 0;
    for (u32 i = 0; value[i]; ++i, ++n) if (out[n] != (u8)value[i]) return 0;
    return !out[n] && at[0] == ((n + 1) | 0x100);
}
/* The subtitle is the text at `text` (descriptor). */
static int develop_label_is(const u16 *label)
{
    volatile u32 at[2];
    develop_list_subtitle(test_header, at);
    return at[1] == (u32)(uintptr_t)label;
}
/* The copy of the development for `handle`. */
#define DEVELOP_COPY(handle) develop_copy_setting(test_header, (handle))[0]
/* The text of a settings row of page `slot`. */
static const u16 *develop_row_text(u32 slot, u32 setting, u32 row)
{
    menu_page(test_header, slot);
    return choice_settings[setting].value_text(test_header, row);
}
/* OK on a module shows the settings of its page that change the picture,
   OK on a setting its values, and OK on a value sets it in the copy of the
   development; then the settings show again with the cursor on the
   setting. MENU goes one level back without a change. */
static void the_development_list_sets_each_setting_of_a_page(void)
{
    volatile u32 *h = test_header;
    u32 icon;
    develop_list_install();
    /* The modules: Date Imprint, then the group. */
    assert(develop_list_rows(h) == 2 && develop_shows(DEVELOP_LIST_MODULES, 0));
    assert(develop_list_title(h) == grkit_title);
    assert(develop_subtitle_is("Date Imprint", "'YY M D H:MM"));
    /* The settings of Date Imprint: STYLE with the icon of its value, LOOK
       with tile 0. The subtitle names the setting and its value. */
    develop_ok(0);
    assert(develop_shows(DEVELOP_LIST_PAGE + DATE_MODULE, 0) && develop_word(h, DEVELOP_COPY_MODULE_ROW)[0] == 0);
    assert(develop_list_rows(h) == 2 && same(develop_list_title(h), "Date Imprint"));
    assert(develop_list_icon(h, 0) == DATE_TILE(2) && develop_list_icon(h, 1) == DATE_TILE(0));
    assert(develop_subtitle_is("Date Style", "'YY M D H:MM"));
    develop_word(h, DEVELOP_COPY_CURSOR)[0] = 1;
    assert(develop_subtitle_is("Date Look", "GR1s"));
    /* The values of LOOK open on its value, with tile 0 on each row and the
       label of the setting as the title. */
    develop_ok(1);
    assert(develop_shows(DEVELOP_LIST_VALUES + (1U << 8) + DATE_MODULE, 1));
    assert(develop_list_rows(h) == 3 && same(develop_list_title(h), "Date Look"));
    assert(develop_list_icon(h, 0) == DATE_TILE(0) && develop_list_icon(h, 2) == DATE_TILE(0));
    assert(develop_label_is(develop_row_text(DATE_MODULE, 1, 1)));
    develop_word(h, DEVELOP_COPY_CURSOR)[0] = 2;
    assert(develop_label_is(develop_row_text(DATE_MODULE, 1, 2)));
    /* OK on GR II sets it in the copy only, and the cursor returns to
       LOOK. */
    develop_ok(2);
    assert(DEVELOP_COPY(2) == 2 && DATE_LOOK == 1);
    assert(develop_shows(DEVELOP_LIST_PAGE + DATE_MODULE, 1));
    assert(develop_subtitle_is("Date Look", "GR II"));
    /* MENU on the values of LOOK returns to LOOK too. */
    develop_ok(1);
    develop_menu();
    assert(develop_shows(DEVELOP_LIST_PAGE + DATE_MODULE, 1) && DEVELOP_COPY(2) == 2);
    /* The values of STYLE are the rows of the page. MENU returns to STYLE
       without a change. */
    develop_ok(0);
    assert(develop_shows(DEVELOP_LIST_VALUES + DATE_MODULE, 2));
    assert(develop_list_rows(h) == 6 && same(develop_list_title(h), "Date Style"));
    h[GRKIT_HOST_MENU_LEVEL / 4] = MENU_MODULE;
    icon = menu_page(h, DATE_MODULE)->icon(h, 4);
    h[GRKIT_HOST_MENU_LEVEL / 4] = 0;
    assert(develop_list_icon(h, 4) == icon);
    develop_word(h, DEVELOP_COPY_CURSOR)[0] = 4;
    assert(develop_label_is(menu_page(h, DATE_MODULE)->label(h, 4)));
    develop_word(h, DEVELOP_COPY_CURSOR)[0] = 2;
    develop_menu();
    assert(develop_shows(DEVELOP_LIST_PAGE + DATE_MODULE, 0) && DEVELOP_COPY(1) == 2);
    /* Each highlighted style shows in the preview, and MENU gives back the
       style before the list. */
    const u32 list = TEST_OBJECTS + 0x2c00;
    WORD(list, CONTROLLER_ID) = DEVELOP_TONE_LIST;
    develop_ok(0);
    menu_develop_choose(list, 3);
    assert(DEVELOP_COPY(1) == 3);
    menu_develop_choose(list, 4);
    assert(DEVELOP_COPY(1) == 4 && DATE_STYLE == 2);
    assert(menu_develop_restored() == 0 && DEVELOP_COPY(1) == 2);
    assert(develop_list_step(h, DEVELOP_TEST_TOP) == DEVELOP_TONE_LIST);
    assert(develop_shows(DEVELOP_LIST_PAGE + DATE_MODULE, 0) && DEVELOP_COPY(1) == 2);
    WORD(list, CONTROLLER_ID) = 0;
    /* OK on a style sets it. */
    develop_ok(0);
    develop_ok(4);
    assert(DEVELOP_COPY(1) == 4 && DATE_STYLE == 2);
    assert(develop_shows(DEVELOP_LIST_PAGE + DATE_MODULE, 0) && develop_list_icon(h, 0) == DATE_TILE(4));
    /* MENU on the settings shows the modules, and MENU on the modules
       returns to the development. */
    develop_menu();
    assert(develop_shows(DEVELOP_LIST_MODULES, 0));
    assert(menu_develop_restored() == 0);
    assert(develop_list_step(h, DEVELOP_TEST_TOP) == DEVELOP_TEST_TOP && develop_state(h) == DEVELOP_LIST_OFF);
    /* The shooting settings stay. */
    assert(DATE_STYLE == 2 && DATE_LOOK == 1);
    /* A development that ended while a step waited to open the list again
       leaves the next one without the list. */
    develop_word(h, DEVELOP_COPY_LIST)[0] = DEVELOP_LIST_MODULES;
    develop_ok(0);
    assert(develop_state(h) != DEVELOP_LIST_OFF);
    develop_copy_start(h, (volatile u32 *)settings_memory);
    assert(develop_state(h) == DEVELOP_LIST_OFF && develop_word(h, DEVELOP_COPY_CANCEL)[0] == 0);
    develop_copy_running = 0;
}

/* A child shows the values of its first setting when it has one setting
   that changes the picture, and its settings otherwise. The level before a
   child is the children of its group, with the cursor on the child. */
static void the_development_list_returns_to_the_child_of_a_group(void)
{
    volatile u32 *h = test_header;
    develop_list_install();
    develop_ok(1);
    assert(develop_shows(DEVELOP_LIST_PAGE + GUIDES_MODULE, 0) && develop_word(h, DEVELOP_COPY_MODULE_ROW)[0] == 1);
    assert(develop_list_rows(h) == 2 && same(develop_list_title(h), "Guides"));
    assert(develop_label_is(menu_page(h, GUIDES_MODULE)->label(h, 0)));
    /* A cursor past the children names none. */
    develop_word(h, DEVELOP_COPY_CURSOR)[0] = 2;
    assert(develop_label_is(no_text));
    /* First: the switch of the icon (15) does not show, so OK shows the
       values of its first setting. */
    develop_ok(0);
    assert(develop_shows(DEVELOP_LIST_VALUES + 5, 0));
    assert(develop_list_rows(h) == 2 && same(develop_list_title(h), "First"));
    develop_ok(1);
    assert(DEVELOP_COPY(0) == 1 && settings_memory[SETTINGS_ENTRY(0) + 1] == 0 && DEVELOP_COPY(15) == 1);
    assert(develop_shows(DEVELOP_LIST_PAGE + GUIDES_MODULE, 0));
    /* MENU on the values of First shows the children too. */
    develop_ok(0);
    develop_menu();
    assert(develop_shows(DEVELOP_LIST_PAGE + GUIDES_MODULE, 0) && DEVELOP_COPY(0) == 1);
    /* Second: the icon setting of an indicator (17) shows. */
    develop_ok(1);
    assert(develop_shows(DEVELOP_LIST_PAGE + 6, 0) && develop_list_rows(h) == 2);
    assert(same(develop_list_title(h), "Second"));
    assert(develop_subtitle_is("Enable", "Off"));
    develop_word(h, DEVELOP_COPY_CURSOR)[0] = 1;
    assert(develop_subtitle_is("Strength", "Strong"));
    develop_ok(1);
    assert(develop_shows(DEVELOP_LIST_VALUES + (1U << 8) + 6, 2) && same(develop_list_title(h), "Strength"));
    develop_ok(0);
    assert(DEVELOP_COPY(17) == 0 && settings_memory[SETTINGS_ENTRY(17) + 1] == 2);
    assert(develop_shows(DEVELOP_LIST_PAGE + 6, 1));
    /* MENU on the settings of Second shows the children with the cursor on
       Second, and MENU there the modules with the cursor on the group. */
    develop_menu();
    assert(develop_shows(DEVELOP_LIST_PAGE + GUIDES_MODULE, 1));
    develop_menu();
    assert(develop_shows(DEVELOP_LIST_MODULES, 1));
    develop_copy_running = 0;
}

/* Only the rows that INSTALL kept show, and only the settings that the
   development copies: a row of a setting that the development does not
   copy would change the shooting setting. */
static void the_development_list_shows_the_settings_that_it_copies(void)
{
    volatile u32 *h = test_header;
    const u32 date = TEST_PAGE + DATE_MODULE * TEST_PAGE_SIZE, rows = PAGE_WORD(date, PAGE_SETTING_LIST);
    develop_list_install();
    /* A page whose second row INSTALL left out shows the values of its page
       setting at once, and OK on a value returns to the modules. */
    PAGE_WORD(date, PAGE_SETTING_ROWS) = 1;
    develop_ok(0);
    assert(develop_shows(DEVELOP_LIST_VALUES + DATE_MODULE, 2) && same(develop_list_title(h), "Date Imprint"));
    develop_ok(3);
    assert(DEVELOP_COPY(1) == 3 && DATE_STYLE == 2);
    assert(develop_shows(DEVELOP_LIST_MODULES, 0));
    /* A core setting that the development does not copy does not show. */
    PAGE_WORD(date, PAGE_SETTING_ROWS) = 2;
    PAGE_WORD(rows + ROW_SIZE, ROW_SETTING) = GRKIT_CORE_ASPECT;
    develop_ok(0);
    assert(develop_shows(DEVELOP_LIST_VALUES + DATE_MODULE, 3));
    develop_menu();
    assert(develop_shows(DEVELOP_LIST_MODULES, 0));
    /* One that it copies shows. */
    PAGE_WORD(rows + ROW_SIZE, ROW_SETTING) = GRKIT_CORE_GRAIN_SIZE;
    develop_ok(0);
    assert(develop_shows(DEVELOP_LIST_PAGE + DATE_MODULE, 0) && develop_list_rows(h) == 2);
    develop_copy_running = 0;
}

/* A settings page of ADJ (GRKIT_PAGE_SETTINGS) has no labels: the list
   shows its page setting as it shows that of a child of a group
   (runtime/modules.h: child_module), with the value texts of its first
   settings row and the icons of a child. The modules keep the icon of the
   root of ADJ. */
static void the_development_list_shows_a_settings_page_as_a_child(void)
{
    volatile u32 *h = test_header;
    const u32 date = TEST_PAGE + DATE_MODULE * TEST_PAGE_SIZE;
    develop_list_install();
    *page_at(date + PAGE_KIND) = PAGE_SETTINGS;
    *page_at(date + PAGE_FLAGS) = 0;
    *page_at(date + PAGE_LABELS) = *page_at(date + PAGE_SUMMARIES) = 0;
    assert(develop_list_icon(h, 0) == DATE_TILE(0));
    develop_ok(0);
    assert(develop_shows(DEVELOP_LIST_PAGE + DATE_MODULE, 0) && develop_list_rows(h) == 2);
    assert(develop_subtitle_is("Date Style", "'YY M D H:MM") && develop_list_icon(h, 0) == DATE_TILE(0));
    /* The values of STYLE: Off with the core Off icon, a value with tile 0. */
    develop_ok(0);
    assert(develop_shows(DEVELOP_LIST_VALUES + DATE_MODULE, 2) && develop_list_rows(h) == 6);
    assert(develop_list_icon(h, 0) == GRKIT_ICON_OFF && develop_list_icon(h, 4) == DATE_TILE(0));
    develop_word(h, DEVELOP_COPY_CURSOR)[0] = 4;
    assert(develop_label_is(develop_row_text(DATE_MODULE, 0, 4)));
    develop_ok(0);
    assert(DEVELOP_COPY(1) == 0 && DATE_STYLE == 2);
    assert(develop_shows(DEVELOP_LIST_PAGE + DATE_MODULE, 0) && develop_list_icon(h, 0) == GRKIT_ICON_OFF);
    assert(develop_subtitle_is("Date Style", "Off"));
    develop_copy_running = 0;
}

/* The indicator of a module that a soft Off stopped shows no icon, so its
   conditions switch none: the switch of First (15) shows, and OK on First
   shows its settings. */
static void the_development_list_ignores_a_stopped_indicator(void)
{
    const u32 descriptor = TEST_PAGE + 9 * TEST_PAGE_SIZE;
    develop_list_install();
    services_memory[SERVICES_SUSPENDED / 4] = 1;
    services_memory[(SERVICES_SUSPENDED + 4) / 4] = descriptor;
    services_memory[(SERVICES_SUSPENDED + 8) / 4] = descriptor + 128;
    develop_ok(1);
    develop_ok(0);
    assert(develop_shows(DEVELOP_LIST_PAGE + 5, 0) && develop_list_rows(test_header) == 2);
    services_memory[SERVICES_SUSPENDED / 4] = 0;
    develop_copy_running = 0;
}

/* The Image Control list after the GRKit list has the text ID of its last
   subtitle, so the native label measures its own text. Another ID needs no
   reset. */
static void the_image_control_label_after_the_development_list_is_measured(void)
{
    const u32 view = 0x59100000;
    develop_list_install();
    test_header[GRKIT_HOST_DEVELOP_TEXT / 4] = 0;
    assert(menu_develop_label(0, 0, 1, view) == 0x301 && test_header[GRKIT_HOST_DEVELOP_TEXT / 4] == 0x301);
    develop_word(test_header, DEVELOP_COPY_LIST)[0] = DEVELOP_LIST_OFF;
    view_calls = 0;
    assert(menu_develop_label(0, 0, 2, view) == 0x302 && !view_calls);
    assert(menu_develop_label(0, 0, 1, view) == 0x301);
    assert(view_calls == 1 && view_functions[0] == FW_STRING_VIEW_RESET && view_args[0][0] == view);
    develop_copy_running = 0;
}

/* The preview button on the list shows Preview, whose Back returns to the
   list: the list keeps its level, with the cursor on the row that it opens
   with. Any other change from the list or from Preview ends the list. */
static void the_development_list_stays_after_preview(void)
{
    volatile u32 *h = test_header;
    const u32 list = TEST_OBJECTS + 0x2c00, preview = TEST_OBJECTS + 0x2e00;
    develop_list_install();
    WORD(list, CONTROLLER_ID) = DEVELOP_TONE_LIST;
    WORD(preview, CONTROLLER_ID) = DEVELOP_PREVIEW;
    develop_word(h, DEVELOP_COPY_CURSOR)[0] = 1;
    assert(develop_list_next(h, list, DEVELOP_PREVIEW) == DEVELOP_PREVIEW);
    assert(develop_list_next(h, preview, DEVELOP_TONE_LIST) == DEVELOP_TONE_LIST);
    assert(develop_shows(DEVELOP_LIST_MODULES, 1) && menu_develop_fn_answer(list) == 0);
    /* The values open again on the value of the setting. */
    develop_ok(0);
    develop_ok(0);
    const u32 values = develop_state(h), row = develop_list_current(h);
    assert(values >= DEVELOP_LIST_VALUES);
    develop_word(h, DEVELOP_COPY_CURSOR)[0] = row + 1;
    assert(develop_list_next(h, list, DEVELOP_PREVIEW) == DEVELOP_PREVIEW);
    assert(develop_list_next(h, preview, DEVELOP_TONE_LIST) == DEVELOP_TONE_LIST);
    assert(develop_shows(values, row));
    assert(develop_list_next(h, list, DEVELOP_PREVIEW) == DEVELOP_PREVIEW);
    assert(develop_list_next(h, preview, SHOOTING_CONTROLLER) == SHOOTING_CONTROLLER);
    assert(develop_state(h) == DEVELOP_LIST_OFF);
    develop_word(h, DEVELOP_COPY_LIST)[0] = DEVELOP_LIST_MODULES;
    assert(develop_list_next(h, list, SHOOTING_CONTROLLER) == SHOOTING_CONTROLLER);
    assert(develop_state(h) == DEVELOP_LIST_OFF);
    WORD(list, CONTROLLER_ID) = WORD(preview, CONTROLLER_ID) = 0;
    develop_copy_running = 0;
}

/* The parameter page clears its title when it closes, so that the next title
   with the same text ID measures its own text. Preview keeps the title. */
static void the_development_parameter_page_forgets_its_title(void)
{
    const u32 page = TEST_OBJECTS + 0x2c00, view = TEST_OBJECTS + 0x2e00;
    develop_word(test_header, DEVELOP_COPY_LIST)[0] = DEVELOP_LIST_OFF;
    develop_guard = develop_model_state = 1;
    WORD(page, DEVELOP_PARAMETER_TITLE) = view;
    WORD(page, CONTROLLER_ID) = DEVELOP_TONE_LIST;
    view_calls = 0;
    develop_list_next(test_header, page, DEVELOP_PARAMETER_PAGE);
    assert(!view_calls);
    WORD(page, CONTROLLER_ID) = DEVELOP_PARAMETER_PAGE;
    develop_list_next(test_header, page, DEVELOP_PREVIEW);
    assert(!view_calls);
    assert(develop_list_next(test_header, page, DEVELOP_TONE_LIST) == DEVELOP_TONE_LIST);
    assert(view_calls == 1 && view_functions[0] == FW_STRING_VIEW_RESET && view_args[0][0] == view && !view_args[0][1]);
    WORD(page, CONTROLLER_ID) = WORD(page, DEVELOP_PARAMETER_TITLE) = 0;
    develop_guard = develop_model_state = 0;
}

/* A row that does not show leaves no gap: the rows after it map to their
   own settings rows. Guides has STYLE (0), COLOR (15), OPACITY (16), and
   DISP (17), and COLOR is the switch of the icon of an indicator. The
   subtitle names a value that the options leave out of ADJ. */
static void the_development_list_maps_rows_past_a_hidden_row(void)
{
    volatile u32 *h = test_header;
    const u32 descriptor = TEST_PAGE + 9 * TEST_PAGE_SIZE, conditions = descriptor + 32, icon = descriptor + 64;
    install_menu_pages();
    PAGE_WORD(descriptor, 0) = GRM_INDICATOR;
    PAGE_WORD(descriptor, GRM_INDICATOR_CONDITION_COUNT_AT) = 2;
    PAGE_WORD(descriptor, GRM_INDICATOR_CONDITIONS_AT) = conditions;
    PAGE_WORD(descriptor, GRM_INDICATOR_ICON_AT) = icon;
    PAGE_WORD(conditions, GRM_CONDITION_SETTING_AT) = 0;
    PAGE_WORD(conditions + GRM_CONDITION, GRM_CONDITION_SETTING_AT) = 15;
    PAGE_WORD(icon, 0) = MODULE_ICON_SIZE; PAGE_WORD(icon, MODULE_ICON_SETTING) = 0;
    h[GRKIT_HOST_INDICATORS / 4] = descriptor;
    h[GRKIT_HOST_INDICATOR_COUNT / 4] = 1;
    /* Golden Ratio (3) is off in ADJ, and it is the value of STYLE. */
    GUIDE_STYLE = 3;
    settings_memory[SETTINGS_ENTRY(11) + 1] = 1U << 3;
    develop_copy_running = 1;
    develop_copy_start(h, (volatile u32 *)settings_memory);
    develop_word(h, DEVELOP_COPY_MODULES)[0] = 2;
    develop_word(h, DEVELOP_COPY_ROWS)[0] = 1;
    develop_word(h, DEVELOP_COPY_LIST)[0] = DEVELOP_LIST_MODULES;
    develop_word(h, DEVELOP_COPY_TOP)[0] = DEVELOP_TEST_TOP;
    develop_word(h, DEVELOP_COPY_CURSOR)[0] = 0;
    develop_ok(0);
    assert(develop_shows(DEVELOP_LIST_PAGE + GUIDES_MODULE, 0) && develop_list_rows(h) == 3);
    /* STYLE shows the icon of Golden Ratio, as its subtitle names it, and
       not that of Off, the row that ADJ opens on. */
    assert(develop_subtitle_is("Style", "Golden Ratio") && develop_list_icon(h, 0) == GUIDE_TILE(3));
    assert(develop_list_icon(h, 1) == GUIDE_TILE(0) && develop_list_icon(h, 2) == GUIDE_TILE(0));
    develop_word(h, DEVELOP_COPY_CURSOR)[0] = 2;
    assert(develop_subtitle_is("Hide with DISP", "On"));
    /* List row 1 is OPACITY. */
    develop_ok(1);
    assert(develop_shows(DEVELOP_LIST_VALUES + (2U << 8) + GUIDES_MODULE, 0) && same(develop_list_title(h), "Opacity"));
    assert(develop_list_rows(h) == 2);
    develop_ok(1);
    assert(DEVELOP_COPY(16) == 1 && settings_memory[SETTINGS_ENTRY(16) + 1] == 0 && DEVELOP_COPY(15) == 0);
    assert(develop_shows(DEVELOP_LIST_PAGE + GUIDES_MODULE, 1));
    assert(develop_subtitle_is("Opacity", "100%"));
    develop_copy_running = 0;
}

/* A later setting shows the tile of the abbreviation of its value, and
   each of its values its own (GrkitPage.row_abbreviations, ABI 2.12): the
   step writes them to the card slots, row k to slot k, so a draw only reads
   them. Date Look lists its values as GR II, Classic, GR1s
   (GrkitPage.row_orders), so the tile of a row is that of its value, not
   of its place. A row without abbreviations shows tile 0. */
#define CARD_ID(k) (GRKIT_HOST_ICON_TOP - (GRKIT_ICON_SLOT_RECIPE_CARDS + (k)))
#define CARD_KEY(k) services_word(test_header, SERVICES_CARDS)[CARD_KEYS / 4 + (k)]
static void the_development_list_shows_the_abbreviation_of_each_value(void)
{
    volatile u32 *h = test_header;
    /* CLSC, GR1S, and GRII, the first character in the low byte. */
    static const u32 looks[3] = {0x43534c43U, 0x53315247U, 0x49495247U};
    const u32 address = TEST_PAGE + DATE_MODULE * TEST_PAGE_SIZE, titles = address + 0x380,
              table = titles + TEXT_LIST + 4, words = table + 8, orders = words + 12, order = orders + 8;
    develop_list_install();
    /* The title list of the fixture starts at byte 56, where a longer page
       has its orders and abbreviations: it moves, and the fields after the
       40 bytes are 0. */
    assert(order + 4 <= address + TEST_PAGE_SIZE);
    for (u32 language = 0; language < GRKIT_TEXT_LANGUAGES; ++language)
        *page_at(titles + language * 4) = *page_at(address + PAGE_TITLES + language * 4);
    *page_at(address + PAGE_TITLE) = titles;
    manage_memory[MANAGE_ENTRY(0) + 1] = titles;
    for (u32 at = 40; at < PAGE_ROW_ABBREVIATIONS; at += 4) *page_at(address + at) = 0;
    *page_at(address) = PAGE_ROW_ABBREVIATIONS;
    *page_at(address + PAGE_ROW_ORDERS_AT) = orders;
    *page_at(orders) = 0;
    *page_at(orders + 4) = order;
    *page_at(order) = 2U | 0U << 8 | 1U << 16;
    *page_at(address + PAGE_ROW_ABBREVIATIONS_AT) = table;
    *page_at(table) = 0;
    *page_at(table + 4) = words;
    for (u32 v = 0; v < 3; ++v) *page_at(words + v * 4) = looks[v];
    /* The settings: STYLE with the icon of the page, LOOK with the tile of
       GR1s, a list tile with its caption. */
    develop_ok(0);
    assert(develop_shows(DEVELOP_LIST_PAGE + DATE_MODULE, 0) && develop_list_rows(h) == 2);
    assert(develop_list_icon(h, 0) == DATE_TILE(2) && develop_list_icon(h, 1) == CARD_ID(1));
    assert(CARD_KEY(1) == (looks[1] | CARD_VALUE));
    const volatile u32 *pixels = card_pixels(h, 1);
    assert(pixels[0] == 0 && pixels[2 * 40 + 1] == 0xff808080U && pixels[37 * 40 + 38] == 0xff808080U);
    assert(pixels[20 * 40 + 20] == (0xff000000U | GRKIT_TILE_FILL * 0x010101U) && pixels[39 * 40 + 20] == 0);
    /* The values of LOOK in their order, each with its tile. */
    develop_ok(1);
    assert(develop_shows(DEVELOP_LIST_VALUES + (1U << 8) + DATE_MODULE, 2));
    for (u32 row = 0; row < 3; ++row) assert(develop_list_icon(h, row) == CARD_ID(row));
    assert(CARD_KEY(0) == (looks[2] | CARD_VALUE) && CARD_KEY(1) == (looks[0] | CARD_VALUE) &&
           CARD_KEY(2) == (looks[1] | CARD_VALUE));
    /* OK on GR II sets it in the copy, and LOOK shows its tile. */
    develop_ok(0);
    assert(DEVELOP_COPY(2) == 2 && DATE_LOOK == 1);
    assert(develop_shows(DEVELOP_LIST_PAGE + DATE_MODULE, 1) && develop_list_icon(h, 1) == CARD_ID(1));
    assert(CARD_KEY(1) == (looks[2] | CARD_VALUE));
    /* A row without abbreviations, and a page of ABI 2.11, whose last word
       is not read, show tile 0. */
    *page_at(table + 4) = 0;
    develop_ok(1);
    assert(develop_list_icon(h, 0) == DATE_TILE(0) && develop_list_icon(h, 2) == DATE_TILE(0));
    develop_menu();
    *page_at(table + 4) = words;
    *page_at(address) = PAGE_ROW_ORDERS;
    develop_ok(1);
    assert(develop_list_icon(h, 0) == DATE_TILE(0) && develop_list_icon(h, 2) == DATE_TILE(0));
    develop_copy_running = 0;
}

/* The subtitle of a setting holds its label and its value whole, past the
   31 units that descriptor() takes. */
static void the_development_list_names_a_setting_in_full(void)
{
    volatile u32 *h = test_header;
    develop_list_install();
    develop_ok(0);
    menu_page(h, DATE_MODULE);
    ascii((unsigned short *)(uintptr_t)choice_settings[1].label(h), "Posicion de fecha");
    ascii((unsigned short *)(uintptr_t)choice_settings[1].value_text(h, 1), "Segun orientacion");
    develop_word(h, DEVELOP_COPY_CURSOR)[0] = 1;
    assert(develop_subtitle_is("Posicion de fecha", "Segun orientacion"));
    develop_copy_running = 0;
}

/* Recipes lists Off and the shown recipes. OK applies the look of a recipe
   to the development only: an effect with its Fn adjustments, or a native
   type with its white balance and corrections. The shooting settings stay,
   and a recipe that cannot apply changes nothing. */
static void the_development_list_applies_a_recipe(void)
{
    volatile u32 *h = test_header;
    const u32 a = TEST_OBJECTS, slot = 4, list = TEST_OBJECTS + 0x2c00;
    volatile u32 *w = h + GRKIT_HOST_RECIPES / 4;
    reset();
    install_page(slot, "Recipes", 0, 0, GRKIT_CORE_RECIPE, 19);
    h[GRKIT_HOST_CAPABILITIES / 4] |= GRKIT_CORE_RECIPE_BIT | GRKIT_CORE_TONE_BIT;
    h[GRKIT_HOST_SERVICES / 4] = TEST_SERVICES;
    h[GRKIT_HOST_RECORDS / 4] = a;
    h[GRKIT_HOST_COUNT / 4] = 1;
    h[GRKIT_HOST_ACTIVE / 4] = 0;
    h[GRKIT_HOST_GRAIN / 4] = 3;
    BYTE(a, GRKIT_RECORD_ID) = 'a';
    BYTE(a, GRKIT_RECORD_ID + 1) = 0;
    BYTE(a, GRKIT_RECORD_FN_DEFAULTS) = 8;
    const u32 code = recipe_effect_code(a);
    /* 0: effect a with saturation +3, on a look whose own
       saturation is -1 (stored 8), so the model has 6, and Grain 1. 1: hidden. 2:
       Positive Film (type 7) with contrast stored as 6, Color Temperature
       of 5000 K with A-B 2 and G-M 5, and Peripheral Illumination On. 3: an
       effect that is not installed. */
    header_recipe(0, "", RECIPE_USED | RECIPE_LOOK_EFFECT | code << RECIPE_CODE_SHIFT | RECIPE_GRAIN | 1U << RECIPE_GRAIN_LEVEL_SHIFT);
    w[RECIPE_FN_WORD] = 3;
    header_recipe(1, "", RECIPE_USED | RECIPE_HIDDEN | RECIPE_LOOK_OFF);
    header_recipe(2, "", RECIPE_USED | RECIPE_LOOK_OFF);
    w[2 * GRKIT_RECIPE_WORDS + NATIVE_LEVELS_WORD] = 6U * 9U * 9U * 9U;
    w[2 * GRKIT_RECIPE_WORDS + NATIVE_LOOK_WORD] = 8U << NATIVE_TYPE_SHIFT |
        (NATIVE_MODE_TEMPERATURE + 1U) << NATIVE_MODE_SHIFT | 2U << NATIVE_BA_SHIFT | 5U << NATIVE_GM_SHIFT;
    w[2 * GRKIT_RECIPE_WORDS + NATIVE_EXTRA_WORD] =
        (5000U - NATIVE_TEMPERATURE_MIN) / NATIVE_TEMPERATURE_STEP | 2U << (NATIVE_CORRECTION_SHIFT + 6U);
    header_recipe(3, "", RECIPE_USED | RECIPE_LOOK_EFFECT | ((code + 1U) & RECIPE_CODE_MASK) << RECIPE_CODE_SHIFT);
    assert(NATIVE_CORRECTION(w[2 * GRKIT_RECIPE_WORDS + NATIVE_EXTRA_WORD], 2U) == 2U);

    memset(develop_model_fields, 0, sizeof develop_model_fields);
    memset(develop_model_set, 4, sizeof develop_model_set);
    DEVELOP_FIELD(DEVELOP_BALANCE) = 7;
    DEVELOP_FIELD(DEVELOP_PERIPHERAL) = 2;
    develop_pushes = 0;
    develop_copy_running = 1;
    develop_copy_start(h, (volatile u32 *)settings_memory);
    /* The photo matches no row, so the list opens on its own first row. OK
       there keeps the development, also after the cursor was on Off. */
    WORD(list, CONTROLLER_ID) = DEVELOP_TONE_LIST;
    develop_go(h, DEVELOP_LIST_VALUES + slot, 0);
    assert(develop_list_rows(h) == 5 && develop_list_current(h) == 0);
    assert(develop_label_is(text(h, TEXT_DEVELOP_CURRENT)) && develop_list_icon(h, 1) == GRAIN_TILE(3) &&
           develop_list_icon(h, 3) == GRKIT_ICON_RECIPE(2));
    menu_develop_choose(list, 1);
    assert(DEVELOP_COPY(GRKIT_CORE_GRAIN) == 0);
    menu_develop_choose(list, 0);
    develop_ok(0);
    assert(DEVELOP_COPY(GRKIT_CORE_GRAIN) == 3 && DEVELOP_FIELD(DEVELOP_VALUES) == 0);

    develop_go(h, DEVELOP_LIST_VALUES + slot, 0);
    develop_pushes = 0;
    develop_ok(2);
    assert(h[GRKIT_HOST_DEVELOP / 4] == a && develop_model_set[develop_kinds[0]] == 6 && develop_pushes == 1);
    assert(DEVELOP_FIELD(DEVELOP_CATEGORY) == 0);
    assert(DEVELOP_COPY(GRKIT_CORE_GRAIN) == 1 && develop_word(h, DEVELOP_COPY_RECIPE)[0] == 2);
    assert(h[GRKIT_HOST_ACTIVE / 4] == 0 && h[GRKIT_HOST_GRAIN / 4] == 3 && recipe_undo_count(h) == 0);

    /* Now the list opens on the recipe, without the first row. A change of
       one of its settings is no recipe, and OK keeps the change. */
    develop_go(h, DEVELOP_LIST_VALUES + slot, 0);
    assert(develop_list_rows(h) == 4 && develop_list_current(h) == 1 && develop_list_icon(h, 1) == GRKIT_ICON_RECIPE(0));
    DEVELOP_COPY(GRKIT_CORE_GRAIN) = 2;
    develop_go(h, DEVELOP_LIST_VALUES + slot, 0);
    assert(develop_list_rows(h) == 5 && develop_list_current(h) == 0);
    develop_ok(0);
    assert(DEVELOP_COPY(GRKIT_CORE_GRAIN) == 2);
    DEVELOP_COPY(GRKIT_CORE_GRAIN) = 1;
    develop_model_set[develop_kinds[0]] = 5;
    develop_go(h, DEVELOP_LIST_VALUES + slot, 0);
    assert(develop_list_current(h) == 0 && develop_list_rows(h) == 5);
    develop_model_set[develop_kinds[0]] = 6;

    /* OK on a recipe that cannot apply keeps the list and the look. */
    develop_go(h, DEVELOP_LIST_VALUES + slot, 0);
    develop_pushes = 0;
    develop_ok(3);
    assert(develop_shows(DEVELOP_LIST_VALUES + slot, 1) && h[GRKIT_HOST_DEVELOP / 4] == a && develop_pushes == 0);

    develop_ok(2);
    const u32 type = develop_types[7], mode = develop_balances[NATIVE_MODE_TEMPERATURE];
    assert(h[GRKIT_HOST_DEVELOP / 4] == 1 && develop_model_set[develop_kinds[0]] == 4 && develop_pushes == 1);
    assert(DEVELOP_FIELD(DEVELOP_VALUES) == type);
    assert(DEVELOP_FIELD(DEVELOP_PARAMETERS + (type - 1U) * DEVELOP_SET_SIZE + 3U) == native_level(6));
    assert(DEVELOP_FIELD(DEVELOP_BALANCE) == mode && DEVELOP_FIELD(DEVELOP_BALANCE_BA + mode) == 2 &&
           DEVELOP_FIELD(DEVELOP_BALANCE_GM + mode) == 5);
    assert((DEVELOP_FIELD(DEVELOP_TEMPERATURE) | DEVELOP_FIELD(DEVELOP_TEMPERATURE + 1) << 8) == 5000);
    assert(DEVELOP_FIELD(DEVELOP_PERIPHERAL) == 1 && develop_word(h, DEVELOP_COPY_RECIPE)[0] == 3);

    /* The next recipe has no white balance and no corrections: it gets those
       of the photo, not those of the recipe before it. Off gets them too. */
    develop_go(h, DEVELOP_LIST_VALUES + slot, 0);
    develop_ok(1);
    assert(h[GRKIT_HOST_DEVELOP / 4] == a && DEVELOP_FIELD(DEVELOP_BALANCE) == 7 && DEVELOP_FIELD(DEVELOP_PERIPHERAL) == 2);
    develop_go(h, DEVELOP_LIST_VALUES + slot, 0);
    develop_ok(2);
    assert(DEVELOP_FIELD(DEVELOP_BALANCE) == mode);
    develop_go(h, DEVELOP_LIST_VALUES + slot, 0);
    develop_ok(0);
    assert(h[GRKIT_HOST_DEVELOP / 4] == 1 && DEVELOP_FIELD(DEVELOP_VALUES) == DEVELOP_STANDARD);
    assert(DEVELOP_FIELD(DEVELOP_BALANCE) == 7 && DEVELOP_FIELD(DEVELOP_BALANCE_BA + mode) == 0);
    assert(DEVELOP_FIELD(DEVELOP_PERIPHERAL) == 2 && develop_word(h, DEVELOP_COPY_RECIPE)[0] == 1);

    /* The preview of a highlighted recipe keeps nothing of the one before it,
       and MENU gives back the development before the list. */
    const u32 grain = DEVELOP_COPY(GRKIT_CORE_GRAIN);
    develop_go(h, DEVELOP_LIST_VALUES + slot, 0);
    menu_develop_choose(list, 2);
    assert(DEVELOP_FIELD(DEVELOP_VALUES) == type && DEVELOP_FIELD(DEVELOP_BALANCE) == mode);
    menu_develop_choose(list, 1);
    assert(h[GRKIT_HOST_DEVELOP / 4] == a && DEVELOP_FIELD(DEVELOP_BALANCE) == 7 && DEVELOP_COPY(GRKIT_CORE_GRAIN) == 1);
    assert(menu_develop_restored() == 0);
    assert(h[GRKIT_HOST_DEVELOP / 4] == 1 && DEVELOP_FIELD(DEVELOP_VALUES) == DEVELOP_STANDARD);
    assert(DEVELOP_FIELD(DEVELOP_BALANCE) == 7 && DEVELOP_FIELD(DEVELOP_PERIPHERAL) == 2);
    assert(DEVELOP_COPY(GRKIT_CORE_GRAIN) == grain && develop_word(h, DEVELOP_COPY_RECIPE)[0] == 1);
    /* MENU keeps the type of the recipe before, and a white balance that the
       user changed after a recipe is no recipe and not Off. */
    develop_go(h, DEVELOP_LIST_VALUES + slot, 0);
    develop_ok(2);
    develop_go(h, DEVELOP_LIST_VALUES + slot, 0);
    menu_develop_choose(list, 1);
    assert(menu_develop_restored() == 0 && DEVELOP_FIELD(DEVELOP_VALUES) == type && DEVELOP_FIELD(DEVELOP_BALANCE) == mode);
    /* A native type may have filled the gamma table, so the look of the
       recipe composes its curves again. */
    h[GRKIT_HOST_GAMMA_KEY / 4] = 0x1234567U;
    menu_develop_choose(list, 2);
    assert(h[GRKIT_HOST_GAMMA_KEY / 4] == 0);
    menu_develop_choose(list, 1);
#ifdef DEVELOP_PREVIEW_AGAIN
    /* The preview after MENU waits until the list is open again, so that a
       second MENU finds the list. */
    develop_word(h, DEVELOP_COPY_TOP)[0] = DEVELOP_TEST_TOP;
    DEVELOP_FIELD(DEVELOP_PREVIEW_AGAIN) = 1;
    assert(develop_list_next(h, list, DEVELOP_TEST_TOP) == DEVELOP_TEST_TOP && !DEVELOP_FIELD(DEVELOP_PREVIEW_AGAIN));
    develop_list_previews = 0;
    menu_develop_opened(list);
    menu_develop_opened(list);
    assert(develop_list_previews == 1 && !DEVELOP_FIELD(DEVELOP_PREVIEW_AGAIN));
#endif
    DEVELOP_FIELD(DEVELOP_BALANCE) = 3;
    develop_go(h, DEVELOP_LIST_VALUES + slot, 0);
    assert(develop_list_current(h) == 0 && develop_list_rows(h) == 5);
    WORD(list, CONTROLLER_ID) = 0;
    develop_copy_running = 0;
}

/* The rows of Film Look set the effect of the development at each highlighted
   row, and not that of the shooting settings. MENU gives the effect before
   the list back with the native restore, Fn opens the parameter page of an
   effect, and Off gives back the Image Control before the effect. */
static void the_development_list_sets_a_film_look(void)
{
    volatile u32 *h = test_header;
    const u32 a = TEST_OBJECTS, slot = 4, list = TEST_OBJECTS + 0x2c00, page = TEST_OBJECTS + 0x2e00;
    reset();
    install_page(slot, "Film Look", 0, 0, GRKIT_CORE_TONE, 19);
    h[GRKIT_HOST_CAPABILITIES / 4] |= GRKIT_CORE_TONE_BIT;
    h[GRKIT_HOST_SERVICES / 4] = TEST_SERVICES;
    h[GRKIT_HOST_RECORDS / 4] = a;
    h[GRKIT_HOST_COUNT / 4] = 2;
    h[GRKIT_HOST_ACTIVE / 4] = 0;
    h[GRKIT_HOST_DEVELOP / 4] = 1;
    develop_guard = develop_model_state = develop_copy_running = 1;
    develop_copy_start(h, (volatile u32 *)settings_memory);
    DEVELOP_FIELD(DEVELOP_CATEGORY) = 0;
    DEVELOP_FIELD(DEVELOP_VALUES) = 7;
    develop_pushes = 0;
    WORD(list, CONTROLLER_ID) = DEVELOP_TONE_LIST;
    WORD(page, CONTROLLER_ID) = DEVELOP_PARAMETER_PAGE;
    DEVELOP_FIELD(DEVELOP_VALUES) = 7;
    develop_word(h, DEVELOP_COPY_LIST)[0] = DEVELOP_LIST_VALUES + slot;
    menu_develop_opened(list);
    assert(develop_list_rows(h) == 3 && develop_list_current(h) == 0 && menu_develop_fn_answer(list) == 0);
    menu_develop_choose(list, 2);
    assert(h[GRKIT_HOST_DEVELOP / 4] == a + GRKIT_RECORD_SIZE && h[GRKIT_HOST_ACTIVE / 4] == 0);
    assert(DEVELOP_FIELD(DEVELOP_VALUES) == DEVELOP_STANDARD && develop_list_current(h) == 2);
    assert(menu_develop_restored() == 0 && h[GRKIT_HOST_DEVELOP / 4] == 1 && DEVELOP_FIELD(DEVELOP_VALUES) == 7);
    develop_word(h, DEVELOP_COPY_CANCEL)[0] = 0;

    develop_pushes = 0;
    menu_develop_choose(list, 1);
    develop_ok(1);
    assert(h[GRKIT_HOST_DEVELOP / 4] == a && !develop_pushes);
    develop_word(h, DEVELOP_COPY_LIST)[0] = DEVELOP_LIST_VALUES + slot;
    assert(menu_develop_fn_answer(list) == 1);
    assert(develop_list_next(h, list, DEVELOP_PARAMETER_PAGE) == DEVELOP_PARAMETER_PAGE);
    assert(develop_list_next(h, page, DEVELOP_TONE_LIST) == DEVELOP_TONE_LIST);
    assert(develop_shows(DEVELOP_LIST_VALUES + slot, 1));
    menu_develop_choose(list, 0);
    assert(h[GRKIT_HOST_DEVELOP / 4] == 1 && DEVELOP_FIELD(DEVELOP_VALUES) == 7);

    /* The Image Control list has the effects after its native rows. Off gives
       back the type before the list opened, not one that the highlight
       passed on its way to an effect. */
    develop_word(h, DEVELOP_COPY_LIST)[0] = DEVELOP_LIST_OFF;
    develop_word(h, DEVELOP_COPY_TYPES)[0] = 12;
    menu_develop_opened(list);
    assert(menu_develop_current_answer(list, 0) == DEVELOP_NONE && menu_develop_current_answer(list, 12) == 0);
    assert(menu_develop_value_answer(FW_DEVELOP_MODEL, 11) == DEVELOP_NONE && menu_develop_fn_answer(list) == DEVELOP_NONE);
    menu_develop_choose(list, 11);
    DEVELOP_FIELD(DEVELOP_VALUES) = 12;
    assert(h[GRKIT_HOST_DEVELOP / 4] == 1);
    menu_develop_choose(list, 13);
    assert(menu_develop_category_answer(FW_DEVELOP_MODEL, 13) == 0 && menu_develop_value_answer(FW_DEVELOP_MODEL, 13) == DEVELOP_STANDARD);
    assert(h[GRKIT_HOST_DEVELOP / 4] == a + GRKIT_RECORD_SIZE && menu_develop_fn_answer(list) == 1);
    assert(menu_develop_current_answer(list, 13) == 1 && menu_develop_current_answer(list, 0) == 0);
    develop_word(h, DEVELOP_COPY_LIST)[0] = DEVELOP_LIST_VALUES + slot;
    assert(develop_list_current(h) == 2);
    menu_develop_choose(list, 0);
    assert(h[GRKIT_HOST_DEVELOP / 4] == 1 && DEVELOP_FIELD(DEVELOP_VALUES) == 7);
    WORD(list, CONTROLLER_ID) = WORD(page, CONTROLLER_ID) = 0;
    develop_guard = develop_model_state = develop_copy_running = 0;
}
#endif

/* A choice page without an Off row shows its Off icon on row 0, as Grain
   shows its struck symbol. An Off row keeps the core Off icon, and the
   root keeps tile 0 while the setting is Off. */
static void choice_off_row_shows_the_page_off_icon(void)
{
    install_group_pages();
    volatile u32 *h=test_header;
    u32 page=TEST_PAGE+7*TEST_PAGE_SIZE,off=page+0x3e0;
    install_page(7,"Grain",grain_names,3,15,7);
    settings_memory[SETTINGS_ENTRY(15)+1]=0;
    PAGE_WORD(page,0)=48; PAGE_WORD(page,PAGE_FLAGS)=0; PAGE_WORD(page,44)=off;
    PAGE_WORD(off,0)=16; PAGE_WORD(off,4)=1; PAGE_WORD(off,8)=0xffffffffU; PAGE_WORD(off,12)=9;
    h[GRKIT_HOST_MENU_LEVEL/4]=MENU_MODULE;
    assert(menu_page(h,7)==&choice_module);
    assert(choice_icon(h,0)==GRKIT_ICON_MODULE_TILE(7+9) && choice_icon(h,1)==GRKIT_ICON_MODULE_TILE(8));
    PAGE_WORD(page,PAGE_FLAGS)=CHOICE_OFF_ROW;
    assert(choice_icon(h,0)==GRKIT_ICON_OFF);
    PAGE_WORD(page,44)=0;
    PAGE_WORD(page,PAGE_FLAGS)=0;
    assert(choice_icon(h,0)==GRKIT_ICON_MODULE_TILE(7));
    PAGE_WORD(page,44)=off;
    h[GRKIT_HOST_MENU_LEVEL/4]=MENU_ROOT;
    assert(choice_icon(h,0)==GRKIT_ICON_MODULE_TILE(7));
    settings_memory[SETTINGS_ENTRY(15)+1]=2;
    assert(choice_icon(h,0)==GRKIT_ICON_MODULE_TILE(9));
}

/* OK on a child opens the values of its first setting. OK on a value sets
   it and closes ADJ, as on a choice page; MENU returns to the child's row
   of the group without a change. */
static void group_ok_opens_each_child_and_returns_to_its_row(void)
{
    install_group_pages();
    volatile u32 *h = test_header;
    menu_start(h);
    h[GRKIT_HOST_MENU_CURSOR / 4] = root_row(h, GUIDES_MODULE);
    /* On the ADJ root, a group names itself before its value, as a choice
       page does: Off while no child is on. */
    assert(same(current_module(h)->summary(h), "Guides: Off"));
    assert(!confirm_selection(h));
    assert(group_settings_row(h) && h[GRKIT_HOST_MENU_CURSOR / 4] == 0);
    assert(!current_module(h)->checked(h, 0) && !current_module(h)->checked(h, 1));
    u32 changes = h[GRKIT_HOST_STATE_CHANGES / 4];
    assert(!confirm_selection(h));
    assert(h[GRKIT_HOST_STATE_CHANGES / 4] == changes);
    assert(h[GRKIT_HOST_MENU_LEVEL / 4] == MENU_MODULE && h[GRKIT_HOST_MODULE / 4] == 5);
    assert(current_module(h) == &child_module && count(h) == 2);
    assert(h[GRKIT_HOST_MENU_CURSOR / 4] == 0);
    assert(same(current_module(h)->title(h), "First"));
    assert(same(current_module(h)->label(h, 0), "Off") && same(current_module(h)->label(h, 1), "On"));
    assert(current_module(h)->checked(h, 0) && !current_module(h)->checked(h, 1));
    /* Up and Down keep a child open: menu_normalize finds its group. */
    h[GRKIT_HOST_MENU_CURSOR / 4] = 1;
    menu_normalize(h);
    assert(h[GRKIT_HOST_MENU_LEVEL / 4] == MENU_MODULE && h[GRKIT_HOST_MODULE / 4] == 5);
    assert(menu_back(h));
    assert(h[GRKIT_HOST_STATE_CHANGES / 4] == changes);
    assert(group_settings_row(h) && h[GRKIT_HOST_MENU_CURSOR / 4] == 0);
    /* The second child: OK on On sets it and returns to the child's row of
       the group (confirm_returns); an ADJ press would close ADJ. */
    h[GRKIT_HOST_MENU_CURSOR / 4] = 1;
    assert(!confirm_selection(h));
    assert(h[GRKIT_HOST_MODULE / 4] == 6 && same(current_module(h)->title(h), "Second"));
    h[GRKIT_HOST_MENU_CURSOR / 4] = 1;
    h[GRKIT_HOST_MENU_EVENTS / 4] = 2;
    h[GRKIT_HOST_MENU_EVENT_RING / 4] = EV_ADJ_PRESS;
    assert(!confirm_returns(h, 0x1000));
    h[GRKIT_HOST_MENU_EVENT_RING / 4] = 0;
    assert(confirm_returns(h, 0x1000));
    assert(confirm_selection(h));
    assert(h[GRKIT_HOST_STATE_CHANGES / 4] == changes + 1);
    assert(settings_memory[SETTINGS_ENTRY(16) + 1] == 1 && settings_memory[SETTINGS_ENTRY(0) + 1] == 0);
    assert(menu_back(h));
    assert(group_settings_row(h) && h[GRKIT_HOST_MENU_CURSOR / 4] == 1);
    assert(menu_back(h));
    assert(h[GRKIT_HOST_MENU_LEVEL / 4] == MENU_ROOT && h[GRKIT_HOST_MENU_CURSOR / 4] == root_row(h, GUIDES_MODULE));
    assert(!confirm_returns(h, 0x1000));
    h[GRKIT_HOST_MENU_EVENTS / 4] = 0;
    /* The next ADJ opens on the row of the group. */
    menu_reopen(h);
    assert(h[GRKIT_HOST_MENU_LEVEL / 4] == MENU_ROOT && h[GRKIT_HOST_MENU_CURSOR / 4] == root_row(h, GUIDES_MODULE));
    /* The value of the group: the titles of the children that are on. */
    assert(same(current_module(h)->summary(h), "Guides: Second"));
    assert(same(group_value_text(h), "Second"));
    settings_memory[SETTINGS_ENTRY(0) + 1] = 1;
    assert(same(current_module(h)->summary(h), "Guides: First/Second"));
    assert(same(group_value_text(h), "First/Second"));
    /* A half press on the group list changes nothing. Fn on a child row
       opens that child's settings. */
    menu_open(h, GUIDES_MODULE);
    h[GRKIT_HOST_MENU_CURSOR / 4] = 1;
    changes = h[GRKIT_HOST_STATE_CHANGES / 4];
    exit_commit(h);
    assert(h[GRKIT_HOST_STATE_CHANGES / 4] == changes);
    assert(settings_target(h, TEST_OBJECTS) == 6);
    /* Fn on the open child also opens its settings, and the settings page
       returns to the child. */
    assert(!confirm_selection(h));
    assert(settings_target(h, TEST_OBJECTS) == 6);
    settings_start(h, 6);
    assert(settings_rows(h) == 2);
    menu_settings_controller(ADJ_CONTROLLER);
    menu_return_page(h, 1);
    assert(h[GRKIT_HOST_MENU_LEVEL / 4] == MENU_MODULE && h[GRKIT_HOST_MODULE / 4] == 6);
    assert(h[GRKIT_HOST_MENU_CURSOR / 4] == 1);
    /* The ADJ dial press closes the group list without opening a child. */
    menu_open(h, GUIDES_MODULE);
    h[GRKIT_HOST_MENU_EVENTS / 4] = 2;
    h[GRKIT_HOST_MENU_EVENT_RING / 4] = EV_ADJ_PRESS;
    assert(confirm_selection(h));
    assert(h[GRKIT_HOST_MODULE / 4] == GUIDES_MODULE && h[GRKIT_HOST_STATE_CHANGES / 4] == changes);
    h[GRKIT_HOST_MENU_EVENT_RING / 4] = 0;
    assert(menu_back(h));
    assert(h[GRKIT_HOST_MENU_LEVEL / 4] == MENU_ROOT);
}

static void group_pages_open_children_and_return_without_committing(void)
{
    install_group_pages();
    volatile u32 *h = test_header, *menu = services_word(h, SERVICES_MENU), *block = settings_block(h);
    manage_adj_refresh(h);
    assert(manage_adj_count(h) == 3 && listed_page(h, 2) == GUIDES_MODULE);
    assert(!(visible_modules(h) & ((1U << 5) | (1U << 6))));
    menu_start(h);
    h[GRKIT_HOST_MENU_CURSOR / 4] = root_row(h, GUIDES_MODULE);
    assert(current_module(h)->icon(h, 0) == GUIDE_TILE(0));
    menu_confirm(h);
    assert(group_settings_row(h) && count(h) == 2);
    assert(same(current_module(h)->label(h, 0), "First") && same(current_module(h)->label(h, 1), "Second"));
    assert(current_module(h)->icon(h, 0) == GUIDE_TILE(1) && current_module(h)->icon(h, 1) == GUIDE_TILE(2));
    /* A navigation group has no setting to preview, but other layers still
       paint on the ADJ canvas and retain the current controller. */
    h[GRKIT_HOST_FRAME_RATIO / 4] = 0;
    h[GRKIT_HOST_MODULE_LAYERS / 4 + 1] = 0xffffffffU;
    frame_preview_set(h, TEST_OBJECTS, 0);
    assert(!h[GRKIT_HOST_MODULE_PREVIEW / 4] && h[GRKIT_HOST_FRAME_PREVIEW / 4] == 1);
    assert(h[GRKIT_HOST_FRAME_PREVIEW_ADJ / 4] == TEST_OBJECTS);
    h[GRKIT_HOST_MODULE_LAYERS / 4 + 1] = 0;

    h[GRKIT_HOST_MENU_CURSOR / 4] = 1;
    assert(settings_target(h, TEST_OBJECTS) == 6);
    exit_commit(h);
    assert(settings_memory[2 + 16 * 3 + 1] == 0 && settings_memory[2 + 17 * 3 + 1] == 1);
    settings_start(h, 6);
    assert(settings_rows(h) == 2 && same(settings_page(h)[0].label(h), "Enable"));
    assert(menu_settings_apply(2, 0, 1) && settings_memory[2 + 17 * 3 + 1] == 2);
    assert(settings_memory[2 + 16 * 3 + 1] == 0);
    menu_settings_controller(ADJ_CONTROLLER);
    menu_reopen(h);
    menu_return_page(h, 1);
    assert(h[GRKIT_HOST_MENU_LEVEL / 4] == MENU_MODULE && h[GRKIT_HOST_MENU_CURSOR / 4] == 1);
    assert(menu_back(h) && h[GRKIT_HOST_MENU_LEVEL / 4] == MENU_ROOT);

    menu[MENU_ROWS_COUNT / 4] = 1;
    menu_row(h, 0)[MENU_ROW_KIND / 4] = MENU_ROW_LISTED;
    menu_row(h, 0)[MENU_ROW_MODULE / 4] = 2;
    object_memory[(0x800 + MENU_ROW_LABEL_VIEW) / 4] = 0x5a000030;
    object_memory[(0x800 + MENU_ROW_VALUE_VIEW) / 4] = 0x5a000031;
    menu_row_fill(0, TEST_OBJECTS + 0x800);
    /* The row of a group shows the children that are on: none, so Off. */
    {
        const u16 *value;
        (void)menu_page(h, GUIDES_MODULE);
        value = group_value_text(h);
        u32 length = 0;
        while (value[length]) ++length;
        assert(same(value, "Off"));
        assert(menu_row(h, 0)[MENU_ROW_VALUE_TEXT_AT / 4] == ((length + 1) | 0x100));
    }
    assert(menu_settings_controller(MENU_ROW_TARGET) == SETTINGS_SUBMENU);
    assert(settings_rows(h) == 3 && same(listed_label(h, 0), "Enable"));
    assert(same(listed_label(h, 1), "First") && same(listed_label(h, 2), "Second"));
    for (u32 row = 1; row <= 2; ++row) {
        assert(block[SUBMENU_KIND_CONTROLLERS / 4 + row] == MENU_GROUP_TARGET + row);
        assert(menu_settings_controller(MENU_GROUP_TARGET + row) == SETTINGS_SUBMENU);
        assert((h[GRKIT_HOST_SETTINGS / 4] & 0xffffU) == 5 + row);
        assert(h[GRKIT_HOST_SETTINGS / 4] & SETTINGS_PARENT);
        assert(settings_rows(h) == 2);
        assert(menu_settings_controller(settings_pages[1]) == settings_pages[1]);
        assert(menu_settings_apply(0, 0, 1));
        assert(menu_settings_controller(SETTINGS_SUBMENU) == SETTINGS_SUBMENU);
        assert((h[GRKIT_HOST_SETTINGS / 4] & 0xffffU) == 5 + row);
        assert(h[GRKIT_HOST_SETTINGS / 4] & SETTINGS_PARENT);
        /* The firmware remembers the shared submenu as the return target.
           Unlike the value-page return above, MENU comes from the submenu
           itself: child -> parent, then parent -> the top-level MENU. */
        assert(menu[MENU_ROWS_CURRENT / 4] == SETTINGS_SUBMENU);
        assert(menu_settings_controller(SETTINGS_SUBMENU) == SETTINGS_SUBMENU);
        assert(h[GRKIT_HOST_SETTINGS / 4] == LISTED_PAGE + 1 && settings_rows(h) == 3);
    }
    assert(menu_settings_controller(SETTINGS_SUBMENU) == MENU_RETURN_CONTROLLER);
    assert(!h[GRKIT_HOST_SETTINGS / 4]);
    assert(menu[MENU_ROWS_CURRENT / 4] == MENU_RETURN_CONTROLLER);
    /* Targets that return directly to MENU still unwind the child first. */
    assert(menu_settings_controller(MENU_ROW_TARGET) == SETTINGS_SUBMENU);
    assert(menu_settings_controller(MENU_GROUP_TARGET + 1) == SETTINGS_SUBMENU);
    assert(menu_settings_controller(MENU_RETURN_CONTROLLER) == SETTINGS_SUBMENU);
    assert(h[GRKIT_HOST_SETTINGS / 4] == LISTED_PAGE + 1);
    assert(menu_settings_controller(MENU_RETURN_CONTROLLER) == MENU_RETURN_CONTROLLER);
    assert(!h[GRKIT_HOST_SETTINGS / 4]);
}

/* BaseController::Back marks the source before queuing ChangeController.
   Completion runs after Start, and invalidates the source's return target.
   For a self transition, that source is also the newly opened parent. */
static u32 native_settings_back(u32 controller)
{
    u32 target = MENU_OBJECT_WORD(controller, SETTINGS_RETURN_TARGET);
    assert(target != 0x10000000U);
    MENU_OBJECT_BYTE(controller, SETTINGS_BACK_PENDING) = 1;
    target = menu_settings_transition(controller, target, 0);
    if (MENU_OBJECT_BYTE(controller, SETTINGS_BACK_PENDING))
        MENU_OBJECT_WORD(controller, SETTINGS_RETURN_TARGET) = 0x10000000U;
    MENU_OBJECT_BYTE(controller, SETTINGS_BACK_PENDING) = 0;
    return target;
}

static void group_back_keeps_the_shared_native_parent_return_target(void)
{
    install_group_pages();
    volatile u32 *h = test_header, *menu = services_word(h, SERVICES_MENU);
    const u32 controller = TEST_OBJECTS + 0x3000;
    menu[MENU_ROWS_COUNT / 4] = 1;
    menu_row(h, 0)[MENU_ROW_KIND / 4] = MENU_ROW_LISTED;
    menu_row(h, 0)[MENU_ROW_MODULE / 4] = 2;
    for (u32 child = 1; child <= 2; ++child) {
        assert(menu_settings_transition(controller, MENU_ROW_TARGET, 0) == SETTINGS_SUBMENU);
        MENU_OBJECT_WORD(controller, SETTINGS_RETURN_TARGET) = MENU_RETURN_CONTROLLER;
        assert(menu_settings_transition(controller, MENU_GROUP_TARGET + child, 0) == SETTINGS_SUBMENU);
        assert(!MENU_OBJECT_BYTE(controller, SETTINGS_BACK_PENDING));
        /* A native forward self transition stores its own id as the child
           return target. Also cover a direct MENU return from the child. */
        MENU_OBJECT_WORD(controller, SETTINGS_RETURN_TARGET) = child == 1 ? SETTINGS_SUBMENU : MENU_RETURN_CONTROLLER;
        assert(native_settings_back(controller) == SETTINGS_SUBMENU);
        assert(h[GRKIT_HOST_SETTINGS / 4] == LISTED_PAGE + 1);
        assert(MENU_OBJECT_WORD(controller, SETTINGS_RETURN_TARGET) == MENU_RETURN_CONTROLLER);
        assert(native_settings_back(controller) == MENU_RETURN_CONTROLLER);
        assert(!h[GRKIT_HOST_SETTINGS / 4]);
        assert(MENU_OBJECT_WORD(controller, SETTINGS_RETURN_TARGET) == 0x10000000U);
    }
    /* A value page returning to a child keeps the parent marker, but must
       still release that value controller's native Back target. */
    assert(menu_settings_transition(controller, MENU_ROW_TARGET, 0) == SETTINGS_SUBMENU);
    assert(menu_settings_transition(controller, MENU_GROUP_TARGET + 1, 0) == SETTINGS_SUBMENU);
    assert(menu_settings_transition(controller, settings_pages[1], 0) == settings_pages[1]);
    MENU_OBJECT_WORD(controller, SETTINGS_RETURN_TARGET) = SETTINGS_SUBMENU;
    assert(native_settings_back(controller) == SETTINGS_SUBMENU);
    assert(h[GRKIT_HOST_SETTINGS / 4] & SETTINGS_PARENT);
    assert(MENU_OBJECT_WORD(controller, SETTINGS_RETURN_TARGET) == 0x10000000U);
    /* ADJ opens the same child without a MENU parent. Its return is native. */
    settings_start(h, 5);
    menu[MENU_ROWS_CURRENT / 4] = SETTINGS_SUBMENU;
    MENU_OBJECT_WORD(controller, SETTINGS_RETURN_TARGET) = ADJ_CONTROLLER;
    assert(native_settings_back(controller) == ADJ_CONTROLLER);
    assert(MENU_OBJECT_WORD(controller, SETTINGS_RETURN_TARGET) == 0x10000000U);
}

/* The MENU page of Recipes (runtime/menu_recipes.h): Enable, Options,
   Recipes, whose value page lists the recipes and shows the page of the
   recipe that OK chooses, then Save Settings. */
static void the_recipes_menu_page_chooses_a_recipe_then_an_action(void)
{
    install_menu_pages();
    volatile u32 *h = test_header, *menu = services_word(h, SERVICES_MENU), *block = settings_block(h);
    volatile u32 *state = menu + MENU_ROWS_PAGE_STATE / 4;
    const u32 buffer = TEST_OBJECTS + 0x200U, controller = TEST_OBJECTS + 0x800U;
    install_page(4, "Recipes", 0, 0, GRKIT_CORE_RECIPE, 19);
    h[GRKIT_HOST_CAPABILITIES / 4] |= GRKIT_CORE_RECIPE_BIT;
    h[GRKIT_HOST_ACTIVE / 4] = 0;
    h[GRKIT_HOST_GRAIN / 4] = 3;
    /* The own page without a canvas shows no box. */
    MENU_OBJECT_WORD(controller, ADJ_CANVAS) = 0;
    header_recipe(0, "Far Away", RECIPE_USED | RECIPE_HIDDEN | RECIPE_LOOK_OFF | RECIPE_GRAIN | 4U << RECIPE_GRAIN_LEVEL_SHIFT);
    header_recipe(1, "Street", RECIPE_USED | RECIPE_LOOK_OFF | RECIPE_GRAIN);
    header_recipe(2, "Corner", RECIPE_USED | RECIPE_LOOK_OFF | RECIPE_GRAIN | 2U << RECIPE_GRAIN_LEVEL_SHIFT);
    /* A recipe that is off stays for the site: no list of the camera has it. */
    header_recipe(3, "Archive", RECIPE_USED | RECIPE_LOOK_OFF);
    h[GRKIT_HOST_RECIPES / 4 + 3 * GRKIT_RECIPE_WORDS + RECIPE_MODULE_WORD] = RECIPE_OFF;
    menu[MENU_ROWS_LISTED / 4] = 0;
    menu[MENU_ROWS_PAGE / 4] = 4;
    /* The Options row shows as the manifest declares it (options = true). */
    settings_open(h, LISTED_PAGE, 0);
    assert(settings_rows(h) == 3 && same(listed_label(h, 1), "Recipes"));
    menu[MENU_ROWS_CURRENT / 4] = SETTINGS_SUBMENU;
    *page_at(TEST_PAGE + 4 * TEST_PAGE_SIZE + PAGE_FLAGS) |= CHOICE_OPTIONS;
    *state = 7;
    assert(menu_settings_controller(SETTINGS_SUBMENU) == SETTINGS_SUBMENU);
    /* A start of the settings page clears the state of the value page. */
    assert(!*state);
    const Setting *page = settings_page(h);
    assert(settings_rows(h) == 5 && same(listed_label(h, 1), "Options") && same(listed_label(h, 2), "Order"));
    assert(same(listed_label(h, 3), "Recipes"));
    assert(same(listed_label(h, 4), "Save Settings") && same(listed_text(h, 4, 0), "3/40"));
    /* Options: each recipe, on while ADJ shows it. OK turns it on or off. */
    assert(options_count(h) == 3 && option_off(h, 0) && !option_off(h, 1));
    assert(same(option_label(h, 1), "Street"));
    listed_set(h, 1, 0);
    assert(recipe_shown(h, 0));
    listed_set(h, 1, 0);
    assert(!recipe_shown(h, 0));
    menu[MENU_ROWS_STAY / 4] = 0;
    /* Order lists each recipe after its place. Street goes to the first
       place with its name, and back: the recipe that is off keeps its
       slot. */
    assert(listed_values(h, 2) == 3 && same(listed_text(h, 2, 0), "1. Far Away") && !listed_text(h, 2, listed_get(h, 2))[0]);
    assert(order_select(h, 0, 1) && same(order_title(h), "Street") && same(listed_text(h, 2, 2), "3"));
    assert(order_select(h, 0, 0) && *state == 0 + 1 && same(listed_text(h, 2, 0), "1. Street"));
    assert(same(listed_text(h, 2, 1), "2. Far Away") && !recipe_shown(h, 1) && recipe_shown(h, 0));
    assert(same(order_title(h), "Recipes Order"));
    assert(order_select(h, 0, 0) && order_select(h, 0, 1) && same(listed_text(h, 2, 1), "2. Street"));
    assert(recipe_entries(h) == 3 && recipe_count(h) == 4 && !recipe_shown(h, 0));
    *state = 0;
    /* Save Settings keeps the cursor on its row when the page shows again
       after the keyboard: a save can add the Order row before it. */
    ui_word(h, UI_KEYBOARD)[0] = 0;
    assert(save_row_select(h, 0, 0) == KEYBOARD_CONTROLLER && recipe_entries(h) == 4);
    assert(menu[MENU_ROWS_MOVED / 4] == MENU_MOVED_SETTING + 1);
    /* A host pointer does not fit the services word: no callback here. */
    ui_word(h, UI_KEYBOARD_DONE)[0] = 0;
    ui_word(h, UI_KEYBOARD)[0] = 0;
    assert(menu_settings_controller(SETTINGS_SUBMENU) == SETTINGS_SUBMENU);
    assert(menu[MENU_ROWS_BACK_ROW / 4] == 4 + 1 && !menu[MENU_ROWS_MOVED / 4]);
    menu[MENU_ROWS_BACK_ROW / 4] = 0;
    recipe_delete(h, 3);
    assert(recipe_entries(h) == 3 && recipe_count(h) == 4);
    /* Order and Recipes show on own value pages; Save acts at OK. */
    for (u32 row = 0; row < 5; ++row) {
        u32 flags = settings_flags(h, page, row);
        assert(!!(flags & SETTING_OWN_PAGE) == (row == 2 || row == 3));
        assert(settings_long(h, page, row) == (row == 1 || row == 2 || row == 3));
        assert(!!(flags & SETTING_ACTION) == (row == 4));
    }
    assert(listed_setting(h, 0) == 0 && listed_setting(h, 1) == 0 && listed_setting(h, 2) == &order_setting);
    assert(menu_settings_row_controller(settings_pages[0], 4) == MENU_ACTION_TARGET + 4);
    assert(block[SUBMENU_KIND_CONTROLLERS / 4 + 3] == settings_pages[3]);
    /* Mode Dial (runtime/menu_dial.h), a row of GRKit Settings: the row
       shows no value, and its list has no mark. The values of U1 have U1 as
       the title: Save Current Settings, On, and Off, with the mark and the
       cursor on On. No recipe is a value. */
    settings_open(h, CORE_PAGE, 0);
    u32 d = 0;
    while (d < settings_rows(h) && core_row_setting(h, d) != dial_menu_setting()) ++d;
    assert(d < settings_rows(h) && d < SETTINGS_BORROWED);
    const Setting *dial = core_row_setting(h, d), *row = core_page_settings + d;
    assert(same(row->label(h), "Mode Dial") && settings_long(h, core_page_settings, d));
    assert(row->get(h) == DIAL_NO_MARK && same(row->value_text(h, row->get(h)), ""));
    assert(row->values(h) == DIAL_ROWS && !dial->title(h));
    assert(dial->select(h, 0, DIAL_ROW_U(1)) && *state == (DIAL_PAGE_SHOWN | DIAL_ROW_U(1)));
    assert(row->values(h) == 3 && same(row->value_text(h, 0), "On"));
    assert(same(row->value_text(h, 1), "Off"));
    assert(same(row->value_text(h, 2), "Save Current Settings") && same(row->value_text(h, 3), ""));
    assert(menu_settings_current(0, 0, d) == 2 && menu_settings_current(1, 0, d) == 1);
    assert(menu_settings_current(2, 0, d) == 1);
    menu[MENU_ROWS_CURRENT / 4] = settings_pages[d];
    assert(settings_text(h, 0, settings_row_texts[d]) == (u32)services_word(h, SERVICES_MENU + MENU_ROWS_PAGE_TEXTS) + 1U);
    assert(same(dial->title(h), "U1"));
    menu[MENU_ROWS_CURRENT / 4] = SETTINGS_SUBMENU;
    /* A half-press confirms the value under the cursor with the native set,
       which sets nothing, and on Save Current Settings saves nothing. OK
       sets a value and returns to the list. */
    assert(menu_settings_apply(DIAL_VALUE_OFF, 0, d) && dial_value(h, 1) == GRKIT_DIAL_VALUE_ON);
    assert(menu_settings_apply(dial_save_value(h, 1), 0, d) && !slot_saves && !dial_has_set(h, 1));
    assert(!h[GRKIT_HOST_DIAL_SET_CHANGES / 4]);
    assert(dial->select(h, 0, DIAL_VALUE_OFF) && *state == DIAL_ROW_U(1) + 1U);
    assert(same(row->value_text(h, DIAL_ROW_U(1)), "U1: Off"));
    assert(h[GRKIT_HOST_DIAL_SET_CHANGES / 4] == 1);
    /* The page checks the slots as it opens: U1, whose slot the person
       saved since with another name, loses its snapshot and keeps Off. */
    dial_loaded = 1;
    memcpy(record_memory + TEST_NAME(1), "Old", 4);
    record_memory[TEST_REGIST(1)] = 1;
    dial_set(h, 1)[GRKIT_DIAL_SET_COUNT] = 1;
    dial_slot_record(h, 1)[GRKIT_DIAL_SLOT_NAME] = dial_name_hash(TEST_RECORD + TEST_NAME(1));
    assert(dial->select(h, 0, DIAL_ROW_U(1)) && row->values(h) == 4 && same(row->value_text(h, DIAL_VALUE_SNAPSHOT), "Old"));
    memcpy(record_memory + TEST_NAME(1), "Mine", 5);
    assert(menu_settings_controller(settings_pages[d]) == settings_pages[d]);
    assert(!dial_has_set(h, 1) && !dial_slot_record(h, 1)[GRKIT_DIAL_SLOT_NAME] && row->values(h) == 3);
    assert(dial_value(h, 1) == GRKIT_DIAL_VALUE_OFF && !slot_saves && !slot_names);
    assert(dial->select(h, 0, DIAL_VALUE_ON) && dial_value(h, 1) == GRKIT_DIAL_VALUE_ON);
    *state = 0;
    settings_open(h, LISTED_PAGE, 0);
    const Setting *recipes = listed_setting(h, 3);
    /* The list has Off, then each recipe, also one that ADJ does not show.
       Without an entry that the settings match, the row shows no value, the
       page has no mark, and the cursor is on the first recipe. */
    assert(listed_values(h, 3) == 4 && same(listed_text(h, 3, 0), "Default"));
    assert(same(listed_text(h, 3, 1), "Far Away") && same(listed_text(h, 3, 3), "Corner"));
    assert(listed_get(h, 3) == RECIPE_NONE && same(listed_text(h, 3, listed_get(h, 3)), ""));
    assert(recipes->cursor(h) == 1 && !recipes->title(h));
    /* Grain 2 matches Corner: the row shows it, and the list has the mark
       and the cursor on it. */
    h[GRKIT_HOST_GRAIN / 4] = 2;
    assert(listed_get(h, 3) == 3 && recipes->cursor(h) == 3 && same(listed_text(h, 3, 3), "Corner"));
    assert(menu_settings_current(3, 0, 3) == 2 && menu_settings_current(2, 0, 3) == 1);
    /* MENU lists the recipes that ADJ does not show, so its mark can be on
       one of them, while ADJ names the first recipe that it shows. */
    volatile u32 *far = h + GRKIT_HOST_RECIPES / 4;
    far[0] = (far[0] & ~(7U << RECIPE_GRAIN_LEVEL_SHIFT)) | 2U << RECIPE_GRAIN_LEVEL_SHIFT;
    assert(listed_get(h, 3) == 1 && recipes->cursor(h) == 1 && same(recipe_menu_value(h), "Far Away"));
    assert(recipe_current(h) == 2);
    far[0] = (far[0] & ~(7U << RECIPE_GRAIN_LEVEL_SHIFT)) | 4U << RECIPE_GRAIN_LEVEL_SHIFT;
    assert(listed_get(h, 3) == 3);
    /* MENU on the list returns to the page as MENU does. */
    assert(!recipes->select(h, 0, SETTING_BACK) && !recipes->select(h, 0, 4));
    /* OK on Street shows its page: its name, Apply, View, Update, Rename,
       and Delete, the cursor on Apply and no mark. */
    assert(recipes->select(h, 0, 2));
    assert(*state == (RECIPE_PAGE_SHOWN | 1U) && same(recipes->title(h), "Street"));
    assert(listed_values(h, 3) == 5 && same(listed_text(h, 3, 0), "Apply") && same(listed_text(h, 3, 1), "View"));
    assert(same(listed_text(h, 3, 2), "Update") && same(listed_text(h, 3, 3), "Rename") && same(listed_text(h, 3, 4), "Delete"));
    assert(recipes->cursor(h) == 0 && recipes->get(h) == RECIPE_NONE);
    menu[MENU_ROWS_CURRENT / 4] = settings_pages[3];
    assert(settings_text(h, 0, settings_row_texts[3]) == (u32)services_word(h, SERVICES_MENU + MENU_ROWS_PAGE_TEXTS) + 1U);
    menu[MENU_ROWS_CURRENT / 4] = SETTINGS_SUBMENU;
    /* View opens the camera information page, as About GRKit does, and the
       page keeps its settings while the information page shows. Its title
       is the name of the recipe, and the live view paints the settings of
       Street: Film Look Off (Grain Off is no item). The return to the page
       ends the View, with the cursor on View. */
    const u32 settings = h[GRKIT_HOST_SETTINGS / 4];
    controller_changes = 0;
    assert(recipes->select(h, 0, 1));
    assert(controller_changes == 1 && controller_to == INFO_CONTROLLER);
    assert(*state == (RECIPE_PAGE_SHOWN | RECIPE_PAGE_VIEWED | 1U) && menu[MENU_ROWS_ABOUT / 4] == MENU_ABOUT_RECIPE);
    assert(services_word(h, SERVICES_DETAILS + DETAIL_COUNT)[0] == 1);
    assert(menu_settings_controller(INFO_CONTROLLER) == INFO_CONTROLLER && h[GRKIT_HOST_SETTINGS / 4] == settings);
    assert(menu_text_override(0x5a000000, INFO_TITLE_TEXT) ==
           ((u32)services_word(h, SERVICES_MENU + MENU_ROWS_ABOUT_TEXTS) | 1U));
    menu_info_fill(TEST_OBJECTS + 0xc00);
    assert(services_word(h, SERVICES_DETAILS + DETAIL_VIEW_CONTROLLER)[0] == TEST_OBJECTS + 0xc00);
    assert(menu_settings_controller(settings_pages[3]) == settings_pages[3]);
    assert(!menu[MENU_ROWS_ABOUT / 4] && !services_word(h, SERVICES_DETAILS + DETAIL_VIEW_CONTROLLER)[0]);
    assert(recipes->cursor(h) == RECIPE_ACTION_VIEW && listed_values(h, 3) == 5 && same(recipes->title(h), "Street"));
    /* MENU returns to the list with the cursor on Corner, which the
       settings match: the camera shows the mark only on the row where the
       cursor starts. Without a match, the cursor is on Street. */
    assert(recipes->select(h, 0, SETTING_BACK));
    assert(*state == 2 && listed_get(h, 3) == 3 && recipes->cursor(h) == 3 && menu_settings_current(3, 0, 3) == 2);
    h[GRKIT_HOST_GRAIN / 4] = 3;
    assert(listed_get(h, 3) == RECIPE_NONE && recipes->cursor(h) == 2 && same(listed_text(h, 3, 2), "Street"));
    h[GRKIT_HOST_GRAIN / 4] = 2;
    /* Rename: the return from the keyboard names the recipe after an OK,
       keeps the name after MENU, and the page shows the new name. The
       change from the keyboard calls the callback (ui_keyboard_change); a
       host pointer does not fit the services word, so the test calls it. */
    assert(recipes->select(h, 0, 2));
    ui_word(h, UI_KEYBOARD)[0] = UI_KEYBOARD_ARMED;
    assert(menu_keyboard_text_in(0, buffer));
    for (u32 i = 0; i < sizeof "Night"; ++i) BYTE(buffer, i) = (u8)"Night"[i];
    assert(menu_keyboard_text_out(0, buffer));
    recipe_menu_renamed(1);
    assert(same(recipes->title(h), "Night"));
    ui_word(h, UI_KEYBOARD_RESULT)[0] = 0;
    recipe_menu_renamed(1);
    assert(same(recipes->title(h), "Night") && *state == (RECIPE_PAGE_SHOWN | 1U));
    ui_word(h, UI_KEYBOARD)[0] = UI_KEYBOARD_ARMED;
    ui_keyboard_change(h, KEYBOARD_CONTROLLER);
    assert(ui_keyboard_borrowed(h));
    ui_keyboard_change(h, settings_pages[3]);
    assert(!ui_keyboard_borrowed(h));
    /* The page keeps the settings while the keyboard that it opened shows. */
    ui_word(h, UI_KEYBOARD)[0] = UI_KEYBOARD_ARMED;
    assert(menu_settings_controller(KEYBOARD_CONTROLLER) == KEYBOARD_CONTROLLER);
    assert(h[GRKIT_HOST_SETTINGS / 4] == LISTED_PAGE + 1);
    ui_word(h, UI_KEYBOARD)[0] = 0;
    menu[MENU_ROWS_CURRENT / 4] = SETTINGS_SUBMENU;
    /* Apply applies the recipe and returns to the Recipes page, whose row
       shows it and has the cursor. */
    assert(recipes->select(h, 0, 0));
    assert(h[GRKIT_HOST_GRAIN / 4] == 0 && recipe_undo_count(h) == 1 && !*state);
    assert(menu[MENU_ROWS_MOVED / 4] == MENU_MOVED_SETTING);
    assert(menu_settings_controller(SETTINGS_SUBMENU) == SETTINGS_SUBMENU);
    assert(menu[MENU_ROWS_BACK_ROW / 4] == 3 + 1 && !menu[MENU_ROWS_MOVED / 4]);
    menu[MENU_ROWS_BACK_ROW / 4] = 0;
    assert(listed_get(h, 3) == 2 && same(listed_text(h, 3, listed_get(h, 3)), "Night"));
    /* Update writes the current settings into the recipe and returns to the
       Recipes page, whose row shows it. The name and the place stay, and
       the loader saves the recipes. */
    volatile u32 *night = h + GRKIT_HOST_RECIPES / 4 + GRKIT_RECIPE_WORDS;
    const u32 recipe_changes = h[GRKIT_HOST_RECIPE_CHANGES / 4], night_id = *recipe_id_at(h, 1);
    h[GRKIT_HOST_GRAIN / 4] = 3;
    night[0] |= RECIPE_HIDDEN;
    assert(listed_get(h, 3) == RECIPE_NONE);
    /* Update asks first, as Delete does. */
    assert(recipes->select(h, 0, 2) && recipes->select(h, controller, RECIPE_ACTION_UPDATE));
    assert(same((const u16 *)recipe_text_at(h, RECIPE_BOX_AT), "Overwrite Night?"));
    recipe_menu_updated(0, 1);
    assert(*state == (RECIPE_PAGE_SHOWN | 1U) && RECIPE_GRAIN_LEVEL(night[0]) == 0);
    recipe_menu_updated(1, 1);
    assert(!*state && RECIPE_GRAIN_LEVEL(night[0]) == 3 && *recipe_id_at(h, 1) == night_id);
    assert(menu[MENU_ROWS_MOVED / 4] == MENU_MOVED_SETTING);
    menu[MENU_ROWS_MOVED / 4] = 0;
    assert(night[0] & RECIPE_HIDDEN);
    night[0] &= ~RECIPE_HIDDEN;
    assert(h[GRKIT_HOST_RECIPE_CHANGES / 4] == recipe_changes + 1 && recipe_undo_count(h) == 1);
    assert(listed_get(h, 3) == 2 && same(listed_text(h, 3, 2), "Night") && recipe_entries(h) == 3);
    /* Delete asks first: Cancel keeps the recipe, and Execute returns to
       the list with the cursor on the recipe after it. */
    assert(recipes->select(h, 0, 2) && recipes->select(h, controller, 4));
    recipe_menu_deleted(0, 1);
    assert(recipe_entries(h) == 3 && *state == (RECIPE_PAGE_SHOWN | 1U));
    recipe_menu_deleted(1, 1);
    assert(recipe_entries(h) == 2 && *state == 2 && recipes->cursor(h) == 2 && same(listed_text(h, 3, 2), "Corner"));
    /* With 1 recipe left, the Order row goes: the page returns to the
       Recipes page with the cursor on Recipes, as after the last recipe. */
    assert(recipes->select(h, 0, 2) && recipes->select(h, controller, 4));
    recipe_menu_deleted(1, 1);
    assert(recipe_entries(h) == 1 && !*state && menu[MENU_ROWS_MOVED / 4] == MENU_MOVED_SETTING);
    menu[MENU_ROWS_MOVED / 4] = 0;
    /* After the last recipe, the Recipes page has Enable, Recipes, and Save
       Settings. */
    assert(recipes->select(h, 0, 1) && recipes->select(h, controller, 4));
    recipe_menu_deleted(1, 0);
    assert(!recipe_entries(h) && !*state && recipe_count(h) == 1 && menu[MENU_ROWS_MOVED / 4] == MENU_MOVED_SETTING);
    menu[MENU_ROWS_MOVED / 4] = 0;
    settings_open(h, LISTED_PAGE, 0);
    assert(settings_rows(h) == 3 && same(listed_label(h, 1), "Recipes") && same(listed_label(h, 2), "Save Settings"));
    assert(settings_flags(h, listed_settings, 2) == SETTING_ACTION);
    /* Recipes lists only Off, with the cursor on it. OK on Off applies it
       with an undo step and returns to the Recipes page, as Apply does. */
    recipes = listed_setting(h, 1);
    assert(listed_values(h, 1) == 1 && same(listed_text(h, 1, 0), "Default") && recipes->cursor(h) == 0);
    const u32 undo = recipe_undo_count(h), sets = native_sets_count;
    assert(recipes->select(h, 0, 0));
    assert(recipe_undo_count(h) == undo + 1 && native_sets_count > sets && !*state);
    menu[MENU_ROWS_CURRENT / 4] = SETTINGS_SUBMENU;
}

/* Apply in MENU shows the messages of ADJ: the reason of a recipe that
   cannot apply, whose page then stays, or each setting that it left out. */
static void the_recipes_menu_page_tells_what_apply_left_out(void)
{
    install_menu_pages();
    volatile u32 *h = test_header, *menu = services_word(h, SERVICES_MENU);
    volatile u32 *state = menu + MENU_ROWS_PAGE_STATE / 4;
    const u32 controller = TEST_OBJECTS + 0x800U;
    install_page(4, "Recipes", 0, 0, GRKIT_CORE_RECIPE, 19);
    h[GRKIT_HOST_CAPABILITIES / 4] = (h[GRKIT_HOST_CAPABILITIES / 4] | GRKIT_CORE_RECIPE_BIT | GRKIT_CORE_TONE_BIT) & ~GRKIT_CORE_GRAIN_BIT;
    h[GRKIT_HOST_ACTIVE / 4] = 0;
    h[GRKIT_HOST_COUNT / 4] = 0;
    /* The own page without a canvas shows no box. */
    MENU_OBJECT_WORD(controller, ADJ_CANVAS) = 0;
    header_recipe(0, "Gone", RECIPE_USED | RECIPE_LOOK_EFFECT | 5U << RECIPE_CODE_SHIFT);
    header_recipe(1, "Grainy", RECIPE_USED | RECIPE_LOOK_OFF | RECIPE_GRAIN | 2U << RECIPE_GRAIN_LEVEL_SHIFT);
    menu[MENU_ROWS_LISTED / 4] = 0;
    menu[MENU_ROWS_PAGE / 4] = 4;
    settings_open(h, LISTED_PAGE, 0);
    u32 row = 0;
    while (!same(listed_label(h, row), "Recipes")) ++row;
    const Setting *recipes = listed_setting(h, row);
    menu[MENU_ROWS_CURRENT / 4] = SETTINGS_SUBMENU;
    assert(recipes->select(h, controller, 1) && recipes->select(h, controller, RECIPE_ACTION_APPLY));
    assert(same((const u16 *)recipe_text_at(h, RECIPE_BOX_AT), "Effect not installed"));
    assert(*state == (RECIPE_PAGE_SHOWN | 0U) && !recipe_undo_count(h));
    assert(recipes->select(h, controller, SETTING_BACK) && recipes->select(h, controller, 2));
    assert(recipes->select(h, controller, RECIPE_ACTION_APPLY));
    assert(same((const u16 *)recipe_text_at(h, RECIPE_BOX_AT), "Grain needs the Grain module"));
    /* It changed no setting, so there is nothing to undo. */
    assert(!*state && !recipe_undo_count(h) && menu[MENU_ROWS_MOVED / 4] == MENU_MOVED_SETTING);
}

/* A camera whose MENU has another controller ID, as GR IV: the parent page
   returns to the controller that the submenu holds, not to the one of GR III,
   which is another screen there. */
static void group_back_returns_to_the_menu_of_the_camera(void)
{
    install_group_pages();
    volatile u32 *h = test_header, *menu = services_word(h, SERVICES_MENU);
    const u32 controller = TEST_OBJECTS + 0x3000, top = 0x2000e00U;
    menu[MENU_ROWS_COUNT / 4] = 1;
    menu_row(h, 0)[MENU_ROW_KIND / 4] = MENU_ROW_LISTED;
    menu_row(h, 0)[MENU_ROW_MODULE / 4] = 2;
    assert(menu_settings_transition(controller, MENU_ROW_TARGET, 0) == SETTINGS_SUBMENU);
    MENU_OBJECT_WORD(controller, SETTINGS_RETURN_TARGET) = top;
    assert(menu_return(h) == MENU_RETURN_CONTROLLER);
    /* The change to the child notes the controller. */
    assert(menu_settings_transition(controller, MENU_GROUP_TARGET + 1, 0) == SETTINGS_SUBMENU);
    assert(menu_return(h) == top);
    MENU_OBJECT_WORD(controller, SETTINGS_RETURN_TARGET) = SETTINGS_SUBMENU;
    /* The child's OK left its own row in the saved cursor of the shared
       submenu: the return puts the cursor back on the row of the child. */
    MENU_OBJECT_BYTE(controller, SUBMENU_CURSOR_SLOT) = 3;
    MENU_OBJECT_HALF(controller, SUBMENU_CURSORS + 6) = 0;
    assert(native_settings_back(controller) == SETTINGS_SUBMENU);
    assert(h[GRKIT_HOST_SETTINGS / 4] == LISTED_PAGE + 1);
    assert(services_word(h, SERVICES_MENU + MENU_ROWS_BACK_ROW)[0] == 2);
    /* The draw calls the value method of row 0 first, which writes it. */
    object_memory[ROW_VALUE_VIEW / 4] = 0x5a000040;
    menu_settings_value_0(controller, TEST_OBJECTS);
    assert(MENU_OBJECT_HALF(controller, SUBMENU_CURSORS + 6) == 1);
    assert(!services_word(h, SERVICES_MENU + MENU_ROWS_BACK_ROW)[0]);
    assert(MENU_OBJECT_WORD(controller, SETTINGS_RETURN_TARGET) == top);
    assert(native_settings_back(controller) == top);
    assert(!h[GRKIT_HOST_SETTINGS / 4]);
}

/* The MENU page of Framing: Enable, then Aspect Ratio, the page setting,
   with a value for each row of the target. Nine values are more than a
   native value page holds, so the row lists them on a long value page. Its
   value n is the ratio of row n, and the stored ratio is the value of its
   row. A page of a module before ABI 2.7 names only the first 8 ratios: the
   later ones have no row. */
static void the_framing_menu_page_lists_each_ratio_on_a_long_value_page(void)
{
    install_menu_pages();
    volatile u32 *h = test_header, *menu = services_word(test_header, SERVICES_MENU);
    const u32 framing = TEST_PAGE + TEST_PAGE_SIZE;
    menu[MENU_ROWS_LISTED / 4] = 1;
    menu[MENU_ROWS_PAGE / 4] = 1;
    settings_open(h, LISTED_PAGE, 0);
    assert(menu_settings_controller(SETTINGS_SUBMENU) == SETTINGS_SUBMENU);
    const Setting *page = settings_page(h);
    assert(page == listed_settings && settings_rows(h) == 2);
    assert(same(page[0].label(h), "Enable") && same(page[1].label(h), "Framing"));
    assert(page[1].values(h) == ROW_COUNT && ROW_COUNT > SETTING_VALUES);
    assert(settings_long(h, page, 1) && settings_values(h, page, 1) == ROW_COUNT);
    for (u32 row = 0; row < ROW_COUNT; ++row) {
        assert(same(page[1].value_text(h, row), ratio_names[ratio_rows[row]]));
        page[1].set(h, row);
        assert(h[GRKIT_HOST_FRAME_RATIO / 4] == ratio_rows[row] && page[1].get(h) == row);
    }
    for (u32 value = 1; value < GRKIT_CORE_ASPECT_VALUES; ++value) {
        h[GRKIT_HOST_FRAME_RATIO / 4] = value;
        assert(ratio_rows[page[1].get(h)] == value);
    }
    /* A page with the 8 rows of a module before ABI 2.7: 3:4 has no row, and
       a stored 3:4 shows no row as its own. */
    *page_at(framing + PAGE_ROWS) = 8;
    assert(page[1].values(h) == ROW_COUNT - 1);
    for (u32 row = 0; row < ROW_COUNT - 1; ++row) {
        page[1].set(h, row);
        u32 value = h[GRKIT_HOST_FRAME_RATIO / 4];
        assert(value < 8 && same(page[1].value_text(h, row), ratio_names[value]));
    }
    h[GRKIT_HOST_FRAME_RATIO / 4] = 8;
    assert(page[1].get(h) == 0);
    *page_at(framing + PAGE_ROWS) = GRKIT_CORE_ASPECT_VALUES;
}
static void the_guides_menu_page_lists_enable_options_and_settings(void)
{
    install_menu_pages();
    static const u32 pages[] = SETTINGS_PAGES;
    static const u16 row_texts[] = SETTINGS_ROW_TEXTS;
    volatile u32 *h = test_header, *block = settings_block(test_header), *menu = services_word(test_header, SERVICES_MENU);
    const u32 guides = TEST_PAGE + 2 * TEST_PAGE_SIZE, view = TEST_OBJECTS + 0x2c00, kind = 0x21c;
    const Setting *page;
    /* The page of Guides has six rows: Enable, Options, then the four
       settings of the module. */
    menu[MENU_ROWS_LISTED / 4] = 2;
    menu[MENU_ROWS_PAGE / 4] = 2;
    settings_open(h, LISTED_PAGE, 0);
    /* The page shows: the change to the borrowed submenu. */
    assert(menu_settings_controller(SETTINGS_SUBMENU) == SETTINGS_SUBMENU);
    page = settings_page(h);
    assert(page == listed_settings && settings_rows(h) == SETTINGS_LABEL_ROWS);
    assert(same(page[0].label(h), "Enable") && same(page[1].label(h), "Options"));
    assert(same(page[2].label(h), "Style") && same(page[3].label(h), "Color"));
    assert(same(page[4].label(h), "Opacity") && same(page[5].label(h), "Hide with DISP"));
    /* Without options, the page has five rows. */
    *page_at(guides + PAGE_FLAGS) &= ~CHOICE_OPTIONS;
    assert(listed_rows(h) == 5 && same(page[1].label(h), "Style"));
    *page_at(guides + PAGE_FLAGS) |= CHOICE_OPTIONS;
    /* The entry has room for the controllers and kinds of five rows. The
       last row keeps its label in the entry, and its value method after
       it. */
    for (u32 i = 0; i < SETTINGS_LABEL_ROWS - 1; ++i) assert(block[SUBMENU_KIND_CONTROLLERS / 4 + i] == pages[i]);
    assert(((volatile u16 *)((volatile u8 *)block + SUBMENU_KIND_LABELS))[SETTINGS_LABEL_ROWS - 1] == row_texts[SETTINGS_LABEL_ROWS - 1]);
    assert(block[SUBMENU_KIND_VALUES / 4 + 2 * (SETTINGS_LABEL_ROWS - 1)] == (u32)(unsigned long)menu_settings_value_5);
    assert(block[SUBMENU_KIND_ROW_KINDS / 4] == kind);
    /* The value method of the last row shows its value. */
    object_memory[ROW_VALUE_VIEW / 4] = view + 5;
    view_calls = 0;
    menu_settings_value_5(0, TEST_OBJECTS);
    assert(block[SETTINGS_VIEWS / 4 + 5 * 3] == view + 5 && view_called(FW_ROW_VALUE));
    assert(menu_text_override(view + 5, SETTINGS_TITLE_TEXT) == ((u32)(block + SETTINGS_VIEWS / 4 + 5 * 3 + 1) | 1U));
    /* OK on the last row opens the value page of SETTINGS_ALIAS for the
       last row: its title, its values, and its setting. */
    assert(menu_settings_row_controller(kind, SETTINGS_LABEL_ROWS - 1) == pages[SETTINGS_ALIAS]);
    assert(menu_settings_controller(pages[SETTINGS_ALIAS]) == pages[SETTINGS_ALIAS]);
    assert(h[GRKIT_HOST_SETTINGS / 4] >> SETTINGS_OPEN_ROW == SETTINGS_LABEL_ROWS - 1);
    assert(menu_settings_count(0, 0, SETTINGS_ALIAS) == 3);
    /* A value page shows at most the rows that each SelectMenu has views for. */
    assert(settings_memory[2 + 17 * 3 + 2] == 2);
    settings_memory[2 + 17 * 3 + 2] = SELECT_MENU_ROWS + 9;
    assert(menu_settings_count(0, 0, SETTINGS_ALIAS) == SELECT_MENU_ROWS + 1);
#if defined(FW_CHECK_ITEM) && defined(FW_MENU_TABS)
    {
        /* A long value page shows on the own radio page: the factory builds
           it once with the rows of the constructor, then appends a radio
           row view for each value, so the page shows every value. */
        volatile u32 *check = services_word(h, SERVICES_CHECK);
        const u32 values = SELECT_MENU_ROWS + 9;
        assert(menu_settings_controller(pages[SETTINGS_ALIAS]) == pages[SETTINGS_ALIAS]);
        assert(check[CHECK_ID / 4] == pages[SETTINGS_ALIAS] && !check[CHECK_RADIO / 4]);
        MENU_OBJECT_BYTE(TEST_CHECK_KINDS, 0) = 0x15;
        view_calls = 0;
        assert(menu_check_controller(0, pages[SETTINGS_ALIAS]) == TEST_CHECK_PAGE);
        assert(check[CHECK_RADIO / 4] == TEST_CHECK_PAGE && !check[CHECK_PAGE / 4] && !check[CHECK_BUILD / 4]);
        assert(MENU_OBJECT_BYTE(TEST_CHECK_KINDS, 0) == 0x15 && check[CHECK_RADIO_TYPE / 4] == 0x15);
        int at = view_index(FW_LIST_INIT);
        assert(at >= 0 && view_args[at + 1][0] == TEST_CHECK_PAGE + 0x100);
        assert(view_args[at + 1][2] == values - 3 && view_args[at + 1][3] == 50);
        assert(menu_settings_count(0, 0, SETTINGS_ALIAS) == values + 1);
        /* The next open reuses the page and its rows. */
        view_calls = 0;
        assert(menu_check_controller(0, pages[SETTINGS_ALIAS]) == TEST_CHECK_PAGE && !view_calls);
        /* A short page gets the native controller again. */
        settings_memory[2 + 17 * 3 + 2] = 2;
        assert(menu_settings_controller(pages[SETTINGS_ALIAS]) == pages[SETTINGS_ALIAS] && !check[CHECK_ID / 4]);
        assert(menu_check_controller(0, pages[SETTINGS_ALIAS]) == 0);
        check[CHECK_RADIO / 4] = 0;
        check[CHECK_LISTS / 4 + 2 * CHECK_PAGE_RADIO] = check[CHECK_LISTS / 4 + 2 * CHECK_PAGE_RADIO + 1] = 0;
    }
#endif
    settings_memory[2 + 17 * 3 + 2] = 2;
    assert(menu_text_override(view, row_texts[SETTINGS_ALIAS]) ==
           ((u32)(block + SETTINGS_LABELS / 4 + SETTINGS_LABEL_ROWS * 2) | 1U));
    assert(menu_settings_apply(1, 0, SETTINGS_ALIAS) == 1 && settings_memory[2 + 17 * 3 + 1] == 1);
    assert(menu_settings_current(1, 0, SETTINGS_ALIAS) == 2 && menu_settings_current(0, 0, SETTINGS_ALIAS) == 1);
    settings_memory[2 + 17 * 3 + 1] = 0;
    /* The return to the page ends it, and the page reads its rows again. */
    assert(menu_settings_controller(SETTINGS_SUBMENU) == SETTINGS_SUBMENU);
    assert(!(h[GRKIT_HOST_SETTINGS / 4] & SETTINGS_OPEN_ROWS) && settings_rows(h) == SETTINGS_LABEL_ROWS);
}
/* A module page has up to GRM_SETTING_ROWS settings rows, more than the
   entry has room for: a later row reads its own setting, and OK on it opens
   the value page of SETTINGS_ALIAS for that row. */
static void a_module_page_shows_nine_settings_rows(void)
{
    install_menu_pages();
    static const u32 pages[] = SETTINGS_PAGES;
    volatile u32 *h = test_header;
    const u32 guides = TEST_PAGE + 2 * TEST_PAGE_SIZE, rows = *page_at(guides + PAGE_SETTING_LIST), list = guides + 0x100;
    const Setting *page;
    /* Rows 4 to 8 repeat the four rows of Guides; the last row is Hide with DISP. */
    for (u32 r = 0; r < GRM_SETTING_ROWS; ++r)
        for (u32 w = 0; w < 16; w += 4) *page_at(list + r * 16 + w) = *page_at(rows + (r == GRM_SETTING_ROWS - 1 ? 3 : r & 3) * 16 + w);
    *page_at(guides + PAGE_SETTING_ROWS) = GRM_SETTING_ROWS;
    *page_at(guides + PAGE_SETTING_LIST) = list;
    settings_start(h, 2);
    page = settings_page(h);
    assert(page == choice_settings && settings_rows(h) == GRM_SETTING_ROWS);
    assert(same(page[5].label(h), "Color") && same(page[GRM_SETTING_ROWS - 1].label(h), "Hide with DISP"));
    page[GRM_SETTING_ROWS - 1].set(h, 1);
    assert(settings_memory[2 + 17 * 3 + 1] == 1 && page[3].get(h) == 1);
    assert(menu_settings_row_controller(0x21c, GRM_SETTING_ROWS - 1) == pages[SETTINGS_ALIAS]);
    assert(h[GRKIT_HOST_SETTINGS / 4] >> SETTINGS_OPEN_ROW == GRM_SETTING_ROWS - 1);
    settings_memory[2 + 17 * 3 + 1] = 0;
    menu_settings_controller(ADJ_CONTROLLER);
    /* In MENU, Enable and Options take the place of the page setting. */
    services_word(h, SERVICES_MENU)[MENU_ROWS_LISTED / 4] = 2;
    services_word(h, SERVICES_MENU)[MENU_ROWS_PAGE / 4] = 2;
    settings_open(h, LISTED_PAGE, 0);
    page = settings_page(h);
    assert(page == listed_settings && listed_rows(h) == SETTING_ROWS);
    assert(same(page[2].label(h), "Color") && same(page[SETTING_ROWS - 1].label(h), "Hide with DISP"));
    page[SETTING_ROWS - 1].set(h, 1);
    assert(settings_memory[2 + 17 * 3 + 1] == 1);
    assert(menu_settings_row_controller(0x21c, SETTING_ROWS - 1) == pages[SETTINGS_ALIAS]);
    settings_memory[2 + 17 * 3 + 1] = 0;
    menu_settings_controller(ADJ_CONTROLLER);
    *page_at(guides + PAGE_SETTING_ROWS) = 4;
    *page_at(guides + PAGE_SETTING_LIST) = rows;
}

static void the_options_page_toggles_its_values(void)
{
    static const u32 pages[] = SETTINGS_PAGES;
    static const u16 row_texts[] = SETTINGS_ROW_TEXTS;
    volatile u32 *h = test_header, *menu = services_word(test_header, SERVICES_MENU);
    const u32 view = TEST_OBJECTS + 0x2c00;
    /* The options page lists the guide styles but Off. Its title names
       the module; MENU reads Back; OK keeps the native word in English
       and reads Toggle in Chinese. */
    assert(menu_settings_controller(pages[1]) == pages[1] && !menu[MENU_ROWS_STAY_ROW / 4]);
    assert(menu_settings_count(0, 0, 1) == 6);
    assert(menu_text_override(view, row_texts[1]) ==
           ((u32)services_word(h, SERVICES_MENU + MENU_ROWS_PAGE_TEXTS) | 1U));
    assert(same((const u16 *)services_word(h, SERVICES_MENU + MENU_ROWS_PAGE_TITLE), "Guides Options"));
    assert(!menu_text_override(view, SELECT_GUIDE_OK_TEXT));
    assert(menu_text_override(view, SELECT_GUIDE_BACK_TEXT) ==
           ((u32)services_word(h, SERVICES_MENU + MENU_ROWS_PAGE_TEXTS + 16) | 1U));
    test_language = 1;
    assert(menu_text_override(view, SELECT_GUIDE_OK_TEXT) ==
           ((u32)services_word(h, SERVICES_MENU + MENU_ROWS_PAGE_TEXTS + 8) | 1U));
    menu_text_override(view, row_texts[1]);
    assert(((const u16 *)services_word(h, SERVICES_MENU + MENU_ROWS_PAGE_TITLE))[6] == text(h, TEXT_OPTIONS)[0]);
    /* Korean puts a space between the words, as English does. */
    test_language = 4;
    menu_text_override(view, row_texts[1]);
    assert(((const u16 *)services_word(h, SERVICES_MENU + MENU_ROWS_PAGE_TITLE))[6] == ' ');
    assert(((const u16 *)services_word(h, SERVICES_MENU + MENU_ROWS_PAGE_TITLE))[7] == text(h, TEXT_OPTIONS)[0]);
    test_language = 0;
    /* Each option keeps the view and the text of its row. */
    for (u32 k = 0; k < 5; ++k) {
        object_memory[(0x100 + k * 0x40 + ROW_TEXT_VIEW) / 4] = view + 0x10 + k;
        row_text_fitted = 0;
        assert(menu_settings_draw(TEST_OBJECTS + 0x100 + k * 0x40, k, 1) == 1);
        assert(row_text_fitted == view + 0x10 + k);
        assert(menu_text_override(view + 0x10 + k, SETTINGS_TITLE_TEXT) ==
               ((u32)(value_entry(h, k) + MENU_VALUE_TEXT_AT / 4) | 1U));
    }
    assert(same((const u16 *)(value_entry(h, 1) + MENU_VALUE_TEXT / 4), "Center"));
    /* OK turns Center off: the bit of its value in CORE.ROWS of Guides,
       the text of its row, and the page stays with the cursor on it. */
    assert(menu_settings_apply(1, 0, 1) == 1);
    assert(settings_memory[2 + 11 * 3 + 1] == 1U << 2);
    assert(same((const u16 *)(value_entry(h, 1) + MENU_VALUE_TEXT / 4), "Center (Off)"));
    /* Korean writes Off as English does: a space and ASCII parentheses. */
    test_language = 4;
    {
        const u16 *korean = option_text(h, 1), *off = text(h, TEXT_OFF);
        assert(korean[6] == ' ' && korean[7] == '(' && korean[8] == off[0] && korean[9] == off[1]);
        assert(!off[2] && korean[10] == ')' && !korean[11]);
    }
    test_language = 0;
    assert(same(option_text(h, 1), "Center (Off)"));
    assert(menu[MENU_ROWS_STAY / 4] && menu[MENU_ROWS_STAY_ROW / 4] == 1);
    assert(menu_settings_current(1, 0, 1) == 2 && menu_settings_current(0, 0, 1) == 1);
    assert(menu_settings_controller(pages[1]) == 0 && !menu[MENU_ROWS_STAY / 4]);
    assert(menu_settings_apply(1, 0, 1) == 1 && !settings_memory[2 + 11 * 3 + 1]);
    assert(same((const u16 *)(value_entry(h, 1) + MENU_VALUE_TEXT / 4), "Center"));
    menu_settings_controller(pages[1]);
    assert(menu_settings_controller(SETTINGS_SUBMENU) == SETTINGS_SUBMENU);
}

#if defined(FW_CHECK_ITEM) && defined(FW_MENU_TABS)
static void the_options_page_shows_checkboxes(void)
{
    static const u32 pages[] = SETTINGS_PAGES;
    volatile u32 *h = test_header;
    const u32 view = 0x5a000000;
    /* The options page shows a checkbox on each option. The return to
       the settings page keeps the checkbox page for it, so the cursor
       finds its row. */
    volatile u32 *check = services_word(h, SERVICES_CHECK);
    const u32 rows = TEST_OBJECTS + 0x2000;
    assert(check[CHECK_ID / 4] == pages[1]);
    /* The factory gives the native controller to any other id. */
    assert(menu_check_controller(0, pages[2]) == 0 && menu_check_controller(0, 0) == 0);
    /* The first open builds the checkbox page once, with checkbox
       rows; the next open reuses it. */
    view_calls = 0;
    assert(menu_check_controller(0, pages[1]) == TEST_CHECK_PAGE);
    assert(view_index(FW_ALLOCATE) == 0 && view_args[0][0] == SELECT_MENU_SIZE);
    assert(view_index(FW_SELECT_MENU_NEW) == 1 && view_index(FW_LIST_INIT) == 2);
    for (u32 k = 0; k < 3; ++k) assert(MENU_OBJECT_BYTE(TEST_CHECK_KINDS, k) == CHECK_LINE_TYPE);
    assert(check[CHECK_PAGE / 4] == TEST_CHECK_PAGE && !check[CHECK_BUILD / 4]);
    view_calls = 0;
    assert(menu_check_controller(0, pages[1]) == TEST_CHECK_PAGE && !view_calls);
    /* Each open sets the title ID of the page again: own pages share one
       title ID, so the title measures the text of this page. */
    const u32 title = TEST_OBJECTS + 0x3c00U;
    MENU_OBJECT_WORD(TEST_CHECK_PAGE, SELECT_TITLE_STRING) = title;
    MENU_OBJECT_HALF(title, STRING_VIEW_TEXT) = 0x217;
    assert(menu_check_controller(0, pages[1]) == TEST_CHECK_PAGE);
    assert(view_calls == 2 && view_functions[0] == FW_STRING_VIEW_RESET && view_args[0][0] == title &&
           !view_args[0][1] && view_functions[1] == FW_STRING_VIEW_RESET && view_args[1][0] == title &&
           view_args[1][1] == 0x217 && !view_args[1][2]);
    MENU_OBJECT_WORD(TEST_CHECK_PAGE, SELECT_TITLE_STRING) = 0;
    MENU_OBJECT_HALF(title, STRING_VIEW_TEXT) = 0;
    /* A native list keeps its radio rows. */
    MENU_OBJECT_BYTE(TEST_CHECK_KINDS, 0) = 0x15;
    menu_check_lines(TEST_OBJECTS + 0x3400, TEST_CHECK_KINDS, 1, 50);
    assert(MENU_OBJECT_BYTE(TEST_CHECK_KINDS, 0) == 0x15);
    /* The radio dot shows on a native row, not on a checkbox row. */
    object_memory[(0x2000) / 4] = CHECK_LINE_VTABLE;
    object_memory[(0x2100) / 4] = 0;
    view_calls = 0;
    menu_check_dot(rows, 1);
    assert(!view_calls);
    menu_check_dot(rows + 0x100, 1);
    assert(view_index(FW_ROW_DOT) == 0 && view_args[0][0] == rows + 0x100);
    /* Each option row: the checkbox shows whether the option is on,
       and the text is its label without "(Off)". Center is off. */
    assert(menu_settings_controller(pages[1]) == pages[1]);
    assert(menu_settings_apply(1, 0, 1) == 1 && settings_memory[2 + 11 * 3 + 1] == 1U << 2);
    menu_settings_controller(pages[1]);
    for (u32 k = 0; k < 2; ++k) {
        const u32 row = rows + k * 0x100;
        object_memory[(row - TEST_OBJECTS) / 4] = CHECK_LINE_VTABLE;
        object_memory[(row - TEST_OBJECTS + CHECK_TEXT_VIEW) / 4] = view + 0x30 + k;
        view_calls = 0;
        assert(menu_settings_draw(row, k, 1) == 1);
        int at = view_index(FW_CHECK_ITEM);
        assert(at >= 0 && view_args[at][0] == row && view_args[at][3] == SETTINGS_TITLE_TEXT);
        assert(view_args[at][1] == (k == 1 ? CHECK_IMAGE_OFF : CHECK_IMAGE_ON));
        assert(view_args[at][2] == view_args[at][1]);
        assert(menu_text_override(view + 0x30 + k, SETTINGS_TITLE_TEXT) ==
               ((u32)(value_entry(h, k) + MENU_VALUE_TEXT_AT / 4) | 1U));
    }
    assert(same((const u16 *)(value_entry(h, 1) + MENU_VALUE_TEXT / 4), "Center"));
    /* A row past the values draws nothing. */
    view_calls = 0;
    assert(menu_settings_draw(rows, 9, 1) == 1 && !view_called(FW_CHECK_ITEM));
    assert(menu_settings_apply(1, 0, 1) == 1 && !settings_memory[2 + 11 * 3 + 1]);
    menu_settings_controller(pages[1]);
    object_memory[0x2000 / 4] = object_memory[0x2100 / 4] = 0;
    assert(menu_settings_controller(SETTINGS_SUBMENU) == SETTINGS_SUBMENU);
    assert(check[CHECK_ID / 4] == pages[1]);
    /* A page without options, and any page outside the settings
       page, get the native controller. */
    assert(menu_settings_controller(pages[2]) == pages[2] && !check[CHECK_ID / 4]);
    assert(menu_settings_controller(SETTINGS_SUBMENU) == SETTINGS_SUBMENU);
}

/* The firmware side of a controller change. The post calls
   menu_settings_controller; the change runs later: it stops the controller
   that the factory gives for the ID that leaves, then starts the one for
   the ID that comes. The firmware also gives each event to the controller
   of the current ID. The factory gives the own page (menu_check_controller)
   or a native controller, which the test only counts. */
static unsigned native_starts, native_stops, native_page_events;
static void change_runs(u32 from, u32 to)
{
    u32 controller = menu_check_controller(0, from);
    if (controller) menu_select_stop(controller);
    else ++native_stops;
    controller = menu_check_controller(0, to);
    if (controller) menu_select_start(controller, to, 0, 0);
    else ++native_starts;
}
static u32 kind_on(u32 id, u32 kind)
{
    const u16 event[4] = {(u16)kind};
    u32 controller = menu_check_controller(0, id);
    if (controller) return menu_select_event(controller, event);
    ++native_page_events;
    return 0;
}
static u32 event_on(u32 id) { return kind_on(id, 0x7777); }

/* An own value page stops when the camera leaves it, as for the keyboard.
   The post of the change ends CHECK_ID, but the change that runs after it
   stops the controller of the ID of the page, so that controller stays the
   own page until it stops. Until then, the page takes each event. A start
   after the stop registers the canvases of the page again, which a page
   that did not stop cannot. */
static void an_own_page_stops_when_the_camera_leaves_it(void)
{
    static const u32 pages[] = SETTINGS_PAGES;
    static const u16 name[] = {'N', 'e', 'g', 'a', 0};
    volatile u32 *h = test_header, *check = services_word(h, SERVICES_CHECK);
    volatile u32 *copy = check_word(h, CHECK_VTABLES + CHECK_PAGE_CHECKBOX * CHECK_VTABLE_SIZE);
    /* The options page of Guides shows on the own checkbox page, whose
       vtable copy has the Start, Stop, and event methods of GRKit. */
    for (u32 slot = 0; slot < SELECT_VTABLE_SLOTS; ++slot)
        MENU_OBJECT_WORD(TEST_SELECT_VTABLE, 4 * slot) = TEST_METHODS + 4 * slot;
    MENU_OBJECT_WORD(TEST_CHECK_PAGE, 0) = TEST_SELECT_VTABLE;
    check_override(h, CHECK_PAGE_CHECKBOX, TEST_CHECK_PAGE);
    assert(copy[0] == TEST_SELECT_VTABLE && copy[2] == TEST_METHODS);
    assert(copy[2 + SELECT_START_SLOT] == (u32)(uintptr_t)menu_select_start);
    assert(copy[2 + SELECT_STOP_SLOT] == (u32)(uintptr_t)menu_select_stop);
    assert(copy[2 + SELECT_EVENT_SLOT] == (u32)(uintptr_t)menu_select_event);
    assert(menu_settings_controller(pages[1]) == pages[1] && check[CHECK_ID / 4] == pages[1]);
    change_runs(SETTINGS_SUBMENU, pages[1]);
    assert(own_starts == 1 && own_registered && native_stops == 1);
    assert(check[CHECK_SHOWN / 4] == TEST_CHECK_PAGE && check[CHECK_SHOWN_ID / 4] == pages[1]);
    /* The page gives an event to its native method. */
    assert(!event_on(pages[1]) && own_events == 1);
    /* A half-press leaves the page also over a box: the native method gets
       its three events. The next OK is for the box. */
    ui_word(h, UI_MODE)[0] = UI_WAIT;
    ui_word(h, UI_PARENT)[0] = WORD(TEST_CHECK_PAGE, ADJ_CANVAS);
    assert(kind_on(pages[1], EV_OK_REQUEST) == 1 && own_events == 1);
    assert(!kind_on(pages[1], EV_HALF_PRESS) && !kind_on(pages[1], EV_CONFIRM) && !kind_on(pages[1], EV_OK_REQUEST));
    assert(own_events == 4 && kind_on(pages[1], EV_CONFIRM) == 1 && own_events == 4);
    ui_word(h, UI_MODE)[0] = UI_NONE;
    check_word(h, CHECK_EAT)[0] = 0;
    own_events = 1;
    /* Rename opens the keyboard: its post ends CHECK_ID. Until the change
       runs, the page takes each event. */
    assert(ui_keyboard_on(h, TEST_CHECK_PAGE, name, UI_KEYBOARD_SHORT, 0, 0));
    assert(controller_to == KEYBOARD_CONTROLLER);
    assert(menu_settings_controller(KEYBOARD_CONTROLLER) == KEYBOARD_CONTROLLER && !check[CHECK_ID / 4]);
    assert(event_on(pages[1]) == 1 && own_events == 1 && !native_page_events);
    /* The change stops the own page, not a native one. After that, the ID
       of the page gives the native controller. */
    change_runs(pages[1], KEYBOARD_CONTROLLER);
    assert(own_stops == 1 && !own_registered && native_stops == 1 && native_starts == 1);
    assert(!check[CHECK_SHOWN / 4] && !menu_check_controller(0, pages[1]));
    /* The keyboard returns to the page, which starts clean. */
    assert(menu_settings_controller(pages[1]) == pages[1]);
    change_runs(KEYBOARD_CONTROLLER, pages[1]);
    assert(own_starts == 2 && own_registered && native_stops == 2);
    assert(!event_on(pages[1]) && own_events == 2);
    /* A start of the same page again (settings_value_again) stops the page
       and then starts it. */
    assert(menu_settings_controller(pages[1]) == pages[1]);
    change_runs(pages[1], pages[1]);
    assert(own_stops == 2 && own_starts == 3 && own_registered);
    /* The return to the settings page stops it. */
    assert(menu_settings_controller(SETTINGS_SUBMENU) == SETTINGS_SUBMENU);
    change_runs(pages[1], SETTINGS_SUBMENU);
    assert(own_stops == 3 && !own_registered && !check[CHECK_SHOWN / 4]);
    MENU_OBJECT_WORD(TEST_CHECK_PAGE, 0) = 0;
}
#endif

static void reused_row_views_show_the_page_that_reuses_them(void)
{
    static const u32 pages[] = SETTINGS_PAGES;
    volatile u32 *block = settings_block(test_header);
    const u32 view = 0x5a000000;
    /* The native rows reuse their views, so a view that showed an option
       shows the text of the page that reuses it: a row value of the
       settings page, and a value of the Style page. */
    object_memory[ROW_VALUE_VIEW / 4] = view + 0x10;
    menu_settings_value_2(0, TEST_OBJECTS);
    assert(menu_text_override(view + 0x10, SETTINGS_TITLE_TEXT) == ((u32)(block + SETTINGS_VIEWS / 4 + 2 * 3 + 1) | 1U));
    assert(menu_settings_controller(pages[2]) == pages[2]);
    object_memory[(0x100 + ROW_TEXT_VIEW) / 4] = view + 0x10;
    assert(menu_settings_draw(TEST_OBJECTS + 0x100, 0, 2) == 1);
    assert(menu_text_override(view + 0x10, SETTINGS_TITLE_TEXT) ==
           ((u32)(block + SETTINGS_VIEWS / 4 + SUBMENU_ROWS * 3 + 1) | 1U));
    assert(menu_settings_controller(SETTINGS_SUBMENU) == SETTINGS_SUBMENU);
}

static void the_film_look_menu_page_lists_film_stocks(void)
{
    volatile u32 *h = test_header, *menu = services_word(test_header, SERVICES_MENU);
    const u32 film = TEST_PAGE;
    const Setting *page;
    /* The page of Film Look: Enable, Options, Order, Film Stock, whose
       values are Off and the effects that are On, and Follow Film. A
       committed effect adds Parameters, which opens the Fn adjustments and
       shows no value. */
    *page_at(film + PAGE_FLAGS) |= CHOICE_OPTIONS;
    h[GRKIT_HOST_ACTIVE / 4] = 0;
    menu[MENU_ROWS_LISTED / 4] = 0;
    menu[MENU_ROWS_PAGE / 4] = 0;
    settings_open(h, LISTED_PAGE, 0);
    page = settings_page(h);
    assert(settings_rows(h) == 5 && same(page[2].label(h), "Order") && same(page[3].label(h), "Film Stock"));
    assert(same(page[4].label(h), "Follow Film"));
    assert(page[1].values(h) == 3 && page[3].values(h) == 3 && same(page[3].value_text(h, 0), "Off"));
    assert(!settings_long(h, page, 3) && settings_options(h, page, 1));
    page[3].set(h, 1);
    assert(tone_value(h) && page[3].get(h) == 1);
    assert(menu_settings_controller(SETTINGS_SUBMENU) == SETTINGS_SUBMENU);
    assert(settings_rows(h) == 6 && same(page[5].label(h), "Parameters") && !page[5].value_text(h, 0)[0]);
    /* The sixth row has no controller in the entry: OK there opens the Fn
       adjustments through the C hook. */
    assert(settings_fn_row(h, page, 5) && menu_settings_row_controller(0, 5) == MENU_FN_TARGET);
    page[3].set(h, 0);
    assert(!h[GRKIT_HOST_ACTIVE / 4]);
    /* Order is an own value page that lists each effect after its place,
       also one that is Off. The row shows no value. */
    assert(page[2].values(h) == 3 && settings_long(h, page, 2) && !settings_options(h, page, 2));
    assert(settings_row_setting(h, page, 2) == &order_setting && !page[2].value_text(h, page[2].get(h))[0]);
    assert(same(page[2].value_text(h, 0), "1. Portra 400") && same(page[2].value_text(h, 2), "3. Gold 200"));
    /* OK on Portra 400 shows the places, with the mark on its place. */
    assert(order_select(h, 0, 0) == 1 && menu[MENU_ROWS_PAGE_STATE / 4] == ORDER_PICKED);
    assert(same(order_title(h), "Portra 400") && same(page[2].value_text(h, 2), "3"));
    assert(page[2].get(h) == 0 && order_cursor(h) == 0);
    /* OK on place 3 moves it there: each effect gets its position, and
       keeps whether it is Off. The list shows again with the cursor on it. */
    assert(order_select(h, 0, 2) == 1 && menu[MENU_ROWS_PAGE_STATE / 4] == 2 + 1 && order_cursor(h) == 2);
    assert(settings_memory[2 + 12 * 3 + 1] == 3U << 1 && settings_memory[2 + 13 * 3 + 1] == 1U << 1);
    assert(settings_memory[2 + 14 * 3 + 1] == (2U << 1 | 1U));
    assert(same(page[2].value_text(h, 0), "1. Velvia 100") && same(page[2].value_text(h, 2), "3. Portra 400"));
    assert(same(order_title(h), "Film Look Order"));
    /* The page of CORE.TONE and Options follow at once. */
    assert(page[3].values(h) == 3 && tone_row_index(h, 1) == 1 && tone_row_index(h, 2) == 0);
    assert(same(option_label(h, 1), "Gold 200") && option_off(h, 1));
    /* MENU on the places shows the list again without a move; MENU on the
       list returns to the settings page. */
    assert(order_select(h, 0, 1) == 1 && order_select(h, 0, SETTING_BACK) == 1);
    assert(menu[MENU_ROWS_PAGE_STATE / 4] == 1 + 1 && settings_memory[2 + 14 * 3 + 1] == (2U << 1 | 1U));
    assert(order_select(h, 0, SETTING_BACK) == 0);
    for (u32 i = 0; i < 3; ++i) settings_memory[2 + (12 + i) * 3 + 1] = i == 2;
    menu[MENU_ROWS_PAGE_STATE / 4] = 0;
    *page_at(film + PAGE_FLAGS) &= ~CHOICE_OPTIONS;
}

/* Follow Film, the row of Film Look after Film Stock, On then Off. While it
   is On, a choice of an effect with film data sets Grain size Auto, the
   film style of Grain, and the Halation color of its film
   (runtime/follow_film.h). The same effect again, an effect without film
   data, a recipe, and Follow Film Off change nothing, and the System style
   of Grain stays. */
static void follow_film_sets_the_grain_and_halation_of_the_film(void)
{
    install_menu_pages();
    volatile u32 *h = test_header, *menu = services_word(test_header, SERVICES_MENU);
    const u32 style = 2 + 18 * 3 + 1, color = 2 + 19 * 3 + 1, follow = 2 + 20 * 3 + 1;
    const u32 film = TEST_OBJECTS + GRKIT_RECORD_SIZE;
    u32 recipe[GRKIT_RECIPE_WORDS] = {0};
    const Setting *page;
    settings_memory[0] = 21;
    settings_memory[style - 1] = recipe_setting_ids[GRKIT_RECIPE_SETTING_GRAIN_STYLE];
    settings_memory[style] = 1;
    settings_memory[style + 1] = 3;
    settings_memory[color - 1] = recipe_setting_ids[GRKIT_RECIPE_SETTING_HALATION_COLOR];
    settings_memory[color] = 1;
    settings_memory[color + 1] = 5;
    settings_memory[follow + 1] = MANAGE_FOLLOW_VALUES;
    manage_memory[MANAGE_FOLLOW / 4] = 20 + 1;
    h[GRKIT_HOST_CAPABILITIES / 4] |= GRKIT_CORE_GRAIN_SIZE_BIT;
    h[GRKIT_HOST_GRAIN_SIZE / 4] = 2;
    /* Velvia 100, record 1: a positive film with a weak anti-halation layer. */
    h[GRKIT_HOST_RECORDS / 4] = TEST_OBJECTS;
    WORD(film, GRKIT_RECORD_FEATURES) = GRKIT_FEATURE_FILM;
    BYTE(film, GRKIT_RECORD_FILM) = GRKIT_FILM_POSITIVE | GRKIT_FILM_WEAK_ANTIHALATION;
    HALF(film, GRKIT_RECORD_FILM + 2) = 100;
    BYTE(film, GRKIT_RECORD_ID) = 'V';
    /* A recipe of Velvia 100 that holds no setting of a module. */
    recipe[0] = RECIPE_USED | RECIPE_LOOK_EFFECT | recipe_effect_code(film) << RECIPE_CODE_SHIFT;
    menu[MENU_ROWS_LISTED / 4] = 0;
    menu[MENU_ROWS_PAGE / 4] = 0;
    settings_open(h, LISTED_PAGE, 0);
    page = settings_page(h);
    assert(same(page[2].label(h), "Follow Film") && page[2].get(h) == 1 && same(page[2].value_text(h, 0), "On"));
    page[2].set(h, 0);
    assert(settings_memory[follow] == 1 && h[GRKIT_HOST_MANAGE_COPY / 4 + GRKIT_MANAGE_COPY_FOLLOW_FILM] == 2);
    page[1].set(h, 2);
    assert(h[GRKIT_HOST_ACTIVE / 4] == film && !setting_value(h, GRKIT_CORE_GRAIN_SIZE));
    assert(settings_memory[style] == 2 && settings_memory[color] == 4);
    h[GRKIT_HOST_GRAIN_SIZE / 4] = 2;
    settings_memory[style] = 1;
    settings_memory[color] = 1;
    page[1].set(h, 2);
    page[1].set(h, 1);
    assert(!recipe_set(h, recipe) && h[GRKIT_HOST_ACTIVE / 4] == film);
    page[1].set(h, 1);
    page[2].set(h, 1);
    page[1].set(h, 2);
    assert(h[GRKIT_HOST_ACTIVE / 4] == film && setting_value(h, GRKIT_CORE_GRAIN_SIZE) == 2);
    assert(settings_memory[style] == 1 && settings_memory[color] == 1 && !settings_memory[follow]);
    page[2].set(h, 0);
    settings_memory[style] = 0;
    page[1].set(h, 1);
    page[1].set(h, 2);
    assert(h[GRKIT_HOST_ACTIVE / 4] == film && !settings_memory[style] && settings_memory[color] == 4);
}

/* The values of a module setting get their order from CORE.ORDER of the
   module, which the settings table holds after the other settings. */
static void the_order_page_orders_the_values_of_a_setting(void)
{
    install_menu_pages();
    volatile u32 *h = test_header, *menu = services_word(test_header, SERVICES_MENU);
    const u32 guides = TEST_PAGE + 2 * TEST_PAGE_SIZE, order = 2 + 22 * 3 + 1;
    const Setting *page;
    const u16 *second, *third;
    menu[MENU_ROWS_LISTED / 4] = 2;
    menu[MENU_ROWS_PAGE / 4] = 2;
    /* Without the settings of the order, the page has no Order row. */
    settings_open(h, LISTED_PAGE, 0);
    page = settings_page(h);
    assert(settings_rows(h) == SETTINGS_LABEL_ROWS && same(page[2].label(h), "Style"));
    settings_memory[0] = 24;
    for (u32 k = 18; k < 24; ++k) {
        settings_memory[2 + k * 3 + 1] = 0;
        settings_memory[2 + k * 3 + 2] = MANAGE_ORDER_LIMIT;
    }
    manage_memory[MANAGE_ORDERS / 4] = 18 + 1;
    /* Order takes a row of its own: the four settings stay. */
    settings_open(h, LISTED_PAGE, 0);
    assert(settings_rows(h) == SETTINGS_LABEL_ROWS + 1 && same(page[1].label(h), "Options"));
    assert(same(page[2].label(h), "Order") && same(page[3].label(h), "Style") && same(page[6].label(h), "Hide with DISP"));
    assert(page[2].values(h) == 5 && same(page[2].value_text(h, 1), "2. Center"));
    second = option_label(h, 1);
    third = option_label(h, 2);
    /* Center, the second style, goes to place 4: the nibbles of CORE.ORDER
       hold the values after Off in their order. */
    assert(order_select(h, 0, 1) == 1 && same(order_title(h), "Center"));
    assert(order_select(h, 0, 3) == 1 && settings_memory[order] == 0x52431 && !settings_memory[order + 3]);
    assert(option_label(h, 3) == second && option_label(h, 1) == third && order_cursor(h) == 3);
    assert(same(order_title(h), "Guides Order"));
    /* The page of ADJ and the Style row of MENU show Off, then that order. */
    menu_page(h, 2);
    assert(choice_rows(h) == 6 && choice_row_value(h, 0) == 0 && choice_row_value(h, 1) == 1);
    assert(choice_row_value(h, 2) == 3 && choice_row_value(h, 3) == 4 && choice_row_value(h, 4) == 2);
    assert(choice_row_value(h, 5) == 5 && choice_value_row(h, 2) == 4 && choice_value_row(h, 3) == 2);
    /* A value that is off in ADJ leaves its row, and the others keep their
       order. */
    settings_memory[2 + 11 * 3 + 1] = 1U << 3;
    assert(choice_rows(h) == 5 && choice_row_value(h, 2) == 4 && choice_row_value(h, 3) == 2);
    assert(choice_value_row(h, 2) == 3 && !choice_value_row(h, 3));
    settings_memory[2 + 11 * 3 + 1] = 0;
    /* A nibble that names no value of the setting, or a value again, does
       nothing, and a value without a nibble follows in the order of the
       setting. */
    settings_memory[order] = 0x7445;
    assert(choice_row_value(h, 1) == 5 && choice_row_value(h, 2) == 4 && choice_row_value(h, 3) == 1);
    assert(choice_row_value(h, 4) == 2 && choice_row_value(h, 5) == 3);
    /* CORE.ORDER holds seven values, and CORE.ORDER2 the next ones: each
       has nine digits at most, as the state file takes. */
    settings_memory[order] = 0x50000000;
    assert(choice_row_value(h, 1) == 1);
    settings_memory[order] = 0x4;
    settings_memory[order + 3] = 0x35;
    assert(choice_row_value(h, 1) == 4 && choice_row_value(h, 2) == 5 && choice_row_value(h, 3) == 3);
    assert(choice_row_value(h, 4) == 1 && choice_row_value(h, 5) == 2);
    settings_memory[order + 3] = 0;
    _Static_assert(MANAGE_ORDER_LIMIT <= 1000000000U, "The state file holds each order setting");
    /* A page whose values are steps of one scale has no order. */
    settings_memory[order] = 0x52431;
    {
        u32 handle = h[GRKIT_HOST_MODULE_PAGES / 4 + 2 * GRKIT_MODULE_PAGE_WORDS + 1];
        h[GRKIT_HOST_MODULE_PAGES / 4 + 2 * GRKIT_MODULE_PAGE_WORDS + 1] = GRKIT_CORE_CROP;
        assert(!choice_orders(h));
        h[GRKIT_HOST_MODULE_PAGES / 4 + 2 * GRKIT_MODULE_PAGE_WORDS + 1] = handle;
        assert(choice_orders(h) && choice_row_value(h, 2) == 3);
    }
    /* Without options, the page has no Order row, and ADJ the order of
       the setting. */
    *page_at(guides + PAGE_FLAGS) &= ~CHOICE_OPTIONS;
    assert(listed_rows(h) == 5 && choice_row_value(h, 2) == 2);
    *page_at(guides + PAGE_FLAGS) |= CHOICE_OPTIONS;
    settings_memory[order] = 0;
    assert(choice_row_value(h, 2) == 2);
    manage_memory[MANAGE_ORDERS / 4] = 0;
    settings_memory[0] = 18;
    menu[MENU_ROWS_PAGE_STATE / 4] = 0;
    assert(menu_settings_controller(SETTINGS_SUBMENU) == SETTINGS_SUBMENU);
}

static void a_section_row_shows_its_module_and_value(void)
{
    volatile u32 *h = test_header, *menu = services_word(test_header, SERVICES_MENU);
    const u32 view = 0x5a000000;
    /* A MENU row of a module shows its title and the value of its page,
       or Off while Enable is Off. The rows give their texts while a MENU
       tab shows, and not while the borrowed submenu does. */
    menu[MENU_ROWS_COUNT / 4] = 1;
    menu_row(h, 0)[MENU_ROW_KIND / 4] = MENU_ROW_LISTED;
    menu_row(h, 0)[MENU_ROW_MODULE / 4] = 2;
    object_memory[(0x800 + MENU_ROW_LABEL_VIEW) / 4] = view + 0x30;
    object_memory[(0x800 + MENU_ROW_VALUE_VIEW) / 4] = view + 0x31;
    GUIDE_STYLE = 1;
    menu_row_fill(0, TEST_OBJECTS + 0x800);
    assert(menu_text_override(view + 0x30, MENU_ROW_LABEL_TEXT) !=
           ((u32)(menu_row(h, 0) + MENU_ROW_LABEL_TEXT_AT / 4) | 1U));
    menu[MENU_ROWS_CURRENT / 4] = 0x200004a;
    assert(menu_text_override(view + 0x30, MENU_ROW_LABEL_TEXT) ==
           ((u32)(menu_row(h, 0) + MENU_ROW_LABEL_TEXT_AT / 4) | 1U));
    assert(menu_text_override(view + 0x40, MENU_ROW_LABEL_TEXT) ==
           ((u32)services_word(h, SERVICES_MENU + MENU_ROWS_TITLE_AT) | 1U));
    assert(menu_row(h, 0)[MENU_ROW_LABEL_TEXT_AT / 4] == ((6 + 1) | 0x100));
    assert(menu_row(h, 0)[MENU_ROW_VALUE_TEXT_AT / 4] == ((6 + 1) | 0x100));
    settings_memory[2 + 9 * 3 + 1] = 1;
    menu_row_fill(0, TEST_OBJECTS + 0x800);
    assert(menu_row(h, 0)[MENU_ROW_VALUE_TEXT_AT / 4] == ((3 + 1) | 0x100));
    settings_memory[2 + 9 * 3 + 1] = 0;
    GUIDE_STYLE = 0;
    /* A scroll moves a row view to another slot: the view shows the row
       of its new slot. */
    menu[MENU_ROWS_COUNT / 4] = 2;
    menu_row(h, 1)[MENU_ROW_KIND / 4] = MENU_ROW_CORE;
    menu_row(h, 1)[MENU_ROW_MODULE / 4] = 0;
    menu_row_fill(1, TEST_OBJECTS + 0x800);
    assert(!menu_row(h, 0)[MENU_ROW_LABEL / 4] && !menu_row(h, 0)[MENU_ROW_VALUE / 4]);
    assert(menu_text_override(view + 0x30, MENU_ROW_LABEL_TEXT) ==
           ((u32)(menu_row(h, 1) + MENU_ROW_LABEL_TEXT_AT / 4) | 1U));
    menu[MENU_ROWS_COUNT / 4] = 1;
}

static void about_grkit_shows_the_version_and_address(void)
{
    volatile u32 *h = test_header, *menu = services_word(test_header, SERVICES_MENU);
    const u32 view = 0x5a000000;
    /* About GRKit: the camera information page shows the version and the
       project address, only after the About GRKit row opened it. */
    assert(!menu_text_override(view, INFO_TITLE_TEXT));
    menu[MENU_ROWS_ABOUT / 4] = 1;
    assert(!menu_text_override(view, INFO_TITLE_TEXT));
    assert(menu_settings_controller(INFO_CONTROLLER) == INFO_CONTROLLER);
    menu[MENU_ROWS_ABOUT / 4] = 1;
    assert(menu_text_override(view, INFO_TITLE_TEXT) ==
           ((u32)services_word(h, SERVICES_MENU + MENU_ROWS_ABOUT_TEXTS) | 1U));
    assert(services_word(h, SERVICES_MENU + MENU_ROWS_ABOUT_TEXTS)[0] == ((11 + 1) | 0x100));
    menu_info_fill(TEST_OBJECTS + 0xc00);
    assert(!strcmp((const char *)services_word(h, SERVICES_MENU + MENU_ROWS_ABOUT_LINES) + MENU_ABOUT_LINE,
                   "github.com/ahonn/grkit"));
    menu[MENU_ROWS_ABOUT / 4] = 0;
}

static void each_selection_change_counts_once(void)
{
    reset();
    /* Each change of a saved selection counts in GRKIT_HOST_STATE_CHANGES,
       the one word that the resident loader polls. A store of the value that
       the setting has counts nothing. */
    volatile u32 *h = test_header;
    const u32 grain = h[GRKIT_HOST_GRAIN / 4], style = GUIDE_STYLE;
    u32 n = h[GRKIT_HOST_STATE_CHANGES / 4];
    setting_store(h, GRKIT_CORE_GRAIN, grain == 2 ? 1 : 2);
    assert(h[GRKIT_HOST_STATE_CHANGES / 4] == ++n);
    setting_store(h, GRKIT_CORE_GRAIN, setting_value(h, GRKIT_CORE_GRAIN));
    assert(h[GRKIT_HOST_STATE_CHANGES / 4] == n);
    setting_store(h, GRKIT_CORE_GRAIN, grain);
    assert(h[GRKIT_HOST_STATE_CHANGES / 4] == ++n);
    tone_store(h, 1);
    assert(h[GRKIT_HOST_STATE_CHANGES / 4] == ++n);
    tone_store(h, 0);
    assert(h[GRKIT_HOST_STATE_CHANGES / 4] == ++n);
    /* While the highlight warning is on, a committed effect sets it again
       with its screen and mode, so its threshold follows the effect. */
    level_calls = 0;
    h[GRKIT_HOST_LEVEL_SCREEN / 4] = 0x5c001000; h[GRKIT_HOST_LEVEL_MODE / 4] = 0;
    tone_store(h, 1);
    assert(level_calls == 0);
    h[GRKIT_HOST_LEVEL_MODE / 4] = 2;
    tone_store(h, 0);
    assert(level_calls == 1 && level_screen == 0x5c001000 && level_mode == 2);
    h[GRKIT_HOST_LEVEL_SCREEN / 4] = h[GRKIT_HOST_LEVEL_MODE / 4] = 0;
    n = h[GRKIT_HOST_STATE_CHANGES / 4];
    setting_store(h, 0, style == 1 ? 2 : 1);
    assert(h[GRKIT_HOST_STATE_CHANGES / 4] == ++n);
    setting_store(h, 0, setting_value(h, 0));
    assert(h[GRKIT_HOST_STATE_CHANGES / 4] == n);
    setting_store(h, 0, style);
    assert(h[GRKIT_HOST_STATE_CHANGES / 4] == ++n);
}

/* The mode dial (runtime/mode_dial.h). Listed module 0 is the Recipes
   module, which uses CORE.RECIPE; listed module 1 runs the other
   capabilities; handle 12 is the switch Enable GRKit. Each setting of the
   table has the state file ID 100 + its handle: the module settings 0 to 2,
   the Enable, position, and options of listed modules 0 to 2 at 3 to 11,
   and the switch at 12. Two effect records, "a" and "b" (named Nega), are
   in mapped memory. Recipe 0 is effect b with Fn adjustments and Grain
   Strong; recipe 1, named Coarse, holds only Grain Extra Strong. */
#define DIAL_P 3U
#define DIAL_TV 5U
#define DIAL_U(u) (DIAL_CODE_U1 + (u) - 1U)
#define DIAL_SWITCH_HANDLE 12U
#define DIAL_ID(k) (100U + (k))
#define DIAL_RECIPES_OFF settings_memory[2 + 3 * 3 + 1]
#define DIAL_SWITCH_OFF settings_memory[2 + DIAL_SWITCH_HANDLE * 3 + 1]
#define DIAL_FN 19U
static u32 dial_record(u32 i) { return TEST_OBJECTS + i * GRKIT_RECORD_SIZE; }
static volatile u32 *dial_page(void) { return services_word(test_header, SERVICES_MENU + MENU_ROWS_PAGE_STATE); }
static void dial_reset(void)
{
    volatile u32 *h = test_header;
    const u32 running = GRKIT_CORE_TONE_BIT | GRKIT_CORE_ASPECT_BIT | GRKIT_CORE_GRAIN_BIT | GRKIT_CORE_GRAIN_SIZE_BIT;
    reset();
    install_module_list();
    h[GRKIT_HOST_SERVICES / 4] = TEST_SERVICES;
    settings_memory[0] = DIAL_SWITCH_HANDLE + 1;
    settings_memory[2 + DIAL_SWITCH_HANDLE * 3 + 2] = 2;
    for (u32 k = 0; k <= DIAL_SWITCH_HANDLE; ++k) settings_memory[2 + 3 * k] = DIAL_ID(k);
    manage_memory[MANAGE_SWITCH / 4] = DIAL_SWITCH_HANDLE + 1;
    manage_memory[MANAGE_ENTRY(0) + MANAGE_USES / 4] = GRKIT_CORE_RECIPE_BIT;
    manage_memory[MANAGE_ENTRY(1) + MANAGE_USES / 4] = running;
    h[GRKIT_HOST_CAPABILITIES / 4] = running | GRKIT_CORE_RECIPE_BIT;
    h[GRKIT_HOST_RECORDS / 4] = dial_record(0);
    h[GRKIT_HOST_COUNT / 4] = 2;
    h[GRKIT_HOST_FRAME_CANVAS / 4] = 0;
    BYTE(dial_record(0), GRKIT_RECORD_ID) = 'a';
    BYTE(dial_record(1), GRKIT_RECORD_ID) = 'b';
    for (u32 i = 0; i < 5; ++i) HALF(dial_record(1), GRKIT_RECORD_NAME + 2 * i) = (u16)"Nega"[i];
    const u32 b = recipe_effect_code(dial_record(1));
    header_recipe(0, "", RECIPE_USED | RECIPE_LOOK_EFFECT | b << RECIPE_CODE_SHIFT | RECIPE_GRAIN | 3U << RECIPE_GRAIN_LEVEL_SHIFT);
    h[GRKIT_HOST_RECIPES / 4 + RECIPE_FN_WORD] = DIAL_FN;
    header_recipe(1, "Coarse", RECIPE_USED | RECIPE_GRAIN | 4U << RECIPE_GRAIN_LEVEL_SHIFT);
    /* The shared settings: Film Look Off, Grain Weak, and Guides Center. */
    h[GRKIT_HOST_ACTIVE / 4] = 0;
    h[GRKIT_HOST_GRAIN / 4] = 1;
    GUIDE_STYLE = 2;
    dial_code = DIAL_P;
    dial_loaded = 1;
    dial_timer_ids = dial_timer_ms = dial_timer_cancels = 0;
    memset(record_memory, 0, sizeof record_memory);
    memset(slot_mark, 0, sizeof slot_mark);
    for (u32 u = 1; u <= GRKIT_DIAL_USER_MODES; ++u) slot_of[u] = u;
    record_memory[0] = 0x11;
    slot_saves = slot_names = slot_assigns = slot_assign_saves = controller_changes = 0;
}
/* The firmware applies position `code`. */
static void dial_to(u32 code)
{
    dial_code = code;
    menu_dial_moved();
}
/* The last timer of the dial ends. */
static void dial_fire(void)
{
    assert(services_word(test_header, SERVICES_DIAL + DIAL_TIMER)[0] == dial_timer_ids);
    ui_timer_fired(0, dial_timer_ids);
}
/* The first shooting screen after INSTALL, with the dial on `code`. */
static void dial_start(u32 code)
{
    dial_code = code;
    menu_viewfinder(VIEWFINDER_READY);
    dial_fire();
}
static int dial_base(void)
{
    volatile u32 *h = test_header;
    return !h[GRKIT_HOST_ACTIVE / 4] && h[GRKIT_HOST_GRAIN / 4] == 1 && GUIDE_STYLE == 2 && !DIAL_SWITCH_OFF &&
           recipe_fn_read(dial_record(1)) == 0 && !h[GRKIT_HOST_STATE_HOLD / 4] &&
           !services_word(h, SERVICES_DIAL + DIAL_ACTIVE)[0];
}
/* The settings of a snapshot of the tests: effect b with Fn adjustments and
   Toning, Framing XPan, Grain Extra Strong of size 2, Flash compensation
   value 4, Guides Thirds, and Date Imprint style 3. */
static void dial_saved_settings(void)
{
    volatile u32 *h = test_header;
    setting_store(h, GRKIT_CORE_TONE, 2);
    recipe_fn_write(dial_record(1), DIAL_FN);
    BYTE(dial_record(1), GRKIT_RECORD_TONING) = 3;
    setting_store(h, GRKIT_CORE_ASPECT, 1);
    setting_store(h, GRKIT_CORE_GRAIN, 4);
    setting_store(h, GRKIT_CORE_GRAIN_SIZE, 2);
    setting_store(h, GRKIT_CORE_FLASH_COMP, 4);
    setting_store(h, 0, 1);
    setting_store(h, 1, 3);
    assert(h[GRKIT_HOST_ACTIVE / 4] == dial_record(1) && h[GRKIT_HOST_FRAME_RATIO / 4] == 1);
}
static int dial_saved_applies(void)
{
    volatile u32 *h = test_header;
    return h[GRKIT_HOST_ACTIVE / 4] == dial_record(1) && recipe_fn_read(dial_record(1)) == DIAL_FN &&
           BYTE(dial_record(1), GRKIT_RECORD_TONING) == 3 && h[GRKIT_HOST_FRAME_RATIO / 4] == 1 &&
           h[GRKIT_HOST_GRAIN / 4] == 4 && h[GRKIT_HOST_GRAIN_SIZE / 4] == 2 && h[GRKIT_HOST_FLASH_COMP / 4] == 4 &&
           GUIDE_STYLE == 1 && DATE_STYLE == 3;
}
/* Back to the shared settings of dial_base, without a move of the dial. */
static void dial_saved_base(void)
{
    volatile u32 *h = test_header;
    setting_store(h, GRKIT_CORE_TONE, 0);
    recipe_fn_write(dial_record(1), 0);
    BYTE(dial_record(1), GRKIT_RECORD_TONING) = 0;
    setting_store(h, GRKIT_CORE_ASPECT, 0);
    setting_store(h, GRKIT_CORE_GRAIN, 1);
    setting_store(h, GRKIT_CORE_GRAIN_SIZE, 0);
    setting_store(h, 0, 2);
    setting_store(h, 1, 0);
    assert(dial_base() && DATE_STYLE == 0 && !test_header[GRKIT_HOST_FRAME_RATIO / 4]);
}
static int slot_named(u32 slot, const char *name)
{
    return !strncmp((const char *)record_memory + TEST_NAME(slot), name, 33) && record_memory[TEST_REGIST(slot)] == 1;
}
/* The Mode Dial page with the values of row `row`. */
static const Setting *dial_page_values(u32 row)
{
    const Setting *dial = dial_menu_setting();
    *dial_page() = 0;
    assert(dial->select(test_header, TEST_OBJECTS + 0x800U, row));
    return dial;
}
/* The values of user mode u (1 to 3). */
static const Setting *dial_values_of(u32 u) { return dial_page_values(DIAL_ROW_U(u)); }
/* Each position that shares its settings On (0) or Off (1), row by row. */
static void dial_positions(u32 value)
{
    for (u32 i = 0; i < DIAL_SHARED_COUNT; ++i) assert(dial_page_values(i)->select(test_header, 0, value));
}
/* Save Current Settings on user mode u: OK, Execute, then the keyboard,
   which gives `typed` on OK, or nothing without OK (0). The test cannot show
   the confirm or the keyboard, so it calls their returns. */
static void dial_save_as(u32 u, const char *typed)
{
    volatile u32 *h = test_header;
    const Setting *dial = dial_values_of(u);
    assert(dial->select(h, TEST_OBJECTS + 0x800U, dial_save_value(h, u)));
    dial_menu_confirmed(1, u);
    ui_word(h, UI_KEYBOARD)[0] = 0;
#ifdef TEST_KEYBOARD_MODEL
    BYTE(TEST_KEYBOARD_MODEL, KEYBOARD_MODEL_FUNCTION) = 0;
#endif
    if (typed) {
        strcpy((char *)ui_word(h, UI_KEYBOARD_TEXT), typed);
        ui_word(h, UI_KEYBOARD_RESULT)[0] = 1;
    } else ui_word(h, UI_KEYBOARD_RESULT)[0] = 0;
    dial_menu_named(u);
    ui_word(h, UI_KEYBOARD_RESULT)[0] = 0;
}

/* A value page draws each value whole: a user mode with a name of 32
   characters ("U1: " and the name), and Save Current Settings. Only a label
   with Off leaves room for it. */
static void a_value_page_draws_long_values_whole(void)
{
    volatile u32 *h = test_header;
    u16 label[48];
    char expected[48];
    u32 i;
    dial_reset();
    strcpy(expected, "U1: ");
    for (i = 0; i < 32; ++i) expected[4 + i] = (char)('A' + i % 26);
    expected[36] = 0;
    for (i = 0; expected[i]; ++i) label[i] = (u16)expected[i];
    label[i] = 0;
    assert(same(entry_text(h, 0, label, 0), expected));
    for (i = 0; "Save Current Settings"[i]; ++i) label[i] = (u16)"Save Current Settings"[i];
    label[i] = 0;
    assert(same(entry_text(h, 1, label, 0), "Save Current Settings"));
    assert(same(entry_text(h, 1, label, 1), "Save Current Settings (Off)"));
}
/* The values of the Mode Dial page: the list with a row for each position,
   the values of a row with the mark on its value, and OK and MENU. A new
   value saves the file of the user modes and acts where the dial is. */
static void the_mode_dial_page_sets_what_each_position_does(void)
{
    volatile u32 *h = test_header, *state;
    const Setting *dial = dial_menu_setting();
    u32 changes;
    dial_reset();
    state = dial_page();
    /* The list: each position that shares its settings, then the user
       modes, with their values, the cursor on the first row, no mark, and
       the row label as the title. */
    *state = 0;
    assert(same(dial->label(h), "Mode Dial") && dial->values(h) == DIAL_ROWS && !dial->title(h));
    assert(DIAL_ROWS == DIAL_SHARED_COUNT + 3U && DIAL_SHARED_COUNT >= 4U);
    assert(same(dial->value_text(h, 0), "P: On") && same(dial->value_text(h, 1), "Av: On"));
    assert(same(dial->value_text(h, 2), "Tv: On") && same(dial->value_text(h, DIAL_SHARED_COUNT - 1U), "M: On"));
    assert(same(dial->value_text(h, DIAL_ROW_U(1)), "U1: On") && same(dial->value_text(h, DIAL_ROWS), ""));
    assert(dial->get(h) == DIAL_NO_MARK && dial->cursor(h) == 0);
    /* MENU on the list returns as MENU does. */
    assert(!dial->select(h, 0, SETTING_BACK) && !dial->select(h, 0, DIAL_ROWS));
    /* P: On and Off, its name as the title, the mark on On. */
    assert(dial->select(h, 0, DIAL_ROW_P) && *state == DIAL_PAGE_SHOWN && same(dial->title(h), "P"));
    assert(dial->values(h) == 2 && same(dial->value_text(h, 0), "On") && same(dial->value_text(h, 1), "Off"));
    assert(dial->get(h) == 0 && dial->cursor(h) == 0);
    /* MENU returns to the list with the cursor on the row and sets nothing. */
    assert(dial->select(h, 0, SETTING_BACK) && *state == 1 && dial->cursor(h) == 0 && !h[GRKIT_HOST_DIAL_SET_CHANGES / 4]);
    /* OK on Off sets it for P only, so the file saves, and returns to the
       list. */
    assert(dial->select(h, 0, DIAL_ROW_P) && dial->select(h, 0, 1) && *state == 1);
    assert(dial_shared_off(h, DIAL_P) && !dial_shared_off(h, DIAL_TV));
    assert(h[GRKIT_HOST_DIAL_SET_CHANGES / 4] == 1);
    assert(same(dial->value_text(h, 0), "P: Off") && same(dial->value_text(h, 2), "Tv: On"));
    /* The same value again changes nothing. */
    assert(dial->select(h, 0, DIAL_ROW_P) && dial->get(h) == 1 && dial->select(h, 0, 1));
    assert(h[GRKIT_HOST_DIAL_SET_CHANGES / 4] == 1);
    /* Tv Off, then P On: each row sets its own position. */
    assert(dial->select(h, 0, 2) && same(dial->title(h), "Tv") && dial->select(h, 0, 1) && *state == 3);
    assert(dial_page_values(DIAL_ROW_P)->select(h, 0, 0));
    assert(!dial_shared_off(h, DIAL_P) && dial_shared_off(h, DIAL_TV));
    assert(h[GRKIT_HOST_DIAL_SHARED_OFF / 4] == 1U << DIAL_TV && h[GRKIT_HOST_DIAL_SET_CHANGES / 4] == 3);
    /* No user mode has a bit. */
    assert(!dial_shared_off(h, DIAL_U(1)) && !dial_shared_off(h, 99U));
    /* U2: Save Current Settings, On, Off; without a snapshot no name; the
       mark on On. */
    *state = 0;
    assert(dial->select(h, 0, DIAL_ROW_U(2)) && *state == (DIAL_PAGE_SHOWN | DIAL_ROW_U(2)) && same(dial->title(h), "U2"));
    assert(dial->values(h) == 3 && same(dial->value_text(h, 0), "On") && same(dial->value_text(h, 1), "Off"));
    assert(same(dial->value_text(h, 2), "Save Current Settings"));
    assert(dial->get(h) == DIAL_VALUE_ON && dial->cursor(h) == DIAL_VALUE_ON && same(dial->value_text(h, 3), ""));
    changes = h[GRKIT_HOST_DIAL_SET_CHANGES / 4];
    assert(dial->select(h, 0, DIAL_VALUE_OFF) && *state == DIAL_ROW_U(2) + 1U && dial_value(h, 2) == GRKIT_DIAL_VALUE_OFF);
    assert(h[GRKIT_HOST_DIAL_SET_CHANGES / 4] == changes + 1 && same(dial->value_text(h, DIAL_ROW_U(2)), "U2: Off"));
    assert(dial->cursor(h) == DIAL_ROW_U(2) && !slot_saves && !slot_names);
    /* The values are not settings of the table, and no recipe value is
       left: the recipe file has no key of the dial. */
    assert(settings_memory[1] == 0 && !h[GRKIT_HOST_RECIPE_CHANGES / 4]);
}

/* R5: Save Current Settings asks first, then opens the keyboard with the
   automatic name; OK on the keyboard saves the native settings in the slot,
   names it, and keeps the GRKit settings in the user mode, which then has
   its snapshot. Nothing else changes. */
static void the_mode_dial_saves_the_current_settings_in_a_user_mode(void)
{
    volatile u32 *h = test_header, *set = dial_set(h, 2), *record = dial_slot_record(h, 2), *state;
    const Setting *dial;
    u32 sets, table;
    dial_reset();
    state = dial_page();
    dial_start(DIAL_P);
    dial_saved_settings();
    /* Where the next ADJ opens is not a setting of a snapshot. */
    h[GRKIT_HOST_ADJ_OPEN / 4] = 1;
    h[GRKIT_HOST_MODULE / 4] = 2;
    /* OK on Save Current Settings asks with "Overwrite U2?" and saves
       nothing. Cancel saves nothing and opens no keyboard. */
    dial = dial_values_of(2);
    assert(dial->select(h, TEST_OBJECTS + 0x800U, dial_save_value(h, 2)) && *state == (DIAL_PAGE_SHOWN | DIAL_ROW_U(2)));
    assert(same((const u16 *)recipe_text_at(h, RECIPE_BOX_AT), "Overwrite U2?"));
    assert(services_word(h, SERVICES_DIAL + DIAL_PAGE)[0] == TEST_OBJECTS + 0x800U);
    dial_menu_confirmed(0, 2);
    assert(!controller_changes && !ui_word(h, UI_KEYBOARD)[0] && !slot_saves && !dial_has_set(h, 2));
    /* Execute opens the keyboard from the page with the automatic name, with
       up to 32 characters: no recipe matches the settings, so the name of
       the Film Look effect. */
    dial_menu_confirmed(1, 2);
    assert(controller_changes == 1 && controller_from == TEST_OBJECTS + 0x800U && controller_to == KEYBOARD_CONTROLLER);
    assert(!strcmp((const char *)ui_word(h, UI_KEYBOARD_TEXT), "Nega"));
    assert(ui_keyboard_limit(h) == 32 && menu_keyboard_limit(TEST_OBJECTS + 0x100U) == 0);
    /* A way out of the keyboard without OK saves nothing. */
    ui_word(h, UI_KEYBOARD_RESULT)[0] = 0;
    dial_menu_named(2);
    assert(!slot_saves && !slot_names && !dial_has_set(h, 2) && dial_value(h, 2) == GRKIT_DIAL_VALUE_ON);
    /* While the firmware loads the settings of the dial position, OK saves
       nothing either. */
    dial_loaded = 0;
    dial_save_as(2, "Street");
    assert(!slot_saves && !dial_has_set(h, 2) && !h[GRKIT_HOST_DIAL_SET_CHANGES / 4]);
    dial_loaded = 1;
    /* OK: the native save of the current settings in the slot of U2, the
       name with the registered flag, the snapshot, and the value. The
       current settings stay; nothing applies at P, and the file of the user
       modes saves. */
    table = settings_memory[1];
    sets = h[GRKIT_HOST_DIAL_SET_CHANGES / 4];
    dial_save_as(2, "Street");
    assert(slot_saves == 1 && slot_mark[2] == 0x11 && slot_named(2, "Street") && slot_names == 1);
    assert(record[GRKIT_DIAL_SLOT_VALUE] == GRKIT_DIAL_VALUE_SNAPSHOT && dial_slot_intact(h, 2));
    assert(record[GRKIT_DIAL_SLOT_NAME] == dial_name_hash(TEST_RECORD + TEST_NAME(2)));
    assert(h[GRKIT_HOST_DIAL_SET_CHANGES / 4] > sets && settings_memory[1] == table);
    assert(dial_saved_applies() && !h[GRKIT_HOST_STATE_HOLD / 4] && !services_word(h, SERVICES_DIAL + DIAL_ACTIVE)[0]);
    assert(*state == (DIAL_PAGE_SHOWN | DIAL_ROW_U(2)));
    /* The snapshot: the effect by its code with its Fn adjustments and
       Toning, each capability, and by ID the module settings and the Enable
       of each listed module, the Recipes module too. Not the switch, a
       position, options, or where ADJ opens. */
    const u32 ids[] = {DIAL_ID(0), DIAL_ID(1), DIAL_ID(2), DIAL_ID(3), DIAL_ID(6), DIAL_ID(9)};
    const u32 values[] = {1, 3, 0, 0, 0, 0};
    assert(set[GRKIT_DIAL_SET_COUNT] == 6 + 1);
    for (u32 i = 0; i < 6; ++i)
        assert(set[GRKIT_DIAL_SET_PAIR + 2 * i] == ids[i] && set[GRKIT_DIAL_SET_PAIR + 2 * i + 1] == values[i]);
    assert(!set[GRKIT_DIAL_SET_PAIR + 12] && !set[GRKIT_DIAL_SET_PAIR + 13]);
    assert(set[GRKIT_DIAL_SET_CORE] == (GRKIT_DIAL_SET_EFFECT | recipe_effect_code(dial_record(1))));
    assert(set[GRKIT_DIAL_SET_FN] == DIAL_FN && set[GRKIT_DIAL_SET_TONING] == 3);
    assert(set[GRKIT_DIAL_SET_CORE + 1] == 1 && set[GRKIT_DIAL_SET_CORE + 2] == 4 && set[GRKIT_DIAL_SET_CORE + 3] == 2);
    assert(!set[GRKIT_DIAL_SET_CORE + CORE_SETTING(GRKIT_CORE_ADJ)]);
    assert(!set[GRKIT_DIAL_SET_CORE + CORE_SETTING(GRKIT_CORE_ADJ_MODULE)]);
    /* A capability after the first ones has its word after the pairs, so
       the words of a set of GRKit 1.7 keep their places. */
    assert(dial_core_words[CORE_SETTING(GRKIT_CORE_FLASH_COMP)] == GRKIT_DIAL_SET_MORE &&
           set[GRKIT_DIAL_SET_MORE] == 4);
    h[GRKIT_HOST_ADJ_OPEN / 4] = 0;
    h[GRKIT_HOST_MODULE / 4] = 0;
    /* The values of U2 list the snapshot by its name, with the mark on it;
       the list shows it too. */
    assert(dial->values(h) == 4 && dial->get(h) == DIAL_VALUE_SNAPSHOT && same(dial->value_text(h, 2), "Street"));
    assert(same(dial->value_text(h, 3), "Save Current Settings"));
    *state = 0;
    assert(same(dial->value_text(h, DIAL_ROW_U(2)), "U2: Street"));
    /* On keeps the snapshot, so its name comes back. */
    dial = dial_values_of(2);
    assert(dial->select(h, 0, DIAL_VALUE_ON) && dial_has_set(h, 2) && dial_value(h, 2) == GRKIT_DIAL_VALUE_ON);
    dial = dial_values_of(2);
    assert(dial->values(h) == 4 && dial->get(h) == DIAL_VALUE_ON && dial->select(h, 0, DIAL_VALUE_SNAPSHOT));
    assert(dial_value(h, 2) == GRKIT_DIAL_VALUE_SNAPSHOT);
    /* A text of spaces, or none, gives the automatic name: the Film Look
       effect; with Film Look Off, the recipe that the settings match
       (Coarse: Film Look Off and Grain Extra Strong); without both, GRKit. */
    dial_save_as(3, "   ");
    assert(slot_named(3, "Nega") && dial_slot_intact(h, 3));
    setting_store(h, GRKIT_CORE_TONE, 0);
    setting_store(h, GRKIT_CORE_GRAIN_SIZE, 0);
    dial_save_as(3, "");
    assert(slot_named(3, "Coarse") && dial_slot_intact(h, 3));
    setting_store(h, GRKIT_CORE_GRAIN, 2);
    dial_save_as(3, "");
    assert(slot_named(3, "GRKit") && dial_slot_intact(h, 3));
    /* A name keeps printable ASCII, at most 32 characters. */
    dial_save_as(1, "0123456789abcdefghijklmnopqrstuvwxyz");
    assert(slot_named(1, "0123456789abcdefghijklmnopqrstuv"));
    /* A user mode without a slot (GR III: no box) takes a slot that no user
       mode has and that is not registered, after the save. */
    slot_of[1] = 0;
    sets = slot_saves;
    dial_save_as(1, "Free");
    assert(slot_of[1] == 4 && slot_named(4, "Free") && dial_slot_intact(h, 1));
    assert(slot_saves == sets + 1 && slot_assigns == 1 && slot_assign_saves == slot_saves);
    /* Without such a slot, it saves nothing. */
    slot_of[1] = 0;
    record_memory[TEST_REGIST(5)] = record_memory[TEST_REGIST(6)] = 1;
    sets = slot_saves;
    dial_save_as(1, "None");
    assert(slot_saves == sets && slot_assigns == 1);
}

/* R4 and R6: a user mode with a snapshot applies it, from the shared
   settings that P/Av/Tv/M keep; changes there are temporary, and any other
   position restores the shared settings. */
static void a_snapshot_applies_on_its_user_mode_only(void)
{
    volatile u32 *h = test_header;
    u32 table, requests, changes;
    dial_reset();
    dial_start(DIAL_P);
    dial_saved_settings();
    dial_save_as(2, "Street");
    dial_saved_base();
    /* U1 without a snapshot does what P does: nothing applies or holds. */
    dial_to(DIAL_U(1));
    assert(dial_timer_ms == DIAL_SETTLE_MS && dial_base());
    dial_fire();
    assert(dial_base() && !manage_grkit_off(h));
    /* U2 applies each value of its snapshot that differs, through the
       setters, and marks the temporary state. Date LOOK did not change, so the
       table counts two changes. */
    table = settings_memory[1];
    requests = framing_requests;
    dial_to(DIAL_U(2));
    dial_fire();
    assert(dial_saved_applies() && h[GRKIT_HOST_STATE_HOLD / 4] == 1 && settings_memory[1] == table + 2);
    assert(framing_requests > requests && !recipe_undo_count(h) && services_word(h, SERVICES_DIAL + DIAL_ACTIVE)[0] == 2);
    /* Changes in U2 are temporary; P restores the shared settings that
       the main export kept. ADJ closed on GRKit in U2
       still opens GRKit next time, and an ADJ position stays. */
    setting_store(h, 2, 2);
    setting_store(h, 4, 3);
    h[GRKIT_HOST_ADJ_OPEN / 4] = 1;
    changes = h[GRKIT_HOST_STATE_CHANGES / 4];
    dial_to(DIAL_P);
    dial_fire();
    assert(dial_base() && DATE_STYLE == 0 && DATE_LOOK == 0 && !h[GRKIT_HOST_FRAME_RATIO / 4]);
    assert(h[GRKIT_HOST_ADJ_OPEN / 4] == 1 && settings_memory[2 + 4 * 3 + 1] == 3);
    assert(h[GRKIT_HOST_STATE_CHANGES / 4] > changes && BYTE(dial_record(1), GRKIT_RECORD_TONING) == 0);
    h[GRKIT_HOST_ADJ_OPEN / 4] = 0;
    /* A second visit applies only what differs: nothing, when the settings
       are those of the snapshot. */
    dial_saved_settings();
    table = settings_memory[1];
    requests = framing_requests;
    dial_to(DIAL_U(2));
    dial_fire();
    assert(dial_saved_applies() && settings_memory[1] == table && framing_requests == requests);
    dial_to(DIAL_P);
    dial_fire();
    assert(dial_saved_applies() && !h[GRKIT_HOST_STATE_HOLD / 4]);
    dial_saved_base();
    /* From U2 to another snapshot, the shared settings come first: U3 holds
       only Grain Strong over the shared settings. */
    setting_store(h, GRKIT_CORE_GRAIN, 3);
    dial_save_as(3, "Grain");
    setting_store(h, GRKIT_CORE_GRAIN, 1);
    dial_to(DIAL_U(2));
    dial_fire();
    dial_to(DIAL_U(3));
    dial_fire();
    assert(h[GRKIT_HOST_GRAIN / 4] == 3 && GUIDE_STYLE == 2 && DATE_STYLE == 0 && !h[GRKIT_HOST_ACTIVE / 4]);
    assert(h[GRKIT_HOST_STATE_HOLD / 4] == 1 && services_word(h, SERVICES_DIAL + DIAL_ACTIVE)[0] == 3);
    dial_to(DIAL_TV);
    dial_fire();
    assert(dial_base());
    /* The snapshot holds the Enable of each module, the Recipes module too:
       U3 turns modules 0 and 1 off, and Tv turns them on again. */
    volatile u32 *set = dial_set(h, 3);
    set[GRKIT_DIAL_SET_PAIR + 2 * 3 + 1] = 1;
    set[GRKIT_DIAL_SET_PAIR + 2 * 4 + 1] = 1;
    dial_to(DIAL_U(3));
    dial_fire();
    assert(DIAL_RECIPES_OFF == 1 && manage_stopped(h, 0) && manage_stopped(h, 1) && dial_enabled(h));
    dial_to(DIAL_TV);
    dial_fire();
    assert(!DIAL_RECIPES_OFF && !manage_stopped(h, 1) && dial_base());
    /* A setting that the table no longer holds is skipped, as is a value
       that a setting does not offer; a missing effect selects Film Look Off. */
    u32 missing = 1;
    while (missing == recipe_effect_code(dial_record(0)) || missing == recipe_effect_code(dial_record(1))) ++missing;
    set = dial_set(h, 2);
    set[GRKIT_DIAL_SET_PAIR + 2] = 999;
    set[GRKIT_DIAL_SET_PAIR + 1] = 6;
    set[GRKIT_DIAL_SET_CORE] = GRKIT_DIAL_SET_EFFECT | missing;
    setting_store(h, GRKIT_CORE_TONE, 1);
    dial_to(DIAL_U(2));
    dial_fire();
    assert(DATE_STYLE == 0 && GUIDE_STYLE == 2 && h[GRKIT_HOST_GRAIN / 4] == 4 && h[GRKIT_HOST_FRAME_RATIO / 4] == 1);
    assert(!h[GRKIT_HOST_ACTIVE / 4] && recipe_fn_read(dial_record(0)) == 0);
    dial_to(DIAL_P);
    dial_fire();
    assert(h[GRKIT_HOST_ACTIVE / 4] == dial_record(0));
    /* A snapshot from before a setting that changes another (added_settings)
       gives its default, not the shared value. */
    set[GRKIT_DIAL_SET_PAIR] = settings_memory[2] = added_settings[0].of;
    settings_memory[5] = added_settings[0].id;
    setting_store(h, 1, 0);
    dial_to(DIAL_U(2));
    dial_fire();
    assert(DATE_STYLE == added_settings[0].value);
    dial_to(DIAL_P);
    dial_fire();
    assert(DATE_STYLE == 0);
}

/* Save Current Settings on the user mode that the dial is on: the snapshot
   is in effect at once, with nothing to set, and leaving restores the
   shared settings as they were at the save. */
static void a_save_on_the_dial_position_applies_at_once(void)
{
    volatile u32 *h = test_header;
    u32 table;
    dial_reset();
    dial_start(DIAL_U(1));
    assert(dial_base());
    dial_saved_settings();
    table = settings_memory[1];
    dial_save_as(1, "Here");
    assert(h[GRKIT_HOST_STATE_HOLD / 4] == 1 && services_word(h, SERVICES_DIAL + DIAL_ACTIVE)[0] == 1);
    assert(dial_saved_applies() && settings_memory[1] == table);
    /* A change in U1 is temporary; P comes back to the settings of the save,
       which were the shared settings then. */
    setting_store(h, GRKIT_CORE_GRAIN, 2);
    dial_to(DIAL_P);
    dial_fire();
    assert(dial_saved_applies() && !h[GRKIT_HOST_STATE_HOLD / 4]);
    /* A second save on U1 while it applies keeps the copy of the shared
       settings. */
    dial_saved_base();
    dial_to(DIAL_U(1));
    dial_fire();
    assert(dial_saved_applies());
    setting_store(h, 0, 0);
    dial_save_as(1, "Here");
    assert(services_word(h, SERVICES_DIAL + DIAL_ACTIVE)[0] == 1 && GUIDE_STYLE == 0);
    dial_to(DIAL_P);
    dial_fire();
    assert(dial_base());
    dial_to(DIAL_U(1));
    dial_fire();
    assert(GUIDE_STYLE == 0 && h[GRKIT_HOST_GRAIN / 4] == 4);
}

/* R3, R4, R7: Off of a position or of a user mode turns GRKit off there
   only, as a flag of the session: the modules stop as with the switch Off,
   the switch keeps its value, and no file saves it. */
static void the_mode_dial_turns_grkit_off_without_the_switch(void)
{
    volatile u32 *h = test_header;
    const Setting *dial;
    u32 changes, sets;
    dial_reset();
    dial_start(DIAL_P);
    assert(!manage_grkit_off(h) && !manage_stopped(h, 1));
    /* P Off on the dial at P: GRKit stops at once. */
    changes = h[GRKIT_HOST_STATE_CHANGES / 4];
    dial = dial_page_values(DIAL_ROW_P);
    assert(dial->select(h, 0, 1));
    assert(manage_grkit_off(h) && !manage_all_off(h) && !DIAL_SWITCH_OFF);
    assert(manage_stopped(h, 0) && manage_stopped(h, 1) && !h[GRKIT_HOST_CAPABILITIES / 4]);
    assert(h[GRKIT_HOST_STATE_CHANGES / 4] == changes && h[GRKIT_HOST_GRAIN / 4] == 1);
    /* Tv, On, runs with the shared settings; U1, On, too (R4). */
    dial_to(DIAL_TV);
    dial_fire();
    assert(!manage_grkit_off(h) && h[GRKIT_HOST_GRAIN / 4] == 1);
    dial_to(DIAL_U(1));
    dial_fire();
    assert(!manage_grkit_off(h));
    dial_to(DIAL_P);
    dial_fire();
    assert(manage_grkit_off(h) && !manage_all_off(h));
    /* P On: GRKit runs at once. */
    dial = dial_page_values(DIAL_ROW_P);
    assert(dial->select(h, 0, 0) && !manage_grkit_off(h) && !manage_stopped(h, 1));
    assert(h[GRKIT_HOST_CAPABILITIES / 4] == (manage_memory[MANAGE_ENTRY(0) + MANAGE_USES / 4] | manage_memory[MANAGE_ENTRY(1) + MANAGE_USES / 4]));
    /* U2 Off stops GRKit there only (R7); its slot stays as it is. */
    dial = dial_values_of(2);
    assert(dial->select(h, 0, DIAL_VALUE_OFF) && !manage_grkit_off(h));
    dial_to(DIAL_U(2));
    dial_fire();
    assert(manage_grkit_off(h) && !DIAL_SWITCH_OFF && !slot_saves && !slot_names);
    dial_to(DIAL_P);
    dial_fire();
    assert(!manage_grkit_off(h));
    /* Off of a user mode with a snapshot keeps it, and stops GRKit there
       without the snapshot: from the shared settings. */
    dial_saved_settings();
    dial_save_as(3, "Street");
    dial_saved_base();
    dial = dial_values_of(3);
    assert(dial->select(h, 0, DIAL_VALUE_OFF) && dial_has_set(h, 3));
    dial_to(DIAL_U(3));
    dial_fire();
    assert(manage_grkit_off(h) && dial_base());
    /* From a snapshot, a position that GRKit is off at restores the shared
       settings first. */
    dial = dial_values_of(3);
    assert(dial->select(h, 0, DIAL_VALUE_SNAPSHOT) && dial_saved_applies() && !manage_grkit_off(h));
    sets = h[GRKIT_HOST_DIAL_SET_CHANGES / 4];
    dial_to(DIAL_U(2));
    dial_fire();
    assert(manage_grkit_off(h) && dial_base() && h[GRKIT_HOST_DIAL_SET_CHANGES / 4] == sets);
}

/* R10: the Enable row of ADJ shows whether GRKit runs. At a position that
   the dial turned off, On there turns GRKit on until the dial goes to
   another position, and the switch keeps its value; elsewhere the row is
   the switch. The MENU row is always the switch. */
static void the_adj_enable_row_turns_grkit_on_until_the_dial_moves(void)
{
    volatile u32 *h = test_header;
    const Setting *dial;
    dial_reset();
    dial_start(DIAL_P);
    dial_positions(1);
    assert(manage_grkit_off(h));
    /* ADJ shows Off; MENU shows the switch On. */
    assert(switch_checked(h, 0) && !switch_checked(h, 1) && !switch_committed(h));
    assert(switch_settings[0].get(h) == 0);
    /* On in ADJ: GRKit runs, the switch stays On, nothing saves. */
    switch_apply(h, 1);
    assert(!manage_grkit_off(h) && !manage_stopped(h, 1) && !DIAL_SWITCH_OFF && switch_committed(h));
    /* The firmware applies P again: the dial did not move, so GRKit runs. */
    dial_to(DIAL_P);
    dial_fire();
    assert(!manage_grkit_off(h));
    /* Tv: GRKit is off again. */
    dial_to(DIAL_TV);
    dial_fire();
    assert(manage_grkit_off(h) && !DIAL_SWITCH_OFF);
    /* Off in ADJ there is the switch, which saves; On then sets the switch
       On and turns GRKit on at Tv until the dial moves. */
    switch_apply(h, 0);
    assert(DIAL_SWITCH_OFF == 1 && manage_all_off(h));
    switch_apply(h, 1);
    assert(!DIAL_SWITCH_OFF && !manage_grkit_off(h));
    dial_to(DIAL_P);
    dial_fire();
    assert(manage_grkit_off(h));
    /* The MENU row sets the switch only: On at P keeps GRKit off there. */
    switch_settings[0].set(h, 1);
    assert(DIAL_SWITCH_OFF == 1);
    switch_settings[0].set(h, 0);
    assert(!DIAL_SWITCH_OFF && manage_grkit_off(h));
    /* Where the dial does not turn GRKit off, the ADJ row is the switch. */
    dial = dial_page_values(DIAL_ROW_P);
    assert(dial->select(h, 0, 0) && !manage_grkit_off(h));
    switch_apply(h, 0);
    assert(DIAL_SWITCH_OFF == 1 && switch_checked(h, 0));
    switch_apply(h, 1);
    assert(!DIAL_SWITCH_OFF && switch_checked(h, 1));
}

/* R1 and R2: the switch is absolute, and the dial never changes it. With
   the switch Off, no position does anything; Off on a snapshot restores the
   shared settings, and On lands again. */
static void the_switch_stops_the_dial_and_the_dial_keeps_the_switch(void)
{
    volatile u32 *h = test_header;
    dial_reset();
    dial_start(DIAL_P);
    dial_saved_settings();
    dial_save_as(2, "Street");
    dial_saved_base();
    /* The switch Off: U2 applies nothing and holds nothing. */
    switch_settings[0].set(h, 1);
    dial_to(DIAL_U(2));
    dial_fire();
    assert(DIAL_SWITCH_OFF == 1 && !h[GRKIT_HOST_STATE_HOLD / 4] && !services_word(h, SERVICES_DIAL + DIAL_ACTIVE)[0]);
    assert(h[GRKIT_HOST_GRAIN / 4] == 1);
    /* On lands again at once: U2 applies its snapshot, and the switch stays
       On. */
    switch_settings[0].set(h, 0);
    assert(dial_saved_applies() && h[GRKIT_HOST_STATE_HOLD / 4] == 1 && !DIAL_SWITCH_OFF);
    /* Off on the snapshot restores the shared settings and releases the
       file at once. */
    switch_settings[0].set(h, 1);
    assert(DIAL_SWITCH_OFF == 1 && !h[GRKIT_HOST_STATE_HOLD / 4] && h[GRKIT_HOST_GRAIN / 4] == 1 && GUIDE_STYLE == 2);
    /* With the switch Off, P Off sets no flag: the switch stops GRKit. */
    const Setting *dial = dial_page_values(DIAL_ROW_P);
    assert(dial->select(h, 0, 1) && !services_word(h, SERVICES_DIAL + DIAL_SUSPENDED)[0] && manage_grkit_off(h));
    dial_to(DIAL_P);
    dial_fire();
    assert(!services_word(h, SERVICES_DIAL + DIAL_SUSPENDED)[0] && DIAL_SWITCH_OFF == 1);
    /* No position changes the switch: a snapshot holds no switch. */
    switch_settings[0].set(h, 0);
    for (u32 i = 0; i < GRKIT_DIAL_SET_PAIRS; ++i) assert(dial_set(h, 2)[GRKIT_DIAL_SET_PAIR + 2 * i] != DIAL_ID(DIAL_SWITCH_HANDLE));
    dial_to(DIAL_U(2));
    dial_fire();
    dial_to(DIAL_U(1));
    dial_fire();
    assert(!DIAL_SWITCH_OFF && !manage_grkit_off(h));
    dial_to(DIAL_P);
    dial_fire();
    assert(!DIAL_SWITCH_OFF && manage_grkit_off(h));
    /* Before the first shooting screen, a change of the switch acts on no
       position. */
    dial_reset();
    switch_settings[0].set(h, 1);
    switch_settings[0].set(h, 0);
    assert(!dial_timer_ids && !services_word(h, SERVICES_DIAL + DIAL_AT)[0]);
}

/* R1 and R2 on a snapshot: the switch, Enable at Start, and Distance Unit
   remain global. They also keep a copy in the file of
   the user modes (runtime/manage.h: manage_copy), each as its value + 1,
   which the loader saves independently of the main file. Off of the dial and On in
   ADJ where the dial turned GRKit off are not the switch and change no
   copy. Enable at Start is setting 13 and Distance Unit setting 14. */
static volatile u32 *manage_copy_word(u32 w) { return test_header + GRKIT_HOST_MANAGE_COPY / 4 + w; }
static void the_switch_saves_on_a_snapshot(void)
{
    volatile u32 *h = test_header;
    const Setting *dial;
    u32 sets;
    dial_reset();
    settings_memory[0] = 15;
    settings_memory[2 + 13 * 3] = DIAL_ID(13);
    settings_memory[2 + 13 * 3 + 1] = MANAGE_START_KEEP;
    settings_memory[2 + 13 * 3 + 2] = MANAGE_START_VALUES;
    settings_memory[2 + 14 * 3] = DIAL_ID(14);
    settings_memory[2 + 14 * 3 + 2] = MANAGE_UNIT_VALUES;
    manage_memory[MANAGE_START / 4] = 13 + 1;
    manage_memory[MANAGE_UNIT / 4] = 14 + 1;
    dial_start(DIAL_P);
    dial_saved_settings();
    dial_save_as(3, "Street");
    dial_saved_base();
    /* Enable at Start Keep Last; the switch Off on P: the copy has the three
       settings. */
    sets = h[GRKIT_HOST_DIAL_SET_CHANGES / 4];
    switch_settings[0].set(h, 1);
    assert(DIAL_SWITCH_OFF == 1 && h[GRKIT_HOST_DIAL_SET_CHANGES / 4] == sets + 1);
    assert(*manage_copy_word(GRKIT_MANAGE_COPY_SWITCH) == 2 &&
           *manage_copy_word(GRKIT_MANAGE_COPY_START) == MANAGE_START_KEEP + 1 &&
           *manage_copy_word(GRKIT_MANAGE_COPY_UNIT) == MANAGE_UNIT_METERS + 1);
    /* U3, its snapshot, with the switch Off: nothing applies. The switch On
       there applies the snapshot and marks the temporary state, and the copy
       saves the switch. */
    dial_to(DIAL_U(3));
    dial_fire();
    assert(!h[GRKIT_HOST_STATE_HOLD / 4]);
    switch_settings[0].set(h, 0);
    assert(dial_saved_applies() && h[GRKIT_HOST_STATE_HOLD / 4] == 1 && !DIAL_SWITCH_OFF);
    assert(*manage_copy_word(GRKIT_MANAGE_COPY_SWITCH) == 1 && h[GRKIT_HOST_DIAL_SET_CHANGES / 4] == sets + 2);
    /* Enable at Start and Distance Unit save there too; the same value again
       changes nothing. */
    core_settings[0].set(h, MANAGE_START_OFF);
    assert(*manage_copy_word(GRKIT_MANAGE_COPY_START) == MANAGE_START_OFF + 1 && h[GRKIT_HOST_DIAL_SET_CHANGES / 4] == sets + 3);
    core_settings[1].set(h, MANAGE_UNIT_FEET);
    assert(*manage_copy_word(GRKIT_MANAGE_COPY_UNIT) == MANAGE_UNIT_FEET + 1 && h[GRKIT_HOST_DIAL_SET_CHANGES / 4] == sets + 4);
    core_settings[1].set(h, MANAGE_UNIT_FEET);
    switch_settings[0].set(h, 0);
    assert(h[GRKIT_HOST_DIAL_SET_CHANGES / 4] == sets + 4 && h[GRKIT_HOST_STATE_HOLD / 4] == 1);
    /* Off of the dial at P is not the switch: no copy changes, also when
       On in ADJ turns GRKit on there. */
    dial = dial_page_values(DIAL_ROW_P);
    assert(dial->select(h, 0, 1));
    dial_to(DIAL_P);
    dial_fire();
    sets = h[GRKIT_HOST_DIAL_SET_CHANGES / 4];
    assert(manage_grkit_off(h) && !manage_all_off(h) && *manage_copy_word(GRKIT_MANAGE_COPY_SWITCH) == 1);
    switch_apply(h, 1);
    assert(!manage_grkit_off(h) && h[GRKIT_HOST_DIAL_SET_CHANGES / 4] == sets && *manage_copy_word(GRKIT_MANAGE_COPY_SWITCH) == 1);
    /* Off in ADJ there is the switch, and saves. */
    switch_apply(h, 0);
    assert(*manage_copy_word(GRKIT_MANAGE_COPY_SWITCH) == 2 && h[GRKIT_HOST_DIAL_SET_CHANGES / 4] == sets + 1);
}

/* R8: a user mode whose slot the person saved, renamed, or cleared in the
   native menu, or that the camera lost, loses its snapshot and becomes On.
   The core checks at a start, when the page opens, and when
   the dial lands on the user mode. It never writes or clears a slot. */
static void the_mode_dial_lets_go_of_a_changed_slot(void)
{
    volatile u32 *h = test_header;
    u32 names, sets;
    dial_reset();
    dial_start(DIAL_P);
    dial_saved_settings();
    dial_save_as(1, "Street");
    dial_save_as(2, "Night");
    dial_saved_base();
    /* At a start, the slots hold what the core saved: nothing changes. */
    sets = h[GRKIT_HOST_DIAL_SET_CHANGES / 4];
    names = slot_names;
    dial_start(DIAL_P);
    assert(dial_has_set(h, 1) && dial_has_set(h, 2) && h[GRKIT_HOST_DIAL_SET_CHANGES / 4] == sets);
    assert(slot_saves == 2 && slot_names == names);
    /* A slot saved since with another name, and one that is not registered,
       as after a native clear or a battery pull: the core forgets both
       snapshots at the start, the file saves, and the slots stay. */
    memcpy(record_memory + TEST_NAME(1), "Mine", 5);
    record_memory[TEST_REGIST(2)] = 0;
    dial_start(DIAL_P);
    assert(!dial_has_set(h, 1) && !dial_has_set(h, 2) && h[GRKIT_HOST_DIAL_SET_CHANGES / 4] > sets);
    assert(dial_value(h, 1) == GRKIT_DIAL_VALUE_ON && !dial_slot_record(h, 1)[GRKIT_DIAL_SLOT_NAME]);
    assert(!dial_slot_record(h, 1)[GRKIT_DIAL_SLOT_VALUE] && !dial_slot_record(h, 2)[GRKIT_DIAL_SLOT_VALUE]);
    assert(slot_saves == 2 && slot_names == names && !strcmp((const char *)record_memory + TEST_NAME(1), "Mine"));
    for (u32 w = 0; w < GRKIT_DIAL_SET_WORDS; ++w) assert(!dial_set(h, 1)[w]);
    /* At a landing: U1, whose slot changed, does what P does. */
    dial_saved_settings();
    dial_save_as(1, "Street");
    dial_saved_base();
    memcpy(record_memory + TEST_NAME(1), "Mine", 5);
    dial_to(DIAL_U(1));
    dial_fire();
    assert(dial_base() && !dial_has_set(h, 1) && dial_value(h, 1) == GRKIT_DIAL_VALUE_ON);
    /* A user mode with Off keeps Off when it loses its snapshot. */
    dial_to(DIAL_P);
    dial_fire();
    dial_save_as(1, "Street");
    const Setting *dial = dial_values_of(1);
    assert(dial->select(h, 0, DIAL_VALUE_OFF));
    memcpy(record_memory + TEST_NAME(1), "Mine", 5);
    dial_start(DIAL_P);
    assert(!dial_has_set(h, 1) && dial_value(h, 1) == GRKIT_DIAL_VALUE_OFF);
    /* While the firmware loads the settings of the dial position, the check
       of the page waits for the timer of the dial. */
    dial_save_as(2, "Night");
    memcpy(record_memory + TEST_NAME(2), "Mine", 5);
    dial_loaded = 0;
    dial_page_opens(h);
    assert(dial_has_set(h, 2) && services_word(h, SERVICES_DIAL + DIAL_SYNC)[0] && dial_timer_ms == DIAL_RETRY_MS);
    dial_loaded = 1;
    dial_fire();
    assert(!dial_has_set(h, 2) && !services_word(h, SERVICES_DIAL + DIAL_SYNC)[0]);
    /* The check of the page on the user mode whose snapshot applies: the
       shared settings come back when the timer lands again. */
    dial_to(DIAL_P);
    dial_fire();
    dial_saved_settings();
    dial_save_as(2, "Night");
    dial_saved_base();
    dial_to(DIAL_U(2));
    dial_fire();
    assert(dial_saved_applies());
    memcpy(record_memory + TEST_NAME(2), "Mine", 5);
    dial_page_opens(h);
    assert(!dial_has_set(h, 2) && dial_value(h, 2) == GRKIT_DIAL_VALUE_ON);
    dial_fire();
    assert(dial_base());
    dial_to(DIAL_P);
    dial_fire();
    /* GR III can give two user modes one box. A save for U2, whose box U1
       has too, writes a box that no user mode has and that is not registered
       (box 2 is registered), and then gives it to U2: U1 keeps its box and
       its snapshot. The confirm names U2 only. */
    dial_save_as(1, "Street");
    slot_of[2] = 1;
    assert(record_memory[TEST_REGIST(2)] && !record_memory[TEST_REGIST(4)]);
    dial_save_as(2, "Night");
    assert(same((const u16 *)recipe_text_at(h, RECIPE_BOX_AT), "Overwrite U2?"));
    assert(slot_of[2] == 4 && slot_named(4, "Night") && slot_named(1, "Street"));
    assert(dial_slot_intact(h, 1) && dial_slot_intact(h, 2) && slot_assign_saves == slot_saves);
    /* Without such a box, the save writes the shared box, the confirm names
       each user mode that has it, and U1 loses its snapshot by the save. A
       registered box that no user mode has stays. */
    slot_of[2] = 1;
    record_memory[TEST_REGIST(5)] = record_memory[TEST_REGIST(6)] = 1;
    memcpy(record_memory + TEST_NAME(5), "Mine", 5);
    dial_save_as(2, "Night");
    assert(same((const u16 *)recipe_text_at(h, RECIPE_BOX_AT), "Overwrite U1/U2?"));
    assert(slot_of[2] == 1 && slot_named(1, "Night") && slot_named(5, "Mine"));
    assert(dial_has_set(h, 2) && !dial_has_set(h, 1));
    /* A name of an earlier build (no snapshot) and an unknown value are
       On. */
    dial_slot_record(h, 3)[GRKIT_DIAL_SLOT_VALUE] = 1234;
    assert(dial_value(h, 3) == GRKIT_DIAL_VALUE_ON);
    dial_slot_record(h, 3)[GRKIT_DIAL_SLOT_VALUE] = GRKIT_DIAL_VALUE_SNAPSHOT;
    assert(dial_value(h, 3) == GRKIT_DIAL_VALUE_ON);
}

/* The native save of the current settings in a slot, which runs the hook of
   the save first, as DIAL_SLOT_SAVE does. */
static void native_save(u32 slot) { DIAL_SLOT_SAVE(slot); }
/* A native save of the slot of a user mode ends its snapshot at once, also
   when it keeps the name and the registered flag of the slot: the hook of the
   save sees it, where the check of the name cannot. A save of another slot
   changes nothing, and Off stays. */
static void a_native_save_ends_the_snapshot_of_its_slot(void)
{
    volatile u32 *h = test_header;
    u32 sets;
    dial_reset();
    dial_start(DIAL_P);
    dial_saved_settings();
    dial_save_as(1, "Street");
    dial_save_as(2, "Night");
    dial_saved_base();
    /* A save of slot 3, which holds no snapshot, changes nothing. */
    sets = h[GRKIT_HOST_DIAL_SET_CHANGES / 4];
    native_save(3);
    assert(dial_has_set(h, 1) && dial_has_set(h, 2) && h[GRKIT_HOST_DIAL_SET_CHANGES / 4] == sets);
    /* A save of the slot of U1 with its name and flag kept: the slot is
       intact by its name, yet U1 forgets its snapshot at once and the file
       saves. The slot keeps the new settings, and U2 its snapshot. */
    record_memory[0] = 0x22;
    native_save(1);
    assert(slot_mark[1] == 0x22 && slot_named(1, "Street"));
    assert(!dial_has_set(h, 1) && dial_value(h, 1) == GRKIT_DIAL_VALUE_ON);
    assert(!dial_slot_record(h, 1)[GRKIT_DIAL_SLOT_NAME] && h[GRKIT_HOST_DIAL_SET_CHANGES / 4] > sets);
    assert(dial_has_set(h, 2) && dial_slot_intact(h, 2));
    /* At the dial, U1 does what P does, and U2 applies its snapshot. */
    dial_to(DIAL_U(1));
    dial_fire();
    assert(dial_base());
    dial_to(DIAL_U(2));
    dial_fire();
    assert(dial_saved_applies());
    /* On U2, a save of its slot sets no setting before the firmware copies
       the settings: the snapshot leaves when the timer lands again. */
    native_save(2);
    assert(!dial_has_set(h, 2) && dial_value(h, 2) == GRKIT_DIAL_VALUE_ON);
    assert(dial_saved_applies() && dial_timer_ms == DIAL_RETRY_MS);
    dial_fire();
    assert(dial_base());
    /* Save Current Settings keeps its new snapshot after its own save, on
       the dial position too, also while its snapshot applies: the land of
       the timer then changes nothing. */
    dial_saved_settings();
    dial_save_as(2, "Night");
    assert(dial_has_set(h, 2) && dial_value(h, 2) == GRKIT_DIAL_VALUE_SNAPSHOT && dial_slot_intact(h, 2));
    assert(dial_saved_applies() && services_word(h, SERVICES_DIAL + DIAL_ACTIVE)[0] == 2);
    dial_save_as(2, "Night");
    dial_fire();
    assert(dial_has_set(h, 2) && dial_value(h, 2) == GRKIT_DIAL_VALUE_SNAPSHOT && dial_slot_intact(h, 2));
    assert(dial_saved_applies() && services_word(h, SERVICES_DIAL + DIAL_ACTIVE)[0] == 2);
    /* A user mode with Off keeps Off. */
    dial_to(DIAL_P);
    dial_fire();
    dial_save_as(1, "Street");
    assert(dial_values_of(1)->select(h, 0, DIAL_VALUE_OFF));
    native_save(1);
    assert(!dial_has_set(h, 1) && dial_value(h, 1) == GRKIT_DIAL_VALUE_OFF);
}

static void the_mode_dial_acts_once_where_the_dial_stays(void)
{
    volatile u32 *h = test_header;
    u32 first;
    dial_reset();
    dial_start(DIAL_P);
    dial_saved_settings();
    dial_save_as(1, "Street");
    dial_saved_base();
    dial_values_of(3)->select(h, 0, DIAL_VALUE_OFF);
    /* A fast pass U1, U2, U3: each move starts the timer again, and only the
       last one acts. U3 turns GRKit off. */
    dial_to(DIAL_U(1));
    first = dial_timer_ids;
    dial_to(DIAL_U(2));
    dial_to(DIAL_U(3));
    assert(dial_timer_cancels >= 2 && dial_base() && !manage_grkit_off(h));
    /* A timer that a move replaced does nothing. */
    ui_timer_fired(0, first);
    assert(dial_base() && !manage_grkit_off(h));
    dial_fire();
    assert(manage_grkit_off(h) && !DIAL_SWITCH_OFF && dial_base());
    /* While the firmware loads the settings of the user mode, the timer
       tries again, a bounded number of times, and then gives up. */
    dial_loaded = 0;
    dial_to(DIAL_U(1));
    dial_fire();
    assert(dial_timer_ms == DIAL_RETRY_MS && dial_base());
    for (u32 i = 2; i < DIAL_TRIES; ++i) dial_fire();
    assert(services_word(h, SERVICES_DIAL + DIAL_TIMER)[0] == dial_timer_ids);
    dial_fire();
    assert(!services_word(h, SERVICES_DIAL + DIAL_TIMER)[0] && dial_base());
    /* The next move tries again from the start. */
    dial_to(DIAL_U(1));
    dial_fire();
    dial_loaded = 1;
    dial_fire();
    assert(dial_saved_applies() && h[GRKIT_HOST_STATE_HOLD / 4] == 1);
    /* A change of the page while the firmware loads the settings lands
       when the timer finds them, also on the same position. */
    dial_loaded = 0;
    dial_values_of(1)->select(h, 0, DIAL_VALUE_OFF);
    assert(dial_saved_applies() && services_word(h, SERVICES_DIAL + DIAL_AT)[0] == DIAL_AT_AGAIN);
    dial_loaded = 1;
    dial_fire();
    assert(dial_base() && manage_grkit_off(h));
}

/* The settings of P/Av/Tv/M and those of a user mode are not the same, so an
   undo step of one never writes into the other: a move of the dial into or
   out of a user mode, and a snapshot that ends in place, drop the steps and
   the last recipe. A move among P/Av/Tv/M keeps them. */
static void undo_steps_stay_with_their_settings(void)
{
    volatile u32 *h = test_header;
    dial_reset();
    dial_start(DIAL_P);
    dial_saved_settings();
    dial_save_as(2, "Street");
    dial_saved_base();
    /* From P to a user mode without a snapshot, and to one with it. */
    for (u32 u = 1; u <= 2; ++u) {
        assert(recipe_apply(h, 1) == RECIPE_READY && h[GRKIT_HOST_GRAIN / 4] == 4);
        dial_to(DIAL_TV);
        dial_fire();
        assert(recipe_undo_count(h) == 1);
        dial_to(DIAL_U(u));
        dial_fire();
        assert(!recipe_undo_count(h) && !recipe_last(h));
        dial_to(DIAL_P);
        dial_fire();
        setting_store(h, GRKIT_CORE_GRAIN, 1);
        assert(dial_base());
    }
    /* From a snapshot to P, whose settings the state file keeps. */
    dial_to(DIAL_U(2));
    dial_fire();
    assert(recipe_apply(h, 0) == RECIPE_READY && recipe_undo_count(h) == 1);
    dial_to(DIAL_P);
    dial_fire();
    recipe_undo(h);
    assert(dial_base());
    /* The switch Off ends a snapshot without a move of the dial. */
    dial_to(DIAL_U(2));
    dial_fire();
    assert(recipe_apply(h, 0) == RECIPE_READY && recipe_undo_count(h) == 1);
    manage_set_all_off(h, 1);
    assert(!recipe_undo_count(h));
}

/* At a start the firmware sends no dial event: the first shooting screen
   starts the timer, and its end lands where the dial is. */
static void the_mode_dial_lands_at_a_start(void)
{
    volatile u32 *h = test_header;
    dial_reset();
    dial_start(DIAL_P);
    dial_saved_settings();
    dial_save_as(2, "Street");
    dial_saved_base();
    services_word(h, SERVICES_DIAL + DIAL_AT)[0] = 0;
    dial_code = DIAL_U(2);
    menu_viewfinder(VIEWFINDER_READY);
    assert(dial_timer_ms == DIAL_RETRY_MS);
    dial_fire();
    assert(dial_saved_applies() && h[GRKIT_HOST_STATE_HOLD / 4] == 1);
    /* A start at P with P Off stops GRKit there. */
    dial_reset();
    h[GRKIT_HOST_DIAL_SHARED_OFF / 4] = 1U << DIAL_P;
    dial_start(DIAL_P);
    assert(manage_grkit_off(h) && !manage_all_off(h));
    /* A start with the switch Off does nothing. */
    dial_reset();
    h[GRKIT_HOST_DIAL_SHARED_OFF / 4] = 1U << DIAL_P;
    DIAL_SWITCH_OFF = 1;
    manage_off_changed(h);
    dial_start(DIAL_P);
    assert(!services_word(h, SERVICES_DIAL + DIAL_SUSPENDED)[0] && DIAL_SWITCH_OFF == 1);
}

/* The file of an older build has 1 for GRKit off at P/Av/Tv/M, where a
   user mode that did what they do was off too. At the first shooting
   screen, or when the Mode Dial page opens, each of these positions gets
   its bit, each user mode that is On becomes Off, a snapshot stays, and the
   file saves: each position does what it did. */
static void an_older_dial_file_keeps_what_each_position_does(void)
{
    volatile u32 *h = test_header;
    u32 all = 0, sets;
    for (u32 i = 0; i < DIAL_SHARED_COUNT; ++i) all |= dial_shared_bit(i);
    assert(!(all & DIAL_SHARED_ALL_OFF) && all & 1U << DIAL_P && all & 1U << DIAL_TV);
    /* At a start. */
    dial_reset();
    h[GRKIT_HOST_DIAL_SHARED_OFF / 4] = 1;
    dial_start(DIAL_TV);
    assert(h[GRKIT_HOST_DIAL_SHARED_OFF / 4] == all && h[GRKIT_HOST_DIAL_SET_CHANGES / 4] == 1);
    assert(manage_grkit_off(h) && !manage_all_off(h));
    for (u32 u = 1; u <= GRKIT_DIAL_USER_MODES; ++u) assert(dial_value(h, u) == GRKIT_DIAL_VALUE_OFF);
    dial_to(DIAL_U(1));
    dial_fire();
    assert(manage_grkit_off(h));
    /* A move of the dial before the first shooting screen lands before the
       upgrade: the dial lands again after it. */
    dial_reset();
    h[GRKIT_HOST_DIAL_SHARED_OFF / 4] = 1;
    dial_to(DIAL_TV);
    dial_fire();
    assert(!manage_grkit_off(h));
    dial_start(DIAL_TV);
    assert(h[GRKIT_HOST_DIAL_SHARED_OFF / 4] == all && manage_grkit_off(h));
    /* When the page opens: U2 keeps its snapshot, U3 Off stays Off. */
    dial_reset();
    dial_start(DIAL_P);
    dial_saved_settings();
    dial_save_as(2, "Street");
    dial_saved_base();
    dial_slot_record(h, 3)[GRKIT_DIAL_SLOT_VALUE] = GRKIT_DIAL_VALUE_OFF;
    h[GRKIT_HOST_DIAL_SHARED_OFF / 4] = 1;
    sets = h[GRKIT_HOST_DIAL_SET_CHANGES / 4];
    dial_page_opens(h);
    assert(h[GRKIT_HOST_DIAL_SHARED_OFF / 4] == all && h[GRKIT_HOST_DIAL_SET_CHANGES / 4] == sets + 1);
    assert(dial_value(h, 1) == GRKIT_DIAL_VALUE_OFF && dial_value(h, 2) == GRKIT_DIAL_VALUE_SNAPSHOT);
    assert(dial_value(h, 3) == GRKIT_DIAL_VALUE_OFF);
    /* A file that is upgraded already changes nothing. */
    dial_page_opens(h);
    assert(h[GRKIT_HOST_DIAL_SET_CHANGES / 4] == sets + 1);
    dial_to(DIAL_U(2));
    dial_fire();
    assert(dial_saved_applies() && !manage_grkit_off(h));
}

/* The dial belongs to the core: it acts without a module that uses
   CORE.RECIPE and with the Recipes module Off, and the Mode Dial row shows
   in GRKit Settings without the Recipes page. */
static void the_mode_dial_belongs_to_the_core(void)
{
    volatile u32 *h = test_header;
    dial_reset();
    manage_memory[MANAGE_ENTRY(0) + MANAGE_USES / 4] = 0;
    h[GRKIT_HOST_CAPABILITIES / 4] &= ~GRKIT_CORE_RECIPE_BIT;
    DIAL_RECIPES_OFF = 1;
    manage_off_changed(h);
    assert(dial_enabled(h));
    dial_start(DIAL_P);
    dial_saved_settings();
    dial_save_as(2, "Street");
    dial_saved_base();
    dial_to(DIAL_U(2));
    dial_fire();
    assert(dial_saved_applies() && h[GRKIT_HOST_STATE_HOLD / 4] == 1);
    dial_to(DIAL_P);
    dial_fire();
    assert(dial_base());
    /* GRKit Settings lists Mode Dial without a Recipes page. */
    settings_open(h, CORE_PAGE, 0);
    u32 d = 0;
    while (d < settings_rows(h) && core_row_setting(h, d) != dial_menu_setting()) ++d;
    assert(d < settings_rows(h));
}

/* The values of the dial are in the file of the user modes, not in the
   main state file: a restore of the shared settings keeps them, and they
   save while a snapshot applies. */
static void the_dial_values_survive_a_restore(void)
{
    volatile u32 *h = test_header;
    u32 sets;
    dial_reset();
    dial_start(DIAL_P);
    dial_saved_settings();
    dial_save_as(2, "Street");
    dial_saved_base();
    dial_to(DIAL_U(2));
    dial_fire();
    assert(h[GRKIT_HOST_STATE_HOLD / 4] == 1);
    /* On U2, P Off and U1 Off: the file of the user modes counts the
       changes, while the main file waits. */
    sets = h[GRKIT_HOST_DIAL_SET_CHANGES / 4];
    dial_page_values(DIAL_ROW_P)->select(h, 0, 1);
    dial_values_of(1)->select(h, 0, DIAL_VALUE_OFF);
    assert(h[GRKIT_HOST_DIAL_SET_CHANGES / 4] == sets + 2 && h[GRKIT_HOST_STATE_HOLD / 4] == 1);
    /* P restores the shared settings: the values stay. */
    dial_to(DIAL_P);
    dial_fire();
    dial_restore(h);
    assert(dial_shared_off(h, DIAL_P) && dial_value(h, 1) == GRKIT_DIAL_VALUE_OFF && dial_value(h, 2) == GRKIT_DIAL_VALUE_SNAPSHOT);
    assert(manage_grkit_off(h) && !h[GRKIT_HOST_STATE_HOLD / 4]);
    _Static_assert(GRKIT_HOST_DIAL_SHARED_OFF == GRKIT_HOST_DIAL_SLOTS + 4 * GRKIT_HOST_DIAL_SLOTS_WORDS,
                   "The row of P/Av/Tv/M follows the user modes in their file");
}

static void record_index_finds_each_record_start(void)
{
    reset();
    /* record_index finds a record by its address as the scan over the
       records did: each record start, and no other address. */
    volatile u32 *h = test_header;
    const u32 count = h[GRKIT_HOST_COUNT / 4], records = h[GRKIT_HOST_RECORDS / 4];
    h[GRKIT_HOST_COUNT / 4] = GRKIT_TEXT_RECORDS;
    h[GRKIT_HOST_RECORDS / 4] = 0x59005000;
    for (u32 at = 0x59005000 - 0x2000; at < 0x59005000 + (GRKIT_TEXT_RECORDS + 1) * GRKIT_RECORD_SIZE; at += 4) {
        u32 expected = GRKIT_TEXT_RECORDS;
        for (u32 i = 0; i < GRKIT_TEXT_RECORDS; ++i)
            if (at == 0x59005000 + i * GRKIT_RECORD_SIZE) expected = i;
        assert(record_index(h, at) == expected);
    }
    assert(record_index(h, 0) == GRKIT_TEXT_RECORDS);
    h[GRKIT_HOST_COUNT / 4] = 3;
    assert(record_index(h, 0x59005000 + 2 * GRKIT_RECORD_SIZE) == 2);
    assert(record_index(h, 0x59005000 + 3 * GRKIT_RECORD_SIZE) == GRKIT_TEXT_RECORDS);
    h[GRKIT_HOST_COUNT / 4] = count;
    h[GRKIT_HOST_RECORDS / 4] = records;
}

#ifdef FW_MENU_TABS
/* Three listed modules, and no row in place. */
static void install_tab_modules(void)
{
    reset();
    test_header[GRKIT_HOST_SERVICES / 4] = TEST_SERVICES;
    test_header[GRKIT_HOST_MANAGE / 4] = TEST_MANAGE;
    manage_memory[0] = 3;
    /* Module 0 has the page of Guides, so ADJ can show it. */
    for (u32 i = 0; i < 3; ++i) {
        manage_memory[MANAGE_ENTRY(i)] = i ? 52 : MANAGE_LOADED;
        manage_memory[MANAGE_ENTRY(i) + 1] = i ? 0 : TEST_PAGE + 2 * TEST_PAGE_SIZE + PAGE_TITLES;
        manage_memory[MANAGE_ENTRY(i) + MANAGE_LANGUAGES / 4] = i ? 0 : GRKIT_TEXT_LANGUAGES;
    }
}
/* The tab block of GRKit in the services block. */
static u32 tab_block(void) { return (u32)services_word(test_header, SERVICES_MENU + MENU_ROWS_TAB); }
/* The first MENU after INSTALL makes the rows of the GRKit tab: GRKit
   Settings, which has ADJ Order for the modules that ADJ shows, a row for
   each listed module in default order, the module files that did not load,
   and About GRKit, in three sections. */
static void the_tab_rows_follow_the_listed_modules(void)
{
    static const u32 kinds[] = {MENU_ROW_CORE, MENU_ROW_LISTED, MENU_ROW_LISTED, MENU_ROW_LISTED,
                                MENU_ROW_NOT_LOADED, MENU_ROW_GRKIT},
                     modules[] = {0, 0, 1, 2, 0, 0}, starts[] = {0, 1, 4};
    volatile u32 *h = test_header, *menu, title[2];
    u32 tab;
    install_tab_modules();
    manage_memory[MANAGE_OVERFLOW / 4] = 2;
    menu = services_word(h, SERVICES_MENU);
    tab = tab_block();
    menu_rows_install(h);
    assert(menu[MENU_ROWS_DONE / 4] && menu[MENU_ROWS_COUNT / 4] == 6);
    assert(HALF(tab, MENU_TAB_TITLE) == MENU_ROW_LABEL_TEXT && BYTE(tab, MENU_TAB_ROWS) == 6);
    assert(BYTE(tab, MENU_TAB_SECTIONS) == 3);
    for (u32 s = 0; s < 3; ++s)
        assert(HALF(tab, MENU_TAB_TITLES + 2 * s) == MENU_ROW_LABEL_TEXT && BYTE(tab, MENU_TAB_STARTS + s) == starts[s]);
    descriptor(title, grkit_title);
    assert(menu[MENU_ROWS_TITLE_AT / 4] == title[0] && menu[MENU_ROWS_TITLE_AT / 4 + 1] == title[1]);
    /* Each row: the filler and the target of its slot, and its kind and
       module. Not Loaded opens nothing. */
    for (u32 slot = 0; slot < 6; ++slot) {
        assert(WORD(tab, MENU_TAB_FILLERS + 8 * slot) == (u32)(unsigned long)fillers[slot]);
        assert(WORD(tab, MENU_TAB_TARGETS + 4 * slot) ==
               (kinds[slot] == MENU_ROW_NOT_LOADED ? MENU_TAB_NO_PAGE : MENU_ROW_TARGET + slot));
        assert(menu_row(h, slot)[MENU_ROW_KIND / 4] == kinds[slot] && menu_row(h, slot)[MENU_ROW_MODULE / 4] == modules[slot]);
    }
#ifdef MENU_TAB_PAGES
    assert(BYTE(tab, MENU_TAB_PAGES) == 1 && !BYTE(tab, MENU_TAB_PAGES + 1));
#endif
    /* The rows are made once. */
    BYTE(tab, MENU_TAB_ROWS) = 1;
    menu_rows_install(h);
    assert(BYTE(tab, MENU_TAB_ROWS) == 1);
    /* All modules and each other row fit the tab. */
    install_tab_modules();
    settings_memory[0] = 13;
    settings_memory[2 + 12 * 3 + 2] = 2;
    manage_memory[MANAGE_SWITCH / 4] = 12 + 1;
    manage_memory[0] = MANAGE_MODULES;
    for (u32 i = 3; i < MANAGE_MODULES; ++i) manage_memory[MANAGE_ENTRY(i)] = 52;
    manage_memory[MANAGE_OVERFLOW / 4] = 1;
    menu_rows_install(h);
    assert(menu[MENU_ROWS_COUNT / 4] == MENU_ROWS_SLOTS && BYTE(tab, MENU_TAB_ROWS) == MENU_ROWS_SLOTS);
    assert(menu_row(h, MENU_ROWS_SLOTS - 1)[MENU_ROW_KIND / 4] == MENU_ROW_GRKIT);
#ifdef MENU_TAB_PAGES
    assert(BYTE(tab, MENU_TAB_PAGES) == 3 && BYTE(tab, MENU_TAB_PAGES + 3) == 14);
#endif
    install_tab_modules();
    menu_rows_install(h);
    /* An update over Wi-Fi that waits shows Update first in GRKit
       Settings, and About GRKit reads Update and its version and opens the
       same page, whose confirm box opens with it. Cancel keeps the update
       waiting, Execute confirms it, and both return, as MENU does, to the page
       that opened the value page. Then it and About GRKit read Restart to
       apply. The test cannot show the box, so it calls its return. */
    h[GRKIT_HOST_UPDATE / 4] = GRKIT_UPDATE_WAITING;
    h[GRKIT_HOST_UPDATE_VERSION / 4] = 1U << 16 | 7U << 8 | 12U;
    assert(same(grkit_value(h), "Update 1.7.12"));
    assert(menu_rows_controller(h, MENU_ROW_TARGET) == SETTINGS_SUBMENU);
    assert(settings_rows(h) == 3 && same(core_page_settings[0].label(h), "Update") &&
           same(core_page_settings[1].label(h), "Mode Dial"));
    const Setting *update = core_row_setting(h, 0);
    assert(update == &update_setting && update->flags == SETTING_OWN_PAGE);
    assert(same(update->title(h), "Update 1.7.12") && update->values(h) == 1 && update->get(h) == 0 &&
           same(update->value_text(h, 0), "Install"));
    assert(!update->select(h, TEST_OBJECTS + 0x800U, SETTING_BACK));
    assert(update->select(h, TEST_OBJECTS + 0x800U, 0));
    assert(same((const u16 *)recipe_text_at(h, RECIPE_BOX_AT), "Install GRKit 1.7.12?"));
    volatile u32 *check = services_word(h, SERVICES_CHECK);
    check[CHECK_SETTING / 4] = 0;
    check[CHECK_RADIO / 4] = TEST_OBJECTS + 0x800U;
    check[CHECK_ID / 4] = settings_pages[0];
    MENU_OBJECT_WORD(TEST_OBJECTS + 0x800U, SETTINGS_RETURN_TARGET) = MENU_RETURN_CONTROLLER;
    controller_changes = 0;
    update_menu_done(0, 0);
    assert(h[GRKIT_HOST_UPDATE / 4] == GRKIT_UPDATE_WAITING && controller_changes == 1 &&
           controller_to == MENU_RETURN_CONTROLLER);
    update_menu_done(1, 0);
    assert(controller_changes == 2 && controller_from == TEST_OBJECTS + 0x800U &&
           controller_to == MENU_RETURN_CONTROLLER && controller_arg == CONTROLLER_BACK);
    /* From GRKit Settings, the value page returns there. */
    h[GRKIT_HOST_UPDATE / 4] = GRKIT_UPDATE_WAITING;
    MENU_OBJECT_WORD(TEST_OBJECTS + 0x800U, SETTINGS_RETURN_TARGET) = SETTINGS_SUBMENU;
    update_menu_done(1, 0);
    assert(controller_changes == 3 && controller_to == SETTINGS_SUBMENU);
    MENU_OBJECT_WORD(TEST_OBJECTS + 0x800U, SETTINGS_RETURN_TARGET) = 0;
    check[CHECK_RADIO / 4] = check[CHECK_ID / 4] = 0;
    assert(h[GRKIT_HOST_UPDATE / 4] == GRKIT_UPDATE_CONFIRMED && update->get(h) == 0 &&
           same(update->value_text(h, 0), "Restart to apply") && same(grkit_value(h), "Restart to apply"));
    /* A confirmed update asks nothing more. */
    assert(!update->select(h, TEST_OBJECTS + 0x800U, 0));
    /* With the canvas of the page, Execute keeps the box without buttons
       while the resident loader takes the confirmation, as MENU draws the
       rows only when the page starts. The test cannot show the box, so it
       sets it, and calls each step of the wait as its timer would. */
    volatile u32 *mode = ui_word(h, UI_MODE), *steps = ui_word(h, UI_VALUE);
    check[CHECK_RADIO / 4] = TEST_OBJECTS + 0x800U;
    check[CHECK_ID / 4] = settings_pages[0];
    MENU_OBJECT_WORD(TEST_OBJECTS + 0x800U, SETTINGS_RETURN_TARGET) = SETTINGS_SUBMENU;
    mode[0] = UI_WAIT;
    steps[0] = 0;
    update_menu_waited(TEST_OBJECTS + 0x800U);
    assert(mode[0] == UI_WAIT && update_wait_ids == 1 && ui_word(h, UI_TIMER)[0] == 0x30001U &&
           controller_changes == 3);
    ui_word(h, UI_TIMER)[0] = 0;
    /* The update is ready: the page returns, which reads Restart to apply. */
    h[GRKIT_HOST_UPDATE / 4] = GRKIT_UPDATE_READY;
    update_menu_waited(TEST_OBJECTS + 0x800U);
    assert(mode[0] == UI_NONE && controller_changes == 4 && controller_to == SETTINGS_SUBMENU);
    /* The service replaced the update: it waits again, and the page asks
       for the new version (without the canvas of the test, the box does not
       open and the page returns). */
    mode[0] = UI_WAIT;
    h[GRKIT_HOST_UPDATE / 4] = GRKIT_UPDATE_WAITING;
    h[GRKIT_HOST_UPDATE_VERSION / 4] = 1U << 16 | 7U << 8 | 13U;
    update_menu_waited(TEST_OBJECTS + 0x800U);
    assert(mode[0] == UI_NONE && same((const u16 *)recipe_text_at(h, RECIPE_BOX_AT), "Install GRKit 1.7.13?"));
    /* A loader that does not answer ends the wait after UPDATE_WAIT_TRIES. */
    mode[0] = UI_WAIT;
    h[GRKIT_HOST_UPDATE / 4] = GRKIT_UPDATE_CONFIRMED;
    steps[0] = UPDATE_WAIT_TRIES - 1U;
    controller_changes = 0;
    update_menu_waited(TEST_OBJECTS + 0x800U);
    assert(mode[0] == UI_NONE && controller_changes == 1);
    MENU_OBJECT_WORD(TEST_OBJECTS + 0x800U, SETTINGS_RETURN_TARGET) = 0;
    check[CHECK_RADIO / 4] = check[CHECK_ID / 4] = 0;
    h[GRKIT_HOST_UPDATE_VERSION / 4] = 1U << 16 | 7U << 8 | 12U;
    h[GRKIT_HOST_UPDATE / 4] = GRKIT_UPDATE_READY;
    assert(same(grkit_value(h), "Restart to apply"));
    /* Without a version, the texts leave it out. */
    h[GRKIT_HOST_UPDATE / 4] = GRKIT_UPDATE_WAITING;
    h[GRKIT_HOST_UPDATE_VERSION / 4] = 0;
    assert(same(grkit_value(h), "Update"));
    h[GRKIT_HOST_UPDATE / 4] = 0;
    /* GRKit Settings has Mode Dial, then ADJ Order, which opens its page;
       MENU there returns to GRKit Settings. */
    assert(menu_rows_controller(h, MENU_ROW_TARGET) == SETTINGS_SUBMENU);
    assert(h[GRKIT_HOST_SETTINGS / 4] == CORE_PAGE + 1 && settings_page(h) == core_page_settings);
    assert(settings_rows(h) == 2 && same(core_page_settings[0].label(h), "Mode Dial") &&
           same(core_page_settings[1].label(h), "ADJ Order"));
    assert(settings_flags(h, core_page_settings, 1) == SETTING_ACTION);
    assert(core_row_setting(h, 1)->select(h, 0, 0) == MENU_ADJ_TARGET);
    services_word(h, SERVICES_MENU + MENU_ROWS_CURRENT)[0] = SETTINGS_SUBMENU;
    assert(menu_rows_controller(h, MENU_ADJ_TARGET) == SETTINGS_SUBMENU);
    assert(h[GRKIT_HOST_SETTINGS / 4] == (MANAGE_MODULE + 1 | SETTINGS_IN_CORE));
    assert(menu_rows_controller(h, SETTINGS_SUBMENU) == SETTINGS_SUBMENU);
    assert(h[GRKIT_HOST_SETTINGS / 4] == CORE_PAGE + 1);
    /* The cursor goes back to ADJ Order, row 1 here. */
    assert(services_word(h, SERVICES_MENU + MENU_ROWS_BACK_ROW)[0] == 2);
    services_word(h, SERVICES_MENU + MENU_ROWS_BACK_ROW)[0] = 0;
    assert(menu_rows_controller(h, menu_return(h)) == menu_return(h));
    h[GRKIT_HOST_SETTINGS / 4] = 0;
    services_word(h, SERVICES_MENU + MENU_ROWS_CURRENT)[0] = 0;
    /* Without a module that ADJ can show, GRKit Settings has Mode Dial
       only: the mode dial belongs to the core. */
    install_tab_modules();
    manage_memory[MANAGE_ENTRY(0) + 1] = 0;
    menu_rows_install(h);
    assert(menu[MENU_ROWS_COUNT / 4] == 5 && menu_row(h, 0)[MENU_ROW_KIND / 4] == MENU_ROW_CORE &&
           menu_row(h, 1)[MENU_ROW_KIND / 4] == MENU_ROW_LISTED && menu_row(h, 4)[MENU_ROW_KIND / 4] == MENU_ROW_GRKIT);
    assert(menu_rows_controller(h, MENU_ROW_TARGET) == SETTINGS_SUBMENU && settings_rows(h) == 1 &&
           same(core_page_settings[0].label(h), "Mode Dial"));
    h[GRKIT_HOST_SETTINGS / 4] = 0;
}
/* A color-only module that a monochrome camera did not load gets no row; the
   rows of the other modules keep their module. */
static void a_color_only_module_gets_no_row(void)
{
    volatile u32 *h = test_header, *menu;
    install_tab_modules();
    manage_memory[MANAGE_ENTRY(1)] = MANAGE_COLOR_ONLY;
    menu = services_word(h, SERVICES_MENU);
    menu_rows_install(h);
    assert(menu[MENU_ROWS_COUNT / 4] == 4 && menu_row(h, 0)[MENU_ROW_KIND / 4] == MENU_ROW_CORE);
    assert(menu_row(h, 1)[MENU_ROW_KIND / 4] == MENU_ROW_LISTED && menu_row(h, 1)[MENU_ROW_MODULE / 4] == 0);
    assert(menu_row(h, 2)[MENU_ROW_KIND / 4] == MENU_ROW_LISTED && menu_row(h, 2)[MENU_ROW_MODULE / 4] == 2);
    assert(menu_row(h, 3)[MENU_ROW_KIND / 4] == MENU_ROW_GRKIT);
    assert(BYTE(tab_block(), MENU_TAB_ROWS) == 4);
}
/* While a module loaded, the tab starts with the GRKit switch, then
   GRKit Settings. OK on the switch opens its value page, and OK on GRKit
   Settings its page: Enable at Start, Display Settings, Mode Dial, then ADJ
   Order. Display Settings opens its page with Distance Unit, and MENU there
   returns to GRKit Settings. */
static void the_tab_starts_with_the_switch(void)
{
    static const u32 kinds[] = {MENU_ROW_SWITCH, MENU_ROW_CORE, MENU_ROW_LISTED, MENU_ROW_LISTED, MENU_ROW_LISTED,
                                MENU_ROW_GRKIT};
    volatile u32 *h = test_header, *menu;
    u32 n;
    /* The switch is setting 12, Enable at Start setting 13, and Distance
       Unit setting 14 (runtime/install_modules.h). */
    install_tab_modules();
    settings_memory[0] = 15;
    settings_memory[2 + 12 * 3 + 2] = 2;
    settings_memory[2 + 13 * 3 + 2] = MANAGE_START_VALUES;
    settings_memory[2 + 14 * 3 + 2] = MANAGE_UNIT_VALUES;
    manage_memory[MANAGE_SWITCH / 4] = 12 + 1;
    manage_memory[MANAGE_START / 4] = 13 + 1;
    manage_memory[MANAGE_UNIT / 4] = 14 + 1;
    menu = services_word(h, SERVICES_MENU);
    menu_rows_install(h);
    assert(menu[MENU_ROWS_COUNT / 4] == 6);
    for (u32 slot = 0; slot < 6; ++slot) assert(menu_row(h, slot)[MENU_ROW_KIND / 4] == kinds[slot]);
    /* The row, Enable GRKit, opens its value page at once: On, then Off,
       as the Enable of a module. */
    assert(menu_rows_controller(h, MENU_ROW_TARGET) == settings_pages[0]);
    assert(h[GRKIT_HOST_SETTINGS / 4] == SWITCH_MODULE + 1 && settings_page(h) == switch_settings);
    assert(same(switch_menu_label(h), "Enable GRKit"));
    assert(settings_rows(h) == 1 && same(switch_settings[0].label(h), "Enable GRKit"));
    assert(switch_settings[0].values(h) == 2 && same(switch_settings[0].value_text(h, 0), "On") &&
           same(switch_settings[0].value_text(h, 1), "Off"));
    switch_settings[0].set(h, 1);
    assert(switch_settings[0].get(h) == 1 && settings_memory[2 + 12 * 3 + 1] == 1);
    switch_settings[0].set(h, 0);
    /* GRKit Settings opens its page, titled GRKit Settings, with four rows:
       Enable at Start, the groups that have a setting, Mode Dial, and ADJ
       Order. */
    assert(same(core_settings_title(h), "GRKit Settings"));
    assert(menu_rows_controller(h, MENU_ROW_TARGET + 1) == SETTINGS_SUBMENU);
    assert(h[GRKIT_HOST_SETTINGS / 4] == CORE_PAGE + 1 && settings_page(h) == core_page_settings);
    assert(settings_rows(h) == 4 && same(core_page_settings[0].label(h), "Enable at Start") &&
           same(core_page_settings[1].label(h), "Display Settings") && same(core_page_settings[2].label(h), "Mode Dial") &&
           same(core_page_settings[3].label(h), "ADJ Order"));
    assert(core_row_setting(h, 0) == core_settings &&
           core_row_setting(h, 1) == core_group_settings + CORE_GROUP_DISPLAY &&
           core_row_setting(h, 2) == dial_menu_setting() && core_row_setting(h, 3) == &adj_order_setting);
    /* A group is a row of an action, which opens its page, titled with the
       group: Display Settings with Distance Unit. MENU there returns to
       GRKit Settings with the cursor on the group, row 1. */
    assert(settings_flags(h, core_page_settings, 1) == SETTING_ACTION);
    assert(core_row_setting(h, 1)->select(h, 0, 0) == MENU_GROUP_PAGE_TARGET + CORE_GROUP_DISPLAY);
    services_word(h, SERVICES_MENU + MENU_ROWS_CURRENT)[0] = SETTINGS_SUBMENU;
    assert(menu_rows_controller(h, MENU_GROUP_PAGE_TARGET + CORE_GROUP_DISPLAY) == SETTINGS_SUBMENU);
    assert(h[GRKIT_HOST_SETTINGS / 4] == (GROUP_PAGE(CORE_GROUP_DISPLAY) + 1 | SETTINGS_IN_CORE) &&
           settings_page(h) == core_group_page_settings);
    assert(same(core_group_label(h, CORE_GROUP_DISPLAY), "Display Settings"));
    assert(settings_rows(h) == 1 && same(core_group_page_settings[0].label(h), "Distance Unit") &&
           core_group_row(h, CORE_GROUP_DISPLAY, 0) == core_settings + 1 &&
           settings_flags(h, core_group_page_settings, 0) == 0);
    assert(menu_rows_controller(h, SETTINGS_SUBMENU) == SETTINGS_SUBMENU);
    assert(h[GRKIT_HOST_SETTINGS / 4] == CORE_PAGE + 1);
    assert(services_word(h, SERVICES_MENU + MENU_ROWS_BACK_ROW)[0] == 2);
    services_word(h, SERVICES_MENU + MENU_ROWS_BACK_ROW)[0] = 0;
    services_word(h, SERVICES_MENU + MENU_ROWS_CURRENT)[0] = 0;
    /* Enable at Start: On, Off, then Keep Last. A choice is a saved change
       for the next start, and the switch keeps its value in this session. */
    assert(core_settings[0].values(h) == 3 && same(core_settings[0].value_text(h, MANAGE_START_ON), "On") &&
           same(core_settings[0].value_text(h, MANAGE_START_OFF), "Off") &&
           same(core_settings[0].value_text(h, MANAGE_START_KEEP), "Keep Last"));
    assert(core_settings[0].get(h) == MANAGE_START_ON);
    n = h[GRKIT_HOST_STATE_CHANGES / 4];
    core_settings[0].set(h, MANAGE_START_OFF);
    assert(core_settings[0].get(h) == MANAGE_START_OFF && settings_memory[2 + 13 * 3 + 1] == MANAGE_START_OFF);
    assert(h[GRKIT_HOST_STATE_CHANGES / 4] == n + 1 && !manage_all_off(h));
    assert(same(start_value_text(h, start_value(h)), "Off"));
    core_settings[0].set(h, MANAGE_START_KEEP);
    assert(same(start_value_text(h, start_value(h)), "Keep Last"));
    core_settings[0].set(h, MANAGE_START_ON);
    /* Distance Unit: Meters, then Feet, a saved change that applies at once. */
    assert(core_settings[1].values(h) == 2 && same(core_settings[1].value_text(h, MANAGE_UNIT_METERS), "Meters") &&
           same(core_settings[1].value_text(h, MANAGE_UNIT_FEET), "Feet"));
    assert(core_settings[1].get(h) == MANAGE_UNIT_METERS && !unit_feet(h));
    n = h[GRKIT_HOST_STATE_CHANGES / 4];
    core_settings[1].set(h, MANAGE_UNIT_FEET);
    assert(unit_feet(h) && settings_memory[2 + 14 * 3 + 1] == MANAGE_UNIT_FEET && h[GRKIT_HOST_STATE_CHANGES / 4] == n + 1);
    core_settings[1].set(h, MANAGE_UNIT_METERS);
    h[GRKIT_HOST_SETTINGS / 4] = 0;
    /* Without the switch, as in safe mode, GRKit Settings has Display
       Settings, Mode Dial, and ADJ Order. */
    install_tab_modules();
    manage_memory[MANAGE_UNIT / 4] = 14 + 1;
    menu_rows_install(h);
    assert(menu[MENU_ROWS_COUNT / 4] == 5 && menu_row(h, 0)[MENU_ROW_KIND / 4] == MENU_ROW_CORE);
    assert(menu_rows_controller(h, MENU_ROW_TARGET) == SETTINGS_SUBMENU && settings_page(h) == core_page_settings &&
           settings_rows(h) == 3 && same(core_page_settings[0].label(h), "Display Settings"));
    h[GRKIT_HOST_SETTINGS / 4] = 0;
    /* Without Enable at Start and Distance Unit in the module list, GRKit
       Settings has Mode Dial and ADJ Order. */
    install_tab_modules();
    manage_memory[MANAGE_SWITCH / 4] = 12 + 1;
    menu_rows_install(h);
    assert(menu[MENU_ROWS_COUNT / 4] == 6 && menu_row(h, 1)[MENU_ROW_KIND / 4] == MENU_ROW_CORE);
}
/* Simplified Info. Battery is a row of Display Settings after Distance
   Unit: Off, as the camera, then On. A change saves, also in the copy of the
   file of the user modes. GRKit Settings has Enable at Start, Shooting
   Settings with Uncropped RAW, then Display Settings. */
static void battery_shows_in_the_simple_display(void)
{
    volatile u32 *h = test_header;
    u32 n;
    /* The switch is setting 12, Enable at Start setting 13, Distance Unit
       setting 14, Simplified Info. Battery setting 15, and Uncropped RAW
       setting 16. */
    install_tab_modules();
    settings_memory[0] = 17;
    settings_memory[2 + 12 * 3 + 2] = 2;
    settings_memory[2 + 13 * 3 + 2] = MANAGE_START_VALUES;
    settings_memory[2 + 14 * 3 + 2] = MANAGE_UNIT_VALUES;
    settings_memory[2 + 15 * 3 + 1] = 0;
    settings_memory[2 + 15 * 3 + 2] = MANAGE_BATTERY_VALUES;
    settings_memory[2 + 16 * 3 + 1] = MANAGE_RAW_OFF;
    settings_memory[2 + 16 * 3 + 2] = MANAGE_RAW_VALUES;
    manage_memory[MANAGE_SWITCH / 4] = 12 + 1;
    manage_memory[MANAGE_START / 4] = 13 + 1;
    manage_memory[MANAGE_UNIT / 4] = 14 + 1;
    manage_memory[MANAGE_BATTERY / 4] = 15 + 1;
    manage_memory[MANAGE_RAW / 4] = 16 + 1;
    menu_rows_install(h);
    assert(menu_rows_controller(h, MENU_ROW_TARGET + 1) == SETTINGS_SUBMENU && settings_page(h) == core_page_settings);
    assert(settings_rows(h) == 5 && same(core_page_settings[0].label(h), "Enable at Start") &&
           same(core_page_settings[1].label(h), "Shooting Settings") &&
           same(core_page_settings[2].label(h), "Display Settings") && same(core_page_settings[3].label(h), "Mode Dial") &&
           same(core_page_settings[4].label(h), "ADJ Order"));
    assert(core_group_rows(h, CORE_GROUP_SHOOTING) == 1 && core_group_row(h, CORE_GROUP_SHOOTING, 0) == core_settings + 2);
    services_word(h, SERVICES_MENU + MENU_ROWS_CURRENT)[0] = SETTINGS_SUBMENU;
    assert(menu_rows_controller(h, MENU_GROUP_PAGE_TARGET + CORE_GROUP_DISPLAY) == SETTINGS_SUBMENU &&
           settings_page(h) == core_group_page_settings);
    assert(settings_rows(h) == 2 && same(core_group_page_settings[0].label(h), "Distance Unit") &&
           same(core_group_page_settings[1].label(h), "Simplified Info. Battery"));
    assert(core_group_row(h, CORE_GROUP_DISPLAY, 1) == core_settings + 3);
    /* On, then Off, as Enable GRKit. */
    assert(core_group_page_settings[1].values(h) == 2 && same(core_group_page_settings[1].value_text(h, 0), "On") &&
           same(core_group_page_settings[1].value_text(h, 1), "Off"));
    assert(core_group_page_settings[1].get(h) == 1 && !battery_simple(h));
    n = h[GRKIT_HOST_STATE_CHANGES / 4];
    core_group_page_settings[1].set(h, 0);
    assert(battery_simple(h) && settings_memory[2 + 15 * 3 + 1] == 1 && h[GRKIT_HOST_STATE_CHANGES / 4] == n + 1);
    assert(test_header[GRKIT_HOST_MANAGE_COPY / 4 + GRKIT_MANAGE_COPY_BATTERY] == 1 + 1);
    /* A value out of range changes nothing. */
    core_group_page_settings[1].set(h, 2);
    assert(battery_simple(h));
    core_group_page_settings[1].set(h, 1);
    assert(!battery_simple(h) && test_header[GRKIT_HOST_MANAGE_COPY / 4 + GRKIT_MANAGE_COPY_BATTERY] == 0 + 1);
    services_word(h, SERVICES_MENU + MENU_ROWS_CURRENT)[0] = 0;
    h[GRKIT_HOST_SETTINGS / 4] = 0;
    /* With each row, an update that waits keeps ADJ Order as the eighth,
       and Focus Settings comes before Shutdown Screen. */
    h[GRKIT_HOST_UPDATE / 4] = GRKIT_UPDATE_WAITING;
    manage_memory[MANAGE_GOODBYE / 4] = 15 + 1;
    manage_memory[MANAGE_LOW_AF / 4] = 20 + 1;
    settings_memory[2 + 20 * 3 + 2] = MANAGE_FOCUS_VALUES;
    settings_start(h, CORE_PAGE);
    assert(settings_rows(h) == CORE_ROWS && core_row_setting(h, 0) == &update_setting &&
           core_row_setting(h, 4) == core_group_settings + CORE_GROUP_FOCUS &&
           same(core_page_settings[4].label(h), "Focus Settings") &&
           core_row_setting(h, 5) == core_group_settings + CORE_GROUP_SHUTDOWN &&
           same(core_page_settings[5].label(h), "Shutdown Screen") &&
           core_row_setting(h, 6) == dial_menu_setting() && core_row_setting(h, 7) == &adj_order_setting &&
           same(core_page_settings[7].label(h), "ADJ Order"));
    assert(menu_settings_row_controller(0, 7) == MENU_ACTION_TARGET + 7);
    manage_memory[MANAGE_GOODBYE / 4] = 0;
    manage_memory[MANAGE_LOW_AF / 4] = 0;
    h[GRKIT_HOST_UPDATE / 4] = 0;
    h[GRKIT_HOST_SETTINGS / 4] = 0;
    /* Without Distance Unit, Display Settings has Simplified Info. Battery
       only. */
    manage_memory[MANAGE_UNIT / 4] = 0;
    assert(core_group_rows(h, CORE_GROUP_DISPLAY) == 1 && core_group_row(h, CORE_GROUP_DISPLAY, 0) == core_settings + 3 &&
           !core_group_row(h, CORE_GROUP_DISPLAY, 1));
    /* Without either, GRKit Settings has no Display Settings row. */
    manage_memory[MANAGE_BATTERY / 4] = 0;
    assert(core_group_rows(h, CORE_GROUP_DISPLAY) == 0);
    core_refresh(h);
    for (u32 row = 0; row < core_rows(h); ++row)
        assert(core_row_setting(h, row) != core_group_settings + CORE_GROUP_DISPLAY);
    manage_memory[MANAGE_RAW / 4] = 0;
    /* Without the setting in the module list, the icon stays as the camera
       shows it. */
    settings_memory[2 + 15 * 3 + 1] = 1;
    assert(!battery_simple(h));
    settings_memory[2 + 15 * 3 + 1] = 0;
}
/* The page of CORE.WIRELESS in MENU, on a camera with the mailbox of the
   service. The test cannot show a box, so it reads WIRELESS_BOX and the text
   of the box. */
#define WIRELESS_CANVAS (TEST_OBJECTS + 0x800U)
static u32 wireless_command(u32 command, const u32 *words, u32 count)
{
    u32 length;
    return look_command(command, words, count, &length);
}
/* The service reports `state`, `done` of `total` photos, the request that it
   took, a detail, and the percent. */
static u32 wireless_reports(u32 state, u32 done, u32 total, u32 taken, u32 detail, u32 percent)
{
    const u32 words[] = {state, done, total, taken, detail, 121, percent};
    return wireless_command(GRKIT_CONTROL_WIRELESS_STATE, words, 7);
}
/* The service lists `n` names of one letter from 'a'. */
static u32 wireless_lists(u32 list, u32 flags, u32 n)
{
    u32 words[2 + 3 * GRKIT_WIRELESS_TEXT_BYTES / 4] = {list, flags};
    for (u32 i = 0; i < n; ++i) words[2 + i * GRKIT_WIRELESS_TEXT_BYTES / 4] = 'a' + i;
    return wireless_command(GRKIT_CONTROL_WIRELESS_LIST, words, 2 + n * GRKIT_WIRELESS_TEXT_BYTES / 4);
}
static u32 wireless_requests(void) { return wireless_word(test_header, WIRELESS_REQUEST)[0]; }
/* The box that shows has a text that starts with `starts`. */
static int wireless_boxed(u32 box, const char *starts)
{
    volatile u16 *text = recipe_text_at(test_header, RECIPE_BOX_AT);
    if (wireless_word(test_header, WIRELESS_BOX)[0] != box) return 0;
    for (u32 i = 0; starts[i]; ++i) if (text[i] != (u8)starts[i]) return 0;
    return 1;
}
/* The firmware changes to controller `id` and starts it. */
static void wireless_changes_to(u32 id)
{
    volatile u32 *h = test_header;
    id = menu_settings_controller(id);
    if (id == check_word(h, CHECK_ID)[0]) wireless_page_starts(h, WIRELESS_CANVAS);
}
/* The page opens row `row`, and the person goes back from there. */
static void wireless_opens_row(u32 row)
{
    settings_open(test_header, LISTED_PAGE, 0);
    wireless_changes_to(wireless_page_id(test_header, row));
    assert(wireless_page(test_header) == row);
}
static void wireless_goes_back(void)
{
    controller_changes = 0;
    if (!wireless_key(test_header, WIRELESS_CANVAS, EV_SWITCH, 1))
        wireless_settings[wireless_page(test_header)].select(test_header, WIRELESS_CANVAS, SETTING_BACK);
    assert(controller_changes == 1 && controller_to == SETTINGS_SUBMENU);
    wireless_changes_to(SETTINGS_SUBMENU);
    assert(wireless_page(test_header) == WIRELESS_ROWS);
}
static u32 wireless_ok(void) { return wireless_key(test_header, WIRELESS_CANVAS, EV_CONFIRM, 0); }
static void wireless_ticks(u32 n)
{
    while (n--) {
        assert(wireless_word(test_header, WIRELESS_TIMER)[0]);
        ui_timer_fired(0, wireless_word(test_header, WIRELESS_TIMER)[0]);
    }
}
/* The person selects network row `row`, and OK in its box opens the keyboard. */
static void wireless_asks_password(u32 row)
{
    wireless_test_row = row;
    wireless_settings[WIRELESS_ROW_NETWORK].select(test_header, WIRELESS_CANVAS, row);
    wireless_ticks(WIRELESS_PRESS_TICKS);
    assert(wireless_ok() && !wireless_word(test_header, WIRELESS_BOX)[0] && controller_to == KEYBOARD_CONTROLLER);
}
static void wireless_types(volatile u32 *h, const char *typed)
{
    strcpy((char *)ui_word(h, UI_KEYBOARD_TEXT), typed);
    ui_word(h, UI_KEYBOARD_RESULT)[0] = UI_KEYBOARD_OK;
    ui_word(h, UI_KEYBOARD)[0] = 0;
    /* The host cannot call a callback that the 32-bit word holds. */
    ui_word(h, UI_KEYBOARD_DONE)[0] = 0;
#ifdef TEST_KEYBOARD_MODEL
    BYTE(TEST_KEYBOARD_MODEL, KEYBOARD_MODEL_FUNCTION) = 0;
#endif
    wireless_password_typed(ui_word(h, UI_KEYBOARD_ARG)[0]);
}
static void wireless_reset(void)
{
    volatile u32 *h = test_header;
    reset();
    install_module_list();
    h[GRKIT_HOST_SERVICES / 4] = TEST_SERVICES;
    install_page(4, "Wireless Transfer", 0, 0, GRKIT_CORE_WIRELESS, 19);
    *page_at(TEST_PAGE + 4 * TEST_PAGE_SIZE + PAGE_FLAGS) |= PAGE_MENU_ONLY;
    h[GRKIT_HOST_CAPABILITIES / 4] |= GRKIT_CORE_WIRELESS_BIT;
    services_word(h, SERVICES_MENU + MENU_ROWS_LISTED)[0] = 0;
    services_word(h, SERVICES_MENU + MENU_ROWS_PAGE)[0] = 4;
    services_word(h, SERVICES_MENU + MENU_ROWS_CURRENT)[0] = SETTINGS_SUBMENU;
    check_word(h, CHECK_RADIO)[0] = WIRELESS_CANVAS;
    h[GRKIT_HOST_CONTROL_WORD / 4] = 1;
    wlan_set = wireless_executes = wlan_on_value = 0;
}
/* The wireless LAN is on, and the page has its settings and 24 photos. */
static void wireless_reset_ready(u32 airdrop, u32 network)
{
    u32 saved[GRKIT_CONTROL_WIRELESS_SETTINGS_BYTES / 4] = {0};
    wireless_reset();
    wlan_on_value = test_header[GRKIT_HOST_WLAN / 4] = 1;
    saved[GRKIT_WIRELESS_NETWORK * GRKIT_WIRELESS_TEXT_BYTES / 4] = network ? 'n' : 0;
    saved[GRKIT_WIRELESS_METHOD * GRKIT_WIRELESS_TEXT_BYTES / 4] = airdrop ? 'A' : 0;
    assert(!wireless_command(GRKIT_CONTROL_WIRELESS_SETTINGS, saved, sizeof(saved) / 4));
}
static void wireless_reset_searching(u32 airdrop)
{
    wireless_reset_ready(airdrop, 1);
    wireless_opens_row(WIRELESS_ROW_SEND);
    assert(wireless_requests() == GRKIT_WIRELESS_COUNT && !wireless_word(test_header, WIRELESS_BOX)[0]);
    assert(!wireless_reports(GRKIT_WIRELESS_IDLE, 0, 24, GRKIT_WIRELESS_COUNT, 0, 0));
    assert(wireless_requests() == GRKIT_WIRELESS_FIND && !wireless_word(test_header, WIRELESS_BOX)[0]);
    assert(!wireless_reports(GRKIT_WIRELESS_SEARCHING, 0, 24, GRKIT_WIRELESS_FIND, 0, 0));
}
/* Send Photos shows its list while the wireless LAN turns on, asks for a
   network, and goes on to the devices; the camera turns its wireless LAN off after the person leaves
   the page of the module. */
static void wireless_leads_to_the_devices(void)
{
    volatile u32 *h = test_header;
    const Setting *send = wireless_settings, *network = send + WIRELESS_ROW_NETWORK;
    u32 rows, none[GRKIT_CONTROL_WIRELESS_SETTINGS_BYTES / 4] = {0};
    wireless_reset();
    /* ADJ has no place for the module, and without the mailbox it has no rows. */
    assert(!(visible_modules(h) >> 4 & 1));
    h[GRKIT_HOST_CONTROL_WORD / 4] = 0;
    wireless_listed_settings(h, &rows);
    assert(!rows);
    h[GRKIT_HOST_CONTROL_WORD / 4] = 1;
    settings_open(h, LISTED_PAGE, 0);
    assert(settings_rows(h) == 1 + WIRELESS_ROWS && same(listed_label(h, 0), "Enable") &&
           same(listed_label(h, 1), "Send Photos") && same(listed_label(h, 2), "Send With") &&
           same(listed_label(h, 3), "Wi-Fi Network"));
    /* The open page of the module turns it on, unless the module is off. */
    setting_store(h, manage_off_handle(h, 0), 1);
    wireless_opens(h);
    assert(!wlan_set && !wireless_requests() && !send->value_text(h, send->get(h))[0]);
    setting_store(h, manage_off_handle(h, 0), 0);
    wireless_opens(h);
    assert(wlan_set == 2 && wireless_requests() == GRKIT_WIRELESS_COUNT && same(send->value_text(h, send->get(h)), "Connecting") &&
           same(network->value_text(h, WIRELESS_VALUE_STATE), "Connecting"));
    wireless_ticks(WIRELESS_LAN_TICKS);
    assert(!send->value_text(h, send->get(h))[0]);
    wireless_opens_row(WIRELESS_ROW_SEND);
    assert(wlan_set == 2 && !wireless_word(h, WIRELESS_BOX)[0] && same(send->title(h), "Choose Device"));
    assert(send->values(h) == 1 && same(send->value_text(h, 0), "Searching") && send->select(h, WIRELESS_CANVAS, 0));
    /* No service answers: the page says so, and any key leaves. */
    wireless_ticks(WIRELESS_LAN_TICKS);
    assert(wireless_boxed(WIRELESS_BOX_NOTE, "Wireless LAN did not start") && wireless_test_guides == WIRELESS_GUIDE_HIDDEN);
    wireless_goes_back();
    services_word(h, SERVICES_MENU + MENU_ROWS_CURRENT)[0] = 0;
    wireless_ticks(1);
    assert(wlan_set == 1 && !wireless_word(h, WIRELESS_TIMER)[0]);
    /* The service starts. No photo has a reservation. */
    wireless_opens_row(WIRELESS_ROW_SEND);
    wlan_on_value = 1;
    menu_timers_due();
    assert(!wireless_command(GRKIT_CONTROL_WIRELESS_SETTINGS, none, sizeof(none) / 4));
    assert(!wireless_reports(GRKIT_WIRELESS_IDLE, 0, 0, GRKIT_WIRELESS_COUNT, 0, 0));
    assert(wireless_boxed(WIRELESS_BOX_NOTE, "None Reserved") && same(send->value_text(h, send->get(h)), "None Reserved"));
    /* It stays while the page of the module shows, and goes off after that. */
    wireless_goes_back();
    wireless_ticks(WIRELESS_LAN_TICKS);
    assert(wlan_set == 2);
    services_word(h, SERVICES_MENU + MENU_ROWS_CURRENT)[0] = 0;
    wireless_ticks(1);
    assert(wlan_set == 1);
    wlan_on_value = 0;
    menu_timers_due();
    wireless_word(h, WIRELESS_LOADED)[0] = 0;
    wireless_opens_row(WIRELESS_ROW_METHOD);
    assert(send[WIRELESS_ROW_METHOD].values(h) == 1 && same(send[WIRELESS_ROW_METHOD].value_text(h, 0), "Connecting"));
    assert(send[WIRELESS_ROW_METHOD].select(h, WIRELESS_CANVAS, 0) && wireless_page(h) == WIRELESS_ROW_METHOD);
    wlan_on_value = 1;
    menu_timers_due();
    /* The rows of the module say that their values come. */
    assert(same(send->value_text(h, send->get(h)), "Connecting") && same(network->value_text(h, WIRELESS_VALUE_STATE), "Connecting"));
    wireless_word(h, WIRELESS_LOADED)[0] = 1;
    wireless_ticks(1);
    assert(wlan_set == 2 && !wireless_word(h, WIRELESS_BOX)[0]);
    wireless_goes_back();
    wireless_ticks(WIRELESS_LAN_TICKS);
    assert(wlan_set == 2);
    /* Without a network, the page goes on to the networks. */
    wireless_opens_row(WIRELESS_ROW_SEND);
    controller_changes = 0;
    assert(!wireless_reports(GRKIT_WIRELESS_IDLE, 0, 24, GRKIT_WIRELESS_COUNT, 0, 0));
    assert(same(send->value_text(h, send->get(h)), "24 (3 min)") && !wireless_word(h, WIRELESS_BOX)[0]);
    assert(controller_changes == 1 && controller_to == wireless_page_id(h, WIRELESS_ROW_NETWORK));
    wireless_changes_to(controller_to);
    assert(wireless_requests() == GRKIT_WIRELESS_SCAN && same(network->value_text(h, 0), "Searching") && network->values(h) == 1);
    assert(!wireless_lists(GRKIT_WIRELESS_LIST_NETWORKS, 0, 0) && !wireless_requests());
    /* OK on the row searches again. A list that nobody waits for is late. */
    assert(!wireless_lists(GRKIT_WIRELESS_LIST_NETWORKS, 0, 2) && same(network->value_text(h, 0), "Search Again"));
    network->select(h, WIRELESS_CANVAS, 0);
    assert(wireless_requests() == GRKIT_WIRELESS_SCAN && !wireless_lists(GRKIT_WIRELESS_LIST_NETWORKS, 0, 2));
    assert(network->values(h) == 3 && same(network->value_text(h, 0), "Search Again") && same(network->value_text(h, 2), "b"));
    /* A box asks for the password. MENU closes it, and OK opens the keyboard. */
    check_list(h, CHECK_PAGE_RADIO)[0] = 1;
    wireless_test_row = 2;
    network->select(h, WIRELESS_CANVAS, 2);
    assert(wireless_boxed(WIRELESS_BOX_ASK, "b\nEnter the Wi-Fi password") && wireless_ok() && wireless_word(h, WIRELESS_BOX)[0]);
    assert(wireless_key(h, WIRELESS_CANVAS, EV_SWITCH, 1) && !wireless_word(h, WIRELESS_BOX)[0]);
    assert(controller_to == wireless_page_id(h, WIRELESS_ROW_NETWORK) && network->cursor(h) == 2);
    wireless_asks_password(2);
    /* A short password says so and keeps the page; a good one goes on. */
    wireless_changes_to(KEYBOARD_CONTROLLER);
    wireless_types(h, "short");
    wireless_changes_to(wireless_page_id(h, WIRELESS_ROW_NETWORK));
    assert(wireless_boxed(WIRELESS_BOX_PASSWORD, "Wrong Password") && !wireless_has_network(h));
    assert(wireless_ok() && wireless_page(h) == WIRELESS_ROW_NETWORK);
    wireless_asks_password(2);
    wireless_changes_to(KEYBOARD_CONTROLLER);
    wireless_types(h, "secret pass");
    wireless_changes_to(wireless_page_id(h, WIRELESS_ROW_NETWORK));
    check_list(h, CHECK_PAGE_RADIO)[0] = 0;
    assert(wireless_page(h) == WIRELESS_ROW_SEND && same(network->value_text(h, network->get(h)), "b"));
    assert(wireless_text(h, GRKIT_WIRELESS_PASSWORD)[10] == 's' && wireless_requests() == GRKIT_WIRELESS_COUNT);
    assert(!wireless_reports(GRKIT_WIRELESS_IDLE, 0, 24, GRKIT_WIRELESS_COUNT, 0, 0) && wireless_requests() == GRKIT_WIRELESS_FIND);
    wireless_goes_back();
    assert(wireless_requests() == GRKIT_WIRELESS_STOP);
    /* Forget Network is the last row. The network of the camera has a dot, and
       stays when a search does not find it. */
    assert(!wireless_reports(GRKIT_WIRELESS_IDLE, 0, 24, GRKIT_WIRELESS_STOP, 0, 0));
    wireless_opens_row(WIRELESS_ROW_NETWORK);
    assert(network->values(h) == 4 && network->value_text(h, 1)[0] == 0x2022 && network->value_text(h, 1)[2] == 'b');
    assert(same(network->value_text(h, 2), "a") && same(network->value_text(h, 3), "Forget Network"));
    network->select(h, WIRELESS_CANVAS, 0);
    assert(network->values(h) == 3 && network->value_text(h, 1)[2] == 'b' && !wireless_lists(GRKIT_WIRELESS_LIST_NETWORKS, 0, 1));
    assert(network->values(h) == 4 && network->value_text(h, 1)[2] == 'b' && same(network->value_text(h, 2), "a"));
    network->select(h, WIRELESS_CANVAS, network->values(h) - 1);
    assert(!wireless_has_network(h) && wireless_requests() == GRKIT_WIRELESS_COUNT);
    wireless_changes_to(SETTINGS_SUBMENU);
    /* AirDrop needs no network, so its row goes. */
    send[WIRELESS_ROW_METHOD].select(h, WIRELESS_CANVAS, 1);
    wireless_listed_settings(h, &rows);
    assert(rows == WIRELESS_ROW_NETWORK && same(send[WIRELESS_ROW_METHOD].value_text(h, wireless_airdrop(h)), "AirDrop"));
}
/* The cursor stays on a device, and leaves a row that another text takes. */
static void wireless_keeps_the_cursor(void)
{
    volatile u32 *h = test_header, *list = check_list(h, CHECK_PAGE_RADIO);
    const u32 *cursor = (const u32 *)wireless_word(h, WIRELESS_CURSOR);
    wireless_reset_searching(0);
    list[0] = 1;
    wireless_test_row = 1;
    assert(!wireless_lists(GRKIT_WIRELESS_LIST_RECEIVERS, 0, 1) && !*cursor);
    assert(!wireless_lists(GRKIT_WIRELESS_LIST_RECEIVERS, 0, 2) && *cursor == 1);
    wireless_test_row = 2;
    assert(!wireless_lists(GRKIT_WIRELESS_LIST_RECEIVERS, 0, 1) && !*cursor);
    list[0] = 0;
}
/* A send draws the value of its MENU row again, from its column, and leaves a
   view that shows a row of the camera. */
static void wireless_draws_its_menu_row(void)
{
    volatile u32 *h = test_header, *menu = services_word(h, SERVICES_MENU), *row = menu_row(h, 0);
    const u32 view = TEST_OBJECTS + 0x900, count = menu[MENU_ROWS_COUNT / 4], current = menu[MENU_ROWS_CURRENT / 4];
    u32 kept[MENU_ROW_SIZE / 4], i;
    wireless_reset();
    for (i = 0; i < MENU_ROW_SIZE / 4; ++i) kept[i] = row[i];
    menu[MENU_ROWS_COUNT / 4] = 1;
    menu[MENU_ROWS_CURRENT / 4] = MENU_OPEN_SHOOTING;
    row[MENU_ROW_KIND / 4] = MENU_ROW_LISTED;
    manage_memory[MANAGE_ENTRY(0) + 1] = TEST_PAGE + 4 * TEST_PAGE_SIZE + PAGE_TITLES;
    row[MENU_ROW_MODULE / 4] = 0;
    row[MENU_ROW_VALUE / 4] = view;
    wireless_word(h, WIRELESS_COLUMN)[0] = 440;
    MENU_OBJECT_HALF(view, STRING_VIEW_TEXT) = 0x123;
    value_moved[0] = 0;
    menu_wireless_row(h);
    assert(!value_moved[0]);
    MENU_OBJECT_HALF(view, STRING_VIEW_TEXT) = (unsigned short)MENU_ROW_VALUE_TEXT;
    menu_wireless_row(h);
    assert(value_moved[0] == (int)view && value_moved[1] == 440 && value_moved[2] == VALUE_COLUMN);
    for (i = 0; i < MENU_ROW_SIZE / 4; ++i) row[i] = kept[i];
    menu[MENU_ROWS_COUNT / 4] = count;
    menu[MENU_ROWS_CURRENT / 4] = current;
}
#ifdef REMOTE_USB
/* The shooting screen of GR IV ends the wireless LAN. A send keeps it, and
   GRKit then ends it, also when the person had turned it on. */
static void wireless_send_keeps_the_lan(void)
{
    volatile u32 *h = test_header;
    const u32 model = TEST_OBJECTS + 0x900U;
    MENU_OBJECT_BYTE(model, REMOTE_USB) = 0;
    wireless_reset_searching(1);
    assert(!menu_wireless_keeps_lan(model));
    assert(!wireless_reports(GRKIT_WIRELESS_SENDING, 3, 24, GRKIT_WIRELESS_START, 0, 12));
    wireless_goes_back();
    services_word(h, SERVICES_MENU + MENU_ROWS_CURRENT)[0] = 0;
    MENU_OBJECT_BYTE(model, REMOTE_USB) = 1;
    assert(!menu_wireless_keeps_lan(model) && !wireless_word(h, WIRELESS_LAN_OURS)[0]);
    MENU_OBJECT_BYTE(model, REMOTE_USB) = 0;
    assert(menu_wireless_keeps_lan(model));
    assert(!wireless_reports(GRKIT_WIRELESS_DONE, 24, 24, 0, 0, 100) && !menu_wireless_keeps_lan(model));
    wireless_ticks(WIRELESS_END_TICKS);
    assert(wlan_set == 1);
}
#endif
/* The person chooses a device, and boxes show the send to its end. */
static void wireless_shows_a_send(void)
{
    volatile u32 *h = test_header;
    const Setting *send = wireless_settings;
    wireless_reset_searching(0);
    /* A report of the search has no count. */
    wireless_word(h, WIRELESS_COUNTED)[0] = 0;
    assert(same(send->title(h), "Choose Device (24)") && same(send->value_text(h, 0), "Searching"));
    assert(send->values(h) == 2 && same(send->value_text(h, 1), "Open LocalSend"));
    assert(send->select(h, WIRELESS_CANVAS, 1) && !wireless_requests());
    /* The device of the last send waits in its row until the search finds it. */
    assert(!wireless_lists(GRKIT_WIRELESS_LIST_RECEIVERS, GRKIT_WIRELESS_LIST_AWAY, 2));
    assert(send->values(h) == 3 && same(send->value_text(h, 1), "a ...") && same(send->value_text(h, 2), "b"));
    assert(!wireless_ok() && send->select(h, WIRELESS_CANVAS, 1) && wireless_requests() == GRKIT_WIRELESS_START);
    assert(wireless_boxed(WIRELESS_BOX_SEND, "Connecting") && wireless_text(h, GRKIT_WIRELESS_RECEIVER)[0] == 'a');
    wireless_reset_searching(0);
    assert(!wireless_lists(GRKIT_WIRELESS_LIST_RECEIVERS, GRKIT_WIRELESS_LIST_AWAY, 2));
    assert(!wireless_ok() && send->select(h, WIRELESS_CANVAS, 2) && wireless_requests() == GRKIT_WIRELESS_START);
    assert(wireless_boxed(WIRELESS_BOX_SEND, "Connecting") && same(wireless_guide_text(h), "Stop"));
    assert(wireless_test_guides == (WIRELESS_GUIDE_RETURN | WIRELESS_GUIDE_STOP));
    /* The same press can come again. The program took the choice while it
       still searched. */
    assert(wireless_ok() && wireless_requests() == GRKIT_WIRELESS_START);
    assert(!wireless_reports(GRKIT_WIRELESS_SEARCHING, 0, 24, GRKIT_WIRELESS_START, 0, 0));
    assert(!wireless_reports(GRKIT_WIRELESS_CONNECTING, 0, 24, 0, GRKIT_WIRELESS_DETAIL_ACCEPT, 0));
    assert(wireless_boxed(WIRELESS_BOX_SEND, "Accept on Device"));
    assert(!wireless_reports(GRKIT_WIRELESS_SENDING, 3, 24, 0, 0, 12));
    assert(wireless_boxed(WIRELESS_BOX_SEND, "Sending 4/24") && same(send->value_text(h, send->get(h)), "Sending 12%"));
    assert(same(wireless_listed_value(h), "Sending 12%"));
    /* Stop asks first. Cancel, or MENU, keeps the send. */
    wireless_ticks(WIRELESS_PRESS_TICKS);
    assert(wireless_ok() && wireless_boxed(WIRELESS_BOX_STOP, "Stop sending?") && !wireless_guide_text(h) && !wireless_test_guides);
    assert(!wireless_reports(GRKIT_WIRELESS_SENDING, 4, 24, 0, 0, 16) && wireless_boxed(WIRELESS_BOX_STOP, "Stop sending?"));
    assert(wireless_ok() && wireless_boxed(WIRELESS_BOX_SEND, "Sending 5/24") && same(wireless_guide_text(h), "Stop") && !wireless_requests());
    /* MENU leaves the send in the background, and its page shows it again. */
    wireless_goes_back();
    assert(wireless_running(h) && !wireless_requests());
    wireless_opens_row(WIRELESS_ROW_SEND);
    assert(wireless_boxed(WIRELESS_BOX_SEND, "Sending 5/24"));
    assert(!wireless_reports(GRKIT_WIRELESS_DONE, 24, 24, 0, 0, 100));
    assert(wireless_boxed(WIRELESS_BOX_END, "24 sent") && same(send->value_text(h, send->get(h)), "Done"));
    /* The box of a good send ends without a key. */
    controller_changes = 0;
    wireless_ticks(WIRELESS_DONE_TICKS - 1U);
    assert(!controller_changes);
    wireless_ticks(1);
    assert(controller_changes == 1 && controller_to == SETTINGS_SUBMENU);
    wireless_changes_to(SETTINGS_SUBMENU);
    assert(!wlan_set);
    /* Execute stops the send. */
    wireless_reset_searching(0);
    assert(!wireless_lists(GRKIT_WIRELESS_LIST_RECEIVERS, 0, 1) && send->select(h, WIRELESS_CANVAS, 1));
    assert(!wireless_reports(GRKIT_WIRELESS_SENDING, 3, 24, GRKIT_WIRELESS_START, 0, 12));
    wireless_ticks(WIRELESS_PRESS_TICKS);
    wireless_executes = 1;
    assert(wireless_ok() && wireless_ok() && wireless_requests() == GRKIT_WIRELESS_STOP && controller_to == SETTINGS_SUBMENU);
    /* A late report leaves the stop. */
    assert(!wireless_reports(GRKIT_WIRELESS_SENDING, 4, 24, 0, 0, 16) && wireless_requests() == GRKIT_WIRELESS_STOP);
}
/* A failure says why, and a network that did not work leads to the networks. */
static void wireless_says_why_a_send_failed(void)
{
    volatile u32 *h = test_header;
    const Setting *send = wireless_settings;
    wireless_reset_searching(0);
    assert(!wireless_reports(GRKIT_WIRELESS_FAILED, 0, 24, 0, GRKIT_WIRELESS_DETAIL_PASSWORD, 0));
    assert(wireless_boxed(WIRELESS_BOX_END, "Wrong Password") && same(wireless_guide_text(h), "Wi-Fi"));
    assert(wireless_ok() && controller_to == wireless_page_id(h, WIRELESS_ROW_NETWORK));
    /* The row of the page keeps the reason until the next send. */
    wireless_changes_to(SETTINGS_SUBMENU);
    wireless_opens(h);
    assert(!wireless_requests() && same(send->value_text(h, send->get(h)), "Wrong Password"));
    /* A device that does not answer. */
    wireless_reset_searching(0);
    assert(!wireless_lists(GRKIT_WIRELESS_LIST_RECEIVERS, GRKIT_WIRELESS_LIST_AWAY, 1) && send->select(h, WIRELESS_CANVAS, 1));
    assert(!wireless_reports(GRKIT_WIRELESS_FAILED, 0, 24, GRKIT_WIRELESS_START, GRKIT_WIRELESS_DETAIL_NO_RECEIVER, 0));
    assert(wireless_boxed(WIRELESS_BOX_END, "Open LocalSend"));
    wireless_reset_searching(1);
    assert(!wireless_lists(GRKIT_WIRELESS_LIST_RECEIVERS, 0, 1) && send->select(h, WIRELESS_CANVAS, 1));
    assert(!wireless_reports(GRKIT_WIRELESS_FAILED, 0, 24, GRKIT_WIRELESS_START, GRKIT_WIRELESS_DETAIL_NO_RECEIVER, 0));
    assert(wireless_boxed(WIRELESS_BOX_END, "Set AirDrop to Everyone"));
    /* AirDrop marks the name of the last device, which another can have. */
    wireless_reset_searching(1);
    assert(same(send->value_text(h, 1), "Set AirDrop to Everyone"));
    wireless_text(h, GRKIT_WIRELESS_RECEIVER)[0] = 'a';
    assert(!wireless_lists(GRKIT_WIRELESS_LIST_RECEIVERS, GRKIT_WIRELESS_LIST_ENDED, 2));
    assert(send->value_text(h, 1)[0] == 0x2022 && same(send->value_text(h, 2), "b") && same(send->value_text(h, 0), "Search Again"));
    assert(send->select(h, WIRELESS_CANVAS, 0) && wireless_requests() == GRKIT_WIRELESS_FIND && send->values(h) == 2);
    assert(!wireless_reports(GRKIT_WIRELESS_SEARCHING, 0, 24, GRKIT_WIRELESS_FIND, 0, 0));
    assert(!wireless_lists(GRKIT_WIRELESS_LIST_RECEIVERS, GRKIT_WIRELESS_LIST_ENDED, 1));
    /* Some photos went. */
    assert(send->select(h, WIRELESS_CANVAS, 1) && wireless_text(h, GRKIT_WIRELESS_RECEIVER)[0] == 'a');
    assert(!wireless_reports(GRKIT_WIRELESS_FAILED, 5, 24, GRKIT_WIRELESS_START, GRKIT_WIRELESS_DETAIL_DECLINED, 0));
    assert(wireless_boxed(WIRELESS_BOX_END, "5 sent\nDeclined") && wireless_test_guides == WIRELESS_GUIDE_HIDDEN);
    controller_changes = 0;
    wireless_ticks(WIRELESS_DONE_TICKS);
    assert(!controller_changes);
    /* After the search, a page without a key ends. */
    wireless_reset_searching(1);
    wireless_ticks(WIRELESS_KEY_TICKS);
    assert(!wireless_lists(GRKIT_WIRELESS_LIST_RECEIVERS, GRKIT_WIRELESS_LIST_ENDED, 1));
    wireless_ticks(WIRELESS_KEY_TICKS - 1U);
    assert(!wireless_key(h, WIRELESS_CANVAS, EV_DOWN, 0));
    wireless_ticks(WIRELESS_KEY_TICKS - 1U);
    controller_changes = 0;
    wireless_ticks(1);
    assert(controller_changes == 1 && controller_to == SETTINGS_SUBMENU && wireless_requests() == GRKIT_WIRELESS_STOP);
    /* The service found no program. */
    wireless_reset();
    wlan_on_value = h[GRKIT_HOST_WLAN / 4] = 1;
    wireless_opens_row(WIRELESS_ROW_SEND);
    assert(!wireless_reports(GRKIT_WIRELESS_FAILED, 0, 0, GRKIT_WIRELESS_COUNT, GRKIT_WIRELESS_DETAIL_PROGRAM, 0));
    assert(wireless_boxed(WIRELESS_BOX_END, "Not Installed"));
}
/* The wireless LAN that the page turned on goes off after a send in the
   background, and not after the person used its switch. */
static void wireless_turns_its_lan_off(void)
{
    volatile u32 *h = test_header;
    for (u32 person = 0; person < 2; ++person) {
        wireless_reset_searching(1);
        wireless_word(h, WIRELESS_LAN_OURS)[0] = 1;
        assert(!wireless_lists(GRKIT_WIRELESS_LIST_RECEIVERS, 0, 1) && wireless_settings[0].select(h, WIRELESS_CANVAS, 1));
        assert(!wireless_reports(GRKIT_WIRELESS_SENDING, 3, 24, GRKIT_WIRELESS_START, 0, 12));
        wireless_goes_back();
        services_word(h, SERVICES_MENU + MENU_ROWS_CURRENT)[0] = 0;
        wireless_ticks(100);
        assert(!wlan_set);
        if (person) {
            wlan_on_value = 0;
            menu_timers_due();
            assert(!wireless_running(h));
            /* A late report starts nothing again. */
            assert(!wireless_reports(GRKIT_WIRELESS_SENDING, 4, 24, 0, 0, 16) && !wireless_running(h));
            wireless_ticks(1);
            assert(!wlan_set && !wireless_word(h, WIRELESS_TIMER)[0]);
            continue;
        }
        assert(!wireless_reports(GRKIT_WIRELESS_DONE, 24, 24, 0, 0, 100));
        wireless_ticks(WIRELESS_END_TICKS - 1U);
        assert(!wlan_set);
        wireless_ticks(1);
        assert(wlan_set == 1 && !wireless_word(h, WIRELESS_TIMER)[0]);
    }
}
/* Whether Send follows the options of transfer row `row`. */
static u32 wireless_option(u32 row) { return menu_wireless_option(FW_PLAYBACK_TRANSFERS + row * PLAYBACK_OPTION_STRIDE); }
/* Whether the option with the text ID `id` shows text `at` of the page. */
static u32 wireless_option_says(u32 id, u32 at, const char *says)
{
    volatile u32 *h = test_header;
    const u32 slot = WIRELESS_OPTION + (id == WIRELESS_OPTION_TEXT ? 8U : 0);
    return wireless_option_text(h, id) == ((u32)wireless_word(h, slot) | 1U) && wireless_word(h, slot)[1] == (u32)text(h, at) &&
           same((const u16 *)text(h, at), says);
}
/* Send in playback sends the photo that shows, and returns to it. */
static void wireless_sends_from_playback(void)
{
    volatile u32 *h = test_header;
    const char *was = playback_test_path, *kept = playback_test_contents;
    const u32 id = PLAYBACK_SINGLE + 5;
    u32 length;
    playback_test_contents = 0;
    wireless_reset_ready(0, 0);
    /* The first module of the list has the page. */
    manage_memory[MANAGE_ENTRY(0) + 1] = TEST_PAGE + 4 * TEST_PAGE_SIZE + PAGE_TITLES;
    playback_test_path = "C:\\DCIM\\100RICOH\\R0000001.MOV";
    menu_settings_controller(id);
    assert(!wireless_option(0) && !wireless_option(1));
    playback_test_path = "C:\\DCIM\\100RICOH\\R0000001.JPG";
    assert(wireless_option(1) == 2 && !wireless_option(2));
    assert(wireless_option_says(WIRELESS_OPTION_TEXT, WIRELESS_SAYS_DIRECT + 1, "Send JPG") &&
           wireless_option_says(SETTINGS_TITLE_TEXT, WIRELESS_SAYS_DIRECT + 2, "Send RAW"));
    assert(wireless_option(0) == 1 && wireless_option_says(SETTINGS_TITLE_TEXT, WIRELESS_SAYS_DIRECT, "Send"));
    /* MENU opens the same options with a controller of its own. */
    menu_settings_controller(0x2000141);
    assert(!wireless_option_text(h, SETTINGS_TITLE_TEXT) && wireless_option(0) && wireless_option_text(h, SETTINGS_TITLE_TEXT));
    menu_settings_controller(MENU_OPEN_PLAYBACK);
    assert(!wireless_option_text(h, SETTINGS_TITLE_TEXT));
    menu_settings_controller(id);
    /* The options return to the menu of the VIDEO key, and the page to the photo. */
    MENU_OBJECT_WORD(WIRELESS_CANVAS, SETTINGS_RETURN_TARGET) = PLAYBACK_SINGLE + 5;
    assert(menu_wireless_direct(WIRELESS_CANVAS, PLAYBACK_OPTION_JPEG - PLAYBACK_OPTION_STRIDE - 8U));
    assert(wireless_word(h, WIRELESS_FORMATS)[0] == 0);
    assert(menu_wireless_direct(WIRELESS_CANVAS, PLAYBACK_OPTION_JPEG));
    assert(wireless_word(h, WIRELESS_FORMATS)[0] == GRKIT_WIRELESS_FORMAT_JPEG);
    assert(menu_wireless_direct(WIRELESS_CANVAS, PLAYBACK_OPTION_JPEG + 8U) && controller_to == wireless_page_id(h, WIRELESS_ROW_SEND));
    wireless_changes_to(controller_to);
    assert(wireless_requests() == GRKIT_WIRELESS_COUNT && !look_command(GRKIT_CONTROL_WIRELESS_READ, 0, 0, &length));
    assert(control_words[3] == GRKIT_WIRELESS_FORMAT_RAW && !strcmp((const char *)&control_words[4], "100RICOH/R0000001.JPG") &&
           !strcmp((const char *)&control_words[4 + GRKIT_WIRELESS_PHOTO_BYTES / 4], "My GR"));
    assert(!wireless_reports(GRKIT_WIRELESS_IDLE, 0, 1, GRKIT_WIRELESS_COUNT, 0, 0));
    /* The choice of a network is a step of the same send. */
    assert(controller_to == wireless_page_id(h, WIRELESS_ROW_NETWORK));
    wireless_changes_to(controller_to);
    assert(!wireless_lists(GRKIT_WIRELESS_LIST_NETWORKS, 0, 1));
    check_list(h, CHECK_PAGE_RADIO)[0] = 1;
    wireless_asks_password(1);
    wireless_changes_to(KEYBOARD_CONTROLLER);
    check_list(h, CHECK_PAGE_RADIO)[0] = 0;
    wireless_types(h, "secret pass");
    MENU_OBJECT_WORD(WIRELESS_CANVAS, SETTINGS_RETURN_TARGET) = 0;
    wireless_changes_to(wireless_page_id(h, WIRELESS_ROW_NETWORK));
    assert(wireless_page(h) == WIRELESS_ROW_SEND && wireless_single(h));
    assert(!wireless_reports(GRKIT_WIRELESS_IDLE, 0, 1, GRKIT_WIRELESS_COUNT, 0, 0) && wireless_requests() == GRKIT_WIRELESS_FIND);
    assert(!wireless_reports(GRKIT_WIRELESS_SEARCHING, 0, 1, GRKIT_WIRELESS_FIND, 0, 0));
    assert(same(wireless_settings[0].title(h), "Choose Device (1)") && !wireless_lists(GRKIT_WIRELESS_LIST_RECEIVERS, 0, 1));
    assert(wireless_settings[0].select(h, WIRELESS_CANVAS, 1));
    assert(!wireless_reports(GRKIT_WIRELESS_SENDING, 0, 1, GRKIT_WIRELESS_START, 0, 12));
    assert(!wireless_reports(GRKIT_WIRELESS_DONE, 1, 1, 0, 0, 100));
    /* The other photos keep their reservations, and the box says nothing of them. */
    assert(wireless_boxed(WIRELESS_BOX_END, "1 sent") && !recipe_text_at(h, RECIPE_BOX_AT)[6]);
    assert(wireless_ok() && controller_to == PLAYBACK_SINGLE);
    wireless_changes_to(PLAYBACK_SINGLE);
    assert(wireless_page(h) == WIRELESS_ROWS && !h[GRKIT_HOST_SETTINGS / 4]);
    /* Send Photos of the page sends the reserved photos again. */
    wireless_opens(h);
    wireless_opens_row(WIRELESS_ROW_SEND);
    assert(!wireless_single(h) && !wireless_word(h, WIRELESS_HOME)[0]);
    /* Without the module, the options of the camera stay. */
    settings_forget_all(h);
    h[GRKIT_HOST_MODULE_PAGE_COUNT / 4] = 0;
    assert(!wireless_option(0) && !menu_wireless_direct(WIRELESS_CANVAS, PLAYBACK_OPTION_JPEG));
    playback_test_path = was;
    playback_test_contents = kept;
    wlan_on_value = 0;
    reset();
}
static void wireless_refuses_bad_commands(void)
{
    volatile u32 *h = test_header;
    const u32 last = GRKIT_WIRELESS_TEXT_BYTES / 4 - 1;
    u32 length, saved[GRKIT_CONTROL_WIRELESS_SETTINGS_BYTES / 4] = {0};
    wireless_reset();
    saved[last] = 'n' << 16;
    assert(wireless_command(GRKIT_CONTROL_WIRELESS_SETTINGS, saved, sizeof(saved) / 4) == GRKIT_CONTROL_INVALID);
    wireless_reset_searching(0);
    /* The page keeps its settings. */
    saved[last] = 0;
    saved[0] = 'x';
    assert(!wireless_command(GRKIT_CONTROL_WIRELESS_SETTINGS, saved, sizeof(saved) / 4) &&
           wireless_text(h, GRKIT_WIRELESS_NETWORK)[0] == 'n');
    assert(look_command(GRKIT_CONTROL_WIRELESS_READ, 0, 0, &length) == 0 &&
           length == GRKIT_CONTROL_WIRELESS_HEADER + sizeof(saved) && control_words[0] == wireless_word(h, WIRELESS_EDITS)[0]);
    assert(wireless_reports(GRKIT_WIRELESS_FAILED + 1, 0, 0, 0, 0, 0) == GRKIT_CONTROL_INVALID);
    assert(wireless_reports(GRKIT_WIRELESS_SENDING, 2, 1, 0, 0, 0) == GRKIT_CONTROL_INVALID);
    assert(wireless_reports(GRKIT_WIRELESS_SENDING, 1, 1, 0, 0, 101) == GRKIT_CONTROL_INVALID);
    assert(wireless_lists(GRKIT_WIRELESS_LIST_NETWORKS, 1, 1) == GRKIT_CONTROL_INVALID);
    assert(wireless_lists(GRKIT_WIRELESS_LIST_RECEIVERS, 4, 1) == GRKIT_CONTROL_INVALID);
    settings_forget_all(h);
    wlan_on_value = 0;
    reset();
}
/* Exposure Preview is a row of Shooting Settings after Uncropped RAW while
   the module list has it, as on a build with the hooks of the live
   exposure: On, the default, then Off. A change keeps the copy, which the
   hooks read (runtime/framing.S): 1 is Off. Without it, as on GR III,
   Shooting Settings has Uncropped RAW only. */
static void exposure_preview_is_a_row_of_shooting_settings(void)
{
    volatile u32 *h = test_header;
    const Setting *row;
    /* Uncropped RAW is setting 12, and Exposure Preview setting 13. */
    install_tab_modules();
    settings_memory[0] = 14;
    settings_memory[2 + 12 * 3 + 2] = MANAGE_RAW_VALUES;
    settings_memory[2 + 13 * 3 + 1] = MANAGE_EXPOSURE_PREVIEW_ON;
    settings_memory[2 + 13 * 3 + 2] = MANAGE_EXPOSURE_PREVIEW_VALUES;
    manage_memory[MANAGE_RAW / 4] = 12 + 1;
    manage_memory[MANAGE_EXPOSURE_PREVIEW / 4] = 13 + 1;
    assert(core_group_rows(h, CORE_GROUP_SHOOTING) == 2);
    row = core_group_row(h, CORE_GROUP_SHOOTING, 1);
    assert(same(row->label(h), "Exposure Preview") && row->get(h) == 0 && same(row->value_text(h, 0), "On"));
    row->set(h, 1);
    assert(!exposure_preview_on(h) && settings_memory[2 + 13 * 3 + 1] == MANAGE_EXPOSURE_PREVIEW_OFF &&
           h[GRKIT_HOST_MANAGE_COPY / 4 + GRKIT_MANAGE_COPY_EXPOSURE_PREVIEW] == 1);
    row->set(h, 0);
    assert(exposure_preview_on(h) && h[GRKIT_HOST_MANAGE_COPY / 4 + GRKIT_MANAGE_COPY_EXPOSURE_PREVIEW] == 2);
    manage_memory[MANAGE_EXPOSURE_PREVIEW / 4] = 0;
    assert(core_group_rows(h, CORE_GROUP_SHOOTING) == 1 && exposure_preview_on(h));
}
/* UTC Offset is a row of Shooting Settings while the module list has it:
   Off, the default, then the 40 offsets west to east, on a long value page.
   A change keeps the copy, which the picture code reads: the value + 1. */
static void utc_offset_is_a_row_of_shooting_settings(void)
{
    volatile u32 *h = test_header;
    const Setting *row;
    u32 services = h[GRKIT_HOST_SERVICES / 4];
    /* Uncropped RAW is setting 12, and UTC Offset setting 13. */
    install_tab_modules();
    h[GRKIT_HOST_SERVICES / 4] = TEST_SERVICES;
    settings_memory[0] = 14;
    settings_memory[2 + 12 * 3 + 2] = MANAGE_RAW_VALUES;
    settings_memory[2 + 13 * 3 + 1] = MANAGE_UTC_OFFSET_OFF;
    settings_memory[2 + 13 * 3 + 2] = MANAGE_UTC_OFFSET_VALUES;
    manage_memory[MANAGE_RAW / 4] = 12 + 1;
    manage_memory[MANAGE_UTC_OFFSET / 4] = 13 + 1;
    assert(core_group_rows(h, CORE_GROUP_SHOOTING) == 2);
    row = core_group_row(h, CORE_GROUP_SHOOTING, 1);
    assert(same(row->label(h), "UTC Offset") && row->values(h) == 41 && row->get(h) == 0 &&
           same(row->value_text(h, 0), "Off") && same(row->value_text(h, 1), "UTC-12:00") &&
           same(row->value_text(h, 16), "UTC+00:00") && same(row->value_text(h, 25), "UTC+05:45") &&
           same(row->value_text(h, 40), "UTC+14:00"));
    row->set(h, 25);
    assert(row->get(h) == 25 && h[GRKIT_HOST_MANAGE_COPY / 4 + GRKIT_MANAGE_COPY_UTC_OFFSET] == 26);
    row->set(h, 41);
    assert(row->get(h) == 25);
    row->set(h, 0);
    assert(h[GRKIT_HOST_MANAGE_COPY / 4 + GRKIT_MANAGE_COPY_UTC_OFFSET] == 1);
    manage_memory[MANAGE_UTC_OFFSET / 4] = 0;
    assert(core_group_rows(h, CORE_GROUP_SHOOTING) == 1);
    h[GRKIT_HOST_SERVICES / 4] = services;
}
/* Custom Picture is a row of Shutdown Screen: On, then Off, the picture of
   the firmware. A change saves, also in the copy of the
   file of the user modes. */
static void the_shutdown_screen_has_its_row(void)
{
    volatile u32 *h = test_header;
    install_tab_modules();
    settings_memory[0] = 16;
    settings_memory[2 + 14 * 3 + 2] = MANAGE_UNIT_VALUES;
    settings_memory[2 + 15 * 3 + 1] = MANAGE_GOODBYE_ON;
    settings_memory[2 + 15 * 3 + 2] = MANAGE_GOODBYE_VALUES;
    manage_memory[MANAGE_UNIT / 4] = 14 + 1;
    manage_memory[MANAGE_GOODBYE / 4] = 15 + 1;
    const Setting *row = core_group_row(h, CORE_GROUP_SHUTDOWN, 0);
    assert(core_group_rows(h, CORE_GROUP_SHUTDOWN) == 1 && row == core_settings + 4);
    assert(same(row->label(h), "Custom Picture") && same(row->value_text(h, 0), "On") &&
           same(row->value_text(h, 1), "Off"));
    assert(goodbye_custom(h) && row->get(h) == 0);
    row->set(h, 1);
    assert(!goodbye_custom(h) && test_header[GRKIT_HOST_MANAGE_COPY / 4 + GRKIT_MANAGE_COPY_GOODBYE] == 0 + 1);
    /* Without the setting in the module list, the camera shows its picture. */
    settings_memory[2 + 15 * 3 + 1] = MANAGE_GOODBYE_ON;
    manage_memory[MANAGE_GOODBYE / 4] = 0;
    assert(!goodbye_custom(h) && !core_group_rows(h, CORE_GROUP_SHUTDOWN));
    manage_memory[MANAGE_UNIT / 4] = 0;
    settings_memory[2 + 15 * 3 + 1] = 0;
    h[GRKIT_HOST_SETTINGS / 4] = 0;
}
/* Effect Icons in Playback is a row of Display Settings, On by default. A change saves, also in the copy of the file of the user modes. */
static void the_playback_info_has_its_row(void)
{
    volatile u32 *h = test_header;
    install_tab_modules();
    settings_memory[0] = 18;
    settings_memory[2 + 17 * 3 + 1] = MANAGE_PLAYBACK_INFO_ON;
    settings_memory[2 + 17 * 3 + 2] = MANAGE_PLAYBACK_INFO_VALUES;
    manage_memory[MANAGE_GOODBYE_TEXT / 4] = 16 + 1;
    manage_memory[MANAGE_PLAYBACK_INFO / 4] = 17 + 1;
    const Setting *row = core_group_row(h, CORE_GROUP_DISPLAY, 0);
    assert(core_group_rows(h, CORE_GROUP_DISPLAY) == 1 && row == core_settings + 6);
    assert(same(row->label(h), "Effect Icons in Playback") && same(row->value_text(h, 0), "On") &&
           same(row->value_text(h, 1), "Off") && row->get(h) == 0);
    row->set(h, 1);
    assert(!playback_info_on(h) && test_header[GRKIT_HOST_MANAGE_COPY / 4 + GRKIT_MANAGE_COPY_PLAYBACK_INFO] == 0 + 1);
    manage_memory[MANAGE_GOODBYE_TEXT / 4] = 0;
    manage_memory[MANAGE_PLAYBACK_INFO / 4] = 0;
    settings_memory[2 + 17 * 3 + 1] = 0;
    h[GRKIT_HOST_SETTINGS / 4] = 0;
}
/* The report word of the buffer that the writer has finished, the checks of
   the charge, and a shown value that does not move near a step. */
static void battery_percent_reads_the_power_report(void)
{
    unsigned service = TEST_OBJECTS + 0x4000U;
    assert(!battery_report());
    power_guard = 1;
    power_service = service;
    WORD(service, POWER_BUFFERS) = service + 0x40U;
    WORD(service, POWER_BUFFERS + 4U) = service + 0x60U;
    WORD(service + 0x40U, POWER_REPORT) = 0x4f042811U;
    WORD(service + 0x60U, POWER_REPORT) = 0x53042811U;
    WORD(service, POWER_INDEX) = 0;
    assert(battery_report() == 0x4f042811U);
    /* While the writer fills buffer 1, buffer 0 is the finished one. */
    WORD(service, POWER_INDEX) = 1U | POWER_INDEX_BUSY;
    assert(battery_report() == 0x4f042811U);
    WORD(service, POWER_INDEX) = 1;
    assert(battery_report() == 0x53042811U);
    power_guard = power_service = 0;
    assert(battery_charge(0x4f042811U, 4) == 79);
    assert(battery_charge(0x4f842811U, 4) == 79);
    assert(!battery_charge(0x4f042812U, 4) && !battery_charge(0x65042811U, 4) && !battery_charge(0x4f022811U, 4));
    unsigned average = battery_average(0, 80, 100, 1);
    assert(battery_points(average) == 80);
    /* A moment of load moves the average by a fraction of the sample. */
    assert(battery_points(battery_average(average, 64, 101, 0)) == 79);
    assert(battery_points(battery_average(average, 64, 100 + BATTERY_AVERAGE_GAP, 0)) == 64);
    assert(battery_next(BATTERY_FRONT, 79, 5) == (BATTERY_FRONT | 80 | 5U << BATTERY_CHANGE_SHIFT));
    unsigned shown = 80 | 100U << BATTERY_CHANGE_SHIFT;
    assert(battery_next(shown, 70, 100 + BATTERY_FALL_WAIT - 1) == shown);
    assert((battery_next(shown, 70, 100 + BATTERY_FALL_WAIT) & BATTERY_SHOWN_MASK) == 78);
    assert(battery_next(shown, 85, 100 + BATTERY_RISE_WAIT) == shown);
    assert(battery_next(shown, 86, 100 + BATTERY_RISE_WAIT - 1) == shown);
    assert((battery_next(shown, 87, 100 + BATTERY_RISE_WAIT) & BATTERY_SHOWN_MASK) == 88);
    unsigned digits[3];
    assert(battery_digits(8, digits) == 1 && digits[0] == 8);
    assert(battery_digits(100, digits) == 3 && digits[0] == 1 && !digits[1] && !digits[2]);
    /* A shown value falls below 10, and the lowest step shows at once. */
    assert((battery_next(10 | 100U << BATTERY_CHANGE_SHIFT, 2, 100 + BATTERY_FALL_WAIT) & BATTERY_SHOWN_MASK) == 8);
    assert(battery_next(BATTERY_FRONT, BATTERY_PERCENT_MIN, 5) == (BATTERY_FRONT | 2 | 5U << BATTERY_CHANGE_SHIFT));
    assert(battery_frame(0, 0, BATTERY_CHARGE, 43) >> 24 == 0 && battery_frame(9, 10, BATTERY_CHARGE, 43) == 0xfffefefeU &&
           battery_frame(7, 20, BATTERY_FILL_LOW, 43) == BATTERY_FILL && battery_frame(4, 20, BATTERY_CHARGE, 43) == 0xfe000000U);
    /* The fill takes the share of the charge from the right end of the inside, away from the cap. */
    assert(battery_columns(2) == 1 && battery_columns(50) == 22 && battery_columns(100) == BATTERY_INSIDE_COLUMNS);
    assert(battery_frame(53, 20, BATTERY_CHARGE, 1) == BATTERY_CHARGE && battery_frame(52, 20, BATTERY_CHARGE, 1) == BATTERY_FILL &&
           battery_frame(11, 20, BATTERY_CHARGE, 43) == BATTERY_CHARGE && battery_frame(54, 20, BATTERY_CHARGE, 43) == 0xfffefefeU);
    /* A digit is black where the table is white, and its outline keeps the pixel under it. */
    assert(battery_ink(BATTERY_CHARGE, 255) == 0xff000000U && battery_ink(BATTERY_FILL_LOW, 0) == BATTERY_FILL_LOW &&
           battery_ink(BATTERY_FILL, 128) == 0xff353535U);
}
static void playback_put(unsigned at, unsigned value, unsigned bytes)
{
    for (unsigned i = 0; i < bytes; ++i) playback_test_file[at + i] = (unsigned char)(value >> 8 * i);
}
/* A JPEG of `exif` bytes of Exif segment, whose maker note has the drive
   mode `drive`, then the XMP segment of `packet`, or a quantization table
   without one, as the playback test file. */
static void playback_test_jpeg(unsigned exif, const char *packet, unsigned drive)
{
    static const char namespace[] = "http://ns.adobe.com/xap/1.0/";
    unsigned at = 2 + 2 + exif, n = packet ? (unsigned)strlen(packet) : 0, t = 12;
    memset(playback_test_file, 0, sizeof playback_test_file);
    memcpy(playback_test_file, "\xff\xd8\xff\xe1", 4);
    playback_test_file[4] = (unsigned char)(exif >> 8);
    playback_test_file[5] = (unsigned char)exif;
    memcpy(playback_test_file + 6, "Exif", 4);
    /* The TIFF block: IFD0 with the Exif IFD, which has the maker note. */
    memcpy(playback_test_file + t, "II*\0", 4); playback_put(t + 4, 8, 4);
    playback_put(t + 8, 1, 2); playback_put(t + 10, XMP_EXIF_IFD_TAG, 2); playback_put(t + 12, 4, 2);
    playback_put(t + 14, 1, 4); playback_put(t + 18, 26, 4);
    playback_put(t + 26, 1, 2); playback_put(t + 28, XMP_MAKERNOTE_TAG, 2); playback_put(t + 30, 7, 2);
    playback_put(t + 32, 22, 4); playback_put(t + 36, 44, 4);
    memcpy(playback_test_file + t + 44, "RICOH\0II", 8);
    playback_put(t + 52, 1, 2); playback_put(t + 54, XMP_DRIVE_TAG, 2); playback_put(t + 56, 1, 2);
    playback_put(t + 58, 4, 4); playback_put(t + 62, drive, 4);
    playback_test_file[at] = 0xff;
    playback_test_file[at + 1] = packet ? 0xe1 : 0xdb;
    playback_test_file[at + 2] = (unsigned char)((2 + sizeof namespace + n) >> 8);
    playback_test_file[at + 3] = (unsigned char)(2 + sizeof namespace + n);
    memcpy(playback_test_file + at + 4, namespace, sizeof namespace);
    memcpy(playback_test_file + at + 4 + sizeof namespace, packet ? packet : "", n);
    playback_test_bytes = at + 4 + sizeof namespace + n;
}
/* Item i of the list of playback: its name. */
static int playback_item(u32 i, u32 name)
{
    volatile u32 *item = DETAIL_ITEM_AT(services_word(test_header, SERVICES_PLAYBACK + PLAYBACK_DETAILS), i);
    return DETAIL_NAME(item[DETAIL_ITEM_META / 4]) == name;
}
/* The first page of the detailed information of playback shows the GRKit
   settings of the photo that grkit:State holds on and whose property the
   packet has. The poll reads each photo once, at most twice, and a photo of
   an older GRKit or without GRKit gives nothing. Off reads nothing. */
static void playback_lists_the_grkit_settings_of_a_photo(void)
{
    volatile u32 *h = test_header, *count, *row;
    u32 c = TEST_OBJECTS + 8 * GRKIT_RECORD_SIZE, i;
    install_tab_modules();
    count = services_word(h, SERVICES_PLAYBACK + PLAYBACK_DETAILS);
    row = services_word(h, SERVICES_PLAYBACK + PLAYBACK_ROW_RIGHT);
    settings_memory[0] = 18;
    settings_memory[2 + 17 * 3 + 1] = MANAGE_PLAYBACK_INFO_ON;
    settings_memory[2 + 17 * 3 + 2] = MANAGE_PLAYBACK_INFO_VALUES;
    manage_memory[MANAGE_PLAYBACK_INFO / 4] = 17 + 1;
    services_word(h, SERVICES_MENU + MENU_ROWS_CURRENT)[0] = PLAYBACK_SINGLE;
    WORD(c, CONTROLLER_ID) = PLAYBACK_SINGLE;
    WORD(c, ADJ_CANVAS) = TEST_OBJECTS + 9 * GRKIT_RECORD_SIZE;
    BYTE(c, PLAYBACK_DISPLAY) = PLAYBACK_DETAIL;
    BYTE(c, PLAYBACK_DISPLAY + 1) = PLAYBACK_INFO_PAGE;
    playback_test_controller = c;
    playback_reads = playback_redraws = 0;
    /* A photo with the state, whose packet is past the first read. */
    playback_test_path = "C:\\DCIM\\100RICOH\\R0000001.JPG";
    playback_test_jpeg(5000, "<x:xmpmeta><rdf:Description grkit:FilmLook=\"Portra\" grkit:Grain=\"Medium\" "
                             "grkit:GrainSize=\"Auto\" grkit:Dust=\"Heavy\" grkit:Border=\"Thin\" grkit:BorderColor=\"White\" "
                             "grkit:Crop=\"35mm\" grkit:State=\"790270076=2,977751003=0,71558068=3,862826181=1,360900158=0,"
                             "660632122=0\"/></x:xmpmeta>", 0);
    playback_info_controller(h, PLAYBACK_SINGLE);
    assert(playback_timers == 1 && playback_reads == 2 && playback_redraws == 1 && count[0] == 3);
    assert(playback_item(0, DETAIL_NAME_GRAIN) && playback_item(1, DETAIL_NAME_DUST) && playback_item(2, DETAIL_NAME_BORDER));
    assert(*row == PLAYBACK_INFO_ROW_RIGHT);
    assert(services_word(h, SERVICES_PLAYBACK + PLAYBACK_CONTROLLER)[0] == c);
    assert(playback_info_fired(h, 0x20000U + playback_timers) && playback_reads == 2);
    /* Interval shooting: the row ends before the shot number. */
    playback_test_path = "C:\\DCIM\\100RICOH\\R0000003.JPG";
    playback_test_jpeg(100, "<x:xmpmeta><rdf:Description grkit:Grain=\"Medium\" grkit:State=\"790270076=2\"/></x:xmpmeta>",
                       XMP_DRIVE_INTERVAL);
    assert(playback_info_fired(h, 0x20000U + playback_timers) && count[0] == 1 && *row == PLAYBACK_INFO_INTERVAL_RIGHT);
    /* Interval composite: the row ends before its time as well. */
    playback_test_path = "C:\\DCIM\\100RICOH\\R0000005.JPG";
    playback_test_jpeg(100, 0, XMP_DRIVE_INTERVAL | 0x01000000U);
    assert(playback_info_fired(h, 0x20000U + playback_timers) && *row == PLAYBACK_INFO_COMPOSITE_RIGHT);
    /* A crop goes to the place of the camera's crop badge, not into the row. */
    playback_test_path = "C:\\DCIM\\100RICOH\\R0000007.JPG";
    playback_test_jpeg(100, "<x:xmpmeta><rdf:Description grkit:Grain=\"Medium\" grkit:Crop=\"40mm\" "
                            "grkit:State=\"790270076=2,660632122=2\"/></x:xmpmeta>", 0);
    assert(playback_info_fired(h, 0x20000U + playback_timers) && count[0] == 1 && playback_item(0, DETAIL_NAME_GRAIN));
    assert(services_word(h, SERVICES_PLAYBACK + PLAYBACK_CROP)[0] == 2);
    /* Playback that opens before the camera saves the shot shows the shot,
       while the contents keep the photo before it: the file number of the
       playback metadata gives the shot, which each poll reads until the
       camera saves it. */
    playback_test_contents = "C:\\DCIM\\100RICOH\\R0000007.JPG";
    playback_test_path = "C:\\DCIM\\100RICOH\\R0000008.JPG";
    playback_test_bytes = 0;
    i = playback_reads;
    assert(playback_info_fired(h, 0x20000U + playback_timers) && playback_info_fired(h, 0x20000U + playback_timers) &&
           playback_reads == i + 2);
    playback_test_jpeg(100, "<x:xmpmeta><rdf:Description grkit:Grain=\"Medium\" grkit:State=\"790270076=2\"/></x:xmpmeta>", 0);
    assert(playback_info_fired(h, 0x20000U + playback_timers) && count[0] == 1 && playback_item(0, DETAIL_NAME_GRAIN) &&
           !services_word(h, SERVICES_PLAYBACK + PLAYBACK_CROP)[0]);
    playback_test_contents = 0;
    /* A photo of an older GRKit or without GRKit: no packet. */
    playback_test_path = "C:\\DCIM\\100RICOH\\R0000002.JPG";
    playback_test_jpeg(100, 0, 0);
    assert(playback_info_fired(h, 0x20000U + playback_timers) && count[0] == 0 &&
           !services_word(h, SERVICES_PLAYBACK + PLAYBACK_CROP)[0]);
    /* Without its canvas, as under the screen that deletes the photo, the
       next photo waits for the canvas: no read, no redraw. */
    WORD(c, ADJ_CANVAS) = 0;
    playback_test_path = "C:\\DCIM\\100RICOH\\R0000006.JPG";
    i = playback_redraws;
    assert(playback_info_fired(h, 0x20000U + playback_timers) && playback_redraws == i);
    WORD(c, ADJ_CANVAS) = TEST_OBJECTS + 9 * GRKIT_RECORD_SIZE;
    assert(playback_info_fired(h, 0x20000U + playback_timers) && playback_redraws == i + 1);
    /* Off: no read, and the live view gets no controller. */
    settings_memory[2 + 17 * 3 + 1] = MANAGE_PLAYBACK_INFO_OFF;
    playback_test_path = "C:\\DCIM\\100RICOH\\R0000004.JPG";
    i = playback_reads;
    assert(playback_info_fired(h, 0x20000U + playback_timers) && playback_reads == i &&
           !services_word(h, SERVICES_PLAYBACK + PLAYBACK_CONTROLLER)[0]);
    manage_memory[MANAGE_PLAYBACK_INFO / 4] = 0;
    settings_memory[2 + 17 * 3 + 1] = 0;
}
/* Whether the hook of the power-off gives the picture of the card: its
   record, or its path and size. */
static u32 goodbye_shown(void)
{
#if FW_GOODBYE_INDEXES
    /* Index 2 is the picture of the power-off of each build with the table,
       and index 0 the picture of another screen. */
    u32 record = menu_goodbye_record(2);
    assert(!menu_goodbye_record(0) && !menu_goodbye_record(40));
    if (!record) return 0;
    assert(record == (u32)(uintptr_t)&goodbye_record);
    assert(goodbye_record.width == 720 && goodbye_record.height == 480 && goodbye_record.path == goodbye_path);
#else
    u8 path[FW_GOODBYE_PATH];
    u32 width = 0, height = 0;
    if (!menu_goodbye_select(path, &width, &height)) return 0;
    assert(!strcmp((const char *)path, "C:\\GRKIT\\GOODBYE.JPG") && width == 720 && height == 480);
#endif
    return 1;
}
/* The same at a power-off without a check of the file since the start. */
static u32 goodbye_given(void)
{
    services_word(test_header, SERVICES_GOODBYE)[0] = GOODBYE_UNCHECKED;
    return goodbye_shown();
}
/* The power-off shows the picture of the card while the setting is on and
   the decoder of the camera reads the whole file to its end: a file that
   ends early or does not decode stops the decoder, and the camera does not
   turn off. */
static void the_shutdown_screen_takes_a_usable_file(void)
{
    volatile u32 *h = test_header;
    unsigned whole = sizeof test_goodbye_picture, at;
    install_tab_modules();
    settings_memory[0] = 16;
    settings_memory[2 + 15 * 3 + 1] = MANAGE_GOODBYE_ON;
    settings_memory[2 + 15 * 3 + 2] = MANAGE_GOODBYE_VALUES;
    manage_memory[MANAGE_GOODBYE / 4] = 15 + 1;
    goodbye_card_picture(whole);
    assert(goodbye_given());
    /* No file, a file longer than the buffer of the firmware, and files
       that end early: in the scan, and before its end marker. */
    goodbye_length = 0;
    assert(!goodbye_given());
    goodbye_length = GOODBYE_BYTES_MAX + 1;
    assert(!goodbye_given());
    goodbye_card_picture(whole * 6 / 10);
    assert(!goodbye_given());
    goodbye_card_picture(whole - 2);
    assert(!goodbye_given());
    /* A marker in the middle of the scan, a frame of another size, and a
       progressive frame. */
    goodbye_card_picture(whole);
    goodbye_card[whole / 2] = 0xff;
    goodbye_card[whole / 2 + 1] = 0xd0;
    assert(!goodbye_given());
    goodbye_card_picture(whole);
    at = goodbye_card_find(0xff, 0xc0);
    goodbye_card[at + 6] = 0xd1;
    assert(!goodbye_given());
    goodbye_card_picture(whole);
    goodbye_card[at + 1] = 0xc2;
    assert(!goodbye_given());
    /* A comment segment after SOI: pictures padded with comments have
       stopped the power-off of a camera. */
    goodbye_card_picture(whole + 6);
    memmove(goodbye_card + 8, goodbye_card + 2, whole - 2);
    memcpy(goodbye_card + 2, "\xff\xfe\x00\x04hi", 6);
    assert(!goodbye_given());
    /* Off shows the picture of the firmware. */
    goodbye_card_picture(whole);
    settings_memory[2 + 15 * 3 + 1] = MANAGE_GOODBYE_OFF;
    assert(!goodbye_given());
    settings_memory[2 + 15 * 3 + 1] = 0;
    manage_memory[MANAGE_GOODBYE / 4] = 0;
    h[GRKIT_HOST_SETTINGS / 4] = 0;
}
/* The first shooting screen checks the file once, while the setting is on,
   so a power-off reads the card only for a usable file, through the
   firmware. The Wi-Fi service holds the picture while it changes the file
   and asks for a check after. A power-off before a check checks the file
   then. */
static void the_shutdown_screen_checks_its_file_at_the_start(void)
{
    install_tab_modules();
    settings_memory[0] = 16;
    settings_memory[2 + 15 * 3 + 1] = MANAGE_GOODBYE_ON;
    settings_memory[2 + 15 * 3 + 2] = MANAGE_GOODBYE_VALUES;
    manage_memory[MANAGE_GOODBYE / 4] = 15 + 1;
    goodbye_length = goodbye_reads = 0;
    menu_viewfinder(VIEWFINDER_READY);
    assert(goodbye_reads == 1 && !goodbye_shown() && goodbye_reads == 1);
    /* The Wi-Fi service wrote a picture and asks for a check: the next
       power-off shows it with no check. */
    u32 length;
    goodbye_card_picture(sizeof test_goodbye_picture);
    assert(look_command(GRKIT_CONTROL_GOODBYE_CHECK, 0, 0, &length) == 0 && length == 4 && control_words[0] == 1);
    goodbye_reads = 0;
    assert(goodbye_shown() && goodbye_reads == 0);
    /* Before it changes the file, the service holds the picture: neither a
       power-off nor the first shooting screen reads the card, until the
       check after the change. */
    const u32 hold = 1;
    assert(look_command(GRKIT_CONTROL_GOODBYE_CHECK, &hold, 1, &length) == 0 && length == 4 && control_words[0] == 0);
    goodbye_reads = 0;
    menu_viewfinder(VIEWFINDER_READY);
    assert(!goodbye_shown() && goodbye_reads == 0);
    assert(look_command(GRKIT_CONTROL_GOODBYE_CHECK, 0, 0, &length) == 0 && control_words[0] == 1);
    assert(goodbye_shown() && goodbye_reads == 1);
    goodbye_length = 0;
    /* With the setting off at the start, the power-off checks the file. */
    install_tab_modules();
    settings_memory[0] = 16;
    settings_memory[2 + 15 * 3 + 2] = MANAGE_GOODBYE_VALUES;
    manage_memory[MANAGE_GOODBYE / 4] = 15 + 1;
    goodbye_reads = 0;
    menu_viewfinder(VIEWFINDER_READY);
    assert(goodbye_reads == 0);
    settings_memory[2 + 15 * 3 + 1] = MANAGE_GOODBYE_ON;
    assert(!goodbye_shown() && goodbye_reads == 1 && !goodbye_shown() && goodbye_reads == 1);
    settings_memory[2 + 15 * 3 + 1] = 0;
    manage_memory[MANAGE_GOODBYE / 4] = 0;
    test_header[GRKIT_HOST_SETTINGS / 4] = 0;
}
/* Show Text is the row after Custom Picture. Off hides
   the six views over the picture of the GoodBye controller, in
   place of the function of the firmware that shows them; On, the default,
   and a camera without the setting leave them to the firmware. */
static void the_shutdown_text_hides_its_views(void)
{
    volatile u32 *h = test_header;
    u32 controller = TEST_OBJECTS + 0x400, i;
    install_tab_modules();
    settings_memory[0] = 17;
    settings_memory[2 + 15 * 3 + 2] = MANAGE_GOODBYE_VALUES;
    settings_memory[2 + 16 * 3 + 1] = MANAGE_GOODBYE_TEXT_ON;
    settings_memory[2 + 16 * 3 + 2] = MANAGE_GOODBYE_TEXT_VALUES;
    manage_memory[MANAGE_GOODBYE / 4] = 15 + 1;
    manage_memory[MANAGE_GOODBYE_TEXT / 4] = 16 + 1;
    for (i = 0; i < 6; ++i) *object_at(controller + GOODBYE_VIEWS + 4 * i) = TEST_OBJECTS + 0x800 + 0x40 * i;
    const Setting *row = core_group_row(h, CORE_GROUP_SHUTDOWN, 1);
    assert(core_group_rows(h, CORE_GROUP_SHUTDOWN) == 2 && row == core_settings + 5 &&
           same(row->label(h), "Show Text") && row->get(h) == 0);
    view_calls = 0;
    assert(!menu_goodbye_text_hide(controller) && view_calls == 0);
    row->set(h, 1);
    assert(test_header[GRKIT_HOST_MANAGE_COPY / 4 + GRKIT_MANAGE_COPY_GOODBYE_TEXT] == 0 + 1);
    assert(menu_goodbye_text_hide(controller) && view_calls == 6);
    for (i = 0; i < 6; ++i)
        assert(view_functions[i] == FW_VIEW_SET_VISIBLE && view_args[i][0] == TEST_OBJECTS + 0x800 + 0x40 * i &&
               view_args[i][1] == 0);
    view_calls = 0;
    manage_memory[MANAGE_GOODBYE_TEXT / 4] = 0;
    assert(!menu_goodbye_text_hide(controller));
    manage_memory[MANAGE_GOODBYE / 4] = 0;
    settings_memory[2 + 16 * 3 + 1] = 0;
    h[GRKIT_HOST_SETTINGS / 4] = 0;
}
/* In feet, the text hooks give the feet label of each Snap focus distance,
   on any screen, and the scale hooks the feet labels of the manual focus
   scale; in meters, and for other texts, the native ones. */
static void snap_distances_show_in_feet(void)
{
    static const char *const feet[SNAP_DISTANCE_TEXTS] = {"1'", "1'", "3'", "5'", "7'", "8'", "11'", "16'"};
    volatile u32 *h = test_header;
    u32 view = TEST_OBJECTS + 0x100, i, text;
    install_tab_modules();
    settings_memory[0] = 15;
    settings_memory[2 + 14 * 3 + 2] = MANAGE_UNIT_VALUES;
    manage_memory[MANAGE_UNIT / 4] = 14 + 1;
    for (i = 0; i < SNAP_DISTANCE_TEXTS; ++i) assert(!menu_text_override(view, SNAP_DISTANCE_TEXT + i));
    unit_set(h, MANAGE_UNIT_FEET);
    for (i = 0; i < SNAP_DISTANCE_TEXTS; ++i) {
        text = menu_text_override(view, SNAP_DISTANCE_TEXT + i);
        /* The descriptor keeps the font of the screen: bit 0 is clear. */
        assert(text && !(text & 1U));
        assert(WORD(text, 0) == (0x100U | (u32)(strlen(feet[i]) + 1)) &&
               WORD(text, 4) == (u32)(uintptr_t)snap_feet[i] && same(snap_feet[i], feet[i]));
    }
    assert(!menu_text_override(view, SNAP_DISTANCE_TEXT - 1) &&
           !menu_text_override(view, SNAP_DISTANCE_TEXT + SNAP_DISTANCE_TEXTS));
    /* The normal manual focus scale: ft, 16, 10, 3, and 1 in feet, at the
       sites of the unit, 5, 3, 1, and 0.3 m. Other sites keep their icon. */
    assert(menu_scale_icon(0, 0x295) == GRKIT_ICON_SCALE_FEET && menu_scale_icon(1, 0x88) == GRKIT_ICON_SCALE_SIXTEEN &&
           menu_scale_icon(2, 0x86) == SCALE_ICON_TEN && menu_scale_icon(3, 0x83) == SCALE_ICON_THREE &&
           menu_scale_icon(4, 0x292) == SCALE_ICON_ONE && menu_scale_icon(SCALE_SITES, 0x84) == 0x84);
    unit_set(h, MANAGE_UNIT_METERS);
    assert(!menu_text_override(view, SNAP_DISTANCE_TEXT));
    for (i = 0; i < SCALE_SITES; ++i) assert(menu_scale_icon(i, 0x100 + i) == 0x100 + i);
}
/* A focus distance reads 48cm, 1.6m, 12m, 5.2ft, or 39ft, and none past
   100 m. The Snap setting that AF to Snap moved shows the lens distance,
   and Snap Distances Close the Close distance of each other setting. */
static void focus_distances_show_their_texts(void)
{
    volatile u32 *h = test_header;
    u32 view = TEST_OBJECTS + 0x100, text;
    u16 out[FOCUS_TEXT_UNITS], *slots = (u16 *)(h + GRKIT_HOST_FOCUS_TEXT / 4);
    focus_distance_text(out, 480, 0);
    assert(same(out, "48cm"));
    focus_distance_text(out, 1600, 0);
    assert(same(out, "1.6m"));
    focus_distance_text(out, 12000, 0);
    assert(same(out, "12m"));
    focus_distance_text(out, 1585, 1);
    assert(same(out, "5.2ft"));
    focus_distance_text(out, 11900, 1);
    assert(same(out, "39ft"));
    assert(!focus_distance_text(out, 0, 0) && !focus_distance_text(out, FOCUS_DISTANCE_MOST + 1, 1) && !out[0]);
    install_tab_modules();
    settings_memory[0] = 17;
    settings_memory[2 + 14 * 3 + 2] = MANAGE_UNIT_VALUES;
    manage_memory[MANAGE_UNIT / 4] = 14 + 1;
    settings_memory[2 + 15 * 3 + 2] = MANAGE_FOCUS_VALUES;
    manage_memory[MANAGE_SNAP_SET / 4] = 15 + 1;
    settings_memory[2 + 16 * 3 + 1] = 1;
    settings_memory[2 + 16 * 3 + 2] = MANAGE_FOCUS_VALUES;
    manage_memory[MANAGE_AF_SNAP / 4] = 16 + 1;
    h[GRKIT_HOST_FOCUS_SNAP / 4] = 150;
    h[GRKIT_HOST_FOCUS_SNAP / 4 + 2] = 2300;
    text = menu_text_override(view, SNAP_DISTANCE_TEXT + 3);
    assert(text && WORD(text, 4) == (u32)(uintptr_t)(slots + 3 * FOCUS_TEXT_UNITS) && same(slots + 3 * FOCUS_TEXT_UNITS, "2.3m"));
    assert(!menu_text_override(view, SNAP_DISTANCE_TEXT));
    snap_set_set(h, 1);
    text = menu_text_override(view, SNAP_DISTANCE_TEXT);
    assert(text && WORD(text, 4) == (u32)(uintptr_t)(slots + 0 * FOCUS_TEXT_UNITS) && same(slots + 0 * FOCUS_TEXT_UNITS, "30cm"));
    unit_set(h, MANAGE_UNIT_FEET);
    text = menu_text_override(view, SNAP_DISTANCE_TEXT + 3);
    assert(text && WORD(text, 4) == (u32)(uintptr_t)(slots + 3 * FOCUS_TEXT_UNITS) && same(slots + 3 * FOCUS_TEXT_UNITS, "7.5ft"));
    unit_set(h, MANAGE_UNIT_METERS);
    /* AF to Snap Off ends the moved distance. */
    af_snap_set(h, 0);
    assert(!h[GRKIT_HOST_FOCUS_SNAP / 4]);
    snap_set_set(h, 0);
    manage_memory[MANAGE_SNAP_SET / 4] = 0;
    manage_memory[MANAGE_AF_SNAP / 4] = 0;
}
/* AF to Snap gives the first Snap after the last AF lock its distance,
   at most the hyperfocal distance, with the shutter button up only, so that
   Full Press Snap keeps its own distance. Infinity, another Snap setting,
   and a new lock end it, and a lock closer than FOCUS_SNAP_LEAST_MM or an
   AF without a lock leaves the Snap distance. AF-C Fast changes the AF data only after the AF
   ends. */
static void af_to_snap_takes_the_last_lock(void)
{
    volatile u32 *h = test_header;
    volatile u32 *snap = h + GRKIT_HOST_FOCUS_SNAP / 4;
    settings_memory[0] = 2;
    settings_memory[2 + 0 * 3 + 2] = MANAGE_FOCUS_VALUES;
    manage_memory[MANAGE_AF_SNAP / 4] = 0 + 1;
    settings_memory[2 + 1 * 3 + 2] = MANAGE_FOCUS_VALUES;
    manage_memory[MANAGE_AFC_FAST / 4] = 1 + 1;
    af_snap_set(h, 1);
    test_focus_lens(1200);
    test_focus_af(1);
    /* Full Press Snap: the shutter button is down and the AF of its press
       runs. */
    test_half_pressed = 1;
    menu_focus_state(FOCUS_RUNNING);
    assert(menu_focus_snap(200, 2000) == 2000 && !snap[0]);
    ((unsigned char *)&focus_hit)[FOCUS_HIT & 3U] = 1;
    menu_focus_state(FOCUS_DONE);
    test_half_pressed = 0;
    assert(menu_focus_snap(200, 2000) == 1200 && menu_focus_snap(200, 2000) == 1200);
    assert(menu_focus_snap((u32)-1, -1) == -1 && !snap[0]);
    assert(menu_focus_snap(200, 2000) == 2000);
    test_focus_lens(1000000);
    test_focus_af(1);
    assert(menu_focus_snap(250, 2500) == FOCUS_HYPERFOCAL_MM());
    test_focus_lens(FOCUS_SNAP_LEAST_MM() - 1);
    test_focus_af(1);
    assert(menu_focus_snap(250, 2500) == 2500 && !snap[0]);
    assert(menu_focus_snap(150, 1500) == 1500 && !snap[0]);
    test_focus_lens(800);
    test_focus_af(1);
    test_focus_af(0);
    assert(menu_focus_snap(100, 1000) == 1000 && !snap[0]);
    /* A lock that the camera held in Snap, as one of touch AF, counts when
       the shutter button goes up, and gives its own distance after the lens
       moved. */
    test_focus_lens(600);
    test_focus_af(1);
    test_focus_lens(2494);
    test_half_pressed = 1;
    /* Full Press Snap can apply its distance before the AF of its press
       starts: the focus setting is an AF setting then. */
    assert(menu_focus_snap(100, 1000) == 1000 && !snap[0]);
    test_focus_setting_snap = 1;
    assert(menu_focus_snap(100, 1000) == 600 && snap[0] == 100);
    test_focus_setting_snap = 0;
    test_half_pressed = 0;
    assert(menu_focus_snap((u32)-1, -1) == -1 && !snap[0]);
    /* A change of a focus setting uses up the lock. */
    test_focus_af(1);
    af_snap_set(h, 0);
    af_snap_set(h, 1);
    assert(menu_focus_snap(100, 1000) == 1000 && !snap[0]);
    /* AF-C Fast waits for the end of an AF without the shutter button,
       such as one of touch AF. */
    focus_ticks += 100;
    menu_focus_state(FOCUS_RUNNING);
    afc_fast_set(h, 1);
    assert(!h[GRKIT_HOST_FOCUS_AFC / 4]);
    focus_ticks += 300;
    menu_focus_state(FOCUS_DONE);
    focus_sync(h);
    assert(h[GRKIT_HOST_FOCUS_AFC / 4] == 1);
    afc_fast_set(h, 0);
    af_snap_set(h, 0);
    manage_memory[MANAGE_AF_SNAP / 4] = 0;
    manage_memory[MANAGE_AFC_FAST / 4] = 0;
}
#ifdef FW_SHOT_PROGRAM
/* The native apply of the Snap distance. */
static void test_focus_apply(void)
{
    ++test_applies;
    if (test_camera_busy) return;
    test_lens = menu_focus_snap(test_snap_cm, test_snap_cm == (u32)-1 ? -1 : (int)test_snap_cm * 10);
}
/* A key event: a step of the dial, or a press of Up (3) and its release (0)
   with `command` for the release. */
static unsigned test_key(unsigned key, unsigned command)
{
    if (!key) menu_snap_dial_key(3, 0x102U);
    test_key_command = command;
    menu_snap_dial_key(key, command);
    return test_key_command;
}
static void test_snap_dial_start(volatile u32 *h)
{
    for (u32 i = 0; i < GRKIT_HOST_SNAP_DIAL_WORDS; ++i) h[GRKIT_HOST_SNAP_DIAL / 4 + i] = 0;
    settings_memory[0] = 18 > settings_memory[0] ? 18 : settings_memory[0];
    settings_memory[2 + 17 * 3 + 1] = 1;
    settings_memory[2 + 17 * 3 + 2] = MANAGE_FOCUS_VALUES;
    manage_memory[MANAGE_SNAP_DIAL / 4] = 17 + 1;
    for (u32 i = 0; i < GRKIT_HOST_FOCUS_SNAP_WORDS; ++i) h[GRKIT_HOST_FOCUS_SNAP / 4 + i] = 0;
    test_shot_program = EXPOSURE_MODE_M;
    test_shot_focus = NATIVE_FOCUS_SNAP;
    test_focus_setting_snap = 1;
    test_full_press_snap = test_shot_movie = test_shot_priority = test_iso_setting = test_half_pressed = 0;
    test_snap_cm = 250;
    test_lens = 2500;
    test_applies = test_snap_adjust = 0;
}
static void unit_feet_for_snap_dial(volatile u32 *h, u32 feet)
{
    settings_memory[2 + 14 * 3 + 2] = MANAGE_UNIT_VALUES;
    manage_memory[MANAGE_UNIT / 4] = 14 + 1;
    unit_set(h, feet ? MANAGE_UNIT_FEET : MANAGE_UNIT_METERS);
    if (!feet) manage_memory[MANAGE_UNIT / 4] = 0;
}
static void test_snap_dial_stop(volatile u32 *h)
{
    test_snap_dial_start(h);
    manage_memory[MANAGE_SNAP_DIAL / 4] = 0;
    test_focus_setting_snap = 0;
}
/* The keys that Snap Dial takes: in its exposure programs, still pictures, and
   Snap, with the shutter button up, Up opens and closes the
   adjustment in place of Macro Mode. Elsewhere, after a turn of the front
   dial, and with GRKit Off, the camera keeps its commands. */
static void snap_dial_takes_its_keys_only(void)
{
    volatile u32 *h = test_header, *open = h + GRKIT_HOST_SNAP_DIAL / 4;
    test_snap_dial_start(h);
    /* The dial moves nothing before Up. */
    test_key(1, 0);
    assert(!test_applies && !menu_snap_dial_shown(0) && menu_snap_dial_shown(2) == 2);
    assert(test_key(0, KEY_COMMAND_MACRO) == KEY_COMMAND_SNAP_END && *open == 1 && menu_snap_dial_shown(0) == 1);
    test_key(1, 0);
    assert(test_applies == 1 && test_lens == 3000);
    /* The front dial with Up held leaves the adjustment as it is. */
    assert(test_key(0, KEY_COMMAND_SNAP_END) == KEY_COMMAND_SNAP_END && *open == 1);
    assert(test_key(0, KEY_COMMAND_MACRO) == KEY_COMMAND_SNAP_END && !*open);
    test_key(2, 0);
    assert(test_applies == 1 && menu_focus_snap(250, 2500) == 3000);
    /* With ISO Auto, the open adjustment takes the exposure compensation of
       the dial, and gives it back. A command of the ISO setting stays. */
    test_shot_program = EXPOSURE_MODE_M_AUTO_ISO;
    assert(test_key(1, KEY_COMMAND_EXPOSURE_PLUS) == KEY_COMMAND_EXPOSURE_PLUS && test_applies == 1);
    assert(menu_snap_dial_exposure(KEY_REAR_DIAL_ICON) == KEY_REAR_DIAL_ICON);
    assert(test_key(0, KEY_COMMAND_MACRO) == KEY_COMMAND_SNAP_END && *open == 1);
    assert(!menu_snap_dial_exposure(KEY_REAR_DIAL_ICON) && menu_snap_dial_exposure(0x7dU) == 0x7dU);
    assert(!test_key(1, KEY_COMMAND_EXPOSURE_PLUS) && test_applies == 2 && test_lens == 4000);
    assert(!test_key(2, KEY_COMMAND_EXPOSURE_MINUS) && test_applies == 3 && test_lens == 3000);
    assert(test_key(1, 0x3cU) == 0x3cU && test_applies == 3);
    assert(test_key(0, KEY_COMMAND_MACRO) == KEY_COMMAND_SNAP_END && !*open);
    assert(test_key(2, KEY_COMMAND_EXPOSURE_MINUS) == KEY_COMMAND_EXPOSURE_MINUS && test_applies == 3);
    test_shot_program = EXPOSURE_MODE_M;
    test_key(0, KEY_COMMAND_MACRO);
    assert(test_key(1, 0x3cU) == 0x3cU && test_applies == 3);
    assert(test_key(1, KEY_COMMAND_NONE) == KEY_COMMAND_NONE && test_applies == 4);
    test_key(2, KEY_COMMAND_NONE);
    test_applies = 1;
    /* Another program, another focus mode, movies, the priority program, a
       half-press, and the ISO setting. */
    for (u32 i = 0; i < 6; ++i) {
        *open = 1;
        test_shot_program = i == 0 ? TEST_PROGRAM_OTHER : EXPOSURE_MODE_M;
        test_shot_focus = i == 1 ? 1 : NATIVE_FOCUS_SNAP;
        test_shot_movie = i == 2;
        test_shot_priority = i == 3;
        test_half_pressed = i == 4;
        test_iso_setting = i == 5;
        assert(test_key(0, KEY_COMMAND_MACRO) == KEY_COMMAND_MACRO);
        test_key(1, 0);
        assert(test_applies == 1);
        focus_sync(h);
        assert(!*open);
    }
    test_snap_dial_start(h);
    const u32 services = h[GRKIT_HOST_SERVICES / 4];
    h[GRKIT_HOST_SERVICES / 4] = TEST_SERVICES;
    test_key(0, KEY_COMMAND_MACRO);
    test_key(1, 0);
    assert(*open && menu_focus_snap(250, 2500) == 3000);
    services_word(h, SERVICES_DIAL + DIAL_SUSPENDED)[0] = 1;
    assert(test_key(0, KEY_COMMAND_MACRO) == KEY_COMMAND_MACRO && menu_focus_snap(250, 2500) == 2500);
    focus_sync(h);
    assert(!*open);
    services_word(h, SERVICES_DIAL + DIAL_SUSPENDED)[0] = 0;
    assert(menu_focus_snap(250, 2500) == 2500);
    /* The screens that a key opens in place of the shooting screen close the
       adjustment and keep the distance: the lists of the four-way buttons
       and of Fn, ADJ, MENU, and playback. */
    test_snap_dial_start(h);
    const u32 screens[] = {0x200004eU, 0x2000012U, 0x2000007U, ADJ_CONTROLLER, 0x4000000U, 0x2000000U};
    const u32 shown = services_word(h, SERVICES_MENU + MENU_ROWS_CURRENT)[0];
    test_key(0, KEY_COMMAND_MACRO);
    test_key(1, 0);
    test_key(0, KEY_COMMAND_MACRO);
    for (u32 i = 0; i < sizeof(screens) / sizeof(screens[0]); ++i) {
        test_key(0, KEY_COMMAND_MACRO);
        assert(*open);
        assert(menu_settings_controller(screens[i]) == screens[i] && !*open);
        assert(menu_settings_controller(SHOOTING_CONTROLLER) == SHOOTING_CONTROLLER);
        assert(!*open && !menu_snap_dial_shown(0) && menu_focus_snap(250, 2500) == 3000);
    }
    services_word(h, SERVICES_MENU + MENU_ROWS_CURRENT)[0] = shown;
    h[GRKIT_HOST_SERVICES / 4] = services;
    /* Snap Dial Off: no key and no text changes, and the distance ends. */
    test_snap_dial_start(h);
    test_key(0, KEY_COMMAND_MACRO);
    test_key(1, 0);
    assert(*open && menu_focus_snap(250, 2500) == 3000);
    snap_dial_set(h, 0);
    assert(!*open && menu_focus_snap(250, 2500) == 2500 && h[GRKIT_HOST_MANAGE_COPY / 4 + GRKIT_MANAGE_COPY_SNAP_DIAL] == 1);
    assert(test_key(0, KEY_COMMAND_MACRO) == KEY_COMMAND_MACRO && !*open);
    test_snap_adjust = KEY_SNAP_ADJUST_HELD;
    assert(!menu_snap_dial_free() && test_snap_adjust == KEY_SNAP_ADJUST_HELD);
    snap_dial_set(h, 1);
    assert(test_key(0, KEY_COMMAND_MACRO) == KEY_COMMAND_SNAP_END && *open == 1);
    test_snap_dial_stop(h);
}
/* The ISO setting, which the ISO button opens over the shooting screen: the
   adjustment closes with it, the distance stays, and the camera comes back
   with the dial in its own use. The press of Up that leaves the ISO setting
   opens nothing at its release, and no Macro Mode; the next one opens. */
static void snap_dial_closes_for_the_iso_setting(void)
{
    volatile u32 *h = test_header, *open = h + GRKIT_HOST_SNAP_DIAL / 4;
    for (u32 program = 0; program < 2; ++program) {
        const u32 dial = program ? KEY_COMMAND_EXPOSURE_PLUS : KEY_COMMAND_NONE;
        /* Who sees the ISO setting: the live view, the timer dispatch, the
           dial, only the press of Up that leaves it, then only the command of
           the ISO button, as with the live view off. */
        for (u32 seen = 0; seen < 5; ++seen) {
            test_snap_dial_start(h);
            test_shot_program = program ? EXPOSURE_MODE_M_AUTO_ISO : EXPOSURE_MODE_M;
            test_key(0, KEY_COMMAND_MACRO);
            test_key(1, dial);
            assert(*open == 1 && test_applies == 1 && test_lens == 3000);
            if (seen == 4) assert(menu_snap_dial_iso(0) == 0 && menu_snap_dial_iso(1) == 1);
            test_iso_setting = 1;
            if (seen == 0) assert(!menu_snap_dial_shown(0));
            if (seen == 1) focus_sync(h);
            if (seen == 2) assert(test_key(1, 0x3cU) == 0x3cU);
            if (seen == 3) menu_snap_dial_key(3, 0x102U);
            assert(!*open);
            /* The mark of the camera for a held Up does not blink, before and
               after the ISO setting goes. A turn of the front dial shows it. */
            if (seen == 3) assert(!menu_snap_dial_shown(KEY_SNAP_ADJUST_HELD));
            /* The camera leaves the ISO setting. */
            test_iso_setting = 0;
            if (seen == 3) {
                assert(!menu_snap_dial_shown(KEY_SNAP_ADJUST_HELD) && menu_snap_dial_shown(2) == 2);
                test_key_command = KEY_COMMAND_MACRO;
                menu_snap_dial_key(0, KEY_COMMAND_MACRO);
                assert(test_key_command == KEY_COMMAND_SNAP_END);
            }
            assert(!*open && !menu_snap_dial_shown(0));
            assert(menu_snap_dial_exposure(KEY_REAR_DIAL_ICON) == KEY_REAR_DIAL_ICON);
            assert(test_key(1, dial) == dial && test_applies == 1);
            assert(menu_focus_snap(250, 2500) == 3000);
            assert(test_key(0, KEY_COMMAND_MACRO) == KEY_COMMAND_SNAP_END && *open == 1);
            test_key(1, dial);
            assert(test_applies == 2 && test_lens == 4000);
        }
    }
    /* A press that Snap Dial takes shows the mark at once, and the camera
       shows its own in another program and with Snap Dial Off. */
    test_snap_dial_start(h);
    menu_snap_dial_key(3, 0x102U);
    assert(menu_snap_dial_shown(KEY_SNAP_ADJUST_HELD) == KEY_SNAP_ADJUST_HELD);
    test_shot_program = TEST_PROGRAM_OTHER;
    menu_snap_dial_key(3, 0x102U);
    assert(menu_snap_dial_shown(KEY_SNAP_ADJUST_HELD) == KEY_SNAP_ADJUST_HELD);
    test_shot_program = EXPOSURE_MODE_M;
    snap_dial_set(h, 0);
    assert(menu_snap_dial_shown(KEY_SNAP_ADJUST_HELD) == KEY_SNAP_ADJUST_HELD);
    /* With the adjustment closed before too. */
    test_snap_dial_start(h);
    test_iso_setting = 1;
    menu_snap_dial_key(3, 0x102U);
    test_iso_setting = 0;
    menu_snap_dial_key(0, KEY_COMMAND_MACRO);
    assert(!*open);
    /* A release without its press, as when another screen took it, and a
       release that the front dial used, leave nothing for the next one. */
    menu_snap_dial_key(3, 0x102U);
    menu_snap_dial_key(0, KEY_COMMAND_SNAP_END);
    menu_snap_dial_key(0, KEY_COMMAND_MACRO);
    assert(!*open);
    test_snap_dial_stop(h);
}
/* A state that closes the adjustment uses up a press of Up that waits for its
   release, so the release opens nothing: a half-press, another screen, and the
   ISO button. */
static void snap_dial_uses_up_a_press(void)
{
    volatile u32 *h = test_header, *open = h + GRKIT_HOST_SNAP_DIAL / 4;
    const u32 services = h[GRKIT_HOST_SERVICES / 4];
    h[GRKIT_HOST_SERVICES / 4] = TEST_SERVICES;
    volatile u32 *current = services_word(h, SERVICES_MENU + MENU_ROWS_CURRENT);
    const u32 shown = *current;
    for (u32 opened = 0; opened < 2; ++opened) {
        for (u32 i = 0; i < 4; ++i) {
            test_snap_dial_start(h);
            *current = SHOOTING_CONTROLLER;
            if (opened) test_key(0, KEY_COMMAND_MACRO);
            assert(*open == opened);
            menu_snap_dial_key(3, 0x102U);
            test_half_pressed = i < 2;
            if (i == 0) menu_snap_dial_shown(KEY_SNAP_ADJUST_HELD);
            if (i == 1) focus_sync(h);
            test_half_pressed = 0;
            if (i == 2) {
                menu_settings_controller(0x200004eU);
                menu_settings_controller(SHOOTING_CONTROLLER);
            }
            if (i == 3) menu_snap_dial_iso(0);
            assert(!*open && !menu_snap_dial_shown(KEY_SNAP_ADJUST_HELD));
            test_key_command = KEY_COMMAND_MACRO;
            menu_snap_dial_key(0, KEY_COMMAND_MACRO);
            assert(!*open && test_key_command == KEY_COMMAND_SNAP_END);
            test_key(0, KEY_COMMAND_MACRO);
            assert(*open == 1);
        }
    }
    *current = shown;
    h[GRKIT_HOST_SERVICES / 4] = services;
    test_snap_dial_stop(h);
}
/* Snap Dial is the last row of Focus Settings, On then Off, only on a build
   with its hooks. */
static void snap_dial_is_a_row_of_focus_settings(void)
{
    volatile u32 *h = test_header;
    test_snap_dial_start(h);
    u32 rows = core_group_rows(h, CORE_GROUP_FOCUS);
    const Setting *row = core_group_row(h, CORE_GROUP_FOCUS, rows - 1);
    assert(rows && same(row->label(h), "Snap Dial") && row->values(h) == 2);
    assert(same(row->value_text(h, 0), "On") && same(row->value_text(h, 1), "Off") && row->get(h) == 0);
    row->set(h, 1);
    assert(!snap_dial_on(h) && row->get(h) == 1);
    row->set(h, 0);
    assert(snap_dial_on(h) && h[GRKIT_HOST_MANAGE_COPY / 4 + GRKIT_MANAGE_COPY_SNAP_DIAL] == 2);
    test_snap_dial_stop(h);
    assert(core_group_rows(h, CORE_GROUP_FOCUS) == rows - 1);
}
/* A press of Up does not hide the icon of the front dial beside its value: the
   getter of the icon runs as with Up released (runtime/snap_dial.S:
   snap_dial_icon), until the front dial turns with Up held. */
static void snap_dial_keeps_the_front_dial_icon(void)
{
    volatile u32 *h = test_header;
    test_snap_dial_start(h);
    assert(!menu_snap_dial_free());
    menu_snap_dial_hold(0);
    assert(!test_snap_adjust);
    test_snap_adjust = KEY_SNAP_ADJUST_HELD;
    assert(menu_snap_dial_free() == 1 && !test_snap_adjust);
    menu_snap_dial_hold(1);
    assert(test_snap_adjust == KEY_SNAP_ADJUST_HELD);
    test_shot_program = TEST_PROGRAM_OTHER;
    assert(!menu_snap_dial_free() && test_snap_adjust == KEY_SNAP_ADJUST_HELD);
    test_shot_program = EXPOSURE_MODE_M;
    test_snap_adjust = 2;
    assert(!menu_snap_dial_free() && test_snap_adjust == 2);
    test_snap_dial_stop(h);
}
/* The distances of the dial: its list from the distance of the lens, with
   Infinity after the last one and no step past an end. */
static void snap_dial_steps_through_its_distances(void)
{
    static const int list[] = {300, 400, 500, 600, 700, 850, 1000, 1200, 1400, 1700, 2000, 2500, 3000, 4000, 5000, -1};
    volatile u32 *h = test_header;
    const u32 count = sizeof(list) / sizeof(list[0]);
    test_snap_dial_start(h);
    test_snap_cm = 30;
    test_key(0, KEY_COMMAND_MACRO);
    for (u32 i = 1; i < count; ++i) { test_key(1, 0); assert(test_lens == list[i] && test_applies == i); }
    test_key(1, 0);
    assert(test_applies == count - 1);
    for (u32 i = count - 1; i--;) { test_key(2, 0); assert(test_lens == list[i]); }
    test_applies = 0;
    test_key(2, 0);
    assert(!test_applies && test_lens == 300);
    /* The camera also gives the 0.3 m setting as 40. */
    assert(menu_focus_snap(40, 400) == 300);
    /* A native distance that is not in the list, and Infinity. */
    test_snap_dial_start(h);
    test_snap_cm = 350;
    test_key(0, KEY_COMMAND_MACRO);
    test_key(2, 0);
    assert(test_lens == 3000);
    test_snap_dial_start(h);
    test_snap_cm = (u32)-1;
    test_key(0, KEY_COMMAND_MACRO);
    test_key(1, 0);
    assert(!test_applies);
    test_key(2, 0);
    assert(test_lens == 5000);
    /* The focus mode Infinity gives the Snap setting with no distance. */
    test_focus_setting_snap = 0;
    assert(menu_focus_snap(250, -1) == -1 && menu_focus_snap((u32)-1, -1) == -1);
    test_focus_setting_snap = 1;
    assert(menu_focus_snap((u32)-1, -1) == 5000);
    test_snap_dial_stop(h);
}
/* The distance of the dial stays for its Snap setting. AF modes and movies
   keep their own distance, and another Snap setting, a new lock of AF
   to Snap, and a change of a focus setting end it. */
static void snap_dial_distance_lasts_for_its_setting(void)
{
    volatile u32 *h = test_header, *at = h + GRKIT_HOST_SNAP_DIAL / 4;
    test_snap_dial_start(h);
    settings_memory[2 + 0 * 3 + 2] = MANAGE_FOCUS_VALUES;
    manage_memory[MANAGE_AF_SNAP / 4] = 0 + 1;
    settings_memory[2 + 1 * 3 + 2] = MANAGE_FOCUS_VALUES;
    manage_memory[MANAGE_SNAP_SET / 4] = 1 + 1;
    test_key(0, KEY_COMMAND_MACRO);
    test_key(2, 0);
    assert(test_lens == 2000 && test_snap_cm == 250);
    test_focus_setting_snap = 0;
    assert(menu_focus_snap(250, 2500) == 2500);
    test_focus_setting_snap = 1;
    test_shot_movie = 1;
    assert(menu_focus_snap(250, 2500) == 2500 && menu_focus_snap(100, 1000) == 1000);
    test_shot_movie = 0;
    assert(menu_focus_snap(250, 2500) == 2000);
    assert(menu_focus_snap(100, 1000) == 1000 && menu_focus_snap(250, 2500) == 2500);
    /* AF to Snap: a new lock ends the distance of the dial, which starts from
       the lock and uses it up. */
    test_key(2, 0);
    assert(menu_focus_snap(250, 2500) == 2000);
    af_snap_set(h, 1);
    assert(!at[SNAP_DIAL_MM]);
    test_key(2, 0);
    test_focus_lens(1300);
    test_focus_af(1);
    assert(menu_focus_snap(250, 2500) == 1300 && !at[SNAP_DIAL_MM]);
    test_key(1, 0);
    assert(test_lens == 1400 && menu_focus_snap(250, 2500) == 1400);
    test_focus_af(1);
    test_key(1, 0);
    assert(test_lens == 1700);
    /* A step closer from a lock closer than the list moves nothing. */
    test_focus_lens(200);
    test_focus_af(1);
    assert(menu_focus_snap(250, 2500) == 200);
    test_applies = 0;
    test_key(2, 0);
    assert(!test_applies);
    test_key(1, 0);
    assert(test_lens == 300);
    /* With the Snap setting Infinity, a distance of the dial takes the lock,
       and Infinity itself does not. */
    test_snap_cm = (u32)-1;
    assert(menu_focus_snap(test_snap_cm, -1) == -1);
    test_focus_af(1);
    assert(menu_focus_snap(test_snap_cm, -1) == -1);
    test_key(2, 0);
    assert(test_lens == 5000);
    test_focus_lens(900);
    test_focus_af(1);
    assert(menu_focus_snap(test_snap_cm, -1) == 900 && at[SNAP_DIAL_MM] == 900);
    test_key(1, 0);
    assert(test_lens == 1000);
    /* The lock of an earlier AF waits while the AF of a half-press runs. */
    test_focus_lens(700);
    test_focus_af(1);
    test_half_pressed = 1;
    menu_focus_state(FOCUS_RUNNING);
    assert(menu_focus_snap(test_snap_cm, -1) == 1000);
    menu_focus_state(FOCUS_DONE);
    test_half_pressed = 0;
    assert(menu_focus_snap(test_snap_cm, -1) == 700);
    /* A lock closer than AF to Snap takes keeps the distance of the dial. */
    test_focus_lens(50);
    test_focus_af(1);
    assert(menu_focus_snap(test_snap_cm, -1) == 700);
    /* The dial back at Infinity ends the distance: the next lock leaves
       Infinity, as before the dial. */
    test_key(0, KEY_COMMAND_MACRO);
    if (!at[SNAP_DIAL_OPEN]) test_key(0, KEY_COMMAND_MACRO);
    for (u32 i = 0; i < SNAP_DIAL_LISTED; ++i) test_key(1, 0);
    assert(test_lens == -1 && !at[SNAP_DIAL_MM] && !at[SNAP_DIAL_USED]);
    test_focus_lens(900);
    test_focus_af(1);
    assert(menu_focus_snap(test_snap_cm, -1) == -1 && !at[SNAP_DIAL_MM]);
    test_snap_cm = 250;
    test_key(2, 0);
    assert(menu_focus_snap(250, 2500) == 2000);
    test_focus_lens(50);
    test_focus_af(1);
    assert(menu_focus_snap(250, 2500) == 2000 && at[SNAP_DIAL_MM] == 2000);
    test_snap_cm = 100;
    assert(menu_focus_snap(100, 1000) == 1000);
    test_snap_cm = 250;
    assert(menu_focus_snap(250, 2500) == 2500);
    af_snap_set(h, 0);
    /* Snap Distances Near: the dial starts from its distance. */
    snap_set_set(h, 1);
    test_snap_cm = 100;
    test_key(1, 0);
    assert(test_lens == 600);
    snap_set_set(h, 0);
    assert(!at[SNAP_DIAL_MM]);
    manage_memory[MANAGE_AF_SNAP / 4] = manage_memory[MANAGE_SNAP_SET / 4] = 0;
    test_snap_dial_stop(h);
}
/* Snap Dial in each program: P, Tv, Av, and manual exposure share one distance,
   and the camera keeps the exposure compensation of the ADJ lever. In an AF
   mode with Full Press Snap, the keys work as in Snap, and the full press takes
   the distance. Without Full Press Snap, the camera keeps its keys. */
static void snap_dial_works_in_each_program(void)
{
    volatile u32 *h = test_header, *at = h + GRKIT_HOST_SNAP_DIAL / 4;
    const u32 programs[] = {EXPOSURE_MODE_P, EXPOSURE_MODE_TV, EXPOSURE_MODE_AV, EXPOSURE_MODE_M_AUTO_ISO, EXPOSURE_MODE_M};
    for (u32 press = 0; press < 2; ++press) {
        test_snap_dial_start(h);
        test_full_press_snap = press;
        if (press) { test_shot_focus = 1; test_focus_setting_snap = 0; }
        int lens = 2500;
        for (u32 i = 0; i < 5; ++i) {
            test_shot_program = programs[i];
            focus_sync(h);
            assert(menu_focus_snap(250, 2500) == lens);
            const u32 none = programs[i] == EXPOSURE_MODE_M_AUTO_ISO ? KEY_COMMAND_EXPOSURE_PLUS : KEY_COMMAND_NONE;
            assert(test_key(1, none) == none && menu_focus_snap(250, 2500) == lens);
            assert(test_key(0, KEY_COMMAND_MACRO) == KEY_COMMAND_SNAP_END && menu_snap_dial_shown(0) == 1);
            test_key(2, none);
            lens = i == 0 ? 2000 : i == 1 ? 1700 : i == 2 ? 1400 : i == 3 ? 1200 : 1000;
            assert(menu_focus_snap(250, 2500) == lens && snap_dial_distance(h, 250) == lens);
            assert(test_key(0, KEY_COMMAND_MACRO) == KEY_COMMAND_SNAP_END && !menu_snap_dial_shown(0));
        }
        /* In an AF mode, the dial does not move the lens before that. */
        assert(press ? !test_applies : test_lens == 1000);
        /* The apply of the full press, with the button down. */
        test_half_pressed = 1;
        assert(menu_focus_snap(250, 2500) == 1000);
        test_half_pressed = 0;
        /* A turn of the dial at Infinity, and back at it. */
        test_snap_cm = (u32)-1;
        test_key(0, KEY_COMMAND_MACRO);
        test_key(2, 0);
        assert(menu_focus_snap(test_snap_cm, -1) == 5000);
        test_key(1, 0);
        assert(menu_focus_snap(test_snap_cm, -1) == -1 && !at[SNAP_DIAL_MM]);
        test_snap_cm = 250;
        test_key(2, 0);
        assert(menu_focus_snap(250, 2500) == 2000);
    }
    /* Full Press Snap Off: the distance waits, and Up is of the camera. */
    test_full_press_snap = 0;
    assert(menu_focus_snap(250, 2500) == 2500 && test_key(0, KEY_COMMAND_MACRO) == KEY_COMMAND_MACRO);
    focus_sync(h);
    assert(!at[SNAP_DIAL_OPEN] && at[SNAP_DIAL_MM] == 2000);
    test_full_press_snap = 1;
    assert(menu_focus_snap(250, 2500) == 2000);
    /* The Snap distance priority program keeps the dial of the camera. */
    test_shot_priority = 1;
    assert(test_key(0, KEY_COMMAND_MACRO) == KEY_COMMAND_MACRO && test_key(1, 0x51U) == 0x51U);
    test_snap_dial_stop(h);
}
/* Snap has the distance of the dial in the programs of Snap Dial only, with a
   fixed ISO or ISO Auto, and the lens follows on the shooting screen, once the camera
   can move it. */
static void snap_dial_distance_waits_for_its_programs(void)
{
    volatile u32 *h = test_header, *at = h + GRKIT_HOST_SNAP_DIAL / 4;
    const u32 services = h[GRKIT_HOST_SERVICES / 4];
    test_snap_dial_start(h);
    h[GRKIT_HOST_SERVICES / 4] = TEST_SERVICES;
    volatile u32 *current = services_word(h, SERVICES_MENU + MENU_ROWS_CURRENT);
    const u32 before = *current;
    /* A change of a focus setting ends the distance and moves the lens at
       once. */
    *current = SHOOTING_CONTROLLER;
    settings_memory[2 + 1 * 3 + 1] = 0;
    settings_memory[2 + 1 * 3 + 2] = MANAGE_FOCUS_VALUES;
    manage_memory[MANAGE_SNAP_SET / 4] = 1 + 1;
    test_key(0, KEY_COMMAND_MACRO);
    test_key(1, 0);
    assert(test_lens == 3000);
    snap_set_set(h, 1);
    assert(!at[SNAP_DIAL_MM] && test_lens == (int)focus_close_mm(focus_slot(250)));
    snap_set_set(h, 0);
    manage_memory[MANAGE_SNAP_SET / 4] = 0;
    test_snap_dial_start(h);
    /* The first shooting screen comes without a controller change. */
    *current = 0;
    menu_viewfinder(VIEWFINDER_READY);
    assert(*current == SHOOTING_CONTROLLER);
    test_key(0, KEY_COMMAND_MACRO);
    test_key(2, 0);
    focus_sync(h);
    assert(test_lens == 2000 && test_applies == 1);
    test_shot_program = EXPOSURE_MODE_M_AUTO_ISO;
    focus_sync(h);
    assert(test_applies == 1 && at[SNAP_DIAL_OPEN] && menu_focus_snap(250, 2500) == 2000);
    /* Another program: the camera's own distance, then back. */
    test_shot_program = TEST_PROGRAM_OTHER;
    focus_sync(h);
    assert(test_applies == 2 && test_lens == 2500 && at[SNAP_DIAL_MM] == 2000 && !at[SNAP_DIAL_OPEN]);
    focus_sync(h);
    assert(test_applies == 2);
    test_shot_program = EXPOSURE_MODE_M;
    test_half_pressed = 1;
    focus_sync(h);
    assert(test_applies == 2);
    test_half_pressed = 0;
    test_camera_busy = 1;
    focus_sync(h);
    assert(test_applies == 3 && test_lens == 2500);
    test_camera_busy = 0;
    focus_sync(h);
    focus_sync(h);
    assert(test_applies == 4 && test_lens == 2000);
    /* The Snap distance priority program keeps its distance. */
    test_shot_priority = 1;
    assert(menu_focus_snap(250, 2500) == 2500);
    test_shot_priority = 0;
    /* Snap Dial Off in a menu moves the lens back on the shooting screen. */
    *current = SETTINGS_SUBMENU;
    snap_dial_set(h, 0);
    focus_sync(h);
    assert(test_applies == 4 && at[SNAP_DIAL_APPLY]);
    *current = SHOOTING_CONTROLLER;
    focus_sync(h);
    assert(test_applies == 5 && test_lens == 2500 && !at[SNAP_DIAL_APPLY]);
    /* Without Snap, nothing moves the lens. */
    snap_dial_set(h, 1);
    test_key(0, KEY_COMMAND_MACRO);
    test_key(2, 0);
    test_shot_focus = 1;
    test_focus_setting_snap = 0;
    test_applies = 0;
    focus_sync(h);
    assert(!test_applies && !at[SNAP_DIAL_APPLY]);
    test_shot_focus = NATIVE_FOCUS_SNAP;
    test_focus_setting_snap = 1;
    /* Another screen closes the adjustment. */
    focus_sync(h);
    at[SNAP_DIAL_OPEN] = 1;
    menu_settings_controller(ADJ_CONTROLLER);
    assert(!at[SNAP_DIAL_OPEN] && at[SNAP_DIAL_MM]);
    at[SNAP_DIAL_OPEN] = 1;
    menu_settings_controller(SHOOTING_CONTROLLER);
    assert(at[SNAP_DIAL_OPEN]);
    *current = before;
    h[GRKIT_HOST_SERVICES / 4] = services;
    test_snap_dial_stop(h);
}
/* The texts of the Snap setting show the distance of the dial. The text of
   Infinity, which menus show for other settings, does on the shooting screen
   only. */
static void snap_dial_texts_show_the_distance(void)
{
    volatile u32 *h = test_header;
    const u32 view = 0x5a000000, services = h[GRKIT_HOST_SERVICES / 4];
    const u16 *slots = (const u16 *)(h + GRKIT_HOST_FOCUS_TEXT / 4);
    volatile u32 *current;
    test_snap_dial_start(h);
    h[GRKIT_HOST_SERVICES / 4] = TEST_SERVICES;
    current = services_word(h, SERVICES_MENU + MENU_ROWS_CURRENT);
    const u32 before = *current;
    *current = SHOOTING_CONTROLLER;
    assert(!menu_text_override(view, SNAP_DISTANCE_TEXT + 5) && !menu_text_override(view, SNAP_INFINITY_TEXT));
    menu_string_text(view, SNAP_DISTANCE_TEXT + 5);
    assert(!menu_string_text(view, SNAP_DISTANCE_TEXT + 5));
    test_key(0, KEY_COMMAND_MACRO);
    test_key(2, 0);
    test_key(2, 0);
    assert(menu_string_text(view, SNAP_DISTANCE_TEXT + 5));
    assert(menu_text_override(view, SNAP_DISTANCE_TEXT + 5) && same(slots + 5 * FOCUS_TEXT_UNITS, "1.7m"));
    assert(!menu_text_override(view, SNAP_DISTANCE_TEXT + 4));
    for (u32 i = 0; i < 6; ++i) test_key(1, 0);
    assert(test_lens == -1 && menu_text_override(view, SNAP_DISTANCE_TEXT + 5));
    assert(slots[5 * FOCUS_TEXT_UNITS] == 0x221e && !slots[5 * FOCUS_TEXT_UNITS + 1]);
    /* The text ends with the use of the distance, and lays out again. */
    menu_string_text(view, SNAP_DISTANCE_TEXT + 5);
    focus_sync(h);
    menu_string_text(view, SNAP_DISTANCE_TEXT + 5);
    test_focus_setting_snap = 0;
    focus_sync(h);
    assert(!menu_text_override(view, SNAP_DISTANCE_TEXT + 5) && menu_string_text(view, SNAP_DISTANCE_TEXT + 5));
    test_snap_dial_start(h);
    test_snap_cm = (u32)-1;
    test_key(0, KEY_COMMAND_MACRO);
    test_key(2, 0);
    test_key(2, 0);
    assert(menu_text_override(view, SNAP_INFINITY_TEXT));
    assert(same((const u16 *)(h + GRKIT_HOST_SNAP_DIAL / 4 + SNAP_DIAL_TEXT), "4m"));
    unit_feet_for_snap_dial(h, 1);
    assert(menu_text_override(view, SNAP_INFINITY_TEXT));
    assert(same((const u16 *)(h + GRKIT_HOST_SNAP_DIAL / 4 + SNAP_DIAL_TEXT), "13ft"));
    unit_feet_for_snap_dial(h, 0);
    *current = ADJ_CONTROLLER;
    assert(!menu_text_override(view, SNAP_INFINITY_TEXT) && !menu_string_text(view, SNAP_INFINITY_TEXT));
    *current = before;
    h[GRKIT_HOST_SERVICES / 4] = services;
    test_snap_dial_stop(h);
}
#endif
/* A string view lays out a Snap distance again when it showed the distance
   in the other unit or in a unit that the core did not note, and a manual
   focus scale sets its icons again at its update. Other texts and scales in
   the noted unit keep their layout. */
static void a_unit_change_lays_out_the_distances_again(void)
{
    volatile u32 *h = test_header;
    u32 a = TEST_OBJECTS + 0x100, b = TEST_OBJECTS + 0x200, i;
    install_tab_modules();
    settings_memory[0] = 15;
    settings_memory[2 + 14 * 3 + 2] = MANAGE_UNIT_VALUES;
    manage_memory[MANAGE_UNIT / 4] = 14 + 1;
    assert(!menu_string_text(a, SNAP_DISTANCE_TEXT - 1) && !menu_string_text(a, SNAP_DISTANCE_TEXT + SNAP_DISTANCE_TEXTS));
    assert(menu_string_text(a, SNAP_DISTANCE_TEXT) && !menu_string_text(a, SNAP_DISTANCE_TEXT + 7));
    unit_set(h, MANAGE_UNIT_FEET);
    assert(menu_string_text(a, SNAP_DISTANCE_TEXT + 6) && !menu_string_text(a, SNAP_DISTANCE_TEXT + 6));
    assert(menu_string_text(b, SNAP_DISTANCE_TEXT) && !menu_string_text(b, SNAP_DISTANCE_TEXT));
    /* A full list gives the oldest slot to the next view. */
    for (i = 0; i < DISTANCE_VIEW_SLOTS; ++i) assert(menu_string_text(TEST_OBJECTS + 0x400 + 4 * i, SNAP_DISTANCE_TEXT));
    assert(menu_string_text(a, SNAP_DISTANCE_TEXT));
    scale_icon_setups = 0;
    menu_scale_update(a);
    assert(scale_icon_setups == 1 && scale_icon_last == a);
    menu_scale_update(a);
    assert(scale_icon_setups == 1);
    unit_set(h, MANAGE_UNIT_METERS);
    menu_scale_update(a);
    menu_scale_update(a);
    assert(scale_icon_setups == 2);
}
/* A TopMenu whose native tabs t have the title 0x100 + t. The camera keeps
   the positions of the tabs, or clears each position as its tab closes. */
#define TEST_TOP (TEST_OBJECTS + 0x1000U)
static u32 tab_keeps, tab_headers, tab_fills, tab_saved, tab_saved_row;
static u32 top_title(u32 tab) { return HALF(TEST_TOP, MENU_TOP_BLOCKS + tab * MENU_TOP_BLOCK_SIZE + MENU_TAB_TITLE); }
static volatile u32 *top_row(u32 tab) { return &WORD(TEST_TOP, MENU_TOP_RECORDS + MENU_TOP_RECORD_SIZE * tab + 8); }
static u32 list_row;
static unsigned tab_header(unsigned top) { ++tab_headers; return top; }
/* The list takes the row of the record. */
static unsigned tab_fill(unsigned top) { ++tab_fills; list_row = *top_row(BYTE(top, MENU_TOP_TAB)); return 0; }
static unsigned tab_store(unsigned top) { *top_row(BYTE(top, MENU_TOP_TAB)) = list_row; return 0; }
static unsigned tab_level(unsigned top, unsigned level) { BYTE(top, MENU_TOP_LEVEL) = (u8)level; return 0; }
static unsigned tab_set(unsigned top, unsigned tab)
{
    if (tab_keeps) tab_store(top);
    else *top_row(BYTE(top, MENU_TOP_TAB)) = 0;
    BYTE(top, MENU_TOP_TAB) = (u8)tab;
    tab_header(top);
    return tab_fill(top);
}
/* The camera loads what it saved for a return, else it starts at tab 0. */
static unsigned tab_enter(unsigned top, unsigned id)
{
    u32 back = id == MENU_RETURN_CONTROLLER;
    BYTE(top, MENU_TOP_TAB) = (u8)(back ? tab_saved : 0);
    for (u32 t = 0; t < MENU_TABS_NATIVE; ++t) *top_row(t) = back && t == MENU_TAB_SETUP ? tab_saved_row : 0;
    BYTE(top, MENU_TOP_LEVEL) = MENU_LEVEL_ROWS;
    return 0;
}
/* MENU ends: the camera saves the tab and the position of Setup. */
static void menu_ends(void)
{
    menu_tab_store(TEST_TOP);
    assert(top_title(MENU_TAB_SETUP) == 0x100 + MENU_TAB_SETUP);
    tab_saved = BYTE(TEST_TOP, MENU_TOP_TAB);
    tab_saved_row = *top_row(MENU_TAB_SETUP);
}
/* The touch of the icon of GRKit (runtime/menu.S), which no test makes. */
void menu_tab_tap(u32 top, u32 tab) { (void)top; (void)tab; }
static void menu_starts(u32 id) { menu_tab_enter(TEST_TOP, id); tab_fill(TEST_TOP); }
static void the_tab_of_grkit_shares_the_place_of_setup(void)
{
    volatile u32 *h = test_header;
    install_tab_modules();
    for (u32 t = 0; t < MENU_TABS_NATIVE; ++t)
        HALF(TEST_TOP, MENU_TOP_BLOCKS + t * MENU_TOP_BLOCK_SIZE + MENU_TAB_TITLE) = (u16)(0x100 + t);
    BYTE(TEST_TOP, MENU_TOP_LEVEL) = MENU_LEVEL_TABS;
    /* Without rows, the native tabs wrap. */
    menu_tab_prev(TEST_TOP, 0);
    assert(menu_tab_current(TEST_TOP) == MENU_TAB_SETUP);
    menu_tab_next(TEST_TOP, 0);
    assert(!menu_tab_current(TEST_TOP));
    menu_rows_install(h);
    for (tab_keeps = 0; tab_keeps < 2; ++tab_keeps) {
        /* Each tab in turn. GRKit is after Setup, and a repeat stops there. */
        for (u32 t = 0; t <= MENU_TAB_GRKIT; ++t) {
            assert(menu_tab_current(TEST_TOP) == t && BYTE(TEST_TOP, MENU_TOP_TAB) <= MENU_TAB_SETUP);
            assert(top_title(MENU_TAB_SETUP) == (t == MENU_TAB_GRKIT ? MENU_ROW_LABEL_TEXT : 0x100 + MENU_TAB_SETUP));
            list_row = 20 + t;
            tab_fills = 0;
            menu_tab_next(TEST_TOP, 1);
            assert(!tab_fills == (t == MENU_TAB_GRKIT));
        }
        menu_tab_next(TEST_TOP, 0);
        assert(!menu_tab_current(TEST_TOP) && top_title(MENU_TAB_SETUP) == 0x100 + MENU_TAB_SETUP);
        /* Back through GRKit and Setup, each at its own position. */
        menu_tab_prev(TEST_TOP, 1);
        assert(!menu_tab_current(TEST_TOP));
        menu_tab_prev(TEST_TOP, 0);
        assert(menu_tab_current(TEST_TOP) == MENU_TAB_GRKIT && list_row == (tab_keeps ? 25U : 0U));
        menu_tab_prev(TEST_TOP, 0);
        assert(menu_tab_current(TEST_TOP) == MENU_TAB_SETUP && list_row == (tab_keeps ? 24U : 0U));
        /* A touch of the other tab in the same place, then of the current
           tab, which the native method takes. */
        assert(menu_tab_touched(TEST_TOP, MENU_TAB_GRKIT) == -1 && menu_tab_current(TEST_TOP) == MENU_TAB_GRKIT);
        assert(BYTE(TEST_TOP, MENU_TOP_LEVEL) == MENU_LEVEL_ROWS);
        assert(menu_tab_touched(TEST_TOP, MENU_TAB_GRKIT) == (int)MENU_TAB_SETUP);
        /* A page of GRKit returns to its row. The camera saves Setup. */
        list_row = 7;
        menu_ends();
        assert(tab_saved == MENU_TAB_SETUP && tab_saved_row == (tab_keeps ? 24U : 0U));
        menu_starts(MENU_RETURN_CONTROLLER);
        assert(menu_tab_current(TEST_TOP) == MENU_TAB_GRKIT && list_row == 7);
        /* A page of another tab returns to that tab. */
        assert(menu_tab_touched(TEST_TOP, MENU_TAB_SETUP) == -1);
        menu_ends();
        menu_starts(MENU_RETURN_CONTROLLER);
        assert(menu_tab_current(TEST_TOP) == MENU_TAB_SETUP);
        /* A new MENU after one that closed on GRKit starts at the first tab,
           and GRKit at its first row. */
        menu_tab_touched(TEST_TOP, MENU_TAB_GRKIT);
        list_row = 7;
        menu_ends();
        menu_starts(MENU_OPEN_SHOOTING);
        assert(!menu_tab_current(TEST_TOP));
        menu_tab_touched(TEST_TOP, MENU_TAB_GRKIT);
        assert(!list_row);
        menu_tab_touched(TEST_TOP, 0);
    }
}
#endif

static void registered_icons_use_committed_values_and_restore_the_native_slot(void)
{
    reset();
    volatile u32 *h=test_header;
    u32 descriptor=TEST_PAGE+9*TEST_PAGE_SIZE, condition=descriptor+32, icon=descriptor+64;
    h[GRKIT_HOST_LEGACY_TONE_OWNER/4]=0;
    h[GRKIT_HOST_ACTIVE/4]=h[GRKIT_HOST_RECORDS/4]+GRKIT_RECORD_SIZE;
    assert(menu_viewfinder_icon_select(0x166,0)==0x166);
    PAGE_WORD(descriptor,0)=24; PAGE_WORD(descriptor,4)=1; PAGE_WORD(descriptor,8)=1;
    PAGE_WORD(descriptor,12)=1; PAGE_WORD(descriptor,16)=condition; PAGE_WORD(descriptor,20)=icon;
    PAGE_WORD(condition,0)=GRKIT_CORE_TONE; PAGE_WORD(condition,4)=2; PAGE_WORD(condition,8)=0;
    PAGE_WORD(icon,0)=16; PAGE_WORD(icon,4)=2; PAGE_WORD(icon,8)=GRKIT_CORE_TONE;
    h[GRKIT_HOST_INDICATOR_COUNT/4]=1;
    h[GRKIT_HOST_INDICATORS/4]=descriptor; h[GRKIT_HOST_INDICATORS/4+1]=0;
    assert(menu_viewfinder_icon_select(0x166,0)==0x8001);
    h[GRKIT_HOST_PREVIEW/4]=h[GRKIT_HOST_RECORDS/4]+3*GRKIT_RECORD_SIZE;
    assert(menu_viewfinder_icon_select(0x166,0)==0x8001);
    assert(menu_viewfinder_icon_select(0x166,1)==0x8001);
    h[GRKIT_HOST_ACTIVE/4]=0;
    assert(menu_viewfinder_icon_select(0x167,0)==0x167);
    h[GRKIT_HOST_ACTIVE/4]=h[GRKIT_HOST_RECORDS/4];
    h[GRKIT_HOST_SERVICES/4]=TEST_SERVICES;
    services_memory[SERVICES_SUSPENDED/4]=1;
    services_memory[(SERVICES_SUSPENDED+4)/4]=descriptor;
    services_memory[(SERVICES_SUSPENDED+8)/4]=descriptor+128;
    assert(menu_viewfinder_icon_select(0x168,0)==0x168);
    services_memory[SERVICES_SUSPENDED/4]=0;
    /* A zero-valued strength still selects its weak tile, independent of
       the separate boolean setting used by its indicator. */
    PAGE_WORD(icon,4)=1; PAGE_WORD(icon,8)=0; PAGE_WORD(icon,12)=4;
    settings_memory[SETTINGS_ENTRY(0)+1]=0;
    assert(module_icon_value(h,icon,10)==GRKIT_ICON_MODULE_TILE(14));
    settings_memory[SETTINGS_ENTRY(0)+1]=2;
    assert(module_icon_value(h,icon,10)==GRKIT_ICON_MODULE_TILE(16));
}

/* Fn on the row of the value that names an Fn setting (ABI 2.5) steps
   that setting in place, wraps after its last value, and redraws the ADJ
   canvas. The page value stays uncommitted. Fn on another row, on the root,
   and on a page without the field opens the settings as before. */
static void fn_steps_the_setting_of_its_row(void)
{
    volatile u32 *h = test_header;
    const u32 page = TEST_PAGE + GUIDES_MODULE * TEST_PAGE_SIZE;
    reset();
    adj_controllers();
    GUIDE_STYLE = 1;
    menu_open(h, GUIDES_MODULE);
    h[GRKIT_HOST_MENU_CURSOR / 4] = 3;
    assert(!fn_step(h, ADJ_A));
    /* Golden Ratio (value 3) steps Date LOOK: handle 2, three values. */
    *page_at(page) = PAGE_FN; *page_at(page + PAGE_FN_VALUE) = 3; *page_at(page + PAGE_FN_SETTING) = 2;
    DATE_LOOK = 1;
    /* The Fn hint shows the rotate icon on the same rows. */
    assert(fn_setting(h, ADJ_A) == 2);
    test_movie = 1;
    assert(fn_setting(h, ADJ_A) == PAGE_NO_FN && !fn_step(h, ADJ_A) && DATE_LOOK == 1);
    test_movie = 0;
    preview_invalidations = 0;
    assert(fn_step(h, ADJ_A) && DATE_LOOK == 2);
    assert(preview_invalidations == 1 && preview_invalidated == 0x5a000000);
    assert(fn_step(h, ADJ_A) && DATE_LOOK == 0 && preview_invalidations == 2);
    assert(h[GRKIT_HOST_MENU_LEVEL / 4] == MENU_MODULE && h[GRKIT_HOST_MODULE / 4] == GUIDES_MODULE);
    assert(h[GRKIT_HOST_MENU_CURSOR / 4] == 3 && GUIDE_STYLE == 1);
    h[GRKIT_HOST_MENU_CURSOR / 4] = 2;
    assert(fn_setting(h, ADJ_A) == PAGE_NO_FN && !fn_step(h, ADJ_A) && DATE_LOOK == 0);
    assert(menu_back(h) && h[GRKIT_HOST_MENU_LEVEL / 4] == MENU_ROOT);
    assert(!fn_step(h, ADJ_A));
    /* INSTALL clears the value for a setting that the camera does not have. */
    menu_open(h, GUIDES_MODULE);
    h[GRKIT_HOST_MENU_CURSOR / 4] = 3;
    *page_at(page + PAGE_FN_VALUE) = 0;
    assert(!fn_step(h, ADJ_A) && DATE_LOOK == 0);
    *page_at(page) = 40;
}

/* A crop change that waits tries again on its timer: during a half-press,
   and on GR IV while the back end makes a shot. It applies after the
   release, and after the back end has written the shot. */
static void crop_waits_on_its_timer(void)
{
    volatile u32 *timer;
    unsigned sets = test_crop_sets;
    test_header[GRKIT_HOST_SERVICES / 4] = TEST_SERVICES;
    timer = services_word(test_header, SERVICES_CROP_TIMER);
    /* A factor that the camera does not know: crop_sync sets Off. */
    test_crop_bits = 0x12345678U;
    test_half_pressed = 1;
    crop_follow(test_header);
    assert(test_crop_sets == sets && crop_wait_ms == CROP_WAIT_MS);
    assert(timer[0] == 0x20000U + crop_wait_ids);
    ui_timer_fired(0, timer[0]);
    assert(test_crop_sets == sets && timer[0] == 0x20000U + crop_wait_ids);
    test_half_pressed = 0;
#ifdef FW_QUEUE_COMPLETE
    test_header[GRKIT_HOST_CROP_QUEUE_FLAGS / 4] = CROP_QUEUE_STARTED;
    ui_timer_fired(0, timer[0]);
    assert(test_crop_sets == sets && timer[0] == 0x20000U + crop_wait_ids);
    test_header[GRKIT_HOST_CROP_QUEUE_FLAGS / 4] |= CROP_QUEUE_WRITTEN;
#endif
    /* The ADJ preview painted its frame in the view of the factor before. */
    test_header[GRKIT_HOST_FRAME_PREVIEW_ADJ / 4] = TEST_OBJECTS;
    WORD(TEST_OBJECTS, ADJ_CANVAS) = 0x1234U;
    preview_invalidated = 0;
    ui_timer_fired(0, timer[0]);
    assert(test_crop_sets == sets + 1 && test_crop_bits == 0x3f800000U && !timer[0]);
    assert(preview_invalidated == 0x1234U);
    test_header[GRKIT_HOST_FRAME_PREVIEW_ADJ / 4] = 0;
    WORD(TEST_OBJECTS, ADJ_CANVAS) = 0;
#ifdef FW_QUEUE_COMPLETE
    test_header[GRKIT_HOST_CROP_QUEUE_FLAGS / 4] = 0;
#endif
    /* A timer that fires in the live view of movies ends without a change. */
    test_crop_bits = 0x12345678U;
    test_half_pressed = 1;
    crop_follow(test_header);
    test_half_pressed = 0;
    test_header[GRKIT_HOST_FRAME_OWNER / 4] = TEST_OBJECTS;
    BYTE(TEST_OBJECTS, LIVEVIEW_MOVIE) = 1;
    ui_timer_fired(0, timer[0]);
    assert(test_crop_sets == sets + 1 && test_crop_bits == 0x12345678U && !timer[0]);
    BYTE(TEST_OBJECTS, LIVEVIEW_MOVIE) = 0;
    test_header[GRKIT_HOST_FRAME_OWNER / 4] = 0;
    test_crop_bits = 0x3f800000U;
}
/* GR IIIx names the crops by the focal lengths of its 40 mm lens, in the
   texts and in the tiles after those of the other cameras. The other
   cameras keep the module texts and tiles, and so do other settings and
   Off. */
static void crops_name_the_focal_lengths_of_the_lens(void)
{
    static const unsigned short fifty[]={'5','0','m','m',0}, longest[]={'1','0','0','m','m',0};
    test_lens_40mm=0;
    assert(crop_text(GRKIT_CORE_CROP,1)==0);
    assert(crop_tile(GRKIT_CORE_CROP,1)==1 && crop_tile(GRKIT_CORE_CROP,4)==4);
    test_lens_40mm=1;
    assert(memcmp(crop_text(GRKIT_CORE_CROP,1),fifty,sizeof(fifty))==0);
    assert(memcmp(crop_text(GRKIT_CORE_CROP,4),longest,sizeof(longest))==0);
    assert(crop_text(GRKIT_CORE_CROP,0)==0 && crop_text(GRKIT_CORE_CROP,5)==0);
    assert(crop_text(GRKIT_CORE_ASPECT,1)==0 && crop_text(0,1)==0);
    assert(crop_tile(GRKIT_CORE_CROP,1)==5 && crop_tile(GRKIT_CORE_CROP,4)==8);
    assert(crop_tile(GRKIT_CORE_CROP,0)==0 && crop_tile(GRKIT_CORE_CROP,5)==5);
    assert(crop_tile(GRKIT_CORE_ASPECT,1)==1);
    test_lens_40mm=0;
}
static volatile u32 *persist_test_buffer(void)
{
    return services_word(test_header, SERVICES_PERSIST);
}
static u32 persist_test_core(u32 handle)
{
    return persist_test_buffer()[GRKIT_PERSIST_CORE / 4 + handle - GRKIT_CORE_SETTING_BASE];
}
static u32 persist_test_module(u32 handle)
{
    return persist_test_buffer()[GRKIT_PERSIST_MODULES / 4 + handle * GRKIT_PERSIST_MODULE_WORDS + 1];
}
static void persist_test_request(u32 ticket)
{
    volatile u32 *p = persist_test_buffer();
    p[GRKIT_PERSIST_RELEASE / 4] = p[GRKIT_PERSIST_READY / 4];
    p[GRKIT_PERSIST_REQUEST / 4] = ticket;
    persist_poll(test_header);
    assert(p[GRKIT_PERSIST_READY / 4] == ticket);
}
/* A shared edit immediately followed by entering U1 must be exportable
   there. The whole file, including Fn, Toning and module values, comes
   from the shared copy; only global settings follow live changes. */
static void persistence_exports_shared_values_while_a_snapshot_applies(void)
{
    volatile u32 *h = test_header, *p;
    dial_reset();
    p = persist_test_buffer();
    HALF(dial_record(0), GRKIT_RECORD_CODE) = 0x8123;
    HALF(dial_record(1), GRKIT_RECORD_CODE) = 0x8456;
    dial_saved_settings();
    dial_save(h, 1);
    dial_saved_base();
    persist_baseline(h, p);
    assert(p[GRKIT_PERSIST_REVISION / 4] == 1 && !p[GRKIT_PERSIST_READY / 4]);
    /* The exact lost-write window: edit P, then enter U1 before a poll. */
    h[GRKIT_HOST_ACTIVE / 4] = dial_record(0);
    h[GRKIT_HOST_CROP / 4] = 3;
    h[GRKIT_HOST_BORDER / 4] = 2;
    recipe_fn_write(dial_record(0), 101);
    BYTE(dial_record(0), GRKIT_RECORD_TONING) = 2;
    GUIDE_STYLE = 4;
    dial_enter(h, 1);
    assert(dial_word(h, DIAL_ACTIVE)[0] == 1 && tone_value(h) == 2);
    persist_test_request(1);
    assert(p[GRKIT_PERSIST_REVISION / 4] == 2);
    assert(persist_test_core(GRKIT_CORE_TONE) == 0x8123);
    assert(persist_test_core(GRKIT_CORE_CROP) == 3 && persist_test_core(GRKIT_CORE_BORDER) == 2);
    assert(p[GRKIT_PERSIST_EFFECTS / 4] == 0x123);
    assert(p[GRKIT_PERSIST_EFFECTS / 4 + 1] == 101 && p[GRKIT_PERSIST_EFFECTS / 4 + 2] == 2);
    assert(persist_test_module(0) == 4);
    /* Continuous temporary changes and other files' counters cannot
       change the main revision or prevent its debounce from settling. */
    h[GRKIT_HOST_CROP / 4] = 4;
    h[GRKIT_HOST_BORDER / 4] = 1;
    recipe_fn_write(dial_record(0), 321);
    BYTE(dial_record(0), GRKIT_RECORD_TONING) = 5;
    GUIDE_STYLE = 1;
    ++h[GRKIT_HOST_STATE_CHANGES / 4];
    ++h[GRKIT_HOST_RECIPE_CHANGES / 4];
    persist_test_request(2);
    assert(p[GRKIT_PERSIST_REVISION / 4] == 2 && persist_test_module(0) == 4);
    assert(p[GRKIT_PERSIST_EFFECTS / 4 + 1] == 101 && p[GRKIT_PERSIST_EFFECTS / 4 + 2] == 2);
    /* ADJ selection and module position are global even in U1. */
    h[GRKIT_HOST_ADJ_OPEN / 4] = 1;
    settings_memory[SETTINGS_ENTRY(4) + 1] = 3;
    persist_test_request(3);
    assert(p[GRKIT_PERSIST_REVISION / 4] == 3);
    assert(persist_test_core(GRKIT_CORE_ADJ) == 1 && persist_test_module(4) == 3);
    dial_leave(h);
    persist_test_request(4);
    assert(p[GRKIT_PERSIST_REVISION / 4] == 3);
    assert(h[GRKIT_HOST_CROP / 4] == 3 && persist_test_core(GRKIT_CORE_CROP) == 3);
}
/* The largest export must include the last effect and setting. The table
   has 80 module settings, nine management settings, 64 effect choices,
   three globals, and four kept settings of missing modules. Kept entries
   remain global; only dial-owned settings and all effect adjustments use
   the shared copy while a user-mode snapshot applies. */
static void persistence_exports_the_capacity_boundaries_in_user_modes(void)
{
    volatile u32 *h = test_header, *p;
    const u32 owned = 80, last_effect = GRKIT_TEXT_RECORDS - 1, last_setting = GRKIT_MODULE_SETTINGS_MAX - 1;
    const u32 kept = owned + 3 * MANAGE_PER_MODULE + 64 + 3;
    const u32 effect_at = GRKIT_PERSIST_EFFECTS / 4 + last_effect * GRKIT_PERSIST_EFFECT_WORDS;
    const u32 module_at = GRKIT_PERSIST_MODULES / 4 + last_setting * GRKIT_PERSIST_MODULE_WORDS;
    dial_reset();
    p = persist_test_buffer();
    h[GRKIT_HOST_COUNT / 4] = GRKIT_TEXT_RECORDS;
    h[GRKIT_HOST_ACTIVE / 4] = dial_record(last_effect);
    settings_memory[0] = GRKIT_MODULE_SETTINGS_MAX;
    manage_memory[MANAGE_SETTINGS / 4] = owned;
    manage_memory[MANAGE_SWITCH / 4] = kept - 2;
    manage_memory[MANAGE_START / 4] = kept - 1;
    manage_memory[MANAGE_UNIT / 4] = kept;
    for (u32 i = 0; i < GRKIT_TEXT_RECORDS; ++i) {
        HALF(dial_record(i), GRKIT_RECORD_CODE) = (u16)(0x8000U + i);
        recipe_fn_write(dial_record(i), i + 100);
        BYTE(dial_record(i), GRKIT_RECORD_TONING) = (u8)(i % 9);
    }
    for (u32 i = 0; i < GRKIT_MODULE_SETTINGS_MAX; ++i) {
        settings_memory[SETTINGS_ENTRY(i)] = 1000 + i;
        settings_memory[SETTINGS_ENTRY(i) + 1] = i < owned || i >= kept ? i + 10 : 0;
        settings_memory[SETTINGS_ENTRY(i) + 2] = 1000;
    }
    settings_memory[SETTINGS_ENTRY(owned - 3)] = 0; /* Unsaved. */
    settings_memory[SETTINGS_ENTRY(owned - 2) + 1] = 0; /* Saved zero. */
    persist_baseline(h, p);
    assert(p[GRKIT_PERSIST_EFFECT_COUNT / 4] == GRKIT_TEXT_RECORDS);
    assert(p[GRKIT_PERSIST_MODULE_COUNT / 4] == GRKIT_MODULE_SETTINGS_MAX);
    assert(p[effect_at] == last_effect && p[effect_at + 1] == last_effect + 100 && p[effect_at + 2] == last_effect % 9);
    assert(p[module_at] == 1000 + last_setting && p[module_at + 1] == last_setting + 10);
    assert(p[GRKIT_PERSIST_MODULES / 4 + (owned - 3) * GRKIT_PERSIST_MODULE_WORDS] == 0);
    assert(persist_test_module(owned - 3) == 0 && persist_test_module(owned - 2) == 0);
    /* U1 changes the last dial-owned module setting and the final effect.
       The copy must contain the full arrays, not just their first items. */
    dial_snapshot(h);
    dial_word(h, DIAL_ACTIVE)[0] = 1;
    h[GRKIT_HOST_ACTIVE / 4] = dial_record(0);
    recipe_fn_write(dial_record(last_effect), 999);
    BYTE(dial_record(last_effect), GRKIT_RECORD_TONING) = 8;
    settings_memory[SETTINGS_ENTRY(owned - 1) + 1] = 888;
    settings_memory[SETTINGS_ENTRY(owned - 2) + 1] = 777;
    settings_memory[SETTINGS_ENTRY(owned - 3) + 1] = 666;
    persist_test_request(1);
    assert(p[GRKIT_PERSIST_REVISION / 4] == 1);
    assert(persist_test_core(GRKIT_CORE_TONE) == 0x8000U + last_effect);
    assert(p[effect_at + 1] == last_effect + 100 && p[effect_at + 2] == last_effect % 9);
    assert(persist_test_module(owned - 1) == owned + 9);
    assert(persist_test_module(owned - 2) == 0 && persist_test_module(owned - 3) == 0);
    for (u32 i = kept; i < GRKIT_MODULE_SETTINGS_MAX; ++i) {
        assert(!dial_set_holds(h, settings_memory, i));
        assert(persist_test_module(i) == i + 10);
    }
    /* A kept zero remains an explicit ID/value pair at the final offset. */
    settings_memory[SETTINGS_ENTRY(last_setting) + 1] = 0;
    persist_test_request(2);
    assert(p[GRKIT_PERSIST_REVISION / 4] == 2);
    assert(p[module_at] == 1000 + last_setting && p[module_at + 1] == 0);
    assert(p[effect_at + 1] == last_effect + 100 && persist_test_module(owned - 1) == owned + 9);
}

static void persistence_freezes_the_complete_file_until_release(void)
{
    volatile u32 *h = test_header, *p;
    u32 frozen[GRKIT_PERSIST_WORDS], barriers;
    dial_reset();
    p = persist_test_buffer();
    persist_baseline(h, p);
    persist_test_request(1);
    memcpy(frozen, (const void *)p, sizeof frozen);
    h[GRKIT_HOST_CROP / 4] = 4;
    recipe_fn_write(dial_record(1), 18);
    BYTE(dial_record(1), GRKIT_RECORD_TONING) = 6;
    GUIDE_STYLE = 0;
    dial_snapshot(h);
    dial_word(h, DIAL_ACTIVE)[0] = 1;
    h[GRKIT_HOST_CROP / 4] = 1;
    p[GRKIT_PERSIST_REQUEST / 4] = 2;
    barriers = persist_barriers;
    persist_poll(h);
    assert(persist_barriers == barriers);
    assert(!memcmp(frozen + GRKIT_PERSIST_READY / 4, (const void *)(p + GRKIT_PERSIST_READY / 4),
                   sizeof frozen - GRKIT_PERSIST_READY));
    p[GRKIT_PERSIST_RELEASE / 4] = 1;
    persist_poll(h);
    assert(persist_barriers == barriers + 2 && p[GRKIT_PERSIST_READY / 4] == 2);
    assert(p[GRKIT_PERSIST_REVISION / 4] == 2 && persist_test_core(GRKIT_CORE_CROP) == 4);
    assert(p[GRKIT_PERSIST_EFFECTS / 4 + 4] == 18 && p[GRKIT_PERSIST_EFFECTS / 4 + 5] == 6);
    assert(persist_test_module(0) == 0); /* A zero value must still save. */
    persist_test_request(3);
    assert(p[GRKIT_PERSIST_REVISION / 4] == 2);
    /* A failed write may request the same content again without losing
       its pending revision. Positive revision and tickets may wrap. */
    p[GRKIT_PERSIST_REVISION / 4] = 0x7fffffffU;
    h[GRKIT_HOST_ADJ_OPEN / 4] = 1;
    persist_test_request(0x7fffffffU);
    assert(p[GRKIT_PERSIST_REVISION / 4] == 1);
    persist_test_request(1);
    assert(p[GRKIT_PERSIST_REVISION / 4] == 1);
}
static void persistence_ignores_unsaved_values_and_rejects_incomplete_views(void)
{
    volatile u32 *h = test_header, *p;
    u32 modules;
    dial_reset();
    p = persist_test_buffer();
    settings_memory[SETTINGS_ENTRY(2)] = 0;
    persist_baseline(h, p);
    settings_memory[SETTINGS_ENTRY(2) + 1] = 999;
    persist_test_request(1);
    assert(p[GRKIT_PERSIST_REVISION / 4] == 1 && persist_test_module(2) == 0);
    for (u32 i = 2 * GRKIT_PERSIST_EFFECT_WORDS; i < GRKIT_PERSIST_EFFECTS_WORDS; ++i)
        assert(p[GRKIT_PERSIST_EFFECTS / 4 + i] == 0);
    modules = settings_memory[0];
    for (u32 i = modules * GRKIT_PERSIST_MODULE_WORDS; i < GRKIT_PERSIST_MODULES_WORDS; ++i)
        assert(p[GRKIT_PERSIST_MODULES / 4 + i] == 0);
    p[GRKIT_PERSIST_RELEASE / 4] = 1;
    p[GRKIT_PERSIST_REQUEST / 4] = 2;
    h[GRKIT_HOST_COUNT / 4] = GRKIT_TEXT_RECORDS + 1;
    persist_poll(h);
    assert(p[GRKIT_PERSIST_READY / 4] == 1);
    h[GRKIT_HOST_COUNT / 4] = 2;
    settings_memory[0] = GRKIT_MODULE_SETTINGS_MAX + 1;
    persist_poll(h);
    assert(p[GRKIT_PERSIST_READY / 4] == 1);
    settings_memory[0] = modules;
    dial_snapshot(h);
    dial_word(h, DIAL_ACTIVE)[0] = 1;
    dial_word(h, DIAL_BASE_RECORDS)[0] = 1;
    persist_poll(h);
    assert(p[GRKIT_PERSIST_READY / 4] == 1);
    dial_word(h, DIAL_BASE_RECORDS)[0] = 2;
    dial_word(h, DIAL_BASE_COUNT)[0] = modules - 1;
    persist_poll(h);
    assert(p[GRKIT_PERSIST_READY / 4] == 1);
    dial_word(h, DIAL_BASE_COUNT)[0] = modules;
    persist_poll(h);
    assert(p[GRKIT_PERSIST_READY / 4] == 2 && p[GRKIT_PERSIST_REVISION / 4] == 1);
}
/* A new mailbox of the Wi-Fi service, with the service's first request
   (ATTACH) waiting. */
static volatile struct control_mailbox *test_service_request(volatile u32 *h)
{
    static const u32 epoch[4] = {0};
    static const u8 nonce[16] = {1};
    volatile struct control_mailbox *box =
        (volatile struct control_mailbox *)SERVICES_MAP(SERVICES_CONTROL_ADDRESS(TEST_SERVICES));
    control_init(box, epoch);
    h[GRKIT_HOST_CONTROL_WORD / 4] = 1;
    assert(control_submit(box, epoch, GRKIT_CONTROL_ATTACH, nonce, 16) == 1);
    return box;
}
static void persistence_timer_runs_in_menus_and_preserves_early_dirty_values(void)
{
    volatile u32 *h = test_header, *p;
    u32 timer;
    dial_reset();
    h[GRKIT_HOST_PERSIST_WORD / 4] = 1;
    p = persist_test_buffer();
    persist_baseline(h, p);
    h[GRKIT_HOST_CROP / 4] = 3; /* Before resident startup. */
    p[GRKIT_PERSIST_REQUEST / 4] = 1;
    test_service_request(h); /* Keeps the timer running. */
    menu_viewfinder(VIEWFINDER_READY);
    assert(p[GRKIT_PERSIST_REVISION / 4] == 2 && p[GRKIT_PERSIST_READY / 4] == 1);
    timer = services_word(h, SERVICES_PERSIST_TIMER)[0];
    assert(timer && persist_timer_ms == PERSIST_POLL_MS);
    menu_viewfinder(VIEWFINDER_READY);
    assert(services_word(h, SERVICES_PERSIST_TIMER)[0] == timer);
    services_word(h, SERVICES_MENU + MENU_ROWS_CURRENT)[0] = SETTINGS_SUBMENU;
    p[GRKIT_PERSIST_RELEASE / 4] = 1;
    p[GRKIT_PERSIST_REQUEST / 4] = 2;
    h[GRKIT_HOST_CROP / 4] = 4;
    ui_timer_fired(0, timer);
    assert(p[GRKIT_PERSIST_READY / 4] == 2 && p[GRKIT_PERSIST_REVISION / 4] == 3);
    assert(services_word(h, SERVICES_PERSIST_TIMER)[0] != timer);
    assert(dial_word(h, DIAL_TIMER)[0] == dial_timer_ids);
    services_word(h, SERVICES_PERSIST_TIMER)[0] = 0;
    services_word(h, SERVICES_PERSIST_ACTIVE)[0] = 0;
    h[GRKIT_HOST_CONTROL_WORD / 4] = 0;
}
/* The poll runs only while it has work, in every start: a timer dispatch of
   the App task serves a waiting request of the resident loader or of the
   Wi-Fi service. A request of the service keeps the timer for
   PERSIST_ACTIVE_POLLS polls, and a change made on the camera reaches the
   mailbox with no timer. The shooting screen does not start the timer on
   its own. */
static void the_poll_runs_only_while_it_has_work(void)
{
    volatile u32 *h = test_header, *p, *timer;
    volatile struct control_mailbox *box;
    static const u32 epoch[4] = {0};
    u32 id, starts;
    dial_reset();
    p = persist_test_buffer();
    persist_baseline(h, p);
    timer = services_word(h, SERVICES_PERSIST_TIMER);
    h[GRKIT_HOST_PERSIST_WORD / 4] = 1;
    starts = persist_timer_ids;
    menu_viewfinder(VIEWFINDER_READY);
    menu_timers_due();
    assert(!timer[0] && persist_timer_ids == starts);
    /* A request of the resident loader: the next dispatch answers it. */
    p[GRKIT_PERSIST_RELEASE / 4] = p[GRKIT_PERSIST_READY / 4];
    p[GRKIT_PERSIST_REQUEST / 4] = p[GRKIT_PERSIST_READY / 4] + 1;
    menu_timers_due();
    assert(p[GRKIT_PERSIST_READY / 4] == p[GRKIT_PERSIST_REQUEST / 4]);
    assert(!timer[0] && persist_timer_ids == starts);
    /* A request of the Wi-Fi service: the next dispatch answers it, and the
       poll stays fast for PERSIST_ACTIVE_POLLS polls, while the phone app
       usually sends more. */
    box = (volatile struct control_mailbox *)SERVICES_MAP(SERVICES_CONTROL_ADDRESS(TEST_SERVICES));
    control_init(box, epoch);
    h[GRKIT_HOST_CONTROL_WORD / 4] = 1;
    menu_timers_due();
    assert(!timer[0]);
    const u8 nonce[16] = {1};
    assert(control_submit(box, epoch, GRKIT_CONTROL_ATTACH, nonce, 16) == 1);
    assert(control_pending(h));
    menu_timers_due();
    assert(box->ready == 1 && !control_pending(h));
    assert(timer[0] && persist_timer_ms == PERSIST_POLL_MS);
    for(id = 1; timer[0]; ++id) ui_timer_fired(0, timer[0]);
    assert(id == PERSIST_ACTIVE_POLLS + 1 && persist_timer_ids == starts + PERSIST_ACTIVE_POLLS);
    /* Each dispatch copies whether the access point is on, for the resident
       loader. */
    wlan_on_value = 1;
    menu_timers_due();
    assert(h[GRKIT_HOST_WLAN / 4] == 1);
    wlan_on_value = 0;
    menu_timers_due();
    assert(h[GRKIT_HOST_WLAN / 4] == 0);
    /* A change made on the camera reaches the mailbox in the next dispatch,
       with no timer. */
    h[GRKIT_HOST_STATE_CHANGES / 4] = box->state_changes + 1;
    menu_timers_due();
    assert(box->state_changes == h[GRKIT_HOST_STATE_CHANGES / 4] && !timer[0]);
    h[GRKIT_HOST_SERVICES / 4] = 0;
    menu_timers_due();
    h[GRKIT_HOST_SERVICES / 4] = TEST_SERVICES;
    h[GRKIT_HOST_CONTROL_WORD / 4] = 0;
}
/* The resident loader exports after a count only. A page sets the module
   of the next ADJ session without a count, so the end of a session counts
   when its module differs from the module of the last export. */
static void the_end_of_a_session_counts_a_module_that_no_export_holds(void)
{
    volatile u32 *h = test_header, *p;
    u32 changes, root, first, second;
    dial_reset();
    h[GRKIT_HOST_MENU_CURSOR / 4] = 0;
    root = root_module(h, 0);
    first = root == 1 ? 3 : 1;
    second = root == 2 ? 4 : 2;
    h[GRKIT_HOST_PERSIST_WORD / 4] = 1;
    p = persist_test_buffer();
    h[GRKIT_HOST_MODULE / 4] = first;
    persist_baseline(h, p);
    assert(persist_test_core(GRKIT_CORE_ADJ_MODULE) == first);
    /* A page opened and the session ended there: nothing counted before. */
    h[GRKIT_HOST_MENU_LEVEL / 4] = MENU_MODULE;
    h[GRKIT_HOST_MODULE / 4] = second;
    changes = h[GRKIT_HOST_STATE_CHANGES / 4];
    leave_module(h);
    assert(h[GRKIT_HOST_STATE_CHANGES / 4] == changes + 1 && h[GRKIT_HOST_MODULE / 4] == second);
    persist_test_request(1);
    assert(persist_test_core(GRKIT_CORE_ADJ_MODULE) == second);
    /* A session that ends on the exported module counts nothing. */
    leave_module(h);
    assert(h[GRKIT_HOST_STATE_CHANGES / 4] == changes + 1);
    /* At the root the module is that of the highlighted row. A page left
       the module at this row without a count, and the export holds another. */
    h[GRKIT_HOST_MENU_LEVEL / 4] = MENU_ROOT;
    h[GRKIT_HOST_MODULE / 4] = root;
    leave_module(h);
    assert(h[GRKIT_HOST_STATE_CHANGES / 4] == changes + 2 && h[GRKIT_HOST_MODULE / 4] == root);
    /* Without an export, a change of the module at the root counts. */
    h[GRKIT_HOST_PERSIST_WORD / 4] = 0;
    h[GRKIT_HOST_MODULE / 4] = first;
    leave_module(h);
    assert(h[GRKIT_HOST_STATE_CHANGES / 4] == changes + 3 && h[GRKIT_HOST_MODULE / 4] == root);
    leave_module(h);
    assert(h[GRKIT_HOST_STATE_CHANGES / 4] == changes + 3);
    h[GRKIT_HOST_MENU_LEVEL / 4] = 0;
}

int main(void)
{
    crops_name_the_focal_lengths_of_the_lens();
    crop_waits_on_its_timer();
    fn_steps_the_setting_of_its_row();
    registered_icons_use_committed_values_and_restore_the_native_slot();
    the_root_reads_off_without_a_committed_effect();
    each_language_reads_its_own_texts_and_font();
    a_module_without_the_menu_language_shows_english();
    the_viewfinder_shows_the_committed_record();
    fn_applies_to_effect_rows_of_film_look();
    switch_presses_and_back_events_are_filtered();
    list_restoration_keeps_the_committed_effect();
    a_touch_on_a_grkit_row_keeps_the_native_slot_value();
    the_adj_update_shows_no_slot_type_on_a_grkit_page();
    the_event_ring_tells_menu_from_ok_and_adj();
    playback_matches_private_tags_only();
    icons_toolbar_and_edges_map_their_ids();
    adj_exits_return_once_for_the_parameter_page();
    a_half_press_on_the_native_slot_selects_its_type();
    a_half_press_keeps_the_parameter_session();
    fn_values_add_the_defaults_of_a_native_look();
    toning_moves_red_and_blue_from_green();
    develop_toning_follows_the_set();
    the_root_lists_the_official_modules();
    module_tiles_follow_the_effect_icons();
    the_framing_page_sets_the_ratios_of_the_target();
    framing_modes_publish_capture_geometry_before_the_next_frame();
    selected_framing_ratios_start_from_native_three_two();
    stopping_the_mode_provider_restores_legacy_capture_geometry();
    the_guides_page_commits_only_its_style();
    an_exit_from_a_page_commits_the_highlighted_row();
    the_date_imprint_page_lists_its_styles();
    the_grain_page_changes_only_the_grain_word();
    the_recipe_page_saves_applies_and_deletes();
    the_recipe_page_previews_the_highlighted_recipe();
    the_recipe_page_opens_on_save_without_a_match();
    an_exit_applies_the_previewed_recipe();
    the_root_row_names_a_hidden_recipe();
    the_root_row_marks_a_modified_recipe();
    recipe_type_writes_are_no_native_choice();
    the_keyboard_serves_the_grkit_text_only_while_borrowed();
    the_keyboard_keeps_an_unchanged_automatic_name();
    a_save_left_without_ok_keeps_no_recipe();
    the_recipe_page_lists_the_shown_recipes();
    the_recipe_page_marks_a_missing_effect();
    the_recipe_page_shows_recipe_tiles();
    invalid_cursors_form_no_effect_pointer();
    film_look_previews_and_commits_the_highlighted_effect();
    the_root_has_no_about_row();
    a_page_past_the_page_count_has_no_root_row();
    the_root_shows_only_visible_module_pages();
    adj_reopens_on_the_row_of_the_last_module();
    the_date_imprint_settings_page_reads_and_stores_values();
    a_native_value_page_measures_its_own_title();
    direct_settings_have_independent_rows();
    a_later_settings_row_lists_its_values_in_its_order();
    the_adj_order_page_moves_modules();
    the_adj_order_page_has_a_row_for_each_module();
    the_saved_places_keep_their_values();
    options_hide_values_that_are_off_in_adj();
    enable_applies_at_once();
    the_switch_stops_each_module_at_once();
    film_look_lists_the_installed_effects_that_are_on();
    movies_take_the_film_look();
    the_service_reads_and_sets_the_effect_choices();
    a_hidden_color_effect_shows_in_no_list();
    the_service_reads_and_changes_the_recipes();
    /* The MENU page blocks after the first continue the screen that the block
       before them leaves. */
    settings_entry_enable_preserves_each_value();
    a_toolbar_entry_shows_a_settings_page_as_a_child();
    a_settings_section_row_shows_its_first_value();
    group_icons_follow_child_values();
    page_order_lists_values_in_its_order();
    choice_off_row_shows_the_page_off_icon();
    group_ok_opens_each_child_and_returns_to_its_row();
    group_pages_open_children_and_return_without_committing();
    group_back_keeps_the_shared_native_parent_return_target();
    group_back_returns_to_the_menu_of_the_camera();
    the_framing_menu_page_lists_each_ratio_on_a_long_value_page();
    a_module_page_shows_nine_settings_rows();
    the_guides_menu_page_lists_enable_options_and_settings();
    the_options_page_toggles_its_values();
#if defined(FW_CHECK_ITEM) && defined(FW_MENU_TABS)
    the_options_page_shows_checkboxes();
    an_own_page_stops_when_the_camera_leaves_it();
#endif
    reused_row_views_show_the_page_that_reuses_them();
    the_film_look_menu_page_lists_film_stocks();
    follow_film_sets_the_grain_and_halation_of_the_film();
    the_order_page_orders_the_values_of_a_setting();
    the_recipes_menu_page_chooses_a_recipe_then_an_action();
    the_recipes_menu_page_tells_what_apply_left_out();
    a_section_row_shows_its_module_and_value();
    about_grkit_shows_the_version_and_address();
#ifdef FW_MENU_TABS
    the_tab_rows_follow_the_listed_modules();
    the_tab_of_grkit_shares_the_place_of_setup();
    a_color_only_module_gets_no_row();
    the_tab_starts_with_the_switch();
    battery_shows_in_the_simple_display();
    exposure_preview_is_a_row_of_shooting_settings();
    wireless_leads_to_the_devices();
    wireless_keeps_the_cursor();
    wireless_draws_its_menu_row();
#ifdef REMOTE_USB
    wireless_send_keeps_the_lan();
#endif
    wireless_shows_a_send();
    wireless_says_why_a_send_failed();
    wireless_turns_its_lan_off();
    wireless_sends_from_playback();
    wireless_refuses_bad_commands();
    utc_offset_is_a_row_of_shooting_settings();
    the_shutdown_screen_has_its_row();
    the_shutdown_screen_takes_a_usable_file();
    the_shutdown_screen_checks_its_file_at_the_start();
    the_shutdown_text_hides_its_views();
    the_playback_info_has_its_row();
    battery_percent_reads_the_power_report();
    playback_lists_the_grkit_settings_of_a_photo();
    snap_distances_show_in_feet();
    focus_distances_show_their_texts();
    af_to_snap_takes_the_last_lock();
#ifdef FW_SHOT_PROGRAM
    snap_dial_takes_its_keys_only();
    snap_dial_closes_for_the_iso_setting();
    snap_dial_uses_up_a_press();
    snap_dial_is_a_row_of_focus_settings();
    snap_dial_keeps_the_front_dial_icon();
    snap_dial_steps_through_its_distances();
    snap_dial_distance_lasts_for_its_setting();
    snap_dial_works_in_each_program();
    snap_dial_distance_waits_for_its_programs();
    snap_dial_texts_show_the_distance();
#endif
    a_unit_change_lays_out_the_distances_again();
#endif
    each_selection_change_counts_once();
    record_index_finds_each_record_start();
    a_value_page_draws_long_values_whole();
    the_mode_dial_page_sets_what_each_position_does();
    the_mode_dial_saves_the_current_settings_in_a_user_mode();
    a_snapshot_applies_on_its_user_mode_only();
    a_save_on_the_dial_position_applies_at_once();
    the_mode_dial_turns_grkit_off_without_the_switch();
    the_adj_enable_row_turns_grkit_on_until_the_dial_moves();
    the_switch_stops_the_dial_and_the_dial_keeps_the_switch();
    the_switch_saves_on_a_snapshot();
    the_mode_dial_lets_go_of_a_changed_slot();
    a_native_save_ends_the_snapshot_of_its_slot();
    the_mode_dial_acts_once_where_the_dial_stays();
    the_mode_dial_lands_at_a_start();
    undo_steps_stay_with_their_settings();
    an_older_dial_file_keeps_what_each_position_does();
    the_mode_dial_belongs_to_the_core();
    the_dial_values_survive_a_restore();
    persistence_exports_shared_values_while_a_snapshot_applies();
    persistence_exports_the_capacity_boundaries_in_user_modes();
    persistence_freezes_the_complete_file_until_release();
    persistence_ignores_unsaved_values_and_rejects_incomplete_views();
    persistence_timer_runs_in_menus_and_preserves_early_dirty_values();
    the_poll_runs_only_while_it_has_work();
    the_end_of_a_session_counts_a_module_that_no_export_holds();
    the_service_reads_and_sets_module_settings();
    the_service_places_the_modules();
    the_service_reads_and_sets_grkit_settings();
#ifdef DEVELOP_TOP_ROWS
    a_setting_without_its_module_has_no_icon();
    the_development_list_sets_each_setting_of_a_page();
    the_development_list_returns_to_the_child_of_a_group();
    the_development_list_shows_the_settings_that_it_copies();
    the_development_list_names_a_setting_in_full();
    the_development_list_applies_a_recipe();
    the_development_list_sets_a_film_look();
    the_development_list_shows_the_abbreviation_of_each_value();
    the_development_list_maps_rows_past_a_hidden_row();
    the_development_list_shows_a_settings_page_as_a_child();
    the_development_list_ignores_a_stopped_indicator();
    the_image_control_label_after_the_development_list_is_measured();
    the_development_list_stays_after_preview();
    the_development_parameter_page_forgets_its_title();
#endif
    return 0;
}
