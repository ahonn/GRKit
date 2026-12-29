#ifndef GRKIT_RECIPE_DETAIL_NAMES_H
#define GRKIT_RECIPE_DETAIL_NAMES_H
/* The English names of the settings of a recipe or a photo, which the View
   page and the list of playback write above their values
   (runtime/recipe_details.h: the label of an item, runtime/viewfinder.h:
   view_paint). Name 0 is none. The core and the live
   view each include this table, as both read it. */
#define DETAIL_NAME_NONE 0U
#define DETAIL_NAME_FILM_LOOK 1U
#define DETAIL_NAME_IMAGE_CONTROL 2U
/* The levels in the order of NATIVE_PARAMETER_SATURATION to
   NATIVE_PARAMETER_CLARITYCONTROL. */
#define DETAIL_NAME_LEVEL(p) (3U+(p))
#define DETAIL_NAME_TONING 12U
#define DETAIL_NAME_HDR 13U
#define DETAIL_NAME_FILTER 14U
#define DETAIL_NAME_GRAIN_EFFECT 15U
#define DETAIL_NAME_SOLARIZATION 16U
#define DETAIL_NAME_GRAIN 17U
#define DETAIL_NAME_BLOOM 18U
#define DETAIL_NAME_HALATION 19U
#define DETAIL_NAME_BORDER 20U
#define DETAIL_NAME_WHITE_BALANCE 21U
/* The corrections in the order of NATIVE_CORRECTION_NAMES. */
#define DETAIL_NAME_CORRECTION(c) (22U+(c))
#define DETAIL_NAME_COMPENSATION 26U
#define DETAIL_NAME_ISO 27U
#define DETAIL_NAME_METERING 28U
#define DETAIL_NAME_ND 29U
/* The settings that only a photo shows (runtime/playback_info.h). */
#define DETAIL_NAME_FRAMING 30U
#define DETAIL_NAME_CROP 31U
#define DETAIL_NAME_DATE 32U
/* The film style of Grain (GRAIN.STYLE), after the settings above. */
#define DETAIL_NAME_GRAIN_STYLE 33U
/* The dust and scratches of Grain (GRAIN.DUST). */
#define DETAIL_NAME_DUST 34U
/* The softness of Glow (GLOW.SOFTNESS). */
#define DETAIL_NAME_SOFTNESS 35U
#define DETAIL_NAMES 36U
static const char *const detail_names[DETAIL_NAMES]={
    0,"Film Look","Image Control",
    "Saturation","Hue","High/Low Key","Contrast","Contrast (Highlight)","Contrast (Shadow)","Sharpness",
    "Shading","Clarity",
    "Toning","HDR","Filter Effect","Grain Effect","Solarization",
    "Grain","Bloom","Halation","Border",
    "White Balance",
    "Highlight Correction","Shadow Correction","Peripheral Illumination","High-ISO NR",
    "Exposure Compensation","Auto ISO Upper Limit","Metering","ND Filter",
    "Framing","Crop","Date Imprint",
    "Grain Style","Dust & Scratches","Softness"};
#endif
