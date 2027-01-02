#include <assert.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef unsigned char u8;
typedef unsigned short u16;
typedef unsigned int u32;
#include "abi.h"

/* Three effect records at a camera address, mapped to `records`; the
   native settings object and its record (GR III: the record is the word at
   NATIVE_RECORD of the object). */
#define TEST_RECORDS 0x59005000U
#define TEST_COUNT 3U
#define TEST_SETTINGS 0x5a000000U
#define TEST_NATIVE 0x5a100000U
static u8 records[TEST_COUNT * GRKIT_RECORD_SIZE];
static u32 settings_object[2];
static u8 native_record_bytes[4096];
/* The services block of the core (runtime/services.h), where the ADJ
   preview of a recipe keeps its copy of the settings record. */
#define TEST_SERVICES 0x5c000000U
static u32 services_memory[0x4000];
static volatile u32 *mapped_services(u32 address)
{
    assert(address >= TEST_SERVICES && address < TEST_SERVICES + sizeof(services_memory) && !(address & 3));
    return &services_memory[(address - TEST_SERVICES) / 4];
}
#define SERVICES_MAP(address) mapped_services(address)
static u8 *mapped(u32 address)
{
    if (address >= TEST_SETTINGS && address < TEST_SETTINGS + sizeof(settings_object))
        return (u8 *)settings_object + (address - TEST_SETTINGS);
    if (address >= TEST_NATIVE && address < TEST_NATIVE + sizeof(native_record_bytes))
        return native_record_bytes + (address - TEST_NATIVE);
    if (address >= TEST_SERVICES && address < TEST_SERVICES + sizeof(services_memory))
        return (u8 *)services_memory + (address - TEST_SERVICES);
    assert(address >= TEST_RECORDS && address < TEST_RECORDS + sizeof(records));
    return records + (address - TEST_RECORDS);
}
#define WORD(a,o) (*(volatile u32 *)mapped((a)+(o)))
#define HALF(a,o) (*(volatile u16 *)mapped((a)+(o)))
#define BYTE(a,o) (*(volatile u8 *)mapped((a)+(o)))
/* The build header of the target gives the native tables. Each UserData
   Set is kept as "name=label". */
#include "firmware.h"
static u32 settings_present;
static char native_calls[128][96];
static u32 native_call_count;
/* With `dispatch_live`, each UserData Set also stores its value in the
   settings record, as the dispatcher of the camera does (native_dispatch,
   after the native tables). */
static u32 dispatch_live;
static void native_dispatch(const char *name, const char *label);
static void native_record_call(const char *const *argv)
{
    assert(native_call_count < 128);
    assert(!strcmp(argv[0], "UserData") && !strcmp(argv[1], "Set"));
    /* The exposure compensation goes to the setter of the EV buttons, which
       keeps it within the limits of the camera (NATIVE_SET_EV). */
    assert(strcmp(argv[2], "CommonXv"));
    snprintf(native_calls[native_call_count++], 96, "%s=%s", argv[2], argv[3]);
    if (dispatch_live) native_dispatch(argv[2], argv[3]);
}
#ifdef NATIVE_RECORD
#define NATIVE_SETTINGS() (settings_present ? TEST_SETTINGS : 0U)
#else
#define NATIVE_SETTINGS() (settings_present ? TEST_NATIVE : 0U)
#endif
#define NATIVE_SET(argv) native_record_call(argv)
/* The camera is GR IV Monochrome; the type setter is kept as "TYPE=code". */
static u32 camera_monochrome;
static void native_record_type(u32 code)
{
    assert(native_call_count < 128);
    snprintf(native_calls[native_call_count++], 96, "TYPE=%u", code);
    if (dispatch_live) native_record_bytes[NATIVE_TYPE_FIELD] = (u8)code;
}
#define NATIVE_MONOCHROME() (camera_monochrome)
#define NATIVE_SET_TYPE(code) native_record_type(code)
/* The setter of the EV buttons (FW_EXPOSURE_SET), kept as "CommonXv=text":
   the text of sixths of a stop for the float nearest to them, else the
   float with 9 digits. With `dispatch_live`, it stores the float within the
   limits of the camera, ev_min to ev_max sixths. */
static int ev_min = -30, ev_max = 30;
static void native_decimal(char *to, int n, u32 q);
static void native_record_ev(u32 bits)
{
    float f, nearest;
    u32 nearest_bits;
    char text[80];
    memcpy(&f, &bits, 4);
    int n = (int)lroundf(f * 6.0f);
    nearest = (float)n / 6.0f;
    memcpy(&nearest_bits, &nearest, 4);
    if (nearest_bits == bits) native_decimal(text, n, 6);
    else snprintf(text, sizeof text, "%.9g", f);
    assert(native_call_count < 128);
    snprintf(native_calls[native_call_count++], 96, "CommonXv=%s", text);
    if (!dispatch_live) return;
    if (f < (float)ev_min / 6.0f) f = (float)ev_min / 6.0f;
    if (f > (float)ev_max / 6.0f) f = (float)ev_max / 6.0f;
    memcpy(native_record_bytes + NATIVE_EXPOSURE_FIELD, &f, 4);
}
static void native_record_sixths(int n)
{
    float f = (float)n / 6.0f;
    u32 bits;
    memcpy(&bits, &f, 4);
    native_record_ev(bits);
}
#define NATIVE_SET_EV(n) native_record_sixths(n)
#define NATIVE_SET_EV_BITS(b) native_record_ev(b)

static volatile u32 header[GRKIT_HOST_HEADER_SIZE / 4];
#include "tone.h"

/* The module settings table (runtime/setting_table.h): another module's
   setting, then Glow's Bloom, Halation, and Halation color, as INSTALL
   writes them when the Glow module loads. They are the first settings of
   GRKIT_RECIPE_SETTINGS. */
#include "setting_table.h"
static const u32 module_ids[] = {GRKIT_RECIPE_SETTING_IDS};
#define TEST_SETTINGS_COUNT 6U
static u32 module_table[SETTINGS_ENTRY(TEST_SETTINGS_COUNT)];
static u32 glow_loaded;
static volatile u32 *settings_table(volatile u32 *h)
{
    (void)h;
    return glow_loaded ? module_table : 0;
}
static u32 setting_limit(volatile u32 *h, u32 handle)
{
    volatile u32 *t = settings_table(h);
    assert(t && handle < t[0]);
    return t[SETTINGS_ENTRY(handle) + 2];
}
/* Load Glow, with or without its color setting. */
static void load_glow(u32 with_color)
{
    glow_loaded = 1;
    memset(module_table, 0, sizeof module_table);
    module_table[0] = with_color ? 4U : 3U;
    /* An unrelated setting with more values comes first. */
    module_table[SETTINGS_ENTRY(0)] = 12345U;
    module_table[SETTINGS_ENTRY(0) + 2] = 9U;
    /* Bloom and Halation have 4 values, the color 5 (Scarlet last). */
    for (u32 i = 0; i + 1U < module_table[0]; ++i) {
        module_table[SETTINGS_ENTRY(i + 1U)] = module_ids[i];
        module_table[SETTINGS_ENTRY(i + 1U) + 2] = i == 2U ? 5U : 4U;
    }
}
/* Add the style of Grain after Glow: 0 System, 1 Print, 2 Slide. */
static u32 grain_style_handle;
static void load_grain_style(void)
{
    grain_style_handle = module_table[0]++;
    module_table[SETTINGS_ENTRY(grain_style_handle)] = module_ids[5];
    module_table[SETTINGS_ENTRY(grain_style_handle) + 2] = 3U;
}
/* Add the size of Halation after Glow: 0 Small, 1 Medium, 2 Large. */
static u32 halation_size_handle;
static void load_halation_size(void)
{
    halation_size_handle = module_table[0]++;
    module_table[SETTINGS_ENTRY(halation_size_handle)] = module_ids[10];
    module_table[SETTINGS_ENTRY(halation_size_handle) + 2] = 3U;
}
#define HALATION_SIZE_VALUE module_table[SETTINGS_ENTRY(halation_size_handle) + 1]
/* Add Dust & Scratches after the settings before: 0 Off to 3 Heavy. */
static u32 dust_handle;
static void load_dust(void)
{
    dust_handle = module_table[0]++;
    module_table[SETTINGS_ENTRY(dust_handle)] = module_ids[11];
    module_table[SETTINGS_ENTRY(dust_handle) + 2] = 4U;
}
#define DUST_VALUE module_table[SETTINGS_ENTRY(dust_handle) + 1]
/* Add the softness of Glow after the settings before: 0 Off to 3 Strong. */
static u32 softness_handle;
static void load_softness(void)
{
    softness_handle = module_table[0]++;
    module_table[SETTINGS_ENTRY(softness_handle)] = module_ids[12];
    module_table[SETTINGS_ENTRY(softness_handle) + 2] = 4U;
}
#define SOFTNESS_VALUE module_table[SETTINGS_ENTRY(softness_handle) + 1]
#define GRAIN_STYLE_VALUE module_table[SETTINGS_ENTRY(grain_style_handle) + 1]
/* Glow's setting i (0 Bloom, 1 Halation, 2 color). */
static u32 glow_value(u32 i) { return module_table[SETTINGS_ENTRY(i + 1U) + 1]; }
static void set_glow(u32 bloom, u32 halation, u32 color)
{
    module_table[SETTINGS_ENTRY(1) + 1] = bloom;
    module_table[SETTINGS_ENTRY(2) + 1] = halation;
    module_table[SETTINGS_ENTRY(3) + 1] = color;
}

/* The capabilities as the menu sets them (runtime/setting_store.h): the
   effect is the active record, Grain and its size are header words, and a
   module setting is its table entry. */
static u32 stores;
static u32 setting_value(volatile u32 *h, u32 handle)
{
    if (handle == GRKIT_CORE_TONE) return tone_value(h);
    if (handle == GRKIT_CORE_GRAIN) return h[GRKIT_HOST_GRAIN / 4];
    if (handle == GRKIT_CORE_GRAIN_SIZE) return h[GRKIT_HOST_GRAIN_SIZE / 4];
    if (handle == GRKIT_CORE_BORDER) return h[GRKIT_HOST_BORDER / 4];
    if (handle == GRKIT_CORE_BORDER_COLOR) return h[GRKIT_HOST_BORDER_COLOR / 4];
    assert(settings_table(h) && handle < module_table[0]);
    return module_table[SETTINGS_ENTRY(handle) + 1];
}
static void setting_store(volatile u32 *h, u32 handle, u32 value)
{
    ++stores;
    if (handle == GRKIT_CORE_TONE) h[GRKIT_HOST_ACTIVE / 4] = tone_record(h, value);
    else if (handle == GRKIT_CORE_GRAIN) h[GRKIT_HOST_GRAIN / 4] = value;
    else if (handle == GRKIT_CORE_GRAIN_SIZE) h[GRKIT_HOST_GRAIN_SIZE / 4] = value;
    else if (handle == GRKIT_CORE_BORDER) { assert(value < GRKIT_CORE_BORDER_VALUES); h[GRKIT_HOST_BORDER / 4] = value; }
    else if (handle == GRKIT_CORE_BORDER_COLOR) {
        assert(value < GRKIT_CORE_BORDER_COLOR_VALUES);
        h[GRKIT_HOST_BORDER_COLOR / 4] = value;
    }
    else {
        assert(settings_table(h) && handle < module_table[0] && value < module_table[SETTINGS_ENTRY(handle) + 2]);
        module_table[SETTINGS_ENTRY(handle) + 1] = value;
    }
}
/* The value behind generated recipe IDs (runtime/recipe_id.h), which a test
   sets so that it knows each candidate. */
static u32 test_id_source;
#define RECIPE_ID_SOURCE(high) (*(high) = 0U, test_id_source)
#define KEEP_HALF(address) HALF(address, 0)
#define KEEP_BYTE(address) BYTE(address, 0)
#define KEEP_WORD(address) WORD(address, 0)
#include "native_look.h"
#include "recipes.h"
/* The look matrix of Partial Color Base, in the last words of the mapped
   services memory. The test leaves the hue sectors off. */
#define TEST_KEEP_LOOK (TEST_SERVICES + sizeof(services_memory) - 32U)
static void keep_color_set(volatile u32 *h, u32 record, u32 stored)
{
    (void)h;
    keep_color_apply(record, stored, TEST_KEEP_LOOK, 0, 0);
}
#include "services.h"
#include "recipe_preview.h"
#include "recipe_undo.h"
#include "recipe_details.h"
#include "recipe_abbreviation.h"

#define RUNNING (GRKIT_CORE_TONE_BIT | GRKIT_CORE_GRAIN_BIT | GRKIT_CORE_GRAIN_SIZE_BIT | GRKIT_CORE_RECIPE_BIT)
/* The capabilities of the Border module. */
#define BORDER_BITS (GRKIT_CORE_BORDER_BIT | GRKIT_CORE_BORDER_COLOR_BIT | GRKIT_CORE_BORDER_FIT_BIT)
/* The settings of GRKIT_RECIPE_SETTINGS. */
#define BLOOM 0U
#define HALATION 1U
#define HALATION_COLOR 2U
#define BORDER 3U
#define BORDER_COLOR 4U
#define GRAIN_STYLE 5U
#define BLOOM_MORE 6U
#define HALATION_MORE 7U
#define GRAIN_TONE 8U
#define HALATION_COLOR_MORE 9U
#define HALATION_SIZE 10U
#define GRAIN_DUST 11U
#define SOFTNESS 12U
/* Whether recipe `slot` holds setting i of GRKIT_RECIPE_SETTINGS, and its
   value. */
static u32 slot_words[GRKIT_RECIPE_WORDS];
static const u32 *words_of(u32 slot)
{
    for (u32 k = 0; k < GRKIT_RECIPE_WORDS; ++k) slot_words[k] = recipe_at(header, slot)[k];
    return slot_words;
}
#define HELD(slot, i) recipe_setting_held(words_of(slot), i)
#define VALUE(slot, i) recipe_setting_value(words_of(slot), i)
static void set_border(u32 style, u32 color)
{
    header[GRKIT_HOST_BORDER / 4] = style;
    header[GRKIT_HOST_BORDER_COLOR / 4] = color;
}

static u32 record_at(u32 i) { return TEST_RECORDS + i * GRKIT_RECORD_SIZE; }
/* Portable indexes of runtime/native.h. */
#define TYPE_STANDARD 0U
#define TYPE_MONOTONE 2U
#define TYPE_POSITIVE 7U
#define MODE_DAYLIGHT 4U
#define MODE_TEMPERATURE 14U
/* A type and a mode that the family does not have: Cinema (Yellow) and
   AWB Warm on GR III, a type after the table and Multi-pattern Auto on
   GR IV. */
#ifdef NATIVE_FAMILY_GR3
#define TYPE_MISSING 12U
#define MODE_MISSING 2U
#else
#define TYPE_MISSING NATIVE_TYPES
#define MODE_MISSING 1U
#endif
/* The ID of record i, and the code of its effect in a recipe. */
static void set_id(u32 i, const char *id)
{
    u32 n = 0;
    for (; id[n]; ++n) BYTE(TEST_RECORDS + i * GRKIT_RECORD_SIZE, GRKIT_RECORD_ID + n) = (u8)id[n];
    BYTE(TEST_RECORDS + i * GRKIT_RECORD_SIZE, GRKIT_RECORD_ID + n) = 0;
}
static u32 code_of(u32 i) { return recipe_effect_code(TEST_RECORDS + i * GRKIT_RECORD_SIZE); }
static void reset(void)
{
    memset((void *)header, 0, sizeof header);
    memset(records, 0, sizeof records);
    memset(native_record_bytes, 0, sizeof native_record_bytes);
    memset(services_memory, 0, sizeof services_memory);
    dispatch_live = 0;
    native_call_count = 0;
    settings_present = 0;
    camera_monochrome = 0;
    glow_loaded = 0;
    settings_object[1] = TEST_NATIVE;
    header[GRKIT_HOST_COUNT / 4] = TEST_COUNT;
    header[GRKIT_HOST_RECORDS / 4] = TEST_RECORDS;
    header[GRKIT_HOST_CAPABILITIES / 4] = RUNNING;
    /* Effect IDs, and ImageTone codes that INSTALL moved: a recipe finds its
       effect by the hash of the ID, not by the code. */
    for (u32 i = 0; i < TEST_COUNT; ++i) {
        set_id(i, i == 0 ? "effect-0" : i == 1 ? "effect-1" : "effect-2");
        HALF(record_at(i), GRKIT_RECORD_CODE) = (u16)(0x8000U | (0x100U + i));
    }
    stores = 0;
}
static void select_effect(u32 i) { header[GRKIT_HOST_ACTIVE / 4] = i < TEST_COUNT ? record_at(i) : 0; }
static void set_fn(u32 i, u32 index, u8 stored) { BYTE(record_at(i), GRKIT_RECORD_PARAMETERS + index) = stored; }
static u8 fn_of(u32 i, u32 index) { return BYTE(record_at(i), GRKIT_RECORD_PARAMETERS + index); }
static void set_grain(u32 level, u32 size)
{
    header[GRKIT_HOST_GRAIN / 4] = level;
    header[GRKIT_HOST_GRAIN_SIZE / 4] = size;
}
/* The changes that the loader saves: those of the state file and of the
   recipe file. */
static u32 changes(void) { return header[GRKIT_HOST_STATE_CHANGES / 4] + header[GRKIT_HOST_RECIPE_CHANGES / 4]; }

/* A save holds the effect, its Fn adjustments, and the grain. The second
   recipe of an effect gets number 2, the next 3; another look starts again. */
static void save_numbers_each_look(void)
{
    reset();
    select_effect(1); set_fn(1, 0, 3); set_fn(1, 8, 7); set_grain(2, 3);
    u32 before = changes();
    assert(recipe_save(header) == 0);
    /* The count moves when the caller keeps the recipe (recipe_kept). */
    assert(changes() == before);
    u32 w = recipe_at(header, 0)[0];
    assert(RECIPE_LOOK(w) == RECIPE_LOOK_EFFECT && RECIPE_CODE(w) == code_of(1));
    /* The hash of "effect-1" (grkit_core::recipes::effect_code). */
    assert(code_of(1) == 0x637eU);
    assert((w & RECIPE_GRAIN) && RECIPE_GRAIN_LEVEL(w) == 2 && RECIPE_GRAIN_SIZE(w) == 3);
    assert(RECIPE_NUMBER(w) == 0);
    /* Base-9 digits, the first adjustment lowest: 3 + 7 * 9^8. */
    assert(recipe_at(header, 0)[RECIPE_FN_WORD] == 3U + 7U * 43046721U);
    assert(recipe_save(header) == 1 && RECIPE_NUMBER(recipe_at(header, 1)[0]) == 2);
    assert(recipe_save(header) == 2 && RECIPE_NUMBER(recipe_at(header, 2)[0]) == 3);
    select_effect(TEST_COUNT);
    assert(recipe_save(header) == 3);
    w = recipe_at(header, 3)[0];
    assert(RECIPE_LOOK(w) == RECIPE_LOOK_OFF && RECIPE_NUMBER(w) == 0);
    /* Each word stays below 2^29, so the state file keeps it. */
    for (u32 i = 0; i < RECIPE_ALL * GRKIT_RECIPE_WORDS; ++i) assert(header[GRKIT_HOST_RECIPES / 4 + i] < 1U << 29);
    assert(recipe_count(header) == 4);
}

/* A capability that does not run is not held, and its setting stays. */
static void save_holds_only_running_capabilities(void)
{
    reset();
    header[GRKIT_HOST_CAPABILITIES / 4] = GRKIT_CORE_RECIPE_BIT | GRKIT_CORE_GRAIN_BIT;
    select_effect(0); set_grain(4, 2);
    assert(recipe_save(header) == 0);
    u32 w = recipe_at(header, 0)[0];
    assert(RECIPE_LOOK(w) == RECIPE_LOOK_KEPT);
    assert((w & RECIPE_GRAIN) && RECIPE_GRAIN_LEVEL(w) == 4 && RECIPE_GRAIN_SIZE(w) == 0);
    /* Apply keeps the effect: Film Look does not run. */
    select_effect(2); set_grain(0, 0);
    assert(recipe_apply(header, 0) == RECIPE_READY);
    assert(header[GRKIT_HOST_ACTIVE / 4] == record_at(2));
    assert(header[GRKIT_HOST_GRAIN / 4] == 4);
    /* The size does not run, so it stays. */
    assert(header[GRKIT_HOST_GRAIN_SIZE / 4] == 0);
}

/* The camera holds GRKIT_RECIPE_ON_MAX recipes that are on. */
static void save_stops_when_full(void)
{
    reset();
    select_effect(0);
    for (u32 i = 0; i < GRKIT_RECIPE_ON_MAX; ++i) assert(recipe_save(header) == i);
    u32 before = changes();
    assert(recipe_save(header) == RECIPE_FULL);
    assert(changes() == before && recipe_count(header) == GRKIT_RECIPE_ON_MAX);
    assert(recipe_entries(header) == GRKIT_RECIPE_ON_MAX);
    /* The numbers stop at the largest one. */
    assert(RECIPE_NUMBER(recipe_at(header, GRKIT_RECIPE_ON_MAX - 1)[0]) == RECIPE_NUMBER_MAX);
}

/* The recipes that are off follow those that are on, and the camera does not
   list them. A save goes before them, and they move down with their names;
   with all slots taken, Save is full. Delete takes only a recipe that is on. */
static void recipes_that_are_off_stay_for_the_site(void)
{
    reset();
    select_effect(0);
    assert(recipe_save(header) == 0);
    recipe_name_set(header, 0, (const u8 *)"On");
    for (u32 slot = 1; slot < 4; ++slot) {
        recipe_at(header, slot)[0] = RECIPE_USED | RECIPE_LOOK_OFF;
        recipe_at(header, slot)[RECIPE_MODULE_WORD] = RECIPE_OFF;
    }
    recipe_name_set(header, 1, (const u8 *)"Off");
    assert(recipe_count(header) == 4 && recipe_entries(header) == 1);
    assert(recipe_shown_count(header) == 1 && recipe_shown_at(header, 1) == RECIPE_NONE);
    /* A save goes after the recipe that is on. */
    select_effect(1);
    assert(recipe_save(header) == 1);
    assert(recipe_count(header) == 5 && recipe_entries(header) == 2);
    assert(recipe_on(header, 1) && !recipe_on(header, 2) && recipe_name_length(header, 2) == 3);
    assert(recipe_name_char(header, 2, 0) == 'O' && recipe_name_char(header, 2, 1) == 'f');
    assert(!recipe_name_length(header, 1));
    /* Delete and Show in ADJ take only an entry. */
    recipe_delete(header, 2);
    assert(recipe_count(header) == 5);
    recipe_show_in_adj(header, 2, 0);
    assert(!(recipe_at(header, 2)[0] & RECIPE_HIDDEN));
    /* All slots taken: Save is full, also with fewer than GRKIT_RECIPE_ON_MAX on. */
    while (recipe_count(header) < GRKIT_RECIPE_SLOTS) {
        u32 n = recipe_count(header);
        recipe_at(header, n)[0] = RECIPE_USED | RECIPE_LOOK_OFF;
        recipe_at(header, n)[RECIPE_MODULE_WORD] = RECIPE_OFF;
    }
    assert(recipe_save(header) == RECIPE_FULL && recipe_entries(header) == 2);
}

/* Each recipe keeps its ID and its name when Save and Delete move the
   recipes. A new recipe takes the first generated candidate that no recipe
   has. */
static void each_recipe_keeps_its_id(void)
{
    reset();
    test_id_source = 0x1234U;
    const u32 c0 = recipe_id_candidate(0), c1 = recipe_id_candidate(1);
    assert(c0 && c1 && c0 != c1 && c0 <= GRKIT_RECIPE_ID_MAX && c1 <= GRKIT_RECIPE_ID_MAX);
    select_effect(0);
    assert(recipe_save(header) == 0 && *recipe_id_at(header, 0) == c0);
    /* Two recipes that are off, from the site, with IDs 40 and 41. */
    for (u32 slot = 1; slot < 3; ++slot) {
        recipe_at(header, slot)[0] = RECIPE_USED | RECIPE_LOOK_OFF;
        recipe_at(header, slot)[RECIPE_MODULE_WORD] = RECIPE_OFF;
        *recipe_id_at(header, slot) = 39 + slot;
    }
    recipe_name_set(header, 2, (const u8 *)"B");
    /* The same source: recipe 0 has the first candidate, so the save takes
       the second. It goes after the recipe that is on, and the others move
       down with their IDs and names. */
    select_effect(1);
    assert(recipe_save(header) == 1 && *recipe_id_at(header, 1) == c1);
    assert(*recipe_id_at(header, 2) == 40 && *recipe_id_at(header, 3) == 41 && recipe_name_char(header, 3, 0) == 'B');
    /* Delete moves them up again and clears the last slot. */
    recipe_delete(header, 0);
    assert(*recipe_id_at(header, 0) == c1 && *recipe_id_at(header, 1) == 40 && *recipe_id_at(header, 2) == 41);
    assert(recipe_name_char(header, 2, 0) == 'B' && !*recipe_id_at(header, 3) && !recipe_name_length(header, 3));
    /* The ID of the deleted recipe is free again. */
    assert(recipe_save(header) == 1 && *recipe_id_at(header, 1) == c0);
}

/* A move takes an entry to another entry with its ID and its name, and the
   recipes between them move by one entry. The recipes that are off keep
   their slots. */
static void a_move_orders_the_entries(void)
{
    reset();
    for (u32 slot = 0; slot < 4; ++slot) {
        static const char *const names[] = {"A", "B", "C", "Off"};
        recipe_at(header, slot)[0] = RECIPE_USED | RECIPE_LOOK_OFF;
        recipe_at(header, slot)[RECIPE_MODULE_WORD] = slot == 3 ? RECIPE_OFF : 0;
        *recipe_id_at(header, slot) = 10 + slot;
        recipe_name_set(header, slot, (const u8 *)names[slot]);
    }
    recipe_show_in_adj(header, 0, 0);
    assert(recipe_entries(header) == 3);
    /* A goes to the last entry: B, C, A. It stays hidden in ADJ. */
    recipe_move(header, 0, 2);
    assert(*recipe_id_at(header, 0) == 11 && *recipe_id_at(header, 1) == 12 && *recipe_id_at(header, 2) == 10);
    assert(recipe_name_char(header, 0, 0) == 'B' && recipe_name_char(header, 2, 0) == 'A');
    assert(recipe_shown(header, 0) && recipe_shown(header, 1) && !recipe_shown(header, 2));
    /* A goes back to the first entry: A, B, C. */
    recipe_move(header, 2, 0);
    assert(*recipe_id_at(header, 0) == 10 && *recipe_id_at(header, 1) == 11 && *recipe_id_at(header, 2) == 12);
    assert(recipe_name_char(header, 1, 0) == 'B' && !recipe_shown(header, 0));
    /* A move takes only entries, so the recipe that is off stays. */
    recipe_move(header, 0, 3);
    recipe_move(header, 3, 0);
    recipe_move(header, 1, 1);
    assert(*recipe_id_at(header, 0) == 10 && *recipe_id_at(header, 3) == 13 && recipe_name_char(header, 3, 0) == 'O');
    assert(recipe_count(header) == 4 && recipe_entries(header) == 3);
}

/* Apply writes the Fn adjustments before it selects the effect, counts the
   change for the live view, and stores the settings before it as an undo
   step. */
static void apply_sets_the_look_and_stores_an_undo_step(void)
{
    reset();
    select_effect(1); set_fn(1, 2, 5); set_grain(3, 1);
    assert(recipe_save(header) == 0);
    select_effect(0); set_fn(1, 2, 0); set_grain(1, 2);
    u32 parameters = header[GRKIT_HOST_PARAMETER_CHANGES / 4];
    assert(!recipe_matches(header, 0) && recipe_current(header) == RECIPE_NONE);
    assert(recipe_apply(header, 0) == RECIPE_READY);
    assert(header[GRKIT_HOST_ACTIVE / 4] == record_at(1));
    assert(fn_of(1, 2) == 5);
    assert(header[GRKIT_HOST_PARAMETER_CHANGES / 4] == parameters + 1);
    assert(header[GRKIT_HOST_GRAIN / 4] == 3 && header[GRKIT_HOST_GRAIN_SIZE / 4] == 1);
    assert(recipe_matches(header, 0) && recipe_current(header) == 0);
    assert(recipe_undo_count(header) == 1);
    u32 step = recipe_at(header, GRKIT_RECIPE_SLOTS)[0];
    assert(RECIPE_LOOK(step) == RECIPE_LOOK_EFFECT && RECIPE_CODE(step) == code_of(0));
    assert(RECIPE_GRAIN_LEVEL(step) == 1 && RECIPE_GRAIN_SIZE(step) == 2);
    /* An apply that changes nothing takes no step, and equal Fn adjustments
       count no change. */
    assert(recipe_apply(header, 0) == RECIPE_READY && recipe_undo_count(header) == 1);
    set_grain(2, 1);
    assert(recipe_apply(header, 0) == RECIPE_READY && recipe_undo_count(header) == 2);
    assert(header[GRKIT_HOST_PARAMETER_CHANGES / 4] == parameters + 1);
    /* Undo goes back one apply at a time. */
    recipe_undo(header);
    assert(recipe_undo_count(header) == 1 && header[GRKIT_HOST_ACTIVE / 4] == record_at(1));
    recipe_undo(header);
    assert(recipe_undo_count(header) == 0);
    assert(header[GRKIT_HOST_ACTIVE / 4] == record_at(0));
    assert(header[GRKIT_HOST_GRAIN / 4] == 1 && header[GRKIT_HOST_GRAIN_SIZE / 4] == 2);
    /* Undo without a step does nothing. */
    u32 before = changes();
    recipe_undo(header);
    assert(changes() == before);
}

/* The undo steps keep the newest GRKIT_RECIPE_UNDO applies. */
static void undo_keeps_the_newest_steps(void)
{
    reset();
    for (u32 level = 0; level < 2; ++level) { set_grain(level, 0); recipe_save(header); }
    /* Grain levels before each apply: 0, 1, 0, 1, ... */
    for (u32 i = 0; i < GRKIT_RECIPE_UNDO + 2; ++i) {
        set_grain(i & 1U ? 1 : 0, 0);
        assert(recipe_apply(header, i & 1U ? 0 : 1) == RECIPE_READY);
    }
    assert(recipe_undo_count(header) == GRKIT_RECIPE_UNDO);
    /* The oldest steps went; the newest holds the level before the last
       apply. */
    for (u32 i = GRKIT_RECIPE_UNDO + 2; i-- > 2;) {
        recipe_undo(header);
        assert(header[GRKIT_HOST_GRAIN / 4] == (i & 1U ? 1U : 0U));
    }
    assert(recipe_undo_count(header) == 0);
}

/* A recipe of an effect that is not installed, or without Film Look,
   changes nothing. */
static void missing_effect_changes_nothing(void)
{
    reset();
    select_effect(2); set_grain(2, 0);
    recipe_save(header);
    set_id(2, "gone");
    select_effect(0); set_grain(0, 0);
    u32 before = changes();
    assert(recipe_apply(header, 0) == RECIPE_MISSING);
    assert(header[GRKIT_HOST_ACTIVE / 4] == record_at(0) && header[GRKIT_HOST_GRAIN / 4] == 0);
    assert(changes() == before && recipe_undo_count(header) == 0 && !stores);
    set_id(2, "effect-2");
    header[GRKIT_HOST_CAPABILITIES / 4] &= ~(u32)GRKIT_CORE_TONE_BIT;
    assert(recipe_apply(header, 0) == RECIPE_MISSING);
    /* A slot past the recipes. */
    assert(recipe_apply(header, 1) == RECIPE_MISSING);
}

/* An undo step whose effect went restores the rest. */
static void undo_skips_a_missing_effect(void)
{
    reset();
    select_effect(0); set_grain(0, 0);
    recipe_save(header);
    select_effect(2); set_grain(3, 0);
    assert(recipe_apply(header, 0) == RECIPE_READY);
    set_id(2, "gone");
    recipe_undo(header);
    assert(header[GRKIT_HOST_ACTIVE / 4] == record_at(0));
    assert(header[GRKIT_HOST_GRAIN / 4] == 3);
}

/* Delete moves the later recipes up. A word that is not a recipe ends the
   list, as after a damaged state file. */
static void delete_and_damaged_words(void)
{
    reset();
    for (u32 level = 0; level < 3; ++level) { set_grain(level, 0); recipe_save(header); }
    recipe_delete(header, 0);
    assert(recipe_count(header) == 2);
    assert(RECIPE_GRAIN_LEVEL(recipe_at(header, 0)[0]) == 1 && RECIPE_GRAIN_LEVEL(recipe_at(header, 1)[0]) == 2);
    assert(!recipe_at(header, 2)[0]);
    recipe_delete(header, 5);
    assert(recipe_count(header) == 2);
    recipe_at(header, 1)[0] = RECIPE_USED | 7U << RECIPE_GRAIN_LEVEL_SHIFT;
    assert(recipe_count(header) == 1);
    /* The hidden bit is the highest bit of a recipe word. */
    recipe_at(header, 1)[0] = 0x20000000U | RECIPE_USED;
    assert(recipe_count(header) == 1);
    recipe_at(header, 1)[0] = RECIPE_USED | 3U;
    assert(recipe_count(header) == 1);
}

/* A recipe that holds nothing that runs matches nothing. */
static void empty_recipe_matches_nothing(void)
{
    reset();
    header[GRKIT_HOST_CAPABILITIES / 4] = GRKIT_CORE_RECIPE_BIT;
    /* A settings record with a type and a mode that the camera does not
       have: nothing native is held. */
    settings_present = 1;
    native_record_bytes[NATIVE_TYPE_FIELD] = 0xee;
    native_record_bytes[NATIVE_MODE_FIELD] = 0xee;
    for (u32 c = 0; c < NATIVE_CORRECTIONS; ++c) native_record_bytes[native_correction_fields[c]] = 0xee;
    /* Exposure settings out of range: 2^30 stops, and unknown labels. */
    *(u32 *)(native_record_bytes + NATIVE_EXPOSURE_FIELD) = 0x4e800000U;
    *(u32 *)(native_record_bytes + NATIVE_ISO_UPPER_FIELD) = 0x4e800000U;
    native_record_bytes[NATIVE_METERING_FIELD] = 0xee;
    native_record_bytes[NATIVE_ND_FIELD] = 0xee;
    recipe_save(header);
    assert(!recipe_matches(header, 0));
    assert(recipe_apply(header, 0) == RECIPE_READY && !stores);
}

/* The settings record of a native look: Positive Film with saturation P2
   and contrast M1, Daylight with A3 and M2, and 5500 K. */
static void set_native_look(void)
{
    settings_present = 1;
    native_record_bytes[NATIVE_TYPE_FIELD] = native_type_codes[TYPE_POSITIVE];
    for (u32 p = 0; p < NATIVE_LEVELS; ++p) native_record_bytes[native_field(TYPE_POSITIVE, p)] = 4;
    native_record_bytes[native_field(TYPE_POSITIVE, NATIVE_PARAMETER_SATURATION)] = 6;
    native_record_bytes[native_field(TYPE_POSITIVE, NATIVE_PARAMETER_CONTRAST)] = 3;
    native_record_bytes[NATIVE_MODE_FIELD] = (u8)native_mode_codes[MODE_DAYLIGHT];
    native_record_bytes[native_shift_fields[2 * MODE_DAYLIGHT]] = 17;
    native_record_bytes[native_shift_fields[2 * MODE_DAYLIGHT + 1]] = 16;
    native_record_bytes[NATIVE_TEMPERATURE_FIELD] = 5500 & 0xff;
    native_record_bytes[NATIVE_TEMPERATURE_FIELD + 1] = 5500 >> 8;
}
static int called(const char *call)
{
    for (u32 i = 0; i < native_call_count; ++i) if (!strcmp(native_calls[i], call)) return 1;
    return 0;
}

/* Without an effect, a save holds the native type, its levels, and the
   white balance; apply writes them through UserData Set by name and
   label, the type before its parameters. */
static void native_looks_save_and_apply(void)
{
    reset();
    set_native_look();
    select_effect(TEST_COUNT);
    assert(recipe_save(header) == 0);
    volatile u32 *w = recipe_at(header, 0);
    assert(RECIPE_LOOK(w[0]) == RECIPE_LOOK_OFF);
    assert(NATIVE_TYPE(w[RECIPE_NATIVE_WORD]) == TYPE_POSITIVE + 1);
    assert(NATIVE_MODE(w[RECIPE_NATIVE_WORD]) == MODE_DAYLIGHT + 1);
    assert(NATIVE_BA(w[RECIPE_NATIVE_WORD]) == 17 && NATIVE_GM(w[RECIPE_NATIVE_WORD]) == 16);
    assert(NATIVE_TEMPERATURE(w[RECIPE_EXTRA_WORD]) == 300);
    /* Digits of (native - 4) mod 9, the first lowest: saturation 2,
       contrast 8 (M1). */
    assert(w[RECIPE_FN_WORD] == 2U + 8U * 729U);
    assert(recipe_matches(header, 0));
    for (u32 i = 0; i < RECIPE_ALL * GRKIT_RECIPE_WORDS; ++i) assert(header[GRKIT_HOST_RECIPES / 4 + i] < 1U << 29);
    /* Another look, then apply. */
    native_record_bytes[NATIVE_TYPE_FIELD] = native_type_codes[TYPE_STANDARD];
    native_record_bytes[NATIVE_MODE_FIELD] = (u8)native_mode_codes[MODE_TEMPERATURE];
    assert(!recipe_matches(header, 0));
    assert(recipe_apply(header, 0) == RECIPE_READY);
    assert(!strcmp(native_calls[0], "StillImageControlNo0=PositiveFilm"));
    assert(called("StillImageControlNo0ParamPositiveFilmSaturation=P2"));
    assert(called("StillImageControlNo0ParamPositiveFilmContrast=M1"));
    assert(called("StillImageControlNo0ParamPositiveFilmClarityControl=OFF"));
    assert(called("StillWhiteBalance=Daylight"));
    assert(called("StillWhiteBalanceDaylightAdjustBA=A3"));
    assert(called("StillWhiteBalanceDaylightAdjustGM=M2"));
    /* The temperature only goes with ColorTemp1. */
    assert(!called("StillWhiteBalanceColorTemp=5500"));
    /* The undo step holds the look before: Standard and ColorTemp1, with
       its temperature. The main set is active, so no set change. */
    native_call_count = 0;
    recipe_undo(header);
    assert(!strcmp(native_calls[0], "StillImageControlNo0=Standard"));
    assert(called("StillWhiteBalance=ColorTemp1"));
    assert(called("StillWhiteBalanceColorTemp=5500"));
    assert(!called("StillActiveImageControlSet=No0"));
}

/* Parameter p of type t in set `set` of the settings record. */
static void set_parameter(u32 set, u32 t, u32 p, u8 v)
{
    native_record_bytes[native_field(t, p) + set * native_parameter_strides[t * NATIVE_PARAMETERS + p]] = v;
}

/* An effect replaces the native type: the recipe holds the white balance
   only. */
static void effects_hold_no_type(void)
{
    reset();
    set_native_look();
    select_effect(1);
    assert(recipe_save(header) == 0);
    assert(NATIVE_TYPE(recipe_at(header, 0)[RECIPE_NATIVE_WORD]) == 0);
    assert(NATIVE_MODE(recipe_at(header, 0)[RECIPE_NATIVE_WORD]) == MODE_DAYLIGHT + 1);
}

/* A monochrome effect holds its kept color: a save holds it, and an apply
   renders the record in color with the matrix of the look, turned and scaled
   for the color, and selective color.
   The color decides the match. */
static void monochrome_effects_hold_their_kept_color(void)
{
    reset();
    u32 r = record_at(1);
    WORD(r, GRKIT_RECORD_MONOCHROME) = 3;
    for (u32 i = 0; i < 3; ++i) HALF(r, GRKIT_RECORD_KEEP_COLOR + i * 2) = (u16)(1000 + i);
    for (u32 i = 0; i < 9; ++i) HALF(TEST_KEEP_LOOK, i * 2) = (u16)(1003 + i);
    select_effect(1);
    keep_color_set(header, r, 2);
    assert(recipe_save(header) == 0);
    assert(RECIPE_KEEP(recipe_at(header, 0)) == 2 && NATIVE_TYPE(recipe_at(header, 0)[RECIPE_NATIVE_WORD]) == 0);
    keep_color_set(header, r, 0);
    assert(WORD(r, GRKIT_RECORD_MONOCHROME) == 3 && !(WORD(r, GRKIT_RECORD_FEATURES) & GRKIT_FEATURE_SELECTIVE));
    assert(!recipe_matches(header, 0));
    assert(recipe_apply(header, 0) == RECIPE_READY && recipe_matches(header, 0));
    assert(BYTE(r, GRKIT_RECORD_TONING) == 2 && WORD(r, GRKIT_RECORD_MONOCHROME) == 2);
    assert(WORD(r, GRKIT_RECORD_FEATURES) & GRKIT_FEATURE_SELECTIVE);
    /* The matrix of the look times the gain and turn of the color (Q12). */
    static const int adjust[] = GRKIT_KEEP_COLOR_ADJUST;
    for (u32 i = 0; i < 9; ++i) {
        int sum = 2048;
        for (u32 k = 0; k < 3; ++k) sum += adjust[9 + (i / 3) * 3 + k] * (int)(1003 + k * 3 + i % 3);
        assert((short)HALF(r, GRKIT_RECORD_COEFFICIENTS + i * 2) == sum >> 12);
    }
}

/* A Solarized look takes only the adjustments of GRKIT_SOLARIZED_FN: an
   apply leaves the others neutral, and the match does not read them. */
static void solarized_looks_take_their_adjustments(void)
{
    reset();
    u32 r = record_at(1);
    select_effect(1);
    for (u32 d = 0; d < 9; ++d) set_fn(1, d, (u8)(d % 8 + 1));
    assert(recipe_save(header) == 0);
    WORD(r, GRKIT_RECORD_MONOCHROME) = 7;
    for (u32 d = 0; d < 9; ++d) set_fn(1, d, 0);
    assert(recipe_apply(header, 0) == RECIPE_READY && recipe_matches(header, 0));
    for (u32 d = 0; d < 9; ++d) assert(fn_of(1, d) == (GRKIT_SOLARIZED_FN >> d & 1U ? d % 8 + 1 : 0));
}

/* The hue sectors of a kept color follow the curves of the record: through a
   soft curve and a hard one, a saturated color of the picture lands in the bank
   that keeps it for its own color, and in a bank that removes it for each
   color but a neighbor. The stage keeps a bin that selective color keeps in
   part (keep_color_sectors), so the live view of a neighbor can show it. */
static int keep_bank(u32 slot, int r, int g, int b)
{
    static const int quadrant_at[4] = {0, 3, 2, 1};
    int cb = -43 * r - 85 * g + 128 * b, cr = 128 * r - 107 * g - 21 * b, q, x, y;
    if (cr >= 0) { if (cb >= 0) { q = 0; x = cr; y = cb; } else { q = 3; x = -cb; y = cr; } }
    else if (cb >= 0) { q = 1; x = cb; y = -cr; }
    else { q = 2; x = -cr; y = -cb; }
    int at = (int)(2048LL * y / ((long long)x + y)), hq = quadrant_at[q], n = 0;
    while (n < 4 && at < HALF(slot, 0x20 + (hq * 4 + n) * 2)) ++n;
    return BYTE(slot, 0x40 + hq * 5 + n);
}
static void kept_colors_follow_the_curves(void)
{
    static const u8 selective[] = GRKIT_KEEP_COLOR_SELECTIVE;
    /* A saturated color at the middle of each range, after its turn. */
    static const double samples[6][3] = {{0.85, 0.15, 0.3}, {0.8, 0.35, 0.1}, {0.9, 0.7, 0.15},
                                         {0.15, 0.9, 0.3}, {0.1, 0.35, 0.8}, {0.5, 0.1, 0.9}};
    u32 r = record_at(2), gamma = TEST_SERVICES + 0xe000U, scratch = TEST_SERVICES + 0xe400U;
    /* The base gamma: index i holds the light i / 43.3 (K of grkit_core::fit). */
    for (u32 i = 0; i < 256; ++i) HALF(gamma, i * 2) = (u16)(16384.0 * pow(fmin(i / 43.3 / 4.0, 1.0), 1 / 2.2));
    for (int hard = 0; hard < 2; ++hard) {
        /* A curve from the base gamma level (Q14 at 64 per entry) to the picture. */
        for (u32 i = 0; i < 256; ++i) {
            double x = i / 255.0, y = hard ? 1.0 / (1.0 + exp(-9.0 * (x - 0.5))) : x;
            if (hard) y = (y - 1.0 / (1.0 + exp(4.5))) / (1.0 / (1.0 + exp(-4.5)) - 1.0 / (1.0 + exp(4.5)));
            for (u32 c = 0; c < 3; ++c) HALF(r, GRKIT_RECORD_CURVES + c * GRKIT_RECORD_CURVE_SIZE + i * 2) = (u16)(16384.0 * y);
        }
        for (int color = 0; color < 6; ++color) {
            keep_color_sectors(r, selective + color * GRKIT_GRF_SELECTIVE_SIZE, gamma, scratch);
            for (int k = 0; k < 6; ++k) {
                /* The light of the sample through the inverse of the curves. */
                int light[3];
                for (int c = 0; c < 3; ++c)
                    light[c] = (int)keep_light(r, gamma, (u32)c, (u32)(16384.0 * samples[k][c] + 0.5));
                int bank = keep_bank(r + GRKIT_RECORD_MULTIAXIAL, light[0], light[1], light[2]);
                int neighbor = k == color + 1 || k + 1 == color;
                if ((bank == 0) != (k == color))
                    fprintf(stderr, "hard %d color %d sample %d bank %d\n", hard, color, k, bank);
                assert(k == color ? bank == 0 : bank != 0 || neighbor);
            }
        }
    }
}

/* A Custom set is active: a save holds its type and parameters, from the
   fields of that set, so the recipe is the look that the camera shows.
   Apply selects the main set and writes them there. */
static void custom_sets_hold_their_type(void)
{
    reset();
    set_native_look();
    select_effect(TEST_COUNT);
    u32 set = NATIVE_SETS - 1;
    native_record_bytes[NATIVE_ACTIVE_SET_FIELD] = (u8)set;
    native_record_bytes[NATIVE_TYPE_FIELD + set * NATIVE_TYPE_SET_STRIDE] = native_type_codes[TYPE_STANDARD];
    for (u32 p = 0; p < NATIVE_LEVELS; ++p)
        if (native_field(TYPE_STANDARD, p)) set_parameter(set, TYPE_STANDARD, p, 4);
    set_parameter(set, TYPE_STANDARD, NATIVE_PARAMETER_SATURATION, 7);
    assert(recipe_save(header) == 0);
    volatile u32 *w = recipe_at(header, 0);
    assert(RECIPE_LOOK(w[0]) == RECIPE_LOOK_OFF);
    assert(NATIVE_TYPE(w[RECIPE_NATIVE_WORD]) == TYPE_STANDARD + 1);
    /* Saturation 3, the first digit. */
    assert(w[RECIPE_FN_WORD] == 3U);
    assert(recipe_matches(header, 0));
    /* The main set is Positive Film: apply selects it, then writes the
       Custom look to it. */
    native_record_bytes[NATIVE_ACTIVE_SET_FIELD] = 0;
    assert(!recipe_matches(header, 0));
    native_record_bytes[NATIVE_ACTIVE_SET_FIELD] = (u8)set;
    native_call_count = 0;
    assert(recipe_apply(header, 0) == RECIPE_READY);
    assert(!strcmp(native_calls[0], "StillActiveImageControlSet=No0"));
    assert(called("StillImageControlNo0=Standard"));
    assert(called("StillImageControlNo0ParamStandardSaturation=P3"));
    /* A set after the sets of the build holds no type. */
    native_record_bytes[NATIVE_ACTIVE_SET_FIELD] = (u8)NATIVE_SETS;
    assert(recipe_save(header) == 1);
    assert(NATIVE_TYPE(recipe_at(header, 1)[RECIPE_NATIVE_WORD]) == 0);
}

/* A save without the Grain and Glow modules holds them at Off, as the
   picture had none: after another recipe, apply turns them off once the
   modules run, so the recipe gives the picture that it was saved from. */
static void saves_hold_modules_that_do_not_run_at_off(void)
{
    reset();
    header[GRKIT_HOST_CAPABILITIES / 4] = GRKIT_CORE_RECIPE_BIT | GRKIT_CORE_TONE_BIT;
    select_effect(1); set_grain(3, 0);
    assert(recipe_save(header) == 0);
    volatile u32 *w = recipe_at(header, 0);
    assert((w[0] & RECIPE_GRAIN) && RECIPE_GRAIN_LEVEL(w[0]) == 0 && RECIPE_GRAIN_SIZE(w[0]) == 0);
    assert(HELD(0, BLOOM) && VALUE(0, BLOOM) == 0);
    assert(HELD(0, HALATION) && VALUE(0, HALATION) == 0);
    assert(!HELD(0, HALATION_COLOR));
    /* The border is not part of the look: without the module, a save
       holds none, and apply keeps the border of the camera. */
    assert(!HELD(0, BORDER) && !HELD(0, BORDER_COLOR));
    /* The modules that do not run decide no match. */
    assert(recipe_matches(header, 0));
    /* The modules run, with Grain and Glow of another recipe. */
    header[GRKIT_HOST_CAPABILITIES / 4] = RUNNING;
    load_glow(1);
    set_grain(3, 2); set_glow(2, 1, 1);
    assert(!recipe_matches(header, 0));
    assert(recipe_apply(header, 0) == RECIPE_READY);
    assert(header[GRKIT_HOST_GRAIN / 4] == 0 && header[GRKIT_HOST_GRAIN_SIZE / 4] == 0);
    assert(glow_value(0) == 0 && glow_value(1) == 0);
    /* Halation is off, so its color does not change the picture. */
    assert(glow_value(2) == 1);
    assert(recipe_matches(header, 0));
}

/* A native value that the camera does not have: a type or a mode of the
   other family, a shift out of range, a correction value after the
   labels, or native grain on a type without it. Nothing changes. */
static void unsupported_native_values_change_nothing(void)
{
    reset();
    set_native_look();
    select_effect(TEST_COUNT);
    recipe_save(header);
    volatile u32 *w = recipe_at(header, 0);
    const u32 saved = w[RECIPE_NATIVE_WORD];
    const u32 extra = w[RECIPE_EXTRA_WORD];
    w[RECIPE_NATIVE_WORD] = (saved & ~31U) | (TYPE_MISSING + 1);
    native_call_count = 0;
    assert(recipe_apply(header, 0) == RECIPE_UNSUPPORTED && !native_call_count && !recipe_undo_count(header));
    w[RECIPE_NATIVE_WORD] = (saved & ~(31U << NATIVE_MODE_SHIFT)) | (MODE_MISSING + 1) << NATIVE_MODE_SHIFT;
    assert(recipe_apply(header, 0) == RECIPE_UNSUPPORTED);
    w[RECIPE_NATIVE_WORD] = (saved & ~(31U << NATIVE_BA_SHIFT)) | 29U << NATIVE_BA_SHIFT;
    assert(recipe_apply(header, 0) == RECIPE_UNSUPPORTED);
    w[RECIPE_NATIVE_WORD] = saved;
    /* High-ISO NR has 6 labels, so its value + 1 stops at 6. */
    w[RECIPE_EXTRA_WORD] = extra | 7U << (NATIVE_CORRECTION_SHIFT + 9);
    assert(recipe_apply(header, 0) == RECIPE_UNSUPPORTED);
    /* Standard has no native grain. */
    w[RECIPE_NATIVE_WORD] = (saved & ~31U) | (TYPE_STANDARD + 1);
    w[RECIPE_EXTRA_WORD] = extra | 1U << NATIVE_GRAIN_SHIFT;
    assert(recipe_apply(header, 0) == RECIPE_UNSUPPORTED);
    w[RECIPE_NATIVE_WORD] = saved;
    w[RECIPE_EXTRA_WORD] = extra;
    assert(recipe_apply(header, 0) == RECIPE_READY);
}

/* A save holds the current value of each correction setting, never Unset.
   Apply writes each one that is set; Unset keeps the camera value and is
   not compared. */
static void corrections_save_apply_and_unset(void)
{
    reset();
    header[GRKIT_HOST_CAPABILITIES / 4] = GRKIT_CORE_RECIPE_BIT;
    settings_present = 1;
    native_record_bytes[NATIVE_TYPE_FIELD] = 0xee;
    native_record_bytes[NATIVE_MODE_FIELD] = 0xee;
    /* Highlight Off, shadow Low, peripheral illumination On, NR Custom. */
    const u8 values[NATIVE_CORRECTIONS] = {2, 1, 1, 4};
    for (u32 c = 0; c < NATIVE_CORRECTIONS; ++c) native_record_bytes[native_correction_fields[c]] = values[c];
    assert(recipe_save(header) == 0);
    volatile u32 *w = recipe_at(header, 0);
    for (u32 c = 0; c < NATIVE_CORRECTIONS; ++c) assert(NATIVE_CORRECTION(w[RECIPE_EXTRA_WORD], c) == values[c] + 1U);
    assert(w[RECIPE_EXTRA_WORD] < 1U << 29);
    assert(recipe_matches(header, 0));
    /* Shadow and NR change on the camera. */
    native_record_bytes[native_correction_fields[1]] = 4;
    native_record_bytes[native_correction_fields[3]] = 0;
    assert(!recipe_matches(header, 0));
    assert(recipe_apply(header, 0) == RECIPE_READY);
    assert(called("StillHighlightCorrect=Off"));
    assert(called("StillShadowCorrect=Low"));
    assert(called("StillLensShadingCorrection=On"));
    assert(called("StillHighIsoNR=Custom"));
    /* The undo step holds the values before: shadow Off, NR Auto. */
    native_call_count = 0;
    recipe_undo(header);
    assert(called("StillShadowCorrect=Off") && called("StillHighIsoNR=Auto"));
    /* Shadow and NR Unset: apply leaves them, and they do not count for a
       match. */
    w[RECIPE_EXTRA_WORD] &= ~(7U << (NATIVE_CORRECTION_SHIFT + 3) | 7U << (NATIVE_CORRECTION_SHIFT + 9));
    assert(recipe_matches(header, 0));
    /* Without the exposure settings too, only the two set corrections. */
    w[RECIPE_MODULE_WORD] &= ~NATIVE_EXPOSURE_BITS;
    native_call_count = 0;
    assert(recipe_apply(header, 0) == RECIPE_READY);
    assert(native_call_count == 2);
    assert(called("StillHighlightCorrect=Off") && called("StillLensShadingCorrection=On"));
}

/* Particle of type t in the settings record: GR III the stored strength
   Off, High, Mid, Low; GR IV Off or On, the size, and the strength. */
static void set_particle(u32 t, u32 strength, u32 size)
{
    if (native_grain_sized(t)) {
        native_record_bytes[native_field(t, NATIVE_PARAMETER_PARTICLE)] = strength != 0;
        native_record_bytes[native_field(t, NATIVE_PARAMETER_PARTICLESIZE)] = (u8)size;
        native_record_bytes[native_field(t, NATIVE_PARAMETER_PARTICLESTRENGTH)] = (u8)(strength ? strength - 1 : 0);
    }
    else native_record_bytes[native_field(t, NATIVE_PARAMETER_PARTICLE)] = (u8)native_grain_particle(strength);
}
static void set_monotone(u32 strength, u32 size)
{
    settings_present = 1;
    native_record_bytes[NATIVE_TYPE_FIELD] = native_type_codes[TYPE_MONOTONE];
    for (u32 p = 0; p < NATIVE_LEVELS; ++p)
        if (native_field(TYPE_MONOTONE, p)) native_record_bytes[native_field(TYPE_MONOTONE, p)] = 4;
    native_record_bytes[native_field(TYPE_MONOTONE, NATIVE_PARAMETER_FILTEREFFECTCUSTOM)] = 0;
    native_record_bytes[NATIVE_MODE_FIELD] = 0xee;
    set_particle(TYPE_MONOTONE, strength, size);
}

/* The native grain of a type is part of its look, in portable values. */
static void native_grain_saves_and_applies(void)
{
    reset();
    header[GRKIT_HOST_CAPABILITIES / 4] = GRKIT_CORE_RECIPE_BIT;
#ifdef NATIVE_FAMILY_GR3
    const u32 size = 0;
#else
    const u32 size = 2;
#endif
    set_monotone(2, size);
    assert(recipe_save(header) == 0);
    volatile u32 *w = recipe_at(header, 0);
    assert(NATIVE_TYPE(w[RECIPE_NATIVE_WORD]) == TYPE_MONOTONE + 1);
    assert(NATIVE_GRAIN(w[RECIPE_EXTRA_WORD]) == 2 && NATIVE_GRAIN_SIZE(w[RECIPE_EXTRA_WORD]) == size);
    assert(recipe_matches(header, 0));
    set_particle(TYPE_MONOTONE, 3, size);
    assert(!recipe_matches(header, 0));
    assert(recipe_apply(header, 0) == RECIPE_READY);
#ifdef NATIVE_FAMILY_GR3
    assert(called("StillImageControlNo0ParamMonotoneGRParticle=Mid"));
#else
    assert(called("StillImageControlNo0ParamMonotoneGRParticle=On"));
    assert(called("StillImageControlNo0ParamMonotoneGRParticleSize=Large"));
    assert(called("StillImageControlNo0ParamMonotoneGRParticleStrength=Mid"));
#endif
    /* Off writes only Off. */
    set_particle(TYPE_MONOTONE, 0, 0);
    assert(recipe_save(header) == 1);
    assert(!(recipe_at(header, 1)[RECIPE_EXTRA_WORD] & NATIVE_GRAIN_BITS));
    native_call_count = 0;
    assert(recipe_apply(header, 1) == RECIPE_READY);
    assert(called("StillImageControlNo0ParamMonotoneGRParticle=Off"));
    assert(!called("StillImageControlNo0ParamMonotoneGRParticleSize=Small"));
}

/* Without a running Grain module, apply skips a Grain that is not Off,
   sets the rest with the native grain of the look, and reports
   RECIPE_SKIPPED_GRAIN. Grain Off changes nothing, so nothing is skipped. */
static void grain_needs_the_grain_module(void)
{
    reset();
    set_monotone(0, 0);
    select_effect(TEST_COUNT);
    set_grain(2, 0);
    assert(recipe_save(header) == 0);
    volatile u32 *w = recipe_at(header, 0);
    assert((w[0] & RECIPE_GRAIN) && RECIPE_GRAIN_LEVEL(w[0]) == 2);
    /* The Grain module stops. */
    header[GRKIT_HOST_CAPABILITIES / 4] = GRKIT_CORE_RECIPE_BIT | GRKIT_CORE_TONE_BIT;
    set_grain(0, 0);
    native_call_count = 0;
    assert(recipe_apply(header, 0) == (RECIPE_READY | RECIPE_SKIPPED_GRAIN));
    assert(called("StillImageControlNo0=MonotoneGR"));
    assert(called("StillImageControlNo0ParamMonotoneGRParticle=Off"));
    assert(header[GRKIT_HOST_GRAIN / 4] == 0);
    /* Grain does not run, so it does not decide the match. */
    assert(recipe_matches(header, 0));
    /* Grain Off: nothing is skipped. */
    w[0] &= ~(7U << RECIPE_GRAIN_LEVEL_SHIFT);
    assert(recipe_apply(header, 0) == RECIPE_READY);

    /* With the Grain module, CORE.GRAIN takes the Grain, and the native
       grain stays that of the look. */
    header[GRKIT_HOST_CAPABILITIES / 4] = RUNNING;
    w[0] = (w[0] & ~(7U << RECIPE_GRAIN_LEVEL_SHIFT)) | 3U << RECIPE_GRAIN_LEVEL_SHIFT;
    native_call_count = 0;
    assert(recipe_apply(header, 0) == RECIPE_READY);
    assert(header[GRKIT_HOST_GRAIN / 4] == 3);
    assert(called("StillImageControlNo0ParamMonotoneGRParticle=Off"));
}

#ifdef FW_IMAGE_CONTROL_SET
/* GR IV Monochrome: its types have no label, so apply calls the type
   setter with the stored value. It has no white balance, and a recipe of
   one sensor does not apply on the other. */
static void monochrome_types(void)
{
    const u32 standard = NATIVE_FIRST_MONOCHROME, solarized = NATIVE_TYPES - 1;
    reset();
    camera_monochrome = 1;
    settings_present = 1;
    select_effect(TEST_COUNT);
    native_record_bytes[NATIVE_TYPE_FIELD] = native_type_codes[standard];
    for (u32 p = 0; p < NATIVE_LEVELS; ++p)
        if (native_field(standard, p)) native_record_bytes[native_field(standard, p)] = 4;
    native_record_bytes[native_field(standard, NATIVE_PARAMETER_CONTRAST)] = 7;
    native_record_bytes[NATIVE_MODE_FIELD] = (u8)native_mode_codes[MODE_DAYLIGHT];
    assert(recipe_save(header) == 0);
    volatile u32 *w = recipe_at(header, 0);
    assert(NATIVE_TYPE(w[RECIPE_NATIVE_WORD]) == standard + 1);
    assert(NATIVE_MODE(w[RECIPE_NATIVE_WORD]) == 0);
    assert(recipe_matches(header, 0));
    for (u32 i = 0; i < RECIPE_ALL * GRKIT_RECIPE_WORDS; ++i) assert(header[GRKIT_HOST_RECIPES / 4 + i] < 1U << 29);
    native_record_bytes[NATIVE_TYPE_FIELD] = native_type_codes[standard + 1];
    assert(!recipe_matches(header, 0));
    assert(recipe_apply(header, 0) == RECIPE_READY);
    char type[16];
    snprintf(type, sizeof type, "TYPE=%u", native_type_codes[standard]);
    assert(!strcmp(native_calls[0], type));
    assert(called("AfterReleaseStillImageControlNo0ParamMonochromeStandardContrast=P3"));
    for (u32 i = 0; i < native_call_count; ++i) {
        assert(strncmp(native_calls[i], "StillImageControlNo0=", 21));
        assert(strncmp(native_calls[i], "StillWhiteBalance", 17));
    }
    /* Not on a color GR IV. */
    camera_monochrome = 0;
    assert(recipe_apply(header, 0) == RECIPE_UNSUPPORTED);
    /* A color type or a white balance does not apply on Monochrome. */
    camera_monochrome = 1;
    const u32 saved = w[RECIPE_NATIVE_WORD];
    w[RECIPE_NATIVE_WORD] = (saved & ~31U) | (TYPE_STANDARD + 1);
    assert(recipe_apply(header, 0) == RECIPE_UNSUPPORTED);
    w[RECIPE_NATIVE_WORD] = saved | (MODE_DAYLIGHT + 1) << NATIVE_MODE_SHIFT;
    assert(recipe_apply(header, 0) == RECIPE_UNSUPPORTED);
    w[RECIPE_NATIVE_WORD] = saved;
    /* The Solarized Effect and its type, where the build has it. */
    if (native_type_codes[solarized] != 0xff) {
        native_record_bytes[NATIVE_TYPE_FIELD] = native_type_codes[solarized];
        native_record_bytes[native_field(solarized, NATIVE_PARAMETER_SOLARIZATIONTYPE)] = 2;
        assert(recipe_save(header) == 1);
        w = recipe_at(header, 1);
        assert(NATIVE_TYPE(w[RECIPE_NATIVE_WORD]) == solarized + 1 && NATIVE_SOLARIZATION(w[RECIPE_EXTRA_WORD]) == 2);
        assert(recipe_matches(header, 1));
        native_record_bytes[native_field(solarized, NATIVE_PARAMETER_SOLARIZATIONTYPE)] = 0;
        assert(!recipe_matches(header, 1));
        native_call_count = 0;
        assert(recipe_apply(header, 1) == RECIPE_READY);
        assert(called("AfterReleaseStillImageControlNo0ParamMonochromeSolarizationSolarizationType=TYPE3"));
        /* A Solarization type on another type does not apply. */
        recipe_at(header, 0)[RECIPE_EXTRA_WORD] |= 1U << NATIVE_SOLARIZATION_SHIFT;
        assert(recipe_apply(header, 0) == RECIPE_UNSUPPORTED);
    }
}
#endif

/* Library recipe i of family `family` with the words w0 to w3 and hints. */
/* A hidden recipe stays out of ADJ, and its change saves the recipes. The
   current recipe is one that shows. */
static void hidden_recipes_leave_adj(void)
{
    reset();
    select_effect(0);
    for (u32 i = 0; i < 3; ++i) assert(recipe_save(header) == i);
    assert(recipe_shown_count(header) == 3 && recipe_current(header) == 0);
    u32 before = header[GRKIT_HOST_RECIPE_CHANGES / 4];
    recipe_show_in_adj(header, 0, 0);
    assert(header[GRKIT_HOST_RECIPE_CHANGES / 4] == before + 1);
    assert(recipe_at(header, 0)[0] & RECIPE_HIDDEN);
    assert(recipe_word_valid(recipe_at(header, 0)[0]) && recipe_count(header) == 3);
    assert(recipe_shown_count(header) == 2 && recipe_shown_at(header, 0) == 1);
    assert(recipe_shown_index(header, 0) == RECIPE_NONE && recipe_shown_index(header, 2) == 1);
    assert(recipe_current(header) == 1);
    recipe_show_in_adj(header, 0, 1);
    assert(recipe_shown_count(header) == 3 && recipe_current(header) == 0);
}

/* An apply and an undo save no recipe: the undo steps are not saved. */
static void undo_steps_are_not_saved(void)
{
    reset();
    select_effect(1);
    assert(recipe_save(header) == 0);
    select_effect(0);
    u32 before = header[GRKIT_HOST_RECIPE_CHANGES / 4];
    assert(recipe_apply(header, 0) == RECIPE_READY && recipe_undo_count(header) == 1);
    recipe_undo(header);
    assert(header[GRKIT_HOST_RECIPE_CHANGES / 4] == before && !recipe_undo_count(header));
    /* The undo steps are their own field, after the recipes. */
    assert(recipe_at(header, GRKIT_RECIPE_SLOTS) == header + GRKIT_HOST_RECIPE_UNDO / 4);
}

/* With the Glow module loaded, a save holds Bloom, Halation, and its
   color, apply sets them, and an undo step restores them. A recipe that
   holds Glow without the module applies the rest and reports it. */
static void glow_saves_applies_and_undoes(void)
{
    reset();
    load_glow(1);
    select_effect(1); set_grain(0, 0); set_glow(2, 3, 0);
    assert(recipe_save(header) == 0);
    assert(HELD(0, BLOOM) && VALUE(0, BLOOM) == 2);
    assert(HELD(0, HALATION) && VALUE(0, HALATION) == 3);
    assert(HELD(0, HALATION_COLOR) && VALUE(0, HALATION_COLOR) == 0);
    assert(recipe_matches(header, 0));
    /* Another Glow: no match, and apply sets the recipe's Glow. */
    set_glow(0, 1, 3);
    assert(!recipe_matches(header, 0));
    assert(recipe_apply(header, 0) == RECIPE_READY);
    assert(glow_value(0) == 2 && glow_value(1) == 3 && glow_value(2) == 0);
    assert(recipe_matches(header, 0));
    recipe_undo(header);
    assert(glow_value(0) == 0 && glow_value(1) == 1 && glow_value(2) == 3);

    /* A module without the color setting: the color is not held, and a
       recipe without it keeps the color of the camera. */
    reset();
    load_glow(0);
    set_glow(1, 1, 0);
    assert(recipe_save(header) == 0);
    assert(HELD(0, HALATION) && !HELD(0, HALATION_COLOR));

    /* Without the Glow module the picture has no Glow: a save holds Bloom
       and Halation at Off, and no color, which has no Off. A recipe with
       Glow applies the rest and reports the module setting that it left
       out. */
    reset();
    select_effect(2); set_grain(2, 0);
    assert(recipe_save(header) == 0);
    assert(recipe_at(header, 0)[RECIPE_MODULE_WORD] == (1U | 1U << recipe_setting_shifts[HALATION]));
    recipe_at(header, 0)[RECIPE_MODULE_WORD] = 1U | 3U << recipe_setting_shifts[HALATION];
    select_effect(0); set_grain(0, 0);
    assert(recipe_apply(header, 0) == (RECIPE_READY | RECIPE_SKIPPED_MODULE(0)));
    assert(header[GRKIT_HOST_ACTIVE / 4] == record_at(2) && header[GRKIT_HOST_GRAIN / 4] == 2);
    /* The Glow that does not run does not decide the match. */
    assert(recipe_matches(header, 0));
    /* Glow Off changes nothing without the module, so apply reports none. */
    recipe_at(header, 0)[RECIPE_MODULE_WORD] = 1U | 1U << recipe_setting_shifts[HALATION];
    assert(recipe_apply(header, 0) == RECIPE_READY);
}


/* The last recipe counts as modified (recipe_modified) once its look or its
   border changes, until the settings match a recipe or Off again. The
   exposure does not count. An undo of Off gives the modified recipe back. */
static void a_changed_recipe_is_modified(void)
{
    reset();
    header[GRKIT_HOST_CAPABILITIES / 4] = RUNNING | BORDER_BITS;
    set_native_look();
    dispatch_live = 1;
    header[GRKIT_HOST_SERVICES / 4] = TEST_SERVICES;
    select_effect(1); set_grain(3, 2); set_border(2, 1);
    assert(recipe_save(header) == 0);
    recipe_kept(header, 0);
    assert(recipe_modified(header) == RECIPE_NONE);
    set_border(1, 1);
    assert(recipe_modified(header) == 0 && recipe_current(header) == 0);
    set_border(2, 1);
    select_effect(0);
    assert(recipe_modified(header) == 0 && recipe_current(header) == RECIPE_NONE);
    assert(recipe_apply(header, RECIPE_ENTRY_OFF) == RECIPE_READY && recipe_modified(header) == RECIPE_NONE);
    recipe_undo(header);
    assert(header[GRKIT_HOST_ACTIVE / 4] == record_at(0) && recipe_modified(header) == 0);
    /* Settings that match another recipe are that recipe. */
    assert(recipe_save(header) == 1 && recipe_modified(header) == RECIPE_NONE);
    /* The dial drops the history (recipe_history_clear): no name shows, and
       an apply of the current recipe takes no step. */
    recipe_history_clear(header);
    set_grain(1, 2);
    assert(recipe_modified(header) == RECIPE_NONE && !recipe_undo_count(header));
    set_grain(3, 2);
    assert(recipe_apply(header, 1) == RECIPE_READY && !recipe_undo_count(header));
    assert(recipe_last(header) == *recipe_id_at(header, 1));
}
/* Off (RECIPE_ENTRY_OFF): Film Look Off and Standard with neutral levels,
   Grain, Glow, and the border Off, and Auto white balance. It keeps the
   color of Halation, matches after the apply, and an undo takes it back. On
   GR IV Monochrome it sets Monochrome Standard and no white balance. */
static void off_resets_the_look(void)
{
    reset();
    load_glow(1);
    header[GRKIT_HOST_CAPABILITIES / 4] = RUNNING | BORDER_BITS;
    set_native_look();
    dispatch_live = 1;
    header[GRKIT_HOST_SERVICES / 4] = TEST_SERVICES;
    select_effect(1); set_grain(3, 2); set_glow(2, 3, 1); set_border(2, 1);
    assert(!recipe_matches(header, RECIPE_ENTRY_OFF));
    assert(recipe_apply(header, RECIPE_ENTRY_OFF) == RECIPE_READY);
    assert(!header[GRKIT_HOST_ACTIVE / 4] && !header[GRKIT_HOST_GRAIN / 4] && !header[GRKIT_HOST_BORDER / 4]);
    assert(glow_value(0) == 0 && glow_value(1) == 0 && glow_value(2) == 1);
    assert(native_record_bytes[NATIVE_TYPE_FIELD] == native_type_codes[TYPE_STANDARD]);
    assert(native_record_bytes[native_field(TYPE_STANDARD, NATIVE_PARAMETER_SATURATION)] == 4);
    assert(native_record_bytes[NATIVE_MODE_FIELD] == (u8)native_mode_codes[0]);
    assert(native_record_bytes[native_shift_fields[0]] == 14 && native_record_bytes[native_shift_fields[1]] == 14);
    assert(recipe_matches(header, RECIPE_ENTRY_OFF));
    recipe_undo(header);
    assert(header[GRKIT_HOST_ACTIVE / 4] == record_at(1) && header[GRKIT_HOST_GRAIN / 4] == 3);
    assert(glow_value(0) == 2 && header[GRKIT_HOST_BORDER / 4] == 2);
    assert(native_record_bytes[NATIVE_TYPE_FIELD] == native_type_codes[TYPE_POSITIVE]);
    assert(!recipe_matches(header, RECIPE_ENTRY_OFF));
#ifdef FW_IMAGE_CONTROL_SET
    char type[16];
    reset();
    camera_monochrome = 1;
    settings_present = 1;
    assert(recipe_apply(header, RECIPE_ENTRY_OFF) == RECIPE_READY);
    snprintf(type, sizeof type, "TYPE=%u", native_type_codes[NATIVE_FIRST_MONOCHROME]);
    assert(!strcmp(native_calls[0], type));
    for (u32 i = 0; i < native_call_count; ++i) assert(strncmp(native_calls[i], "StillWhiteBalance", 17));
#endif
}
/* With the Border module, a save holds the border, and the color of a
   border that is on. Apply sets them, and an undo step restores them. The
   border is not part of the look: it does not decide a match, a recipe
   without it keeps the border of the camera, and a save without the module
   holds none. A recipe with a border applies the rest without the module
   and reports it. */
static void border_saves_applies_and_does_not_match(void)
{
    reset();
    header[GRKIT_HOST_CAPABILITIES / 4] = RUNNING | BORDER_BITS;
    select_effect(1); set_border(2, 1);
    assert(recipe_save(header) == 0);
    assert(HELD(0, BORDER) && VALUE(0, BORDER) == 2);
    assert(HELD(0, BORDER_COLOR) && VALUE(0, BORDER_COLOR) == 1);
    /* Border Off: no color. */
    set_border(0, 1);
    assert(recipe_save(header) == 1);
    assert(HELD(1, BORDER) && VALUE(1, BORDER) == 0 && !HELD(1, BORDER_COLOR));
    /* Each matches whatever the border. */
    set_border(3, 0);
    header[GRKIT_HOST_BORDER_FIT / 4] = 1;
    assert(recipe_matches(header, 0) && recipe_matches(header, 1) && recipe_current(header) == 0);
    assert(recipe_apply(header, 0) == RECIPE_READY);
    assert(header[GRKIT_HOST_BORDER / 4] == 2 && header[GRKIT_HOST_BORDER_COLOR / 4] == 1);
    /* A recipe leaves the fit, which is for where the photo goes. */
    assert(header[GRKIT_HOST_BORDER_FIT / 4] == 1);
    recipe_undo(header);
    assert(header[GRKIT_HOST_BORDER / 4] == 3 && header[GRKIT_HOST_BORDER_COLOR / 4] == 0);
    /* Off keeps the color for the next border. */
    assert(recipe_apply(header, 1) == RECIPE_READY);
    assert(header[GRKIT_HOST_BORDER / 4] == 0 && header[GRKIT_HOST_BORDER_COLOR / 4] == 0);
    /* A recipe without a border, as a preset, keeps the border. */
    set_border(1, 1);
    recipe_at(header, 0)[GRKIT_RECIPE_SETTINGS_WORD] = 0;
    assert(recipe_apply(header, 0) == RECIPE_READY);
    assert(header[GRKIT_HOST_BORDER / 4] == 1 && header[GRKIT_HOST_BORDER_COLOR / 4] == 1);

    /* Without the module, a save holds no border, a border that is on is
       left out and reported, and a border that is off changes nothing. */
    header[GRKIT_HOST_CAPABILITIES / 4] = RUNNING;
    assert(recipe_save(header) == 2);
    assert(!HELD(2, BORDER) && !HELD(2, BORDER_COLOR));
    assert(recipe_apply(header, 1) == RECIPE_READY);
    recipe_at(header, 1)[GRKIT_RECIPE_SETTINGS_WORD] |= 1U | 2U << 1;
    assert(recipe_apply(header, 1) == (RECIPE_READY | RECIPE_SKIPPED_MODULE(1)));
    assert(header[GRKIT_HOST_BORDER / 4] == 1 && header[GRKIT_HOST_BORDER_COLOR / 4] == 1);
}

/* Border and exposure do not decide a match, so recipes of one look all
   match. The current recipe is the one that the person applied, saved, or
   updated last, else the one whose border and exposure fit too, else the
   first. An undo gives the recipe from before the apply back. */
static void the_applied_recipe_wins_among_equal_looks(void)
{
    reset();
    header[GRKIT_HOST_CAPABILITIES / 4] = RUNNING | BORDER_BITS;
    header[GRKIT_HOST_SERVICES / 4] = TEST_SERVICES;
    select_effect(1); set_border(2, 1);
    assert(recipe_save(header) == 0);
    set_border(1, 1);
    assert(recipe_save(header) == 1);
    /* None applied: the border decides. */
    assert(recipe_current(header) == 1);
    set_border(2, 1);
    assert(recipe_current(header) == 0);
    /* The applied recipe stays current while its look stays. */
    assert(recipe_apply(header, 1) == RECIPE_READY && recipe_current(header) == 1);
    set_border(2, 1);
    assert(recipe_current(header) == 1);
    assert(recipe_apply(header, 0) == RECIPE_READY && recipe_current(header) == 0);
    set_border(3, 0);
    recipe_undo(header);
    assert(recipe_current(header) == 1);
    /* It is found by its ID, so a move takes it along. */
    recipe_move(header, 1, 0);
    assert(recipe_current(header) == 0);
    recipe_delete(header, 0);
    assert(recipe_current(header) == 0);
    /* An update makes its recipe the current one. */
    set_border(2, 1);
    assert(recipe_save(header) == 1 && recipe_current(header) == 0);
    recipe_update(header, 1);
    assert(recipe_current(header) == 1);
}
/* Apply writes the Fn adjustments and the kept color of its recipe into the
   effect. Undo gives the effect its own back, also when another effect was
   active before the apply. */
static void undo_restores_the_adjustments_of_the_look(void)
{
    reset();
    header[GRKIT_HOST_SERVICES / 4] = TEST_SERVICES;
    WORD(record_at(2), GRKIT_RECORD_MONOCHROME) = 3;
    select_effect(2); set_fn(2, 0, 5);
    keep_color_set(header, record_at(2), 2);
    assert(recipe_save(header) == 0);
    set_fn(2, 0, 7);
    keep_color_set(header, record_at(2), 1);
    assert(recipe_save(header) == 1);
    set_fn(2, 0, 3);
    keep_color_set(header, record_at(2), 0);
    select_effect(1);
    assert(recipe_apply(header, 0) == RECIPE_READY && recipe_apply(header, 1) == RECIPE_READY);
    assert(fn_of(2, 0) == 7 && BYTE(record_at(2), GRKIT_RECORD_TONING) == 1);
    recipe_undo(header);
    assert(fn_of(2, 0) == 5 && BYTE(record_at(2), GRKIT_RECORD_TONING) == 2);
    recipe_undo(header);
    assert(header[GRKIT_HOST_ACTIVE / 4] == record_at(1));
    assert(fn_of(2, 0) == 3 && BYTE(record_at(2), GRKIT_RECORD_TONING) == 0);
}

/* Without Film Look, a save that reads a native type holds Film Look Off
   with it, as with Film Look: the type shows only then. Apply sets the
   type and keeps the effect, which Film Look does not change. */
static void native_type_without_film_look(void)
{
    reset();
    header[GRKIT_HOST_CAPABILITIES / 4] = GRKIT_CORE_RECIPE_BIT;
    set_native_look();
    select_effect(1);
    assert(recipe_save(header) == 0);
    volatile u32 *w = recipe_at(header, 0);
    assert(RECIPE_LOOK(w[0]) == RECIPE_LOOK_OFF && NATIVE_TYPE(w[RECIPE_NATIVE_WORD]) == TYPE_POSITIVE + 1);
    assert(recipe_matches(header, 0) && recipe_current(header) == 0);
    select_effect(2);
    native_record_bytes[NATIVE_TYPE_FIELD] = native_type_codes[TYPE_STANDARD];
    assert(!recipe_matches(header, 0) && recipe_current(header) == RECIPE_NONE);
    assert(recipe_apply(header, 0) == RECIPE_READY);
    assert(header[GRKIT_HOST_ACTIVE / 4] == record_at(2));
    assert(!strcmp(native_calls[0], "StillImageControlNo0=PositiveFilm"));
}

/* Scarlet, value 4 of the Halation color: a save holds Orange in the bits
   of the color, which an earlier build applies, and the later setting; apply
   and the match read Scarlet back. A color that fits holds no later setting,
   so the words of a recipe without Scarlet stay as before. */
static void halation_scarlet_is_orange_with_a_later_setting(void)
{
    reset();
    load_glow(1);
    select_effect(1); set_grain(0, 0); set_glow(0, 2, 4);
    assert(recipe_save(header) == 0);
    assert(HELD(0, HALATION_COLOR) && VALUE(0, HALATION_COLOR) == 1);
    assert(HELD(0, HALATION_COLOR_MORE) && VALUE(0, HALATION_COLOR_MORE) == 0);
    assert(recipe_matches(header, 0));
    /* Orange is another color: no match, and apply sets Scarlet again. */
    set_glow(0, 2, 1);
    assert(!recipe_matches(header, 0));
    assert(recipe_apply(header, 0) == RECIPE_READY && glow_value(2) == 4);
    assert(recipe_matches(header, 0));
    /* Without the later setting, as an earlier build reads it, the color is
       Orange. */
    recipe_at(header, 0)[recipe_setting_words[HALATION_COLOR_MORE]] &= ~(1U << recipe_setting_shifts[HALATION_COLOR_MORE]);
    assert(recipe_apply(header, 0) == RECIPE_READY && glow_value(2) == 1);

    reset();
    load_glow(1);
    select_effect(1); set_grain(0, 0); set_glow(0, 2, 2);
    assert(recipe_save(header) == 0);
    assert(HELD(0, HALATION_COLOR) && VALUE(0, HALATION_COLOR) == 2 && !HELD(0, HALATION_COLOR_MORE));
}

/* The size of Halation: a save holds it only while Halation is on and only
   when it is not Medium, so the words of today's looks stay as before the
   size. A recipe with Halation but no size, from before it, is Medium. */
static void halation_without_a_size_is_medium(void)
{
    reset();
    load_glow(1);
    load_halation_size();
    select_effect(1); set_grain(0, 0); set_glow(0, 2, 0);
    HALATION_SIZE_VALUE = 1;
    assert(recipe_save(header) == 0 && !HELD(0, HALATION_SIZE));
    /* Large is another look; apply sets Medium, and undo Large. */
    HALATION_SIZE_VALUE = 2;
    assert(!recipe_matches(header, 0));
    assert(recipe_apply(header, 0) == RECIPE_READY && HALATION_SIZE_VALUE == 1);
    assert(recipe_matches(header, 0));
    recipe_undo(header);
    assert(HALATION_SIZE_VALUE == 2);
    /* Large and Small, whose value is 0, are held and come back. */
    for (u32 size = 0; size <= 2; size += 2) {
        u32 slot = 1 + size / 2;
        HALATION_SIZE_VALUE = size;
        assert(recipe_save(header) == slot);
        assert(HELD(slot, HALATION_SIZE) && VALUE(slot, HALATION_SIZE) == size);
        HALATION_SIZE_VALUE = 1;
        assert(!recipe_matches(header, slot));
        assert(recipe_apply(header, slot) == RECIPE_READY && HALATION_SIZE_VALUE == size);
        assert(recipe_matches(header, slot));
    }
    /* While Halation is Off, a recipe has no size: apply keeps the current
       one, and each size matches. */
    set_glow(0, 0, 0);
    assert(recipe_save(header) == 3 && !HELD(3, HALATION_SIZE));
    HALATION_SIZE_VALUE = 0;
    assert(recipe_matches(header, 3));
    assert(recipe_apply(header, 3) == RECIPE_READY && HALATION_SIZE_VALUE == 0);
    /* A module without the setting applies the rest. */
    reset();
    load_glow(1);
    select_effect(1); set_grain(0, 0); set_glow(0, 2, 0);
    assert(recipe_save(header) == 0 && recipe_matches(header, 0));
}

/* The film styles of Grain: a save holds Print and Slide as the
   style 1 (Film-like), which an earlier build applies, and the tone bit;
   apply and the match read the style back. A recipe of style 1 without the
   tone bit is Print, and the System style holds no tone. */
static void grain_film_slide_is_film_like_with_the_tone_bit(void)
{
    reset();
    load_glow(1);
    load_grain_style();
    select_effect(1); set_grain(0, 0); set_glow(0, 0, 0);
    GRAIN_STYLE_VALUE = 2;
    assert(recipe_save(header) == 0);
    assert(HELD(0, GRAIN_STYLE) && VALUE(0, GRAIN_STYLE) == 1 && HELD(0, GRAIN_TONE) && VALUE(0, GRAIN_TONE) == 1);
    assert(recipe_matches(header, 0));
    /* Print is another style: no match, and apply sets Slide. */
    GRAIN_STYLE_VALUE = 1;
    assert(!recipe_matches(header, 0));
    assert(recipe_apply(header, 0) == RECIPE_READY && GRAIN_STYLE_VALUE == 2);
    /* Without the tone bit, as a recipe from before the tone, it is
       Print. */
    recipe_at(header, 0)[recipe_setting_words[GRAIN_TONE]] &= ~(3U << recipe_setting_shifts[GRAIN_TONE]);
    assert(recipe_apply(header, 0) == RECIPE_READY && GRAIN_STYLE_VALUE == 1);
    assert(recipe_matches(header, 0));

    /* Print holds the tone Print; System holds no tone. */
    GRAIN_STYLE_VALUE = 1;
    assert(recipe_save(header) == 1);
    assert(VALUE(1, GRAIN_STYLE) == 1 && HELD(1, GRAIN_TONE) && VALUE(1, GRAIN_TONE) == 0);
    GRAIN_STYLE_VALUE = 0;
    assert(recipe_save(header) == 2);
    assert(HELD(2, GRAIN_STYLE) && VALUE(2, GRAIN_STYLE) == 0 && !HELD(2, GRAIN_TONE));
    /* The tone bit of a System recipe changes nothing. */
    recipe_at(header, 2)[recipe_setting_words[GRAIN_TONE]] |= 3U << recipe_setting_shifts[GRAIN_TONE];
    GRAIN_STYLE_VALUE = 2;
    assert(recipe_apply(header, 2) == RECIPE_READY && GRAIN_STYLE_VALUE == 0);
}

/* Dust & Scratches: a save holds it only when it is on, also while Grain is
   Off, so the words of the looks without it stay as before the dust. A
   recipe with Grain but no dust, from before it, has none. */
static void a_recipe_without_dust_has_none(void)
{
    reset();
    load_glow(1);
    load_dust();
    select_effect(1); set_grain(0, 0); set_glow(0, 0, 0);
    assert(recipe_save(header) == 0 && !HELD(0, GRAIN_DUST));
    /* Dust is another look; apply turns it off, and undo on again. */
    DUST_VALUE = 3;
    assert(!recipe_matches(header, 0));
    assert(recipe_apply(header, 0) == RECIPE_READY && DUST_VALUE == 0);
    assert(recipe_matches(header, 0));
    recipe_undo(header);
    assert(DUST_VALUE == 3);
    assert(recipe_save(header) == 1);
    assert(HELD(1, GRAIN_DUST) && VALUE(1, GRAIN_DUST) == 3);
    DUST_VALUE = 0;
    assert(!recipe_matches(header, 1));
    assert(recipe_apply(header, 1) == RECIPE_READY && DUST_VALUE == 3 && recipe_matches(header, 1));
    /* A recipe without Grain keeps the current dust. */
    recipe_at(header, 0)[0] &= ~RECIPE_GRAIN;
    assert(recipe_matches(header, 0));
    assert(recipe_apply(header, 0) == RECIPE_READY && DUST_VALUE == 3);
    /* Without the module, the rest applies, and the result says so only for a
       recipe with dust. */
    module_table[0] = 4U;
    recipe_at(header, 0)[0] |= RECIPE_GRAIN;
    assert(recipe_apply(header, 0) == RECIPE_READY);
    assert(recipe_apply(header, 1) == (RECIPE_READY | RECIPE_SKIPPED_MODULE(3)));
    /* The settings that run are those of the recipe, so it is the current one. */
    assert(recipe_matches(header, 1) && recipe_modified(header) == RECIPE_NONE);
    /* The same with the value that the table keeps for the module, which the
       apply leaves as it is. */
    module_table[0] = 5U;
    module_table[SETTINGS_ENTRY(dust_handle) + 2] = 0;
    DUST_VALUE = 2;
    assert(recipe_apply(header, 1) == (RECIPE_READY | RECIPE_SKIPPED_MODULE(3)) && DUST_VALUE == 2);
    assert(recipe_matches(header, 1) && recipe_modified(header) == RECIPE_NONE);
}

/* The softness of Glow: a save holds it only when it is on, also while Bloom
   and Halation are Off. A recipe with Glow but no softness, from before it,
   has none. */
static void a_recipe_without_softness_has_none(void)
{
    reset();
    load_glow(1);
    load_softness();
    select_effect(1); set_grain(0, 0); set_glow(0, 0, 0);
    assert(recipe_save(header) == 0 && !HELD(0, SOFTNESS));
    SOFTNESS_VALUE = 2;
    assert(!recipe_matches(header, 0));
    assert(recipe_apply(header, 0) == RECIPE_READY && SOFTNESS_VALUE == 0);
    assert(recipe_matches(header, 0));
    recipe_undo(header);
    assert(SOFTNESS_VALUE == 2);
    assert(recipe_save(header) == 1);
    assert(HELD(1, SOFTNESS) && VALUE(1, SOFTNESS) == 2);
    SOFTNESS_VALUE = 0;
    assert(!recipe_matches(header, 1));
    assert(recipe_apply(header, 1) == RECIPE_READY && SOFTNESS_VALUE == 2 && recipe_matches(header, 1));
    /* A recipe without Glow keeps the current softness. */
    volatile u32 *w = recipe_at(header, 0);
    w[recipe_setting_words[BLOOM]] &= ~(1U << recipe_setting_shifts[BLOOM]);
    w[recipe_setting_words[HALATION]] &= ~(1U << recipe_setting_shifts[HALATION]);
    assert(recipe_matches(header, 0));
    assert(recipe_apply(header, 0) == RECIPE_READY && SOFTNESS_VALUE == 2);
}

/* GR IV Monochrome hides the rows of the Halation color: a save does not
   hold it, and apply leaves it as it is. */
static void monochrome_holds_no_color_setting(void)
{
    reset();
    camera_monochrome = 1;
    load_glow(1);
    set_glow(1, 2, 3);
    assert(recipe_save(header) == 0);
    assert(HELD(0, BLOOM) && HELD(0, HALATION) && !HELD(0, HALATION_COLOR));
    set_glow(0, 0, 1);
    assert(recipe_apply(header, 0) == RECIPE_READY);
    assert(glow_value(0) == 1 && glow_value(1) == 2 && glow_value(2) == 1);
}

/* The camera line of this target as the Rust codec names it. */
static const char *family_name(void)
{
#ifdef NATIVE_FAMILY_GR3
    return "gr3";
#else
    return camera_monochrome ? "gr4Monochrome" : "gr4";
#endif
}
/* Save the current settings and print the words of the recipe for the
   Rust codec (grkit_core::recipes::Recipe::from_words), which the site
   reads the recipe file with: "save FAMILY W0 ... W5". */
static void print_save(void)
{
    assert(recipe_save(header) == 0);
    printf("save %s", family_name());
    for (u32 k = 0; k < GRKIT_RECIPE_WORDS; ++k) printf(" %u", recipe_at(header, 0)[k]);
    printf("\n");
}
/* The saves of the camera for the Rust codec: an effect with Fn, Grain,
   Glow, the border, and the native settings; a native look with and
   without Film Look; and GR IV Monochrome with Glow. */
static void print_saves(void)
{
    reset();
    header[GRKIT_HOST_CAPABILITIES / 4] = RUNNING | BORDER_BITS;
    load_glow(1);
    set_native_look();
    select_effect(1); set_fn(1, 0, 3); set_fn(1, 8, 7); set_grain(2, 3); set_glow(2, 3, 1); set_border(3, 1);
    print_save();
    reset();
    set_native_look();
    select_effect(TEST_COUNT);
    print_save();
    reset();
    header[GRKIT_HOST_CAPABILITIES / 4] = GRKIT_CORE_RECIPE_BIT | GRKIT_CORE_GRAIN_BIT;
    set_native_look();
    select_effect(1); set_grain(1, 0);
    print_save();
#ifdef FW_IMAGE_CONTROL_SET
    const u32 standard = NATIVE_FIRST_MONOCHROME;
    reset();
    header[GRKIT_HOST_CAPABILITIES / 4] = GRKIT_CORE_RECIPE_BIT | GRKIT_CORE_GRAIN_BIT;
    camera_monochrome = 1;
    settings_present = 1;
    load_glow(1);
    set_glow(1, 2, 3);
    native_record_bytes[NATIVE_TYPE_FIELD] = native_type_codes[standard];
    for (u32 p = 0; p < NATIVE_LEVELS; ++p)
        if (native_field(standard, p)) native_record_bytes[native_field(standard, p)] = 4;
    native_record_bytes[native_field(standard, NATIVE_PARAMETER_CONTRAST)] = 7;
    print_save();
#endif
}

/* The recipes of the Rust codec in the file $GRKIT_TEST_RECIPE_WORDS, one
   "FAMILY W0 ... W5" line each: each recipe of a camera line of this
   target is a recipe that the camera holds, and the camera has each of its
   native values. */
static void rust_recipes_apply(void)
{
    const char *path = getenv("GRKIT_TEST_RECIPE_WORDS");
    char family[32];
    u32 w[GRKIT_RECIPE_WORDS], checked = 0;
    if (!path) return;
    FILE *file = fopen(path, "r");
    assert(file);
    _Static_assert(GRKIT_RECIPE_WORDS == 6U, "a line has six words");
    while (fscanf(file, "%31s %u %u %u %u %u %u", family, &w[0], &w[1], &w[2], &w[3], &w[4], &w[5]) == 7) {
        reset();
#ifdef NATIVE_FAMILY_GR3
        if (strcmp(family, "gr3")) continue;
#else
        if (strcmp(family, "gr4") && strcmp(family, "gr4Monochrome")) continue;
        camera_monochrome = !strcmp(family, "gr4Monochrome");
#endif
        assert(recipe_word_valid(w[0]));
        assert(native_supported(w));
        ++checked;
    }
    fclose(file);
    assert(checked);
}

/* The float fields of the exposure settings in the settings record. */
static void set_float(u32 field, u32 bits) { memcpy(native_record_bytes + field, &bits, 4); }
#define F_THIRD 0x3eaaaaabU   /* 1/3 */
#define F_HALF 0x3f000000U    /* 1/2 */
#define F_ONE 0x3f800000U     /* 1 */
#define F_MINUS_TWO_THIRDS 0xbf2aaaabU
#define F_SV_125 0x40aaaaabU  /* 5 1/3: ISO 125 */
#define F_SV_6400 0x41300000U /* 11: ISO 6400 */
#define F_SV_12800 0x41400000U /* 12 */
static void exposure_camera(u32 ev, u32 upper, u32 lower, u32 metering, u32 nd)
{
    set_float(NATIVE_EXPOSURE_FIELD, ev);
    set_float(NATIVE_ISO_UPPER_FIELD, upper);
    set_float(NATIVE_ISO_LOWER_FIELD, lower);
    native_record_bytes[NATIVE_METERING_FIELD] = (u8)metering;
    native_record_bytes[NATIVE_ND_FIELD] = (u8)nd;
}

/* A save holds the exposure compensation, the Auto ISO upper limit,
   metering, and the ND filter of the camera. Apply writes them as text,
   rounded to the steps of the camera and not below its lower ISO limit,
   and undo writes the ones before. They do not decide the match. */
static void exposure_saves_applies_and_fits_the_camera(void)
{
    reset();
    header[GRKIT_HOST_CAPABILITIES / 4] = GRKIT_CORE_RECIPE_BIT;
    settings_present = 1;
    native_record_bytes[NATIVE_TYPE_FIELD] = 0xee;
    native_record_bytes[NATIVE_MODE_FIELD] = 0xee;
    set_float(NATIVE_EXPOSURE_STEP_FIELD, F_THIRD);
    set_float(NATIVE_ISO_STEP_FIELD, F_THIRD);
    exposure_camera(F_THIRD, F_SV_6400, F_SV_125, 2, 1);
    assert(recipe_save(header) == 0);
    volatile u32 *w = recipe_at(header, 0);
    /* The recipe holds +1/3, ISO 6400, Spot, and ND On. */
    assert((w[RECIPE_MODULE_WORD] & NATIVE_EXPOSURE_BITS) ==
           ((31U + 2U) << NATIVE_EV_SHIFT | (18U + 1U) << NATIVE_ISO_SHIFT | 3U << NATIVE_METERING_SHIFT |
            2U << NATIVE_ND_SHIFT));
    /* The camera changes: -2/3, ISO 125, Multi, ND Off. The look is the
       same, so the recipe still matches. */
    exposure_camera(F_MINUS_TWO_THIRDS, F_SV_125, F_SV_125, 0, 2);
    assert(recipe_matches(header, 0));
    native_call_count = 0;
    assert(recipe_apply(header, 0) == RECIPE_READY);
    assert(called("CommonXv=0.3333333333"));
    assert(called("StillSvAutoUpper=11.0000000000"));
    assert(called("StillAeMode=Spot") && called("StillNdFilter=On"));
    /* Undo writes the settings before. */
    native_call_count = 0;
    recipe_undo(header);
    assert(called("CommonXv=-0.6666666666"));
    assert(called("StillSvAutoUpper=5.3333333333"));
    assert(called("StillAeMode=Multi") && called("StillNdFilter=Off"));

    /* An exposure step of 1/2: +1/3 becomes +1/2, and the camera at +1/2
       matches. */
    set_float(NATIVE_EXPOSURE_STEP_FIELD, F_HALF);
    native_call_count = 0;
    assert(recipe_apply(header, 0) == RECIPE_READY);
    assert(called("CommonXv=0.5000000000"));
    exposure_camera(F_HALF, F_SV_6400, F_SV_125, 2, 1);

    /* A lower limit above the recipe's upper limit: the upper limit takes
       the lower one. An ISO step of 1 stop rounds to whole stops. */
    set_float(NATIVE_ISO_LOWER_FIELD, F_SV_12800);
    native_call_count = 0;
    assert(recipe_apply(header, 0) == RECIPE_READY);
    assert(called("StillSvAutoUpper=12.0000000000"));
    set_float(NATIVE_ISO_LOWER_FIELD, F_SV_125);
    set_float(NATIVE_ISO_STEP_FIELD, F_ONE);
    w[RECIPE_MODULE_WORD] = (w[RECIPE_MODULE_WORD] & ~(63U << NATIVE_ISO_SHIFT)) | 17U << NATIVE_ISO_SHIFT;
    native_call_count = 0;
    assert(recipe_apply(header, 0) == RECIPE_READY);
    /* ISO 5000 (third stop 16) rounds to ISO 3200 (15), Sv 10. */
    assert(called("StillSvAutoUpper=10.0000000000"));

    /* Each value out of the tables makes the recipe unsupported. */
    w[RECIPE_MODULE_WORD] = (w[RECIPE_MODULE_WORD] & ~(63U << NATIVE_EV_SHIFT)) | 62U << NATIVE_EV_SHIFT;
    assert(recipe_apply(header, 0) == RECIPE_UNSUPPORTED);
    w[RECIPE_MODULE_WORD] = (w[RECIPE_MODULE_WORD] & ~(63U << NATIVE_EV_SHIFT)) | 31U << NATIVE_EV_SHIFT;
    w[RECIPE_MODULE_WORD] = (w[RECIPE_MODULE_WORD] & ~(63U << NATIVE_ISO_SHIFT)) | (NATIVE_ISO_STEPS + 1U) << NATIVE_ISO_SHIFT;
    assert(recipe_apply(header, 0) == RECIPE_UNSUPPORTED);
    w[RECIPE_MODULE_WORD] = (w[RECIPE_MODULE_WORD] & ~(63U << NATIVE_ISO_SHIFT)) | 1U << NATIVE_ISO_SHIFT;
    w[RECIPE_MODULE_WORD] |= 7U << NATIVE_METERING_SHIFT;
    assert(recipe_apply(header, 0) == RECIPE_UNSUPPORTED);
}

/* The items of the details of words `w`: their number, and each as text:
   "name|value|short|icon", with the name of runtime/recipe_detail_names.h,
   the icon in hex or "-", and the group in the meta word. */
static u32 detail_block[DETAILS_SIZE / 4];
static char detail_lines[DETAIL_ITEMS_MAX][96];
static u32 detail_groups[DETAIL_ITEMS_MAX];
static void ascii_of(char *to, const volatile u16 *text, u32 units)
{
    u32 i = 0;
    for (; text[i]; ++i) {
        assert(i + 1 < units && text[i] < 0x80);
        to[i] = (char)text[i];
    }
    to[i] = 0;
}
static u32 details_of(const u32 *w)
{
    memset(detail_block, 0xff, sizeof detail_block);
    u32 n = recipe_details(header, w, detail_block);
    assert(n <= DETAIL_ITEMS_MAX && detail_block[DETAIL_COUNT / 4] == n);
    for (u32 i = 0; i < n; ++i) {
        volatile u32 *item = detail_item(detail_block, i);
        char value[DETAIL_VALUE_UNITS], shorter[DETAIL_SHORT_UNITS];
        u32 meta = item[DETAIL_ITEM_META / 4], name = DETAIL_NAME(meta), icon = item[DETAIL_ITEM_ICON / 4];
        assert(name < DETAIL_NAMES);
        ascii_of(value, (const volatile u16 *)(item + DETAIL_ITEM_VALUE / 4), DETAIL_VALUE_UNITS);
        ascii_of(shorter, (const volatile u16 *)(item + DETAIL_ITEM_SHORT / 4), DETAIL_SHORT_UNITS);
        assert(value[0]);
        /* Groups come in order. */
        detail_groups[i] = DETAIL_GROUP(meta);
        assert(!i || detail_groups[i] >= detail_groups[i - 1]);
        if (icon) snprintf(detail_lines[i], sizeof detail_lines[i], "%s|%s|%s|%x", name ? detail_names[name] : "", value, shorter, icon);
        else snprintf(detail_lines[i], sizeof detail_lines[i], "%s|%s|%s|-", name ? detail_names[name] : "", value, shorter);
    }
    return n;
}
/* Extra Weak, value 4 of Bloom and of Halation: a save holds Weak in their
   bits, which an earlier build applies, and the later bit of each; apply
   and the match read value 4 back, and the details name it. */
static void glow_extra_weak_is_weak_with_a_later_bit(void)
{
    reset();
    load_glow(1);
    module_table[SETTINGS_ENTRY(1) + 2] = module_table[SETTINGS_ENTRY(2) + 2] = 5U;
    select_effect(1); set_grain(0, 0); set_glow(4, 2, 0);
    assert(recipe_save(header) == 0);
    assert(HELD(0, BLOOM) && VALUE(0, BLOOM) == 1 && HELD(0, BLOOM_MORE) && VALUE(0, BLOOM_MORE) == 0);
    assert(HELD(0, HALATION) && VALUE(0, HALATION) == 2 && !HELD(0, HALATION_MORE));
    assert(recipe_matches(header, 0));
    /* Weak is another Glow: no match, and apply sets Extra Weak again. */
    set_glow(1, 4, 0);
    assert(!recipe_matches(header, 0));
    assert(recipe_apply(header, 0) == RECIPE_READY);
    assert(glow_value(0) == 4 && glow_value(1) == 2);
    assert(recipe_matches(header, 0));
    /* Without the later bit, as an earlier build reads it, the recipe is
       Weak. */
    recipe_at(header, 0)[recipe_setting_words[BLOOM_MORE]] &= ~(1U << recipe_setting_shifts[BLOOM_MORE]);
    assert(recipe_apply(header, 0) == RECIPE_READY && glow_value(0) == 1);
    u32 w[GRKIT_RECIPE_WORDS] = {RECIPE_USED};
    recipe_setting_hold_number(w, BLOOM, 4);
    recipe_setting_hold_number(w, HALATION, 4);
    assert(recipe_setting_number(w, BLOOM) == 4 && recipe_setting_value(w, HALATION) == 1);
    assert(details_of(w) == 2);
    assert(!strncmp(detail_lines[0], "Bloom|Extra Weak|", 17) && !strncmp(detail_lines[1], "Halation|Extra Weak|", 20));
}

static void set_name(u32 i, const char *name)
{
    u32 n = 0;
    for (; name[n]; ++n) HALF(record_at(i), GRKIT_RECORD_NAME + 2 * n) = (u16)name[n];
    HALF(record_at(i), GRKIT_RECORD_NAME + 2 * n) = 0;
}
static char expected[96];
static const char *line(const char *name, const char *value, const char *shorter, u32 icon)
{
    if (icon) snprintf(expected, sizeof expected, "%s|%s|%s|%x", name, value, shorter, icon);
    else snprintf(expected, sizeof expected, "%s|%s|%s|-", name, value, shorter);
    return expected;
}
static const u16 mode_icons[NATIVE_MODES] = {NATIVE_DETAIL_MODE_ICONS};
static const u16 parameter_icons[NATIVE_PARAMETERS] = {NATIVE_DETAIL_PARAMETER_ICONS};
static const u16 correction_icons[] = {NATIVE_DETAIL_CORRECTION_ICONS};
static const u16 metering_icons[] = {NATIVE_DETAIL_METERING_ICONS};
static const u16 nd_icons[] = {NATIVE_DETAIL_ND_ICONS};
/* The details give each setting that a recipe holds as an item, in groups:
   its icon, its English name, the value, and the short value where the
   icon does not show the value. The words are the same in each menu
   language. */
static void details_name_what_the_recipe_holds(void)
{
    reset();
    set_name(1, "Portra 400");
    u32 w[GRKIT_RECIPE_WORDS] = {0};
    w[0] = RECIPE_USED | RECIPE_LOOK_EFFECT | code_of(1) << RECIPE_CODE_SHIFT | RECIPE_GRAIN |
           2U << RECIPE_GRAIN_LEVEL_SHIFT | 3U << RECIPE_GRAIN_SIZE_SHIFT;
    /* Fn: saturation +1 (digit 1), contrast -1 (digit 8). The effect has a
       contrast default of +1 (stored 1), so the Fn page shows 0 for it. */
    w[RECIPE_FN_WORD] = 1U + 8U * 9U * 9U * 9U;
    BYTE(record_at(1), GRKIT_RECORD_FN_DEFAULTS + NATIVE_PARAMETER_CONTRAST) = 1;
    /* Daylight, A2 and G1. */
    w[RECIPE_NATIVE_WORD] = (MODE_DAYLIGHT + 1U) << NATIVE_MODE_SHIFT | 16U << NATIVE_BA_SHIFT | 13U << NATIVE_GM_SHIFT;
    /* Highlight Auto, shadow Off, peripheral Off, NR Low: stored + 1. */
    w[RECIPE_EXTRA_WORD] = 1U << NATIVE_CORRECTION_SHIFT | 5U << (NATIVE_CORRECTION_SHIFT + 3U) |
                           1U << (NATIVE_CORRECTION_SHIFT + 6U) | 2U << (NATIVE_CORRECTION_SHIFT + 9U);
    /* +4/6 EV, ISO 3200 (third stop 15), Spot, ND On. */
    w[RECIPE_MODULE_WORD] = 35U << NATIVE_EV_SHIFT | 16U << NATIVE_ISO_SHIFT | 3U << NATIVE_METERING_SHIFT |
                            2U << NATIVE_ND_SHIFT;
    recipe_setting_hold(w, BLOOM, 1);
    recipe_setting_hold(w, HALATION, 2);
    recipe_setting_hold(w, HALATION_COLOR, 0);
    recipe_setting_hold(w, BORDER, 1);
    recipe_setting_hold(w, BORDER_COLOR, 1);
    recipe_setting_hold_number(w, GRAIN_STYLE, 2);
    char effect[16];
    snprintf(effect, sizeof effect, "%x", GRKIT_ICON_EFFECT(1));
    const char *const items[][4] = {
        {"Film Look", "Portra 400", "", effect},
        {"Saturation", "+1", "+1", 0},
        {"Contrast", "0", "0", 0},
        {"Grain", "Medium, size Large", "", 0},
        {"Grain Style", "Slide", "", 0},
        {"Bloom", "Weak", "", 0},
        {"Halation", "Medium, Red", "", 0},
        {"Border", "Thin, Black", "", 0},
        {"White Balance", "Daylight, A2 G1", "A2 G1", 0},
        {"Highlight Correction", "Auto", "", 0},
        {"Shadow Correction", "Off", "", 0},
        {"Peripheral Illumination", "Off", "", 0},
        {"High-ISO NR", "Low", "", 0},
        {"Exposure Compensation", "+0.7 EV", "+0.7", 0},
        {"Auto ISO Upper Limit", "ISO 3200", "3200", 0},
        {"Metering", "Spot", "", 0},
        {"ND Filter", "On", "", 0}};
    const u32 icons[] = {0, parameter_icons[NATIVE_PARAMETER_SATURATION], parameter_icons[NATIVE_PARAMETER_CONTRAST],
                         0, 0, 0, 0, 0, mode_icons[MODE_DAYLIGHT], correction_icons[0], correction_icons[3 + 4],
                         correction_icons[8 + 0], correction_icons[10 + 1], NATIVE_DETAIL_COMPENSATION_ICON,
                         NATIVE_DETAIL_ISO_ICON, metering_icons[2], nd_icons[1]};
    static const u32 groups[] = {0, 1, 1, 2, 2, 2, 2, 2, 3, 4, 4, 4, 4, 5, 5, 5, 5};
    u32 n = details_of(w);
    assert(n == sizeof items / sizeof items[0]);
    for (u32 i = 0; i < n; ++i) {
        assert(detail_groups[i] == groups[i]);
        if (i == 0) assert(!strcmp(detail_lines[i], line(items[i][0], items[i][1], items[i][2], GRKIT_ICON_EFFECT(1))));
        else assert(!strcmp(detail_lines[i], line(items[i][0], items[i][1], items[i][2], icons[i])));
    }
    /* A module item carries what its status icon needs: the setting and its
       value. */
    assert(DETAIL_SETTING(detail_item(detail_block, 3)[DETAIL_ITEM_META / 4]) == DETAIL_GRAIN &&
           DETAIL_SETTING_VALUE(detail_item(detail_block, 3)[DETAIL_ITEM_META / 4]) == 2);
    assert(DETAIL_SETTING(detail_item(detail_block, 4)[DETAIL_ITEM_META / 4]) == GRAIN_STYLE + 1 &&
           DETAIL_SETTING_VALUE(detail_item(detail_block, 4)[DETAIL_ITEM_META / 4]) == 2);
    assert(DETAIL_SETTING(detail_item(detail_block, 6)[DETAIL_ITEM_META / 4]) == HALATION + 1 &&
           DETAIL_SETTING_VALUE(detail_item(detail_block, 6)[DETAIL_ITEM_META / 4]) == 2);
    /* Print: the style without the Slide tone. */
    recipe_setting_drop(w, GRAIN_STYLE);
    recipe_setting_drop(w, GRAIN_TONE);
    recipe_setting_hold(w, GRAIN_STYLE, 1);
    details_of(w);
    assert(!strcmp(detail_lines[4], line("Grain Style", "Print", "", 0)));
    /* The dust, after the style. */
    recipe_setting_hold(w, GRAIN_DUST, 3);
    details_of(w);
    assert(!strcmp(detail_lines[5], line("Dust & Scratches", "Heavy", "Dust Heavy", 0)));
    recipe_setting_drop(w, GRAIN_DUST);
    /* The softness, after Halation. */
    recipe_setting_hold(w, SOFTNESS, 2);
    details_of(w);
    assert(!strcmp(detail_lines[7], line("Softness", "Medium", "Soft Medium", 0)));
    recipe_setting_drop(w, SOFTNESS);
    /* Scarlet: Orange in the bits of the color and the later setting. */
    recipe_setting_drop(w, HALATION_COLOR);
    recipe_setting_hold_number(w, HALATION_COLOR, 4);
    details_of(w);
    assert(!strcmp(detail_lines[6], line("Halation", "Medium, Scarlet", "", 0)));
    /* A size that is not Medium. */
    recipe_setting_hold(w, HALATION_SIZE, 2);
    details_of(w);
    assert(!strcmp(detail_lines[6], line("Halation", "Medium, Scarlet, Large", "", 0)));
    recipe_setting_drop(w, HALATION_SIZE);
    recipe_setting_drop(w, HALATION_COLOR);
    recipe_setting_drop(w, HALATION_COLOR_MORE);
    recipe_setting_hold(w, HALATION_COLOR, 0);
    recipe_details(header, w, detail_block);

    /* The name of an effect keeps its own characters. */
    HALF(record_at(1), GRKIT_RECORD_NAME + 2) = 0x4e2d;
    recipe_details(header, w, detail_block);
    volatile u16 *name = (volatile u16 *)(detail_item(detail_block, 0) + DETAIL_ITEM_VALUE / 4);
    assert(name[0] == 'P' && name[1] == 0x4e2d && name[2] == 'r');
    /* The levels reach +4 and -4: digits 4 and 5. */
    u32 edge[GRKIT_RECIPE_WORDS] = {0};
    edge[0] = RECIPE_USED | RECIPE_LOOK_EFFECT | code_of(0) << RECIPE_CODE_SHIFT;
    set_name(0, "Edge");
    edge[RECIPE_FN_WORD] = 4U * 4782969U + 5U * 43046721U;
    assert(details_of(edge) == 3 && !strcmp(detail_lines[1], line("Shading", "+4", "+4", parameter_icons[7])));
    assert(!strcmp(detail_lines[2], line("Clarity", "-4", "-4", parameter_icons[8])));
    /* An effect that is not installed: no icon. */
    w[0] = (w[0] & ~(RECIPE_CODE_MASK << RECIPE_CODE_SHIFT)) | ((code_of(1) + 1U) & RECIPE_CODE_MASK) << RECIPE_CODE_SHIFT;
    details_of(w);
    assert(!strcmp(detail_lines[0], line("Film Look", "Effect missing", "", 0)));

    /* A native type: its icon and English name, only its own levels, its
       tone with its word as the short value; the color temperature; a
       negative and a zero compensation. */
    memset(w, 0, sizeof w);
    w[0] = RECIPE_USED | RECIPE_LOOK_OFF;
    u32 own = NATIVE_LEVELS, other = NATIVE_LEVELS;
    for (u32 p = 0; p < NATIVE_LEVELS; ++p) {
        if (native_field(TYPE_MONOTONE, p) && own == NATIVE_LEVELS) own = p;
        if (!native_field(TYPE_MONOTONE, p) && other == NATIVE_LEVELS) other = p;
    }
    assert(own < NATIVE_LEVELS && other < NATIVE_LEVELS);
    u32 digits = 0;
    for (u32 p = NATIVE_LEVELS; p--;) digits = digits * 9U + (p == own ? 2U : p == other ? 3U : 0U);
    w[RECIPE_FN_WORD] = digits;
    w[RECIPE_NATIVE_WORD] = (TYPE_MONOTONE + 1U) << NATIVE_TYPE_SHIFT | 1U << NATIVE_TONE_SHIFT |
                            (MODE_TEMPERATURE + 1U) << NATIVE_MODE_SHIFT | 14U << NATIVE_BA_SHIFT | 14U << NATIVE_GM_SHIFT;
    w[RECIPE_EXTRA_WORD] = 270U;
    w[RECIPE_MODULE_WORD] = 29U << NATIVE_EV_SHIFT;
    n = details_of(w);
    static const u16 type_icons[NATIVE_TYPES] = {NATIVE_TYPE_ICONS};
    assert(n == 5 && !strcmp(detail_lines[0], line("Image Control", "Monotone", "", type_icons[TYPE_MONOTONE])));
    assert(!strcmp(detail_lines[1], line(detail_names[DETAIL_NAME_LEVEL(own)], "+2", "+2", parameter_icons[own])));
    assert(!strcmp(detail_lines[2], line("Toning", "Sepia", "Sepia", parameter_icons[native_tone(TYPE_MONOTONE)])));
    assert(!strcmp(detail_lines[3], line("White Balance", "5200K", "5200K", mode_icons[MODE_TEMPERATURE])));
    assert(!strcmp(detail_lines[4], line("Exposure Compensation", "-0.3 EV", "-0.3", NATIVE_DETAIL_COMPENSATION_ICON)));
    w[RECIPE_MODULE_WORD] = 31U << NATIVE_EV_SHIFT;
    n = details_of(w);
    assert(!strcmp(detail_lines[n - 1], line("Exposure Compensation", "0.0 EV", "0.0", NATIVE_DETAIL_COMPENSATION_ICON)));

    /* A recipe that keeps each setting has no item, and Film Look Off is
       one. */
    memset(w, 0, sizeof w);
    w[0] = RECIPE_USED;
    assert(details_of(w) == 0);
    w[0] |= RECIPE_LOOK_OFF;
    assert(details_of(w) == 1 && !strcmp(detail_lines[0], line("Film Look", "Off", "", 0)));
}
/* The abbreviation of a recipe name, which its tile in ADJ shows. */
static u32 abbreviation(const char *name)
{
    u16 units[64];
    u32 n = 0;
    for (; name[n]; ++n) units[n] = (u8)name[n];
    units[n] = 0;
    return recipe_abbreviation(units, 64);
}
static u32 packed(const char *text)
{
    u32 out = 0;
    for (u32 i = 0; text[i]; ++i) out |= (u32)(u8)text[i] << (8 * i);
    return out;
}
static void abbreviations_take_initials_and_numbers(void)
{
    assert(abbreviation("Street Neg") == packed("SN"));
    assert(abbreviation("CineStill 800T") == packed("C800"));
    assert(abbreviation("Bennet 800") == packed("B800"));
    assert(abbreviation("Portra 400") == packed("P400"));
    assert(abbreviation("Vision3 500T") == packed("V500"));
    assert(abbreviation("Negative Film 2") == packed("NF2"));
    assert(abbreviation("Kodachrome") == packed("KOD"));
    assert(abbreviation("warm portra") == packed("WP"));
    /* At most four characters, also within a number. */
    assert(abbreviation("A B C D E") == packed("ABCD"));
    assert(abbreviation("Tri-X 400 Push") == packed("TX40"));
    assert(abbreviation("12345") == packed("1234"));
    /* One letter: the first three letters and digits of the name. A letter
       with a number is not one letter. */
    assert(abbreviation("X-100") == packed("X100"));
    assert(abbreviation("Go") == packed("GO"));
    /* No letter or digit. */
    assert(abbreviation("--") == ' ' && abbreviation("") == ' ');
}

/* The View shows 14 items on a page; Up and Down turn the pages and stop
   at the first and the last. */
static void the_view_turns_its_pages(void)
{
    assert(detail_pages(0) == 1 && detail_pages(1) == 1 && detail_pages(14) == 1);
    assert(detail_pages(15) == 2 && detail_pages(16) == 2 && detail_pages(28) == 2);
    assert(detail_pages(29) == 3 && detail_pages(DETAIL_ITEMS_MAX) == 3);
    /* Street Neg: 16 items on two pages, 14 and 2. */
    assert(detail_page_items(0, 16) == 14 && detail_page_items(1, 16) == 2 && detail_page_items(2, 16) == 0);
    assert(detail_page_items(0, 3) == 3 && detail_page_items(1, 28) == 14 && detail_page_items(2, 29) == 1);
    assert(detail_page_turn(0, 16, 1) == 1);
    assert(detail_page_turn(1, 16, 1) == 1);
    assert(detail_page_turn(1, 16, 0) == 0);
    assert(detail_page_turn(0, 16, 0) == 0);
    /* One page does not turn. */
    assert(detail_page_turn(0, 14, 1) == 0 && detail_page_turn(0, 14, 0) == 0);
    /* Three pages. */
    assert(detail_page_turn(1, 30, 1) == 2 && detail_page_turn(2, 30, 1) == 2 && detail_page_turn(2, 30, 0) == 1);
    /* A page past the last, after the recipe lost items, goes to the last. */
    assert(detail_page_turn(5, 16, 0) == 1 && detail_page_turn(5, 16, 1) == 1);
}

/* The dispatcher of UserData Set for `dispatch_live`: the field of each
   setting of the native tables takes the stored value of its label. */
static u32 label_value(const char *const *labels, u32 count, const char *label)
{
    for (u32 v = 0; v < count; ++v)
        if (labels[v] && !strcmp(labels[v], label)) return v;
    assert(!"a label of the setting");
    return 0;
}
static void native_dispatch(const char *name, const char *label)
{
    char built[NATIVE_NAME_BYTES];
    if (!strcmp(name, NATIVE_ACTIVE_SET_SETTING)) {
        assert(label[0] == 'N' && label[1] == 'o' && label[2] >= '0' && label[2] < '0' + (int)NATIVE_SETS && !label[3]);
        native_record_bytes[NATIVE_ACTIVE_SET_FIELD] = (u8)(label[2] - '0');
        return;
    }
    if (!strcmp(name, NATIVE_MOVIE_ACTIVE_SET_SETTING)) {
        assert(label[0] == 'N' && label[1] == 'o' && label[2] >= '0' && label[2] < '0' + (int)NATIVE_SETS && !label[3]);
        native_record_bytes[NATIVE_MOVIE_ACTIVE_SET_FIELD] = (u8)(label[2] - '0');
        return;
    }
    if (!strcmp(name, NATIVE_TYPE_SETTING) || !strcmp(name, NATIVE_MOVIE_TYPE_SETTING)) {
        u32 t = label_value(native_type_labels, NATIVE_TYPES, label);
        assert(strcmp(name, NATIVE_MOVIE_TYPE_SETTING) || NATIVE_MOVIE_TYPES >> t & 1U);
        native_record_bytes[strcmp(name, NATIVE_TYPE_SETTING) ? NATIVE_MOVIE_TYPE_FIELD : NATIVE_TYPE_FIELD] = native_type_codes[t];
        return;
    }
    for (u32 movie = 0; movie < 2; ++movie)
        for (u32 t = 0; t < NATIVE_TYPES; ++t)
            for (u32 p = 0; p < NATIVE_PARAMETERS; ++p) {
                if (!native_ic_field(movie, t, p) || !native_type_labels[t]) continue;
                snprintf(built, sizeof built, "%s%s%s", (movie ? native_movie_prefixes : native_prefixes)[native_type_prefixes[t]],
                         native_type_labels[t], native_keys[p]);
                if (strcmp(built, name)) continue;
                native_record_bytes[native_ic_field(movie, t, p)] =
                    (u8)label_value(native_labels + native_label_starts[p], native_label_counts[p], label);
                return;
            }
    for (u32 movie = 0; movie < 2; ++movie) {
        const char *balance = movie ? NATIVE_MOVIE_WHITE_BALANCE_SETTING : NATIVE_WHITE_BALANCE_SETTING;
        u32 at = movie ? NATIVE_MOVIE_TEMPERATURE_FIELD : NATIVE_TEMPERATURE_FIELD;
        if (!strcmp(name, balance)) {
            u32 m = label_value(native_mode_labels, NATIVE_MODES, label);
            assert(!movie || NATIVE_MOVIE_MODES >> m & 1U);
            native_record_bytes[movie ? NATIVE_MOVIE_MODE_FIELD : NATIVE_MODE_FIELD] = (u8)native_mode_codes[m];
            return;
        }
        for (u32 m = 0; m < NATIVE_MODES; ++m)
            for (u32 gm = 0; gm < 2 && native_mode_shifts[m]; ++gm) {
                snprintf(built, sizeof built, "%s%sAdjust%s", balance, native_mode_labels[m], gm ? "GM" : "BA");
                if (strcmp(built, name)) continue;
                assert((movie ? native_movie_shift_fields : native_shift_fields)[2 * m + gm]);
                native_record_bytes[(movie ? native_movie_shift_fields : native_shift_fields)[2 * m + gm]] =
                    (u8)label_value(gm ? native_gm_labels : native_ba_labels, NATIVE_SHIFTS, label);
                return;
            }
        if (!strcmp(name, movie ? NATIVE_MOVIE_COLOR_TEMPERATURE_SETTING : NATIVE_COLOR_TEMPERATURE_SETTING)) {
            u32 kelvin = (u32)atoi(label);
            native_record_bytes[at] = (u8)kelvin;
            native_record_bytes[at + 1] = (u8)(kelvin >> 8);
            return;
        }
    }
    for (u32 c = 0; c < NATIVE_CORRECTIONS; ++c)
        if (!strcmp(name, native_correction_names[c])) {
            native_record_bytes[native_correction_fields[c]] =
                (u8)label_value(native_correction_labels[c], native_correction_counts[c], label);
            return;
        }
    if (!strcmp(name, NATIVE_EXPOSURE_SETTING) || !strcmp(name, NATIVE_ISO_UPPER_SETTING)) {
        float f = strtof(label, 0);
        u32 bits;
        memcpy(&bits, &f, 4);
        set_float(!strcmp(name, NATIVE_EXPOSURE_SETTING) ? NATIVE_EXPOSURE_FIELD : NATIVE_ISO_UPPER_FIELD, bits);
        return;
    }
    if (!strcmp(name, NATIVE_METERING_SETTING)) {
        native_record_bytes[NATIVE_METERING_FIELD] =
            (u8)label_value(native_metering_labels, NATIVE_COUNT(native_metering_labels), label);
        return;
    }
    assert(!strcmp(name, NATIVE_ND_SETTING));
    native_record_bytes[NATIVE_ND_FIELD] = (u8)label_value(native_nd_labels, NATIVE_COUNT(native_nd_labels), label);
}

/* The camera of the preview tests: Film Look Off, the main set Standard,
   AWB without shifts, +1/3 at ISO 6400, Multi, ND Off; the dispatcher
   stores each set. The settings record as it was then is `preview_base`. */
#define TYPE_NEGATIVE 6U
#define MODE_SHADE 5U
static u8 preview_base[sizeof native_record_bytes];
static void preview_camera(void)
{
    reset();
    settings_present = 1;
    dispatch_live = 1;
    header[GRKIT_HOST_SERVICES / 4] = TEST_SERVICES;
    select_effect(TEST_COUNT);
    native_record_bytes[NATIVE_TYPE_FIELD] = native_type_codes[TYPE_STANDARD];
    native_record_bytes[NATIVE_MOVIE_TYPE_FIELD] = native_type_codes[TYPE_STANDARD];
    for (u32 t = 0; t < NATIVE_TYPES; ++t)
        for (u32 p = 0; p < NATIVE_LEVELS; ++p)
            for (u32 movie = 0; movie < 2; ++movie)
                if (native_ic_field(movie, t, p)) native_record_bytes[native_ic_field(movie, t, p)] = 4;
    native_record_bytes[NATIVE_MODE_FIELD] = (u8)native_mode_codes[0];
    native_record_bytes[NATIVE_MOVIE_MODE_FIELD] = (u8)native_mode_codes[0];
    for (u32 m = 0; m < NATIVE_MODES; ++m)
        if (native_mode_shifts[m]) {
            native_record_bytes[native_shift_fields[2 * m]] = 14;
            native_record_bytes[native_shift_fields[2 * m + 1]] = 14;
            if (!native_movie_shift_fields[2 * m]) continue;
            native_record_bytes[native_movie_shift_fields[2 * m]] = 14;
            native_record_bytes[native_movie_shift_fields[2 * m + 1]] = 14;
        }
    native_record_bytes[NATIVE_TEMPERATURE_FIELD] = 5500 & 0xff;
    native_record_bytes[NATIVE_TEMPERATURE_FIELD + 1] = 5500 >> 8;
    native_record_bytes[NATIVE_MOVIE_TEMPERATURE_FIELD] = 5500 & 0xff;
    native_record_bytes[NATIVE_MOVIE_TEMPERATURE_FIELD + 1] = 5500 >> 8;
    set_float(NATIVE_EXPOSURE_STEP_FIELD, F_THIRD);
    set_float(NATIVE_ISO_STEP_FIELD, F_THIRD);
    exposure_camera(F_THIRD, F_SV_6400, F_SV_125, 0, 2);
    memcpy(preview_base, native_record_bytes, sizeof preview_base);
}
/* The recipes of the preview tests, saved on that camera:
   0 Negative Film +2 saturation, Daylight A3 M2, Highlight Correction Off,
     -2/3, Spot;
   1 effect 1 with saturation +3 and Shade;
   2 effect 1 with saturation -3 and clarity +2 (stored 6 and 2);
   3 Film Look Off with Standard, the camera as it is. */
static void preview_recipes(void)
{
    native_record_bytes[NATIVE_TYPE_FIELD] = native_type_codes[TYPE_NEGATIVE];
    native_record_bytes[native_field(TYPE_NEGATIVE, NATIVE_PARAMETER_SATURATION)] = 6;
    native_record_bytes[NATIVE_MODE_FIELD] = (u8)native_mode_codes[MODE_DAYLIGHT];
    native_record_bytes[native_shift_fields[2 * MODE_DAYLIGHT]] = 17;
    native_record_bytes[native_shift_fields[2 * MODE_DAYLIGHT + 1]] = 16;
    native_record_bytes[native_correction_fields[0]] = (u8)(native_correction_counts[0] - 1U);
    exposure_camera(F_MINUS_TWO_THIRDS, F_SV_6400, F_SV_125, 2, 2);
    assert(recipe_save(header) == 0);
    memcpy(native_record_bytes, preview_base, sizeof preview_base);
    select_effect(1); set_fn(1, 0, 3);
    native_record_bytes[NATIVE_MODE_FIELD] = (u8)native_mode_codes[MODE_SHADE];
    assert(recipe_save(header) == 1);
    memcpy(native_record_bytes, preview_base, sizeof preview_base);
    set_fn(1, 0, 6); set_fn(1, 8, 2);
    assert(recipe_save(header) == 2);
    set_fn(1, 0, 0); set_fn(1, 8, 0);
    select_effect(TEST_COUNT);
    assert(recipe_save(header) == 3);
    native_call_count = 0;
}
/* Whether a UserData Set wrote parameter p of type t with `label`. */
static int called_parameter(u32 t, u32 p, const char *label)
{
    char call[96];
    snprintf(call, sizeof call, "%s%s%s=%s", native_prefixes[native_type_prefixes[t]], native_type_labels[t], native_keys[p], label);
    return called(call);
}
static int called_movie_parameter(u32 t, u32 p, const char *label)
{
    char call[96];
    snprintf(call, sizeof call, "%s%s%s=%s", native_movie_prefixes[native_type_prefixes[t]], native_type_labels[t], native_keys[p], label);
    return called(call);
}
static int same_as_base(void) { return !memcmp(native_record_bytes, preview_base, sizeof preview_base); }
static u32 preview_fn_byte(u32 i) { return header[GRKIT_HOST_PREVIEW_FN_BYTES / 4 + i / 4] >> (8 * (i % 4)) & 0xffU; }

/* The copy of the preview holds each native field of the build, in each
   set; a sized native grain has a size field. */
static void preview_copy_holds_each_field(void)
{
    for (u32 t = 0; t < NATIVE_TYPES; ++t)
        for (u32 p = 0; p < NATIVE_PARAMETERS; ++p)
            if (native_field(t, p))
                assert(native_field(t, p) + (NATIVE_SETS - 1) * native_parameter_strides[t * NATIVE_PARAMETERS + p] < PREVIEW_IMAGE_BYTES);
    for (u32 t = 0; t < NATIVE_TYPES; ++t)
        if (native_field(t, NATIVE_PARAMETER_PARTICLE) && native_grain_sized(t))
            assert(native_field(t, NATIVE_PARAMETER_PARTICLESIZE));
    assert(NATIVE_TYPE_FIELD + (NATIVE_SETS - 1) * NATIVE_TYPE_SET_STRIDE < PREVIEW_IMAGE_BYTES);
    assert(NATIVE_ACTIVE_SET_FIELD < PREVIEW_IMAGE_BYTES && NATIVE_MODE_FIELD < PREVIEW_IMAGE_BYTES);
    assert(NATIVE_TEMPERATURE_FIELD + 2 <= PREVIEW_IMAGE_BYTES);
    assert(NATIVE_MOVIE_MODE_FIELD < PREVIEW_IMAGE_BYTES && NATIVE_MOVIE_TEMPERATURE_FIELD + 2 <= PREVIEW_IMAGE_BYTES);
    for (u32 i = 0; i < 2 * NATIVE_MODES; ++i)
        assert(native_shift_fields[i] < PREVIEW_IMAGE_BYTES && native_movie_shift_fields[i] < PREVIEW_IMAGE_BYTES);
    for (u32 c = 0; c < NATIVE_CORRECTIONS; ++c) assert(native_correction_fields[c] < PREVIEW_IMAGE_BYTES);
    assert(NATIVE_EXPOSURE_FIELD + 4 <= PREVIEW_IMAGE_BYTES && NATIVE_EXPOSURE_STEP_FIELD + 4 <= PREVIEW_IMAGE_BYTES);
    assert(NATIVE_ISO_UPPER_FIELD + 4 <= PREVIEW_IMAGE_BYTES && NATIVE_ISO_LOWER_FIELD + 4 <= PREVIEW_IMAGE_BYTES);
    assert(NATIVE_ISO_STEP_FIELD + 4 <= PREVIEW_IMAGE_BYTES);
    assert(NATIVE_METERING_FIELD < PREVIEW_IMAGE_BYTES && NATIVE_ND_FIELD < PREVIEW_IMAGE_BYTES);
}

/* The preview writes the native settings of the recipe under the cursor,
   only those that differ, shows its look in the live view only, and writes
   back each field that it changed when it ends. Meanwhile a capture reads
   the settings from before it. */
static void preview_shows_and_restores(void)
{
    preview_camera();
    preview_recipes();
    /* Recipe 3 is the camera as it is. */
    assert(recipe_current(header) == 3);
    const u32 built0 = header[GRKIT_HOST_PARAMETER_CHANGES / 4], state = changes();
    recipe_preview_show(header, 0);
    assert(recipe_preview_on(header) && recipe_preview_shows(header, 0));
    assert(header[GRKIT_HOST_RECIPE_PREVIEW / 4] == TEST_SERVICES + SERVICES_PREVIEW + PREVIEW_IMAGE);
    assert(called("StillImageControlNo0=NegativeFilm"));
    assert(called_parameter(TYPE_NEGATIVE, NATIVE_PARAMETER_SATURATION, "P2"));
    assert(called("StillWhiteBalance=Daylight") && called("StillWhiteBalanceDaylightAdjustBA=A3"));
    assert(called("StillWhiteBalanceDaylightAdjustGM=M2"));
    assert(called("CommonXv=-0.6666666666") && called("StillAeMode=Spot"));
    /* Only what differs: the other levels, the ISO limit, and ND stay. */
    assert(!called_parameter(TYPE_NEGATIVE, NATIVE_PARAMETER_CONTRAST, "OFF"));
    assert(!called("StillSvAutoUpper=11.0000000000") && !called("StillNdFilter=Off"));
    assert(!called("StillActiveImageControlSet=No0"));
    /* Film Look Off in the live view. */
    assert(header[GRKIT_HOST_PREVIEW / 4] == 1 && !header[GRKIT_HOST_PREVIEW_FN / 4]);
    /* The current settings are those from before: recipe 3 still matches,
       recipe 0 does not, and no saved setting changed. */
    assert(recipe_current(header) == 3 && !recipe_matches(header, 0));
    assert(changes() == state && header[GRKIT_HOST_ACTIVE / 4] == 0);
    /* The same recipe again writes nothing. */
    u32 calls = native_call_count;
    recipe_preview_show(header, 0);
    assert(native_call_count == calls);

    /* Recipe 1 holds no type: Standard and the levels of Negative Film
       come back, then Shade and the exposure of the camera. The effect
       shows with the Fn adjustments of the recipe, not of its record. */
    native_call_count = 0;
    recipe_preview_show(header, 1);
    assert(called("StillImageControlNo0=Standard"));
    assert(called_parameter(TYPE_NEGATIVE, NATIVE_PARAMETER_SATURATION, "OFF"));
    assert(called("StillWhiteBalance=Shade"));
    assert(called("StillWhiteBalanceDaylightAdjustBA=NORMAL") && called("StillWhiteBalanceDaylightAdjustGM=NORMAL"));
    assert(called("CommonXv=0.3333333333") && called("StillAeMode=Multi"));
    assert(!called("StillWhiteBalanceShadeAdjustBA=NORMAL"));
    assert(called("MovieWhiteBalance=Shade"));
    native_record_bytes[NATIVE_MODE_FIELD] = preview_base[NATIVE_MODE_FIELD];
    native_record_bytes[NATIVE_MOVIE_MODE_FIELD] = preview_base[NATIVE_MOVIE_MODE_FIELD];
    assert(same_as_base());
    native_record_bytes[NATIVE_MODE_FIELD] = (u8)native_mode_codes[MODE_SHADE];
    native_record_bytes[NATIVE_MOVIE_MODE_FIELD] = (u8)native_mode_codes[MODE_SHADE];
    assert(header[GRKIT_HOST_PREVIEW / 4] == record_at(1) && header[GRKIT_HOST_PREVIEW_FN / 4] == record_at(1));
    assert(preview_fn_byte(0) == 3 && preview_fn_byte(8) == 0 && fn_of(1, 0) == 0);
    assert(header[GRKIT_HOST_PARAMETER_CHANGES / 4] != built0);

    /* Recipe 2 has the same effect with other adjustments: the live view
       builds again with them. */
    u32 built = header[GRKIT_HOST_PARAMETER_CHANGES / 4];
    native_call_count = 0;
    recipe_preview_show(header, 2);
    assert(header[GRKIT_HOST_PREVIEW / 4] == record_at(1) && header[GRKIT_HOST_PREVIEW_FN / 4] == record_at(1));
    assert(preview_fn_byte(0) == 6 && preview_fn_byte(8) == 2 && fn_of(1, 0) == 0 && fn_of(1, 8) == 0);
    assert(header[GRKIT_HOST_PARAMETER_CHANGES / 4] != built);
    assert(native_call_count == 2 && !strncmp(native_calls[0], "StillWhiteBalance=", 18) &&
           !strncmp(native_calls[1], "MovieWhiteBalance=", 18));
    assert(same_as_base());

    /* The end writes back what the preview changed, and the live view takes
       the committed look again. */
    recipe_preview_show(header, 0);
    built = header[GRKIT_HOST_PARAMETER_CHANGES / 4];
    recipe_preview_show(header, RECIPE_NONE);
    assert(same_as_base() && !recipe_preview_on(header));
    assert(!header[GRKIT_HOST_PREVIEW / 4] && !header[GRKIT_HOST_PREVIEW_FN / 4] && !header[GRKIT_HOST_RECIPE_PREVIEW / 4]);
    assert(changes() == state && recipe_current(header) == 3);
    /* An end without a preview writes nothing. */
    native_call_count = 0;
    recipe_preview_show(header, RECIPE_NONE);
    assert(!native_call_count && header[GRKIT_HOST_PARAMETER_CHANGES / 4] == built);
}

/* A field that the camera changed during the preview, as the settings of
   another position of the mode dial, stays at the end. A Custom set that
   was active is active again. */
static void preview_keeps_what_the_camera_changed(void)
{
    preview_camera();
    preview_recipes();
    native_record_bytes[NATIVE_ACTIVE_SET_FIELD] = 1;
    preview_base[NATIVE_ACTIVE_SET_FIELD] = 1;
    recipe_preview_show(header, 0);
    assert(called("StillActiveImageControlSet=No0"));
    native_record_bytes[NATIVE_MODE_FIELD] = (u8)native_mode_codes[MODE_SHADE];
    native_call_count = 0;
    recipe_preview_show(header, RECIPE_NONE);
    assert(called("StillActiveImageControlSet=No1"));
    assert(!called("StillWhiteBalance=Auto") && !called("StillWhiteBalance=AutoStandard"));
    assert(native_record_bytes[NATIVE_MODE_FIELD] == native_mode_codes[MODE_SHADE]);
    native_record_bytes[NATIVE_MODE_FIELD] = preview_base[NATIVE_MODE_FIELD];
    assert(same_as_base());
}

/* OK on the recipe of the preview applies it from the settings before the
   preview: the native settings stay as the preview wrote them, the undo
   step holds those before, and undo writes them back. After a preview of
   another recipe, that preview ends first. */
static void preview_commits_with_the_undo_step_before_it(void)
{
    u8 applied[sizeof native_record_bytes];
    preview_camera();
    preview_recipes();
    assert(recipe_apply(header, 0) == RECIPE_READY);
    memcpy(applied, native_record_bytes, sizeof applied);
    for (u32 from = 0; from < 2; ++from) {
        preview_camera();
        preview_recipes();
        recipe_preview_show(header, from);
        /* runtime/recipe_page.h: recipe_ok. */
        if (!recipe_preview_shows(header, 0)) recipe_preview_show(header, RECIPE_NONE);
        assert(recipe_apply(header, 0) == RECIPE_READY);
        recipe_preview_drop(header);
        assert(!memcmp(native_record_bytes, applied, sizeof applied));
        assert(!recipe_preview_on(header) && !header[GRKIT_HOST_RECIPE_PREVIEW / 4] && !header[GRKIT_HOST_PREVIEW / 4]);
        assert(recipe_undo_count(header) == 1 && recipe_current(header) == 0);
        /* The undo step is the camera as it was: recipe 3. */
        for (u32 k = RECIPE_FN_WORD; k <= RECIPE_EXTRA_WORD; ++k)
            assert(recipe_at(header, GRKIT_RECIPE_SLOTS)[k] == recipe_at(header, 3)[k]);
        assert(!((recipe_at(header, GRKIT_RECIPE_SLOTS)[RECIPE_MODULE_WORD] ^ recipe_at(header, 3)[RECIPE_MODULE_WORD]) &
                 NATIVE_EXPOSURE_BITS));
        /* Undo writes back each field that the apply wrote, as it was
           before the preview: also the levels of Negative Film and the
           shifts of Daylight, which no setting before used. */
        recipe_undo(header);
        assert(recipe_current(header) == 3);
        assert(same_as_base());
    }
}

/* The camera of the undo tests: that of the preview tests, with Custom set
   1 active, which holds Positive Film with contrast -1, and ColorTemp1 at
   6500 K without shifts saved as recipe 4. */
static void undo_camera(void)
{
    preview_camera();
    preview_recipes();
    native_record_bytes[NATIVE_MODE_FIELD] = (u8)native_mode_codes[MODE_TEMPERATURE];
    native_record_bytes[NATIVE_TEMPERATURE_FIELD] = 6500 & 0xff;
    native_record_bytes[NATIVE_TEMPERATURE_FIELD + 1] = 6500 >> 8;
    assert(recipe_save(header) == 4);
    assert(NATIVE_MODE(recipe_at(header, 4)[RECIPE_NATIVE_WORD]) == MODE_TEMPERATURE + 1);
    memcpy(native_record_bytes, preview_base, sizeof preview_base);
    native_record_bytes[NATIVE_ACTIVE_SET_FIELD] = 1;
    native_record_bytes[NATIVE_TYPE_FIELD + NATIVE_TYPE_SET_STRIDE] = native_type_codes[TYPE_POSITIVE];
    set_parameter(1, TYPE_POSITIVE, NATIVE_PARAMETER_CONTRAST, 3);
    memcpy(preview_base, native_record_bytes, sizeof preview_base);
    native_call_count = 0;
}

/* With a Custom set active, apply selects the main set and writes the
   recipe there. Undo gives each byte of the settings record back: the main
   set, the levels of the recipe type, the shifts of the recipe mode, the
   color temperature, and the Custom set, which becomes active last. */
static void undo_restores_the_settings_record(void)
{
    u8 after_first[sizeof native_record_bytes];
    undo_camera();
    assert(recipe_current(header) == RECIPE_NONE);
    assert(recipe_apply(header, 0) == RECIPE_READY);
    assert(native_record_bytes[NATIVE_ACTIVE_SET_FIELD] == 0);
    assert(native_record_bytes[NATIVE_TYPE_FIELD] == native_type_codes[TYPE_NEGATIVE]);
    memcpy(after_first, native_record_bytes, sizeof after_first);
    assert(recipe_apply(header, 4) == RECIPE_READY);
    assert(HALF(TEST_NATIVE, NATIVE_TEMPERATURE_FIELD) == 6500);
    assert(recipe_undo_count(header) == 2);
    /* The second undo step: the temperature and the shifts of ColorTemp1. */
    recipe_undo(header);
    assert(!memcmp(native_record_bytes, after_first, sizeof after_first));
    native_call_count = 0;
    recipe_undo(header);
    assert(same_as_base() && !recipe_undo_count(header));
    assert(!strcmp(native_calls[native_call_count - 1], "StillActiveImageControlSet=No1"));
    assert(called("StillImageControlNo0=Standard"));
    assert(called_parameter(TYPE_NEGATIVE, NATIVE_PARAMETER_SATURATION, "OFF"));
    assert(called("StillWhiteBalanceDaylightAdjustBA=NORMAL") && called("StillWhiteBalanceDaylightAdjustGM=NORMAL"));
    assert(called("CommonXv=0.3333333333"));
    /* What the apply did not write stays as it is: the Custom set. */
    assert(!called_parameter(TYPE_POSITIVE, NATIVE_PARAMETER_CONTRAST, "M1"));

    /* The oldest steps go, with what they kept: undo after more applies
       than steps gives back the settings before the newest steps. */
    undo_camera();
    for (u32 i = 0; i < GRKIT_RECIPE_UNDO + 2U; ++i) {
        if (i == 2) memcpy(after_first, native_record_bytes, sizeof after_first);
        native_call_count = 0;
        assert(recipe_apply(header, i & 1U ? 4 : 0) == RECIPE_READY);
    }
    while (recipe_undo_count(header)) {
        native_call_count = 0;
        recipe_undo(header);
    }
    assert(!memcmp(native_record_bytes, after_first, sizeof after_first));

    /* A field that changed after the apply goes back too. */
    undo_camera();
    assert(recipe_apply(header, 0) == RECIPE_READY);
    native_record_bytes[native_shift_fields[2 * MODE_DAYLIGHT]] = 20;
    recipe_undo(header);
    assert(same_as_base());

    /* The Auto ISO limit goes back as its float, in its exact text. */
    undo_camera();
    set_float(NATIVE_ISO_UPPER_FIELD, F_SV_125);
    memcpy(preview_base, native_record_bytes, sizeof preview_base);
    assert(recipe_apply(header, 0) == RECIPE_READY);
    assert(called("StillSvAutoUpper=11.0000000000"));
    native_call_count = 0;
    recipe_undo(header);
    assert(called("StillSvAutoUpper=5.333333492279052734375") && same_as_base());

    /* Without the services block, a step keeps nothing, and undo writes the
       look of the step: the type of the Custom set goes to the main set. */
    undo_camera();
    header[GRKIT_HOST_SERVICES / 4] = 0;
    assert(recipe_apply(header, 0) == RECIPE_READY);
    recipe_undo(header);
    assert(native_record_bytes[NATIVE_ACTIVE_SET_FIELD] == 0);
    assert(native_record_bytes[NATIVE_TYPE_FIELD] == native_type_codes[TYPE_POSITIVE]);
}

/* An apply that changes nothing takes no undo step: after an update of the
   recipe and another apply of it, one undo gives the settings from before
   the first apply back. A setting that an apply changes takes a step, also
   one that does not decide the match. */
static void an_apply_without_a_change_takes_no_step(void)
{
    undo_camera();
    assert(recipe_apply(header, 0) == RECIPE_READY && recipe_undo_count(header) == 1);
    native_call_count = 0;
    set_grain(2, 1);
    recipe_update(header, 0);
    assert(recipe_apply(header, 0) == RECIPE_READY && recipe_undo_count(header) == 1);
    native_call_count = 0;
    /* The same during its preview, which starts from these settings. */
    recipe_preview_show(header, 0);
    assert(recipe_apply(header, 0) == RECIPE_READY && recipe_undo_count(header) == 1);
    recipe_preview_drop(header);
    native_call_count = 0;
    /* Another type, which movies have too: the apply gives it to movies, and
       that alone is no step. */
    native_record_bytes[NATIVE_TYPE_FIELD] = native_type_codes[TYPE_POSITIVE];
    recipe_update(header, 0);
    assert(recipe_apply(header, 0) == RECIPE_READY && recipe_undo_count(header) == 1);
    assert(native_record_bytes[NATIVE_MOVIE_TYPE_FIELD] == native_type_codes[TYPE_POSITIVE]);
    native_call_count = 0;
    /* In movie mode it is a step. */
    native_record_bytes[NATIVE_MOVIE_TYPE_FIELD] = native_type_codes[TYPE_STANDARD];
    header[GRKIT_HOST_MENU_MOVIE / 4] = 1;
    assert(recipe_apply(header, 0) == RECIPE_READY && recipe_undo_count(header) == 2);
    recipe_undo(header);
    assert(native_record_bytes[NATIVE_MOVIE_TYPE_FIELD] == native_type_codes[TYPE_STANDARD]);
    header[GRKIT_HOST_MENU_MOVIE / 4] = 0;
    native_call_count = 0;
    /* A Custom set that the apply changes. */
    native_record_bytes[NATIVE_ACTIVE_SET_FIELD] = 1;
    assert(recipe_apply(header, 0) == RECIPE_READY && recipe_undo_count(header) == 2);
    recipe_undo(header);
    assert(native_record_bytes[NATIVE_ACTIVE_SET_FIELD] == 1);
    native_call_count = 0;
    native_record_bytes[NATIVE_ACTIVE_SET_FIELD] = 0;
    recipe_undo(header);
    assert(!recipe_undo_count(header) && recipe_current(header) == RECIPE_NONE);

    /* The adjustments of the effect. */
    reset();
    header[GRKIT_HOST_SERVICES / 4] = TEST_SERVICES;
    select_effect(1); set_fn(1, 2, 5);
    assert(recipe_save(header) == 0);
    select_effect(0);
    assert(recipe_apply(header, 0) == RECIPE_READY && recipe_undo_count(header) == 1);
    set_fn(1, 2, 6);
    recipe_update(header, 0);
    assert(recipe_apply(header, 0) == RECIPE_READY && recipe_undo_count(header) == 1);
    set_fn(1, 2, 4);
    assert(recipe_apply(header, 0) == RECIPE_READY && recipe_undo_count(header) == 2);
    recipe_undo(header);
    assert(fn_of(1, 2) == 4 && header[GRKIT_HOST_ACTIVE / 4] == record_at(1));
    recipe_undo(header);
    assert(header[GRKIT_HOST_ACTIVE / 4] == record_at(0));
}

/* Movies take the type of a recipe and its parameters where they have
   them: Negative Film without Clarity, and no Soft Monotone. They take its
   white balance too. Undo gives their Image Control and their white
   balance back. */
static void movies_take_the_native_type(void)
{
    const u32 soft = 3U;
    preview_camera();
    preview_recipes();
    native_record_bytes[NATIVE_MOVIE_ACTIVE_SET_FIELD] = 1;
    memcpy(preview_base, native_record_bytes, sizeof preview_base);
    assert(recipe_apply(header, 0) == RECIPE_READY);
    assert(native_record_bytes[NATIVE_MOVIE_ACTIVE_SET_FIELD] == 0);
    assert(native_record_bytes[NATIVE_MOVIE_TYPE_FIELD] == native_type_codes[TYPE_NEGATIVE]);
    assert(called_movie_parameter(TYPE_NEGATIVE, NATIVE_PARAMETER_SATURATION, "P2"));
    assert(called_parameter(TYPE_NEGATIVE, NATIVE_PARAMETER_CLARITYCONTROL, "OFF"));
    assert(!called_movie_parameter(TYPE_NEGATIVE, NATIVE_PARAMETER_CLARITYCONTROL, "OFF"));
    assert(native_record_bytes[NATIVE_MOVIE_MODE_FIELD] == native_mode_codes[MODE_DAYLIGHT]);
    assert(native_record_bytes[native_movie_shift_fields[2 * MODE_DAYLIGHT]] == 17);
    assert(native_record_bytes[native_movie_shift_fields[2 * MODE_DAYLIGHT + 1]] == 16);
    native_call_count = 0;
    recipe_undo(header);
    assert(same_as_base() && called("MovieActiveImageControlSet=No1"));

    assert(!(NATIVE_MOVIE_TYPES >> soft & 1U) && native_field(soft, NATIVE_PARAMETER_CONTRAST));
    native_record_bytes[NATIVE_TYPE_FIELD] = native_type_codes[soft];
    assert(recipe_save(header) == 4);
    memcpy(native_record_bytes, preview_base, sizeof preview_base);
    native_call_count = 0;
    assert(recipe_apply(header, 4) == RECIPE_READY);
    assert(native_record_bytes[NATIVE_TYPE_FIELD] == native_type_codes[soft]);
    for (u32 i = 0; i < native_call_count; ++i)
        assert(!strstr(native_calls[i], "Movie") || !strncmp(native_calls[i], NATIVE_MOVIE_WHITE_BALANCE_SETTING, 17));
}

/* A user mode gives movies the type and the parameters of still pictures
   from their active set, and their white balance; a second follow writes
   nothing. */
static void movies_follow_the_still_type(void)
{
    preview_camera();
    native_record_bytes[NATIVE_ACTIVE_SET_FIELD] = 1;
    native_record_bytes[NATIVE_TYPE_FIELD + NATIVE_TYPE_SET_STRIDE] = native_type_codes[TYPE_NEGATIVE];
    set_parameter(1, TYPE_NEGATIVE, NATIVE_PARAMETER_CONTRAST, 6);
    native_record_bytes[NATIVE_MOVIE_ACTIVE_SET_FIELD] = 2;
    native_record_bytes[NATIVE_MODE_FIELD] = (u8)native_mode_codes[MODE_SHADE];
    native_record_bytes[native_shift_fields[2 * MODE_SHADE]] = 3;
    native_call_count = 0;
    (void)native_movie_follow(0, 0, 0);
    assert(native_record_bytes[NATIVE_MOVIE_MODE_FIELD] == native_mode_codes[MODE_SHADE]);
    assert(native_record_bytes[native_movie_shift_fields[2 * MODE_SHADE]] == 3);
    assert(native_record_bytes[NATIVE_MOVIE_ACTIVE_SET_FIELD] == 0);
    assert(native_record_bytes[NATIVE_MOVIE_TYPE_FIELD] == native_type_codes[TYPE_NEGATIVE]);
    assert(native_record_bytes[native_ic_field(1, TYPE_NEGATIVE, NATIVE_PARAMETER_CONTRAST)] == 6);
    for (u32 i = 0; i < native_call_count; ++i) assert(!strncmp(native_calls[i], "Movie", 5) || !strncmp(native_calls[i], "AfterReleaseMovie", 17));
    native_call_count = 0;
    (void)native_movie_follow(0, 0, 0);
    assert(!native_call_count);
}

/* A follow with a place to keep gives movies back what they had: after a
   second follow too, which starts from the first values. A follow that
   changes nothing reports no difference. */
static void movies_get_back_what_they_had(void)
{
    volatile u32 words[GRKIT_RECIPE_WORDS] = {0}, kept[1 + UNDO_KEPT_MAX] = {0};
    u32 image = TEST_SERVICES + SERVICES_PREVIEW + PREVIEW_IMAGE;
    u8 before[sizeof native_record_bytes];
    preview_camera();
    native_record_bytes[NATIVE_MOVIE_ACTIVE_SET_FIELD] = 2;
    native_record_bytes[NATIVE_MOVIE_MODE_FIELD] = (u8)native_mode_codes[MODE_SHADE];
    native_record_bytes[native_movie_shift_fields[2 * MODE_SHADE]] = 5;
    memcpy(before, native_record_bytes, sizeof before);
    /* The first user mode: Negative with a contrast, and Daylight. */
    native_record_bytes[NATIVE_TYPE_FIELD] = native_type_codes[TYPE_NEGATIVE];
    set_parameter(0, TYPE_NEGATIVE, NATIVE_PARAMETER_CONTRAST, 6);
    native_record_bytes[NATIVE_MODE_FIELD] = (u8)native_mode_codes[MODE_DAYLIGHT];
    native_record_bytes[native_shift_fields[2 * MODE_DAYLIGHT]] = 3;
    assert(native_movie_follow(words, kept, image) && kept[0] > 1);
    assert(native_record_bytes[NATIVE_MOVIE_TYPE_FIELD] == native_type_codes[TYPE_NEGATIVE]);
    assert(native_record_bytes[NATIVE_MOVIE_MODE_FIELD] == native_mode_codes[MODE_DAYLIGHT]);
    assert(native_record_bytes[native_movie_shift_fields[2 * MODE_DAYLIGHT]] == 3);
    /* The second user mode: Shade. The Daylight shift goes back. */
    native_record_bytes[NATIVE_MODE_FIELD] = (u8)native_mode_codes[MODE_SHADE];
    native_record_bytes[native_shift_fields[2 * MODE_SHADE]] = 9;
    assert(native_movie_follow(words, kept, image));
    assert(native_record_bytes[NATIVE_MOVIE_MODE_FIELD] == native_mode_codes[MODE_SHADE]);
    assert(native_record_bytes[native_movie_shift_fields[2 * MODE_SHADE]] == 9);
    assert(native_record_bytes[native_movie_shift_fields[2 * MODE_DAYLIGHT]] ==
           before[native_movie_shift_fields[2 * MODE_DAYLIGHT]]);
    native_movie_restore(words, kept, image);
    assert(!kept[0]);
    for (u32 at = 0; at < PREVIEW_IMAGE_BYTES; ++at) {
        if (at == NATIVE_TYPE_FIELD || at == NATIVE_MODE_FIELD || at == native_shift_fields[2 * MODE_DAYLIGHT] ||
            at == native_shift_fields[2 * MODE_SHADE] || at == native_field(TYPE_NEGATIVE, NATIVE_PARAMETER_CONTRAST))
            continue;
        assert(native_record_bytes[at] == before[at]);
    }
    /* Movies that hold the values of the user mode already. */
    (void)native_movie_follow(0, 0, 0);
    assert(!native_movie_follow(words, kept, image));
    native_call_count = 0;
    native_movie_restore(words, kept, image);
    assert(!native_call_count);
}

/* The exposure compensation goes through the setter of the EV buttons,
   which keeps it within the limits of the camera; undo gives back the
   float as it was. */
static void exposure_keeps_the_limits_of_the_camera(void)
{
    const float five = 5.0f, odd = 0.3f;
    u32 bits;
    undo_camera();
    memcpy(&bits, &five, 4);
    set_float(NATIVE_EXPOSURE_FIELD, bits);
    assert(recipe_save(header) == 5);
    assert(NATIVE_EV(recipe_at(header, 5)[RECIPE_MODULE_WORD]) == (u32)NATIVE_EV_ZERO + 30U);
    memcpy(&bits, &odd, 4);
    set_float(NATIVE_EXPOSURE_FIELD, bits);
    ev_min = -12;
    ev_max = 12;
    native_call_count = 0;
    assert(recipe_apply(header, 5) == RECIPE_READY);
    assert(called("CommonXv=5.0000000000"));
    float now;
    memcpy(&now, native_record_bytes + NATIVE_EXPOSURE_FIELD, 4);
    assert(now == 2.0f);
    native_call_count = 0;
    recipe_undo(header);
    assert(called("CommonXv=0.300000012"));
    memcpy(&now, native_record_bytes + NATIVE_EXPOSURE_FIELD, 4);
    assert(now == odd);
    ev_min = -30;
    ev_max = 30;
}

/* The text of a float gives the float again. */
static void float_texts_parse_to_their_float(void)
{
    char text[NATIVE_FLOAT_TEXT];
    /* The Auto ISO limits: Sv 5 (ISO 100) to Sv 16 (ISO 102400) and above,
       in third stops. */
    const float values[] = {0.0f, -0.0f, 1.0f, 5.0f, 16.0f / 3.0f, 11.0f, 34.0f / 3.0f, 16.0f, 52.0f / 3.0f,
                            -2.75f, 1048575.9f};
    for (u32 i = 0; i < sizeof values / sizeof values[0]; ++i) {
        u32 bits;
        memcpy(&bits, &values[i], 4);
        assert(native_float_text(text, bits));
        assert(strlen(text) < NATIVE_FLOAT_TEXT && strtof(text, 0) == values[i]);
    }
    assert(native_float_text(text, 0x40aaaaabU) && !strcmp(text, "5.333333492279052734375"));
    const float out[] = {1048576.0f, 0.5f, -1e-10f};
    for (u32 i = 0; i < 3; ++i) {
        u32 bits;
        memcpy(&bits, &out[i], 4);
        assert(!native_float_text(text, bits));
    }
}

/* A recipe that cannot apply has no preview. Without a settings record,
   the preview shows only the look. */
static void preview_needs_a_recipe_that_applies(void)
{
    preview_camera();
    preview_recipes();
    set_id(1, "effect-x");
    recipe_preview_show(header, 1);
    assert(!recipe_preview_on(header) && !native_call_count && !header[GRKIT_HOST_PREVIEW / 4]);
    set_id(1, "effect-1");
    recipe_preview_show(header, 0);
    camera_monochrome = 1;
    native_call_count = 0;
    recipe_preview_show(header, 0);
    assert(!recipe_preview_on(header) && same_as_base());
    camera_monochrome = 0;
    settings_present = 0;
    native_call_count = 0;
    recipe_preview_show(header, 1);
    assert(recipe_preview_on(header) && !native_call_count && !header[GRKIT_HOST_RECIPE_PREVIEW / 4]);
    assert(header[GRKIT_HOST_PREVIEW / 4] == record_at(1));
    recipe_preview_show(header, RECIPE_NONE);
    assert(!recipe_preview_on(header) && !native_call_count && !header[GRKIT_HOST_PREVIEW / 4]);
    /* Without Film Look, the live view keeps its look. */
    settings_present = 1;
    header[GRKIT_HOST_CAPABILITIES / 4] &= ~GRKIT_CORE_TONE_BIT;
    recipe_preview_show(header, 3);
    assert(recipe_preview_on(header) && !header[GRKIT_HOST_PREVIEW / 4]);
    recipe_preview_show(header, RECIPE_NONE);
    /* Without the services block, nothing shows. */
    header[GRKIT_HOST_SERVICES / 4] = 0;
    recipe_preview_show(header, 0);
    assert(!native_call_count && !header[GRKIT_HOST_RECIPE_PREVIEW / 4]);
}

int main(void)
{
    save_numbers_each_look();
    save_holds_only_running_capabilities();
    save_stops_when_full();
    recipes_that_are_off_stay_for_the_site();
    each_recipe_keeps_its_id();
    a_move_orders_the_entries();
    apply_sets_the_look_and_stores_an_undo_step();
    undo_keeps_the_newest_steps();
    missing_effect_changes_nothing();
    undo_skips_a_missing_effect();
    delete_and_damaged_words();
    empty_recipe_matches_nothing();
    native_looks_save_and_apply();
    effects_hold_no_type();
    monochrome_effects_hold_their_kept_color();
    solarized_looks_take_their_adjustments();
    kept_colors_follow_the_curves();
    custom_sets_hold_their_type();
    saves_hold_modules_that_do_not_run_at_off();
    unsupported_native_values_change_nothing();
    corrections_save_apply_and_unset();
    native_grain_saves_and_applies();
    grain_needs_the_grain_module();
    halation_scarlet_is_orange_with_a_later_setting();
    halation_without_a_size_is_medium();
    grain_film_slide_is_film_like_with_the_tone_bit();
    a_recipe_without_dust_has_none();
    a_recipe_without_softness_has_none();
    hidden_recipes_leave_adj();
    undo_steps_are_not_saved();
    glow_saves_applies_and_undoes();
    glow_extra_weak_is_weak_with_a_later_bit();
    border_saves_applies_and_does_not_match();
    the_applied_recipe_wins_among_equal_looks();
    undo_restores_the_adjustments_of_the_look();
    a_changed_recipe_is_modified();
    off_resets_the_look();
    exposure_saves_applies_and_fits_the_camera();
    preview_copy_holds_each_field();
    preview_shows_and_restores();
    preview_keeps_what_the_camera_changed();
    preview_commits_with_the_undo_step_before_it();
    preview_needs_a_recipe_that_applies();
    undo_restores_the_settings_record();
    an_apply_without_a_change_takes_no_step();
    movies_take_the_native_type();
    movies_follow_the_still_type();
    movies_get_back_what_they_had();
    exposure_keeps_the_limits_of_the_camera();
    float_texts_parse_to_their_float();
#ifdef FW_IMAGE_CONTROL_SET
    monochrome_types();
#endif
    native_type_without_film_look();
    monochrome_holds_no_color_setting();
    rust_recipes_apply();
    details_name_what_the_recipe_holds();
    abbreviations_take_initials_and_numbers();
    the_view_turns_its_pages();
    print_saves();
    return 0;
}
