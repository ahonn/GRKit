#ifndef GRKIT_INSTALL_EFFECTS_H
#define GRKIT_INSTALL_EFFECTS_H
/* A part of the installer: the listed effects, their choices, and their
   records. installer.c includes it once, in its order, after the helpers and
   the state that this part uses. */
/* The number of effect files past EFFECTS_LISTED, for REPORT.TXT. */
static u32 overflow_count;
/* Whether the last start found a camera with a monochrome sensor
   (install_plan.h: keep_monochrome). Then SCAN lists only monochrome
   effects, so the color effects of a package take no place of them. */
static u32 monochrome_card;
/* A monochrome effect: GRF flag 1, with equal matrix rows and equal curves
   (runtime/grf.c: valid_profile). */
static int profile_monochrome(const u8 *profile)
{
    return get32(profile + GRKIT_GRF_FLAGS) == 1;
}
#ifndef RTOS_NATIVE
/* On Linux, the effect files that this discover read, by path: it lists each
   effect, then reads those that install again (choose_effects), and each open
   through the camera's card file system is a request to the RTOS side. The
   RTOS side has its own cache (runtime/fastboot/backend.c). discover clears
   it. */
#define LISTED_CACHE_FILES (EFFECTS_LISTED + 16U)
static char listed_cache_path[LISTED_CACHE_FILES][EFFECT_PATH_SIZE];
static u32 listed_cache_size[LISTED_CACHE_FILES];
static u8 listed_cache_bytes[LISTED_CACHE_FILES][GRKIT_GRF_MAX_SIZE];
static u32 listed_cache_count;
#endif
/* read_effect, which on Linux reads each file once for each discover. */
static u32 read_listed(const char *path, u8 *buffer)
{
#ifdef RTOS_NATIVE
    return read_effect(path, buffer);
#else
    for (u32 i = 0; i < listed_cache_count; ++i)
        if (compare((const u8 *)listed_cache_path[i], (const u8 *)path) == 0) {
            copy(buffer, listed_cache_bytes[i], GRKIT_GRF_MAX_SIZE);
            return listed_cache_size[i];
        }
    u32 size = read_effect(path, buffer), n = length(path);
    if (size && n < EFFECT_PATH_SIZE && listed_cache_count < LISTED_CACHE_FILES) {
        copy((u8 *)listed_cache_path[listed_cache_count], (const u8 *)path, n + 1);
        copy(listed_cache_bytes[listed_cache_count], buffer, GRKIT_GRF_MAX_SIZE);
        listed_cache_size[listed_cache_count++] = size;
    }
    return size;
#endif
}
/* Offer the effect in `path`, under its file name `name`. */
static void offer_path(const char *path, const char *name)
{
    u32 size=read_listed(path,temporary);
    if(!size || !valid_profile(temporary,size) || (monochrome_card && !profile_monochrome(temporary))) return;
    listed_count=catalog_offer(&listed[0][0],LISTED_HEAD,names,listed_count,EFFECTS_LISTED + 1,temporary,name);
    /* The catalog keeps the smallest IDs: the one past EFFECTS_LISTED is out. */
    if(listed_count>EFFECTS_LISTED) { ++overflow_count; listed_count=EFFECTS_LISTED; }
}
/* A symbolic link or an unusable file does not stop the other effects. An
   effect that the package leaves out is not listed (install_library.h). */
static void offer_effect(const char *name, u32 n, void *context)
{
    if(!catalog_name(name,n) || package_leaves_out(name)) return;
    char path[EFFECT_PATH_SIZE];
    if(join(path,sizeof(path),(const char *)context,name)) offer_path(path,name);
}
/* The state file ID of the choice of listed effect i: CORE.EFFECT.<its ID>. */
static u32 effect_choice_id(u32 i)
{
    char name[16 + CATALOG_NAME_SIZE + 32];
    u32 n = 0;
    for (const char *p = "CORE.EFFECT."; *p; ++p) name[n++] = *p;
    for (const u8 *p = listed[i] + CATALOG_ID; *p && n < sizeof(name) - 1; ++p) name[n++] = (char)*p;
    name[n] = 0;
    return grm_state_id(name);
}
/* The code of the ID of listed effect i (effect_code without its high bit).
   Recipes and dial modes name an effect by this code (runtime/recipes.h), and
   they take the first installed effect with it. */
static u32 listed_code(u32 i)
{
    const u8 *id=listed[i]+CATALOG_ID;
    return fnv(id,length((const char *)id))&0x7fffU;
}
/* Whether a listed effect with a smaller ID has the code of effect i. Then
   effect i does not install, so a recipe of the other never applies it, and
   which of the two installs does not depend on their order. */
static int code_taken(const u32 *codes,u32 i)
{
    for(u32 j=0;j<listed_count;++j)
        if(j!=i && codes[j]==codes[i] && catalog_compare(listed[j]+CATALOG_ID,listed[i]+CATALOG_ID)<0) return 1;
    return 0;
}
/* Read the choices of the listed effects and order them: an effect with a
   position first, then the effects of the package, then the others, each
   group in ID order. Then install the effects that are not Off, in that
   order, then the effects that are Off while there is room, at most
   MAX_COUNT: an installed effect turns on or off at once
   (runtime/effects.h). A pending effect installs from the inbox. An effect
   whose code another one has does not install (code_taken). */
static struct state saved_state;
static void choose_effects(void)
{
    u32 keys[EFFECTS_LISTED], value;
    for (u32 i = 0; i < listed_count; ++i) {
        listed_choice[i] = state_value(&saved_state, effect_choice_id(i), &value) && value < EFFECT_CHOICE_VALUES ? value : 0;
        keys[i] = listed_choice[i] >> 1 ? listed_choice[i] >> 1
                  : (package_effect(names[i]) ? EFFECTS_DEFAULT_KEY : 2 * EFFECTS_DEFAULT_KEY) + i;
    }
    for (u32 i = 1; i < listed_count; ++i)
        for (u32 j = i; j && keys[j - 1] > keys[j]; --j) {
            u8 head[LISTED_HEAD];
            char file[CATALOG_NAME_SIZE];
            u32 t;
            copy(head, listed[j], LISTED_HEAD); copy(listed[j], listed[j - 1], LISTED_HEAD); copy(listed[j - 1], head, LISTED_HEAD);
            catalog_copy_name(file, names[j]); catalog_copy_name(names[j], names[j - 1]); catalog_copy_name(names[j - 1], file);
            t = keys[j]; keys[j] = keys[j - 1]; keys[j - 1] = t;
            t = listed_choice[j]; listed_choice[j] = listed_choice[j - 1]; listed_choice[j - 1] = t;
        }
    u32 codes[EFFECTS_LISTED];
    for (u32 i = 0; i < listed_count; ++i) codes[i] = listed_code(i);
    count = 0;
    for (u32 pass = 0; pass < 2; ++pass)
        for (u32 i = 0; i < listed_count; ++i) {
            char path[EFFECT_PATH_SIZE];
            u32 size, off = listed_choice[i] & 1;
            if (!pass) listed_record[i] = EFFECTS_NO_RECORD;
            if (off != pass) continue;
            listed_status[i] = off ? EFFECT_OFF : EFFECT_OVER;
            if (code_taken(codes, i)) {
                listed_status[i] = EFFECT_CODE_TAKEN;
                continue;
            }
            if (count == MAX_COUNT) continue;
            /* The file can change between the two reads on the RTOS side:
               a profile with another ID does not install. */
            if (!join(path, sizeof(path), library_path, names[i]) || !(size = read_listed(path, profiles[count])))
                if (!join(path, sizeof(path), inbox_path, names[i]) || !(size = read_listed(path, profiles[count]))) size = 0;
            if (!size || !valid_profile(profiles[count], size) || !equal(profiles[count] + CATALOG_ID, listed[i] + CATALOG_ID, 32)) {
                listed_status[i] = EFFECT_UNREADABLE;
                continue;
            }
            if (!off) listed_status[i] = EFFECT_LOADED;
            listed_record[i] = count++;
        }
}
/* The effects of GRKIT/EFFECTS: GRKit lists at most EFFECTS_LISTED, those
   with the smallest IDs, and installs at most MAX_COUNT of them. */
static int tone_used(void);
static int discover(void)
{
    count=0; listed_count=0; overflow_count=0;
#ifndef RTOS_NATIVE
    listed_cache_count=0;
#endif
#ifdef GRKIT_NO_IMAGE_CONTROL
    /* Without Image Control, the target has no use for effect files. */
    return 0;
#endif
    /* Without a module that uses CORE.TONE, no effect installs
       (plan_modules). */
    if(!tone_used()) return 0;
    long fd=syscall6(5,(u32)library_path,0xc000,0,0,0,0);
    if(fd<0 && fd!=-2) return STATUS_LIBRARY_UNREADABLE;
    if(fd>=0) {
        static const struct directory_calls calls={directory_read,directory_seek};
        int status=directory_list(fd,directory_entries,sizeof(directory_entries),&calls,offer_effect,(void *)library_path);
        syscall6(6,fd,0,0,0,0,0);
        if(status) return status;
    }
    for(u32 i=0;i<pending_count;++i) {
        char path[EFFECT_PATH_SIZE];
        if(join(path,sizeof(path),inbox_path,pending[i])) offer_path(path,pending[i]);
    }
    choose_effects();
    return 0;
}
/* Photos record this code as their Image Control tag. It stays stable across
   catalogs and outside the native values 256..267. */
#ifdef GRKIT_NATIVE_TONE_PAGE
/* The target also records native values in this 256-value page. */
#define NATIVE_CODE(code) ((code) >> 8 == GRKIT_NATIVE_TONE_PAGE)
#else
#define NATIVE_CODE(code) 0
#endif
#ifndef GRKIT_NO_IMAGE_CONTROL
/* The MultiAxial parameter set of an effect with hue sectors (GRF feature 8,
   grkit_core::hue), at RECORD_MULTIAXIAL. The firmware reads a set as six
   pointers: bounds (16 u16, four descending ones per Cb/Cr quadrant), bank
   selectors (20 u8, five segments per quadrant), a matrix header whose word
   +0x10 points to 60 3x3 i32 Q10 matrices (12 banks x 5 levels), region values,
   21 u16 control fields, and the RGB to YCbCr matrix. The bounds and selectors
   give 11 equal sectors of the hue coordinate, sector k in bank k + 1; bank 0
   stays the identity. Without hue levels, every level of a bank gets the same
   matrix and control fields 1..8 = 0xfff keep every pixel on level 0. With them
   (feature 16), levels 1 to 3 come from the GRF, level 4 repeats level 3, and
   fields 1..8 are hue::LEVEL_CONTROL. Fields 10..20, the weight curve, come from
   the GRF. The region values and the YCbCr matrix are those of Standard's set
   (type 11). A native look (feature 32) gives its own bounds, selectors, all 21
   control fields, and the matrices of every bank and level (grf_native_matrix);
   a capture with highlight correction keeps that set. */
static const u16 multiaxial_bounds[16] = GRKIT_HUE_BOUNDS;
static const u8 multiaxial_banks[20] = GRKIT_HUE_SELECTORS;
static const u16 multiaxial_levels[8] = GRKIT_HUE_LEVEL_CONTROL;
static const u16 multiaxial_levels_halved[8] = GRKIT_HUE_LEVEL_CONTROL_HALVED;
/* Build the MultiAxial parameter set into cached record buffer `buf` for
   physical record address `record`, using pre-read `stock_12` and `stock_20`. */
static void multiaxial_into(u32 record, u8 *buf, const u8 *profile, u32 stock_12, u32 stock_20)
{
    const u8 *sectors = profile + GRKIT_GRF_HUE;
    int levels = (get32(profile + GRKIT_GRF_FEATURES) & GRKIT_FEATURE_HUE_LEVELS) != 0;
    int native = (get32(profile + GRKIT_GRF_FEATURES) & GRKIT_FEATURE_NATIVE_LOOK) != 0;
    u32 slot = record + GRKIT_RECORD_MULTIAXIAL, table = slot + 0x98;
    u8 *dst = buf + GRKIT_RECORD_MULTIAXIAL;
    u32 *dst_table = (u32 *)(dst + 0x98);
    put32(dst, slot + 8);
    put32(dst + 8, slot + 0x20);
    put32(dst + 12, slot + 0x40);
    put32(dst + 16, slot + 0x58);
    put32(dst + 20, stock_12);
    put32(dst + 24, slot + 0x6c);
    put32(dst + 28, stock_20);
    copy(dst + 0x20, native ? profile + GRKIT_NATIVE_BOUNDS : (const u8 *)multiaxial_bounds, sizeof multiaxial_bounds);
    copy(dst + 0x40, native ? profile + GRKIT_NATIVE_SELECTORS : multiaxial_banks, sizeof multiaxial_banks);
    for (u32 k = 0; k < 5; ++k) put32(dst + 0x58 + k * 4, table);
    u16 *control = (u16 *)(dst + 0x6c);
    if (native) {
        const u8 *fields = profile + GRKIT_NATIVE_CONTROL;
        for (u32 k = 0; k < 21; ++k) control[k] = (u16)(fields[k * 2] | fields[k * 2 + 1] << 8);
        for (u32 bank = 0; bank < 12; ++bank)
            for (u32 level = 0; level < 5; ++level) {
                int m[9];
                grf_native_matrix(profile, bank, level, m);
                u32 *out = dst_table + (bank * 5 + level) * 9;
                for (u32 k = 0; k < 9; ++k) out[k] = (u32)m[k];
            }
        put32(dst + 4, slot + 8);
        return;
    }
    control[0] = 0;
    for (u32 k = 1; k <= 8; ++k) control[k] = levels ? multiaxial_levels[k - 1] : 0xfff;
    control[9] = 0;
    const u8 *fields = sectors + GRKIT_HUE_MATRICES;
    for (u32 k = 0; k < 11; ++k) control[10 + k] = (u16)(fields[k * 2] | fields[k * 2 + 1] << 8);
    for (u32 bank = 0; bank < 12; ++bank)
        for (u32 level = 0; level < 5; ++level) {
            /* Levels 1 to 3 follow GRKIT_HUE_LEVEL_OFFSET; level 4 repeats level 3. */
            u32 from = levels ? (level < 4 ? level : 3) : 0;
            const u8 *c = from ? profile + GRKIT_HUE_LEVEL_OFFSET + (from - 1) * GRKIT_HUE_MATRICES : sectors;
            int m[9] = {1024, 0, 0, 0, 1024, 0, 0, 0, 1024};
            for (u32 r = 0; bank && r < 3; ++r) {
                /* GRF validation keeps each diagonal within the 12-bit register. */
                int a = (signed char)c[(bank - 1) * 6 + r * 2] * 8;
                int b = (signed char)c[(bank - 1) * 6 + r * 2 + 1] * 8;
                m[r * 3 + (r + 1) % 3] = a;
                m[r * 3 + (r + 2) % 3] = b;
                m[r * 4] = 1024 - a - b;
            }
            u32 *out = dst_table + (bank * 5 + level) * 9;
            for (u32 k = 0; k < 9; ++k) out[k] = (u32)m[k];
        }
    /* The set for a capture with highlight correction, which the hooks pick by the
       native flag. The camera then halves the stage's input, so these control fields
       select the levels and the weight of twice the luminance: the weight breakpoints
       halve and its slopes double (9-bit, clamped). The address at +4, the set at
       +0x908, its control fields at +0x920; the other pointers are those of the set. */
    u32 halved = slot + 0x908;
    u8 *dst_halved = dst + 0x908;
    put32(dst + 4, halved);
    copy(dst_halved, dst + 8, 24);
    put32(dst_halved + 16, slot + 0x920);
    u16 *half = (u16 *)(dst + 0x920);
    half[0] = 0;
    for (u32 k = 1; k <= 8; ++k) half[k] = levels ? multiaxial_levels_halved[k - 1] : 0xfff;
    half[9] = 0;
    for (u32 k = 0; k < 4; ++k) {
        int slope = (int)(control[14 + k] & 0x1ff) - ((control[14 + k] & 0x100) ? 0x200 : 0);
        slope *= 2;
        if (slope > 255) slope = 255;
        if (slope < -256) slope = -256;
        half[10 + k] = control[10 + k];
        half[14 + k] = (u16)(slope & 0x1ff);
    }
    for (u32 k = 18; k <= 20; ++k) half[k] = (u16)(control[k] / 2);
}
#endif
static u32 effect_code(const u8 *id)
{
    return 0x8000 | (fnv(id, length((const char *)id)) & 0x7fff);
}
#endif
