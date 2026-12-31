#ifndef GRKIT_DEVELOP_KEPT_H
#define GRKIT_DEVELOP_KEPT_H
/* The values of the GRKit list of a RAW development show in the preview while
   the cursor moves over them (runtime/menu.c: menu_develop_choose): each
   highlighted row sets its value, and MENU gives back what the development
   had when the values opened. Film Look restores its own choice
   (runtime/develop_film.h: develop_film_back).

   What a value can change is kept in the services memory at
   DEVELOP_COPY_KEPT: a mark, the row that the values opened on, the effect and
   its Fn adjustments in the header, the settings of the development with the
   recipe that it matches, and the fields of RawDevelopmentModel that a recipe
   writes, from the white balance to Shadow Correction. The buffer also takes the
   packet of a photo, which the camera reads and writes only outside the list;
   the mark tells the two apart.

   The includer includes runtime/develop_recipe.h. */
#define KEPT_MARK 0x4b455054U
/* The header words of the effect: GRKIT_HOST_DEVELOP, its Image Control
   before, and GRKIT_HOST_DEVELOP_FILLED to the end of _CHANGES. */
#define KEPT_FILLED_WORDS ((GRKIT_HOST_DEVELOP_CHANGES-GRKIT_HOST_DEVELOP_FILLED)/4U+GRKIT_HOST_DEVELOP_CHANGES_WORDS)
/* The words of the copy from its recipe, except the state of the list. */
#define KEPT_SETTINGS_WORDS ((DEVELOP_COPY_RECORD-DEVELOP_COPY_BALANCE)/4U)
#define KEPT_MODEL_BYTES (DEVELOP_SHADOW+1U-DEVELOP_BALANCE)
#define KEPT_WORDS (5U+KEPT_FILLED_WORDS+KEPT_SETTINGS_WORDS)
_Static_assert(4U*KEPT_WORDS+KEPT_MODEL_BYTES<=DEVELOP_RECORD_SIZE,"The buffer holds what a value can change");
_Static_assert(DEVELOP_BALANCE<DEVELOP_CATEGORY && DEVELOP_PARAMETERS<DEVELOP_SHADOW && DEVELOP_PERIPHERAL<DEVELOP_SHADOW &&
               DEVELOP_NOISE<DEVELOP_SHADOW,"The fields that a recipe writes lie between the white balance and Shadow Correction");
static void kept_copy(volatile u32 *at,volatile u32 *kept,u32 n,u32 back) {
    u32 i;
    for(i=0;i<n;++i) { if(back) at[i]=kept[i]; else kept[i]=at[i]; }
}
/* Keep the development, or with `back` give it back. */
static void develop_kept(volatile u32 *h,u32 back) {
    volatile u32 *kept=develop_word(h,DEVELOP_COPY_KEPT);
    volatile u8 *model=(volatile u8 *)(kept+KEPT_WORDS);
    u32 i;
    kept_copy(h+GRKIT_HOST_DEVELOP/4,kept+2,1,back);
    kept_copy(h+GRKIT_HOST_DEVELOP_TYPE/4,kept+3,1,back);
    kept_copy(develop_word(h,DEVELOP_COPY_RECIPE),kept+4,1,back);
    kept_copy(h+GRKIT_HOST_DEVELOP_FILLED/4,kept+5,KEPT_FILLED_WORDS,back);
    kept_copy(develop_word(h,DEVELOP_COPY_BALANCE),kept+5+KEPT_FILLED_WORDS,KEPT_SETTINGS_WORDS,back);
    for(i=0;i<KEPT_MODEL_BYTES;++i) {
        if(back) DEVELOP_FIELD(DEVELOP_BALANCE+i)=model[i];
        else model[i]=DEVELOP_FIELD(DEVELOP_BALANCE+i);
    }
}
/* Whether the list shows values other than those of Film Look. */
static u32 develop_values_list(volatile u32 *h) {
    u32 slot, setting;
    return develop_view(h,&slot,&setting)==DEVELOP_LIST_VALUES && !develop_film_list(h);
}
/* A step of the list: keep the development for its values. */
static void develop_values_keep(volatile u32 *h) {
    volatile u32 *kept=develop_word(h,DEVELOP_COPY_KEPT);
    kept[0]=0;
    if(!develop_values_list(h)) return;
    develop_kept(h,0);
    kept[1]=develop_word(h,DEVELOP_COPY_CURSOR)[0];
    kept[0]=KEPT_MARK;
}
/* Whether the cursor is on the row that the values opened on, or on another
   one, whose value the development shows. */
static u32 develop_value_opened(volatile u32 *h) {
    volatile u32 *kept=develop_word(h,DEVELOP_COPY_KEPT);
    return kept[0]==KEPT_MARK && develop_values_list(h) && kept[1]==develop_word(h,DEVELOP_COPY_CURSOR)[0];
}
static u32 develop_previewed(volatile u32 *h) {
    volatile u32 *kept=develop_word(h,DEVELOP_COPY_KEPT);
    return kept[0]==KEPT_MARK && develop_values_list(h) && kept[1]!=develop_word(h,DEVELOP_COPY_CURSOR)[0];
}
/* Give the development back what it had when the values opened. */
static void develop_values_back(volatile u32 *h) {
    develop_kept(h,1);
    develop_set(h);
    DEVELOP_PUSH();
}
/* The highlighted row `row`: its value, over what the development had, so
   that nothing of the row before it stays. */
static void develop_value_preview(volatile u32 *h,u32 row) {
    u32 slot, setting;
    const MenuPage *page;
    DevelopPage saved;
    if(develop_word(h,DEVELOP_COPY_KEPT)[0]!=KEPT_MARK || !develop_values_list(h)) return;
    develop_values_back(h);
    if(!develop_previewed(h)) return;
    develop_view(h,&slot,&setting);
    page=develop_page(h,slot,MENU_MODULE,&saved);
    develop_value_set(h,page,setting,row);
    develop_page_end(h,&saved);
}
#endif
