#ifndef GRKIT_DEVELOP_H
#define GRKIT_DEVELOP_H
/* The Fn adjustments of a GRKit effect in a RAW development.

   The development model has a parameter set for each Image Control, and the
   parameter page of the development (Fn in its Image Control list) edits the
   set of the selected one. An effect row is native Standard to the model
   (runtime/menu.c), so while an effect is chosen, the Standard set holds the
   Fn adjustments of that effect (GRKIT_HOST_DEVELOP_FILLED), and the builds
   of the development read them there (module_parameters in
   runtime/processing.h, and develop_parameter). The Fn adjustments
   that the effect keeps for shooting do not change. When a native row is
   chosen, or a development starts, the set gets its own values back.

   Toning of a native look (runtime/toning.h) goes the same way: the set
   keeps it in its byte of PARAMETER_TONING_KIND as a page value of the
   GR IV levels, 0 to 2, and GRKIT_HOST_DEVELOP_NATIVE and _CHANGES keep it
   after the nine adjustments. The Toning that the effect keeps for shooting
   does not change either: the builds of the development take curves that
   the core makes for the Toning of the set (runtime/menu.c:
   develop_toning_curves). A record without Toning leaves the byte at its own
   value.

   The includer defines u32, u8, BYTE, WORD, the header fields, and
   record_parameter (runtime/tone.h). A target without DEVELOP_PARAMETERS has
   no Fn in the development: its builds read the record.

   Partial Color of a monochrome effect goes the same way where the parameter
   page of the development shows it (DEVELOP_KEEP_ROWS): the set keeps the
   kept color in its byte of PARAMETER_KEEP_KIND, which Standard has no use
   for, and GRKIT_HOST_DEVELOP_NATIVE and _CHANGES keep it after Toning. The
   kept color of a record makes its matrix, its selective color, and its hue
   sectors, which each stage of a build reads from the record. So while the
   set holds another color, the record has that color, and
   GRKIT_HOST_DEVELOP_KEPT keeps the color of the effect for shooting, which
   the record gets back when the development ends (runtime/menu.c:
   develop_keep). */
/* The stored byte of Toning of `record` for shooting: the kept color that
   GRKIT_HOST_DEVELOP_KEPT keeps while a development changed it, else the
   byte of the record. */
static __attribute__((unused)) u32 record_toning(volatile u32 *h,u32 record) {
    volatile u32 *kept=h+GRKIT_HOST_DEVELOP_KEPT/4;
    return kept[0] && kept[0]==record ? kept[1] : BYTE(record,GRKIT_RECORD_TONING);
}
#ifdef DEVELOP_PARAMETERS
/* The byte of parameter kind `kind` in the Standard set. A host test
   replaces it. */
#ifndef DEVELOP_SET
#define DEVELOP_SET(kind) BYTE(FW_DEVELOP_MODEL,DEVELOP_PARAMETERS+(kind))
#endif
static const u8 develop_kinds[]=PARAMETER_KINDS;
_Static_assert(sizeof(develop_kinds)==9 && GRKIT_HOST_DEVELOP_NATIVE_WORDS*4>=11,
               "GRKIT_RECORD_PARAMETERS holds nine adjustments, and Toning and Partial Color follow them");
#ifdef PARAMETER_TONING_KIND
#include "toning.h"
/* The place of Toning in GRKIT_HOST_DEVELOP_NATIVE and _CHANGES. */
#define DEVELOP_TONING 9U
/* The page value of the Toning of `record`, or 0x100 for a record without
   Toning, whose set keeps its own byte. */
static __attribute__((unused)) u32 develop_toning(u32 record) {
    return BYTE(record,GRKIT_RECORD_TONE_SLOT) ? (u32)(toning_value(BYTE(record,GRKIT_RECORD_TONING))+1) : 0x100U;
}
#endif
#ifdef DEVELOP_KEEP_ROWS
/* The place of Partial Color in GRKIT_HOST_DEVELOP_NATIVE and _CHANGES. */
#define DEVELOP_KEEP 10U
/* The set value of the kept color of `record` for shooting, or 0x100 for a
   record without Partial Color, whose set keeps its own byte. */
static __attribute__((unused)) u32 develop_keep_color(volatile u32 *h,u32 record) {
    return WORD(record,GRKIT_RECORD_MONOCHROME)&2U ? record_toning(h,record) : 0x100U;
}
#endif
/* Fn adjustment `index` (0..8, 4 neutral) of `record` in a build: from the
   Standard set while a development runs (`running`) and the set holds the
   adjustments of the record, else from the record. */
static __attribute__((unused)) u32 develop_parameter(volatile u32 *h,u32 record,u32 index,u32 running) {
    u32 value;
    if(!running || record<=1 || h[GRKIT_HOST_DEVELOP_FILLED/4]!=record) return record_parameter(record,index);
    value=DEVELOP_SET(develop_kinds[index]);
    return value>8 ? 4 : value;
}
/* Make the Standard set hold the Fn adjustments of `record`, or give it its
   own values back for 0 or 1 (native processing). The first change keeps
   those own values. An effect that leaves the set with changed adjustments
   (the parameter page edited them) keeps them, so that they come back with
   the effect, as a native Image Control keeps the values of its set. The
   development keeps them for the last changed effect. The native choice of
   a row passes the set of the row on to the processing, so call this before
   it. */
static __attribute__((unused)) void develop_hold(volatile u32 *h,u32 record) {
    volatile u8 *native=(volatile u8 *)(h+GRKIT_HOST_DEVELOP_NATIVE/4);
    volatile u8 *changes=(volatile u8 *)(h+GRKIT_HOST_DEVELOP_CHANGES/4);
    u32 filled=h[GRKIT_HOST_DEVELOP_FILLED/4], changed=0, i;
    if(record<=1) record=0;
    if(filled==record) return;
    for(i=0;i<sizeof(develop_kinds);++i) {
        u32 value=DEVELOP_SET(develop_kinds[i]);
        if(!filled) native[i]=(u8)value;
        else if(value!=record_parameter(filled,i)) changed=1;
    }
#ifdef PARAMETER_TONING_KIND
    if(!filled) native[DEVELOP_TONING]=DEVELOP_SET(PARAMETER_TONING_KIND);
    else if(develop_toning(filled)<0x100U && DEVELOP_SET(PARAMETER_TONING_KIND)!=develop_toning(filled)) changed=1;
#endif
#ifdef DEVELOP_KEEP
    if(!filled) native[DEVELOP_KEEP]=DEVELOP_SET(PARAMETER_KEEP_KIND);
    else if(develop_keep_color(h,filled)<0x100U && DEVELOP_SET(PARAMETER_KEEP_KIND)!=develop_keep_color(h,filled))
        changed=1;
#endif
    if(changed) {
        for(i=0;i<sizeof(develop_kinds);++i) changes[i]=DEVELOP_SET(develop_kinds[i]);
#ifdef PARAMETER_TONING_KIND
        changes[DEVELOP_TONING]=DEVELOP_SET(PARAMETER_TONING_KIND);
#endif
#ifdef DEVELOP_KEEP
        changes[DEVELOP_KEEP]=DEVELOP_SET(PARAMETER_KEEP_KIND);
#endif
        h[GRKIT_HOST_DEVELOP_CHANGED/4]=filled;
    }
    for(i=0;i<sizeof(develop_kinds);++i)
        DEVELOP_SET(develop_kinds[i])=(u8)(!record ? native[i] :
            h[GRKIT_HOST_DEVELOP_CHANGED/4]==record ? changes[i] : record_parameter(record,i));
#ifdef PARAMETER_TONING_KIND
    DEVELOP_SET(PARAMETER_TONING_KIND)=(u8)(!record || develop_toning(record)>=0x100U ? native[DEVELOP_TONING] :
        h[GRKIT_HOST_DEVELOP_CHANGED/4]==record ? changes[DEVELOP_TONING] : develop_toning(record));
#endif
#ifdef DEVELOP_KEEP
    DEVELOP_SET(PARAMETER_KEEP_KIND)=(u8)(!record || develop_keep_color(h,record)>=0x100U ? native[DEVELOP_KEEP] :
        h[GRKIT_HOST_DEVELOP_CHANGED/4]==record ? changes[DEVELOP_KEEP] : develop_keep_color(h,record));
#endif
    h[GRKIT_HOST_DEVELOP_FILLED/4]=record;
}
#else
#define develop_parameter(h,record,index,running) ((void)(h),(void)(running),record_parameter((record),(index)))
#endif
#endif
