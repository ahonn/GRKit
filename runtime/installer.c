#include "abi.h"
/* GRKit installer. Native selection state is read-only. */
typedef unsigned char u8;
typedef unsigned short u16;
typedef unsigned int u32;
/* kind 1: a reservation after the decoded RTOS image. BOOT does not reload
   it, so it can keep the previous session's code after a restart. */
struct patch { u32 address, size, kind; const u8 *before; u8 *after; };
#include "relocation.h"
#include "module_payload.h"
#include "grf.h"
#include "module_link.h"
#include "setting_table.h"
/* The layout of the effect list (no menu functions without MENU_TEXT). */
#include "effects.h"
/* The layout of the state of the core services. */
#include "services.h"
#include "install_status.h"
#include "control_mailbox.h"

/* RTOS_NATIVE builds the installer into the RTOS-side loader of
   runtime/fastboot/, whose backend.c serves the same calls without Linux. */
#ifdef RTOS_NATIVE
/* The loader runs from FAST_BASE up to RTOS_EXECUTABLE_END (fast.ld), so the
   code of GRKit ends before it. */
#define CODE_END FAST_BASE
#else
#define CODE_END RTOS_EXECUTABLE_END
#endif
#ifdef RTOS_NATIVE
extern long syscall6(u32 number, u32 a, u32 b, u32 c, u32 d, u32 e, u32 f);
#else
static long syscall6(u32 number, u32 a, u32 b, u32 c, u32 d, u32 e, u32 f)
{
    register u32 r0 __asm__("r0") = a;
    register u32 r1 __asm__("r1") = b;
    register u32 r2 __asm__("r2") = c;
    register u32 r3 __asm__("r3") = d;
    register u32 r4 __asm__("r4") = e;
    register u32 r5 __asm__("r5") = f;
    register u32 r7 __asm__("r7") = number;
    __asm__ volatile("svc 0" : "+r"(r0) : "r"(r1), "r"(r2), "r"(r3),
                     "r"(r4), "r"(r5), "r"(r7) : "memory", "cc");
    return (long)r0;
}
#endif
/* The loader script allocates one array before the planned ones: the array
   of the firmware identity words and the fast-boot head (runtime::fast). */
#define ARRAY_LEAD 1U
#define ARRAYS (ARRAY_TABLE + ARRAY_LEAD * 8U)
static volatile u8 *mapping;
/* One profile more than MAX_COUNT shows that the effects do not all fit. */
static u8 profiles[MAX_COUNT + 1][GRKIT_GRF_MAX_SIZE];
static u8 temporary[GRKIT_GRF_MAX_SIZE];
static u8 directory_entries[4096];
/* The plan (runtime/abi.h: GRKIT_PLAN_*): the header, the installed
   effects, then the listed effects. On the RTOS side it is also the bytes of
   the RAM file of the plan (runtime/fastboot/backend.c), so it is in the
   kept data, which lasts from SCAN to INSTALL, and the fast-boot file holds
   the plan once. INSTALL only reads it, so a retry finds it unchanged. */
#ifdef RTOS_NATIVE
static u8 plan[GRKIT_PLAN_HEADER_SIZE + MAX_COUNT * GRKIT_GRF_MAX_SIZE + EFFECTS_LISTED * GRKIT_PLANNED_EFFECT_SIZE]
    __attribute__((section(".fast_keep"), aligned(8)));
_Static_assert(sizeof(plan) == FAST_PLAN_MAX, "The plan of the fast-boot file is grkit-core PLAN_MAX_SIZE");
u8 *const install_plan = plan;
#else
static u8 plan[GRKIT_PLAN_HEADER_SIZE + MAX_COUNT * GRKIT_GRF_MAX_SIZE + EFFECTS_LISTED * GRKIT_PLANNED_EFFECT_SIZE];
#endif
static u32 count, size, icon_chunks;
/* The package folder holds the core, the package list, the package modules,
   and the inbox of the package effects. GRKIT holds the data of the person:
   the state, the report, the effects library, and the modules that the
   person adds. A copy of a new package, by replace or by merge, therefore
   keeps the data. An update over Wi-Fi has its own folder, with its core, its
   modules, and its list of them (use_package_of); the effects, their list,
   and the files of each start stay in the package folder. */
static const char library_path[] = LIBRARY_PATH;
static const char inbox_path[] = INBOX_PATH;
static const char package_path[] = PACKAGE_PATH;
static const char imported_path[] = IMPORTED_PATH;
static const char stamps_path[] = STAMPS_PATH;
static const char deleted_path[] = DELETED_PATH, deleted_tmp_path[] = DELETED_TMP_PATH;
static const char data_path[] = DATA_PATH;
static const char ram_plan_path[] = RAM_PLAN_PATH;
/* The result files of the Linux steps. On the RTOS side, the loader reads
   the plan header and the status from the script array. */
#ifndef RTOS_NATIVE
static const char plan_path[] = PLAN_PATH;
static const char plan_tmp[] = PLAN_TMP_PATH;
static const char lock_path[] = LOCK_PATH;
static const char done_path[] = DONE_PATH;
static const char failed_path[] = FAILED_PATH;
#endif
/* A marker file of the safe mode or of the profile is NAME or NAME.TXT, as
   a text editor adds the extension. */
static const char safe_path[] = SAFE_PATH, safe_text_path[] = SAFE_TEXT_PATH;
static const char profile_path[] = PROFILE_PATH, profile_text_path[] = PROFILE_TEXT_PATH;
static const char state_path[] = STATE_PATH;
static const char state_tmp_path[] = STATE_TMP_PATH;
/* The folder of GRKit 1.2: INSTALL reads its state file when GRKIT has none,
   and copies its effects when GRKIT has no effects library. */
static const char legacy_state_path[] = LEGACY_STATE_PATH;
static const char legacy_state_tmp_path[] = LEGACY_STATE_TMP_PATH;
static const char legacy_effects_path[] = LEGACY_EFFECTS_PATH;
static const char report_path[] = REPORT_PATH;
static const char relocation_path[] = RELOCATION_PATH;
static volatile u8 *at(u32 physical) { return mapping + physical - MAP_BASE; }
static u32 word(u32 p) { return *(volatile u32 *)at(p); }
static void store(u32 p, u32 v) { *(volatile u32 *)at(p) = v; }
#define PERSIST_HALF(p,o) (*(volatile u16 *)at((p)+(o)))
#define PERSIST_BYTE(p,o) (at((p)+(o))[0])
#define PERSIST_SETTINGS(h) ((h)[GRKIT_HOST_MODULE_SETTINGS/4] ? (volatile u32 *)at((h)[GRKIT_HOST_MODULE_SETTINGS/4]) : (volatile u32 *)0)
#include "persist_view.h"
#include "install_io.h"
#define GRKIT_GRF_EMBEDDED
#include "grf.c"
#include "catalog.h"
#include "directory.h"
_Static_assert(DIRECTORY_UNREADABLE == STATUS_LIBRARY_UNREADABLE && DIRECTORY_BAD_RECORD == STATUS_LIBRARY_BAD_RECORD,
               "A failed listing reports its status");
_Static_assert(GRM_BAD_FILE > STATUS_OTHER_BUILD, "The module statuses follow the install statuses");
#include "state.h"
#define TONING_HALF(address) (*(volatile u16 *)at(address))
#include "toning.h"
#define KEEP_HALF(address) (*(volatile u16 *)at(address))
#define KEEP_BYTE(address) (*(volatile u8 *)at(address))
#define KEEP_WORD(address) (*(volatile u32 *)at(address))
#include "keep_color.h"
/* The native types of the build (module_payload.h), as the core has them. */
#ifdef NATIVE_HEADER
#include NATIVE_HEADER
#endif
#include "manage.h"
/* The effect files that GRKit lists (runtime/effects.h): the head of each
   profile, which holds its ID and name, its file name, its status at this
   start, and its choice in the GRKit tab of MENU: Off in bit 0, and its position
   + 1, or 0 for the default place, above. SCAN lists them in ID order, then
   orders them by their choices. */
#define LISTED_HEAD 64U
_Static_assert(GRKIT_PLANNED_HEAD_WORDS * 4 == LISTED_HEAD && GRKIT_PLANNED_FILE_WORDS * 4 >= CATALOG_NAME_SIZE,
               "The plan holds the head and the file name of each listed effect");
static u8 listed[EFFECTS_LISTED + 1][LISTED_HEAD];
static char names[EFFECTS_LISTED + 1][CATALOG_NAME_SIZE];
static u32 listed_count, listed_status[EFFECTS_LISTED], listed_choice[EFFECTS_LISTED];
/* The record of each listed effect, or EFFECTS_NO_RECORD. */
static u32 listed_record[EFFECTS_LISTED];
/* A path in the library: the folder, '/', an 8.3 name, and NUL. */
#define PATH_MAX_OF(a, b) (sizeof(a) > sizeof(b) ? sizeof(a) : sizeof(b))
#define EFFECT_PATH_SIZE (PATH_MAX_OF(legacy_effects_path, PATH_MAX_OF(library_path, inbox_path)) + CATALOG_NAME_SIZE)
#ifdef RTOS_NATIVE
/* The calls of the RTOS backend, such as FAST_FILE_STAMP. */
#include "fastboot/calls.h"
#endif
#include "install_library.h"
#include "install_effects.h"
/* The artwork tiles of the usable modules (plan_modules). Their icon slots
   follow the effect icons. */
static u32 module_tiles;
static void layout(void)
{
    size = GRKIT_HOST_HEADER_SIZE + count * GRKIT_RECORD_SIZE;
    icon_chunks = (count + HOST_ICON_COUNT + module_tiles + ICONS_PER_CHUNK - 1) / ICONS_PER_CHUNK;
}
static u32 chunk_count(u32 chunk)
{
    u32 left = count + HOST_ICON_COUNT + module_tiles - chunk * ICONS_PER_CHUNK;
    return left < ICONS_PER_CHUNK ? left : ICONS_PER_CHUNK;
}
#include "install_plan.h"
/* The plan header goes to the card on Linux, where the loader reads it. On
   the RTOS side, the loader calls SCAN once and reads the header from the
   script array (runtime/fastboot/backend.c), so SCAN writes no plan file. */
static void plan_files_close(long fd)
{
#ifndef RTOS_NATIVE
    syscall6(6, fd, 0, 0, 0, 0, 0);
    syscall6(10, (u32)plan_tmp, 0, 0, 0, 0, 0);
#else
    (void)fd;
#endif
}
static int scan(void)
{
#ifndef RTOS_NATIVE
    /* An earlier attempt of this power-on wrote the plan: the loader deletes
       it at power-on. A second plan would replace it in a rename, which the
       camera's Linux does not do. */
    long fd = syscall6(5, (u32)plan_path, 0x8800, 0, 0, 0, 0);
    if (fd >= 0) { syscall6(6, fd, 0, 0, 0, 0, 0); return 0; }
    /* O_EXCL: the loader resends SCAN until a plan appears, so attempts can
       overlap. Only the attempt that creates the temporary plan moves the
       inbox and lists the effects. */
    fd = syscall6(5, (u32)plan_tmp, 0xc1, 0600, 0, 0, 0);
    if (fd == -17) return STATUS_BUSY;
    if (fd < 0) return STATUS_PLAN_WRITE;
#else
    long fd = -1;
#endif
    /* The marker files of the safe mode and of the profile. */
    safe_mode = present(safe_path) || present(safe_text_path);
    profile_mode = present(profile_path) || present(profile_text_path);
    /* The modules first: the effects install only for a module that uses
       CORE.TONE. */
    plan_modules();
    collect();
    int status = discover();
    if (status) {
        plan_files_close(fd);
        return status;
    }
    plan_array();
    layout();
    u32 effects_at = GRKIT_PLAN_HEADER_SIZE + count * GRKIT_GRF_MAX_SIZE;
    put32(plan + GRKIT_PLAN_MAGIC, GRKIT_PLAN_MAGIC_VALUE); put32(plan + GRKIT_PLAN_COUNT, count);
    put32(plan + GRKIT_PLAN_HEADER_WORDS, size / 4); put32(plan + GRKIT_PLAN_ICON_CHUNKS, icon_chunks);
    put32(plan + GRKIT_PLAN_SIZE, effects_at + listed_count * GRKIT_PLANNED_EFFECT_SIZE);
    put32(plan + GRKIT_PLAN_MODULE_WORDS, module_words);
    put32(plan + GRKIT_PLAN_MODULE_TILES, module_tiles);
    put32(plan + GRKIT_PLAN_MODES, (safe_mode ? GRKIT_PLAN_SAFE : 0) | (profile_mode ? GRKIT_PLAN_PROFILE : 0));
    put32(plan + GRKIT_PLAN_OVERFLOW, overflow_count);
    put32(plan + GRKIT_PLAN_LISTED, listed_count);
    for (u32 i = 0; i < count; ++i)
        copy(plan + GRKIT_PLAN_HEADER_SIZE + i * GRKIT_GRF_MAX_SIZE, profiles[i], GRKIT_GRF_MAX_SIZE);
    for (u32 i = 0; i < listed_count; ++i) {
        u8 *entry = plan + effects_at + i * GRKIT_PLANNED_EFFECT_SIZE;
        zero(entry, GRKIT_PLANNED_EFFECT_SIZE);
        copy(entry + GRKIT_PLANNED_HEAD, listed[i], LISTED_HEAD);
        copy(entry + GRKIT_PLANNED_FILE, (const u8 *)names[i], CATALOG_NAME_SIZE);
        put32(entry + GRKIT_PLANNED_STATUS, listed_status[i]);
        put32(entry + GRKIT_PLANNED_CHOICE, listed_choice[i]);
        put32(entry + GRKIT_PLANNED_RECORD, listed_record[i]);
    }
    /* The whole plan goes to RAM, then only its header to the card. The
       loader starts INSTALL when the header appears on the card, so INSTALL
       always finds the whole plan. A card write of the whole plan takes about
       0.35 s on a camera. On the RTOS side, the RAM is that of the fast-boot
       file (runtime/fastboot/backend.c). */
    u32 done = 0, total = effects_at + listed_count * GRKIT_PLANNED_EFFECT_SIZE;
    if (!write_file(ram_plan_path, plan, total)) {
        plan_files_close(fd);
        return STATUS_PLAN_WRITE;
    }
#ifdef RTOS_NATIVE
    (void)done;
#else
    while (done < GRKIT_PLAN_HEADER_SIZE) {
        long n = syscall6(4, fd, (u32)(plan + done), GRKIT_PLAN_HEADER_SIZE - done, 0, 0, 0);
        if (n <= 0) break;
        done += n;
    }
    if (syscall6(6, fd, 0, 0, 0, 0, 0) < 0 || done < GRKIT_PLAN_HEADER_SIZE ||
        syscall6(38, (u32)plan_tmp, (u32)plan_path, 0, 0, 0, 0) < 0) {
        syscall6(10, (u32)plan_tmp, 0, 0, 0, 0, 0);
        return STATUS_PLAN_WRITE;
    }
#endif
    print("GR_MODULE_SCANNED "); number(count); print("\n");
    return 0;
}
static int sync_alias(u32 address, u32 n)
{
    __asm__ volatile("dsb sy" ::: "memory");
    return syscall6(0xf0002, (u32)at(address), (u32)at(address + n), 0, 0, 0, 0) == 0;
}
/* A native icon: its descriptor, then the pixels, 40 x 40 or less. The
   descriptor gives the pixels as an offset in words from `pixels`, the base
   of the icon drawer. */
#ifdef GRKIT_ICON_DESCRIPTOR_12
/* Width and a valid flag, height, and the pixel offset. */
#define ICON_PIXELS 12
#else
/* Height and width, then the pixel offset. */
#define ICON_PIXELS 8
#endif
static void icon_sized(u32 icon, u32 pixels, u32 width, u32 height)
{
#ifdef GRKIT_ICON_DESCRIPTOR_12
    store(icon, width << 16 | 1);
    store(icon + 4, height);
    store(icon + 8, (icon + ICON_PIXELS - pixels) / 4);
#else
    store(icon, height << 16 | width);
    store(icon + 4, (icon + ICON_PIXELS - pixels) / 4);
#endif
}
static void icon_header(u32 icon, u32 pixels) { icon_sized(icon, pixels, 40, 40); }
static int heap(u32 p, u32 n)
{
    return !(p & 3) && p >= HEAP_MIN && n <= HEAP_END - HEAP_MIN && p <= HEAP_END - n;
}
/* The extension points of the usable modules. Only their patches change
   the firmware. */
static u32 needed_points;
/* The extension points whose firmware code the running build does not hold
   as the pinned build does (relocate). Their patches do not install, and a
   module that needs one does not load (GRM_POINT_UNAVAILABLE). */
static u32 dropped_points;
/* The points that GRKit itself needs whatever the modules: the GRKit
   tab of MENU, the mode dial, and the shooting screen. */
#define CORE_POINTS (POINT_MENU_PAGE | POINT_MODE_DIAL | POINT_VIEWFINDER_OVERLAY)
/* patch_points[i]: the extension points that need patch i, or 0 for code that
   each installation publishes. */
static int applies(u32 i)
{
    if (patch_points[i] & dropped_points) return 0;
    return !patch_points[i] || (patch_points[i] & needed_points);
}
static void publish(struct patch *p, const u8 *bytes)
{
    if (p->size == 4) store(p->address, get32(bytes));
    else copy(at(p->address), bytes, p->size);
    __asm__ volatile("dsb sy" ::: "memory");
}
/* Relocation of the private code to the running build of the firmware
   version (relocation.h). The report of a failure goes to INSTALL.ERR. */
static u32 window_at[RELOCATION_WINDOW_COUNT];
static struct relocation_state relocation;
static u32 read_word(u32 address) { return word(address); }
/* The window addresses that a search of the running build found, kept in
   RELOC.BIN of the data folder: four key words, then the address of each
   window. A later start checks the windows at these addresses instead of a
   search, which takes seconds on a camera (runtime/relocation.h). The key
   names the firmware build and the windows of this runtime: an address of 0
   says that the search did not find an optional window, which is true only
   for the windows that it searched. */
#define HINT_MAGIC 0x524b5247U
#define HINT_KEY 4U
static u32 hint_words[HINT_KEY + RELOCATION_WINDOW_COUNT];
static u32 relocation_key(void)
{
    u32 sum = 0x811c9dc5U;
    for (u32 w = 0; w < relocation_tables.window_count; ++w) {
        const struct relocation_window *window = &relocation_tables.windows[w];
        u32 fields[4] = {window->start, window->first, (u32)window->count << 16 | window->probe,
                         (u32)window->region << 8 | window->search};
        for (u32 i = 0; i < 4 + (u32)window->count; ++i) {
            sum ^= i < 4 ? fields[i] : relocation_tables.words[window->first + i - 4];
            sum *= 0x01000193U;
        }
    }
    return sum;
}
static void hint_key(void)
{
    hint_words[0] = HINT_MAGIC; hint_words[1] = RELOCATION_WINDOW_COUNT;
    hint_words[2] = word(RTOS_IDENTITY); hint_words[3] = relocation_key();
}
static const u32 *load_relocation_hint(void)
{
    u32 key[HINT_KEY];
    hint_key();
    copy((u8 *)key, (const u8 *)hint_words, sizeof(key));
    if (read_text(relocation_path, (u8 *)hint_words, sizeof(hint_words)) == (long)sizeof(hint_words) &&
        equal((const u8 *)hint_words, (const u8 *)key, sizeof(key)))
        return hint_words + HINT_KEY;
    return 0;
}
static void prepare_relocation(void)
{
    relocation.read = read_word;
    relocation.window_at = window_at;
    relocation.symbol_at = relocated;
    relocation.hint = 0;
    relocation.load_hint = load_relocation_hint;
    relocation.optional = window_optional;
    relocation.required = 0;
}
/* After a search: its addresses for the next start. */
static void keep_relocation(void)
{
    if (!relocation.searched) return;
    hint_key();
    copy((u8 *)(hint_words + HINT_KEY), (const u8 *)window_at, RELOCATION_WINDOW_COUNT * 4);
    long made = syscall6(39, (u32)data_path, 0755, 0, 0, 0, 0);
    if (made < 0 && made != -17) return;
    write_file(relocation_path, (const u8 *)hint_words, sizeof(hint_words));
}
static u32 symbol_delta(u32 symbol) { return relocation_delta(&relocation_tables, &relocation, symbol); }
static u32 pair_value(u32 address)
{
    u32 low = word(address), high = word(address + 4);
    return (((high >> 4) & 0xf000U) | (high & 0xfffU)) << 16 | ((low >> 4) & 0xf000U) | (low & 0xfffU);
}
/* After a resolve that failed: whether each symbol that did not resolve
   serves extension points only (symbol_points), which then drop. Another
   build of the version can differ in the firmware code of a hook, and the
   rest of GRKit still installs. SCAN --try runs only on a full resolve
   (relocation_found), so a package still picks its own build first. */
static int relocation_partial(void)
{
    u32 dropped;
    if (!relocation_dropped(&relocation_tables, &relocation, symbol_points, &dropped) || (dropped & CORE_POINTS))
        return 0;
    dropped_points = dropped;
    return 1;
}
static int relocation_prechecked;
static int relocate(void)
{
    dropped_points = 0;
    if (!relocation_prechecked) {
        prepare_relocation();
        if (!relocation_resolve(&relocation_tables, &relocation) && !relocation_partial()) return STATUS_RELOCATION;
        keep_relocation();
    }
    /* Patched firmware can keep data after the image end that the startup
       literals give, where the private code goes. */
    for (u32 i = 0; i < GUARD_PAIR_COUNT; ++i) {
        u32 value = pair_value(relocated[guard_symbols[i]]);
        if (value >= relocation.image_end && value < RELOCATION_DATA_START) return STATUS_TAIL_USED;
    }
    for (u32 i = 0; i < PATCH_COUNT; ++i) {
        if (patch_symbols[i] == RELOCATION_NONE || (patch_points[i] & dropped_points)) continue;
        patches[i].address += symbol_delta(patch_symbols[i]);
        if (patches[i].kind) continue;
        /* A stock branch, or a MOVW or MOVT of a firmware address, can
           change when code or data moves, so only its masked bits must be
           equal (patch_compare). Other stock words must be equal. Rollback
           restores the running bytes. */
        u8 *before = (u8 *)patches[i].before;
        u32 live = word(patches[i].address), stock = get32(before);
        if (patch_compare[i] ? relocation_mask(live) != relocation_mask(stock) : live != stock) return STATUS_STOCK_BYTES;
        put32(before, live);
    }
    for (u32 i = 0; i < RELOCATION_REFERENCE_COUNT; ++i) {
        const u32 *r = relocation_references + i * 4;
        u32 patch = r[0], site = patch_symbols[patch];
        if (patch_points[patch] & dropped_points) continue;
        if (r[1] + 4 > patches[patch].size ||
            !relocation_move(patches[patch].after + r[1], r[3], symbol_delta(r[2]), symbol_delta(site)))
            return STATUS_RELOCATION;
    }
    return 0;
}
/* SCAN wrote the plan at this power-on, and the loader allocated the arrays
   for it. INSTALL takes the effects from the plan, so that both steps install
   the same effects. */
/* Which check of the plan failed with STATUS_PLAN (PLAN_CHECK_*), and the
   value of this INSTALL for a layout check. REPORT.TXT names them, and the
   RTOS backend gives them to the loader, which writes them to BOOT.TXT. */
#define PLAN_CHECK_FILE 1U
#define PLAN_CHECK_HEADER 2U
#define PLAN_CHECK_CARD 3U
#define PLAN_CHECK_SIZE 4U
#define PLAN_CHECK_LISTED 5U
#define PLAN_CHECK_PROFILE 6U
#define PLAN_CHECK_WORDS 7U
#define PLAN_CHECK_CHUNKS 8U
#define PLAN_CHECK_MODULE_WORDS 9U
#define PLAN_CHECK_MODULE_TILES 10U
u32 install_plan_check, install_plan_value;
static int plan_failed(u32 check, u32 value)
{
    install_plan_check = check;
    install_plan_value = value;
    return STATUS_PLAN;
}
/* The plan of this start from RAM. Its header must be the header on the card,
   which the loader allocated the arrays from. */
static int read_plan(void)
{
    u32 have = 0; long got = 0; u8 extra, header[GRKIT_PLAN_HEADER_SIZE];
    long fd = syscall6(5, (u32)ram_plan_path, 0x8800, 0, 0, 0, 0);
    if (fd < 0) return plan_failed(PLAN_CHECK_FILE, 0);
    while (have < sizeof(plan)) {
        got = syscall6(3, fd, (u32)(plan + have), sizeof(plan) - have, 0, 0, 0);
        if (got <= 0) break;
        have += (u32)got;
    }
    if (have == sizeof(plan)) got = syscall6(3, fd, (u32)&extra, 1, 0, 0, 0);
    syscall6(6, fd, 0, 0, 0, 0, 0);
    if (got < 0 || (have == sizeof(plan) && got) || have < GRKIT_PLAN_HEADER_SIZE ||
        get32(plan + GRKIT_PLAN_MAGIC) != GRKIT_PLAN_MAGIC_VALUE) return plan_failed(PLAN_CHECK_HEADER, have);
#ifdef RTOS_NATIVE
    /* The loader allocated the arrays from the header of this plan in its
       script array, so no card header exists. */
    (void)header;
#else
    if (read_text(plan_path, header, sizeof(header)) != (long)sizeof(header) || !equal(header, plan, sizeof(header)))
        return plan_failed(PLAN_CHECK_CARD, 0);
#endif
    count = get32(plan + GRKIT_PLAN_COUNT);
    safe_mode = get32(plan + GRKIT_PLAN_MODES) & GRKIT_PLAN_SAFE;
    profile_mode = (get32(plan + GRKIT_PLAN_MODES) & GRKIT_PLAN_PROFILE) != 0;
    overflow_count = get32(plan + GRKIT_PLAN_OVERFLOW);
    listed_count = get32(plan + GRKIT_PLAN_LISTED);
    u32 effects_at = GRKIT_PLAN_HEADER_SIZE + count * GRKIT_GRF_MAX_SIZE;
    if (count > MAX_COUNT || listed_count > EFFECTS_LISTED || have != effects_at + listed_count * GRKIT_PLANNED_EFFECT_SIZE ||
        get32(plan + GRKIT_PLAN_SIZE) != have || get32(plan + GRKIT_PLAN_MODES) > (GRKIT_PLAN_SAFE | GRKIT_PLAN_PROFILE))
        return plan_failed(PLAN_CHECK_SIZE, have);
    for (u32 i = 0; i < listed_count; ++i) {
        const u8 *entry = plan + effects_at + i * GRKIT_PLANNED_EFFECT_SIZE;
        copy(listed[i], entry + GRKIT_PLANNED_HEAD, LISTED_HEAD);
        copy((u8 *)names[i], entry + GRKIT_PLANNED_FILE, CATALOG_NAME_SIZE);
        names[i][CATALOG_NAME_SIZE - 1] = 0;
        listed[i][CATALOG_ID + GRKIT_GRF_ID_MAX] = 0;
        listed_status[i] = get32(entry + GRKIT_PLANNED_STATUS);
        listed_choice[i] = get32(entry + GRKIT_PLANNED_CHOICE);
        listed_record[i] = get32(entry + GRKIT_PLANNED_RECORD);
        if (listed_status[i] > EFFECT_CODE_TAKEN || listed_choice[i] >= EFFECT_CHOICE_VALUES ||
            (listed_record[i] != EFFECTS_NO_RECORD && listed_record[i] >= count)) return plan_failed(PLAN_CHECK_LISTED, i);
    }
    for (u32 i = 0; i < count; ++i) {
        copy(profiles[i], plan + GRKIT_PLAN_HEADER_SIZE + i * GRKIT_GRF_MAX_SIZE, GRKIT_GRF_MAX_SIZE);
        u32 bytes = get32(profiles[i] + 8);
        if ((bytes != GRKIT_GRF_SIZE && bytes != GRKIT_GRF_MAX_SIZE) || !valid_profile(profiles[i], bytes)) return plan_failed(PLAN_CHECK_PROFILE, i);
    }
    return 0;
}
/* Whether the camera has a monochrome sensor, as GR IV Monochrome: the sensor
   color byte of the current model record is 1. A build without the model
   record (MODEL_RECORD), or a record that is not set, counts as color. */
static int monochrome_camera(void)
{
#ifdef MODEL_RECORD
    u32 record = word(MODEL_RECORD);
    return record >= RELOCATION_RTOS_BASE && record < relocation.image_end && at(record + MODEL_SENSOR_COLOR)[0] == 1;
#else
    return 0;
#endif
}
/* The camera and the firmware version that it shows, for REPORT.TXT. The
   RTOS identity word holds the version of the firmware file: the major
   version in its low byte, the minor version in the next. The build names the
   camera of each identity that it knows (rtos_cameras). After relocation
   (with_record), a build with a model record reads the model and the version
   that the model shows from it. Other builds name an HDF model as its base
   model, whose firmware it runs. It reads the firmware memory, so it runs
   while that is mapped; the report is written after the mapping ends. */
static const char *camera_name, *camera_model = "";
static u32 camera_major, camera_minor, camera_read;
static void read_camera(int with_record)
{
    u32 identity = word(RTOS_IDENTITY);
    camera_major = identity & 0xff;
    camera_minor = (identity >> 8) & 0xff;
    camera_read = 1;
#if RTOS_IDENTITY_COUNT
    const char *name = rtos_cameras;
    for (u32 i = 0; i < RTOS_IDENTITY_COUNT; ++i) {
        if (identity == rtos_identities[i]) { camera_name = name; break; }
        while (*name) ++name;
        ++name;
    }
#endif
#ifdef MODEL_RECORD
    u32 record = with_record ? word(MODEL_RECORD) : 0;
    if (camera_name && record >= RELOCATION_RTOS_BASE && record + MODEL_VERSION + 4 <= relocation.image_end) {
        u32 version = word(record + MODEL_VERSION), number = word(record + MODEL_NUMBER);
        camera_major = version >> 24;
        camera_minor = (version >> 16) & 0xff;
        camera_model = number == MODEL_MONOCHROME ? " Monochrome" : number == MODEL_HDF ? " HDF" : "";
    }
#else
    (void)with_record;
#endif
}
/* The number of the camera (camera_model of runtime/sdk/grkit.h) by its name
   in rtos_cameras (crates/grkit-core/src/camera.rs). */
static u32 camera_number(void)
{
    static const char names[][8] = {"GR III", "GR IIIx", "GR IV"};
    for (u32 i = 0; camera_name && i < sizeof(names) / sizeof(names[0]); ++i) {
        u32 n = 0;
        while (names[i][n] && names[i][n] == camera_name[n]) ++n;
        if (!names[i][n] && !camera_name[n]) return i == 2 && monochrome_camera() ? 4 : i + 1;
    }
    return 0;
}
#include "install_modules.h"
#ifndef RTOS_NATIVE
/* The value behind new recipe IDs (runtime/recipe_id.h). INSTALL runs as a
   Linux process, which cannot read the generic timer: CNTPCT is undefined in
   user mode (SIGILL). It takes CLOCK_MONOTONIC from clock_gettime instead. */
static u32 install_id_source(u32 *high)
{
    u32 time[2] = {0, 0};
    syscall6(263, 1, (u32)time, 0, 0, 0, 0);
    *high = time[0];
    return time[1];
}
#define RECIPE_ID_SOURCE(high) install_id_source(high)
#endif
#include "install_recipes.h"
/* ---- State (runtime/state.h) ----------------------------------------------
   A missing STATE.TXT reads STATE.TMP, which a save that the power cut
   left. */
static void read_state(void)
{
    static u8 text[STATE_TEXT_MAX];
    long n = read_text(state_path, text, sizeof(text));
    if (n < 0) n = read_text(state_tmp_path, text, sizeof(text));
    if (n >= 0) {
        state_parse(&saved_state, text, n);
        return;
    }
    /* The first start after an update from GRKit 1.2: its values, under the
       current keys. The loader saves them in GRKIT at once. */
    static const u32 from[] = {LEGACY_STATE_FROM}, to[] = {LEGACY_STATE_TO};
    n = read_text(legacy_state_path, text, sizeof(text));
    if (n < 0) n = read_text(legacy_state_tmp_path, text, sizeof(text));
    state_parse(&saved_state, text, n);
    state_translate(&saved_state, from, to, LEGACY_STATE_COUNT, PARAMETER_KEY_BASE);
}
/* Cached metadata of the installed effect records (populated by write_records),
   so apply_state avoids re-reading uncached /dev/mem for each effect. */
static u16 record_codes[MAX_COUNT];
static u8 record_mono[MAX_COUNT], record_tone_slot[MAX_COUNT];

/* Restore the values of the capabilities that loaded modules use, the saved
   module settings in `table` (0 without one), and the Fn adjustments of the
   records. The recipes have their own file (runtime/install_recipes.h). */
static void apply_state(u32 base, u32 table)
{
    static const u32 ids[] = {CORE_STATE_IDS};
    static const u16 words[] = {GRKIT_CORE_SETTING_WORDS}, values[] = {GRKIT_CORE_SETTING_VALUES};
    u32 value;
    _Static_assert(sizeof(ids) / sizeof(ids[0]) == CORE_STATE_COUNT, "a state key for each keyed capability");
    for (u32 k = 0; k < CORE_STATE_COUNT; ++k) {
        /* UI-only keys (no firmware points) always restore: ADJ open preference
           and the last GRKit root module. Module capabilities still need a
           loaded module that uses them. */
        if ((core_setting_points[k] && !(capabilities_used >> k & 1)) ||
            !state_value(&saved_state, ids[k], &value)) continue;
        if (k == GRKIT_CORE_TONE - GRKIT_CORE_SETTING_BASE) {
            /* The effect is its ImageTone code. */
            for (u32 i = 0; i < count; ++i) {
                u32 record = base + GRKIT_HOST_HEADER_SIZE + i * GRKIT_RECORD_SIZE;
                if (record_codes[i] == value) store(base + GRKIT_HOST_ACTIVE, record);
            }
        } else if (value < values[k]) store(base + words[k], value);
    }
    /* ADJ exited from GRKit on the last power-on: the next ADJ that opens
       opens GRKit (RETURN_POWERON in runtime/menu.c). An ADJ that is open
       now stays as it is. */
    if (word(base + GRKIT_HOST_ADJ_OPEN) >= 1) store(base + GRKIT_HOST_RETURN, 5);
    if (table) {
        u32 n = word(table), dirty = 0;
        for (u32 k = 0; k < n && k < GRKIT_MODULE_SETTINGS_MAX; ++k) {
            u32 entry = table + 4 * SETTINGS_ENTRY(k), id = word(entry);
            if (!id) continue;
            u32 cur = word(entry + 4), next = state_setting_value(&saved_state, id, cur, word(entry + 8));
            if (next != cur) { store(entry + 4, next); dirty = 1; }
        }
        if (dirty) sync_alias(table, 4 * SETTINGS_WORDS(n));
    }
    /* The adjustments of an effect: base-9 digits, the first lowest. A
       Solarized look keeps those of GRKIT_SOLARIZED_FN, the others neutral. */
    for (u32 i = 0; i < count; ++i) {
        u32 record = base + GRKIT_HOST_HEADER_SIZE + i * GRKIT_RECORD_SIZE;
        u32 code = record_codes[i] & 0x7fffU;
        u32 taken = record_mono[i] & 4U ? GRKIT_SOLARIZED_FN : 0x1ffU;
        if (!state_value(&saved_state, PARAMETER_KEY_BASE + code, &value) || value > PARAMETER_VALUE_MAX) continue;
        for (u32 d = 0; d < 9; ++d) {
            at(record + GRKIT_RECORD_PARAMETERS + d)[0] = (u8)(taken >> d & 1U ? value % 9 : 0);
            value /= 9;
        }
    }
    /* The Toning of each native look with its own curves in a slot. */
    u32 tail = word(base + GRKIT_HOST_TAIL);
    for (u32 i = 0; i < count; ++i) {
        u32 slot = record_tone_slot[i];
        u32 code = record_codes[i] & 0x7fffU;
        if (!slot || !state_value(&saved_state, TONING_KEY_BASE + code, &value) || value > 8) continue;
        u32 record = base + GRKIT_HOST_HEADER_SIZE + i * GRKIT_RECORD_SIZE;
        at(record + GRKIT_RECORD_TONING)[0] = (u8)value;
        toning_curves(record + GRKIT_RECORD_CURVES,
            tail + GRKIT_TONE_CURVES + (slot - 1) * GRKIT_TONE_SLOT_SIZE, toning_value(value));
        store(base + GRKIT_HOST_CURVE_CHANGES, word(base + GRKIT_HOST_CURVE_CHANGES) + 1);
    }
    /* The kept color of each monochrome effect, which the same key keeps, in
       the look of Partial Color Base, which the settings table now holds. */
    u32 look = 0;
    if (table && module_list && word(module_list + MANAGE_KEEP_LOOK))
        look = word(table + 4 * SETTINGS_ENTRY(word(module_list + MANAGE_KEEP_LOOK) - 1) + 4);
    if (look >= GRKIT_KEEP_COLOR_LOOKS) look = 0;
    for (u32 i = 0; i < count; ++i) {
        u32 code = record_codes[i] & 0x7fffU;
        if (!record_mono[i] || !state_value(&saved_state, TONING_KEY_BASE + code, &value) ||
            value >= GRKIT_KEEP_COLORS) continue;
        u32 record = base + GRKIT_HOST_HEADER_SIZE + i * GRKIT_RECORD_SIZE;
        keep_color_apply(record, value, base + GRKIT_HOST_KEEP_LOOKS + look * 18, base + GRKIT_HOST_BASE_GAMMA,
                         base + GRKIT_HOST_KEEP_SCRATCH);
    }
}
/* The script arrays that the loader allocated (grkit_core::runtime::loader):
   the registry, the icon chunks, the module array, the tail, then the text
   area. */
struct arrays { u32 base, tail, text, module_array, icon_bases[MAX_CHUNKS]; };
/* Check that each array has its planned size and that no two overlap. */
static int check_arrays(struct arrays *a)
{
    if (*(volatile u16 *)at(ARRAY_COUNT) != ARRAY_LEAD + 3 + icon_chunks + (module_words != 0) || word(ARRAYS) != size / 4) return STATUS_ARRAYS;
    u32 base = a->base = word(ARRAYS + 4), *icon_bases = a->icon_bases;
    if (!heap(base, size)) return STATUS_ARRAY_MEMORY;
    for (u32 i = 0; i < icon_chunks; ++i) {
        u32 bytes = chunk_count(i) * ICON_STRIDE;
        u32 ptr = word(ARRAYS + (i + 1) * 8 + 4);
        if (word(ARRAYS + (i + 1) * 8) != bytes / 4 || !heap(ptr, bytes) ||
            (ptr < base + size && base < ptr + bytes)) return STATUS_ARRAY_MEMORY;
        for (u32 j = 0; j < i; ++j)
            if (ptr < icon_bases[j] + chunk_count(j) * ICON_STRIDE && icon_bases[j] < ptr + bytes) return STATUS_ARRAY_MEMORY;
        icon_bases[i] = ptr;
    }
    /* The module array follows the icon chunks. */
    u32 module_array = a->module_array = 0;
    if (module_words) {
        u32 entry = ARRAYS + (1 + icon_chunks) * 8, bytes = module_words * 4;
        module_array = a->module_array = word(entry + 4);
        if (word(entry) != module_words || !heap(module_array, bytes) ||
            (module_array < base + size && base < module_array + bytes)) return STATUS_ARRAY_MEMORY;
        for (u32 j = 0; j < icon_chunks; ++j)
            if (module_array < icon_bases[j] + chunk_count(j) * ICON_STRIDE && icon_bases[j] < module_array + bytes) return STATUS_ARRAY_MEMORY;
    }
    /* The tail follows the other arrays and overlaps none of them. */
    u32 tail = a->tail = word(ARRAYS + (2 + icon_chunks + (module_words != 0) - 1) * 8 + 4);
    if (word(ARRAYS + (2 + icon_chunks + (module_words != 0) - 1) * 8) != GRKIT_TAIL_SIZE / 4 ||
        !heap(tail, GRKIT_TAIL_SIZE) || (tail < base + size && base < tail + GRKIT_TAIL_SIZE) ||
        (module_array && tail < module_array + module_words * 4 && module_array < tail + GRKIT_TAIL_SIZE)) return STATUS_ARRAY_MEMORY;
    for (u32 j = 0; j < icon_chunks; ++j)
        if (tail < icon_bases[j] + chunk_count(j) * ICON_STRIDE && icon_bases[j] < tail + GRKIT_TAIL_SIZE) return STATUS_ARRAY_MEMORY;
    /* The text area follows the tail and overlaps no other array. */
    u32 entry = ARRAYS + (2 + icon_chunks + (module_words != 0)) * 8;
    u32 text = a->text = word(entry + 4);
    if (word(entry) != GRKIT_TEXT_AREA_SIZE / 4 || !heap(text, GRKIT_TEXT_AREA_SIZE) ||
        (text < base + size && base < text + GRKIT_TEXT_AREA_SIZE) ||
        (text < tail + GRKIT_TAIL_SIZE && tail < text + GRKIT_TEXT_AREA_SIZE) ||
        (module_array && text < module_array + module_words * 4 && module_array < text + GRKIT_TEXT_AREA_SIZE)) return STATUS_ARRAY_MEMORY;
    for (u32 j = 0; j < icon_chunks; ++j)
        if (text < icon_bases[j] + chunk_count(j) * ICON_STRIDE && icon_bases[j] < text + GRKIT_TEXT_AREA_SIZE) return STATUS_ARRAY_MEMORY;
    return 0;
}

/* The .data values of the running image are those at its copy source. */
#define INITIAL(address) ((address) - RELOCATION_DATA_START + relocation.data_source)
/* Check that the firmware is in the state that INSTALL expects: the language
   table, the Standard record and the type tables, the stock bytes of each
   patch, and the native settings. */
static int check_firmware(void)
{
    /* The tail after the RTOS image has no stock bytes to check. On a camera it
       holds the noise of uninitialized DRAM after power-on, or the code of an
       earlier GRKit session, so its content cannot show that it is free. The
       guards of the relocation detect a firmware that extends the image into
       it. */
    if (word(ENGLISH_SLOT) != word(INITIAL(ENGLISH_SLOT))) return STATUS_LANGUAGE_NOT_READY;
#ifndef GRKIT_NO_IMAGE_CONTROL
    /* The record is unchanged since startup and has the pinned layout. */
    if (!equal(at(STOCK_RECORD), (const u8 *)at(INITIAL(STOCK_RECORD)), 68)) return STATUS_STOCK_RECORD;
    for (u32 i = 0; i < 68; i += 4)
        if (relocation_mask(word(STOCK_RECORD + i)) != relocation_mask(get32(stock_record + i))) return STATUS_STOCK_RECORD;
    for (u32 i = 0; i < 4; ++i) {
        if (word(STOCK_RECORD + 68 + i * 4) == relocated[initialized_symbols[i]]) continue;
        return equal(at(STOCK_RECORD + 68), (const u8 *)at(INITIAL(STOCK_RECORD + 68)), 16) ? STATUS_RECORD_NOT_READY : STATUS_STOCK_RECORD;
    }
#endif
    /* No firmware code refers to the RTOS tail, so earlier GRKit code there is
       overwritten. Every other patch must still find its stock bytes. */
    for (u32 i = 0; i < PATCH_COUNT; ++i)
        if (!patches[i].kind && applies(i) && !equal(at(patches[i].address), patches[i].before, patches[i].size)) return STATUS_STOCK_BYTES;
#ifndef GRKIT_NO_IMAGE_CONTROL
    /* Each table is unchanged since startup and has the pinned layout, and
       entry 11 of the first one is the Standard record. */
    for (u32 i = 0; i < 3; ++i) {
        if (!equal(at(TABLE_ADDRESS(i)), (const u8 *)at(INITIAL(TABLE_ADDRESS(i))), TABLE_BYTES)) return STATUS_TONE_TABLES;
        for (u32 j = 0; j < TABLE_BYTES; j += 4)
            if (relocation_mask(word(TABLE_ADDRESS(i) + j)) !=
                relocation_mask(get32(stock_tables + i * TABLE_BYTES + j))) return STATUS_TONE_TABLES;
    }
    if (word(TABLE_ADDRESS(0) + 11 * 4) != STOCK_RECORD) return STATUS_TONE_TABLES;
    /* Reject stale native types; never attempt an in-place settings repair. */
    u32 domain = word(SETTINGS_DOMAIN);
    if (!heap(domain, 0x51c)) return STATUS_SETTINGS_NOT_READY;
    u32 control = word(domain + 0x518);
    if (!heap(control, 4)) return STATUS_SETTINGS_NOT_READY;
    u32 payload = word(control);
    if (!heap(payload, SETTINGS_IC_TYPE + 1) || at(payload + SETTINGS_IC_TYPE)[0] >= IC_TYPE_COUNT) return STATUS_SETTINGS_NOT_READY;
#endif
    return 0;
}

/* The base of the icon pixel offsets of the camera, or 0 when the camera
   has not drawn an icon yet. */
static u32 icon_pixels(void)
{
#ifdef ICON_DRAWER_SLOT
    /* The icon drawer exists after the first icon draw. Its first word is the
       base of icon pixel offsets, which can lie outside the mapping. */
    u32 drawer = word(ICON_DRAWER_SLOT);
    if (!heap(drawer, 4)) return 0;
    u32 pixels = word(drawer);
    if ((pixels & 3) || !pixels) return 0;
#else
    u32 pixels = word(ICON_PIXEL_BASE_SLOT);
    if ((pixels & 3) || pixels < MAP_BASE || pixels >= HEAP_MIN) return 0;
#endif
    return pixels;
}

/* Write the header, clear the icon chunks, and copy the menu text and the
   live-view labels into the tail. */
static void write_header(const struct arrays *a)
{
    u32 base = a->base, tail = a->tail;
    /* write_records copies a complete zero-initialized buffer for each record,
       and write_host_icons / write_records / install_modules overwrite each
       used icon slot (and zero unused/partial ones), so zero only the header. */
    zero(at(base), GRKIT_HOST_HEADER_SIZE);
    store(base + GRKIT_HOST_COUNT, count); store(base + GRKIT_HOST_RECORDS, base + GRKIT_HOST_HEADER_SIZE);
    store(base + GRKIT_HOST_TAIL, tail);
    store(base + GRKIT_HOST_TEXT_AREA, a->text);
    store(base + GRKIT_HOST_MAGIC, GRKIT_HOST_MAGIC_VALUE); store(base + GRKIT_HOST_VERSION, GRKIT_HOST_VERSION_VALUE);
    /* The next still live view shows that GRKit has loaded (runtime/framing.c). */
    store(base + GRKIT_HOST_LOAD_CUE, 1);
    /* The shot ring of the picture hooks (runtime/picture.c) starts empty. The
       tail holds noise after power-on, and after a soft reset the ring of the
       last start, whose keys a new shot could match. */
    zero(at(tail + GRKIT_SHOT_RING), GRKIT_SHOT_ENTRY + GRKIT_SHOT_ENTRIES * GRKIT_SHOT_STRIDE);
    zero(at(tail + GRKIT_CANVAS_TABLE), GRKIT_CANVAS_ENTRIES * GRKIT_CANVAS_ENTRY_SIZE);
    /* No softened curves yet (runtime/processing.h: .Lsoft_curves): noise could
       match the tag of an entry. */
    for (u32 i = 0; i < GRKIT_SOFT_ENTRIES; ++i) zero(at(tail + GRKIT_SOFT_CURVES + i * GRKIT_SOFT_ENTRY_SIZE), GRKIT_SOFT_TAG);
    for (u32 i = 0; i < icon_chunks; ++i)
        store(base + GRKIT_HOST_ICON_CHUNKS + i * 4, a->icon_bases[i]);
    /* The menu text, then the labels, in the text area (runtime/abi.h). */
    _Static_assert(MAX_COUNT <= GRKIT_TEXT_RECORDS, "Menu text has no summary slot for each record");
    _Static_assert(MENU_TEXT_BYTES <= GRKIT_TEXT_SUMMARY, "Menu text table overlaps the summaries");
    u32 text = a->text;
    copy(at(text), menu_text, MENU_TEXT_BYTES);
    _Static_assert(LABELS_BYTES <= GRKIT_LABELS_SIZE, "Live-view labels exceed their area");
    copy(at(text + GRKIT_TEXT_SIZE), overlay_labels, LABELS_BYTES);
}

#ifndef GRKIT_NO_IMAGE_CONTROL
static u8 record_buf[GRKIT_RECORD_SIZE] __attribute__((aligned(4)));
/* Write the record, the menu summaries, and the icon of each effect. */
static void write_records(const struct arrays *a, u32 pixels)
{
    u32 tone_slots = 0;
    u32 base = a->base, text = a->text;
    const u32 *icon_bases = a->icon_bases;
    /* The look matrix of each look of Partial Color (runtime/keep_color.h): the
       coefficients of the record of its type in the type table. A look that
       the build does not have takes the matrix of Standard. */
    {
        static const u8 codes[] = {NATIVE_TYPE_CODES};
        static const u8 looks[] = GRKIT_KEEP_COLOR_LOOK_TYPES;
        u16 keep_looks[GRKIT_KEEP_COLOR_LOOKS * 9];
        for (u32 t = 0; t < GRKIT_KEEP_COLOR_LOOKS; ++t) {
            u32 code = codes[looks[t]] == 0xffU ? codes[0] : codes[looks[t]];
            u32 matrix = word(word(TABLE_ADDRESS(0) + code * 4) + 4);
            for (u32 i = 0; i < 9; ++i)
                keep_looks[t * 9 + i] = *(volatile u16 *)at(matrix + i * 2);
        }
        copy(at(base + GRKIT_HOST_KEEP_LOOKS), (const u8 *)keep_looks, sizeof keep_looks);
        /* The Standard base gamma, through which Partial Color places the hue
           sectors of a kept color for the curves of each record. */
        copy(at(base + GRKIT_HOST_BASE_GAMMA), (const u8 *)at(BASE_GAMMA), 512);
    }
    u8 stock_rec[GRKIT_RECORD_COEFFICIENTS] __attribute__((aligned(4)));
    copy(stock_rec, (const u8 *)at(STOCK_RECORD), GRKIT_RECORD_COEFFICIENTS);
    u32 stock_ma = word(TABLE_ADDRESS(1) + 11 * 4);
    u32 stock_ma_12 = word(stock_ma + 12), stock_ma_20 = word(stock_ma + 20);
    const u16 *menu_table = (const u16 *)menu_text;
    for (u32 i = 0; i < count; ++i) {
        u32 record = base + GRKIT_HOST_HEADER_SIZE + i * GRKIT_RECORD_SIZE;
        const u8 *profile = profiles[i];
        u32 features = get32(profile + GRKIT_GRF_FEATURES);
        u32 flags = get32(profile + GRKIT_GRF_FLAGS);
        zero(record_buf, GRKIT_RECORD_SIZE);
        copy(record_buf, stock_rec, GRKIT_RECORD_COEFFICIENTS);
        put32(record_buf + 4, record + GRKIT_RECORD_COEFFICIENTS);
        /* The matrix and the curves, which the coefficients hold as the GRF
           does (grkit_core::abi). */
        copy(record_buf + GRKIT_RECORD_COEFFICIENTS, profile + GRKIT_GRF_MATRIX, GRKIT_GRF_ICON - GRKIT_GRF_MATRIX);
        /* Extension: features, then the post matrix, selective color, the
           film, and the reserved zero bytes. */
        copy(record_buf + GRKIT_RECORD_FEATURES, profile + GRKIT_GRF_FEATURES, GRKIT_GRF_FEATURES_SIZE);
        copy(record_buf + GRKIT_RECORD_POST, profile + GRKIT_GRF_POST, GRKIT_GRF_MATRIX - GRKIT_GRF_POST);
        if (features & (GRKIT_FEATURE_HUE | GRKIT_FEATURE_NATIVE_LOOK))
            multiaxial_into(record, record_buf, profile, stock_ma_12, stock_ma_20);
        /* Neutral Fn adjustments until the loader restores the saved ones, and
           the defaults that they change: those of feature 64, as values mod 9
           like a stored adjustment, else zero. */
        if (features & GRKIT_FEATURE_FN_DEFAULTS) {
            for (u32 k = 0; k < 9; ++k) {
                int value = (signed char)profile[GRKIT_GRF_FN_DEFAULTS + k];
                record_buf[GRKIT_RECORD_FN_DEFAULTS + k] = (u8)(value < 0 ? value + 9 : value);
            }
        }
        /* Toning (runtime/toning.h): a native look whose red or blue curve
           differs from green keeps those curves in the next tail slot, and
           starts at its own toning. */
        u8 tone_slot = 0;
        if ((features & GRKIT_FEATURE_NATIVE_LOOK) && tone_slots < GRKIT_TONE_SLOTS &&
            !(grf_equal(profile + GRKIT_GRF_CURVES, profile + GRKIT_GRF_CURVES + 512, 512) &&
              grf_equal(profile + GRKIT_GRF_CURVES + 1024, profile + GRKIT_GRF_CURVES + 512, 512))) {
            u32 slot = a->tail + GRKIT_TONE_CURVES + tone_slots * GRKIT_TONE_SLOT_SIZE;
            copy(at(slot), profile + GRKIT_GRF_CURVES, 512);
            copy(at(slot + 512), profile + GRKIT_GRF_CURVES + 1024, 512);
            tone_slot = (u8)++tone_slots;
            record_buf[GRKIT_RECORD_TONE_SLOT] = tone_slot;
        }
        /* Partial Color of a monochrome effect (runtime/keep_color.h): its gray
           row and its MultiAxial set. Off until the loader restores the saved
           color. */
        if (flags == 1) {
            copy(record_buf + GRKIT_RECORD_KEEP_COLOR, record_buf + GRKIT_RECORD_COEFFICIENTS, 6);
            keep_color_multiaxial_into(record, record_buf, stock_ma_12, stock_ma_20);
        }
        u32 n = length((const char *)profile + CATALOG_EFFECT_NAME);
        for (u32 j = 0; j < n; ++j) record_buf[GRKIT_RECORD_NAME + j * 2] = profile[CATALOG_EFFECT_NAME + j];
        /* Bit 0 renders monochrome, bit 1 keeps that the effect is
           monochrome while Partial Color renders it in color, and bit 2 marks a
           Solarized look, which takes only the Fn adjustments of
           GRKIT_SOLARIZED_FN. */
        u32 mono = flags != 1 ? 0 :
            grf_equal(profile + GRKIT_GRF_ID, (const u8 *)GRKIT_SOLARIZED_PREFIX, sizeof(GRKIT_SOLARIZED_PREFIX) - 1) ? 7 : 3;
        put32(record_buf + GRKIT_RECORD_MONOCHROME, mono);
        copy(record_buf + GRKIT_RECORD_ID, profile + GRKIT_GRF_ID, GRKIT_GRF_ID_SIZE);
        /* The grain of a look of GR IV Monochrome (runtime/picture.c): Grainy
           takes the Rough grain of GR IV firmware, and Hi-Contrast has the
           native default grain, which Grainy also takes without Rough. */
        record_buf[GRKIT_RECORD_LOOK_GRAIN] =
            grf_equal(profile + GRKIT_GRF_ID, (const u8 *)"gr4-mono-grainy", sizeof("gr4-mono-grainy")) ? 1 :
            grf_equal(profile + GRKIT_GRF_ID, (const u8 *)"gr4-mono-hi-contrast", sizeof("gr4-mono-hi-contrast")) ? 2 : 0;
        /* Resolve hash collisions in catalog order, and skip native values. */
        u32 code = effect_code(profile + GRKIT_GRF_ID), j = 0;
        while (j < i || NATIVE_CODE(code)) {
            if (!NATIVE_CODE(code) && record_codes[j] != code) { ++j; continue; }
            code = 0x8000 | ((code + 1) & 0x7fff);
            j = 0;
        }
        record_buf[GRKIT_RECORD_CODE] = (u8)code;
        record_buf[GRKIT_RECORD_CODE + 1] = (u8)(code >> 8);
        record_codes[i] = (u16)code;
        record_mono[i] = (u8)mono;
        record_tone_slot[i] = tone_slot;
        u32 slot = HOST_ICON_COUNT + i;
        u32 icon = icon_bases[slot / ICONS_PER_CHUNK] + (slot % ICONS_PER_CHUNK) * ICON_STRIDE;
        put32(record_buf + GRKIT_RECORD_ICON, icon);
        copy(at(record), record_buf, GRKIT_RECORD_SIZE);
        /* The Image Control summary in each language: the prefix, then the name. */
        u32 m = n < CATALOG_EFFECT_NAME_MAX ? n : CATALOG_EFFECT_NAME_MAX;
        for (u32 language = 0; language < GRKIT_TEXT_LANGUAGES; ++language) {
            u16 summary_buf[GRKIT_SUMMARY_UNITS] __attribute__((aligned(4)));
            const u16 *prefix = menu_table + menu_table[language * GRKIT_TEXT_STRINGS + TEXT_IMAGE_PREFIX] / 2;
            u32 k = 0;
            for (; prefix[k]; ++k) summary_buf[k] = prefix[k];
            for (u32 p = 0; p < m; ++p) summary_buf[k + p] = profile[CATALOG_EFFECT_NAME + p];
            summary_buf[k + m] = 0;
            u32 units = k + m + 1;
            if ((units & 1U) && units < GRKIT_SUMMARY_UNITS) summary_buf[units++] = 0;
            copy(at(text + GRKIT_TEXT_SUMMARY + (language * GRKIT_TEXT_RECORDS + i) * GRKIT_SUMMARY_UNITS * 2),
                 (const u8 *)summary_buf, units * 2);
        }
        icon_header(icon, pixels);
        copy(at(icon + ICON_PIXELS), profile + GRKIT_GRF_ICON, GRKIT_GRF_ICON_SIZE);
    }
}
#endif

static void write_host_icons(const struct arrays *a, u32 pixels)
{
    u32 base = a->base;
    /* Host artwork does not consume an effect record or a native settings ID.
       It comes first in chunk 0, in the slots of grkit_core::abi::HOST_ICONS
       (GRKIT_ICON_SLOT_*). The "ft" and "16" labels of the manual focus scale
       are SCALE_LABEL_WIDTH x SCALE_LABEL_HEIGHT. */
    _Static_assert(HOST_ICON_COUNT == GRKIT_HOST_ICON_COUNT, "The loader and abi.h count the same host icons");
    for (u32 i = 0; i < GRKIT_ICON_SLOT_BATTERY; ++i) {
        u32 icon = a->icon_bases[0] + i * ICON_STRIDE;
        u32 label = i == GRKIT_ICON_SLOT_SCALE_FEET || i == GRKIT_ICON_SLOT_SCALE_SIXTEEN;
        /* The tiles of recipes start as the tile without a caption. */
        static const u8 *const artwork[GRKIT_ICON_SLOT_BATTERY] = {
            [GRKIT_ICON_SLOT_OFF] = off_pixels,
            [GRKIT_ICON_SLOT_GRKIT] = grkit_pixels,
            [GRKIT_ICON_SLOT_VERSION] = version_pixels,
            [GRKIT_ICON_SLOT_MODULES] = modules_pixels,
            [GRKIT_ICON_SLOT_MODULES_OFF] = modules_off_pixels,
            [GRKIT_ICON_SLOT_ROTATE] = rotate_pixels,
            [GRKIT_ICON_SLOT_SCALE_FEET] = scale_feet_pixels,
            [GRKIT_ICON_SLOT_SCALE_SIXTEEN] = scale_sixteen_pixels,
            [GRKIT_ICON_SLOT_RECIPE_TILE ... GRKIT_ICON_SLOT_RECIPE_CARDS + GRKIT_ICON_SLOTS_RECIPE_CARDS - 1] =
                recipe_card_pixels,
            [GRKIT_ICON_SLOT_UPDATE] = update_pixels,
            [GRKIT_ICON_SLOT_MODULES_UPDATE] = modules_update_pixels,
            [GRKIT_ICON_SLOT_TAB] = tab_current_pixels,
            [GRKIT_ICON_SLOT_TAB + 1] = tab_focused_pixels,
            [GRKIT_ICON_SLOT_TAB + 2] = tab_other_pixels,
        };
        u32 bytes = label ? SCALE_LABEL_WIDTH * SCALE_LABEL_HEIGHT * 4 : 6400;
        if (label) icon_sized(icon, pixels, SCALE_LABEL_WIDTH, SCALE_LABEL_HEIGHT);
        else icon_header(icon, pixels);
        copy(at(icon + ICON_PIXELS), artwork[i], bytes);
        if (ICON_PIXELS + bytes < ICON_STRIDE)
            zero(at(icon + ICON_PIXELS + bytes), ICON_STRIDE - ICON_PIXELS - bytes);
        /* The menu derives the icons after the GRKit icon from its
           address. */
        if (i == GRKIT_ICON_SLOT_OFF) store(base + GRKIT_HOST_OFF_ICON, icon);
        if (i == GRKIT_ICON_SLOT_GRKIT) store(base + GRKIT_HOST_GRKIT_ICON, icon);
    }
    _Static_assert(GRKIT_ICON_SLOT_BATTERY + GRKIT_ICON_SLOTS_BATTERY == GRKIT_HOST_ICON_COUNT,
                   "The core writes the pictures of Battery Percentage in the last host slots");
    /* The core writes the pixels of the two pictures of Battery Percentage. */
    zero(at(a->icon_bases[0] + GRKIT_ICON_SLOT_BATTERY * ICON_STRIDE), GRKIT_ICON_SLOTS_BATTERY * ICON_STRIDE);
    for (u32 i = GRKIT_ICON_SLOT_BATTERY; i < GRKIT_HOST_ICON_COUNT; i += 2)
        icon_sized(a->icon_bases[0] + i * ICON_STRIDE, pixels, 60, 40);
}

/* Link the modules and register them in the header. */
static int write_modules(const struct arrays *a, u32 pixels, u32 code)
{
    u32 base = a->base;
    int status;
    if ((status = install_modules(code, a->module_array, pixels, a->icon_bases))) return status;
    needed_points |= POINT_MENU_PAGE;
    store(base + GRKIT_HOST_MANAGE, module_list);
    store(base + GRKIT_HOST_EFFECTS, effect_list);
    store(base + GRKIT_HOST_SERVICES, services_block);
    store(base + GRKIT_HOST_MODULE_SETTINGS, a->module_array);
    store(base + GRKIT_HOST_PERSIST_WORD, (services_block + SERVICES_PERSIST - a->module_array) / 4U);
    store(base + GRKIT_HOST_CONTROL_WORD, (SERVICES_CONTROL_ADDRESS(services_block) - a->module_array) / 4U);
    store(base + GRKIT_HOST_CAPABILITIES, capabilities_running);
    store(base + GRKIT_HOST_MODULE_PAGE_COUNT, module_page_count);
    for (u32 i = 0; i < module_page_count * GRKIT_MODULE_PAGE_WORDS; ++i) store(base + GRKIT_HOST_MODULE_PAGES + i * 4, module_pages[i]);
    store(base + GRKIT_HOST_MODULE_LAYER_COUNT, module_layer_count);
    for (u32 i = 0; i < module_layer_count * 4; ++i) store(base + GRKIT_HOST_MODULE_LAYERS + i * 4, module_layers[i]);
    store(base + GRKIT_HOST_LEGACY_TONE_OWNER, module_legacy_tone_owner);
    store(base + GRKIT_HOST_INDICATOR_COUNT, module_indicator_count);
    for (u32 i = 0; i < module_indicator_count * 2; ++i) store(base + GRKIT_HOST_INDICATORS + i * 4, module_indicators[i]);
    store(base + GRKIT_HOST_MODULE_FILTER_COUNT, module_filter_count);
    for (u32 i = 0; i < module_filter_count; ++i) {
        u32 slot = base + GRKIT_HOST_MODULE_FILTERS + i * 8;
        store(slot, module_filters[i * 3]);
        store(slot + 4, module_filters[i * 3 + 1]);
    }
    return 0;
}

static void write_profile(const struct arrays *a)
{
    u32 base = a->base, tail = a->tail;
    u32 table = tail + GRKIT_PROFILE;
    zero(at(table), GRKIT_PROFILE_SIZE);
    for (u32 i = 0; i < module_count && i < GRKIT_PROFILE_MODULES; ++i) {
        u32 entry = table + i * GRKIT_PROFILE_MODULE_SIZE, n = 0;
        if (module_status[i]) continue;
        store(entry, module_code_from[i]);
        store(entry + 4, module_code_to[i]);
        char id[9];
        module_id(i, id);
        for (; id[n] && n < GRKIT_PROFILE_NAME_BYTES; ++n) at(entry + 8 + n)[0] = (u8)id[n];
    }
    store(base + GRKIT_HOST_PROFILE, table);
}

/* Install the patches. Each payload goes in before its entry branch. */
static int publish_patches(void)
{
    /* Publish payloads before entry branches. Cross-domain coherence needs device validation. */
    u32 installed = 0;
    for (; installed < PATCH_COUNT; ++installed) {
        if (!applies(installed)) continue;
        publish(&patches[installed], patches[installed].after);
        if (!sync_alias(patches[installed].address, patches[installed].size)) break;
    }
    if (installed != PATCH_COUNT) {
        int rollback_ok = 1;
        for (u32 i = installed + 1; i > 0; --i) {
            if (!applies(i - 1)) continue;
            /* A patch after the image without stock bytes was zeros. */
            if (patches[i - 1].before) publish(&patches[i - 1], patches[i - 1].before);
            else {
                zero(at(patches[i - 1].address), patches[i - 1].size);
                __asm__ volatile("dsb sy" ::: "memory");
            }
            if (!sync_alias(patches[i - 1].address, patches[i - 1].size)) rollback_ok = 0;
        }
        return rollback_ok ? STATUS_ROLLED_BACK : STATUS_ROLLBACK_FAILED;
    }
    return 0;
}

static int install(void)
{
    struct arrays arrays;
    u32 module_start;
    int status = read_plan();
    if (status) return status;
    /* The checks of the firmware read only memory, so an attempt before the
       camera is ready ends before it reads the modules from the card. */
    if ((status = relocate())) return status;
    read_camera(1);
    if ((status = check_firmware())) return status;
    u32 pixels = icon_pixels();
    if (!pixels) return STATUS_ICONS_NOT_READY;
    /* The loaded modules add the points that they need (install_modules). */
    needed_points = 0;
    /* The modules of SCAN, which the loader reserved memory for. */
    plan_modules();
    plan_array();
    layout();
    /* The layout of this INSTALL must be the one that SCAN planned. */
    if (get32(plan + GRKIT_PLAN_HEADER_WORDS) != size / 4) return plan_failed(PLAN_CHECK_WORDS, size / 4);
    if (get32(plan + GRKIT_PLAN_ICON_CHUNKS) != icon_chunks) return plan_failed(PLAN_CHECK_CHUNKS, icon_chunks);
    if (get32(plan + GRKIT_PLAN_MODULE_WORDS) != module_words) return plan_failed(PLAN_CHECK_MODULE_WORDS, module_words);
    if (get32(plan + GRKIT_PLAN_MODULE_TILES) != module_tiles) return plan_failed(PLAN_CHECK_MODULE_TILES, module_tiles);
    if ((status = plan_code(relocated[TAIL_SYMBOL], TAIL_BYTES, CODE_END, &module_start))) return status;
    if ((status = check_arrays(&arrays))) return status;
    hide_color_effects();
    write_header(&arrays);
    store(arrays.base + GRKIT_HOST_CAMERA, camera_number());
#ifndef GRKIT_NO_IMAGE_CONTROL
    write_records(&arrays, pixels);
#endif
    write_host_icons(&arrays, pixels);
    /* The GRKit tab of MENU lists each module, also when none loads, so
       the menu hooks install with a listed module. */
    if (module_count && (status = write_modules(&arrays, pixels, module_start))) return status;
    /* The profile table: the code range and the name of each module that
       loaded, and counters at 0 (the tail holds noise after power-on). */
    if (profile_mode) write_profile(&arrays);
    /* The saved values, before the hooks start (plan_modules read them). */
    apply_state(arrays.base, module_count ? arrays.module_array : 0);
    /* The recipes and those of a new package library of this camera line,
       the sets of the user modes and the copy of the switch, Enable at
       Start, and Distance Unit, then the recipes that REPORT.TXT names. */
    u32 recipe_family = target_marker[sizeof("GRKIT_TARGET=gr") - 1] == '3' ? GRKIT_RCP_FAMILY_GR3
                        : monochrome_camera() ? GRKIT_RCP_FAMILY_GR4_MONOCHROME
                                              : GRKIT_RCP_FAMILY_GR4;
    install_recipes(arrays.base, recipe_family);
    install_dial_sets(arrays.base);
    install_manage_copy(arrays.base, module_count ? arrays.module_array : 0);
    if (module_count) {
        u32 persist = services_block + SERVICES_PERSIST;
        persist_baseline((volatile u32 *)at(arrays.base), (volatile u32 *)at(persist));
        if (!sync_alias(persist, GRKIT_PERSIST_SIZE) || !remember_monochrome(arrays.module_array)) return STATUS_SYNC;
        /* The mailbox of the Wi-Fi service starts without an epoch: the
           service attaches after it finds the mailbox (control_info). */
        const u32 epoch[4]={0,0,0,0};
        u32 control=SERVICES_CONTROL_ADDRESS(services_block);
        control_init((volatile struct control_mailbox *)at(control),epoch);
#ifdef RTOS_NATIVE
        /* sync_alias of the fast path cleans only code. Clean each line of
           the mailbox once, before a producer can attach. */
        CONTROL_CLEAN((volatile void *)at(control),GRKIT_CONTROL_SIZE);
#endif
        if (!sync_alias(control, GRKIT_CONTROL_SIZE)) return STATUS_SYNC;
    }
    check_recipes(arrays.base, count, module_count ? arrays.module_array : 0, capabilities_running);
    for (u32 i = 0; i < CODE_RELOCATION_COUNT; ++i) {
        u32 patch_index = code_relocations[i * 2], offset = code_relocations[i * 2 + 1];
        put32(patches[patch_index].after + offset, arrays.base);
    }
    if (!sync_alias(arrays.base, size)) return STATUS_SYNC;
    if (!sync_alias(arrays.tail, GRKIT_TAIL_SIZE)) return STATUS_SYNC;
    for (u32 i = 0; i < icon_chunks; ++i)
        if (!sync_alias(arrays.icon_bases[i], chunk_count(i) * ICON_STRIDE)) return STATUS_SYNC;
    if ((status = publish_patches())) return status;
    print("GR_MODULE_INSTALLED "); number(count); print("\n");
    return 0;
}
#ifndef RTOS_NATIVE
/* --control-info: find the mailbox of the Wi-Fi service in a camera that
   runs GRKit, from the array table of the script interpreter. The pointers
   of a header are not enough: the whole mailbox must lie in the module
   array that the resident loader still holds. This path only reads. */
static int control_info(void)
{
    u8 required[RELOCATION_SYMBOL_COUNT];
    zero(required,sizeof(required));
    required[ARRAY_COUNT_SYMBOL]=required[ARRAY_TABLE_SYMBOL]=required[HEAP_MIN_SYMBOL]=1;
    relocation.read=read_word;
    relocation.window_at=window_at;
    relocation.symbol_at=relocated;
    relocation.required=required;
    if(!relocation_resolve(&relocation_tables,&relocation)) return STATUS_RELOCATION;
    u32 n=*(volatile u16 *)at(ARRAY_COUNT), i, module_words_live=0;
    if(n<ARRAY_LEAD+4 || n>ARRAY_LEAD+4+MAX_CHUNKS) return STATUS_NO_HEADER;
    u32 base=word(ARRAYS+4);
    if(!heap(base,GRKIT_HOST_HEADER_SIZE) || word(base+GRKIT_HOST_MAGIC)!=GRKIT_HOST_MAGIC_VALUE ||
       word(base+GRKIT_HOST_VERSION)!=GRKIT_HOST_VERSION_VALUE) return STATUS_NO_HEADER;
    u32 module=word(base+GRKIT_HOST_MODULE_SETTINGS), offset=word(base+GRKIT_HOST_CONTROL_WORD);
    u32 services=word(base+GRKIT_HOST_SERVICES);
    if(!module || !offset) return STATUS_NO_HEADER;
    for(i=ARRAY_LEAD;i<n;++i) if(word(ARRAY_TABLE+8*i+4)==module) {
        module_words_live=word(ARRAY_TABLE+8*i); break;
    }
    if(!module_words_live || module_words_live>(HEAP_END-HEAP_MIN)/4 ||
       !heap(module,module_words_live*4) || offset>module_words_live ||
       GRKIT_CONTROL_WORDS>module_words_live-offset) return STATUS_NO_HEADER;
    u32 control=module+offset*4;
    if(services<module || services>control || control!=SERVICES_CONTROL_ADDRESS(services) ||
       word(control+GRKIT_CONTROL_MAGIC)!=GRKIT_CONTROL_MAGIC_VALUE ||
       word(control+GRKIT_CONTROL_VERSION)!=GRKIT_CONTROL_VERSION_VALUE ||
       word(control+GRKIT_CONTROL_CAPACITY)!=GRKIT_CONTROL_PAYLOAD_BYTES) return STATUS_NO_HEADER;
    print("{\"headerAddress\":"); number(base);
    print(",\"mailboxAddress\":"); number(control);
    print(",\"mailboxSize\":"); number(GRKIT_CONTROL_SIZE);
    print(",\"mailboxVersion\":"); number(GRKIT_CONTROL_VERSION_VALUE);
    print(",\"epoch\":[");
    for(i=0;i<4;++i) { if(i) print(","); number(word(control+GRKIT_CONTROL_EPOCH+4*i)); }
    print("]");
    print("}\n");
    return 0;
}
static int control_discover(void)
{
    long fd=syscall6(5,(u32)"/dev/mem",0x101000,0,0,0,0);
    if(fd<0) return STATUS_NO_MEMORY;
    long mapped=syscall6(192,0,MAP_SIZE,1,1,fd,MAP_BASE>>12);
    int status=STATUS_NO_MAPPING;
    if((u32)mapped<0xfffff001U) {
        mapping=(volatile u8 *)mapped;
        status=control_info();
        syscall6(91,(u32)mapping,MAP_SIZE,0,0,0,0);
    }
    syscall6(6,fd,0,0,0,0,0);
    return status;
}
#endif
#ifdef MODULE_DIAGNOSTICS
/* Diagnostic builds can select profiles independently of the menu. */
static int select_profile(const char *id)
{
    relocation.read = read_word;
    relocation.window_at = window_at;
    relocation.symbol_at = relocated;
    if (!relocation_resolve(&relocation_tables, &relocation)) return STATUS_RELOCATION;
    u32 base = word(ARRAYS + 4);
    if (!heap(base, GRKIT_HOST_HEADER_SIZE) || word(base + GRKIT_HOST_MAGIC) != GRKIT_HOST_MAGIC_VALUE || word(base + GRKIT_HOST_VERSION) != GRKIT_HOST_VERSION_VALUE) return STATUS_NO_HEADER;
    u32 n = word(base + GRKIT_HOST_COUNT), records = word(base + GRKIT_HOST_RECORDS), selected = 0;
    if (n > MAX_COUNT || records != base + GRKIT_HOST_HEADER_SIZE || !heap(base, GRKIT_HOST_HEADER_SIZE + n * GRKIT_RECORD_SIZE)) return STATUS_NO_HEADER;
    if (!text_equal(id, "off")) {
        for (u32 i = 0; i < n; ++i) {
            u32 p = records + i * GRKIT_RECORD_SIZE;
            if (equal(at(p + GRKIT_RECORD_ID), (const u8 *)id, length(id) + 1)) { selected = p; break; }
        }
        if (!selected) return STATUS_NO_EFFECT;
    }
    store(base + GRKIT_HOST_ACTIVE, selected);
    if (!sync_alias(base, GRKIT_HOST_HEADER_SIZE)) return STATUS_SYNC;
    print("GR_MODULE_SELECTED "); print(id); print("\n");
    return 0;
}
#endif
/* Create an empty file only when it is absent. */
#ifndef RTOS_NATIVE
/* Create a result file. A nonzero status is written as decimal text, so a
   card from a camera shows why INSTALL failed. It replaces the status that
   the loader wrote before the step. A file without a status is created only
   when it is absent, so the lock admits one attempt. */
static int create(const char *path, u32 status)
{
    long fd = syscall6(5, (u32)path, status ? 0x241 : 0xc1, 0600, 0, 0, 0);
    if (fd < 0) return 0;
    if (status) {
        char text[12]; u32 n = sizeof(text) - 1, code = status;
        text[n] = '\n';
        do { text[--n] = '0' + status % 10; status /= 10; } while (status);
        syscall6(4, fd, (u32)(text + n), sizeof(text) - n, 0, 0, 0);
        /* After the status: one line for each relocation failure, with the
           reason, the window or symbol index, the pinned address, and a
           count or value (runtime/relocation.h). */
        if (code == STATUS_RELOCATION) {
            u32 shown = relocation.failures < RELOCATION_REPORT ? relocation.failures : RELOCATION_REPORT;
            for (u32 i = 0; i < shown; ++i) {
                const struct relocation_failure *f = &relocation.failure[i];
                u32 fields[4] = {f->reason, f->index, f->address, f->count};
                char line[48]; u32 m = 0;
                for (u32 k = 0; k < 4; ++k) {
                    for (int shift = 28; shift >= 0; shift -= 4)
                        line[m++] = "0123456789abcdef"[(fields[k] >> shift) & 15];
                    line[m++] = k == 3 ? '\n' : ' ';
                }
                syscall6(4, fd, (u32)line, m, 0, 0, 0);
            }
        }
    }
    syscall6(6, fd, 0, 0, 0, 0, 0);
    return 1;
}
#endif
#include "install_report.h"
/* Native state that the camera is still initializing. Other failures are final. */
static int not_ready(int status)
{
    return status == STATUS_LANGUAGE_NOT_READY || status == STATUS_RECORD_NOT_READY ||
           status == STATUS_ICONS_NOT_READY || status == STATUS_SETTINGS_NOT_READY;
}
/* A package with a runtime for each build of a camera runs its installers in
   turn (runtime::package_runtime_files). `--known` installs on a build that
   the runtime names, and exits with 48 on another build. `--try` installs on a
   build that the relocation resolves, and exits with 47 on another build.
   On another build, both read the RTOS only and leave each file as it is:
   after Linux deletes a file in the folder, the camera does not find the next
   name that it looks up there, such as the next installer. `--install` is the
   last attempt and always leaves its result. */
enum install_mode { INSTALL_LAST, INSTALL_KNOWN, INSTALL_TRY };
static int names_build(void)
{
#if RTOS_IDENTITY_COUNT
    u32 identity = word(RTOS_IDENTITY);
    for (u32 i = 0; i < RTOS_IDENTITY_COUNT; ++i)
        if (identity == rtos_identities[i]) return 1;
#endif
    return 0;
}
static int relocation_found(void)
{
    prepare_relocation();
    if (!relocation_resolve(&relocation_tables, &relocation)) return 0;
    keep_relocation();
    return 1;
}
/* Check whether the running build matches `mode` on the already-open mapping. */
static int check_build_match(enum install_mode mode)
{
    if (mode == INSTALL_KNOWN) return names_build();
    if (mode == INSTALL_TRY) {
        if (!relocation_found()) return 0;
        relocation_prechecked = 1;
        return 1;
    }
    return 1;
}
#ifdef RTOS_NATIVE
__attribute__((used)) int grkit_install_entry(u32 argc, char **argv)
{
    int status = STATUS_USAGE;
#else
__attribute__((used)) void start(u32 *stack)
{
    u32 argc = stack[0]; char **argv = (char **)(stack + 1); int status = STATUS_USAGE;
#endif
    enum install_mode mode = INSTALL_LAST;
    if (argc) use_package_of(argv[0]);
    if (argc == 2 && text_equal(argv[1], "--known")) mode = INSTALL_KNOWN;
    else if (argc == 2 && text_equal(argv[1], "--try")) mode = INSTALL_TRY;
    int installing = argc == 2 && (mode != INSTALL_LAST || text_equal(argv[1], "--install"));
#ifndef RTOS_NATIVE
    if (argc == 2 && text_equal(argv[1], "--control-info")) status = control_discover();
    else
#endif
    if (argc == 2 && text_equal(argv[1], "--scan")) status = scan();
    else if (installing
#ifdef MODULE_DIAGNOSTICS
             || (argc == 3 && text_equal(argv[1], "--select") && length(argv[2]) <= 31)
#endif
    ) {
        int other = 0;
        relocation_prechecked = 0;
        long fd = syscall6(5, (u32)"/dev/mem", 0x101002, 0, 0, 0, 0);
        if (fd < 0) status = STATUS_NO_MEMORY;
        else {
            long mapped = syscall6(192, 0, MAP_SIZE, 3, 1, fd, MAP_BASE >> 12);
            status = STATUS_NO_MAPPING;
            if ((u32)mapped < 0xfffff001U) {
                mapping = (volatile u8 *)mapped;
                if (mode != INSTALL_LAST && !check_build_match(mode)) {
                    other = 1;
                    status = mode == INSTALL_KNOWN ? STATUS_OTHER_BUILD : STATUS_RELOCATION;
                }
#ifndef RTOS_NATIVE
                /* The lock admits one install attempt at a time and stays after a
                   result. On the RTOS side, the loader calls INSTALL once at a time
                   and reads its status from the script array. */
                else if (argc == 2 && !create(lock_path, 0)) status = STATUS_BUSY;
#endif
                else {
                    if (argc == 2) {
                        status = install();
                        /* An install that ended before relocation reads the identity only. */
                        if (!camera_read) read_camera(0);
                    }
#ifdef MODULE_DIAGNOSTICS
                    else status = select_profile(argv[2]);
#endif
                }
                syscall6(91, (u32)mapping, MAP_SIZE, 0, 0, 0, 0);
            }
            syscall6(6, fd, 0, 0, 0, 0, 0);
        }
        /* The loader polls these files: retry after not-ready, stop after a result.
           Another build leaves the next installer to run. */
        if (argc == 2 && status != STATUS_BUSY && !other) {
#ifdef RTOS_NATIVE
            if (!not_ready(status)) write_report(status);
#else
            if (not_ready(status)) syscall6(10, (u32)lock_path, 0, 0, 0, 0, 0);
            else {
                write_report(status);
                create(status ? failed_path : done_path, status);
            }
#endif
        }
    }
    if (status) { print("GR_MODULE_REJECTED "); number(status); print("\n"); }
#ifdef RTOS_NATIVE
    return status;
}
#else
    syscall6(1, status, 0, 0, 0, 0, 0); for (;;) {}
}
__attribute__((naked)) void _start(void) { __asm__ volatile("mov r0, sp\nb start"); }
#endif
