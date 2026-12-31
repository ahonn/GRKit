#ifndef GRKIT_DEVELOP_FILM_H
#define GRKIT_DEVELOP_FILM_H
/* Film Look in a RAW development: the GRKit list of the development shows
   Off and the effects of its page in ADJ (runtime/tone_page.h), and applies
   them to the development only (GRKIT_HOST_DEVELOP, runtime/menu.c). The
   Image Control list of the development shows the effects too, after its
   native rows (runtime/menu.c: develop_row).

   An effect is native Standard to RawDevelopmentModel, so the choice of an
   effect selects Standard, and Off gives back the Image Control that the
   development had before its effect (GRKIT_HOST_DEVELOP_TYPE). The target
   headers give the fields of the model, and FW_DEVELOP_PUSH passes the whole
   model on to the processing, as the start of a development does.

   The includer includes runtime/develop.h, and defines DEVELOP_FIELD,
   develop_set, develop_index, and develop_record (runtime/menu.c). A host
   test defines DEVELOP_FIELD and DEVELOP_PUSH. */
#ifndef DEVELOP_PUSH
#define DEVELOP_PUSH() ((void)CALL1(FW_DEVELOP_PUSH)(FW_DEVELOP_MODEL))
#endif
/* After a change of the model at OK: pass it on, and on GR IV develop the
   preview again, which the OK of the list asked for before the change. */
static void develop_model_changed(void) {
    DEVELOP_PUSH();
#ifdef DEVELOP_PREVIEW_AGAIN
    DEVELOP_FIELD(DEVELOP_PREVIEW_AGAIN)=1;
#endif
}
/* Select an Image Control in the model. */
static void develop_type_select(u32 category,u32 value) {
    DEVELOP_FIELD(DEVELOP_CATEGORY)=(u8)category;
    DEVELOP_FIELD(DEVELOP_VALUES)=(u8)value;
}
/* Keep the Image Control of the model for Off, while no effect replaces it. */
static void develop_type_keep(volatile u32 *h) {
    if(develop_index(h)==DEVELOP_NONE)
        h[GRKIT_HOST_DEVELOP_TYPE/4]=(u32)DEVELOP_FIELD(DEVELOP_CATEGORY)<<8|DEVELOP_FIELD(DEVELOP_VALUES);
}
/* The effect `record` for the development. */
static void develop_effect_set(volatile u32 *h,u32 record) {
    develop_type_keep(h);
    h[GRKIT_HOST_DEVELOP/4]=record;
    develop_set(h);
    develop_type_select(0,DEVELOP_STANDARD);
}
/* The row of the effect of the development, 0 without one, or DEVELOP_NONE
   for an effect that the page does not show. */
static u32 develop_film_row(volatile u32 *h) {
    u8 records[GRKIT_TEXT_RECORDS];
    u32 k=tone_shown(h,records), index=develop_index(h), i;
    if(index==DEVELOP_NONE) return 0;
    for(i=0;i<k;++i) if(records[i]==index) return i+1U;
    return DEVELOP_NONE;
}
/* Set row `row` of the list for the development: its own first row
   (runtime/menu.c: develop_own), or a row of the page. An effect that the DNG
   records has no Image Control before it, and Off gives Standard. */
static void develop_film_set(volatile u32 *h,u32 row) {
    u32 own=develop_own(h), index, type;
    index=own && !row ? own-1U : tone_row_index(h,own ? row-1U : row);
    if(index!=EFFECTS_NO_RECORD) {
        develop_effect_set(h,develop_record(h,index));
        return;
    }
    if(develop_index(h)==DEVELOP_NONE) return;
    h[GRKIT_HOST_DEVELOP/4]=1;
    develop_set(h);
    type=h[GRKIT_HOST_DEVELOP_TYPE/4];
    develop_type_select(type>>8,type ? type&0xffU : DEVELOP_STANDARD);
}
/* MENU: the effect of the list start (GRKIT_HOST_DEVELOP_SAVED), or the
   Image Control without one. */
static void develop_film_back(volatile u32 *h) {
    u32 type=h[GRKIT_HOST_DEVELOP_TYPE/4];
    h[GRKIT_HOST_DEVELOP/4]=h[GRKIT_HOST_DEVELOP_SAVED/4];
    develop_set(h);
    if(develop_index(h)==DEVELOP_NONE && type) develop_type_select(type>>8,type&0xffU);
    else develop_type_select(0,DEVELOP_STANDARD);
    DEVELOP_PUSH();
}
/* OK on row `row`: the choice of the highlighted row set it already, except
   for a row without that choice. */
static void develop_film_apply(volatile u32 *h,u32 row) {
    u32 was=h[GRKIT_HOST_DEVELOP/4];
    develop_film_set(h,row);
    if(was!=h[GRKIT_HOST_DEVELOP/4]) develop_model_changed();
}
#endif
