#ifndef GRKIT_RECIPE_UNDO_H
#define GRKIT_RECIPE_UNDO_H
/* The native settings of the undo steps of the recipes (runtime/recipes.h).
   An undo step holds the settings before an apply as a recipe. That alone
   does not give the native settings back as they were: a recipe holds the
   type of the active set but not the set, and it holds the parameters of
   one type and the shifts of one mode, while an apply writes those of the
   type and the mode of its recipe.

   So an apply also keeps, in the services block (SERVICES_UNDO), the words
   that it wrote and the value before it of each byte of the settings record
   that it wrote (runtime/native_look.h: native_keep). Undo builds the
   settings record from before the apply: a copy of the record now, in the
   copy of the ADJ preview (runtime/recipe_preview.h), with the kept bytes.
   Then it writes back each field that the apply wrote and that differs
   (native_sync, NATIVE_RESTORE): the active set, a Custom set included,
   the type of the main set and the parameters of the type of the recipe,
   of still pictures and of movies, the white balance mode and the shifts of the mode of the recipe, the
   color temperature, the corrections, and the exposure settings.

   An apply also writes the Fn adjustments and the kept color of its recipe
   into the effect of the recipe. The step keeps those of the effect from
   before (recipe_look_keep), as the settings before the apply can show
   another effect.

   Without the services block or the settings record, a step keeps nothing,
   and undo writes the native settings of its words (runtime/recipes.h).

   The includer defines the services (runtime/services.h), the recipes, the
   native settings, and the preview. */

_Static_assert(UNDO_KEPT_MAX>=NATIVE_KEEP_MAX,"an undo step keeps each byte that an apply writes");
_Static_assert(PREVIEW_IMAGE_BYTES<=0x10000U,"a kept offset fits in the low half");

/* The native settings of undo step `slot`, or 0 without the services
   block. */
static volatile u32 *undo_native(volatile u32 *h,u32 slot) {
    if(!h[GRKIT_HOST_SERVICES/4] || slot<GRKIT_RECIPE_SLOTS || slot>=RECIPE_ALL) return 0;
    return services_word(h,SERVICES_UNDO+(slot-GRKIT_RECIPE_SLOTS)*UNDO_STEP_SIZE);
}
/* Write the native settings of the words w, which undo step `slot` keeps.
   During the ADJ preview of the recipe, the settings before it are the
   copy of the preview. */
static void recipe_native_apply(volatile u32 *h,const u32 *w,u32 slot) {
    volatile u32 *step=undo_native(h,slot);
    u32 i, before=h[GRKIT_HOST_RECIPE_PREVIEW/4];
    if(!step) { native_write(w,0,0); return; }
    for(i=0;i<GRKIT_RECIPE_WORDS;++i) step[UNDO_WORDS/4U+i]=w[i];
    native_write(w,step+UNDO_KEPT/4U,before ? before : native_record());
}
/* A copy of the settings record in `image` (PREVIEW_IMAGE_BYTES) with the
   bytes that `kept` holds: the record before the write that kept them. */
static void native_before(const volatile u32 *kept,u32 record,u32 image) {
    u32 i, at;
    for(i=0;i<PREVIEW_IMAGE_BYTES;i+=4U) WORD(image,i)=WORD(record,i);
    for(i=1;i<kept[0];++i) {
        at=kept[i]&0xffffU;
        if(at<PREVIEW_IMAGE_BYTES) BYTE(image,at)=(u8)(kept[i]>>16);
    }
}
/* Write back the native settings that undo step `slot` kept: 1, or 0 when
   it kept none. A preview ends first: undo uses its copy. */
static u32 recipe_native_undo(volatile u32 *h,u32 slot) {
    volatile u32 *step=undo_native(h,slot), *kept;
    u32 live, image;
    if(!step || !step[UNDO_KEPT/4U]) return 0;
    live=native_record();
    if(!live) return 0;
    recipe_preview_show(h,RECIPE_NONE);
    image=preview_image(h);
    kept=step+UNDO_KEPT/4U;
    native_before(kept,live,image);
    native_sync(live,image,step+UNDO_WORDS/4U,0,NATIVE_RESTORE);
    return 1;
}
static u32 recipe_last(volatile u32 *h) { return h[GRKIT_HOST_SERVICES/4] ? services_word(h,SERVICES_RECIPE_LAST)[0] : 0U; }
static void recipe_last_set(volatile u32 *h,u32 id) {
    if(h[GRKIT_HOST_SERVICES/4]) services_word(h,SERVICES_RECIPE_LAST)[0]=id;
}
/* Before an apply of the words w: keep its effect as it is, and the last
   recipe, in undo step `slot`. */
static void recipe_look_keep(volatile u32 *h,const u32 *w,u32 slot) {
    volatile u32 *step=undo_native(h,slot), *look;
    u32 index, record;
    if(!step) return;
    step[UNDO_LAST/4U]=recipe_last(h);
    look=step+UNDO_LOOK/4U;
    look[0]=0;
    if(RECIPE_LOOK(w[0])!=RECIPE_LOOK_EFFECT) return;
    index=recipe_effect(h,RECIPE_CODE(w[0]));
    if(index>=GRKIT_TEXT_RECORDS) return;
    record=recipe_record(h,index);
    look[0]=UNDO_LOOK_HELD|RECIPE_CODE(w[0]);
    look[1]=recipe_fn_read(record);
    look[2]=recipe_keep_read(record);
}
/* Give the effect that undo step `slot` kept its adjustments back, and the
   last recipe. The effect can have another record since, or none. */
static void recipe_look_undo(volatile u32 *h,u32 slot) {
    volatile u32 *step=undo_native(h,slot), *look;
    u32 index;
    if(!step) return;
    recipe_last_set(h,step[UNDO_LAST/4U]);
    look=step+UNDO_LOOK/4U;
    if(!(look[0]&UNDO_LOOK_HELD)) return;
    index=recipe_effect(h,look[0]&RECIPE_CODE_MASK);
    if(index<GRKIT_TEXT_RECORDS) recipe_look_write(h,recipe_record(h,index),look[1],look[2]);
}
static void recipe_native_move(volatile u32 *h,u32 to,u32 from) {
    volatile u32 *a=undo_native(h,to), *b=undo_native(h,from);
    u32 i;
    if(a && b) for(i=0;i<UNDO_STEP_SIZE/4U;++i) a[i]=b[i];
}
static void recipe_native_clear(volatile u32 *h,u32 slot) {
    volatile u32 *a=undo_native(h,slot);
    u32 i;
    if(a) for(i=0;i<UNDO_STEP_SIZE/4U;++i) a[i]=0;
}

/* ---- Movies at a user mode ------------------------------------------------
   The same kept bytes give movies back their Image Control and white
   balance after a user mode of the mode dial (runtime/mode_dial.h:
   dial_movie). */
/* Give movies the type and the parameters of still pictures that the
   settings record holds, from their active set, where movies have them,
   and the white balance of still pictures: the firmware loads no Image
   Control and no white balance of movies with a user mode
   (runtime/mode_dial.h: dial_land). Only a field that differs is written,
   and a type or a mode that movies do not have changes nothing.

   With `words` (GRKIT_RECIPE_WORDS) and `kept` (a count word and
   NATIVE_KEEP_MAX words), the follow keeps the words that it gave movies
   and the value before it of each byte of their fields (native_keep), for
   native_movie_restore. A follow after one that `kept` holds starts from
   the settings before that one, which it builds in `image`: a field that
   the new words do not hold goes back, and `kept` holds the first values.
   1 when movies differ from the kept values then. */
static u32 native_movie_follow(volatile u32 *words,volatile u32 *kept,u32 image) {
    u32 record=native_record(), w[GRKIT_RECIPE_WORDS], old[GRKIT_RECIPE_WORDS], i, differ=0;
    NativeSync s;
    if(!record) return 0;
    w[NATIVE_LEVELS_WORD]=0; w[NATIVE_LOOK_WORD]=0; w[NATIVE_EXTRA_WORD]=0; w[NATIVE_EXPOSURE_WORD]=0;
    native_read_at(w,1,record);
    s.live=record; s.base=record; s.mode=NATIVE_FOLLOW; s.from=0; s.to=w; s.keep=0; s.before=0; s.differ=0; s.still=0;
    if(words) {
        if(kept[0]>1U) {
            native_before(kept,record,image);
            for(i=0;i<GRKIT_RECIPE_WORDS;++i) old[i]=words[i];
            s.base=image;
            s.from=old;
        }
        kept[0]=1;
        s.keep=kept;
        s.before=s.base;
    }
    native_movie_run(&s);
    if(!words) return 0;
    for(i=0;i<GRKIT_RECIPE_WORDS;++i) words[i]=w[i];
    for(i=1;i<kept[0];++i) differ|=BYTE(record,kept[i]&0xffffU)!=(u8)(kept[i]>>16);
    return differ;
}
/* Write back each field of movies that the follows of `words` and `kept`
   wrote and that differs from its kept value, and keep nothing more. */
static void native_movie_restore(const volatile u32 *words,volatile u32 *kept,u32 image) {
    u32 record=native_record(), old[GRKIT_RECIPE_WORDS], i;
    NativeSync s;
    if(record && kept[0]>1U) {
        native_before(kept,record,image);
        for(i=0;i<GRKIT_RECIPE_WORDS;++i) old[i]=words[i];
        s.live=record; s.base=image; s.mode=NATIVE_RESTORE; s.from=old; s.to=0; s.keep=0; s.before=0; s.differ=0; s.still=0;
        native_movie_run(&s);
    }
    kept[0]=0;
}
#endif
