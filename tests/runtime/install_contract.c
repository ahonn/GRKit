/* -std=c11 hides POSIX declarations on glibc, and the test needs
   pthread_attr_setstack. */
#define _POSIX_C_SOURCE 200809L
#include <assert.h>
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* The module plan and link of the installer (runtime/install_plan.h and
   runtime/install_modules.h) on the host. The harness gives the parts what
   installer.c and the generated module_payload.h give them on the camera: a
   card in memory behind syscall6, camera memory behind at(), the values of a
   target, and stubs for the cache sync and the icons. */
#include "abi.h"
typedef unsigned char u8;
typedef unsigned short u16;
typedef unsigned int u32;

/* The values of module_payload.h that the parts use
   (crates/grkit-build/src/loader.rs). The target has no Image Control, so
   discover lists no effect. */
#define GRKIT_NO_IMAGE_CONTROL 1
#define MAX_COUNT 50U
#define ICONS_PER_CHUNK 40U
#define ICON_STRIDE 0x1908U
#define HOST_ICON_COUNT 4U
#define CARD "/card"
#define INBOX_PATH CARD "/SCRIPT/GRKIT/EFFECTS"
#define PACKAGE_DIRECTORY CARD "/SCRIPT/GRKIT"
#define PACKAGE_PATH PACKAGE_DIRECTORY "/PACKAGE.TXT"
#define PACKAGE_MODULES_PATH CARD "/SCRIPT/GRKIT/MODULES"
#define DATA_PATH CARD "/GRKIT"
#define IMPORTED_PATH CARD "/GRKIT/IMPORTED.TXT"
#define DELETED_PATH CARD "/GRKIT/DELETED.TXT"
#define DELETED_TMP_PATH CARD "/GRKIT/DELETED.TMP"
#define STAMPS_PATH CARD "/GRKIT/STAMPS.TXT"
#define LIBRARY_PATH CARD "/GRKIT/EFFECTS"
#define STATE_PATH CARD "/GRKIT/STATE.TXT"
#define RECIPES_STATE_PATH CARD "/GRKIT/RECIPES.TXT"
#define RECIPES_STATE_TMP_PATH CARD "/GRKIT/RECIPES.TMP"
#define DIAL_SETS_PATH CARD "/GRKIT/USERMODE.TXT"
#define DIAL_SETS_TMP_PATH CARD "/GRKIT/USERMODE.TMP"
#define RECIPES_INBOX_PATH CARD "/SCRIPT/GRKIT/RECIPES.BIN"
#define MODULES_PATH CARD "/GRKIT/MODULES"
#define LEGACY_EFFECTS_PATH CARD "/SCRIPT/PLUGINS/EFFECTS"
#define CORE_STATE_COUNT 9U
#define CORE_STATE_IDS 861965461, 484706023, 790270076, 977751003, 826089556, 458876999, 697053196, 660632122, 618415657
#define PARAMETER_KEY_BASE 990000000U
#define RECIPE_VALUE_MAX 536870911U
#define STATE_TEXT_MAX 16384U
#define POINT_VIEWFINDER_OVERLAY 0x4U
#define POINT_MENU_PAGE 0x1U
#define POINT_PICTURE_ENCODE 0x10U
#define POINT_MODE_DIAL 0x100U
#define POINT_PICTURE_XMP 0x400U
#define POINT_LIVE_EXPOSURE 0x4000U
#define POINT_SNAP_DIAL 0x20000U
#define POINT_FOCUS 0x10000U
/* The points that a patch of the build serves (grkit-build loader.rs): a test
   leaves out the live exposure, as on GR III. */
static u32 build_points = ~0U;
#define BUILD_POINTS build_points
static const char *const core_setting_names[] = {
    "CORE.TONE", "CORE.ASPECT", "CORE.GRAIN", "CORE.GRAIN_SIZE", "CORE.ASPECT_MODE", "CORE.ADJ",
    "CORE.ADJ_MODULE", "CORE.CROP", "CORE.CROP_MODE", "CORE.BORDER", "CORE.BORDER_COLOR", "CORE.BORDER_FIT",
    "CORE.FLASH_COMP", "CORE.FLASH_MODE", "CORE.FLASH_AMBIENT", "CORE.FLASH_SLOWEST", "CORE.FLASH_POWER",
    "CORE.FLASH_GN", "CORE.FLASH_SYNC", "CORE.FLASH_OUTPUT", "CORE.FLASH_RANGE", "CORE.RECIPE",
    "CORE.WIRELESS"};
static const u32 core_setting_points[] = {0x12,   0xc,    0x20,   0x40,   0xc,    0x0,    0x0,    0x84,
                                          0x84,   0x210,  0x210,  0x210,  0x800,  0x1000, 0x1000, 0x1000,
                                          0x2000, 0x1000, 0x8000, 0x1000, 0x1000, 0x0,    0x0};
/* The tail of the core, and its one export, overlay_label. */
#define TAIL 0x54000000U
#define TAIL_SYMBOL 0U
static u32 relocated[] = {TAIL};
#define CORE_VIEWFINDER 0x80U
#define CORE_EXPORT_COUNT 1U
#define OVERLAY_LABEL (TAIL + 0x40U)
static const u32 core_exports[] = {0xc0e27352U, 0x40U};

#include "grf.h"
#include "module_link.h"
#include "setting_table.h"
_Static_assert(sizeof(core_setting_names) / sizeof(*core_setting_names) == GRKIT_CORE_SETTING_COUNT &&
                   sizeof(core_setting_points) / sizeof(*core_setting_points) == GRKIT_CORE_SETTING_COUNT,
               "Each capability has a name and its points");
#include "effects.h"
#include "services.h"
#include "install_status.h"
/* The records of a folder listing, which the card writes. */
#include "directory.h"

/* The parts pass each address to syscall6 as a u32, which keeps only the
   low half of a host address. They run on a thread whose stack is in the
   static data, so each such address is in the image of the harness, and
   host() takes the high half that puts it nearest to that stack. */
#define TEST_STACK 0x200000U
static u8 test_stack[TEST_STACK] __attribute__((aligned(0x4000)));
static void *host(u32 address)
{
    uintptr_t near = (uintptr_t)test_stack, at = (near & ~(uintptr_t)0xffffffffU) | address;
    if (at > near + 0x80000000U) at -= (uintptr_t)1 << 32;
    else if (at + 0x80000000U < near) at += (uintptr_t)1 << 32;
    return (void *)at;
}
/* AddressSanitizer can move the locals of the parts to a fake stack that it
   maps far from the image (Linux), where host() cannot find them again. Keep
   the locals on the stack of the thread. */
#if defined(__has_feature)
#if __has_feature(address_sanitizer)
#define TEST_ADDRESS_SANITIZER 1
#endif
#endif
#if defined(__SANITIZE_ADDRESS__) || defined(TEST_ADDRESS_SANITIZER)
const char *__asan_default_options(void);
const char *__asan_default_options(void) { return "detect_stack_use_after_return=0"; }
#endif

/* The card: each file with its path, bytes, and modification time, which
   each write advances. A folder exists while it holds a file, and it lists
   its files in the order that they were added, after "." and "..". */
#define CARD_FILES 32U
#define PATH_SIZE 96U
struct card_file { char path[PATH_SIZE]; u8 *bytes; u32 size, time; };
static struct card_file card[CARD_FILES];
static u32 card_count, card_clock = 1;
/* The opens of inbox, library, module, and user-mode files to read. */
static u32 inbox_reads, library_reads, module_reads, dial_reads;
/* A file whose read opens fail with an I/O error, and one that a power loss
   during its write loses: the write fails and the card has no file. */
static const char *unreadable_path, *lost_path;
/* An open file or folder: the file index or the folder path, and the read
   position (the entry index of a folder). */
struct open_file { int used, folder, write; u32 file; char path[PATH_SIZE]; long position; };
#define OPEN_FILES 8U
#define FIRST_FD 3U
static struct open_file open_files[OPEN_FILES];
#define ENOENT_ERROR (-2L)
#define EIO_ERROR (-5L)
#define EBADF_ERROR (-9L)

static void add_file(const char *path, const void *bytes, u32 size)
{
    assert(card_count < CARD_FILES && strlen(path) < PATH_SIZE);
    struct card_file *f = &card[card_count++];
    strcpy(f->path, path);
    f->bytes = malloc(size ? size : 1);
    memcpy(f->bytes, bytes, size);
    f->size = size;
    f->time = ++card_clock;
}
static void add_text(const char *path, const char *text) { add_file(path, text, (u32)strlen(text)); }
static struct card_file *find_file(const char *path)
{
    for (u32 i = 0; i < card_count; ++i)
        if (!strcmp(card[i].path, path)) return &card[i];
    return 0;
}
static void remove_file(const char *path)
{
    struct card_file *f = find_file(path);
    assert(f);
    free(f->bytes);
    memmove(f, f + 1, (size_t)(card + card_count - (f + 1)) * sizeof *f);
    --card_count;
}
/* The name of `path` inside `folder`, or 0 when it is not a file of it. */
static const char *inside(const char *path, const char *folder)
{
    size_t n = strlen(folder);
    if (strncmp(path, folder, n) || path[n] != '/' || strchr(path + n + 1, '/')) return 0;
    return path + n + 1;
}
static int folder_exists(const char *folder)
{
    for (u32 i = 0; i < card_count; ++i)
        if (inside(card[i].path, folder)) return 1;
    return 0;
}
static long open_path(const char *path, u32 flags)
{
    u32 fd = 0;
    while (fd < OPEN_FILES && open_files[fd].used) ++fd;
    assert(fd < OPEN_FILES);
    struct open_file *o = &open_files[fd];
    memset(o, 0, sizeof *o);
    if (flags == 0xc000) {
        if (!folder_exists(path)) return ENOENT_ERROR;
        o->folder = 1;
        strcpy(o->path, path);
    } else if (flags == 0x241) {
        if (lost_path && !strcmp(path, lost_path)) {
            if (find_file(path)) remove_file(path);
            return EIO_ERROR;
        }
        /* A write creates or truncates the file. */
        while (o->file < card_count && strcmp(card[o->file].path, path)) ++o->file;
        if (o->file == card_count) add_file(path, "", 0);
        card[o->file].size = 0;
        card[o->file].time = ++card_clock;
        o->write = 1;
    } else {
        assert(flags == 0x8800);
        if (unreadable_path && !strcmp(path, unreadable_path)) return EIO_ERROR;
        while (o->file < card_count && strcmp(card[o->file].path, path)) ++o->file;
        if (o->file == card_count) return ENOENT_ERROR;
        if (!strncmp(path, INBOX_PATH "/", strlen(INBOX_PATH "/"))) ++inbox_reads;
        if (!strncmp(path, LIBRARY_PATH "/", strlen(LIBRARY_PATH "/"))) ++library_reads;
        if (!strncmp(path, PACKAGE_MODULES_PATH "/", strlen(PACKAGE_MODULES_PATH "/")) ||
            !strncmp(path, MODULES_PATH "/", strlen(MODULES_PATH "/"))) ++module_reads;
        if (!strcmp(path, DIAL_SETS_PATH) || !strcmp(path, DIAL_SETS_TMP_PATH)) ++dial_reads;
    }
    o->used = 1;
    return (long)(fd + FIRST_FD);
}
static struct open_file *opened(u32 fd)
{
    if (fd < FIRST_FD || fd - FIRST_FD >= OPEN_FILES || !open_files[fd - FIRST_FD].used) return 0;
    return &open_files[fd - FIRST_FD];
}
/* getdents64: the linux_dirent64 records (runtime/directory.h) that fit. */
static long list_entries(struct open_file *o, u8 *buffer, u32 size)
{
    u32 used = 0;
    for (;;) {
        const char *name = o->position == 0 ? "." : o->position == 1 ? ".." : 0;
        u8 type = 4;
        if (!name) {
            long k = 1;
            for (u32 i = 0; i < card_count && !name; ++i)
                if (inside(card[i].path, o->path) && ++k == o->position) name = inside(card[i].path, o->path);
            if (!name) return (long)used;
            type = 8;
        }
        u32 n = (u32)strlen(name), record = (DIRECTORY_NAME + n + 1 + 7) & ~7U;
        if (used + record > size) return (long)used;
        u8 *entry = buffer + used;
        memset(entry, 0, record);
        entry[16] = (u8)record; entry[17] = (u8)(record >> 8); entry[18] = type;
        memcpy(entry + DIRECTORY_NAME, name, n);
        used += record;
        ++o->position;
    }
}
static long syscall6(u32 number, u32 a, u32 b, u32 c, u32 d, u32 e, u32 f)
{
    (void)d; (void)e; (void)f;
    struct open_file *o = opened(a);
    switch (number) {
    case 3: {
        if (!o || o->folder) return EBADF_ERROR;
        const struct card_file *file = &card[o->file];
        u32 n = file->size - (u32)o->position < c ? file->size - (u32)o->position : c;
        memcpy(host(b), file->bytes + o->position, n);
        o->position += n;
        return (long)n;
    }
    /* The parts print their progress to standard output, and write files. */
    case 4: {
        if (a == 1) return (long)c;
        if (!o || !o->write) return EBADF_ERROR;
        struct card_file *file = &card[o->file];
        file->bytes = realloc(file->bytes, file->size + c);
        memcpy(file->bytes + file->size, host(b), c);
        file->size += c;
        return (long)c;
    }
    /* mkdir: each folder exists. */
    case 39: return -17;
    case 5: return open_path(host(a), b);
    case 6: if (!o) return EBADF_ERROR; o->used = 0; return 0;
    case 19:
        if (!o || !o->folder || c > 1) return EBADF_ERROR;
        o->position = (c ? o->position : 0) + (long)(int)b;
        return o->position;
    case 217: return o && o->folder ? list_entries(o, host(b), c) : EBADF_ERROR;
    /* stat: the size and the modification time of the ARM struct stat. */
    case 106: {
        const struct card_file *file = find_file(host(a));
        if (!file) return ENOENT_ERROR;
        u32 *st = host(b);
        memset(st, 0, 64);
        st[5] = file->size;
        st[10] = file->time;
        return 0;
    }
    default: assert(!"a system call that the parts do not make"); return -1;
    }
}

/* Camera memory: the code of the modules, the module array, and the icon
   chunks. */
#define MEMORY_BASE 0x56000000U
#define MEMORY_SIZE 0x100000U
#define CODE_AT MEMORY_BASE
#define ARRAY_AT (MEMORY_BASE + 0x40000U)
#define ICONS_AT (MEMORY_BASE + 0x80000U)
#define PIXELS 0x52000000U
static u8 memory[MEMORY_SIZE] __attribute__((aligned(4)));
static volatile u8 *at(u32 physical)
{
    assert(physical >= MEMORY_BASE && physical - MEMORY_BASE < MEMORY_SIZE);
    return memory + (physical - MEMORY_BASE);
}
static u32 word(u32 p) { return *(volatile u32 *)at(p); }
static void store(u32 p, u32 v) { *(volatile u32 *)at(p) = v; }
#define PERSIST_HALF(p,o) (*(volatile u16 *)at((p)+(o)))
#define PERSIST_BYTE(p,o) (at((p)+(o))[0])
#define PERSIST_SETTINGS(h) ((h)[GRKIT_HOST_MODULE_SETTINGS/4] ? (volatile u32 *)at((h)[GRKIT_HOST_MODULE_SETTINGS/4]) : (volatile u32 *)0)
#include "persist_view.h"
#include "install_io.h"

/* The rest of what installer.c gives the parts, in its order. */
#define GRKIT_GRF_EMBEDDED
#include "grf.c"
#include "catalog.h"
#include "state.h"
#include "manage.h"
static const char library_path[] = LIBRARY_PATH, inbox_path[] = INBOX_PATH, package_path[] = PACKAGE_PATH;
static const char imported_path[] = IMPORTED_PATH, stamps_path[] = STAMPS_PATH, data_path[] = DATA_PATH;
static const char deleted_path[] = DELETED_PATH, deleted_tmp_path[] = DELETED_TMP_PATH;
static const char legacy_effects_path[] = LEGACY_EFFECTS_PATH, state_path[] = STATE_PATH;
static u8 profiles[MAX_COUNT + 1][GRKIT_GRF_MAX_SIZE], temporary[GRKIT_GRF_MAX_SIZE];
static u8 directory_entries[4096];
static u32 count;
#define LISTED_HEAD 64U
static u8 listed[EFFECTS_LISTED + 1][LISTED_HEAD];
static char names[EFFECTS_LISTED + 1][CATALOG_NAME_SIZE];
static u32 listed_count, listed_status[EFFECTS_LISTED], listed_choice[EFFECTS_LISTED];
static u32 listed_record[EFFECTS_LISTED];
#define EFFECT_PATH_SIZE (sizeof(legacy_effects_path) + CATALOG_NAME_SIZE)
#include "install_library.h"
#include "install_effects.h"
static u32 module_tiles;
#include "install_plan.h"
static u32 needed_points;
/* The points whose hooks the running build lacks (installer.c: relocate). */
static u32 dropped_points;
static int sync_alias(u32 address, u32 n)
{
    if (n) (void)at(address + n - 1);
    return 1;
}
#define ICON_PIXELS 8
static void icon_header(u32 icon, u32 pixels) { store(icon, pixels); }
/* installer.c reads the model record of the camera. */
static int test_monochrome;
static int monochrome_camera(void) { return test_monochrome; }
#include "install_modules.h"
/* The value behind generated recipe IDs (runtime/recipe_id.h), which a test
   sets so that it knows each candidate. */
static u32 test_id_source;
#define RECIPE_ID_SOURCE(high) (*(high) = 0U, test_id_source)
#include "install_recipes.h"
/* installer.c also reads STATE.TMP and the state of GRKit 1.2. */
static void read_state(void)
{
    static u8 text[STATE_TEXT_MAX];
    state_parse(&saved_state, text, read_text(state_path, text, sizeof(text)));
}

/* A module file built by hand (crates/grkit-core/src/grm.rs; see
   tests/runtime/module_link_contract.c). Each layer and filter has its own
   Thumb function. */
#define SPEC_ITEMS 4U
struct spec {
    const char *id;
    u32 order, data_bytes, bss_bytes;
    /* A file with another magic, or with another major ABI. */
    int bad_magic, new_abi, legacy_abi;
    struct { const char *key; u32 values, flags, default_value; } settings[SPEC_ITEMS];
    const char *uses[SPEC_ITEMS], *imports[SPEC_ITEMS];
    u32 layer_count, filter_count, layer_conditions;
    struct { u32 order, flags, setting; } layers[SPEC_ITEMS];
    struct { u32 stage, setting, enabled_by; } filters[SPEC_ITEMS];
    /* A choice page of own setting 0 with these native settings rows: row 0
       is setting 0, the others an own setting n or GRM_USED | used n. */
    u32 page_rows, rows[SPEC_ITEMS], settings_page, group_page, bad_group;
    /* A page of a used setting (GRM_USED | n) with `page_values` rows, in
       place of own setting 0. */
    u32 page_setting, page_values;
    u32 indicator_count, indicator_slot, condition_setting, condition_value;
    u32 icon_kind, icon_setting, icon_first, indicator_tiles, page_icon;
    /* The flags of a 44-byte descriptor (ABI 2.4), or 0 for a 40-byte one. */
    u32 module_flags;
    /* The Fn value and setting of a 56-byte page (ABI 2.5), or 0. */
    u32 fn_value, fn_setting;
    /* ABI 2.11: the last settings row lists its values in its own order. */
    u32 row_order;
    /* ABI 2.12: each later settings row has abbreviations, 8 words that
       name the row (0x100 * row + value). 2: the words of row 2 are past
       the code. */
    u32 row_abbreviation;
};
static u32 code_words[GRM_MAX_SEGMENT / 4], code_count, relocations[256], relocation_count;
static u32 emit(u32 value)
{
    assert(code_count < GRM_MAX_SEGMENT / 4);
    code_words[code_count] = value;
    return code_count++;
}
/* A word that holds the link address of code word `target`, plus `extra`. */
static u32 emit_pointer(u32 target, u32 extra)
{
    relocations[relocation_count++] = code_count * 4;
    return emit(target * 4 + extra);
}
/* A list address and its count, or 0 for an empty list. */
static void emit_list(u32 first, u32 n)
{
    if (n) emit_pointer(first, 0);
    else emit(0);
    emit(n);
}
static u32 emit_text(const char *text)
{
    u32 first = code_count, n = (u32)strlen(text) + 1;
    for (u32 i = 0; i < (n + 3) / 4; ++i) emit(0);
    memcpy(&code_words[first], text, n);
    return first;
}
static u32 items(const char *const *list)
{
    u32 n = 0;
    while (n < SPEC_ITEMS && list[n]) ++n;
    return n;
}
/* Add the module file `folder`/`file`. Return its code size. */
static u32 add_module(const char *folder, const char *file, const struct spec *s)
{
    static u8 bytes[MODULE_FILE_MAX];
    u32 settings = 0, uses = items(s->uses), imports = items(s->imports);
    u32 paint[SPEC_ITEMS], apply[SPEC_ITEMS], import_at[SPEC_ITEMS], keys[SPEC_ITEMS], use_names[SPEC_ITEMS];
    /* A module can ask for more indicators than the camera shows. */
    u32 layer_at[SPEC_ITEMS], filter_at[SPEC_ITEMS], indicator_at[GRKIT_STATUS_ICONS_MAX];
    assert(s->indicator_count <= GRKIT_STATUS_ICONS_MAX);
    u32 abi = (GRM_ABI_MAJOR + (s->new_abi ? 1U : 0U)) << 16 | (s->legacy_abi ? 1U : GRM_ABI_MINOR);
    while (settings < SPEC_ITEMS && s->settings[settings].key) ++settings;
    memset(code_words, 0, sizeof code_words);
    code_count = relocation_count = 0;
    for (u32 k = 0; k < s->layer_count; ++k) paint[k] = emit(0x4770bf00);
    for (u32 k = 0; k < s->filter_count; ++k) apply[k] = emit(0x4770bf00);
    for (u32 k = 0; k < imports; ++k) import_at[k] = emit(0);
    for (u32 k = 0; k < settings; ++k) keys[k] = emit_text(s->settings[k].key);
    for (u32 k = 0; k < uses; ++k) use_names[k] = emit_text(s->uses[k]);
    u32 setting_list = code_count;
    for (u32 k = 0; k < settings; ++k) {
        emit(GRM_SETTING_DEFAULT); emit_pointer(keys[k], 0);
        emit(s->settings[k].values); emit(s->settings[k].flags); emit(s->settings[k].default_value);
    }
    u32 use_list = code_count;
    for (u32 k = 0; k < uses; ++k) emit_pointer(use_names[k], 0);
    u32 layer_conditions = code_count;
    if (s->layer_conditions) { emit(s->condition_setting); emit(GRM_CONDITION_EQUALS); emit(s->condition_value); }
    for (u32 k = 0; k < s->layer_count; ++k) {
        layer_at[k] = emit(s->layer_conditions ? GRM_LAYER_CONDITIONAL : GRM_LAYER);
        emit(s->layers[k].flags); emit_pointer(paint[k], 1);
        emit(s->layers[k].setting); emit(s->layers[k].order);
        if (s->layer_conditions) { emit(1); emit_pointer(layer_conditions, 0); }
    }
    for (u32 k = 0; k < s->filter_count; ++k) {
        filter_at[k] = emit(s->filters[k].enabled_by ? GRM_FILTER_ENABLED : GRM_FILTER);
        emit(s->filters[k].stage); emit(s->filters[k].setting); emit_pointer(apply[k], 1);
        if (s->filters[k].enabled_by) emit(s->filters[k].enabled_by);
    }
    u32 icon_at = 0;
    if (s->indicator_count || s->page_icon) {
        icon_at = emit(GRM_ICON); emit(s->icon_kind ? s->icon_kind : GRM_ICON_TILE);
        emit(s->icon_setting); emit(s->icon_first);
        u32 conditions = emit(s->condition_setting); emit(GRM_CONDITION_EQUALS); emit(s->condition_value);
        for (u32 k = 0; k < s->indicator_count; ++k) {
            indicator_at[k] = emit(GRM_INDICATOR);
            emit(s->indicator_slot ? GRM_INDICATOR_NATIVE_SLOT : GRM_INDICATOR_STATUS_ROW);
            emit(s->indicator_slot); emit(1); emit_pointer(conditions, 0); emit_pointer(icon_at, 0);
        }
    }
    /* The page: one text for each language and value, 32 at most, and a
       blank tile for each value of setting 0. */
    u32 page_at = 0, child_at[2] = {0, 0}, tiles_at = 0;
    u32 page_values = s->page_setting ? s->page_values : s->settings[0].values;
    u32 tile_count = s->group_page ? 3 : s->page_rows ? (s->settings_page ? 1 : page_values) : 0;
    if (s->indicator_tiles) tile_count = s->indicator_tiles;
    if (s->page_rows) {
        static const u16 hi[] = {'H', 'i', 0};
        u32 text = emit(0), texts, row_list;
        emit(0);
        memcpy(&code_words[text], hi, sizeof hi);
        texts = code_count;
        for (u32 k = 0; k < 64; ++k) emit_pointer(text, 0);
        row_list = code_count;
        for (u32 r = 0; r < s->page_rows; ++r) {
            emit(GRM_ROW); emit(r ? s->rows[r] : s->page_setting); emit_pointer(texts, 0); emit_pointer(texts, 0);
        }
        u32 orders = 0;
        if (s->row_order) {
            u32 order = emit(1); /* the bytes 1, 0 */
            orders = code_count;
            for (u32 r = 0; r < s->page_rows; ++r) {
                if (r + 1 == s->page_rows) emit_pointer(order, 0);
                else emit(0);
            }
        }
        u32 abbreviations = 0, words[SPEC_ITEMS];
        if (s->row_abbreviation) {
            for (u32 r = 1; r < s->page_rows; ++r) {
                words[r] = code_count;
                for (u32 v = 0; v < 8; ++v) emit(0x100 * r + v);
            }
            abbreviations = code_count;
            for (u32 r = 0; r < s->page_rows; ++r) {
                if (!r) emit(0);
                else if (s->row_abbreviation == 2 && r == 2) emit(0x7ffffff0);
                else emit_pointer(words[r], 0);
            }
        }
        page_at = emit(GRM_PAGE); emit(s->settings_page ? GRM_PAGE_SETTINGS : GRM_PAGE_CHOICE); emit(s->page_setting); emit(0);
        emit_pointer(texts, 0); emit_pointer(texts, 0); emit_pointer(texts, 0);
        emit(page_values); emit(s->page_rows); emit_pointer(row_list, 0);
        if (s->page_icon || s->fn_value) {
            code_words[page_at] = GRM_PAGE_ICON;
            emit(0);
            if (s->page_icon) emit_pointer(icon_at, 0);
            else emit(0);
        }
        if (s->fn_value) {
            code_words[page_at] = GRM_PAGE_FN;
            emit(s->fn_value); emit(s->fn_setting);
        }
        if (s->row_order) {
            while (code_count < page_at + GRM_PAGE_ROW_ORDERS_AT / 4) emit(0);
            code_words[page_at] = GRM_PAGE_ROW_ORDERS;
            emit_pointer(orders, 0);
        }
        if (s->row_abbreviation) {
            while (code_count < page_at + GRM_PAGE_ROW_ABBREVIATIONS_AT / 4) emit(0);
            code_words[page_at] = GRM_PAGE_ROW_ABBREVIATIONS;
            emit_pointer(abbreviations, 0);
        }
        if (s->group_page) {
            child_at[0] = page_at;
            code_words[page_at + GRM_PAGE_KIND_AT / 4] = GRM_PAGE_SETTINGS;
            code_words[page_at + GRM_PAGE_FLAGS_AT / 4] = GRM_PAGE_MENU_ONLY;
            row_list = code_count;
            for (u32 r = 0; r < 2; ++r) {
                emit(GRM_ROW); emit(r + 2); emit_pointer(texts, 0); emit_pointer(texts, 0);
            }
            child_at[1] = emit(GRM_PAGE); emit(GRM_PAGE_SETTINGS); emit(2); emit(GRM_PAGE_MENU_ONLY);
            emit_pointer(texts, 0); emit(0); emit(0); emit(s->settings[2].values); emit(2); emit_pointer(row_list, 0);
            u32 children = code_count;
            emit_pointer(child_at[0], 0); emit_pointer(child_at[1], 0);
            page_at = emit(GRM_GROUP_PAGE); emit(GRM_PAGE_GROUP); emit(GRM_NO_SETTING); emit(0);
            emit_pointer(texts, 0); emit(0); emit(0); emit(2); emit(0); emit(0); emit_pointer(children, 0);
            if (s->bad_group == 1) code_words[child_at[1] + GRM_PAGE_FLAGS_AT / 4] = 0;
            if (s->bad_group == 2) code_words[children + 1] = page_at * 4;
            if (s->bad_group == 3) code_words[page_at] = GRM_PAGE;
            if (s->bad_group == 4) code_words[page_at + GRM_PAGE_ROWS_AT / 4] = GRM_PAGE_CHILDREN + 1;
            /* A group page of ABI 2.12: with row abbreviations (5), or
               without (6). */
            if (s->bad_group >= 5) {
                while (code_count < page_at + GRM_PAGE_ROW_ABBREVIATIONS_AT / 4) emit(0);
                code_words[page_at] = GRM_PAGE_ROW_ABBREVIATIONS;
                if (s->bad_group == 5) emit_pointer(children, 0);
                else emit(0);
            }
        }
    }
    tiles_at = code_count;
    for (u32 k = 0; k < tile_count * GRM_TILE_BYTES / 4; ++k) emit(0);
    u32 registrations = code_count;
    for (u32 k = 0; k < s->layer_count; ++k) { emit(GRM_POINT_OVERLAY_LAYER); emit_pointer(layer_at[k], 0); }
    for (u32 k = 0; k < s->filter_count; ++k) { emit(GRM_POINT_PICTURE_PLANE); emit_pointer(filter_at[k], 0); }
    if (s->page_rows) { emit(GRM_POINT_MENU_PAGE); emit_pointer(page_at, 0); }
    if (s->group_page) for (u32 k = 0; k < 2; ++k) { emit(GRM_POINT_MENU_PAGE); emit_pointer(child_at[k], 0); }
    for (u32 k = 0; k < s->indicator_count; ++k) {
        emit(k < 2 ? GRM_POINT_VIEWFINDER_INDICATOR : GRM_POINT_MORE_INDICATOR);
        emit_pointer(indicator_at[k], 0);
    }
    u32 descriptor = emit(s->module_flags ? GRM_DESCRIPTOR_FLAGS : GRM_DESCRIPTOR);
    emit(abi);
    emit_list(registrations, s->layer_count + s->filter_count + s->indicator_count + (s->page_rows ? 1 : 0) + (s->group_page ? 2 : 0));
    emit_list(setting_list, settings);
    emit_list(use_list, uses);
    emit_list(tiles_at, tile_count);
    if (s->module_flags) emit(s->module_flags);

    u32 names = 0;
    for (u32 k = 0; k < imports; ++k) names += (u32)strlen(s->imports[k]) + 1;
    names = (names + 3) & ~3U;
    u8 *p = bytes;
    memset(bytes, 0, sizeof bytes);
    grm_put(p, s->bad_magic ? 0x12345678U : GRM_MAGIC); grm_put(p + 4, GRM_FORMAT); grm_put(p + 8, abi);
    memcpy(p + 12, s->id, strlen(s->id));
    grm_put(p + 20, 1); grm_put(p + 24, code_count * 4); grm_put(p + 28, s->data_bytes);
    grm_put(p + 32, s->bss_bytes); grm_put(p + 36, descriptor * 4);
    grm_put(p + 40, relocation_count); grm_put(p + 44, 0);
    grm_put(p + 48, imports); grm_put(p + 52, names); grm_put(p + GRM_ORDER, s->order);
    p += GRM_HEADER;
    memcpy(p, code_words, code_count * 4); p += code_count * 4;
    p += s->data_bytes;
    for (u32 k = 0; k < relocation_count; ++k, p += 4) grm_put(p, relocations[k]);
    for (u32 k = 0; k < imports; ++k, p += 8) {
        grm_put(p, fnv((const u8 *)s->imports[k], (u32)strlen(s->imports[k])));
        grm_put(p + 4, import_at[k] * 4);
    }
    for (u32 k = 0; k < imports; ++k) {
        u32 n = (u32)strlen(s->imports[k]) + 1;
        memcpy(p, s->imports[k], n); p += n;
    }
    p = bytes + ((u32)(p - bytes) + 3) / 4 * 4;
    char path[PATH_SIZE];
    snprintf(path, sizeof path, "%s/%s", folder, file);
    add_file(path, bytes, (u32)(p - bytes));
    return code_count * 4;
}
/* The code word of import `k` of a module that the spec builds. */
static u32 import_word(const struct spec *s, u32 k) { return s->layer_count + s->filter_count + k; }

/* STATE.TXT with `n` pairs of a key and a value. */
static void save_state(const u32 *pairs, u32 n)
{
    char text[1024];
    u32 used = 0;
    for (u32 i = 0; i < n; ++i)
        used += (u32)snprintf(text + used, sizeof text - used, "%u\r\n%u\r\n", pairs[2 * i], pairs[2 * i + 1]);
    add_text(STATE_PATH, text);
}
static u32 id_of(const char *name) { return grm_state_id(name); }

static void reset(void)
{
    for (u32 i = 0; i < card_count; ++i) free(card[i].bytes);
    card_count = 0;
    memset(open_files, 0, sizeof open_files);
    memset(memory, 0, sizeof memory);
    safe_mode = 0;
    dial_sets_loaded = 0;
    inbox_reads = library_reads = module_reads = dial_reads = 0;
    listed_count = count = needed_points = dropped_points = 0;
    build_points = ~0U;
}
/* SCAN: the modules, the effects that discover lists, then the array. */
static void scan(void)
{
    plan_modules();
    plan_array();
}
/* INSTALL after SCAN. */
static int install_with_core(u32 tail, u32 core_bytes, u32 executable_end)
{
    static const u32 icon_bases[1] = {ICONS_AT};
    u32 code;
    scan();
    int status = plan_code(tail, core_bytes, executable_end, &code);
    return status ? status : install_modules(code, ARRAY_AT, PIXELS, icon_bases);
}
static int install(void) { return install_with_core(CODE_AT, 0, ARRAY_AT); }
static void expect_modules(const char *const *files, const u32 *sources, u32 n)
{
    assert(module_count == n);
    for (u32 i = 0; i < n; ++i) assert(!strcmp(module_names[i], files[i]) && module_source[i] == sources[i]);
}
/* Setting `handle` of the settings table: its ID, value, and values. */
static void expect_setting(u32 handle, u32 id, u32 value, u32 values)
{
    u32 entry = ARRAY_AT + 4 * SETTINGS_ENTRY(handle);
    assert(word(entry) == id && word(entry + 4) == value && word(entry + 8) == values);
}
/* Entry i of the module list: its status, code range, and UTF-16 name. */
static u32 list_entry(u32 i) { return module_list + MANAGE_HEADER + i * MANAGE_STRIDE; }
static void expect_listed(u32 i, u32 status, const char *name)
{
    u32 entry = list_entry(i), n = (u32)strlen(name);
    assert(word(entry + MANAGE_STATUS) == status);
    for (u32 k = 0; k < MANAGE_NAME_UNITS; ++k)
        assert(((volatile u16 *)at(entry + MANAGE_NAME))[k] == (k < n ? (u16)name[k] : 0));
}

static void modules_come_from_both_folders_in_header_order(void)
{
    reset();
    add_module(PACKAGE_MODULES_PATH, "C.GRM", &(struct spec){.id = "C", .order = 10});
    add_module(PACKAGE_MODULES_PATH, "A.GRM", &(struct spec){.id = "A", .order = 20});
    add_text(PACKAGE_MODULES_PATH "/NOTES.TXT", "not a module");
    add_module(PACKAGE_MODULES_PATH, "B.GRM", &(struct spec){.id = "B", .order = 10});
    /* A of GRKIT/MODULES replaces the package A, with its own order. */
    add_module(MODULES_PATH, "A.GRM", &(struct spec){.id = "A", .order = 5});
    add_module(MODULES_PATH, "D.GRM", &(struct spec){.id = "D", .order = 10});
    scan();
    static const char *const all[] = {"A.GRM", "B.GRM", "C.GRM", "D.GRM"};
    static const u32 all_sources[] = {1, 0, 0, 1};
    expect_modules(all, all_sources, 4);
    assert(module_usable == 0xf && module_overflow == 0 && module_order[0] == 5);
    assert(module_words > 0 && module_words <= GRKIT_MODULE_ARRAY_WORDS);

    /* With a package list, a package module loads only if the list names it. */
    add_text(PACKAGE_PATH, "B.GRM\r\nA.GRM\r\n");
    scan();
    static const char *const listed_files[] = {"A.GRM", "B.GRM", "D.GRM"};
    static const u32 listed_sources[] = {1, 0, 1};
    expect_modules(listed_files, listed_sources, 3);

    /* A core file in the folder of an update takes the modules and their list
       from there, and the effects from the list of the package folder. */
    use_package_of(CARD "/SCRIPT/GRKIT/CORE1.BIN");
    use_package_of(CARD "/SCRIPT/GRKITAB/CORE1.BIN");
    use_package_of("/tmp/CORE1.BIN");
    scan();
    expect_modules(listed_files, listed_sources, 3);
    remove_file(PACKAGE_PATH);
    add_text(PACKAGE_PATH, "B.GRM\r\n1315C678.GRF\r\n");
    add_text(CARD "/SCRIPT/GRKITA/PACKAGE.TXT", "E.GRM\r\n13A530FC.GRF\r\n");
    add_module(CARD "/SCRIPT/GRKITA/MODULES", "E.GRM", &(struct spec){.id = "E", .order = 10});
    use_package_of(CARD "/SCRIPT/GRKITA/CORE1.BIN");
    scan();
    static const char *const slot_files[] = {"A.GRM", "D.GRM", "E.GRM"};
    static const u32 slot_sources[] = {1, 1, 0};
    expect_modules(slot_files, slot_sources, 3);
    assert(package_effect_count == 1 && package_effect("1315C678.GRF"));
    strcpy(module_list_path, PACKAGE_PATH);
    strcpy(package_modules_path, PACKAGE_MODULES_PATH);
}
static void more_modules_than_the_list_holds_are_counted(void)
{
    reset();
    /* The folder lists the files in the reverse of their order, so the list
       keeps the first files of the order, not of the folder. */
    for (u32 i = GRKIT_MODULES_MAX + 2; i-- > 0;) {
        char id[8], file[16];
        snprintf(id, sizeof id, "M%u", i);
        snprintf(file, sizeof file, "M%u.GRM", i);
        add_module(PACKAGE_MODULES_PATH, file, &(struct spec){.id = id, .order = i});
    }
    scan();
    assert(module_count == GRKIT_MODULES_MAX && module_overflow == 2);
    for (u32 i = 0; i < GRKIT_MODULES_MAX; ++i) {
        char file[16];
        snprintf(file, sizeof file, "M%u.GRM", i);
        assert(!strcmp(module_names[i], file) && module_status[i] == 0);
    }
}
/* A full list keeps the package modules: a module of GRKIT/MODULES takes
   only the place of another one of GRKIT/MODULES that comes after it. */
static void a_full_list_keeps_the_package_modules(void)
{
    reset();
    for (u32 i = 0; i < GRKIT_MODULES_MAX - 1; ++i) {
        char id[8], file[16];
        snprintf(id, sizeof id, "P%u", i);
        snprintf(file, sizeof file, "P%u.GRM", i);
        add_module(PACKAGE_MODULES_PATH, file, &(struct spec){.id = id, .order = 50 + i});
    }
    add_module(MODULES_PATH, "LATE.GRM", &(struct spec){.id = "LATE", .order = 90});
    add_module(MODULES_PATH, "EARLY.GRM", &(struct spec){.id = "EARLY", .order = 0});
    add_module(MODULES_PATH, "NEXT.GRM", &(struct spec){.id = "NEXT", .order = 95});
    scan();
    assert(module_count == GRKIT_MODULES_MAX && module_overflow == 2);
    /* EARLY takes the place of LATE, and NEXT gets none. */
    assert(!strcmp(module_names[0], "EARLY.GRM") && module_source[0] == 1);
    for (u32 i = 1; i < GRKIT_MODULES_MAX; ++i) assert(module_source[i] == 0);
    /* With a full list of package modules, EARLY gets no place. */
    add_module(PACKAGE_MODULES_PATH, "PLAST.GRM", &(struct spec){.id = "PLAST", .order = 99});
    scan();
    assert(module_count == GRKIT_MODULES_MAX && module_overflow == 3);
    for (u32 i = 0; i < GRKIT_MODULES_MAX; ++i) assert(module_source[i] == 0);
    assert(!strcmp(module_names[GRKIT_MODULES_MAX - 1], "PLAST.GRM"));
}
static void safe_mode_loads_no_module(void)
{
    reset();
    add_module(PACKAGE_MODULES_PATH, "A.GRM", &(struct spec){.id = "A"});
    add_module(MODULES_PATH, "B.GRM", &(struct spec){.id = "B"});
    safe_mode = 1;
    assert(install() == 0);
    assert(module_count == 2 && module_usable == 0);
    assert(module_status[0] == MANAGE_SAFE && module_status[1] == MANAGE_SAFE);
    assert(word(module_list + MANAGE_FLAGS) == MANAGE_SAFE_MODE);
    expect_listed(0, MANAGE_SAFE, "A");
    expect_listed(1, MANAGE_SAFE, "B");
}
static void a_bad_module_keeps_the_others(void)
{
    reset();
    add_module(PACKAGE_MODULES_PATH, "GOOD.GRM", &(struct spec){.id = "GOOD", .order = 1});
    /* A file that is not a module sorts last. */
    add_module(PACKAGE_MODULES_PATH, "BADMAGIC.GRM", &(struct spec){.id = "BADMAGIC", .bad_magic = 1});
    add_module(PACKAGE_MODULES_PATH, "NEWABI.GRM", &(struct spec){.id = "NEWABI", .order = 2, .new_abi = 1});
    /* The file name is the module ID. */
    add_module(PACKAGE_MODULES_PATH, "OTHER.GRM", &(struct spec){.id = "NAME", .order = 3});
    add_module(PACKAGE_MODULES_PATH, "BADDESC.GRM",
               &(struct spec){.id = "BADDESC", .order = 4, .settings = {{"MODE", 0, 0}}});
    add_module(MODULES_PATH, "LAST.GRM", &(struct spec){.id = "LAST", .order = 5});
    assert(install() == 0);
    static const char *const files[] = {"GOOD.GRM", "NEWABI.GRM", "OTHER.GRM", "BADDESC.GRM", "LAST.GRM", "BADMAGIC.GRM"};
    static const u32 sources[] = {0, 0, 0, 0, 1, 0};
    static const u32 statuses[] = {0, GRM_BAD_ABI, GRM_BAD_FILE, GRM_BAD_DESCRIPTOR, 0, GRM_BAD_FILE};
    expect_modules(files, sources, 6);
    for (u32 i = 0; i < 6; ++i) assert(module_status[i] == statuses[i]);
    assert(module_usable == (1U << 0 | 1U << 4));
    assert(module_code_from[0] == CODE_AT && module_code_from[4] == module_code_to[0]);
    expect_listed(1, GRM_BAD_ABI, "NEWABI (51)");
    expect_listed(5, GRM_BAD_FILE, "BADMAGIC (50)");
}
/* A larger core moves both module code and its linked entry points. The
   last module may end exactly at the executable boundary. */
static void module_code_follows_the_actual_core(void)
{
    for (u32 core = 0x10000U; core <= 0x18000U; core += 0x8000U) {
        reset();
        u32 first = add_module(PACKAGE_MODULES_PATH, "FIRST.GRM",
            &(struct spec){.id = "FIRST", .order = 1, .layer_count = 1, .layers = {{0, 0, GRM_NO_SETTING}}});
        u32 second = add_module(PACKAGE_MODULES_PATH, "SECOND.GRM",
            &(struct spec){.id = "SECOND", .order = 2, .layer_count = 1, .layers = {{0, 0, GRM_NO_SETTING}}});
        u32 start = CODE_AT + core;
        assert(install_with_core(CODE_AT, core, start + first + second) == 0);
        assert(module_code_from[0] == start && module_code_to[0] == start + first);
        assert(module_code_from[1] == start + first && module_code_to[1] == start + first + second);
        assert(module_layers[0] == start + 1 && module_layers[4] == start + first + 1);
    }
}
/* A core or module overflow must fail before code, data, icons, or settings
   are written. Include inputs whose sums would wrap a 32-bit address. */
static void code_overflow_leaves_camera_memory_unchanged(void)
{
    reset();
    u32 bytes = add_module(PACKAGE_MODULES_PATH, "ONLY.GRM", &(struct spec){.id = "ONLY"});
    const u32 attempts[][3] = {
        {CODE_AT, 0x10000U, CODE_AT + 0x10000U + bytes - 1},
        {CODE_AT, 0x10000U, CODE_AT + 0xffffU},
        {0x55000004U, 0, 0x55000000U},
        {0x54ff0000U, 0xffffffffU, 0x55000000U},
        {0xfffffff0U, 0x20U, 0xffffffffU},
    };
    memset(memory, 0xa5, sizeof memory);
    for (u32 i = 0; i < sizeof attempts / sizeof attempts[0]; ++i) {
        assert(install_with_core(attempts[i][0], attempts[i][1], attempts[i][2]) == GRM_NO_ROOM);
        for (u32 j = 0; j < sizeof memory; ++j) assert(memory[j] == 0xa5);
    }
    /* The RX end itself is a valid start only when no module code remains. */
    reset();
    scan();
    u32 start = 0;
    assert(plan_code(0x54ff0000U, 0x10000U, 0x55000000U, &start) == 0);
    assert(start == 0x55000000U);
}
/* SCAN reserves the module array for the most effects. BIG fills half of
   it, and FILL the rest, so that one word more of FILL leaves no room for
   the services block. */
static void the_budget_counts_the_services_block(void)
{
    const u32 big = 2 * GRM_MAX_SEGMENT / 4;
    const u32 others = SETTINGS_WORDS(CHOICE_ENTRIES(2, EFFECTS_LISTED)) + 2 * CONTEXT_WORDS(0) +
                       MANAGE_WORDS(2) + EFFECT_LIST_WORDS(EFFECTS_LISTED) + SERVICES_WORDS + big;
    const u32 room = GRKIT_MODULE_ARRAY_WORDS - others;
    assert(room * 4 > GRM_MAX_SEGMENT && room * 4 < 2 * GRM_MAX_SEGMENT);
    for (u32 extra = 0; extra < 2; ++extra) {
        reset();
        add_module(PACKAGE_MODULES_PATH, "BIG.GRM",
                   &(struct spec){.id = "BIG", .order = 1, .data_bytes = GRM_MAX_SEGMENT, .bss_bytes = GRM_MAX_SEGMENT});
        add_module(PACKAGE_MODULES_PATH, "FILL.GRM",
                   &(struct spec){.id = "FILL", .order = 2, .data_bytes = (room + extra) * 4 - GRM_MAX_SEGMENT,
                                  .bss_bytes = GRM_MAX_SEGMENT});
        plan_modules();
        assert(module_status[0] == 0 && module_status[1] == (extra ? GRM_NO_ROOM : 0));
        assert(module_usable == (extra ? 1U : 3U));
        /* discover lists the most effects. */
        listed_count = EFFECTS_LISTED;
        plan_array();
        assert(module_words <= GRKIT_MODULE_ARRAY_WORDS);
        assert(extra || module_words == GRKIT_MODULE_ARRAY_WORDS);
    }
}
static const struct spec guides = {
    .id = "GUIDES", .order = 10, .data_bytes = 8, .bss_bytes = 4,
    .settings = {{"STYLE", 6, GRM_SETTING_SAVED | GRM_SETTING_PUBLIC}, {"COLOR", 3, GRM_SETTING_SAVED}, {"TEMP", 2, 0}},
    .uses = {"CORE.ASPECT", "?CORE.MISSING"},
    .imports = {"grkit_self", "overlay_label"},
};
static const struct spec date = {
    .id = "DATE", .order = 20,
    .settings = {{"LOOK", 3, GRM_SETTING_SAVED}},
    .uses = {"GUIDES.STYLE"},
};
static void install_writes_the_settings_and_the_contexts(void)
{
    reset();
    u32 guides_code = add_module(PACKAGE_MODULES_PATH, "GUIDES.GRM", &guides);
    add_module(PACKAGE_MODULES_PATH, "DATE.GRM", &date);
    const u32 pairs[] = {
        id_of("GUIDES.STYLE"), 4, id_of("CORE.OFF.DATE"), 1, id_of("CORE.POS.GUIDES"), 2,
        id_of("CORE.ROWS.DATE"), 5, 12345, 7, 23456, 0, id_of("CORE.ASPECT"), 3, id_of("CORE.GRAIN"), 1,
        id_of("CORE.UNIT"), 1, id_of("CORE.ORDER.GUIDES"), 0x321, id_of("CORE.ORDER2.DATE"), 0x7,
    };
    static const u32 core_ids[] = {CORE_STATE_IDS};
    for (u32 k = 0; k < CORE_STATE_COUNT; ++k) assert(core_ids[k] == id_of(core_setting_names[k]));
    save_state(pairs, sizeof pairs / sizeof pairs[0] / 2);
    assert(install() == 0);
    /* The settings of the modules, the choices of the GRKit tab, the
       switch, Enable at Start, Distance Unit, Uncropped RAW, Simplified Info.
       Battery, Custom Picture, Show Text, Effect Icons in Playback, Battery
       Percentage, Partial Color Base, Follow Film, Exposure Preview, the
       four focus settings, UTC Offset, and Snap Dial, the order of the values of each module, then the saved values that no setting takes: CORE.GRAIN, which no module uses, and unknown keys,
       including a value 0, and CORE.MONO, which INSTALL sets for a camera
       with a monochrome sensor. The saved unit is a setting, not a kept
       value: apply_state restores it. */
    assert(word(ARRAY_AT) == 36 && word(ARRAY_AT + 4) == 0);
    expect_setting(0, id_of("GUIDES.STYLE"), 0, 6);
    expect_setting(1, id_of("GUIDES.COLOR"), 0, 3);
    expect_setting(2, 0, 0, 2);
    expect_setting(3, id_of("DATE.LOOK"), 0, 3);
    expect_setting(4, id_of("CORE.OFF.GUIDES"), 0, 2);
    expect_setting(5, id_of("CORE.POS.GUIDES"), 2, MANAGE_POS_VALUES);
    expect_setting(6, id_of("CORE.ROWS.GUIDES"), 0, 1U << MANAGE_OPTION_VALUES);
    expect_setting(7, id_of("CORE.OFF.DATE"), 1, 2);
    expect_setting(8, id_of("CORE.POS.DATE"), 0, MANAGE_POS_VALUES);
    expect_setting(9, id_of("CORE.ROWS.DATE"), 5, 1U << MANAGE_OPTION_VALUES);
    expect_setting(10, id_of("CORE.OFF"), 0, 2);
    expect_setting(11, id_of("CORE.START"), MANAGE_START_KEEP, MANAGE_START_VALUES);
    expect_setting(12, id_of("CORE.UNIT"), MANAGE_UNIT_METERS, MANAGE_UNIT_VALUES);
    expect_setting(13, id_of("CORE.RAW"), MANAGE_RAW_OFF, MANAGE_RAW_VALUES);
    expect_setting(14, id_of("CORE.BATTERY"), 0, MANAGE_BATTERY_VALUES);
    expect_setting(15, id_of("CORE.GOODBYE"), MANAGE_GOODBYE_ON, MANAGE_GOODBYE_VALUES);
    expect_setting(16, id_of("CORE.BYETEXT"), MANAGE_GOODBYE_TEXT_ON, MANAGE_GOODBYE_TEXT_VALUES);
    expect_setting(17, id_of("CORE.PBINFO"), MANAGE_PLAYBACK_INFO_ON, MANAGE_PLAYBACK_INFO_VALUES);
    expect_setting(18, id_of("CORE.BATPCT"), 0, MANAGE_BATTERY_PERCENT_VALUES);
    expect_setting(19, id_of("CORE.KCLOOK"), 0, MANAGE_KEEP_LOOK_VALUES);
    expect_setting(20, id_of("CORE.FOLLOW"), 0, MANAGE_FOLLOW_VALUES);
    expect_setting(21, id_of("CORE.EXPPRV"), MANAGE_EXPOSURE_PREVIEW_ON, MANAGE_EXPOSURE_PREVIEW_VALUES);
    static const char *const focus_keys[] = MANAGE_FOCUS_KEYS;
    for (u32 k = 0; k < FOCUS_SETTINGS; ++k) expect_setting(22 + k, id_of(focus_keys[k]), 0, MANAGE_FOCUS_VALUES);
    expect_setting(26, id_of("CORE.UTCOFF"), MANAGE_UTC_OFFSET_OFF, MANAGE_UTC_OFFSET_VALUES);
    expect_setting(27, id_of("CORE.SNAPDIAL"), 0, MANAGE_FOCUS_VALUES);
    expect_setting(28, id_of("CORE.ORDER.GUIDES"), 0x321, MANAGE_ORDER_LIMIT);
    expect_setting(29, id_of("CORE.ORDER2.GUIDES"), 0, MANAGE_ORDER_LIMIT);
    expect_setting(30, id_of("CORE.ORDER.DATE"), 0, MANAGE_ORDER_LIMIT);
    expect_setting(31, id_of("CORE.ORDER2.DATE"), 0x7, MANAGE_ORDER_LIMIT);
    expect_setting(32, 12345, 7, 0);
    expect_setting(33, 23456, 0, 0);
    expect_setting(34, id_of("CORE.GRAIN"), 1, 0);
    expect_setting(35, id_of("CORE.MONO"), 0, 0);
    /* The contexts: the first setting, the count, reserved, then the handle
       of each used setting. */
    u32 context = ARRAY_AT + 4 * SETTINGS_WORDS(36);
    assert(word(context) == 0 && word(context + 4) == 3 && word(context + 8) == 0);
    assert(word(context + 12) == GRKIT_CORE_ASPECT && word(context + 16) == GRM_NO_SETTING);
    u32 date_context = context + 4 * CONTEXT_WORDS(2);
    assert(word(date_context) == 3 && word(date_context + 4) == 1 && word(date_context + 12) == 0);
    /* The imports of GUIDES: its context and the export of the core. */
    assert(word(CODE_AT + 4 * import_word(&guides, 0)) == context);
    assert(word(CODE_AT + 4 * import_word(&guides, 1)) == OVERLAY_LABEL);
    assert(module_code_from[1] == CODE_AT + guides_code);
    /* The capability of a module that is Off counts as used, not as running. */
    assert(capabilities_used == 1U << (GRKIT_CORE_ASPECT - GRKIT_CORE_SETTING_BASE));
    assert(capabilities_running == capabilities_used);
    assert((needed_points & core_setting_points[1]) == core_setting_points[1]);
    assert(word(module_list + MANAGE_SETTINGS) == 4);
    assert(word(module_list + MANAGE_SWITCH) == 10 + 1);
    assert(word(module_list + MANAGE_START) == 11 + 1);
    assert(word(module_list + MANAGE_ORDERS) == 28 + 1);
    assert(word(module_list + MANAGE_UNIT) == 12 + 1);
    assert(word(module_list + MANAGE_RAW) == 13 + 1);
    assert(word(module_list + MANAGE_BATTERY) == 14 + 1);
    assert(word(module_list + MANAGE_GOODBYE) == 15 + 1);
    assert(word(module_list + MANAGE_GOODBYE_TEXT) == 16 + 1);
    assert(word(module_list + MANAGE_PLAYBACK_INFO) == 17 + 1);
    assert(word(module_list + MANAGE_BATTERY_PERCENT) == 18 + 1);
    assert(word(module_list + MANAGE_KEEP_LOOK) == 19 + 1);
    assert(word(module_list + MANAGE_FOLLOW) == 20 + 1);
    for (u32 k = 0; k < FOCUS_SETTINGS; ++k) assert(word(module_list + MANAGE_LOW_AF + 4 * k) == 22 + k + 1);
    /* UTC Offset needs the Exif hook, a hook of the XMP packet of pictures. */
    assert(word(module_list + MANAGE_UTC_OFFSET) == 26 + 1 && (needed_points & POINT_PICTURE_XMP));
    /* Exposure Preview installs the hooks of the live exposure. A build
       without them, or that dropped them, has no handle for it. */
    assert(word(module_list + MANAGE_EXPOSURE_PREVIEW) == 21 + 1 && (needed_points & POINT_LIVE_EXPOSURE));
    assert(word(module_list + MANAGE_SNAP_DIAL) == 27 + 1 && (needed_points & POINT_SNAP_DIAL));
    for (u32 k = 0; k < 2; ++k) {
        reset();
        if (k) dropped_points = POINT_LIVE_EXPOSURE;
        else build_points = ~POINT_LIVE_EXPOSURE;
        add_module(PACKAGE_MODULES_PATH, "GUIDES.GRM", &guides);
        assert(install() == 0 && word(module_list + MANAGE_FOLLOW) && !word(module_list + MANAGE_EXPOSURE_PREVIEW));
        assert(word(module_list + MANAGE_SNAP_DIAL));
        /* Snap Dial has its own hooks: the other focus settings stay without
           them. */
        reset();
        if (k) dropped_points = POINT_SNAP_DIAL;
        else build_points = ~POINT_SNAP_DIAL;
        add_module(PACKAGE_MODULES_PATH, "GUIDES.GRM", &guides);
        assert(install() == 0 && word(module_list + MANAGE_LOW_AF) && !word(module_list + MANAGE_SNAP_DIAL));
        /* It needs the AF hooks too, which move the lens. */
        reset();
        if (k) dropped_points = POINT_FOCUS;
        else build_points = ~POINT_FOCUS;
        add_module(PACKAGE_MODULES_PATH, "GUIDES.GRM", &guides);
        assert(install() == 0 && !word(module_list + MANAGE_SNAP_DIAL));
    }
}
/* Defaults initialize both saved and transient settings. Explicit saved zero
   survives a restart and a period without the module installed. */
static void setting_defaults_and_saved_zero(void)
{
    const struct spec module = {
        .id = "DEFAULT", .settings = {{"LEVEL", 3, GRM_SETTING_SAVED, 1}, {"TEMP", 3, 0, 2}},
    };
    const u32 pairs[] = {id_of("DEFAULT.LEVEL"), 0};
    reset();
    add_module(PACKAGE_MODULES_PATH, "DEFAULT.GRM", &module);
    assert(install() == 0);
    expect_setting(0, pairs[0], 1, 3);
    expect_setting(1, 0, 2, 3);
    save_state(pairs, 1);
    assert(install() == 0);
    u32 entry = ARRAY_AT + 4 * SETTINGS_ENTRY(0);
    assert(state_setting_value(&saved_state, word(entry), word(entry + 4), word(entry + 8)) == 0);

    reset();
    add_module(PACKAGE_MODULES_PATH, "GUIDES.GRM", &guides);
    save_state(pairs, 1);
    assert(install() == 0);
    assert(kept_count == 2 && kept_ids[0] == pairs[0] && kept_values[0] == 0 && kept_ids[1] == id_of("CORE.MONO"));
    /* The table has the kept value, but as no setting. */
    expect_setting(word(ARRAY_AT) - 2, pairs[0], 0, 0);

    /* CORE.ADJ and CORE.ADJ_MODULE belong to no module, and INSTALL
       restores them (apply_state). They are not kept: the loader would write
       the kept value after the current one, and the old value would win at
       the next start. */
    const u32 adj[] = {id_of("CORE.ADJ"), 1, id_of("CORE.ADJ_MODULE"), 3};
    reset();
    add_module(PACKAGE_MODULES_PATH, "GUIDES.GRM", &guides);
    save_state(adj, 2);
    assert(install() == 0);
    assert(state_taken(adj[0]) && state_taken(adj[2]) && kept_count == 1 && kept_ids[0] == id_of("CORE.MONO"));
}
/* SCAN and INSTALL keep the framing mode available for the state restore,
   including when Framing loads stopped. This harness does not run the
   apply_state function that writes the restored values into the header. */
static void framing_mode_state_survives_install_planning(void)
{
    const struct spec framing = {.id = "FRAMING", .uses = {"CORE.ASPECT", "CORE.ASPECT_MODE"}};
    const u32 capabilities = GRKIT_CORE_ASPECT_BIT | GRKIT_CORE_ASPECT_MODE_BIT;
    for (u32 scenario = 0; scenario < 3; ++scenario) {
        reset();
        add_module(PACKAGE_MODULES_PATH, "FRAMING.GRM", &framing);
        const u32 pairs[] = {id_of("CORE.ASPECT"), 1, id_of("CORE.ASPECT_MODE"), 1,
                             id_of("CORE.OFF.FRAMING"), 1};
        /* An existing state has the selected XPan ratio but no mode key.
           A newer state saves guide-only, optionally with Framing off. */
        save_state(pairs, scenario + 1);
        assert(install() == 0 && module_status[0] == 0);
        assert(capabilities_used == capabilities);
        assert(capabilities_running == (scenario == 2 ? 0 : capabilities));
        u32 context = ARRAY_AT + 4 * SETTINGS_WORDS(word(ARRAY_AT));
        assert(word(context + 12) == GRKIT_CORE_ASPECT);
        assert(word(context + 16) == GRKIT_CORE_ASPECT_MODE);
        u32 value = 99;
        assert(state_value(&saved_state, pairs[0], &value) && value == 1);
        assert(state_value(&saved_state, pairs[2], &value) == (scenario != 0));
        if (scenario) assert(value == 1);
        assert(state_setting_value(&saved_state, pairs[2], 0, GRKIT_CORE_ASPECT_MODE_VALUES) == (scenario != 0));
        /* A stopped module still owns its core state. Its saved mode is
           not reclassified as an unknown setting or removed. */
        assert(state_taken(pairs[2]) && kept_count == 1 && kept_ids[0] == id_of("CORE.MONO"));
        assert(module_off[0] == (scenario == 2));
        expect_setting(word(module_list + MANAGE_SETTINGS), pairs[4], scenario == 2, 2);
    }
}
/* A settings-only entry links its independent rows with only a module tile. */
static void install_settings_page(void)
{
    const struct spec module = {
        .id = "SETTINGS", .settings = {{"FIRST", 4, GRM_SETTING_SAVED}, {"SECOND", 4, GRM_SETTING_SAVED}},
        .page_rows = 2, .rows = {0, 1}, .settings_page = 1,
    };
    reset();
    add_module(PACKAGE_MODULES_PATH, "SETTINGS.GRM", &module);
    assert(install() == 0 && module_page_count == 1 && module_tiles == 1);
    u32 page = module_pages[0], rows = word(page + GRM_PAGE_SETTINGS_AT);
    assert(word(page + GRM_PAGE_KIND_AT) == GRM_PAGE_SETTINGS && word(page + GRM_PAGE_SETTING_ROWS_AT) == 2);
    assert(word(rows + GRM_ROW_SETTING_AT) == 0 && word(rows + GRM_ROW + GRM_ROW_SETTING_AT) == 1);
}
/* The order of a later row of a used setting lists each of its values once
   (ABI 2.13): the row order of the test module is 1, 0. */
static void install_used_row_order(void)
{
    struct spec module = {
        .id = "ORDER", .settings = {{"FIRST", 4, GRM_SETTING_SAVED}}, .uses = {"CORE.ASPECT_MODE"},
        .page_rows = 2, .rows = {0, GRM_USED}, .settings_page = 1, .row_order = 1,
    };
    reset();
    add_module(PACKAGE_MODULES_PATH, "ORDER.GRM", &module);
    assert(install() == 0 && module_status[0] == 0 && module_page_count == 1);
    u32 orders = word(module_pages[0] + GRM_PAGE_ROW_ORDERS_AT);
    assert(!word(orders) && word(word(orders + 4)) == 1);
    /* CORE.GRAIN_SIZE has four values. */
    module.uses[0] = "CORE.GRAIN_SIZE";
    reset();
    add_module(PACKAGE_MODULES_PATH, "ORDER.GRM", &module);
    assert(install() == 0 && module_status[0] == GRM_BAD_DESCRIPTOR && module_page_count == 0);
}
/* On a monochrome camera a row of a color-only setting is left out, and the
   rows after it move up with their orders and their abbreviations. A color
   camera keeps every row. */
static void install_color_only_rows(void)
{
    const struct spec module = {
        .id = "COLOR", .settings = {{"FIRST", 4, GRM_SETTING_SAVED}, {"TINT", 4, GRM_SETTING_SAVED | GRM_SETTING_COLOR_ONLY},
                                    {"LAST", 2, GRM_SETTING_SAVED}},
        .page_rows = 3, .rows = {0, 1, 2}, .settings_page = 1, .row_order = 1, .row_abbreviation = 1,
    };
    for (int monochrome = 0; monochrome < 2; ++monochrome) {
        reset();
        test_monochrome = monochrome;
        add_module(PACKAGE_MODULES_PATH, "COLOR.GRM", &module);
        assert(install() == 0 && module_status[0] == 0 && module_page_count == 1);
        u32 page = module_pages[0], rows = word(page + GRM_PAGE_SETTINGS_AT);
        assert(word(page + GRM_PAGE_SETTING_ROWS_AT) == (monochrome ? 2U : 3U));
        assert(word(rows + GRM_ROW_SETTING_AT) == 0);
        assert(word(rows + GRM_ROW + GRM_ROW_SETTING_AT) == (monochrome ? 2U : 1U));
        u32 orders = word(page + GRM_PAGE_ROW_ORDERS_AT), order = word(orders + 8);
        assert(order && word(order) == 1 && !word(orders) && word(orders + 4) == (monochrome ? order : 0));
        /* The abbreviations of LAST, after the row of TINT or in its place. */
        u32 table = word(page + GRM_PAGE_ROW_ABBREVIATIONS_AT);
        assert(!word(table) && word(word(table + (monochrome ? 4 : 8))) == 0x200);
        if (!monochrome) assert(word(word(table + 4)) == 0x100);
    }
    test_monochrome = 0;
}
/* On a monochrome camera a color-only module does not load (GRM_COLOR_ONLY),
   and the other modules load. MENU does not list it (menu_contract.c). A
   color camera loads it. */
static void a_color_only_module_needs_a_color_camera(void)
{
    for (int monochrome = 0; monochrome < 2; ++monochrome) {
        reset();
        test_monochrome = monochrome;
        add_module(PACKAGE_MODULES_PATH, "FILM.GRM", &(struct spec){.id = "FILM", .order = 1, .module_flags = GRM_MODULE_COLOR_ONLY});
        add_module(PACKAGE_MODULES_PATH, "OTHER.GRM", &(struct spec){.id = "OTHER", .order = 2});
        assert(install() == 0 && module_count == 2);
        assert(module_status[0] == (monochrome ? (u32)GRM_COLOR_ONLY : 0) && module_status[1] == 0);
        expect_listed(0, monochrome ? MANAGE_COLOR_ONLY : MANAGE_LOADED, monochrome ? "FILM (56)" : "FILM");
    }
    /* A flag that this GRKit does not know. */
    reset();
    add_module(PACKAGE_MODULES_PATH, "NEW.GRM", &(struct spec){.id = "NEW", .module_flags = 2});
    assert(install() == 0 && module_status[0] == GRM_BAD_DESCRIPTOR);
    test_monochrome = 0;
}
/* A build that lacks the hooks of a point (dropped_points): a module that
   needs a capability of the point, or a filter of a dropped picture point,
   does not load (GRM_POINT_UNAVAILABLE). An optional use goes without the
   capability, and the other modules load. */
static void a_module_needs_the_points_of_the_build(void)
{
    const u32 crop = 0x80U;
    reset();
    dropped_points = crop;
    add_module(PACKAGE_MODULES_PATH, "CROP.GRM", &(struct spec){.id = "CROP", .order = 1, .uses = {"CORE.ASPECT", "CORE.CROP"}});
    add_module(PACKAGE_MODULES_PATH, "GUIDES.GRM", &(struct spec){.id = "GUIDES", .order = 2, .uses = {"?CORE.CROP", "CORE.ASPECT"}});
    add_module(PACKAGE_MODULES_PATH, "OTHER.GRM", &(struct spec){.id = "OTHER", .order = 3, .uses = {"CORE.GRAIN"}});
    assert(install() == 0 && module_count == 3);
    assert(module_status[0] == GRM_POINT_UNAVAILABLE && module_status[1] == 0 && module_status[2] == 0);
    expect_listed(0, GRM_POINT_UNAVAILABLE, "CROP (57)");
    assert(!(needed_points & crop));
    assert(!(capabilities_used & 1U << (GRKIT_CORE_CROP - GRKIT_CORE_SETTING_BASE)));
    assert(capabilities_used & 1U << (GRKIT_CORE_ASPECT - GRKIT_CORE_SETTING_BASE));
    reset();
    dropped_points = POINT_PICTURE_ENCODE;
    add_module(PACKAGE_MODULES_PATH, "FILTER.GRM", &(struct spec){
        .id = "FILTER", .order = 1, .settings = {{"ON", 2, 0}}, .filter_count = 1, .filters = {{GRM_STAGE_MARK, 0}}});
    add_module(PACKAGE_MODULES_PATH, "OTHER.GRM", &(struct spec){.id = "OTHER", .order = 2, .uses = {"CORE.GRAIN"}});
    assert(install() == 0 && module_status[0] == GRM_POINT_UNAVAILABLE && module_status[1] == 0);
    assert(!module_filter_count && !(needed_points & POINT_PICTURE_ENCODE));
}
/* A group and both children install atomically; children keep independent
   handles, and descriptors remain inside the owning module's code. */
static void install_group_page(void)
{
    struct spec group = {
        .id = "GROUP", .settings = {{"FIRST_ON", 2, GRM_SETTING_SAVED}, {"FIRST_POWER", 3, GRM_SETTING_SAVED, 1},
                                 {"SECOND_ON", 2, GRM_SETTING_SAVED}, {"SECOND_POWER", 3, GRM_SETTING_SAVED, 1}},
        .page_rows = 2, .rows = {0, 1}, .group_page = 1,
    };
    reset();
    add_module(PACKAGE_MODULES_PATH, "GROUP.GRM", &group);
    assert(install() == 0 && module_status[0] == 0 && module_page_count == 3 && module_tiles == 3);
    u32 page = module_pages[0], children = word(page + GRM_PAGE_CHILDREN_AT);
    assert(word(page + GRM_PAGE_KIND_AT) == GRM_PAGE_GROUP && module_pages[1] == GRM_NO_SETTING);
    /* A descriptor without the languages: the texts have 5. */
    assert(module_pages[3] == GRM_LANGUAGES_BEFORE && module_languages[0] == GRM_LANGUAGES_BEFORE);
    for (u32 c = 0; c < 2; ++c) {
        u32 child = module_pages[(c + 1) * GRKIT_MODULE_PAGE_WORDS], rows = word(child + GRM_PAGE_SETTINGS_AT);
        assert(word(children + c * 4) == child && module_pages[(c + 1) * GRKIT_MODULE_PAGE_WORDS + 1] == c * 2);
        assert(word(rows + GRM_ROW_SETTING_AT) == c * 2 && word(rows + GRM_ROW + GRM_ROW_SETTING_AT) == c * 2 + 1);
        assert(word(child + GRM_PAGE_FLAGS_AT) == GRM_PAGE_MENU_ONLY);
    }
    for (u32 bad = 1; bad <= 5; ++bad) {
        reset(); group.bad_group = bad;
        add_module(PACKAGE_MODULES_PATH, "GROUP.GRM", &group);
        assert(install() == 0 && module_status[0] == GRM_BAD_DESCRIPTOR && !module_page_count);
    }
    /* A group page of ABI 2.12 without row abbreviations loads. */
    reset(); group.bad_group = 6;
    add_module(PACKAGE_MODULES_PATH, "GROUP.GRM", &group);
    assert(install() == 0 && module_status[0] == 0 && module_page_count == 3);
    group.bad_group = 0;
    /* A child lists the values of its first setting: Off, Weak, Medium,
       and Strong install. A setting with one value has no Off to list. */
    reset();
    group.settings[0].values = 4;
    add_module(PACKAGE_MODULES_PATH, "GROUP.GRM", &group);
    assert(install() == 0 && module_status[0] == 0 && module_page_count == 3);
    reset();
    group.settings[0].values = 1;
    add_module(PACKAGE_MODULES_PATH, "GROUP.GRM", &group);
    assert(install() == 0 && module_status[0] == GRM_BAD_DESCRIPTOR && !module_page_count);
    group.settings[0].values = 2;
    /* A group takes 3 pages: the groups that fit load, and the next one has
       no room. */
    enum { fit = GRKIT_MODULE_PAGES_MAX / 3 };
    char ids[fit + 1][7], files[fit + 1][11];
    reset();
    for (u32 i = 0; i <= fit; ++i) {
        memcpy(ids[i], "GROUP0", 7); memcpy(files[i], "GROUP0.GRM", 11);
        ids[i][5] += (char)i; files[i][5] += (char)i;
        group.id = ids[i]; group.order = i;
        add_module(PACKAGE_MODULES_PATH, files[i], &group);
    }
    assert(install() == 0 && module_page_count == fit * 3 && module_status[fit] == GRM_NO_ROOM);
}
/* The GRKit switch Off stops each module that loads, as its own Off does,
   and keeps the Enable of each. */
static void the_switch_stops_each_module(void)
{
    reset();
    u32 first = add_module(PACKAGE_MODULES_PATH, "FIRST.GRM", &(struct spec){.id = "FIRST", .order = 1, .uses = {"CORE.ASPECT"}});
    u32 second = add_module(PACKAGE_MODULES_PATH, "SECOND.GRM", &(struct spec){.id = "SECOND", .order = 2, .uses = {"CORE.GRAIN"}});
    const u32 pairs[] = {id_of("CORE.OFF"), 1, id_of("CORE.OFF.SECOND"), 1};
    save_state(pairs, 2);
    assert(install() == 0);
    assert(all_off && module_status[0] == 0 && module_status[1] == 0);
    /* The switch and the Enable of each module keep their values. */
    u32 handle = word(module_list + MANAGE_SWITCH) - 1;
    expect_setting(handle, id_of("CORE.OFF"), 1, 2);
    expect_setting(word(module_list + MANAGE_SETTINGS), id_of("CORE.OFF.FIRST"), 0, 2);
    expect_setting(word(module_list + MANAGE_SETTINGS) + MANAGE_PER_MODULE, id_of("CORE.OFF.SECOND"), 1, 2);
    /* Each module loads stopped, and no capability runs. */
    assert(word(services_block + SERVICES_SUSPENDED) == 2);
    assert(word(services_block + SERVICES_SUSPENDED + 4) == CODE_AT);
    assert(word(services_block + SERVICES_SUSPENDED + 16) == CODE_AT + first + second);
    assert(capabilities_running == 0);
    assert(capabilities_used == (1U << (GRKIT_CORE_ASPECT - GRKIT_CORE_SETTING_BASE) |
                                 1U << (GRKIT_CORE_GRAIN - GRKIT_CORE_SETTING_BASE)));
    /* A switch that is On runs the modules whose Enable is On. */
    reset();
    add_module(PACKAGE_MODULES_PATH, "FIRST.GRM", &(struct spec){.id = "FIRST", .order = 1, .uses = {"CORE.ASPECT"}});
    add_module(PACKAGE_MODULES_PATH, "SECOND.GRM", &(struct spec){.id = "SECOND", .order = 2, .uses = {"CORE.GRAIN"}});
    const u32 on[] = {id_of("CORE.OFF"), 0, id_of("CORE.OFF.SECOND"), 1};
    save_state(on, 2);
    assert(install() == 0);
    assert(!all_off && word(services_block + SERVICES_SUSPENDED) == 1);
    assert(capabilities_running == 1U << (GRKIT_CORE_ASPECT - GRKIT_CORE_SETTING_BASE));
}
/* The mode dial belongs to the core: its hook and the shooting screen
   install with any listed module, also one that loads stopped, by its own
   Enable or by the switch, and without a module that uses CORE.RECIPE
   (runtime/mode_dial.h). So does the XMP packet of pictures, also without
   Film Look, as on GR IV Monochrome. INSTALL writes the entry of the menu for
   SYSTEM_READY, where the dial lands at a start. */
static void the_dial_installs_with_the_core(void)
{
    reset();
    add_module(PACKAGE_MODULES_PATH, "GUIDES.GRM", &(struct spec){.id = "GUIDES", .order = 1});
    const u32 pairs[] = {id_of("CORE.OFF"), 1, id_of("CORE.OFF.GUIDES"), 1};
    save_state(pairs, 2);
    assert(install() == 0 && all_off && module_status[0] == 0);
    assert(word(services_block + SERVICES_SUSPENDED) == 1);
    assert((needed_points & (POINT_MODE_DIAL | POINT_VIEWFINDER_OVERLAY | POINT_PICTURE_XMP)) ==
           (POINT_MODE_DIAL | POINT_VIEWFINDER_OVERLAY | POINT_PICTURE_XMP));
    assert(!core_setting_points[GRKIT_CORE_RECIPE - GRKIT_CORE_SETTING_BASE]);
    assert(word(services_block + SERVICES_CORE_VIEWFINDER) == TAIL + CORE_VIEWFINDER);
}
/* Enable at Start decides the switch at each start. `pairs` is STATE.TXT,
   or 0 for a card without it. The switch of the start, the modules that load
   stopped, the switch that installer.c restores (apply_state), and the value
   of Enable at Start. */
static void start_with(const u32 *pairs, u32 n, u32 off, u32 start)
{
    reset();
    add_module(PACKAGE_MODULES_PATH, "FIRST.GRM", &(struct spec){.id = "FIRST", .order = 1, .uses = {"CORE.ASPECT"}});
    add_module(PACKAGE_MODULES_PATH, "SECOND.GRM", &(struct spec){.id = "SECOND", .order = 2, .uses = {"CORE.GRAIN"}});
    if (pairs) save_state(pairs, n);
    assert(install() == 0);
    assert(all_off == off && module_status[0] == 0 && module_status[1] == 0);
    assert(word(services_block + SERVICES_SUSPENDED) == (off ? 2U : 0U));
    assert(capabilities_running == (off ? 0U : capabilities_used));
    u32 handle = word(module_list + MANAGE_SWITCH) - 1, value;
    expect_setting(handle, id_of("CORE.OFF"), off, 2);
    assert(state_setting_value(&saved_state, id_of("CORE.OFF"), 0, 2) == off);
    assert(word(module_list + MANAGE_START) == handle + 2);
    expect_setting(handle + 1, id_of("CORE.START"), start, MANAGE_START_VALUES);
    assert(state_setting_value(&saved_state, id_of("CORE.START"), start, MANAGE_START_VALUES) == start);
    /* SCAN and INSTALL read the same file, so a second start agrees. */
    assert(state_value(&saved_state, id_of("CORE.OFF"), &value) ? value == off : !off);
}
static void enable_at_start_decides_the_switch(void)
{
    const u32 off = id_of("CORE.OFF"), start = id_of("CORE.START"), other = id_of("CORE.OFF.FIRST");
    /* A new camera, without a state file, starts On, and Enable at Start
       is On. */
    start_with(0, 0, 0, MANAGE_START_ON);
    /* A camera of an earlier GRKit has saved pairs and no Enable at Start:
       Keep Last, so its switch stays as it was. */
    start_with((const u32[]){off, 1, other, 0}, 2, 1, MANAGE_START_KEEP);
    start_with((const u32[]){off, 0, other, 0}, 2, 0, MANAGE_START_KEEP);
    start_with((const u32[]){other, 0}, 1, 0, MANAGE_START_KEEP);
    /* On starts with the switch On, also after the switch was Off. */
    start_with((const u32[]){off, 1, start, MANAGE_START_ON}, 2, 0, MANAGE_START_ON);
    /* Off starts with the switch Off: each module loads stopped, also
       without a saved switch. */
    start_with((const u32[]){off, 0, start, MANAGE_START_OFF}, 2, 1, MANAGE_START_OFF);
    start_with((const u32[]){start, MANAGE_START_OFF}, 1, 1, MANAGE_START_OFF);
    /* Keep Last keeps the saved switch. */
    start_with((const u32[]){off, 1, start, MANAGE_START_KEEP}, 2, 1, MANAGE_START_KEEP);
    start_with((const u32[]){off, 0, start, MANAGE_START_KEEP}, 2, 0, MANAGE_START_KEEP);
    /* A value out of range is no value: the default of a saved file. */
    start_with((const u32[]){off, 1, start, MANAGE_START_VALUES}, 2, 1, MANAGE_START_KEEP);
}
/* The copy of the switch, Enable at Start, and Distance Unit in the file
   of the user modes (runtime/install_recipes.h: read_manage_copy) decides
   them before STATE.TXT, since the two files save independently.
   `pairs` is STATE.TXT, and `usermode` the file of the user modes
   or 0. The switch of the start, Enable at Start, and Distance Unit, as
   apply_state restores them, and the copy that INSTALL writes into the
   header (install_manage_copy), which moves no count of changes. */
static void start_with_copy(const u32 *pairs, u32 n, const char *usermode, const char *path, u32 off, u32 start,
                            u32 unit)
{
    const u32 header = MEMORY_BASE + 0xc0000U;
    reset();
    add_module(PACKAGE_MODULES_PATH, "FIRST.GRM", &(struct spec){.id = "FIRST", .order = 1, .uses = {"CORE.ASPECT"}});
    save_state(pairs, n);
    if (usermode) add_text(path, usermode);
    assert(install() == 0);
    assert(all_off == off && start_choice == start && word(services_block + SERVICES_SUSPENDED) == off);
    u32 handle = word(module_list + MANAGE_SWITCH) - 1, unit_handle = word(module_list + MANAGE_UNIT) - 1;
    expect_setting(handle, id_of("CORE.OFF"), off, 2);
    expect_setting(handle + 1, id_of("CORE.START"), start, MANAGE_START_VALUES);
    assert(state_setting_value(&saved_state, id_of("CORE.OFF"), 0, 2) == off);
    assert(state_setting_value(&saved_state, id_of("CORE.UNIT"), 0, MANAGE_UNIT_VALUES) == unit);
    /* apply_state (installer.c) restores Distance Unit into the table. */
    store(ARRAY_AT + 4 * SETTINGS_ENTRY(unit_handle) + 4, unit);
    for (u32 k = 0; k < GRKIT_HOST_HEADER_SIZE; k += 4) store(header + k, 0);
    install_dial_sets(header);
    install_manage_copy(header, ARRAY_AT);
    assert(word(header + GRKIT_HOST_MANAGE_COPY + 4 * GRKIT_MANAGE_COPY_SWITCH) == off + 1 &&
           word(header + GRKIT_HOST_MANAGE_COPY + 4 * GRKIT_MANAGE_COPY_START) == start + 1 &&
           word(header + GRKIT_HOST_MANAGE_COPY + 4 * GRKIT_MANAGE_COPY_UNIT) == unit + 1);
    assert(!word(header + GRKIT_HOST_DIAL_SET_CHANGES));
}
static void the_copy_in_the_file_of_the_user_modes_decides_the_switch(void)
{
    const u32 off = id_of("CORE.OFF"), start = id_of("CORE.START"), unit = id_of("CORE.UNIT");
    const u32 keep_off[] = {off, 1, start, MANAGE_START_KEEP, unit, MANAGE_UNIT_METERS};
    char text[256];
    /* The switch Off on P with Keep Last, then On on a user mode with a
       snapshot, Feet, and Follow Film On: STATE.TXT kept Off and Meters, the
       copy has On, Keep Last, Feet, and Follow Film On. The copy decides:
       GRKit starts On. */
    snprintf(text, sizeof text, "%u\r\n%u\r\n%u\r\n%u\r\n%u\r\n%u\r\n%u\r\n%u\r\n",
             GRKIT_MANAGE_COPY_KEY + GRKIT_MANAGE_COPY_SWITCH, 1U, GRKIT_MANAGE_COPY_KEY + GRKIT_MANAGE_COPY_START,
             MANAGE_START_KEEP + 1, GRKIT_MANAGE_COPY_KEY + GRKIT_MANAGE_COPY_UNIT, MANAGE_UNIT_FEET + 1,
             GRKIT_MANAGE_COPY_KEY + GRKIT_MANAGE_COPY_FOLLOW_FILM, 1U + 1U);
    start_with_copy(keep_off, 3, text, DIAL_SETS_PATH, 0, MANAGE_START_KEEP, MANAGE_UNIT_FEET);
    assert(state_setting_value(&saved_state, id_of("CORE.FOLLOW"), 0, MANAGE_FOLLOW_VALUES) == 1);
    /* USERMODE.TMP, which a save cut by the power leaves. */
    start_with_copy(keep_off, 3, text, DIAL_SETS_TMP_PATH, 0, MANAGE_START_KEEP, MANAGE_UNIT_FEET);
    /* An older card: no file of the user modes, or one without a copy.
       STATE.TXT decides. */
    start_with_copy(keep_off, 3, 0, DIAL_SETS_PATH, 1, MANAGE_START_KEEP, MANAGE_UNIT_METERS);
    snprintf(text, sizeof text, "%u\r\n%u\r\n", GRKIT_DIAL_SLOT_KEY_BASE + GRKIT_DIAL_SLOT_WORDS * GRKIT_DIAL_USER_MODES, 1U);
    start_with_copy(keep_off, 3, text, DIAL_SETS_PATH, 1, MANAGE_START_KEEP, MANAGE_UNIT_METERS);
    /* Enable at Start of the copy decides the switch: Off, also with the
       switch On in the copy. */
    snprintf(text, sizeof text, "%u\r\n%u\r\n%u\r\n%u\r\n", GRKIT_MANAGE_COPY_KEY + GRKIT_MANAGE_COPY_SWITCH, 1U,
             GRKIT_MANAGE_COPY_KEY + GRKIT_MANAGE_COPY_START, MANAGE_START_OFF + 1);
    start_with_copy((const u32[]){off, 0, start, MANAGE_START_KEEP}, 2, text, DIAL_SETS_PATH, 1, MANAGE_START_OFF,
                    MANAGE_UNIT_METERS);
    /* A value out of range is no copy: STATE.TXT decides that setting. */
    snprintf(text, sizeof text, "%u\r\n%u\r\n%u\r\n%u\r\n", GRKIT_MANAGE_COPY_KEY + GRKIT_MANAGE_COPY_SWITCH, 3U,
             GRKIT_MANAGE_COPY_KEY + GRKIT_MANAGE_COPY_UNIT, MANAGE_UNIT_VALUES + 1);
    start_with_copy(keep_off, 3, text, DIAL_SETS_PATH, 1, MANAGE_START_KEEP, MANAGE_UNIT_METERS);
}
/* Conditions in two descriptors can share one array. Relocation must read
   original local handles each time, not relocate an already global handle. */
static void layer_conditions_resolve_shared_and_optional_settings(void)
{
    reset();
    add_module(PACKAGE_MODULES_PATH, "FIRST.GRM", &(struct spec){
        .id="FIRST", .order=1, .settings={{"ON",2,0}}});
    add_module(PACKAGE_MODULES_PATH, "GUIDES.GRM", &(struct spec){
        .id="GUIDES", .order=2, .settings={{"STYLE",6,0},{"DISP",2,0}},
        .layer_count=2, .layer_conditions=1, .condition_setting=1, .condition_value=1,
        .layers={{20,GRM_LAYER_FOLLOW_DISP,0},{20,0,0}}});
    assert(install()==0 && module_layer_count==2 && module_status[1]==0);
    u32 first=module_layers[3], second=module_layers[7];
    assert(first && second && first!=second);
    u32 conditions=word(first+GRM_LAYER_CONDITIONS_AT);
    assert(conditions==word(second+GRM_LAYER_CONDITIONS_AT));
    assert(word(conditions)==2 && word(conditions+GRM_CONDITION_VALUE_AT)==1);
    assert(module_layers[1]==1 && module_layers[5]==1);

    reset();
    add_module(PACKAGE_MODULES_PATH, "OPTIONAL.GRM", &(struct spec){
        .id="OPTIONAL", .uses={"?MISSING.ON"}, .layer_count=1, .layer_conditions=1,
        .condition_setting=GRM_USED, .layers={{20,0,GRM_NO_SETTING}}});
    assert(install()==0 && module_status[0]==0 && module_layer_count==1);
    assert(word(word(module_layers[3]+GRM_LAYER_CONDITIONS_AT))==GRM_NO_SETTING);

    reset();
    add_module(PACKAGE_MODULES_PATH, "INVALID.GRM", &(struct spec){
        .id="INVALID", .uses={"CORE.GRAIN"}, .layer_count=1, .layer_conditions=1,
        .condition_setting=GRM_USED, .condition_value=5, .layers={{20,0,GRM_NO_SETTING}}});
    assert(install()==0 && module_status[0]==GRM_BAD_DESCRIPTOR && !module_layer_count);
}
static void layers_follow_their_order_and_filters_their_stage(void)
{
    reset();
    u32 first_code = add_module(PACKAGE_MODULES_PATH, "FIRST.GRM", &(struct spec){
        .id = "FIRST", .order = 1, .settings = {{"ON", 2, 0}},
        .layer_count = 2, .layers = {{30, GRM_LAYER_FOLLOW_DISP, 0}, {10, GRM_LAYER_LIVE_ONLY, GRM_NO_SETTING}},
        .filter_count = 1, .filters = {{GRM_STAGE_MARK, 0}}});
    add_module(PACKAGE_MODULES_PATH, "SECOND.GRM", &(struct spec){
        .id = "SECOND", .order = 2, .settings = {{"ON", 2, 0}},
        .layer_count = 2, .layers = {{10, GRM_LAYER_FULL_DISP, GRM_NO_SETTING}, {20, 0, 0}},
        .filter_count = 1, .filters = {{GRM_STAGE_FRAME, 0, 1}}});
    assert(install() == 0);
    const u32 second = CODE_AT + first_code;
    /* Equal orders keep the load order. A layer setting is a handle. */
    static const u32 keys[] = {10 << 16 | GRM_LAYER_LIVE_ONLY, 10 << 16 | GRM_LAYER_FULL_DISP, 20 << 16,
                               30 << 16 | GRM_LAYER_FOLLOW_DISP};
    static const u32 settings[] = {GRM_NO_SETTING, GRM_NO_SETTING, 1, 0};
    const u32 paints[] = {CODE_AT + 4 + 1, second + 1, second + 4 + 1, CODE_AT + 1};
    assert(module_layer_count == 4);
    for (u32 k = 0; k < 4; ++k)
        assert(module_layers[k * 4] == paints[k] && module_layers[k * 4 + 1] == settings[k] &&
               module_layers[k * 4 + 2] == keys[k] && module_layers[k * 4 + 3] == 0);
    assert(module_filter_count == 2);
    assert(module_filters[0] == second + 8 + 1 && module_filters[1] == (2U << 16 | 1));
    assert(module_filters[3] == CODE_AT + 8 + 1 && module_filters[4] == 0);
    assert((needed_points & (POINT_VIEWFINDER_OVERLAY | POINT_PICTURE_ENCODE)) ==
           (POINT_VIEWFINDER_OVERLAY | POINT_PICTURE_ENCODE));
    reset();
    add_module(PACKAGE_MODULES_PATH, "EXTRA.GRM", &(struct spec){
        .id = "EXTRA", .settings = {{"ON", 2, 0}}, .uses = {"?OTHER.STYLE"},
        .filter_count = 1, .filters = {{GRM_STAGE_FRAME, 0, GRM_USED + 1U}}});
    assert(install() == 0 && module_status[0] == 0);
    assert(!module_filter_count && !(needed_points & POINT_PICTURE_ENCODE));
}
/* The header holds GRKIT_MODULE_LAYERS_MAX layers and GRKIT_MODULE_FILTERS_MAX
   filters of all modules. A module that needs more gets error 54. */
static void the_layers_and_filters_fill_their_slots(void)
{
    reset();
    for (u32 i = 0; i < GRKIT_MODULES_MAX; ++i) {
        char id[8], file[16];
        snprintf(id, sizeof id, "M%u", i);
        snprintf(file, sizeof file, "M%u.GRM", i);
        add_module(PACKAGE_MODULES_PATH, file, &(struct spec){
            .id = id, .order = i, .settings = {{"ON", 2, 0}},
            .layer_count = 2, .layers = {{10, 0, 0}, {20, 0, 0}},
            .filter_count = 1, .filters = {{GRM_STAGE_MARK, 0}}});
    }
    assert(install() == 0);
    _Static_assert(GRKIT_MODULE_LAYERS_MAX == 16 && GRKIT_MODULE_FILTERS_MAX == 8, "Eight modules fill the slots");
    for (u32 i = 0; i < GRKIT_MODULES_MAX; ++i) assert(module_status[i] == (i < 8 ? 0 : GRM_NO_ROOM));
    assert(module_layer_count == GRKIT_MODULE_LAYERS_MAX && module_filter_count == GRKIT_MODULE_FILTERS_MAX);
}
static void the_module_list_shows_each_result(void)
{
    reset();
    u32 good = add_module(PACKAGE_MODULES_PATH, "good.grm", &(struct spec){.id = "GOOD", .order = 1, .uses = {"CORE.ASPECT"}});
    u32 missing = add_module(PACKAGE_MODULES_PATH, "MISSING.GRM",
                             &(struct spec){.id = "MISSING", .order = 2, .imports = {"no_such_function"}});
    u32 off = add_module(MODULES_PATH, "OFFMOD.GRM", &(struct spec){.id = "OFFMOD", .order = 3, .uses = {"CORE.GRAIN"}});
    add_module(MODULES_PATH, "BROKEN.GRM", &(struct spec){.id = "BROKEN", .bad_magic = 1});
    const u32 pairs[] = {id_of("CORE.OFF.OFFMOD"), 1};
    save_state(pairs, 1);
    assert(install() == 0);
    assert(word(module_list + MANAGE_COUNT) == 4 && word(module_list + MANAGE_FLAGS) == 0);
    /* The name is the ID in capitals, and an error follows it. */
    expect_listed(0, 0, "GOOD");
    expect_listed(1, GRM_MISSING_IMPORT, "MISSING (52)");
    expect_listed(2, 0, "OFFMOD");
    expect_listed(3, GRM_BAD_FILE, "BROKEN (50)");
    assert(!strcmp(module_detail[1], "no_such_function"));
    /* A module that did not link keeps its code memory. */
    const u32 off_from = CODE_AT + good + missing;
    assert(word(list_entry(0) + MANAGE_CODE) == CODE_AT && word(list_entry(0) + MANAGE_CODE_END) == CODE_AT + good);
    assert(word(list_entry(1) + MANAGE_CODE) == 0 && word(list_entry(1) + MANAGE_TILE) == MANAGE_NO_TILE);
    assert(word(list_entry(2) + MANAGE_CODE) == off_from && word(list_entry(2) + MANAGE_CODE_END) == off_from + off);
    assert(word(list_entry(2) + MANAGE_USES) == 1U << (GRKIT_CORE_GRAIN - GRKIT_CORE_SETTING_BASE));
    /* The module that is Off loads stopped: the core calls no code in its
       range, and its capability does not run. */
    assert(word(services_block + SERVICES_SUSPENDED) == 1);
    assert(word(services_block + SERVICES_SUSPENDED + 4) == off_from);
    assert(word(services_block + SERVICES_SUSPENDED + 8) == off_from + off);
    assert(capabilities_running == 1U << (GRKIT_CORE_ASPECT - GRKIT_CORE_SETTING_BASE));
    assert(capabilities_used == (capabilities_running | 1U << (GRKIT_CORE_GRAIN - GRKIT_CORE_SETTING_BASE)));
}

/* A settings row of a used setting gets the handle of that setting. A row of
   an optional used setting that no module has is left out. */
static void settings_rows_of_used_settings(void)
{
    reset();
    const struct spec grain = {.id = "GRAIN", .order = 1,
                               .settings = {{"LEVEL", 2, GRM_SETTING_SAVED}, {"TONE", 3, GRM_SETTING_SAVED}},
                               .uses = {"?OTHER.SIZE", "CORE.GRAIN"},
                               .page_rows = 4, .rows = {0, GRM_USED | 0, GRM_USED | 1, 1}};
    add_module(PACKAGE_MODULES_PATH, "GRAIN.GRM", &grain);
    assert(install() == 0 && module_status[0] == 0 && module_page_count == 1);
    u32 page = module_pages[0], list = word(page + GRM_PAGE_SETTINGS_AT);
    assert(module_pages[1] == 0 && word(page + GRM_PAGE_SETTING_ROWS_AT) == 3);
    static const u32 handles[] = {0, GRKIT_CORE_GRAIN, 1};
    for (u32 r = 0; r < 3; ++r) {
        assert(word(list + r * GRM_ROW) == GRM_ROW && word(list + r * GRM_ROW + GRM_ROW_SETTING_AT) == handles[r]);
        assert(word(list + r * GRM_ROW + GRM_ROW_LABEL_AT) == word(page + GRM_PAGE_TITLE_AT));
    }
    assert(capabilities_used == 1U << (GRKIT_CORE_GRAIN - GRKIT_CORE_SETTING_BASE));
    /* The abbreviations of the rows (ABI 2.12) move up with them. */
    reset();
    struct spec named = grain;
    named.row_abbreviation = 1;
    add_module(PACKAGE_MODULES_PATH, "GRAIN.GRM", &named);
    assert(install() == 0 && module_status[0] == 0 && module_page_count == 1);
    page = module_pages[0];
    u32 table = word(page + GRM_PAGE_ROW_ABBREVIATIONS_AT);
    assert(!word(table) && word(word(table + 4)) == 0x200 && word(word(table + 8)) == 0x300);
    /* Those of a used setting have a word for each of its values in the
       code. */
    reset();
    named.row_abbreviation = 2;
    add_module(PACKAGE_MODULES_PATH, "GRAIN.GRM", &named);
    assert(install() == 0 && module_status[0] == GRM_BAD_DESCRIPTOR);
    /* A row of a used setting that the module does not use is not valid. */
    reset();
    struct spec bad = grain;
    bad.rows[1] = GRM_USED | 2;
    add_module(PACKAGE_MODULES_PATH, "GRAIN.GRM", &bad);
    assert(install() == 0 && module_status[0] == GRM_BAD_DESCRIPTOR);
}

/* The Fn setting of a page row (ABI 2.5) gets its handle: an own setting or
   a used one. Without the setting of an optional use, the page has no Fn
   value. */
static void the_fn_setting_of_a_page_gets_its_handle(void)
{
    static const u32 named[] = {1, GRM_USED | 1, GRM_USED | 0}, handles[] = {1, GRKIT_CORE_GRAIN, 0};
    for (u32 k = 0; k < 3; ++k) {
        reset();
        const struct spec grain = {.id = "GRAIN", .order = 1,
                                   .settings = {{"LEVEL", 2, GRM_SETTING_SAVED}, {"TONE", 3, GRM_SETTING_SAVED}},
                                   .uses = {"?OTHER.SIZE", "CORE.GRAIN"},
                                   .page_rows = 1, .rows = {0}, .fn_value = 1, .fn_setting = named[k]};
        add_module(PACKAGE_MODULES_PATH, "GRAIN.GRM", &grain);
        assert(install() == 0 && module_status[0] == 0 && module_page_count == 1);
        u32 page = module_pages[0];
        assert(word(page) == GRM_PAGE_FN && word(page + GRM_PAGE_FN_VALUE_AT) == (k < 2 ? 1U : 0U));
        if (k < 2) assert(word(page + GRM_PAGE_FN_SETTING_AT) == handles[k]);
    }
    /* A value past the rows is not valid. */
    reset();
    add_module(PACKAGE_MODULES_PATH, "GRAIN.GRM", &(struct spec){
        .id = "GRAIN", .settings = {{"LEVEL", 2, 0}, {"TONE", 3, 0}}, .page_rows = 1, .rows = {0},
        .fn_value = 2, .fn_setting = 1});
    assert(install() == 0 && module_status[0] == GRM_BAD_DESCRIPTOR);
}

/* A setting of a module that does not link is missing, also for a module
   that links before it: a module that requires the setting gets error 55,
   and the layer of an optional one is not registered. */
static void a_setting_of_a_module_that_did_not_link_is_missing(void)
{
    const struct spec provider = {.id = "PROV", .settings = {{"MODE", 2, GRM_SETTING_PUBLIC}},
                                  .imports = {"no_such_function"}};
    for (u32 first = 0; first < 2; ++first) {
        reset();
        struct spec p = provider;
        p.order = first ? 1 : 3;
        add_module(PACKAGE_MODULES_PATH, "PROV.GRM", &p);
        add_module(PACKAGE_MODULES_PATH, "NEEDS.GRM", &(struct spec){
            .id = "NEEDS", .order = 2, .uses = {"PROV.MODE"},
            .layer_count = 1, .layers = {{10, 0, GRM_USED | 0}}});
        add_module(PACKAGE_MODULES_PATH, "MAYUSE.GRM", &(struct spec){
            .id = "MAYUSE", .order = 2, .uses = {"?PROV.MODE"}, .settings = {{"ON", 2, 0}},
            .layer_count = 2, .layers = {{10, 0, GRM_USED | 0}, {20, 0, 0}}});
        assert(install() == 0);
        /* The order: PROV, MAYUSE, NEEDS, or MAYUSE, NEEDS, PROV. */
        u32 prov = first ? 0 : 2, mayuse = first ? 1 : 0, needs = first ? 2 : 1;
        assert(module_status[prov] == GRM_MISSING_IMPORT);
        assert(module_status[needs] == GRM_MISSING_SETTING && !strcmp(module_detail[needs], "PROV.MODE"));
        assert(module_status[mayuse] == 0);
        /* Only the layer of the own setting of MAYUSE paints. */
        assert(module_layer_count == 1 && module_layers[1] != GRM_NO_SETTING && module_layers[2] == 20U << 16);
        u32 context = ARRAY_AT + 4 * SETTINGS_WORDS(word(ARRAY_AT));
        for (u32 i = 0; i < mayuse; ++i)
            if (module_usable >> i & 1) context += 4 * CONTEXT_WORDS(module_use_count[i]);
        assert(word(context + 12) == GRM_NO_SETTING);
        expect_listed(needs, GRM_MISSING_SETTING, "NEEDS (55)");
    }
}

static void indicators_resolve_settings_and_preserve_shared_descriptors(void)
{
    reset();
    add_module(PACKAGE_MODULES_PATH, "FIRST.GRM", &(struct spec){.id = "FIRST", .order = 1,
        .settings = {{"ON", 2, GRM_SETTING_PUBLIC}}});
    add_module(PACKAGE_MODULES_PATH, "ICONS.GRM", &(struct spec){.id = "ICONS", .order = 2,
        .settings = {{"ON", 2, 0}, {"STRENGTH", 3, 0}}, .uses = {"FIRST.ON"},
        .indicator_count = 2, .condition_setting = GRM_USED, .condition_value = 1,
        .icon_setting = 1, .indicator_tiles = 3, .page_rows = 1, .page_icon = 1});
    assert(install() == 0 && module_status[0] == 0 && module_status[1] == 0);
    assert(module_indicator_count == 2 && module_status_icons == 2 && !module_native_slots);
    u32 indicator = module_indicators[0], conditions = word(indicator + GRM_INDICATOR_CONDITIONS_AT);
    u32 icon = word(indicator + GRM_INDICATOR_ICON_AT);
    assert(word(conditions) == 0); /* FIRST.ON, not ICONS.ON. */
    assert(word(icon + GRM_ICON_SETTING_AT) == 2); /* The strength after FIRST.ON and ICONS.ON. */
    assert(word(module_indicators[2] + GRM_INDICATOR_ICON_AT) == icon);
    assert(word(module_pages[0] + GRM_PAGE_ICON_AT) == icon);
    assert((needed_points & POINT_VIEWFINDER_OVERLAY) != 0);

    /* Missing optional settings hide the icon, not the whole module. */
    reset();
    add_module(PACKAGE_MODULES_PATH, "OPTIONAL.GRM", &(struct spec){.id = "OPTIONAL",
        .uses = {"?MISSING.ON"}, .indicator_count = 1, .condition_setting = GRM_USED,
        .icon_setting = GRM_USED, .indicator_tiles = 1});
    assert(install() == 0 && module_status[0] == 0 && module_indicator_count == 1);
    indicator = module_indicators[0];
    assert(word(word(indicator + GRM_INDICATOR_CONDITIONS_AT)) == GRM_NO_SETTING);
    assert(word(word(indicator + GRM_INDICATOR_ICON_AT) + GRM_ICON_KIND_AT) == 0);
}
static void indicators_reject_conflicts_overflow_and_used_value_ranges(void)
{
    reset();
    const struct spec native = {.id = "FIRST", .order = 1, .settings = {{"ON", 2, 0}},
        .indicator_count = 1, .indicator_slot = GRM_SLOT_IMAGE_CONTROL, .indicator_tiles = 2};
    add_module(PACKAGE_MODULES_PATH, "FIRST.GRM", &native);
    struct spec duplicate = native; duplicate.id = "SECOND"; duplicate.order = 2;
    add_module(PACKAGE_MODULES_PATH, "SECOND.GRM", &duplicate);
    assert(install() == 0 && module_indicator_count == 1);
    assert(module_status[0] == 0 && module_status[1] == GRM_BAD_DESCRIPTOR);
    assert(module_native_slots == 1U << GRM_SLOT_IMAGE_CONTROL);

    reset();
    struct spec row = {.id = "FIRST", .order = 1, .settings = {{"ON", 2, 0}},
        .indicator_count = 4, .indicator_tiles = 2};
    add_module(PACKAGE_MODULES_PATH, "FIRST.GRM", &row);
    row.id = "SECOND"; row.order = 2; row.indicator_count = GRKIT_STATUS_ICONS_MAX - 3;
    add_module(PACKAGE_MODULES_PATH, "SECOND.GRM", &row);
    assert(install() == 0 && module_indicator_count == 4 && module_status[1] == GRM_NO_ROOM);

    for (u32 bad = 0; bad < 3; ++bad) {
        reset();
        add_module(PACKAGE_MODULES_PATH, "INVALID.GRM", &(struct spec){.id = "INVALID",
            .uses = {"CORE.GRAIN"}, .indicator_count = 1, .condition_setting = GRM_USED,
            .condition_value = bad == 0 ? 5 : 0, .icon_setting = GRM_USED,
            .icon_kind = bad == 2 ? GRM_ICON_TONE : GRM_ICON_TILE,
            .indicator_tiles = bad == 1 ? 4 : 5});
        assert(install() == 0 && !module_indicator_count && module_status[0] == GRM_BAD_DESCRIPTOR);
    }
    /* From label 0, a label of CORE.ASPECT shows the label of each ratio
       (framing_label). From a later label it needs a core label for each of
       its 9 values: the last 8 labels and one more do not exist. */
    for (u32 first = 0; first <= GRM_LABELS - 8; first += GRM_LABELS - 8) {
        reset();
        add_module(PACKAGE_MODULES_PATH, "LABEL.GRM", &(struct spec){.id = "LABEL",
            .uses = {"CORE.ASPECT"}, .indicator_count = 1, .condition_setting = GRM_USED,
            .icon_kind = GRM_ICON_LABEL, .icon_setting = GRM_USED, .icon_first = first});
        assert(install() == 0 && module_status[0] == (first ? GRM_BAD_DESCRIPTOR : 0));
        assert(module_indicator_count == (first ? 0U : 1U));
    }
    /* A page of CORE.ASPECT of a module before ABI 2.7 has the 8 rows of its
       time: it loads, and the later ratios have no row. A page with more
       rows than values, or none, does not. */
    for (u32 rows = 7; rows <= GRKIT_CORE_ASPECT_VALUES + 1; ++rows) {
        reset();
        add_module(PACKAGE_MODULES_PATH, "OLD.GRM", &(struct spec){.id = "OLD", .uses = {"CORE.ASPECT"},
            .page_rows = 1, .page_setting = GRM_USED, .page_values = rows});
        assert(install() == 0);
        assert(module_status[0] == (rows <= GRKIT_CORE_ASPECT_VALUES ? 0 : GRM_BAD_DESCRIPTOR));
    }
}
static void legacy_tone_icon_is_only_for_old_module_abi(void)
{
    for (u32 legacy = 0; legacy < 2; ++legacy) {
        reset();
        add_module(PACKAGE_MODULES_PATH, "TONE.GRM", &(struct spec){.id = "TONE",
            .uses = {"CORE.TONE"}, .legacy_abi = (int)legacy});
        assert(install() == 0 && module_status[0] == 0);
        assert(module_legacy_tone_owner == (legacy ? CODE_AT : 0));
    }
    reset();
    add_module(PACKAGE_MODULES_PATH, "TONE.GRM", &(struct spec){.id = "TONE",
        .uses = {"CORE.TONE"}, .indicator_count = 1, .indicator_slot = GRM_SLOT_IMAGE_CONTROL,
        .condition_setting = GRM_USED, .icon_kind = GRM_ICON_TONE, .icon_setting = GRM_USED});
    assert(install() == 0 && module_status[0] == 0 && module_indicator_count == 1);
    assert(word(word(module_indicators[0] + GRM_INDICATOR_ICON_AT) + GRM_ICON_SETTING_AT) == GRKIT_CORE_TONE);
}
/* The recipes. INSTALL restores those of the recipe file, then adds the
   recipes of a package library (the file of the Rust codec, at
   $GRKIT_TEST_RECIPES) of this camera line that it does not have, once for
   each library, and prints each added recipe for the Rust side. The library
   has one recipe of each line: GR III, GR IV, and GR IV Monochrome. */
static u32 recipe_word_at(u32 header, u32 slot, u32 w) { return word(header + GRKIT_HOST_RECIPES + 4 * (slot * GRKIT_RECIPE_WORDS + w)); }
/* The recipe file that the loader saves from the header: each word of the
   recipe run that is not 0 at its key (grkit_core::runtime::recipe_key). */
static void recipe_file_of(u32 header, char *out, u32 size)
{
    u32 at = 0;
    out[0] = 0;
    for (u32 slot = 0; slot < GRKIT_RECIPE_SLOTS; ++slot) {
        for (u32 w = 0; w < GRKIT_RECIPE_WORDS; ++w)
            if (recipe_word_at(header, slot, w))
                at += (u32)snprintf(out + at, size - at, "%u\r\n%u\r\n",
                                    GRKIT_RECIPE_KEY_BASE + w * GRKIT_RECIPE_KEY_STRIDE + slot, recipe_word_at(header, slot, w));
        for (u32 w = 0; w < GRKIT_RECIPE_NAME_WORDS; ++w) {
            u32 value = word(header + GRKIT_HOST_RECIPE_NAMES + 4 * (slot * GRKIT_RECIPE_NAME_WORDS + w));
            if (value)
                at += (u32)snprintf(out + at, size - at, "%u\r\n%u\r\n",
                                    GRKIT_RECIPE_NAME_KEY_BASE + w * GRKIT_RECIPE_KEY_STRIDE + slot, value);
        }
    }
    /* The import hash and the IDs. */
    for (u32 t = 0; GRKIT_HOST_RECIPE_IMPORTED + 4 * t < GRKIT_HOST_RECIPE_IDS + 4 * GRKIT_RECIPE_SLOTS; ++t) {
        u32 value = word(header + GRKIT_HOST_RECIPE_IMPORTED + 4 * t);
        if (value) at += (u32)snprintf(out + at, size - at, "%u\r\n%u\r\n", GRKIT_RECIPE_IMPORTED_KEY + t, value);
    }
    assert(at < size);
}
/* Each recipe keeps its ID when INSTALL moves the recipes that are on
   first. A recipe without an ID, or with the ID of an earlier recipe, gets
   a generated one that no recipe has. A key of the mode dial of an earlier
   build stays out of the header. */
static void recipes_keep_their_ids(void)
{
    const u32 header = MEMORY_BASE + 0xc0000U;
    char text[1024];
    u32 at = 0;
    /* A, off, with ID 7; B with ID 3; C with ID 3 too. The words differ in
       their number. After the IDs, the keys of the user modes of an earlier
       build. */
    test_id_source = 0x5678U;
    const u32 c0 = recipe_id_candidate(0);
    assert(c0 && c0 <= GRKIT_RECIPE_ID_MAX && c0 != 3 && c0 != 7);
    const u32 number[3] = {1, 2, 3}, id[3] = {7, 3, 3}, off[3] = {GRKIT_RECIPE_OFF, 0, 0};
    const u32 dial[3] = {3, 0x1fffffffU, 0x1ffffffeU};
    for (u32 slot = 0; slot < 3; ++slot) {
        at += (u32)snprintf(text + at, sizeof text - at, "%u\r\n%u\r\n%u\r\n%u\r\n", GRKIT_RECIPE_KEY_BASE + slot,
                            0x08000001U | number[slot] << GRKIT_RECIPE_NUMBER_SHIFT, GRKIT_RECIPE_ID_KEY_BASE + slot, id[slot]);
        if (off[slot])
            at += (u32)snprintf(text + at, sizeof text - at, "%u\r\n%u\r\n",
                                GRKIT_RECIPE_KEY_BASE + GRKIT_RECIPE_MODULE_WORD * GRKIT_RECIPE_KEY_STRIDE + slot, off[slot]);
    }
    for (u32 u = 0; u < 3; ++u)
        at += (u32)snprintf(text + at, sizeof text - at, "%u\r\n%u\r\n", GRKIT_RECIPE_ID_KEY_BASE + GRKIT_RECIPE_SLOTS + u,
                            dial[u]);
    reset();
    for (u32 k = 0; k < GRKIT_HOST_HEADER_SIZE; k += 4) store(header + k, 0);
    add_text(RECIPES_STATE_PATH, text);
    install_recipes(header, GRKIT_RCP_FAMILY_GR3);
    assert(recipes_count == 3 && word(header + GRKIT_HOST_RECIPE_CHANGES) == 1);
    /* B, C, then A, each with its ID: C gets the first candidate. */
    const u32 order[3] = {2, 3, 1}, ids[3] = {3, c0, 7};
    for (u32 slot = 0; slot < 3; ++slot) {
        assert((recipe_word_at(header, slot, 0) >> GRKIT_RECIPE_NUMBER_SHIFT & GRKIT_RECIPE_NUMBER_MAX) == order[slot]);
        assert(word(header + GRKIT_HOST_RECIPE_IDS + 4 * slot) == ids[slot]);
    }
    assert(!word(header + GRKIT_HOST_RECIPE_IDS + 4 * 3));
    for (u32 k = GRKIT_HOST_RECIPE_IDS + 4 * GRKIT_RECIPE_SLOTS; k < GRKIT_HOST_HEADER_SIZE; k += 4)
        assert(word(header + k) == (k == GRKIT_HOST_RECIPE_CHANGES));
    /* The next start reads the file that the loader saved: nothing changes. */
    char saved[2048];
    recipe_file_of(header, saved, sizeof saved);
    reset();
    for (u32 k = 0; k < GRKIT_HOST_HEADER_SIZE; k += 4) store(header + k, 0);
    add_text(RECIPES_STATE_PATH, saved);
    install_recipes(header, GRKIT_RCP_FAMILY_GR3);
    assert(!word(header + GRKIT_HOST_RECIPE_CHANGES) && word(header + GRKIT_HOST_RECIPE_IDS + 4) == c0);
    assert(!strstr(saved, "991009065"));
}
static void the_recipes_restore_and_import_once(void)
{
    const char *path = getenv("GRKIT_TEST_RECIPES");
    static u8 bytes[GRKIT_RCP_HEADER_SIZE + GRKIT_RCP_MAX * GRKIT_RCP_RECORD_SIZE];
    const u32 header = MEMORY_BASE + 0xc0000U;
    char text[512];
    assert(path);
    FILE *file = fopen(path, "rb");
    assert(file);
    u32 size = (u32)fread(bytes, 1, sizeof bytes, file);
    fclose(file);
    assert(size >= GRKIT_RCP_HEADER_SIZE + 2 * GRKIT_RCP_RECORD_SIZE);
    /* The recipe file has recipe 0, "Mine", and no import. */
    reset();
    for (u32 k = 0; k < GRKIT_HOST_HEADER_SIZE; k += 4) store(header + k, 0);
    snprintf(text, sizeof text, "%u\r\n%u\r\n%u\r\n%u\r\n%u\r\n%u\r\n", GRKIT_RECIPE_KEY_BASE, 0x08000001U,
             GRKIT_RECIPE_KEY_BASE + 2 * GRKIT_RECIPE_KEY_STRIDE, 7U,
             GRKIT_RECIPE_NAME_KEY_BASE, 'M' | 'i' << 7 | 'n' << 14 | 'e' << 21);
    add_text(RECIPES_STATE_PATH, text);
    install_recipes(header, GRKIT_RCP_FAMILY_GR3);
    assert(recipes_count == 1 && recipes_import == RECIPES_IMPORT_NONE);
    assert(recipe_word_at(header, 0, 0) == 0x08000001U && recipe_word_at(header, 0, 2) == 7U);
    assert(word(header + GRKIT_HOST_RECIPE_NAMES) == ('M' | 'i' << 7 | 'n' << 14 | 'e' << 21));
    /* A file from before the IDs: "Mine" gets a generated ID, and the loader
       saves the file with it. */
    test_id_source = 0;
    assert(word(header + GRKIT_HOST_RECIPE_IDS) == recipe_id_candidate(0));
    assert(word(header + GRKIT_HOST_RECIPE_CHANGES) == 1);
    /* A package library: its GR III recipe joins after "Mine", its GR IV
       and GR IV Monochrome recipes do not, and the loader saves the file
       with the hash. */
    add_file(RECIPES_INBOX_PATH, bytes, size);
    install_recipes(header, GRKIT_RCP_FAMILY_GR3);
    assert(recipes_import == RECIPES_IMPORT_READ && recipes_added == 1 && recipes_other == 2 && recipes_count == 2);
    assert(word(header + GRKIT_HOST_RECIPE_CHANGES) == 1);
    /* The added recipe gets another ID than "Mine". */
    assert(word(header + GRKIT_HOST_RECIPE_IDS) == recipe_id_candidate(0) &&
           word(header + GRKIT_HOST_RECIPE_IDS + 4) == recipe_id_candidate(1));
    u32 hash = word(header + GRKIT_HOST_RECIPE_IMPORTED);
    assert(hash && hash <= RECIPE_VALUE_MAX);
    char name[GRKIT_RECIPE_NAME_CHARS + 1];
    u32 n = 0;
    for (; n < GRKIT_RECIPE_NAME_CHARS; ++n) {
        u32 c = word(header + GRKIT_HOST_RECIPE_NAMES + 4 * (GRKIT_RECIPE_NAME_WORDS + n / 4)) >> (7 * (n % 4)) & 0x7f;
        if (!c) break;
        name[n] = (char)c;
    }
    name[n] = 0;
    printf("recipe %s|1|%u %u %u %u %u %u\n", name, recipe_word_at(header, 1, 0), recipe_word_at(header, 1, 1),
           recipe_word_at(header, 1, 2), recipe_word_at(header, 1, 3), recipe_word_at(header, 1, 4),
           recipe_word_at(header, 1, 5));
    /* The next start: the recipe file has both recipes and the hash, so the
       same library adds nothing, also after a person deleted the recipe. */
    char saved[2048];
    u32 at = 0;
    recipe_file_of(header, saved, sizeof saved);
    reset();
    for (u32 k = 0; k < GRKIT_HOST_HEADER_SIZE; k += 4) store(header + k, 0);
    add_text(RECIPES_STATE_PATH, saved);
    add_file(RECIPES_INBOX_PATH, bytes, size);
    install_recipes(header, GRKIT_RCP_FAMILY_GR3);
    assert(recipes_count == 2 && recipes_import == RECIPES_IMPORT_NONE && !word(header + GRKIT_HOST_RECIPE_CHANGES));
    /* Another library with the same recipes: nothing new to add. */
    u8 changed[sizeof bytes];
    memcpy(changed, bytes, size);
    changed[GRKIT_RCP_RECORD_SIZE + GRKIT_RCP_HEADER_SIZE + GRKIT_RCP_RECORD_NAME + 2] = 'x';
    put32(changed + GRKIT_RCP_CRC, recipes_crc(changed, size));
    reset();
    for (u32 k = 0; k < GRKIT_HOST_HEADER_SIZE; k += 4) store(header + k, 0);
    add_text(RECIPES_STATE_PATH, saved);
    add_file(RECIPES_INBOX_PATH, changed, size);
    install_recipes(header, GRKIT_RCP_FAMILY_GR3);
    assert(recipes_import == RECIPES_IMPORT_READ && recipes_same == 1 && recipes_added == 0 && recipes_count == 2);
    /* A damaged library adds nothing. */
    changed[GRKIT_RCP_HEADER_SIZE + GRKIT_RCP_RECORD_WORDS] ^= 1;
    reset();
    for (u32 k = 0; k < GRKIT_HOST_HEADER_SIZE; k += 4) store(header + k, 0);
    add_file(RECIPES_INBOX_PATH, changed, size);
    install_recipes(header, GRKIT_RCP_FAMILY_GR3);
    assert(recipes_import == RECIPES_IMPORT_DAMAGED && recipes_count == 0);
    /* A recipe file that does not read imports nothing, so the loader does
       not save the library over it. */
    static u8 unread[sizeof(recipes_text) + 1];
    memset(unread, '1', sizeof unread);
    reset();
    for (u32 k = 0; k < GRKIT_HOST_HEADER_SIZE; k += 4) store(header + k, 0);
    add_file(RECIPES_STATE_PATH, unread, sizeof unread);
    add_file(RECIPES_INBOX_PATH, bytes, size);
    install_recipes(header, GRKIT_RCP_FAMILY_GR3);
    assert(recipes_import == RECIPES_IMPORT_NONE && !word(header + GRKIT_HOST_RECIPE_CHANGES));
    /* The recipes fill at most GRKIT_RECIPE_SLOTS. */
    reset();
    for (u32 k = 0; k < GRKIT_HOST_HEADER_SIZE; k += 4) store(header + k, 0);
    at = 0;
    for (u32 slot = 0; slot < GRKIT_RECIPE_SLOTS; ++slot)
        at += (u32)snprintf(saved + at, sizeof saved - at, "%u\r\n%u\r\n", GRKIT_RECIPE_KEY_BASE + slot, 0x08000001U | slot << 23);
    add_text(RECIPES_STATE_PATH, saved);
    add_file(RECIPES_INBOX_PATH, bytes, size);
    install_recipes(header, GRKIT_RCP_FAMILY_GR3);
    assert(recipes_count == GRKIT_RECIPE_SLOTS && recipes_full == 1 && recipes_added == 0);
    /* At most GRKIT_RECIPE_ON_MAX are on: INSTALL turns the others off, and
       the loader saves the file. */
    assert(recipes_on == GRKIT_RECIPE_ON_MAX && recipes_turned_off == GRKIT_RECIPE_SLOTS - GRKIT_RECIPE_ON_MAX);
    assert(!(recipe_word_at(header, GRKIT_RECIPE_ON_MAX - 1, 4) & GRKIT_RECIPE_OFF));
    assert(recipe_word_at(header, GRKIT_RECIPE_ON_MAX, 4) & GRKIT_RECIPE_OFF);
    assert(word(header + GRKIT_HOST_RECIPE_CHANGES) == 1);

    /* The recipes that are on come first: a recipe file with "Mine" off,
       then a recipe that is on, restores the second one first, with the
       names. An added recipe that is on goes after it, before "Mine". */
    reset();
    for (u32 k = 0; k < GRKIT_HOST_HEADER_SIZE; k += 4) store(header + k, 0);
    snprintf(text, sizeof text, "%u\r\n%u\r\n%u\r\n%u\r\n%u\r\n%u\r\n%u\r\n%u\r\n", GRKIT_RECIPE_KEY_BASE, 0x08000001U,
             GRKIT_RECIPE_KEY_BASE + 4 * GRKIT_RECIPE_KEY_STRIDE, GRKIT_RECIPE_OFF, GRKIT_RECIPE_NAME_KEY_BASE,
             'M' | 'i' << 7 | 'n' << 14 | 'e' << 21, GRKIT_RECIPE_KEY_BASE + 1, 0x08000001U | 1U << 23);
    add_text(RECIPES_STATE_PATH, text);
    install_recipes(header, GRKIT_RCP_FAMILY_GR3);
    assert(recipes_count == 2 && recipes_on == 1 && word(header + GRKIT_HOST_RECIPE_CHANGES) == 1);
    assert(recipe_word_at(header, 0, 0) == (0x08000001U | 1U << 23) && !word(header + GRKIT_HOST_RECIPE_NAMES));
    assert(recipe_word_at(header, 1, 4) == GRKIT_RECIPE_OFF);
    assert(word(header + GRKIT_HOST_RECIPE_NAMES + 4 * GRKIT_RECIPE_NAME_WORDS) == ('M' | 'i' << 7 | 'n' << 14 | 'e' << 21));
    reset();
    for (u32 k = 0; k < GRKIT_HOST_HEADER_SIZE; k += 4) store(header + k, 0);
    add_text(RECIPES_STATE_PATH, text);
    add_file(RECIPES_INBOX_PATH, bytes, size);
    install_recipes(header, GRKIT_RCP_FAMILY_GR3);
    assert(recipes_added == 1 && recipes_count == 3 && recipes_on == 2);
    assert(recipe_word_at(header, 0, 0) == (0x08000001U | 1U << 23) && recipe_word_at(header, 2, 4) == GRKIT_RECIPE_OFF);
    assert(!(recipe_word_at(header, 1, 4) & GRKIT_RECIPE_OFF) && recipe_first_word(recipe_word_at(header, 1, 0)));
    /* A recipe that differs only in its off bit is already there. */
    u32 off_words[GRKIT_RECIPE_WORDS], off_name[GRKIT_RECIPE_NAME_WORDS];
    for (u32 k = 0; k < GRKIT_RECIPE_WORDS; ++k) off_words[k] = recipe_word_at(header, 1, k);
    for (u32 k = 0; k < GRKIT_RECIPE_NAME_WORDS; ++k)
        off_name[k] = word(header + GRKIT_HOST_RECIPE_NAMES + 4 * (GRKIT_RECIPE_NAME_WORDS + k));
    off_words[4] |= GRKIT_RECIPE_OFF;
    assert(recipe_known(recipes_count, off_words, off_name) < recipes_count);

    /* A new library that has the added recipe off turns it off on the
       camera: the site turns recipes on and off. It moves after the recipes
       that are on, and the loader saves the file. */
    u8 turned[sizeof bytes];
    memcpy(turned, bytes, size);
    u32 word4 = GRKIT_RCP_HEADER_SIZE + GRKIT_RCP_RECORD_WORDS + 4 * 4;
    put32(turned + word4, get32(turned + word4) | GRKIT_RECIPE_OFF);
    put32(turned + GRKIT_RCP_CRC, recipes_crc(turned, size));
    char kept[2048];
    recipe_file_of(header, kept, sizeof kept);
    reset();
    for (u32 k = 0; k < GRKIT_HOST_HEADER_SIZE; k += 4) store(header + k, 0);
    add_text(RECIPES_STATE_PATH, kept);
    add_file(RECIPES_INBOX_PATH, turned, size);
    install_recipes(header, GRKIT_RCP_FAMILY_GR3);
    assert(recipes_import == RECIPES_IMPORT_READ && recipes_added == 0 && recipes_same == 1 && recipes_switched == 1);
    assert(recipes_count == 3 && recipes_on == 1 && word(header + GRKIT_HOST_RECIPE_CHANGES) == 1);
    assert(recipe_word_at(header, 0, 0) == (0x08000001U | 1U << 23));
    assert((recipe_word_at(header, 1, 4) & GRKIT_RECIPE_OFF) && (recipe_word_at(header, 2, 4) & GRKIT_RECIPE_OFF));

    /* A package record without a name has the automatic name: it is the
       recipe of the camera with the same words and no name, not a new one. */
    u8 unnamed[sizeof bytes];
    memcpy(unnamed, bytes, size);
    memset(unnamed + GRKIT_RCP_HEADER_SIZE + GRKIT_RCP_RECORD_NAME, 0, 2 * GRKIT_RCP_NAME_UNITS);
    put32(unnamed + GRKIT_RCP_CRC, recipes_crc(unnamed, size));
    at = 0;
    for (u32 w = 0; w < GRKIT_RECIPE_WORDS; ++w) {
        u32 value = get32(unnamed + GRKIT_RCP_HEADER_SIZE + GRKIT_RCP_RECORD_WORDS + 4 * w);
        if (value)
            at += (u32)snprintf(kept + at, sizeof kept - at, "%u\r\n%u\r\n", GRKIT_RECIPE_KEY_BASE + w * GRKIT_RECIPE_KEY_STRIDE,
                                value);
    }
    reset();
    for (u32 k = 0; k < GRKIT_HOST_HEADER_SIZE; k += 4) store(header + k, 0);
    add_text(RECIPES_STATE_PATH, kept);
    add_file(RECIPES_INBOX_PATH, unnamed, size);
    install_recipes(header, GRKIT_RCP_FAMILY_GR3);
    assert(recipes_import == RECIPES_IMPORT_READ && recipes_bad == 0 && recipes_same == 1 && recipes_added == 0);
    assert(recipes_count == 1 && !word(header + GRKIT_HOST_RECIPE_NAMES));

    /* A GR IV imports only the GR IV recipe of the library, and a GR IV
       Monochrome only the GR IV Monochrome one: the other two count as of
       another camera. */
    for (u32 family = GRKIT_RCP_FAMILY_GR4; family <= GRKIT_RCP_FAMILY_GR4_MONOCHROME; ++family) {
        const u8 *own = 0;
        for (u32 i = 0; i < get32(bytes + GRKIT_RCP_COUNT); ++i) {
            const u8 *record = bytes + GRKIT_RCP_HEADER_SIZE + i * GRKIT_RCP_RECORD_SIZE;
            if (record[GRKIT_RCP_RECORD_FAMILY] == family) own = record;
        }
        assert(own);
        reset();
        for (u32 k = 0; k < GRKIT_HOST_HEADER_SIZE; k += 4) store(header + k, 0);
        add_file(RECIPES_INBOX_PATH, bytes, size);
        install_recipes(header, family);
        assert(recipes_import == RECIPES_IMPORT_READ && recipes_added == 1 && recipes_other == 2 && recipes_count == 1);
        for (u32 k = 0; k < GRKIT_RECIPE_WORDS; ++k)
            assert(recipe_word_at(header, 0, k) == get32(own + GRKIT_RCP_RECORD_WORDS + 4 * k));
    }

    /* REPORT.TXT names the recipes that cannot apply in full. Recipe 1:
       Film Look Off and Grain level 2; recipe 2, "Night": Halation 2;
       recipe 3: Film Look Off and Border Off; recipe 4: an effect; recipe
       5: Border Thin. */
    reset();
    for (u32 k = 0; k < GRKIT_HOST_HEADER_SIZE; k += 4) store(header + k, 0);
    store(header + GRKIT_HOST_RECIPES, 0x08000000U | 1U | 4U | 2U << 3);
    store(header + GRKIT_HOST_RECIPES + 4 * GRKIT_RECIPE_WORDS, 0x08000000U | 1U);
    store(header + GRKIT_HOST_RECIPES + 4 * (GRKIT_RECIPE_WORDS + 4), (1U | 2U << 1) << 3);
    store(header + GRKIT_HOST_RECIPES + 4 * 2 * GRKIT_RECIPE_WORDS, 0x08000000U | 1U);
    store(header + GRKIT_HOST_RECIPES + 4 * (2 * GRKIT_RECIPE_WORDS + GRKIT_RECIPE_SETTINGS_WORD), 1U);
    store(header + GRKIT_HOST_RECIPES + 4 * 3 * GRKIT_RECIPE_WORDS, 0x08000000U | 2U | 0x1234U << 8);
    store(header + GRKIT_HOST_RECIPES + 4 * 4 * GRKIT_RECIPE_WORDS, 0x08000000U | 1U);
    store(header + GRKIT_HOST_RECIPES + 4 * (4 * GRKIT_RECIPE_WORDS + GRKIT_RECIPE_SETTINGS_WORD), 1U | 1U << 1);
    store(header + GRKIT_HOST_RECIPE_NAMES + 4 * GRKIT_RECIPE_NAME_WORDS, 'N' | 'i' << 7 | 'g' << 14 | 'h' << 21);
    store(header + GRKIT_HOST_RECIPE_NAMES + 4 * GRKIT_RECIPE_NAME_WORDS + 4, 't');
    check_recipes(header, 0, 0, GRKIT_CORE_TONE_BIT);
    assert(recipe_problem_count == 4 && !recipe_problems_more);
    assert(recipe_problems[0].recipe == 1 && !recipe_problems[0].name[0] && recipe_problems[0].problem == RECIPE_PROBLEM_GRAIN);
    assert(recipe_problems[1].recipe == 2 && !strcmp(recipe_problems[1].name, "Night") &&
           recipe_problems[1].problem == RECIPE_PROBLEM_MODULE(0));
    assert(recipe_problems[2].recipe == 4 && recipe_problems[2].problem == RECIPE_PROBLEM_EFFECT);
    assert(recipe_problems[3].recipe == 5 && recipe_problems[3].problem == RECIPE_PROBLEM_MODULE(1));
    /* With the Grain and Border modules, the Glow and the effect remain. */
    check_recipes(header, 0, 0, GRKIT_CORE_TONE_BIT | GRKIT_CORE_GRAIN_BIT | GRKIT_CORE_BORDER_BIT);
    assert(recipe_problem_count == 2 && recipe_problems[0].problem == RECIPE_PROBLEM_MODULE(0));
}

/* PACKAGE.TXT: a name after '-' is an effect that the package leaves out,
   which the library does not list. It is not an effect or a module of the
   package, and a bad name after '-' is nothing. */
static void the_package_list_leaves_out_effects(void)
{
    reset();
    add_text(PACKAGE_PATH, "1315C678.GRF\r\nA.GRM\r\n-13a530fc.grf -B.GRM - -X.TXT\r\n-FDEB34F1.GRF\r\n");
    read_package_list();
    assert(package_effect_count == 1 && package_module_count == 1 && package_left_out_count == 2);
    assert(package_effect("1315C678.GRF") && !package_effect("13A530FC.GRF"));
    assert(package_leaves_out("13A530FC.GRF") && package_leaves_out("fdeb34f1.grf"));
    assert(!package_leaves_out("1315C678.GRF") && !package_leaves_out("B.GRM") && !package_module("B.GRM"));
    /* Without the list, nothing is left out. */
    reset();
    read_package_list();
    assert(!package_listed && !package_left_out_count && !package_leaves_out("13A530FC.GRF"));
}
/* Recipes name an effect by the code of its ID, so of two effects with one
   code only the one with the smaller ID installs, in any order. The other
   files are missing, so those effects stay unreadable. */
static void an_effect_with_a_taken_code_does_not_install(void)
{
    /* lut-test-1220 and lut-test-146 have the code 0x0a41. */
    static const char *const ids[] = {"lut-test-146", "portra-400", "lut-test-1220"};
    reset();
    read_package_list();
    memset(listed, 0, sizeof listed);
    listed_count = 3;
    for (u32 i = 0; i < listed_count; ++i) {
        memcpy(listed[i] + CATALOG_ID, ids[i], strlen(ids[i]));
        snprintf(names[i], CATALOG_NAME_SIZE, "%08X.GRF", i);
    }
    assert(listed_code(0) == listed_code(2) && listed_code(0) != listed_code(1));
    choose_effects();
    assert(count == 0);
    for (u32 i = 0; i < listed_count; ++i) {
        const char *id = (const char *)listed[i] + CATALOG_ID;
        assert(listed_status[i] == (!strcmp(id, "lut-test-146") ? EFFECT_CODE_TAKEN : EFFECT_UNREADABLE));
        assert(listed_record[i] == EFFECTS_NO_RECORD);
    }
    listed_count = 0;
}
/* IMPORTED.TXT: a line with the size and the stamp of an inbox file gives its
   hash while both stay the same, so a start does not read the file. A line
   without them, or another size or stamp, needs the file. */
static void imported_lines_give_the_hash_of_an_unchanged_file(void)
{
    const char *text = "1315C678.GRF FDEB34F1 00002200 1234ABCD\r\n13A530FC.GRF 19B4C184\r\n";
    long n = (long)strlen(text);
    memcpy(recorded, text, (size_t)n);
    u32 hash = 0;
    assert(recorded_hash(recorded, n, "1315c678.grf", 0x2200, 0x1234abcd, &hash) && hash == 0xfdeb34f1);
    assert(!recorded_hash(recorded, n, "1315C678.GRF", 0x2200, 0x1234abce, &hash));
    assert(!recorded_hash(recorded, n, "1315C678.GRF", 0x2000, 0x1234abcd, &hash));
    assert(!recorded_hash(recorded, n, "13A530FC.GRF", 0, 0, &hash));
    assert(!recorded_hash(recorded, n, "1315C678.GR", 0x2200, 0x1234abcd, &hash));
    assert(!recorded_hash(recorded, -1, "1315C678.GRF", 0x2200, 0x1234abcd, &hash));
    /* The lines that record_line writes read back the same. */
    u32 m = record_line(0, "1315C678.GRF", 0xfdeb34f1, 1, 0x2200, 0x1234abcd);
    m = record_line(m, "13A530FC.GRF", 0x19b4c184, 0, 0, 0);
    assert(m == (u32)n && !memcmp(record, text, (size_t)n));
}
/* An effect file with only an ID and a name. */
static void effect_file(u8 *p, const char *id, const char *name)
{
    memset(p, 0, GRKIT_GRF_SIZE);
    memcpy(p + GRKIT_GRF_MAGIC, "GRFX0001", GRKIT_GRF_MAGIC_SIZE);
    put32(p + GRKIT_GRF_BYTES, GRKIT_GRF_SIZE);
    memcpy(p + GRKIT_GRF_ID, id, strlen(id));
    memcpy(p + GRKIT_GRF_NAME, name, strlen(name));
    put32(p + GRKIT_GRF_CRC, crc(p, GRKIT_GRF_SIZE));
    assert(valid_profile(p, GRKIT_GRF_SIZE));
}
static int file_is(const char *path, const u8 *bytes, u32 size)
{
    const struct card_file *f = find_file(path);
    return f && f->size == size && !memcmp(f->bytes, bytes, size);
}
/* collect: the library copies a package once. While the sizes and the stamps
   of its inbox files stay the same, a start reads none of them. New stamps
   alone (a start on the other side, which gives other stamps) copy nothing,
   so an effect that the person deleted stays deleted: they go to STAMPS.TXT,
   and IMPORTED.TXT stays, so a power loss during that write cannot make a
   new package. Nor does a list in another order. Other bytes of the same
   size make a new package: it replaces B and adds a new C, but A, which the
   person deleted, stays deleted. */
/* On a camera with a monochrome sensor, INSTALL hides a color effect that
   SCAN listed, and keeps CORE.MONO for the next SCAN, which then lists only
   the monochrome effects. A color camera keeps CORE.MONO 0. */
static void a_monochrome_camera_lists_only_monochrome_effects(void)
{
    static u8 color[GRKIT_GRF_SIZE], mono[GRKIT_GRF_SIZE];
    const struct spec film = {.id = "FILMLOOK", .uses = {"CORE.TONE"}};
    const u32 pairs[] = {id_of("CORE.MONO"), 1};
    /* The saved CORE.MONO and the camera of each start. */
    static const int starts[3][2] = {{0, 1}, {1, 1}, {1, 0}};
    effect_file(color, "test-color", "Color");
    effect_file(mono, "test-mono", "Mono");
    put32(mono + GRKIT_GRF_FLAGS, 1);
    put32(mono + GRKIT_GRF_CRC, crc(mono, GRKIT_GRF_SIZE));
    assert(valid_profile(mono, GRKIT_GRF_SIZE) && profile_monochrome(mono) && !profile_monochrome(color));
    for (u32 s = 0; s < 3; ++s) {
        reset();
        add_module(PACKAGE_MODULES_PATH, "FILMLOOK.GRM", &film);
        add_file(LIBRARY_PATH "/COLOR.GRF", color, GRKIT_GRF_SIZE);
        add_file(LIBRARY_PATH "/MONO.GRF", mono, GRKIT_GRF_SIZE);
        if (starts[s][0]) save_state(pairs, 1);
        test_monochrome = starts[s][1];
        plan_modules();
        /* SCAN offers each file of the library (discover). */
        listed_count = 0;
        offer_path(LIBRARY_PATH "/COLOR.GRF", "COLOR.GRF");
        offer_path(LIBRARY_PATH "/MONO.GRF", "MONO.GRF");
        choose_effects();
        assert(listed_count == (starts[s][0] ? 1U : 2U) && count == listed_count);
        hide_color_effects();
        for (u32 i = 0; i < listed_count; ++i) {
            int shown = !test_monochrome || !strcmp((const char *)listed[i] + CATALOG_ID, "test-mono");
            assert(listed_status[i] == (shown ? EFFECT_LOADED : EFFECT_COLOR));
            assert((listed_record[i] != EFFECTS_NO_RECORD) == shown);
        }
        assert(install() == 0 && remember_monochrome(ARRAY_AT));
        u32 k = 0;
        while (k < word(ARRAY_AT) && word(ARRAY_AT + 4 * SETTINGS_ENTRY(k)) != pairs[0]) ++k;
        expect_setting(k, pairs[0], (u32)test_monochrome, 2);
    }
    test_monochrome = 0;
}
/* A discover opens each effect file once; the next one reads the card again. */
static void a_discover_reads_each_effect_once(void)
{
    static u8 a[GRKIT_GRF_SIZE], b[GRKIT_GRF_SIZE];
    effect_file(a, "test-a", "A");
    effect_file(b, "test-b", "B");
    reset();
    add_file(LIBRARY_PATH "/A.GRF", a, GRKIT_GRF_SIZE);
    discover();
    library_reads = 0;
    assert(read_listed(LIBRARY_PATH "/A.GRF", temporary) == GRKIT_GRF_SIZE);
    assert(read_listed(LIBRARY_PATH "/A.GRF", profiles[0]) == GRKIT_GRF_SIZE);
    assert(library_reads == 1 && !memcmp(profiles[0], a, GRKIT_GRF_SIZE));
    memcpy(find_file(LIBRARY_PATH "/A.GRF")->bytes, b, GRKIT_GRF_SIZE);
    discover();
    assert(read_listed(LIBRARY_PATH "/A.GRF", profiles[0]) == GRKIT_GRF_SIZE);
    assert(library_reads == 2 && !memcmp(profiles[0], b, GRKIT_GRF_SIZE));
}
static void the_library_copies_a_package_once(void)
{
    static u8 a[GRKIT_GRF_SIZE], b[GRKIT_GRF_SIZE], c[GRKIT_GRF_SIZE];
    effect_file(a, "test-a", "A");
    effect_file(b, "test-b", "B");
    effect_file(c, "test-c", "C");
    reset();
    add_text(PACKAGE_PATH, "A.GRF B.GRF\r\n");
    add_file(INBOX_PATH "/A.GRF", a, GRKIT_GRF_SIZE);
    add_file(INBOX_PATH "/B.GRF", b, GRKIT_GRF_SIZE);
    read_package_list();
    collect();
    assert(file_is(LIBRARY_PATH "/A.GRF", a, GRKIT_GRF_SIZE) && file_is(LIBRARY_PATH "/B.GRF", b, GRKIT_GRF_SIZE));
    struct card_file *imported = find_file(IMPORTED_PATH);
    assert(imported);
    u32 stamped = imported->size, time = imported->time;
    remove_file(LIBRARY_PATH "/A.GRF");
    inbox_reads = 0;
    collect();
    assert(!inbox_reads && !find_file(LIBRARY_PATH "/A.GRF"));
    find_file(INBOX_PATH "/A.GRF")->time = ++card_clock;
    find_file(INBOX_PATH "/B.GRF")->time = ++card_clock;
    collect();
    assert(inbox_reads == 2 && !find_file(LIBRARY_PATH "/A.GRF"));
    /* STAMPS.TXT has the new stamps, so the next start reads nothing. */
    assert(find_file(IMPORTED_PATH)->time == time && find_file(STAMPS_PATH)->size == stamped);
    inbox_reads = 0;
    collect();
    assert(!inbox_reads);
    /* A cut STAMPS.TXT costs the reads only; another order copies nothing. */
    find_file(STAMPS_PATH)->size = 7;
    remove_file(PACKAGE_PATH);
    add_text(PACKAGE_PATH, "B.GRF A.GRF\r\n");
    read_package_list();
    inbox_reads = 0;
    collect();
    assert(inbox_reads == 2 && !find_file(LIBRARY_PATH "/A.GRF") && find_file(IMPORTED_PATH)->time == time);
    static u8 d[GRKIT_GRF_SIZE];
    effect_file(d, "test-d", "D");
    struct card_file *inbox_b = find_file(INBOX_PATH "/B.GRF");
    memcpy(inbox_b->bytes, c, GRKIT_GRF_SIZE);
    inbox_b->time = ++card_clock;
    add_file(INBOX_PATH "/C.GRF", d, GRKIT_GRF_SIZE);
    remove_file(PACKAGE_PATH);
    add_text(PACKAGE_PATH, "B.GRF A.GRF C.GRF\r\n");
    read_package_list();
    collect();
    assert(file_is(LIBRARY_PATH "/B.GRF", c, GRKIT_GRF_SIZE) && file_is(LIBRARY_PATH "/C.GRF", d, GRKIT_GRF_SIZE));
    assert(!find_file(LIBRARY_PATH "/A.GRF"));
    /* A new version of A in the next package stays out too: IMPORTED.TXT
       still names A. */
    static u8 a2[GRKIT_GRF_SIZE];
    effect_file(a2, "test-a", "A2");
    struct card_file *inbox_a = find_file(INBOX_PATH "/A.GRF");
    memcpy(inbox_a->bytes, a2, GRKIT_GRF_SIZE);
    inbox_a->time = ++card_clock;
    struct card_file *before = find_file(IMPORTED_PATH);
    u32 copied = before->time;
    collect();
    assert(!find_file(LIBRARY_PATH "/A.GRF") && find_file(IMPORTED_PATH)->time != copied);
    reset();
}
/* collect: an effect that the person deleted stays out of each later
   package, also after a package that does not list it, also when a power
   loss cuts DELETED.TXT, until the phone adds it again. A library file that
   does not open for another reason than a missing file is not deleted, nor
   is one that a power loss during the copy lost. */
static void set_package(const char *list)
{
    if (find_file(PACKAGE_PATH)) remove_file(PACKAGE_PATH);
    add_text(PACKAGE_PATH, list);
    read_package_list();
}
static void set_inbox(const char *path, const u8 *bytes)
{
    struct card_file *f = find_file(path);
    memcpy(f->bytes, bytes, GRKIT_GRF_SIZE);
    f->time = ++card_clock;
}
static void a_deleted_effect_stays_deleted(void)
{
    static u8 a[GRKIT_GRF_SIZE], a2[GRKIT_GRF_SIZE], a3[GRKIT_GRF_SIZE], b[GRKIT_GRF_SIZE], b2[GRKIT_GRF_SIZE];
    effect_file(a, "test-a", "A");
    effect_file(a2, "test-a", "A2");
    effect_file(a3, "test-a", "A3");
    effect_file(b, "test-b", "B");
    effect_file(b2, "test-b", "B2");
    reset();
    add_file(INBOX_PATH "/A.GRF", a, GRKIT_GRF_SIZE);
    add_file(INBOX_PATH "/B.GRF", b, GRKIT_GRF_SIZE);
    set_package("A.GRF B.GRF\r\n");
    collect();
    remove_file(LIBRARY_PATH "/A.GRF");
    set_package("B.GRF\r\n");
    set_inbox(INBOX_PATH "/B.GRF", b2);
    collect();
    assert(file_is(LIBRARY_PATH "/B.GRF", b2, GRKIT_GRF_SIZE) && !find_file(LIBRARY_PATH "/A.GRF"));
    set_package("A.GRF B.GRF\r\n");
    set_inbox(INBOX_PATH "/A.GRF", a2);
    find_file(DELETED_PATH)->size = 3;
    collect();
    assert(!find_file(LIBRARY_PATH "/A.GRF"));
    add_file(LIBRARY_PATH "/A.GRF", a, GRKIT_GRF_SIZE);
    set_inbox(INBOX_PATH "/A.GRF", a3);
    collect();
    assert(file_is(LIBRARY_PATH "/A.GRF", a3, GRKIT_GRF_SIZE));
    set_inbox(INBOX_PATH "/A.GRF", a2);
    unreadable_path = LIBRARY_PATH "/A.GRF";
    collect();
    unreadable_path = 0;
    assert(file_is(LIBRARY_PATH "/A.GRF", a2, GRKIT_GRF_SIZE));
    set_inbox(INBOX_PATH "/A.GRF", a);
    lost_path = LIBRARY_PATH "/A.GRF";
    collect();
    lost_path = 0;
    assert(!find_file(LIBRARY_PATH "/A.GRF"));
    collect();
    assert(file_is(LIBRARY_PATH "/A.GRF", a, GRKIT_GRF_SIZE));
    reset();
}
/* The settings of the user modes (runtime/install_recipes.h:
   install_dial_sets): INSTALL restores each word as the file of the loader
   has it, the values of the user modes and the row of P/Av/Tv/M too. A set with
   more pairs than the header holds stays out, and a word above
   GRKIT_DIAL_SET_VALUE_MAX has more digits than a value of the file. */
static u32 set_word_at(u32 header, u32 u, u32 w) { return word(header + GRKIT_HOST_DIAL_SETS + 4 * (u * GRKIT_DIAL_SET_WORDS + w)); }
static void the_sets_of_the_user_modes_restore(void)
{
    const u32 header = MEMORY_BASE + 0xc0000U;
    char text[4096];
    u32 at = 0;
    const u32 key = GRKIT_DIAL_SET_KEY_BASE;
    /* U1: two pairs, the effect, and Fn; U2: a count that no set has; U3:
       one pair, and a word out of range. */
    const u32 pairs[][2] = {
        {key + GRKIT_DIAL_SET_COUNT, 3},
        {key + GRKIT_DIAL_SET_CORE, GRKIT_DIAL_SET_EFFECT | 0x1234},
        {key + GRKIT_DIAL_SET_FN, 4711},
        {key + GRKIT_DIAL_SET_PAIR, 123456789},
        {key + GRKIT_DIAL_SET_PAIR + 1, 2},
        {key + GRKIT_DIAL_SET_PAIR + 2, 987654321},
        {key + GRKIT_DIAL_SET_WORDS - 1, 5},
        {key + GRKIT_DIAL_SET_KEY_STRIDE + GRKIT_DIAL_SET_COUNT, GRKIT_DIAL_SET_PAIRS + 2},
        {key + GRKIT_DIAL_SET_KEY_STRIDE + GRKIT_DIAL_SET_CORE + 2, 4},
        {key + 2 * GRKIT_DIAL_SET_KEY_STRIDE + GRKIT_DIAL_SET_COUNT, 2},
        {key + 2 * GRKIT_DIAL_SET_KEY_STRIDE + GRKIT_DIAL_SET_PAIR, 55},
        {key + 2 * GRKIT_DIAL_SET_KEY_STRIDE + GRKIT_DIAL_SET_PAIR + 1, GRKIT_DIAL_SET_VALUE_MAX},
        {key + 2 * GRKIT_DIAL_SET_KEY_STRIDE + GRKIT_DIAL_SET_CORE + 1, GRKIT_DIAL_SET_VALUE_MAX + 1},
        /* U2 applies its snapshot, whose slot has the name of fingerprint
           88; P/Av/Tv/M Off. */
        {GRKIT_DIAL_SLOT_KEY_BASE + GRKIT_DIAL_SLOT_WORDS + GRKIT_DIAL_SLOT_VALUE, GRKIT_DIAL_VALUE_SNAPSHOT},
        {GRKIT_DIAL_SLOT_KEY_BASE + GRKIT_DIAL_SLOT_WORDS + GRKIT_DIAL_SLOT_NAME, 88},
        {GRKIT_DIAL_SLOT_KEY_BASE + GRKIT_DIAL_SLOT_WORDS * GRKIT_DIAL_USER_MODES, 1},
    };
    for (u32 i = 0; i < sizeof pairs / sizeof pairs[0]; ++i)
        at += (u32)snprintf(text + at, sizeof text - at, "%u\r\n%u\r\n", pairs[i][0], pairs[i][1]);
    reset();
    for (u32 k = 0; k < GRKIT_HOST_HEADER_SIZE; k += 4) store(header + k, 0xa5a5a5a5U);
    add_text(DIAL_SETS_PATH, text);
    install_dial_sets(header);
    assert(set_word_at(header, 0, GRKIT_DIAL_SET_COUNT) == 3 && set_word_at(header, 0, GRKIT_DIAL_SET_FN) == 4711);
    assert(set_word_at(header, 0, GRKIT_DIAL_SET_CORE) == (GRKIT_DIAL_SET_EFFECT | 0x1234));
    assert(set_word_at(header, 0, GRKIT_DIAL_SET_PAIR) == 123456789 && set_word_at(header, 0, GRKIT_DIAL_SET_PAIR + 1) == 2);
    assert(set_word_at(header, 0, GRKIT_DIAL_SET_PAIR + 2) == 987654321 && !set_word_at(header, 0, GRKIT_DIAL_SET_PAIR + 3));
    assert(set_word_at(header, 0, GRKIT_DIAL_SET_WORDS - 1) == 5 && !set_word_at(header, 0, GRKIT_DIAL_SET_TONING));
    for (u32 w = 0; w < GRKIT_DIAL_SET_WORDS; ++w) assert(!set_word_at(header, 1, w));
    assert(set_word_at(header, 2, GRKIT_DIAL_SET_COUNT) == 2 && set_word_at(header, 2, GRKIT_DIAL_SET_PAIR) == 55);
    assert(set_word_at(header, 2, GRKIT_DIAL_SET_PAIR + 1) == GRKIT_DIAL_SET_VALUE_MAX);
    assert(!set_word_at(header, 2, GRKIT_DIAL_SET_CORE + 1));
    /* The user modes: U2 as the file has it, U1 and U3 without an entry 0;
       then the row of P/Av/Tv/M. */
    assert(word(header + GRKIT_HOST_DIAL_SHARED_OFF) == 1);
    for (u32 w = 0; w < GRKIT_HOST_DIAL_SLOTS_WORDS; ++w) {
        static const u32 slots[GRKIT_DIAL_SLOT_WORDS] = {GRKIT_DIAL_VALUE_SNAPSHOT, 88};
        u32 u = w / GRKIT_DIAL_SLOT_WORDS;
        assert(word(header + GRKIT_HOST_DIAL_SLOTS + 4 * w) == (u == 1 ? slots[w % GRKIT_DIAL_SLOT_WORDS] : 0));
    }
    /* The words around the sets stay; the count of changes stays 0, so the
       loader does not save. */
    assert(word(header + GRKIT_HOST_DIAL_SETS - 4) == 0xa5a5a5a5U);
    assert(word(header + GRKIT_HOST_DIAL_SETS + 4 * GRKIT_HOST_DIAL_SETS_WORDS - 4) == 0);
    assert(word(header + GRKIT_HOST_DIAL_SHARED_OFF + 4) == 0xa5a5a5a5U ||
           GRKIT_HOST_DIAL_SHARED_OFF + 4 == GRKIT_HOST_HEADER_SIZE);
    /* USERMODE.TMP, which a save cut by the power leaves, when the file is
       missing; without both, no set. */
    reset();
    for (u32 k = 0; k < GRKIT_HOST_HEADER_SIZE; k += 4) store(header + k, 0);
    add_text(DIAL_SETS_TMP_PATH, text);
    install_dial_sets(header);
    assert(set_word_at(header, 0, GRKIT_DIAL_SET_COUNT) == 3 && set_word_at(header, 2, GRKIT_DIAL_SET_PAIR) == 55);
    reset();
    install_dial_sets(header);
    for (u32 u = 0; u < GRKIT_DIAL_USER_MODES; ++u) assert(!set_word_at(header, u, GRKIT_DIAL_SET_COUNT));
    assert(!word(header + GRKIT_HOST_DIAL_SHARED_OFF));
}

/* INSTALL publishes a baseline after restores, before any App edits. The
   same collector as the runtime writes every field, including zero values,
   without counting restored content as a new edit. */
static void install_captures_the_complete_persistence_baseline(void)
{
    const u32 header = MEMORY_BASE + 0xc0000U, record = header + GRKIT_HOST_HEADER_SIZE;
    volatile u32 *h, *p;
    reset();
    add_module(PACKAGE_MODULES_PATH, "FIRST.GRM", &(struct spec){.id = "FIRST", .order = 1, .uses = {"CORE.ASPECT"}});
    assert(install() == 0);
    h = (volatile u32 *)at(header);
    p = (volatile u32 *)at(services_block + SERVICES_PERSIST);
    h[GRKIT_HOST_MODULE_SETTINGS / 4] = ARRAY_AT;
    h[GRKIT_HOST_RECORDS / 4] = record;
    h[GRKIT_HOST_COUNT / 4] = 1;
    h[GRKIT_HOST_ACTIVE / 4] = record;
    h[GRKIT_HOST_CROP / 4] = 3;
    h[GRKIT_HOST_BORDER / 4] = 2;
    *(volatile u16 *)at(record + GRKIT_RECORD_CODE) = 0x8123;
    at(record + GRKIT_RECORD_PARAMETERS)[0] = 2;
    at(record + GRKIT_RECORD_PARAMETERS + 1)[0] = 3;
    at(record + GRKIT_RECORD_TONING)[0] = 4;
    for (u32 i = 0; i < GRKIT_PERSIST_WORDS; ++i) p[i] = 0xa5a5a5a5U;
    persist_baseline(h, p);
    assert(!p[GRKIT_PERSIST_REQUEST / 4] && !p[GRKIT_PERSIST_READY / 4] && !p[GRKIT_PERSIST_RELEASE / 4]);
    assert(p[GRKIT_PERSIST_REVISION / 4] == 1 && !persist_capture(h, p));
    assert(p[GRKIT_PERSIST_CORE / 4 + GRKIT_CORE_TONE - GRKIT_CORE_SETTING_BASE] == 0x8123);
    assert(p[GRKIT_PERSIST_CORE / 4 + GRKIT_CORE_CROP - GRKIT_CORE_SETTING_BASE] == 3);
    assert(p[GRKIT_PERSIST_CORE / 4 + GRKIT_CORE_BORDER - GRKIT_CORE_SETTING_BASE] == 2);
    assert(p[GRKIT_PERSIST_EFFECT_COUNT / 4] == 1 && p[GRKIT_PERSIST_EFFECTS / 4] == 0x123);
    assert(p[GRKIT_PERSIST_EFFECTS / 4 + 1] == 29 && p[GRKIT_PERSIST_EFFECTS / 4 + 2] == 4);
    for (u32 i = GRKIT_PERSIST_EFFECT_WORDS; i < GRKIT_PERSIST_EFFECTS_WORDS; ++i)
        assert(!p[GRKIT_PERSIST_EFFECTS / 4 + i]);
    assert(p[GRKIT_PERSIST_MODULE_COUNT / 4] == word(ARRAY_AT));
    for (u32 i = 0; i < word(ARRAY_AT); ++i) {
        u32 id = word(ARRAY_AT + 4 * SETTINGS_ENTRY(i));
        assert(p[GRKIT_PERSIST_MODULES / 4 + 2 * i] == id);
        assert(p[GRKIT_PERSIST_MODULES / 4 + 2 * i + 1] == (id ? word(ARRAY_AT + 4 * SETTINGS_ENTRY(i) + 4) : 0));
    }
    for (u32 i = word(ARRAY_AT) * GRKIT_PERSIST_MODULE_WORDS; i < GRKIT_PERSIST_MODULES_WORDS; ++i)
        assert(!p[GRKIT_PERSIST_MODULES / 4 + i]);
}

/* Planning and installing read each module file once on Linux, and a fresh
   plan drops the cache so updated files are re-read. */
static void install_reads_each_module_once_and_reloads_on_next_plan(void)
{
    reset();
    add_module(PACKAGE_MODULES_PATH, "FIRST.GRM", &(struct spec){.id = "FIRST", .order = 1, .uses = {"CORE.ASPECT"}});
    add_module(MODULES_PATH, "SECOND.GRM", &(struct spec){.id = "SECOND", .order = 2, .uses = {"CORE.CROP"}});
    assert(install() == 0);
    assert(module_reads == 2);
    remove_file(MODULES_PATH "/SECOND.GRM");
    add_module(MODULES_PATH, "SECOND.GRM", &(struct spec){.id = "SECOND", .order = 0, .uses = {"CORE.CROP"}});
    module_reads = 0;
    assert(install() == 0);
    assert(module_reads == 2);
    expect_modules((const char *[]){"SECOND.GRM", "FIRST.GRM"}, (const u32[]){1, 0}, 2);
}

/* read_manage_copy() and install_dial_sets() share one read of USERMODE.TXT. */
static void read_manage_copy_and_install_dial_sets_read_usermode_once(void)
{
    const u32 header = MEMORY_BASE + 0xc0000U;
    char text[128];
    snprintf(text, sizeof text, "%u\r\n%u\r\n%u\r\n%u\r\n",
             GRKIT_DIAL_SET_KEY_BASE + GRKIT_DIAL_SET_COUNT, 1U,
             GRKIT_DIAL_SET_KEY_BASE + GRKIT_DIAL_SET_PAIR, id_of("FIRST.SWITCH"));
    reset();
    add_text(DIAL_SETS_PATH, text);
    read_manage_copy();
    install_dial_sets(header);
    assert(dial_reads == 1);
    assert(set_word_at(header, 0, GRKIT_DIAL_SET_COUNT) == 1);
    assert(set_word_at(header, 0, GRKIT_DIAL_SET_PAIR) == id_of("FIRST.SWITCH"));
}

static void *run(void *unused)
{
    (void)unused;
    imported_lines_give_the_hash_of_an_unchanged_file();
    a_discover_reads_each_effect_once();
    a_monochrome_camera_lists_only_monochrome_effects();
    the_library_copies_a_package_once();
    a_deleted_effect_stays_deleted();
    the_package_list_leaves_out_effects();
    an_effect_with_a_taken_code_does_not_install();
    indicators_resolve_settings_and_preserve_shared_descriptors();
    indicators_reject_conflicts_overflow_and_used_value_ranges();
    legacy_tone_icon_is_only_for_old_module_abi();
    modules_come_from_both_folders_in_header_order();
    more_modules_than_the_list_holds_are_counted();
    a_full_list_keeps_the_package_modules();
    safe_mode_loads_no_module();
    a_bad_module_keeps_the_others();
    module_code_follows_the_actual_core();
    code_overflow_leaves_camera_memory_unchanged();
    the_budget_counts_the_services_block();
    install_writes_the_settings_and_the_contexts();
    setting_defaults_and_saved_zero();
    framing_mode_state_survives_install_planning();
    install_settings_page();
    install_used_row_order();
    install_color_only_rows();
    a_color_only_module_needs_a_color_camera();
    a_module_needs_the_points_of_the_build();
    install_group_page();
    the_switch_stops_each_module();
    the_dial_installs_with_the_core();
    enable_at_start_decides_the_switch();
    the_copy_in_the_file_of_the_user_modes_decides_the_switch();
    layer_conditions_resolve_shared_and_optional_settings();
    layers_follow_their_order_and_filters_their_stage();
    the_module_list_shows_each_result();
    the_layers_and_filters_fill_their_slots();
    settings_rows_of_used_settings();
    the_fn_setting_of_a_page_gets_its_handle();
    a_setting_of_a_module_that_did_not_link_is_missing();
    the_recipes_restore_and_import_once();
    recipes_keep_their_ids();
    the_sets_of_the_user_modes_restore();
    install_captures_the_complete_persistence_baseline();
    install_reads_each_module_once_and_reloads_on_next_plan();
    read_manage_copy_and_install_dial_sets_read_usermode_once();
    reset();
    return 0;
}
int main(void)
{
    pthread_attr_t attributes;
    pthread_t thread;
    assert(!pthread_attr_init(&attributes) && !pthread_attr_setstack(&attributes, test_stack, sizeof test_stack));
    assert(!pthread_create(&thread, &attributes, run, 0) && !pthread_join(thread, 0));
    return 0;
}
