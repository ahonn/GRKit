#ifndef GRKIT_FOLLOW_FILM_H
#define GRKIT_FOLLOW_FILM_H
/* Follow Film (runtime/manage.h: CORE.FOLLOW). While it is On, a choice of
   Film Look that commits an effect with film data (feature 128) sets the
   settings of its film: Grain size Auto, which then follows the exposure
   index of the film (runtime/picture.c), the Grain style Slide for a
   positive film and Print otherwise, while the style is one of them
   (System stays), and the Halation color Scarlet for a weak anti-halation
   layer and Orange otherwise. Whether Grain and Halation are on, and their
   strengths, stay. A setting of a module that is not loaded,
   or a color-only one on GR IV Monochrome, stays out
   (runtime/recipes.h: recipe_setting_handle).

   Only a choice of Film Look calls it (runtime/tone_page.h: tone_apply,
   runtime/control_looks.h), after the commit: a recipe, the mode dial, and
   turning an effect off keep their own settings. `was` is the committed
   record before the choice; the same effect again changes nothing. The
   includer includes runtime/manage.h and runtime/recipes.h first. */
#define FOLLOW_GRAIN_FILM_PRINT 1U
#define FOLLOW_GRAIN_FILM_SLIDE 2U
#define FOLLOW_HALATION_ORANGE 1U
#define FOLLOW_HALATION_SCARLET 4U
static void follow_film(volatile u32 *h,u32 was) {
    u32 record=h[GRKIT_HOST_ACTIVE/4], film, k;
    if(record==was || !follow_on(h) || record_index(h,record)>=GRKIT_TEXT_RECORDS ||
       !(WORD(record,GRKIT_RECORD_FEATURES)&GRKIT_FEATURE_FILM)) return;
    film=BYTE(record,GRKIT_RECORD_FILM);
    if(RECIPE_CAPABILITY(h,GRAIN_SIZE)) setting_store(h,GRKIT_CORE_GRAIN_SIZE,0);
    k=recipe_setting_handle(h,GRKIT_RECIPE_SETTING_GRAIN_STYLE);
    if(k!=RECIPE_NO_SETTING && setting_value(h,k)-FOLLOW_GRAIN_FILM_PRINT<2U)
        setting_store(h,k,film&GRKIT_FILM_POSITIVE ? FOLLOW_GRAIN_FILM_SLIDE : FOLLOW_GRAIN_FILM_PRINT);
    k=recipe_setting_handle(h,GRKIT_RECIPE_SETTING_HALATION_COLOR);
    if(k!=RECIPE_NO_SETTING)
        setting_store(h,k,film&GRKIT_FILM_WEAK_ANTIHALATION ? FOLLOW_HALATION_SCARLET : FOLLOW_HALATION_ORANGE);
}
#endif
