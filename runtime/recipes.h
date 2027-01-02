#ifndef GRKIT_RECIPES_H
#define GRKIT_RECIPES_H
/* The recipes of CORE.RECIPE: named snapshots of the picture settings that
   OK applies in one step. The header holds GRKIT_RECIPE_SLOTS recipes
   (GRKIT_HOST_RECIPES) and GRKIT_RECIPE_UNDO undo steps, the oldest first
   (GRKIT_HOST_RECIPE_UNDO), GRKIT_RECIPE_WORDS words each. A recipe whose
   word 0 is not a recipe word ends the list.

   A recipe is on or off (RECIPE_OFF). The recipes that are on come first,
   at most GRKIT_RECIPE_ON_MAX: they are the entries of the lists of ADJ and
   MENU. The camera keeps the recipes that are off for the site, which turns
   recipes on and off, and does not list them. INSTALL puts the recipes in
   this order (runtime/install_recipes.h). The resident loader saves the
   recipes in the recipe file after GRKIT_RECIPES_CHANGED, and INSTALL
   restores them (grkit_core::runtime::recipe_key). The undo steps are not
   saved: a start begins without them. An undo gives back the native
   settings from before the apply exactly (runtime/recipe_undo.h). The site reads and writes the recipe
   file, and INSTALL adds the recipes of a package
   (runtime/install_recipes.h).

   A recipe is a whole look: it holds each setting of the picture, so it
   gives the same picture after any other recipe. Those are the look of
   CORE.TONE (Off, or an effect and its Fn adjustments), the grain of
   CORE.GRAIN and CORE.GRAIN_SIZE, the settings of modules that are part
   of the look (GRKIT_RECIPE_SETTING_LOOK: Glow, the Grain style, and the dust), and the native settings
   (runtime/native_look.h): the native type of the active set, its
   parameters, and its native grain while no effect is active, the white
   balance, and the correction and noise reduction settings. A recipe with
   a native type has the look Off also without CORE.TONE. A save holds
   Grain and each setting of the look at Off when its module does not run,
   as the picture has none; a color-only setting has no Off and stays out.
   Apply sets each held setting whose capability or module runs, so a
   recipe never turns on a capability.

   A save also holds the exposure settings (exposure compensation, the
   Auto ISO upper limit, metering, and the ND filter) and the other
   settings of modules (the border of CORE.BORDER and CORE.BORDER_COLOR,
   while the Border module is loaded), and apply sets them. They are not
   part of the look: a preset can leave them out, apply keeps each one that
   a recipe does not hold, and they do not decide a match. A save holds the
   color of a border only while the border is on.

   Without a running Grain module, CORE.GRAIN has no effect on pictures
   (grain_level in runtime/picture.S), so apply skips the Grain of a recipe
   and says so.

   A recipe finds its effect by the hash of the effect ID
   (grkit_core::recipes::effect_code), not by the ImageTone code of the
   record: INSTALL moves the code of an effect whose hash another effect
   already has.

   A recipe can have a name that the person typed on the camera or on the
   site (GRKIT_HOST_RECIPE_NAMES): GRKIT_RECIPE_NAME_WORDS words of four 7-bit
   ASCII characters, the first in the low bits, at most
   GRKIT_RECIPE_NAME_CHARS. A recipe without one has the automatic name
   (runtime/recipe_page.h). The names move with the recipes; the undo steps
   have none. A hidden recipe (RECIPE_HIDDEN) stays out of the rows of ADJ.

   The includer defines u8, u16, u32, the header fields, HALF and BYTE,
   record_index (runtime/tone.h), settings_table (runtime/settings.h),
   setting_store (runtime/setting_store.h), and the native settings
   (runtime/native_look.h). */
#include "recipe_id.h"
/* The includer may map the record memory of runtime/keep_color.h. */
#include "keep_color.h"

/* The bit layout of the words is GRKIT_RECIPE_* of runtime/abi.h
   (grkit_core::recipes::layout); these are the short names of the core.

   Word 0. RECIPE_USED is set in each recipe, so word 0 of a recipe is never
   0, and each word stays below 2^GRKIT_RECIPE_VALUE_BITS (RECIPE_VALUE_MAX).
   RECIPE_HIDDEN keeps the recipe out of ADJ. */
#define RECIPE_USED GRKIT_RECIPE_USED
#define RECIPE_HIDDEN GRKIT_RECIPE_HIDDEN
#define RECIPE_LOOK_MASK GRKIT_RECIPE_LOOK_MASK
/* The look: kept, Film Look Off, or a GRKit effect. */
#define RECIPE_LOOK_KEPT GRKIT_RECIPE_LOOK_KEPT
#define RECIPE_LOOK_OFF GRKIT_RECIPE_LOOK_OFF
#define RECIPE_LOOK_EFFECT GRKIT_RECIPE_LOOK_EFFECT
/* The recipe holds Grain: its level (0 to 4) and its size (0 to 3). */
#define RECIPE_GRAIN GRKIT_RECIPE_GRAIN_HELD
#define RECIPE_GRAIN_LEVEL_SHIFT GRKIT_RECIPE_GRAIN_LEVEL_SHIFT
#define RECIPE_GRAIN_SIZE_SHIFT GRKIT_RECIPE_GRAIN_SIZE_SHIFT
/* The low 15 bits of the ImageTone code of the effect. */
#define RECIPE_CODE_SHIFT GRKIT_RECIPE_CODE_SHIFT
#define RECIPE_CODE_MASK GRKIT_RECIPE_CODE_MASK
/* The number after the name, 0 for none: the second recipe of a look is
   "Name 2". */
#define RECIPE_NUMBER_SHIFT GRKIT_RECIPE_NUMBER_SHIFT
#define RECIPE_NUMBER_MAX GRKIT_RECIPE_NUMBER_MAX
/* Word 1: the Fn adjustments of the effect, the stored bytes
   (GRKIT_RECORD_PARAMETERS) as base-9 digits, the first lowest, as in the
   state file; or the levels of the native type in the same form. Words 2
   and 3 hold the native type and the white balance (runtime/native_look.h). */
#define RECIPE_FN_WORD GRKIT_RECIPE_FN_WORD
#define RECIPE_NATIVE_WORD GRKIT_RECIPE_NATIVE_WORD
#define RECIPE_EXTRA_WORD GRKIT_RECIPE_EXTRA_WORD
/* Word 4: the first settings of modules (GRKIT_RECIPE_SETTING_*), then the
   exposure settings (NATIVE_EXPOSURE_BITS, runtime/native_look.h), and
   RECIPE_OFF marks a recipe that is off. Word 5: the other settings of
   modules. */
#define RECIPE_MODULE_WORD GRKIT_RECIPE_MODULE_WORD
#define RECIPE_OFF GRKIT_RECIPE_OFF

#define RECIPE_LOOK(w) ((w)&RECIPE_LOOK_MASK)
#define RECIPE_GRAIN_LEVEL(w) ((w)>>RECIPE_GRAIN_LEVEL_SHIFT&GRKIT_RECIPE_GRAIN_LEVEL_MASK)
#define RECIPE_GRAIN_SIZE(w) ((w)>>RECIPE_GRAIN_SIZE_SHIFT&GRKIT_RECIPE_GRAIN_SIZE_MASK)
#define RECIPE_CODE(w) ((w)>>RECIPE_CODE_SHIFT&RECIPE_CODE_MASK)
#define RECIPE_NUMBER(w) ((w)>>RECIPE_NUMBER_SHIFT&RECIPE_NUMBER_MAX)

/* Why a recipe cannot apply: its effect is not installed, or Film Look does
   not run. */
#define RECIPE_READY 0U
#define RECIPE_MISSING 1U
/* A native value that this camera does not have. */
#define RECIPE_UNSUPPORTED 2U
/* The bits of an apply that left settings out: a Grain that is not Off,
   because no Grain module runs, and a setting of module m that is not Off
   while module m of GRKIT_RECIPE_MODULES is not loaded. */
#define RECIPE_SKIPPED_GRAIN 0x100U
#define RECIPE_SKIPPED_MODULE(m) (0x200U<<(m))
/* The RECIPE_SKIPPED bits of the result of an apply. */
#define RECIPE_SKIPPED(result) ((result)&~0xffU)
/* No entry. */
#define RECIPE_NONE 0xffffffffU
/* The result of a save: the slot of the new recipe, or RECIPE_FULL. */
#define RECIPE_FULL 0xffffffffU

#define RECIPE_CAPABILITY(h,key) ((h)[GRKIT_HOST_CAPABILITIES/4]&GRKIT_CORE_##key##_BIT)
#define RECIPE_ALL (GRKIT_RECIPE_SLOTS+GRKIT_RECIPE_UNDO)
_Static_assert(GRKIT_RECIPE_WORDS>GRKIT_RECIPE_SETTINGS_WORD,"a recipe holds its look, its levels, its native settings, and the settings of modules");
_Static_assert(GRKIT_RECIPE_MODULES<=23U,"the skipped bits of the modules fit in a word");

/* The native settings (runtime/native_look.h). */
static void native_read_at(u32 *w,u32 look,u32 record);
static u32 native_record(void);
static u32 native_supported(const volatile u32 *w);
static void native_write(const volatile u32 *w,volatile u32 *keep,u32 before);
/* The native settings of undo step `slot` (runtime/recipe_undo.h): an
   apply of the words w that keeps the settings before it, their exact
   restore (0 when the step kept none), and a move and a clear of what the
   step kept. */
static void recipe_native_apply(volatile u32 *h,const u32 *w,u32 slot);
static u32 recipe_native_undo(volatile u32 *h,u32 slot);
static void recipe_native_move(volatile u32 *h,u32 to,u32 from);
static void recipe_native_clear(volatile u32 *h,u32 slot);
/* The other parts of an undo step (runtime/recipe_undo.h): the effect of
   the recipe that an apply writes, and the last recipe. */
static void recipe_look_keep(volatile u32 *h,const u32 *w,u32 slot);
static void recipe_look_undo(volatile u32 *h,u32 slot);
/* The ID of the recipe that the person applied, saved, or updated last, or
   0 (SERVICES_RECIPE_LAST). */
static u32 recipe_last(volatile u32 *h);
static void recipe_last_set(volatile u32 *h,u32 id);


/* The words of slot `slot`: recipe n, or undo step GRKIT_RECIPE_SLOTS + n. */
static volatile u32 *recipe_at(volatile u32 *h,u32 slot) {
    return slot<GRKIT_RECIPE_SLOTS ? h+GRKIT_HOST_RECIPES/4+slot*GRKIT_RECIPE_WORDS :
                                     h+GRKIT_HOST_RECIPE_UNDO/4+(slot-GRKIT_RECIPE_SLOTS)*GRKIT_RECIPE_WORDS;
}
/* The name words of recipe `slot`. */
static volatile u32 *recipe_name_at(volatile u32 *h,u32 slot) {
    return h+GRKIT_HOST_RECIPE_NAMES/4+slot*GRKIT_RECIPE_NAME_WORDS;
}
/* The ID of recipe `slot` (GRKIT_HOST_RECIPE_IDS, runtime/recipe_id.h): it
   stays with the recipe when the recipe moves, so a reference to the recipe
   holds it. */
static volatile u32 *recipe_id_at(volatile u32 *h,u32 slot) {
    return h+GRKIT_HOST_RECIPE_IDS/4+slot;
}
_Static_assert(GRKIT_RECIPE_NAME_CHARS==4U*GRKIT_RECIPE_NAME_WORDS,"four characters in each name word");
/* The length of the name of recipe `slot`, 0 for the automatic name: the
   characters up to the first 0. A name with a character that is not
   printable ASCII, or with bits above its characters, counts as none. */
static u32 recipe_name_length(volatile u32 *h,u32 slot) {
    const volatile u32 *w=recipe_name_at(h,slot);
    u32 n=0, i, c, ended=0;
    for(i=0;i<GRKIT_RECIPE_NAME_CHARS;++i) {
        if(!(i&3U) && w[i>>2]>>28) return 0;
        c=w[i>>2]>>(7U*(i&3U))&0x7fU;
        if(!c) { ended=1; continue; }
        if(ended || c<0x20U || c>0x7eU) return 0;
        ++n;
    }
    return n;
}
/* Character i of the name of recipe `slot`. */
static u32 recipe_name_char(volatile u32 *h,u32 slot,u32 i) {
    return recipe_name_at(h,slot)[i>>2]>>(7U*(i&3U))&0x7fU;
}
/* Set the name of recipe `slot` from NUL-terminated ASCII: its printable
   characters without the spaces at both ends, at most
   GRKIT_RECIPE_NAME_CHARS. A text without one gives the automatic name. */
static void recipe_name_set(volatile u32 *h,u32 slot,const volatile u8 *text) {
    u32 w[GRKIT_RECIPE_NAME_WORDS]={0}, n=0, spaces=0, i, c;
    for(i=0;text[i] && n<GRKIT_RECIPE_NAME_CHARS;++i) {
        c=text[i];
        if(c<0x20U || c>0x7eU) continue;
        if(c==' ') {
            /* Spaces count only before a later character. */
            if(n) ++spaces;
            continue;
        }
        while(spaces && n<GRKIT_RECIPE_NAME_CHARS-1U) { w[n>>2]|=(u32)' '<<(7U*(n&3U)); ++n; --spaces; }
        spaces=0;
        w[n>>2]|=c<<(7U*(n&3U));
        ++n;
    }
    for(i=0;i<GRKIT_RECIPE_NAME_WORDS;++i) recipe_name_at(h,slot)[i]=w[i];
    GRKIT_RECIPES_CHANGED(h);
}
/* Whether word 0 is that of a recipe: the used bit, a known look, a grain
   level of CORE.GRAIN, and no bit above the hidden bit. */
static u32 recipe_word_valid(u32 w) {
    return (w&RECIPE_USED) && !(w>>GRKIT_RECIPE_VALUE_BITS) && RECIPE_LOOK(w)<=RECIPE_LOOK_EFFECT &&
           RECIPE_GRAIN_LEVEL(w)<GRKIT_CORE_GRAIN_VALUES;
}
/* The number of slots in a row from `first` that hold a recipe, at most `n`. */
static u32 recipe_run(volatile u32 *h,u32 first,u32 n) {
    u32 k=0;
    while(k<n && recipe_word_valid(recipe_at(h,first+k)[0])) ++k;
    return k;
}
static u32 recipe_count(volatile u32 *h) { return recipe_run(h,0,GRKIT_RECIPE_SLOTS); }
static u32 recipe_undo_count(volatile u32 *h) { return recipe_run(h,GRKIT_RECIPE_SLOTS,GRKIT_RECIPE_UNDO); }

/* The entries of the lists are the recipes that are on: the run from slot
   0, at most GRKIT_RECIPE_ON_MAX. Entry e is slot e. */
static u32 recipe_on(volatile u32 *h,u32 slot) { return !(recipe_at(h,slot)[RECIPE_MODULE_WORD]&RECIPE_OFF); }
static u32 recipe_entries(volatile u32 *h) {
    u32 n=recipe_count(h), e=0;
    while(e<n && e<GRKIT_RECIPE_ON_MAX && recipe_on(h,e)) ++e;
    return e;
}
static volatile u32 *recipe_words(volatile u32 *h,u32 e) { return recipe_at(h,e); }
/* The entry of the first row of ADJ and MENU, which no slot holds. The
   camera shows it as Default (TEXT_RECIPE_STATE): Film Look Off and Standard with each setting of the look at its neutral value, and
   Auto white balance (GRKIT_OFF_RECIPE_WORDS). It applies, previews, and
   matches as a recipe does, and an undo takes it back. It has no name, no
   ID, and no page of its own. */
#define RECIPE_ENTRY_OFF 0xfffffffcU
static const u32 recipe_off_words[2][GRKIT_RECIPE_WORDS]={{GRKIT_OFF_RECIPE_WORDS},{GRKIT_OFF_RECIPE_MONOCHROME_WORDS}};
/* Whether e is an entry: a recipe that is on, or Off. */
static u32 recipe_entry_known(volatile u32 *h,u32 e) { return e<recipe_entries(h) || e==RECIPE_ENTRY_OFF; }
/* The words of entry e (recipe_entry_known) in `w`. */
static void recipe_entry_words(volatile u32 *h,u32 e,u32 *w) {
    u32 i;
    for(i=0;i<GRKIT_RECIPE_WORDS;++i)
        w[i]=e==RECIPE_ENTRY_OFF ? recipe_off_words[NATIVE_MONOCHROME() ? 1 : 0][i] : recipe_words(h,e)[i];
}
/* Whether entry e shows in ADJ, and its change (the Options of the module). */
static u32 recipe_shown(volatile u32 *h,u32 e) { return !(recipe_at(h,e)[0]&RECIPE_HIDDEN); }
static void recipe_show_in_adj(volatile u32 *h,u32 e,u32 shown) {
    volatile u32 *w;
    if(e>=recipe_entries(h)) return;
    w=recipe_at(h,e);
    w[0]=shown ? w[0]&~RECIPE_HIDDEN : w[0]|RECIPE_HIDDEN;
    GRKIT_RECIPES_CHANGED(h);
}
/* The recipes that show in ADJ: their count, and the recipe of shown
   position i, or RECIPE_NONE. */
static u32 recipe_shown_count(volatile u32 *h) {
    u32 n=recipe_entries(h), e, k=0;
    for(e=0;e<n;++e) k+=recipe_shown(h,e);
    return k;
}
static u32 recipe_shown_at(volatile u32 *h,u32 i) {
    u32 n=recipe_entries(h), e;
    for(e=0;e<n;++e) if(recipe_shown(h,e) && !i--) return e;
    return RECIPE_NONE;
}
/* The shown position of recipe e, or RECIPE_NONE. */
static u32 recipe_shown_index(volatile u32 *h,u32 e) {
    u32 i, k=0;
    if(e>=recipe_entries(h) || !recipe_shown(h,e)) return RECIPE_NONE;
    for(i=0;i<e;++i) k+=recipe_shown(h,i);
    return k;
}

/* The record of record index i. */
static u32 recipe_record(volatile u32 *h,u32 i) {
    return h[GRKIT_HOST_RECORDS/4]+i*GRKIT_RECORD_SIZE;
}
/* The code of the effect of a record: the low 15 bits of the FNV-1a hash of
   its ID, which ends at a NUL before GRKIT_RECORD_CODE. */
static u32 recipe_effect_code(u32 record) {
    u32 hash=0x811c9dc5U, i, c;
    for(i=GRKIT_RECORD_ID;i<GRKIT_RECORD_CODE && (c=BYTE(record,i));++i) hash=(hash^c)*0x01000193U;
    return hash&RECIPE_CODE_MASK;
}
/* The record index of the first installed effect with this code, or
   GRKIT_TEXT_RECORDS. */
static u32 recipe_effect(volatile u32 *h,u32 code) {
    u32 n=h[GRKIT_HOST_COUNT/4], i;
    if(n>GRKIT_TEXT_RECORDS) return GRKIT_TEXT_RECORDS;
    for(i=0;i<n;++i)
        if(recipe_effect_code(recipe_record(h,i))==code) return i;
    return GRKIT_TEXT_RECORDS;
}
/* The stored Fn adjustments of a record as base-9 digits, the first lowest.
   A stored byte out of range counts as neutral. */
static u32 recipe_fn_read(u32 record) {
    u32 value=0, d=9, digit;
    while(d--) {
        digit=BYTE(record,GRKIT_RECORD_PARAMETERS+d);
        value=value*9U+(digit<=8U ? digit : 0U);
    }
    return value;
}
/* The kept color of a recipe of an effect (runtime/keep_color.h), in the
   bits of the native filter: a recipe of an effect holds no native type. */
#define RECIPE_KEEP(w) ((w)[RECIPE_NATIVE_WORD]>>GRKIT_RECIPE_FILTER_SHIFT&GRKIT_RECIPE_FILTER_MASK)
/* The stored color of a monochrome effect, else 0. */
static u32 recipe_keep_read(u32 record) {
    u32 stored=BYTE(record,GRKIT_RECORD_TONING);
    return WORD(record,GRKIT_RECORD_MONOCHROME)&2U && stored<GRKIT_KEEP_COLORS ? stored : 0U;
}
/* Give a record a kept color (runtime/manage.h, which the core includes
   before this file). */
static void keep_color_set(volatile u32 *h,u32 record,u32 stored);
/* Set the kept color of a monochrome effect: 1 when it changed. A color
   effect keeps no color. */
static u32 recipe_keep_write(volatile u32 *h,u32 record,u32 color) {
    if(!(WORD(record,GRKIT_RECORD_MONOCHROME)&2U) || color>=GRKIT_KEEP_COLORS || recipe_keep_read(record)==color) return 0;
    keep_color_set(h,record,color);
    return 1;
}
/* n / 9 for each u32 n, without a division helper, which the core does
   not link: the product with ceil(2^33 / 9). */
static u32 recipe_div9(u32 n) { return (u32)((unsigned long long)n*0x38e38e39ULL>>33); }
/* The adjustments `value` (base-9 digits, the first lowest) that `record`
   takes: a Solarized look (bit 2 of GRKIT_RECORD_MONOCHROME) takes those of
   GRKIT_SOLARIZED_FN, and the others are neutral. */
static u32 recipe_fn_taken(u32 record,u32 value) {
    u32 d, digit, rest, taken=0, place=1;
    if(!record || !(WORD(record,GRKIT_RECORD_MONOCHROME)&4U)) return value;
    for(d=0;d<9U;++d) {
        rest=recipe_div9(value);
        digit=value-9U*rest;
        value=rest;
        if(GRKIT_SOLARIZED_FN>>d&1U) taken+=digit*place;
        place*=9U;
    }
    return taken;
}
/* Write the adjustments of `value` that a record takes to it: 1 when one
   changed. */
static u32 recipe_fn_write(u32 record,u32 value) {
    u32 d, digit, changed=0, rest;
    value=recipe_fn_taken(record,value);
    for(d=0;d<9U;++d) {
        rest=recipe_div9(value);
        digit=value-9U*rest;
        value=rest;
        if(BYTE(record,GRKIT_RECORD_PARAMETERS+d)!=digit) {
            BYTE(record,GRKIT_RECORD_PARAMETERS+d)=(u8)digit;
            changed=1;
        }
    }
    return changed;
}

/* The settings of modules that a recipe holds (GRKIT_RECIPE_SETTING_*):
   setting i is a capability (its handle) or a module setting (its state
   file ID), at a place in the words, of a module of GRKIT_RECIPE_MODULES. */
static const u32 recipe_setting_ids[GRKIT_RECIPE_SETTINGS]={GRKIT_RECIPE_SETTING_IDS};
static const u8 recipe_setting_words[GRKIT_RECIPE_SETTINGS]={GRKIT_RECIPE_SETTING_WORDS};
static const u8 recipe_setting_shifts[GRKIT_RECIPE_SETTINGS]={GRKIT_RECIPE_SETTING_SHIFTS};
static const u8 recipe_setting_masks[GRKIT_RECIPE_SETTINGS]={GRKIT_RECIPE_SETTING_MASKS};
static const u8 recipe_setting_modules[GRKIT_RECIPE_SETTINGS]={GRKIT_RECIPE_SETTING_MODULES};
static const u8 recipe_setting_more[GRKIT_RECIPE_SETTINGS]={GRKIT_RECIPE_SETTING_MORE};
static const u8 recipe_setting_fallbacks[GRKIT_RECIPE_SETTINGS]={GRKIT_RECIPE_SETTING_FALLBACKS};
static const u8 recipe_setting_refine[GRKIT_RECIPE_SETTINGS]={GRKIT_RECIPE_SETTING_REFINE};
static const u8 recipe_setting_refine_firsts[GRKIT_RECIPE_SETTINGS]={GRKIT_RECIPE_SETTING_REFINE_FIRSTS};
static const u8 recipe_setting_owners[GRKIT_RECIPE_SETTINGS]={GRKIT_RECIPE_SETTING_OWNERS};
static const u8 recipe_setting_come_with[GRKIT_RECIPE_SETTINGS]={GRKIT_RECIPE_SETTING_COME_WITH};
static const u8 recipe_setting_defaults[GRKIT_RECIPE_SETTINGS]={GRKIT_RECIPE_SETTING_DEFAULTS};
/* Bit i of GRKIT_RECIPE_SETTING_<flags>. */
#define RECIPE_SETTING_IS(flags,i) (GRKIT_RECIPE_SETTING_##flags>>(i)&1U)
/* Whether the words `w` hold setting i, and its value. */
static u32 recipe_setting_held(const u32 *w,u32 i) {
    return w[recipe_setting_words[i]]>>recipe_setting_shifts[i]&1U;
}
static u32 recipe_setting_value(const u32 *w,u32 i) {
    return w[recipe_setting_words[i]]>>(recipe_setting_shifts[i]+1U)&recipe_setting_masks[i];
}
/* Hold setting i at `value`, or hold it no more. */
static void recipe_setting_hold(u32 *w,u32 i,u32 value) {
    w[recipe_setting_words[i]]|=(1U|value<<1)<<recipe_setting_shifts[i];
}
static void recipe_setting_drop(u32 *w,u32 i) {
    w[recipe_setting_words[i]]&=~((2U*recipe_setting_masks[i]+1U)<<recipe_setting_shifts[i]);
}
/* The value of setting i on the camera with the values past its bits, which
   a later setting holds (GRKIT_RECIPE_SETTING_MORE): Extra Weak of Glow is
   Weak in the bits of Bloom, and the later bit makes it value 4. Or with
   the values from its last one on, which a later setting tells apart
   (GRKIT_RECIPE_SETTING_REFINE): the film styles of Grain are style 1 in
   its bit, and the tone bit makes Slide value 2. A setting that holds
   more values of another (_MORE_OF) or tells them apart (_REFINES) is no
   setting of its own: the loops over the settings skip it. */
static u32 recipe_setting_number(const u32 *w,u32 i) {
    u32 more=recipe_setting_more[i], refine=recipe_setting_refine[i], v;
    if(more && recipe_setting_held(w,more)) return recipe_setting_masks[i]+1U+recipe_setting_value(w,more);
    v=recipe_setting_value(w,i);
    if(refine && v==recipe_setting_refine_firsts[i] && recipe_setting_held(w,refine)) v+=recipe_setting_value(w,refine);
    return v;
}
static void recipe_setting_hold_number(u32 *w,u32 i,u32 value) {
    u32 more=recipe_setting_more[i], refine=recipe_setting_refine[i], first=recipe_setting_masks[i]+1U;
    if(more && value>=first) {
        recipe_setting_hold(w,i,recipe_setting_fallbacks[i]);
        recipe_setting_hold(w,more,value-first);
    }
    else if(refine && value>=recipe_setting_refine_firsts[i]) {
        recipe_setting_hold(w,i,recipe_setting_refine_firsts[i]);
        recipe_setting_hold(w,refine,value-recipe_setting_refine_firsts[i]);
    }
    else recipe_setting_hold(w,i,value);
}
/* Whether setting i holds values of another (_MORE_OF, _REFINES). */
#define RECIPE_SETTING_PART(i) (RECIPE_SETTING_IS(MORE_OF,i) | RECIPE_SETTING_IS(REFINES,i))
/* Whether the setting that setting i belongs to (GRKIT_RECIPE_SETTING_OWNERS)
   is on in the words, as Halation is for its size, or that the words hold the
   effect that it came later than (_COME_WITH), as Grain for Dust & Scratches: 0 also
   for a setting with neither. */
static u32 recipe_setting_owned(const u32 *w,u32 i) {
    u32 owner=recipe_setting_owners[i], with=recipe_setting_come_with[i];
    if(with) return with==1U ? (w[0]&RECIPE_GRAIN)!=0 : recipe_setting_held(w,with-2U);
    return owner && recipe_setting_held(w,owner-1U) && recipe_setting_number(w,owner-1U);
}
/* Whether the words give setting i, and its value: a recipe from before a
   setting that belongs to one that is on has its default. */
static u32 recipe_setting_gives(const u32 *w,u32 i,u32 *value) {
    if(recipe_setting_held(w,i)) { *value=recipe_setting_number(w,i); return 1; }
    *value=recipe_setting_defaults[i];
    return recipe_setting_owned(w,i);
}
#define RECIPE_NO_SETTING 0xffffffffU
/* The handle of setting i of a recipe, or RECIPE_NO_SETTING: a capability
   that no loaded module uses, a module setting that no loaded module has
   (also with a kept value, whose limit is 0) or
   that has more values than its bits hold, or a color-only setting on GR IV
   Monochrome, which hides its rows. */
static u32 recipe_setting_handle(volatile u32 *h,u32 i) {
    volatile u32 *t;
    u32 id=recipe_setting_ids[i], k;
    if(RECIPE_SETTING_IS(COLOR_ONLY,i) && NATIVE_MONOCHROME()) return RECIPE_NO_SETTING;
    if(RECIPE_SETTING_IS(CORE,i))
        return h[GRKIT_HOST_CAPABILITIES/4]&1U<<CORE_SETTING(id) ? id : RECIPE_NO_SETTING;
    t=settings_table(h);
    if(!t) return RECIPE_NO_SETTING;
    for(k=0;k<t[0];++k)
        if(t[SETTINGS_ENTRY(k)]==id) {
            u32 more=recipe_setting_more[i], refine=recipe_setting_refine[i];
            u32 values=recipe_setting_masks[i]+1U+(more ? recipe_setting_masks[more]+1U : 0)+(refine ? recipe_setting_masks[refine] : 0);
            return setting_limit(h,k)-1U<values ? k : RECIPE_NO_SETTING;
        }
    return RECIPE_NO_SETTING;
}

/* The current settings as a recipe without a number. While ADJ previews a
   recipe, the native settings are those from before the preview: the copy
   of the settings record that GRKIT_HOST_RECIPE_PREVIEW gives
   (runtime/recipe_preview.h). The preview changes no GRKit setting. */
static void recipe_capture(volatile u32 *h,u32 *out) {
    u32 i, record, index, native=h[GRKIT_HOST_RECIPE_PREVIEW/4];
    for(i=0;i<GRKIT_RECIPE_WORDS;++i) out[i]=0;
    out[0]=RECIPE_USED;
    if(RECIPE_CAPABILITY(h,TONE)) {
        record=h[GRKIT_HOST_ACTIVE/4];
        index=record_index(h,record);
        if(index<GRKIT_TEXT_RECORDS) {
            out[0]|=RECIPE_LOOK_EFFECT|recipe_effect_code(record)<<RECIPE_CODE_SHIFT;
            out[RECIPE_FN_WORD]=recipe_fn_read(record);
            out[RECIPE_NATIVE_WORD]=recipe_keep_read(record)<<GRKIT_RECIPE_FILTER_SHIFT;
        }
        else out[0]|=RECIPE_LOOK_OFF;
    }
    if(RECIPE_CAPABILITY(h,GRAIN)) {
        out[0]|=RECIPE_GRAIN|setting_value(h,GRKIT_CORE_GRAIN)<<RECIPE_GRAIN_LEVEL_SHIFT;
        if(RECIPE_CAPABILITY(h,GRAIN_SIZE)) out[0]|=setting_value(h,GRKIT_CORE_GRAIN_SIZE)<<RECIPE_GRAIN_SIZE_SHIFT;
    }
    for(i=0;i<GRKIT_RECIPE_SETTINGS;++i) {
        u32 k=RECIPE_SETTING_PART(i) ? RECIPE_NO_SETTING : recipe_setting_handle(h,i);
        if(k!=RECIPE_NO_SETTING) recipe_setting_hold_number(out,i,setting_value(h,k));
    }
    /* The native type only without an effect: an effect replaces it. */
    native_read_at(out,RECIPE_LOOK(out[0])!=RECIPE_LOOK_EFFECT,native ? native : native_record());
    /* A native type shows only with Film Look Off, so a recipe with one has
       that look also while Film Look does not run. Apply then sets the type
       and leaves Film Look as it is. */
    if(RECIPE_LOOK(out[0])==RECIPE_LOOK_KEPT && NATIVE_TYPE(out[RECIPE_NATIVE_WORD])) out[0]|=RECIPE_LOOK_OFF;
}
/* The capture `w` as a save holds it. Grain and each setting of the look
   that `w` does not hold are held at 0 (Off): the module does not run, so
   the picture has none. A color-only setting has no Off and stays out. A
   setting that needs the one before it, as the color of a border, stays out
   while that one is 0. A setting that came later than the one it belongs to,
   as the size of Halation, stays out while that one is off, and one that came
   later than an effect, as Dust & Scratches or the softness of Glow, while
   the recipe does not hold that effect. Both stay out at their default, which
   a recipe without them has: the words stay those from before the setting. */
static void recipe_hold_off(u32 *w) {
    u32 i;
    w[0]|=RECIPE_GRAIN;
    for(i=0;i<GRKIT_RECIPE_SETTINGS;++i) {
        if(RECIPE_SETTING_PART(i)) continue;
        if(recipe_setting_owners[i] || recipe_setting_come_with[i]) {
            if(!recipe_setting_owned(w,i) || recipe_setting_number(w,i)==recipe_setting_defaults[i]) recipe_setting_drop(w,i);
            continue;
        }
        if(RECIPE_SETTING_IS(LOOK,i) && !RECIPE_SETTING_IS(COLOR_ONLY,i) && !recipe_setting_held(w,i))
            recipe_setting_hold(w,i,0);
        if(RECIPE_SETTING_IS(WITH_PREVIOUS,i) && i && !recipe_setting_value(w,i-1U)) recipe_setting_drop(w,i);
    }
}
/* Whether the recipe in `w` can apply: RECIPE_READY or the reason. */
static u32 recipe_reason(volatile u32 *h,const volatile u32 *w) {
    if(RECIPE_LOOK(w[0])==RECIPE_LOOK_EFFECT &&
       (!RECIPE_CAPABILITY(h,TONE) || recipe_effect(h,RECIPE_CODE(w[0]))==GRKIT_TEXT_RECORDS)) return RECIPE_MISSING;
    if(!native_supported(w)) return RECIPE_UNSUPPORTED;
    return RECIPE_READY;
}
/* Give the effect of a record the Fn adjustments and the kept color of a
   recipe. */
static void recipe_look_write(volatile u32 *h,u32 record,u32 fn,u32 color) {
    if(!(recipe_fn_write(record,fn) | recipe_keep_write(h,record,color))) return;
    ++h[GRKIT_HOST_PARAMETER_CHANGES/4];
    GRKIT_STATE_CHANGED(h);
}
/* Set the settings of Grain, Glow, and Border of a recipe that can apply:
   the RECIPE_SKIPPED bits of the settings that it left out. In a RAW
   development they change only the development (runtime/setting_store.h). */
static u32 recipe_set_modules(volatile u32 *h,const u32 *w) {
    u32 skipped=0, i, k, value;
    if((w[0]&RECIPE_GRAIN) && RECIPE_CAPABILITY(h,GRAIN)) {
        setting_store(h,GRKIT_CORE_GRAIN,RECIPE_GRAIN_LEVEL(w[0]));
        if(RECIPE_CAPABILITY(h,GRAIN_SIZE)) setting_store(h,GRKIT_CORE_GRAIN_SIZE,RECIPE_GRAIN_SIZE(w[0]));
    }
    else if((w[0]&RECIPE_GRAIN) && RECIPE_GRAIN_LEVEL(w[0])) skipped|=RECIPE_SKIPPED_GRAIN;
    for(i=0;i<GRKIT_RECIPE_SETTINGS;++i) {
        if(RECIPE_SETTING_PART(i) || !recipe_setting_gives(w,i,&value)) continue;
        k=recipe_setting_handle(h,i);
        /* Without its module, a setting at 0 (Off) changes nothing. */
        if(k==RECIPE_NO_SETTING) {
            if(value && recipe_setting_held(w,i)) skipped|=RECIPE_SKIPPED_MODULE(recipe_setting_modules[i]);
        }
        else setting_store(h,k,value);
    }
    return skipped;
}
/* Whether the current settings equal those that recipe_set_modules would
   set. */
static u32 recipe_modules_match(volatile u32 *h,const u32 *w) {
    u32 i, k, value;
    if((w[0]&RECIPE_GRAIN) && RECIPE_CAPABILITY(h,GRAIN)) {
        if(setting_value(h,GRKIT_CORE_GRAIN)!=RECIPE_GRAIN_LEVEL(w[0])) return 0;
        if(RECIPE_GRAIN_LEVEL(w[0]) && RECIPE_CAPABILITY(h,GRAIN_SIZE) &&
           setting_value(h,GRKIT_CORE_GRAIN_SIZE)!=RECIPE_GRAIN_SIZE(w[0])) return 0;
    }
    for(i=0;i<GRKIT_RECIPE_SETTINGS;++i) {
        if(RECIPE_SETTING_PART(i) || !recipe_setting_gives(w,i,&value)) continue;
        /* While Halation is Off, its size changes nothing. */
        if(recipe_setting_owners[i] && !recipe_setting_owned(w,i)) continue;
        k=recipe_setting_handle(h,i);
        if(k!=RECIPE_NO_SETTING && setting_value(h,k)!=value) return 0;
    }
    return 1;
}
/* Set the GRKit settings of a recipe that can apply. The Fn adjustments go
   to the record before the effect commits, so the live view builds once
   with them. The RECIPE_SKIPPED bits of the settings that it left out. The
   native settings come after them: Film Look Off first, then the native
   type that it shows. */
static u32 recipe_set(volatile u32 *h,const u32 *w) {
    u32 look=RECIPE_LOOK(w[0]), index;
    if(look==RECIPE_LOOK_EFFECT && RECIPE_CAPABILITY(h,TONE)) {
        index=recipe_effect(h,RECIPE_CODE(w[0]));
        if(index<GRKIT_TEXT_RECORDS) {
            recipe_look_write(h,recipe_record(h,index),w[RECIPE_FN_WORD],RECIPE_KEEP(w));
            setting_store(h,GRKIT_CORE_TONE,index+1);
        }
    }
    else if(look==RECIPE_LOOK_OFF && RECIPE_CAPABILITY(h,TONE)) setting_store(h,GRKIT_CORE_TONE,0);
    return recipe_set_modules(h,w);
}
/* Whether the current settings `now` (recipe_capture) equal each setting
   of the look that the words `w` hold and that runs. A recipe that holds
   nothing of the look that runs matches nothing. */
static u32 recipe_words_match(volatile u32 *h,const u32 *w,const u32 *now) {
    u32 look, held=0, c, value;
    look=RECIPE_LOOK(w[0]);
    if(look!=RECIPE_LOOK_KEPT && RECIPE_CAPABILITY(h,TONE)) {
        if(RECIPE_LOOK(now[0])!=look) return 0;
        if(look==RECIPE_LOOK_EFFECT) {
            /* The current adjustments are those that the effect takes. */
            c=recipe_effect(h,RECIPE_CODE(w[0]));
            if(RECIPE_CODE(now[0])!=RECIPE_CODE(w[0]) || RECIPE_KEEP(now)!=RECIPE_KEEP(w) ||
               now[RECIPE_FN_WORD]!=recipe_fn_taken(c<GRKIT_TEXT_RECORDS ? recipe_record(h,c) : 0,w[RECIPE_FN_WORD])) return 0;
        }
        held=1;
    }
    if((w[0]&RECIPE_GRAIN) && RECIPE_CAPABILITY(h,GRAIN)) {
        if(RECIPE_GRAIN_LEVEL(now[0])!=RECIPE_GRAIN_LEVEL(w[0])) return 0;
        if(RECIPE_CAPABILITY(h,GRAIN_SIZE) && RECIPE_GRAIN_SIZE(now[0])!=RECIPE_GRAIN_SIZE(w[0])) return 0;
        held=1;
    }
    for(c=0;c<GRKIT_RECIPE_SETTINGS;++c) {
        if(!RECIPE_SETTING_IS(LOOK,c) || !recipe_setting_gives(w,c,&value) || !recipe_setting_held(now,c)) continue;
        /* While Halation is Off, its size changes nothing. */
        if(recipe_setting_owners[c] && !recipe_setting_owned(w,c)) continue;
        if(recipe_setting_number(now,c)!=value) return 0;
        held=1;
    }
    if(NATIVE_TYPE(w[RECIPE_NATIVE_WORD])) {
        if((now[RECIPE_NATIVE_WORD]^w[RECIPE_NATIVE_WORD])&NATIVE_LOOK_BITS || now[RECIPE_FN_WORD]!=w[RECIPE_FN_WORD] ||
           (now[RECIPE_EXTRA_WORD]^w[RECIPE_EXTRA_WORD])&NATIVE_TYPE_EXTRA_BITS) return 0;
        held=1;
    }
    for(c=0;c<NATIVE_CORRECTIONS;++c) {
        if(!NATIVE_CORRECTION(w[RECIPE_EXTRA_WORD],c)) continue;
        if(NATIVE_CORRECTION(now[RECIPE_EXTRA_WORD],c)!=NATIVE_CORRECTION(w[RECIPE_EXTRA_WORD],c)) return 0;
        held=1;
    }
    /* The exposure settings change from shot to shot, and the settings of
       modules besides the look, as the border, are not the look, so they do
       not decide the match. */
    if(NATIVE_MODE(w[RECIPE_NATIVE_WORD])) {
        if((now[RECIPE_NATIVE_WORD]^w[RECIPE_NATIVE_WORD])&NATIVE_MODE_BITS) return 0;
        if(NATIVE_MODE(w[RECIPE_NATIVE_WORD])==NATIVE_MODE_TEMPERATURE+1U &&
           NATIVE_TEMPERATURE(now[RECIPE_EXTRA_WORD])!=NATIVE_TEMPERATURE(w[RECIPE_EXTRA_WORD])) return 0;
        held=1;
    }
    return held;
}
/* The same for entry e, a recipe or Off. */
static u32 recipe_matches_now(volatile u32 *h,u32 e,const u32 *now) {
    u32 w[GRKIT_RECIPE_WORDS];
    recipe_entry_words(h,e,w);
    return recipe_words_match(h,w,now);
}
/* Whether the current settings match entry e, a recipe or Off. */
static u32 recipe_matches(volatile u32 *h,u32 e) {
    u32 now[GRKIT_RECIPE_WORDS];
    if(!recipe_entry_known(h,e)) return 0;
    recipe_capture(h,now);
    return recipe_matches_now(h,e,now);
}
/* Whether the current settings also equal what the words `w` hold of the
   settings of modules besides the look, such as the border. */
static u32 recipe_others_match(const u32 *w,const u32 *now) {
    u32 c;
    for(c=0;c<GRKIT_RECIPE_SETTINGS;++c) {
        if(RECIPE_SETTING_IS(LOOK,c) || !recipe_setting_held(w,c) || !recipe_setting_held(now,c)) continue;
        if(recipe_setting_number(now,c)!=recipe_setting_number(w,c)) return 0;
    }
    return 1;
}
/* The same, and the exposure settings. */
static u32 recipe_rest_matches(const u32 *w,const u32 *now) {
    static const u32 fields[4]={GRKIT_RECIPE_EV_MASK<<NATIVE_EV_SHIFT,GRKIT_RECIPE_ISO_MASK<<NATIVE_ISO_SHIFT,
        GRKIT_RECIPE_METERING_MASK<<NATIVE_METERING_SHIFT,GRKIT_RECIPE_ND_MASK<<NATIVE_ND_SHIFT};
    u32 c;
    for(c=0;c<4U;++c)
        if(w[NATIVE_EXPOSURE_WORD]&fields[c] && (w[NATIVE_EXPOSURE_WORD]^now[NATIVE_EXPOSURE_WORD])&fields[c]) return 0;
    return recipe_others_match(w,now);
}
/* The recipe of slots 0 .. n - 1 that the current settings match, of those
   that show in ADJ when `shown` is set; or RECIPE_NONE. More than one can
   match, as border and exposure do not decide a match: the last recipe of
   the person wins (recipe_last), then the first one whose border and
   exposure fit too, then the first one. One capture serves each recipe: a
   draw of a page can ask for it on each row. */
static u32 recipe_matching_in(volatile u32 *h,u32 n,u32 shown) {
    u32 e, i, first=RECIPE_NONE, fits=RECIPE_NONE, last=recipe_last(h), now[GRKIT_RECIPE_WORDS], w[GRKIT_RECIPE_WORDS];
    if(!n) return RECIPE_NONE;
    recipe_capture(h,now);
    for(e=0;e<n;++e) {
        if(shown && !recipe_shown(h,e)) continue;
        for(i=0;i<GRKIT_RECIPE_WORDS;++i) w[i]=recipe_at(h,e)[i];
        if(!recipe_words_match(h,w,now)) continue;
        if(last && *recipe_id_at(h,e)==last) return e;
        if(first==RECIPE_NONE) first=e;
        if(fits==RECIPE_NONE && recipe_rest_matches(w,now)) fits=e;
    }
    return fits!=RECIPE_NONE ? fits : first;
}
/* The same of the recipes that are on. */
static u32 recipe_matching(volatile u32 *h,u32 shown) { return recipe_matching_in(h,recipe_entries(h),shown); }
/* The current recipe of ADJ, which lists only the recipes that it shows. */
static u32 recipe_current(volatile u32 *h) { return recipe_matching(h,1); }
/* The recipe of the person (recipe_last) while the current settings are no
   longer those of the recipe, or RECIPE_NONE: they match no recipe and not
   Off, or they match this recipe besides its border. The exposure settings
   change from shot to shot, so they do not count. */
static u32 recipe_modified(volatile u32 *h) {
    u32 e=0, i, n=recipe_entries(h), match, last=recipe_last(h), now[GRKIT_RECIPE_WORDS], w[GRKIT_RECIPE_WORDS];
    if(!last) return RECIPE_NONE;
    while(e<n && *recipe_id_at(h,e)!=last) ++e;
    if(e==n) return RECIPE_NONE;
    match=recipe_matching(h,0);
    if(match==RECIPE_NONE) return recipe_matches(h,RECIPE_ENTRY_OFF) ? RECIPE_NONE : e;
    if(match!=e) return RECIPE_NONE;
    recipe_capture(h,now);
    for(i=0;i<GRKIT_RECIPE_WORDS;++i) w[i]=recipe_at(h,e)[i];
    return recipe_others_match(w,now) ? RECIPE_NONE : e;
}

static void recipe_copy(volatile u32 *to,const volatile u32 *from) {
    u32 i;
    for(i=0;i<GRKIT_RECIPE_WORDS;++i) to[i]=from[i];
}
static void recipe_clear(volatile u32 *w) {
    u32 i;
    for(i=0;i<GRKIT_RECIPE_WORDS;++i) w[i]=0;
}
/* Move slot `from` to slot `to`, both recipes or both undo steps. A recipe
   takes its name and its ID with it, and an undo step its native settings:
   each part of a slot that the core keeps by slot moves here. */
static void recipe_slot_move(volatile u32 *h,u32 to,u32 from) {
    u32 w;
    recipe_copy(recipe_at(h,to),recipe_at(h,from));
    if(to>=GRKIT_RECIPE_SLOTS) { recipe_native_move(h,to,from); return; }
    for(w=0;w<GRKIT_RECIPE_NAME_WORDS;++w) recipe_name_at(h,to)[w]=recipe_name_at(h,from)[w];
    *recipe_id_at(h,to)=*recipe_id_at(h,from);
}
/* Empty slot `slot`: its words, for a recipe its name and ID, and for an
   undo step its native settings. */
static void recipe_slot_clear(volatile u32 *h,u32 slot) {
    u32 w;
    recipe_clear(recipe_at(h,slot));
    if(slot>=GRKIT_RECIPE_SLOTS) { recipe_native_clear(h,slot); return; }
    for(w=0;w<GRKIT_RECIPE_NAME_WORDS;++w) recipe_name_at(h,slot)[w]=0;
    *recipe_id_at(h,slot)=0;
}
/* Move slots first + 1 .. first + n - 1 down by one and clear the last. */
static void recipe_close_gap(volatile u32 *h,u32 first,u32 n) {
    u32 i;
    for(i=first;i+1<n;++i) recipe_slot_move(h,i,i+1);
    if(n) recipe_slot_clear(h,n-1);
}

/* A generated ID for a new recipe (runtime/recipe_id.h): none of the IDs of
   the recipes. 0 when each candidate is taken, and INSTALL generates one at
   the next start. */
static u32 recipe_new_id(volatile u32 *h) {
    u32 attempt, id, i, taken;
    for(attempt=0;attempt<RECIPE_ID_ATTEMPTS;++attempt) {
        id=recipe_id_candidate(attempt);
        taken=!id || id>GRKIT_RECIPE_ID_MAX;
        for(i=0;i<GRKIT_RECIPE_SLOTS && !taken;++i) taken=*recipe_id_at(h,i)==id;
        if(!taken) return id;
    }
    return 0;
}
/* Two recipes have the same name base: the same look and effect, or the
   same native type (runtime/recipe_page.h names them). */
static u32 recipe_same_base(const volatile u32 *a,const u32 *b) {
    if(RECIPE_LOOK(a[0])==RECIPE_LOOK_EFFECT || RECIPE_LOOK(b[0])==RECIPE_LOOK_EFFECT)
        return RECIPE_LOOK(a[0])==RECIPE_LOOK(b[0]) && RECIPE_CODE(a[0])==RECIPE_CODE(b[0]);
    if(NATIVE_TYPE(a[RECIPE_NATIVE_WORD]) || NATIVE_TYPE(b[RECIPE_NATIVE_WORD]))
        return NATIVE_TYPE(a[RECIPE_NATIVE_WORD])==NATIVE_TYPE(b[RECIPE_NATIVE_WORD]);
    return RECIPE_LOOK(a[0])==RECIPE_LOOK(b[0]);
}
/* The current settings as a save holds them, in w: a whole look with the
   exposure settings, and with Off for each module that does not run. The
   number of the automatic name: none for the first recipe of a look, else
   the largest number of the other recipes of that look plus 1 (2 after the
   first). Recipe `self`, which the save replaces, does not count. */
static void recipe_capture_saved(volatile u32 *h,u32 *w,u32 self) {
    u32 n=recipe_count(h), i, number=0, other;
    recipe_capture(h,w);
    recipe_hold_off(w);
    for(i=0;i<n;++i) {
        if(i==self || !recipe_same_base(recipe_at(h,i),w)) continue;
        other=recipe_at(h,i)[0];
        if(number<RECIPE_NUMBER(other)) number=RECIPE_NUMBER(other);
        if(number<1U) number=1U;
    }
    if(number) number=number<RECIPE_NUMBER_MAX ? number+1U : RECIPE_NUMBER_MAX;
    w[0]|=number<<RECIPE_NUMBER_SHIFT;
}
/* Save the current settings as a new recipe that is on, after the other
   recipes that are on: its entry, or RECIPE_FULL while GRKIT_RECIPE_ON_MAX
   recipes are on or all slots are taken. The recipes that are off move down
   by one. The first recipe of a look has no number, the next one the
   largest number of that look plus 1 (2 after the first). The count of
   changes does not move: the caller moves it when the recipe stays
   (recipe_kept), so a recipe that the keyboard takes back never reaches the
   recipe file, also when the camera turns off with the keyboard open. */
static u32 recipe_save(volatile u32 *h) {
    u32 n=recipe_count(h), e=recipe_entries(h), w[GRKIT_RECIPE_WORDS], i;
    if(n>=GRKIT_RECIPE_SLOTS || e>=GRKIT_RECIPE_ON_MAX) return RECIPE_FULL;
    recipe_capture_saved(h,w,RECIPE_NONE);
    for(i=n;i>e;--i) recipe_slot_move(h,i,i-1U);
    /* A new recipe has the automatic name and a new ID. */
    recipe_slot_clear(h,e);
    for(i=0;i<GRKIT_RECIPE_WORDS;++i) recipe_at(h,e)[i]=w[i];
    *recipe_id_at(h,e)=recipe_new_id(h);
    return e;
}
/* The new recipe e of recipe_save stays: the loader saves the recipes. */
static void recipe_kept(volatile u32 *h,u32 e) {
    recipe_last_set(h,*recipe_id_at(h,e));
    GRKIT_RECIPES_CHANGED(h);
}
/* Write the current settings into entry e, as recipe_save captures them.
   The recipe keeps its name, its ID, its place, and whether ADJ shows it.
   It keeps the number of its automatic name while its look stays. */
static void recipe_update(volatile u32 *h,u32 e) {
    u32 w[GRKIT_RECIPE_WORDS], i, was;
    if(e>=recipe_entries(h)) return;
    was=recipe_at(h,e)[0];
    recipe_capture_saved(h,w,e);
    if(recipe_same_base(recipe_at(h,e),w))
        w[0]=(w[0]&~(RECIPE_NUMBER_MAX<<RECIPE_NUMBER_SHIFT))|(was&RECIPE_NUMBER_MAX<<RECIPE_NUMBER_SHIFT);
    w[0]|=was&RECIPE_HIDDEN;
    for(i=0;i<GRKIT_RECIPE_WORDS;++i) recipe_at(h,e)[i]=w[i];
    recipe_last_set(h,*recipe_id_at(h,e));
    GRKIT_RECIPES_CHANGED(h);
}
/* Move slot `from` to slot `to` with its name and ID: the slots between
   them move by one. */
static void recipe_shift(volatile u32 *h,u32 from,u32 to) {
    u32 w[GRKIT_RECIPE_WORDS], name[GRKIT_RECIPE_NAME_WORDS], id, i;
    for(i=0;i<GRKIT_RECIPE_WORDS;++i) w[i]=recipe_at(h,from)[i];
    for(i=0;i<GRKIT_RECIPE_NAME_WORDS;++i) name[i]=recipe_name_at(h,from)[i];
    id=*recipe_id_at(h,from);
    for(i=from;i<to;++i) recipe_slot_move(h,i,i+1U);
    for(i=from;i>to;--i) recipe_slot_move(h,i,i-1U);
    for(i=0;i<GRKIT_RECIPE_WORDS;++i) recipe_at(h,to)[i]=w[i];
    for(i=0;i<GRKIT_RECIPE_NAME_WORDS;++i) recipe_name_at(h,to)[i]=name[i];
    *recipe_id_at(h,to)=id;
}
/* Move entry `from` to entry `to`, as the Order row of the module in the
   GRKit tab of MENU does: the recipes between them move by one entry.
   The lists of ADJ and MENU show the entries in this order, and the recipe
   file keeps it. */
static void recipe_move(volatile u32 *h,u32 from,u32 to) {
    u32 n=recipe_entries(h);
    if(from>=n || to>=n || from==to) return;
    recipe_shift(h,from,to);
    GRKIT_RECIPES_CHANGED(h);
}
/* Remove the recipe in `slot`, on or off: the recipes after it move up. */
static void recipe_remove(volatile u32 *h,u32 slot) {
    if(*recipe_id_at(h,slot)==recipe_last(h)) recipe_last_set(h,0);
    recipe_close_gap(h,slot,recipe_count(h));
    GRKIT_RECIPES_CHANGED(h);
}
/* Delete entry `slot`, as MENU and ADJ do: they list only the entries. */
static void recipe_delete(volatile u32 *h,u32 slot) {
    if(slot<recipe_entries(h)) recipe_remove(h,slot);
}
/* Store the current settings as the newest undo step: its slot. With all
   steps taken, the oldest goes. */
static u32 recipe_undo_push(volatile u32 *h) {
    u32 n=recipe_undo_count(h), w[GRKIT_RECIPE_WORDS], i;
    if(n==GRKIT_RECIPE_UNDO) {
        recipe_close_gap(h,GRKIT_RECIPE_SLOTS,GRKIT_RECIPE_SLOTS+n);
        --n;
    }
    recipe_capture(h,w);
    for(i=0;i<GRKIT_RECIPE_WORDS;++i) recipe_at(h,GRKIT_RECIPE_SLOTS+n)[i]=w[i];
    return GRKIT_RECIPE_SLOTS+n;
}
/* Whether entry e, a recipe or Off, can apply: RECIPE_READY or the
   reason. */
static u32 recipe_entry_reason(volatile u32 *h,u32 e) {
    u32 w[GRKIT_RECIPE_WORDS];
    if(!recipe_entry_known(h,e)) return RECIPE_MISSING;
    recipe_entry_words(h,e,w);
    return recipe_reason(h,w);
}
/* Whether an apply of the words w of the recipe with ID `id` changes a
   setting, or the last recipe if there is one. During the ADJ preview of the recipe, the
   native settings before it are the copy of the preview. While the camera
   takes still pictures, a change of only the movie settings does not count:
   the person sees none, so an undo of it would look like no undo. */
static u32 recipe_changes(volatile u32 *h,const u32 *w,u32 id) {
    u32 look=RECIPE_LOOK(w[0]), before=h[GRKIT_HOST_RECIPE_PREVIEW/4], record;
    if(recipe_last(h) && recipe_last(h)!=id) return 1;
    if(look==RECIPE_LOOK_EFFECT) {
        record=recipe_record(h,recipe_effect(h,RECIPE_CODE(w[0])));
        if(h[GRKIT_HOST_ACTIVE/4]!=record || recipe_keep_read(record)!=RECIPE_KEEP(w) ||
           recipe_fn_read(record)!=recipe_fn_taken(record,w[RECIPE_FN_WORD])) return 1;
    }
    else if(look==RECIPE_LOOK_OFF && RECIPE_CAPABILITY(h,TONE) && setting_value(h,GRKIT_CORE_TONE)) return 1;
    return !recipe_modules_match(h,w) || native_differs(w,before ? before : native_record(),!tone_movie(h));
}
/* Apply the words w of the recipe with ID `id`, or of Off with 0:
   RECIPE_READY with the RECIPE_SKIPPED bits of the settings that it left
   out, or the reason, and then nothing changes. The settings before it
   become an undo step, which also keeps the native settings and the effect
   that the apply writes, and the last recipe. An apply that changes
   nothing, as of a recipe that was just updated, takes no step: an undo of
   it would show no change. */
static u32 recipe_apply_words(volatile u32 *h,const u32 *w,u32 id) {
    u32 reason=recipe_reason(h,w), slot, skipped;
    if(reason!=RECIPE_READY) return reason;
    slot=recipe_changes(h,w,id) ? recipe_undo_push(h) : RECIPE_NONE;
    recipe_look_keep(h,w,slot);
    skipped=recipe_set(h,w);
    recipe_native_apply(h,w,slot);
    recipe_last_set(h,id);
    return RECIPE_READY|skipped;
}
/* Apply entry e, a recipe or Off. */
static u32 recipe_apply(volatile u32 *h,u32 e) {
    u32 w[GRKIT_RECIPE_WORDS];
    if(!recipe_entry_known(h,e)) return RECIPE_MISSING;
    recipe_entry_words(h,e,w);
    return recipe_apply_words(h,w,e==RECIPE_ENTRY_OFF ? 0U : *recipe_id_at(h,e));
}
/* Restore the newest undo step and remove it: its GRKit settings, the
   adjustments of the effect of the recipe, and the native settings that the
   apply changed, as they were. A step that kept no
   native settings writes those of its words that the camera supports. A
   step whose effect is no longer installed restores the settings that it
   can. */
static void recipe_undo(volatile u32 *h) {
    u32 n=recipe_undo_count(h), w[GRKIT_RECIPE_WORDS], i, slot;
    if(!n) return;
    slot=GRKIT_RECIPE_SLOTS+n-1U;
    for(i=0;i<GRKIT_RECIPE_WORDS;++i) w[i]=recipe_at(h,slot)[i];
    if(recipe_reason(h,w)==RECIPE_MISSING) w[0]&=~RECIPE_LOOK_MASK;
    recipe_look_undo(h,slot);
    recipe_set(h,w);
    if(!recipe_native_undo(h,slot) && native_supported(w)) native_write(w,0,0);
    recipe_slot_clear(h,slot);
}
/* Drop the undo steps and the last recipe: the mode dial put other settings
   in place (runtime/mode_dial.h), and an undo would write those from before
   into them. */
static void recipe_history_clear(volatile u32 *h) {
    u32 n=recipe_undo_count(h);
    while(n) recipe_slot_clear(h,GRKIT_RECIPE_SLOTS+--n);
    recipe_last_set(h,0);
}
#endif
