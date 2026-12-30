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

/* Store parameter p of Image Control `value` in its set. */
static void develop_type_store(u32 value,u32 p,u32 v) {
    u32 kind=develop_parameter_kinds[p];
    if(kind!=DEVELOP_NO_KIND) DEVELOP_FIELD(DEVELOP_PARAMETERS+(value-DEVELOP_STANDARD)*DEVELOP_SET_SIZE+kind)=(u8)v;
}
/* The native type of the words with its parameters. */
static void develop_type_write(const u32 *w) {
    u32 t=NATIVE_TYPE(w[NATIVE_LOOK_WORD]), value, digits=w[NATIVE_LEVELS_WORD], p, rest, grain;
    if(!t || !(value=develop_types[--t])) return;
    develop_type_select(0,value);
    for(p=0;p<NATIVE_LEVELS;++p) {
        rest=native_div9(digits);
        if(native_field(t,p)) develop_type_store(value,p,native_level(digits-9U*rest));
        digits=rest;
    }
    if(native_tone(t)<NATIVE_PARAMETERS) develop_type_store(value,native_tone(t),NATIVE_TONE(w[NATIVE_LOOK_WORD]));
    if(native_field(t,NATIVE_PARAMETER_HDRINTENSE))
        develop_type_store(value,NATIVE_PARAMETER_HDRINTENSE,NATIVE_INTENSITY(w[NATIVE_LOOK_WORD]));
    if(native_field(t,NATIVE_PARAMETER_FILTEREFFECTCUSTOM))
        develop_type_store(value,NATIVE_PARAMETER_FILTEREFFECTCUSTOM,NATIVE_FILTER(w[NATIVE_LOOK_WORD]));
    if(native_field(t,NATIVE_PARAMETER_SOLARIZATIONTYPE))
        develop_type_store(value,NATIVE_PARAMETER_SOLARIZATIONTYPE,NATIVE_SOLARIZATION(w[NATIVE_EXTRA_WORD]));
    if(!native_field(t,NATIVE_PARAMETER_PARTICLE)) return;
    grain=NATIVE_GRAIN(w[NATIVE_EXTRA_WORD]);
#ifdef DEVELOP_GRAIN_STRENGTH
    develop_type_store(value,NATIVE_PARAMETER_PARTICLE,grain!=0);
    if(grain) {
        DEVELOP_FIELD(DEVELOP_GRAIN_STRENGTH+2U*value)=(u8)(grain-1U);
        DEVELOP_FIELD(DEVELOP_GRAIN_SIZE+2U*value)=(u8)NATIVE_GRAIN_SIZE(w[NATIVE_EXTRA_WORD]);
    }
#else
    develop_type_store(value,NATIVE_PARAMETER_PARTICLE,native_grain_particle(grain));
#endif
}
/* The white balance and the corrections of the words. */
static void develop_balance_write(const u32 *w) {
    u32 mode=NATIVE_MODE(w[NATIVE_LOOK_WORD]), value, v;
    if(mode && (value=develop_balances[--mode])) {
        DEVELOP_FIELD(DEVELOP_BALANCE)=(u8)value;
        if(native_mode_shifts[mode]) {
            DEVELOP_FIELD(DEVELOP_BALANCE_BA+value)=(u8)NATIVE_BA(w[NATIVE_LOOK_WORD]);
            DEVELOP_FIELD(DEVELOP_BALANCE_GM+value)=(u8)NATIVE_GM(w[NATIVE_LOOK_WORD]);
        }
        if(mode==NATIVE_MODE_TEMPERATURE) {
            v=NATIVE_TEMPERATURE_MIN+NATIVE_TEMPERATURE(w[NATIVE_EXTRA_WORD])*NATIVE_TEMPERATURE_STEP;
            DEVELOP_FIELD(DEVELOP_TEMPERATURE)=(u8)v;
            DEVELOP_FIELD(DEVELOP_TEMPERATURE+1U)=(u8)(v>>8);
        }
    }
    /* Shadow: Auto, Low, Medium, High, Off are 1 to 5, as the words hold them. */
    v=NATIVE_CORRECTION(w[NATIVE_EXTRA_WORD],1U);
    if(v) DEVELOP_FIELD(DEVELOP_SHADOW)=(u8)v;
    /* Peripheral Illumination: the words hold 1 Off and 2 On, the model 1 On
       and 2 Off. */
    v=NATIVE_CORRECTION(w[NATIVE_EXTRA_WORD],2U);
    if(v) DEVELOP_FIELD(DEVELOP_PERIPHERAL)=(u8)(3U-v);
    /* Noise Reduction: Auto, Low, Medium, High, then Off is 5. A
       development has no Custom. */
    v=NATIVE_CORRECTION(w[NATIVE_EXTRA_WORD],3U);
    if(v && v!=5U) DEVELOP_FIELD(DEVELOP_NOISE)=(u8)(v==6U ? 5U : v);
}
/* Keep the white balance and the corrections of the model in the copy of
   the development, or with `back` give them back. */
static void develop_balance_keep(volatile u32 *h,u32 back) {
    static const u16 corrections[]={DEVELOP_SHADOW,DEVELOP_PERIPHERAL,DEVELOP_NOISE};
    volatile u8 *kept=(volatile u8 *)develop_word(h,DEVELOP_COPY_BALANCE);
    u32 i, at;
    _Static_assert(DEVELOP_BALANCE_SIZE+sizeof(corrections)/sizeof(corrections[0])<=DEVELOP_COPY_BALANCE_BYTES,
                   "DEVELOP_COPY_BALANCE holds the white balance and the corrections");
    for(i=0;i<DEVELOP_BALANCE_SIZE+sizeof(corrections)/sizeof(corrections[0]);++i) {
        at=i<DEVELOP_BALANCE_SIZE ? DEVELOP_BALANCE+i : corrections[i-DEVELOP_BALANCE_SIZE];
        if(back) DEVELOP_FIELD(at)=kept[i];
        else kept[i]=DEVELOP_FIELD(at);
    }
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
/* The row of the recipe that the development applied last, or 0 without one
   or after another choice in Film Look or Image Control. */
static u32 develop_recipe_row(volatile u32 *h) {
    u32 w[GRKIT_RECIPE_WORDS], row=develop_word(h,DEVELOP_COPY_RECIPE)[0], t;
    if(!row || row>recipe_shown_count(h)) return 0;
    recipe_entry_words(h,recipe_shown_at(h,row-1U),w);
    if(RECIPE_LOOK(w[0])==RECIPE_LOOK_EFFECT)
        return h[GRKIT_HOST_DEVELOP/4]==recipe_record(h,recipe_effect(h,RECIPE_CODE(w[0]))) ? row : 0;
    if(develop_index(h)!=DEVELOP_NONE) return 0;
    t=NATIVE_TYPE(w[NATIVE_LOOK_WORD]);
    if(!t || !develop_types[t-1U]) return row;
    return !DEVELOP_FIELD(DEVELOP_CATEGORY) && DEVELOP_FIELD(DEVELOP_VALUES)==develop_types[t-1U] ? row : 0;
}
/* Apply entry e, a recipe or Off, of row `row` of the list to the
   development. An entry that cannot apply changes nothing. */
static void develop_recipe_apply(volatile u32 *h,u32 e,u32 row) {
    u32 w[GRKIT_RECIPE_WORDS], applied=develop_word(h,DEVELOP_COPY_RECIPE)[0];
    if(!recipe_entry_known(h,e)) return;
    recipe_entry_words(h,e,w);
    if(recipe_reason(h,w)!=RECIPE_READY) return;
    develop_look_write(h,w);
    (void)recipe_set_modules(h,w);
    develop_type_write(w);
    if(e==RECIPE_ENTRY_OFF) {
        if(applied) develop_balance_keep(h,1);
    }
    else {
        if(!applied) develop_balance_keep(h,0);
        develop_balance_write(w);
    }
    develop_word(h,DEVELOP_COPY_RECIPE)[0]=row;
    develop_model_changed();
}
#endif
