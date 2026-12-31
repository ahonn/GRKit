#ifndef GRKIT_DEVELOP_RECIPE_H
#define GRKIT_DEVELOP_RECIPE_H
/* A recipe in a RAW development: the GRKit list of the development applies
   the look of a recipe to the development only (runtime/menu.c:
   develop_list_step). The shooting settings, the undo steps, and the last
   recipe stay as they are.

   The effect goes to the development as its row of Film Look does
   (runtime/develop_film.h), with the Fn adjustments and the kept color of
   the recipe in the Standard set. The settings of Grain, Glow, and Border
   go to the copy of the development (runtime/develop_settings.h). The
   native settings go to RawDevelopmentModel (runtime/develop_film.h). The exposure settings
   belong to the shot, and Highlight Correction has no value in the model,
   so a development leaves them out. The white balance of a photo belongs
   to it too: Off gives back the white balance and the corrections that the
   development had before its recipe, not those of the Off recipe.

   The includer includes runtime/recipes.h and runtime/develop_film.h. */
/* The value of the model for each portable type and each portable white
   balance mode (runtime/native.h), 0 for none, and the byte of a parameter
   set for each portable parameter, DEVELOP_NO_KIND for none. */
static const u8 develop_types[NATIVE_TYPES]=DEVELOP_TYPES;
static const u8 develop_balances[NATIVE_MODES]=DEVELOP_BALANCES;
static const u8 develop_parameter_kinds[NATIVE_PARAMETERS]=DEVELOP_PARAMETER_KINDS;
#define DEVELOP_NO_KIND 0xffU

/* Set byte `at` of the model to `v`, or with `other`, change nothing and
   set *other when the byte has another value. So the same code applies a
   recipe and compares it with the development, which a preview may read at
   the same time. */
static void develop_put(u32 *other,u32 at,u32 v) {
    if(!other) DEVELOP_FIELD(at)=(u8)v;
    else if(DEVELOP_FIELD(at)!=(u8)v) *other=1;
}
/* Store parameter p of Image Control `value` in its set. */
static void develop_type_store(u32 *other,u32 value,u32 p,u32 v) {
    u32 kind=develop_parameter_kinds[p];
    if(kind!=DEVELOP_NO_KIND) develop_put(other,DEVELOP_PARAMETERS+(value-DEVELOP_STANDARD)*DEVELOP_SET_SIZE+kind,v);
}
/* The native type of the words with its parameters. */
static void develop_type_write(u32 *other,const u32 *w) {
    u32 t=NATIVE_TYPE(w[NATIVE_LOOK_WORD]), value, digits=w[NATIVE_LEVELS_WORD], p, rest, grain;
    if(!t || !(value=develop_types[--t])) return;
    develop_put(other,DEVELOP_CATEGORY,0);
    develop_put(other,DEVELOP_VALUES,value);
    for(p=0;p<NATIVE_LEVELS;++p) {
        rest=native_div9(digits);
        if(native_field(t,p)) develop_type_store(other,value,p,native_level(digits-9U*rest));
        digits=rest;
    }
    if(native_tone(t)<NATIVE_PARAMETERS) develop_type_store(other,value,native_tone(t),NATIVE_TONE(w[NATIVE_LOOK_WORD]));
    if(native_field(t,NATIVE_PARAMETER_HDRINTENSE))
        develop_type_store(other,value,NATIVE_PARAMETER_HDRINTENSE,NATIVE_INTENSITY(w[NATIVE_LOOK_WORD]));
    if(native_field(t,NATIVE_PARAMETER_FILTEREFFECTCUSTOM))
        develop_type_store(other,value,NATIVE_PARAMETER_FILTEREFFECTCUSTOM,NATIVE_FILTER(w[NATIVE_LOOK_WORD]));
    if(native_field(t,NATIVE_PARAMETER_SOLARIZATIONTYPE))
        develop_type_store(other,value,NATIVE_PARAMETER_SOLARIZATIONTYPE,NATIVE_SOLARIZATION(w[NATIVE_EXTRA_WORD]));
    if(!native_field(t,NATIVE_PARAMETER_PARTICLE)) return;
    grain=NATIVE_GRAIN(w[NATIVE_EXTRA_WORD]);
#ifdef DEVELOP_GRAIN_STRENGTH
    develop_type_store(other,value,NATIVE_PARAMETER_PARTICLE,grain!=0);
    if(grain) {
        develop_put(other,DEVELOP_GRAIN_STRENGTH+2U*value,(grain-1U));
        develop_put(other,DEVELOP_GRAIN_SIZE+2U*value,NATIVE_GRAIN_SIZE(w[NATIVE_EXTRA_WORD]));
    }
#else
    develop_type_store(other,value,NATIVE_PARAMETER_PARTICLE,native_grain_particle(grain));
#endif
}
/* The white balance and the corrections of a development, as bytes: the
   fields from DEVELOP_BALANCE, then the corrections. */
static const u16 develop_corrections[]={DEVELOP_SHADOW,DEVELOP_PERIPHERAL,DEVELOP_NOISE};
#define BALANCE_AT(at) ((at)-DEVELOP_BALANCE)
#define BALANCE_SHADOW DEVELOP_BALANCE_SIZE
#define BALANCE_PERIPHERAL (BALANCE_SHADOW+1U)
#define BALANCE_NOISE (BALANCE_SHADOW+2U)
#define BALANCE_BYTES (BALANCE_SHADOW+3U)
_Static_assert(BALANCE_BYTES<=DEVELOP_COPY_BALANCE_BYTES,"DEVELOP_COPY_BALANCE holds the white balance and the corrections");
static u32 develop_balance_field(u32 i) {
    return i<DEVELOP_BALANCE_SIZE ? DEVELOP_BALANCE+i : develop_corrections[i-DEVELOP_BALANCE_SIZE];
}
/* The white balance and the corrections of the words, over those in `b`. */
static void develop_balance_words(u8 *b,const u32 *w) {
    u32 mode=NATIVE_MODE(w[NATIVE_LOOK_WORD]), value, v;
    if(mode && (value=develop_balances[--mode])) {
        b[0]=(u8)value;
        if(native_mode_shifts[mode]) {
            b[BALANCE_AT(DEVELOP_BALANCE_BA)+value]=(u8)NATIVE_BA(w[NATIVE_LOOK_WORD]);
            b[BALANCE_AT(DEVELOP_BALANCE_GM)+value]=(u8)NATIVE_GM(w[NATIVE_LOOK_WORD]);
        }
        if(mode==NATIVE_MODE_TEMPERATURE) {
            v=NATIVE_TEMPERATURE_MIN+NATIVE_TEMPERATURE(w[NATIVE_EXTRA_WORD])*NATIVE_TEMPERATURE_STEP;
            b[BALANCE_AT(DEVELOP_TEMPERATURE)]=(u8)v;
            b[BALANCE_AT(DEVELOP_TEMPERATURE)+1U]=(u8)(v>>8);
        }
    }
    /* Shadow: Auto, Low, Medium, High, Off are 1 to 5, as the words hold them. */
    v=NATIVE_CORRECTION(w[NATIVE_EXTRA_WORD],1U);
    if(v) b[BALANCE_SHADOW]=(u8)v;
    /* Peripheral Illumination: the words hold 1 Off and 2 On, the model 1 On
       and 2 Off. */
    v=NATIVE_CORRECTION(w[NATIVE_EXTRA_WORD],2U);
    if(v) b[BALANCE_PERIPHERAL]=(u8)(3U-v);
    /* Noise Reduction: Auto, Low, Medium, High, then Off is 5. A
       development has no Custom. */
    v=NATIVE_CORRECTION(w[NATIVE_EXTRA_WORD],3U);
    if(v && v!=5U) b[BALANCE_NOISE]=(u8)(v==6U ? 5U : v);
}
/* Give the development the white balance and the corrections of the words,
   or none for Off (`w` 0), over those that it had before its first recipe,
   which the copy of the development keeps, so that nothing of another recipe
   stays. With `other`, compare them (develop_put). */
static void develop_balance_write(volatile u32 *h,u32 *other,const u32 *w) {
    volatile u8 *kept=(volatile u8 *)develop_word(h,DEVELOP_COPY_BALANCE);
    volatile u32 *balanced=develop_word(h,DEVELOP_COPY_BALANCED);
    u8 b[BALANCE_BYTES];
    u32 i;
    if(!w && !balanced[0]) return;
    for(i=0;i<BALANCE_BYTES;++i) {
        b[i]=balanced[0] ? kept[i] : DEVELOP_FIELD(develop_balance_field(i));
        if(!other) kept[i]=b[i];
    }
    if(!other) balanced[0]=1;
    if(w) develop_balance_words(b,w);
    for(i=0;i<BALANCE_BYTES;++i) develop_put(other,develop_balance_field(i),b[i]);
}
/* The effect of the words with its Fn adjustments, or native processing. */
static void develop_look_write(volatile u32 *h,const u32 *w) {
    u32 record, value, rest, i;
    if(RECIPE_LOOK(w[0])!=RECIPE_LOOK_EFFECT) {
        if(RECIPE_LOOK(w[0])==RECIPE_LOOK_OFF || NATIVE_TYPE(w[NATIVE_LOOK_WORD])) {
            h[GRKIT_HOST_DEVELOP/4]=1;
            develop_set(h);
        }
        return;
    }
    record=recipe_record(h,recipe_effect(h,RECIPE_CODE(w[0])));
    develop_effect_set(h,record);
    value=recipe_fn_taken(record,w[RECIPE_FN_WORD]);
    for(i=0;i<sizeof(develop_kinds);++i) {
        rest=recipe_div9(value);
        DEVELOP_SET(develop_kinds[i])=(u8)record_level(record,i,value-9U*rest);
        value=rest;
    }
#ifdef DEVELOP_KEEP
    if(WORD(record,GRKIT_RECORD_MONOCHROME)&2U) DEVELOP_SET(PARAMETER_KEEP_KIND)=(u8)RECIPE_KEEP(w);
#endif
    /* The kept color of the set goes to the record. */
    develop_set(h);
}
/* Whether the development has the effect of the words with its Fn
   adjustments, or none for a native type or Off. */
static u32 develop_look_matches(volatile u32 *h,const u32 *w) {
    u32 record, value, rest, i;
    if(RECIPE_LOOK(w[0])!=RECIPE_LOOK_EFFECT)
        return (RECIPE_LOOK(w[0])!=RECIPE_LOOK_OFF && !NATIVE_TYPE(w[NATIVE_LOOK_WORD])) || h[GRKIT_HOST_DEVELOP/4]<=1U;
    record=recipe_record(h,recipe_effect(h,RECIPE_CODE(w[0])));
    if(h[GRKIT_HOST_DEVELOP/4]!=record) return 0;
    value=recipe_fn_taken(record,w[RECIPE_FN_WORD]);
    for(i=0;i<sizeof(develop_kinds);++i) {
        rest=recipe_div9(value);
        if(develop_parameter(h,record,i,1)!=record_level(record,i,value-9U*rest)) return 0;
        value=rest;
    }
#ifdef DEVELOP_KEEP
    if(WORD(record,GRKIT_RECORD_MONOCHROME)&2U)
        return (h[GRKIT_HOST_DEVELOP_FILLED/4]==record ? DEVELOP_SET(PARAMETER_KEEP_KIND) : develop_keep_color(h,record))==RECIPE_KEEP(w);
#endif
    return 1;
}
/* The recipes of a development are numbers: 0 none, 1 Off, 2 + i the recipe
   of shown position i. The entry of number n (runtime/recipes.h), or
   RECIPE_NONE. */
static u32 develop_recipe_entry(volatile u32 *h,u32 n) {
    return !n ? RECIPE_NONE : n==1U ? RECIPE_ENTRY_OFF : recipe_shown_at(h,n-2U);
}
/* Whether the development is as recipe n leaves it. */
static u32 develop_recipe_matches(volatile u32 *h,u32 n) {
    u32 w[GRKIT_RECIPE_WORDS], other=0, e=develop_recipe_entry(h,n);
    if(!recipe_entry_known(h,e)) return 0;
    recipe_entry_words(h,e,w);
    if(recipe_reason(h,w)!=RECIPE_READY || !develop_look_matches(h,w) || !recipe_modules_match(h,w)) return 0;
    develop_type_write(&other,w);
    develop_balance_write(h,&other,e!=RECIPE_ENTRY_OFF ? w : 0);
    return !other;
}
/* Find the recipe that the development matches (DEVELOP_COPY_RECIPE): the one
   before, which the development applied, then each recipe, then Off. A step
   of the list finds it, and the text and icon hooks read it. */
static void develop_recipe_find(volatile u32 *h) {
    volatile u32 *at=develop_word(h,DEVELOP_COPY_RECIPE);
    u32 n, last=recipe_shown_count(h)+1U;
    if(at[0] && develop_recipe_matches(h,at[0])) return;
    for(n=2;n<=last && !develop_recipe_matches(h,n);++n) {}
    at[0]=n<=last ? n : develop_recipe_matches(h,1U);
}
/* Apply recipe n to the development. DEVELOP_COPY_RESULT gets its result
   (runtime/recipes.h: recipe_apply_words): a recipe that cannot apply
   changes nothing. */
static void develop_recipe_apply(volatile u32 *h,u32 n) {
    u32 w[GRKIT_RECIPE_WORDS], e=develop_recipe_entry(h,n), reason;
    if(!recipe_entry_known(h,e)) return;
    recipe_entry_words(h,e,w);
    reason=recipe_reason(h,w);
    develop_word(h,DEVELOP_COPY_RESULT)[0]=reason;
    if(reason!=RECIPE_READY) return;
    develop_look_write(h,w);
    develop_word(h,DEVELOP_COPY_RESULT)[0]=recipe_set_modules(h,w);
    develop_type_write(0,w);
    develop_balance_write(h,0,e!=RECIPE_ENTRY_OFF ? w : 0);
    develop_word(h,DEVELOP_COPY_RECIPE)[0]=n;
    develop_model_changed();
}
#endif
