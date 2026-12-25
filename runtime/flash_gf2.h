#ifndef GRKIT_FLASH_GF2_H
#define GRKIT_FLASH_GF2_H
/* The flash on the hot shoe of GR III and GR IIIx: the GF-2 Flash Mode of
   the camera. The GF-2 does not communicate with the camera. In this mode,
   the camera plans the exposure of a shot with the flash from the subject
   distance and the guide number of the GF-2, with the flash at full output:
   the aperture and the sensitivity give the subject a correct exposure, and
   the shutter speed gives the background a correct exposure, no slower than
   1/32 s, or 32 s in a slow-sync flash mode.
   The exposure record holds the plan in codes of 1/8 EV
   (FLASH_GF2_TV and the others, runtime/targets/gr3.h). The plan runs with
   each frame of the live view, so each hook sets its values again from the
   record and the settings.

   Guide number (CORE.FLASH_GN). The plan reads the subject distance
   through the hook runtime/framing.S: flash_gf2_distance, and gets the
   distance of flash_gf2_distance_done: the subject distance times the
   guide number of the GF-2 / that of the setting (flash_gf2_scaled). The
   camera then plans for a flash of that guide number: a larger one takes a
   lower sensitivity, and close up a smaller aperture. The camera takes a
   distance from 8 m on as 8 m, so a larger guide number also plans for a
   subject farther away.

   Output (CORE.FLASH_OUTPUT). A flash other than the GF-2 can fire at a
   part of its output, which the camera does not set. The guide number of
   the plan is then that of CORE.FLASH_GN at this output: the distance
   times 2^(n / 2) for 1/2^n (flash_gf2_output_scales).

   Flash compensation (CORE.FLASH_COMP). The GF-2 Flash Mode keeps the
   flash at full output, so the plan takes the subject distance times
   2^(EV / 2) (flash_gf2_comp_scales): the aperture and the sensitivity
   then give the subject that much more or less light from the flash,
   within their range. The background keeps its exposure.

   Flash exposure (CORE.FLASH_MODE). 1, Distance, takes the Snap focus
   distance of the camera settings when the camera has no subject distance,
   0 or from 8 m on (flash_distance); gives the background of
   CORE.FLASH_AMBIENT; and sets CORE.FLASH_RANGE. 0, Camera, keeps the
   background of the camera.

   Background (CORE.FLASH_AMBIENT) and slowest shutter speed
   (CORE.FLASH_SLOWEST). After the plan, the hook runtime/framing.S:
   flash_gf2 gives the record to flash_gf2_done, which can set a faster
   shutter speed (flash_gf2_tv). The aperture and the sensitivity, and so
   the exposure of the subject, stay.

   Range (CORE.FLASH_RANGE). After each run of the exposure program, in the
   live view and for a shot, the hook runtime/framing.S: flash_gf2_program gives the record to
   flash_gf2_program_done. With a plan of the GF-2 Flash Mode and Distance,
   the range is 1 while the plan can give the subject the exposure of the
   flash within 1/2 EV (flash_gf2_out_of_range), else 2. Without such
   a plan, it is 0.

   The includer defines u8, u16, u32, and the code constants of the record
   (FLASH_GF2_CODE_ZERO and the others, runtime/targets/gr3.h). With
   FLASH_GF2_RECORD, it defines what runtime/flash.h needs of a record and
   the fields of the record. Without FLASH_GF2_RECORD (a host test), only the
   pure part is here. */
#include "flash.h"

/* The codes of 1 EV. */
#define FLASH_GF2_EV 8
/* The Tv code of Tv `tv`. */
#define FLASH_GF2_TV_CODE(tv) (FLASH_GF2_CODE_ZERO+FLASH_GF2_EV*(tv))
/* The Tv code of each value of CORE.FLASH_SLOWEST: none, then 1/60, 1/125,
   and 1/250 s as Tv 6, 7, and 8, and since ABI 2.15 1/4, 1/8, 1/15, and
   1/30 s as Tv 2 to 5, as the camera names them. Each is at least as fast
   as its name. */
static const u8 flash_gf2_slowest[8]={0,FLASH_GF2_TV_CODE(6),FLASH_GF2_TV_CODE(7),FLASH_GF2_TV_CODE(8),
                                      FLASH_GF2_TV_CODE(2),FLASH_GF2_TV_CODE(3),FLASH_GF2_TV_CODE(4),FLASH_GF2_TV_CODE(5)};
/* The shutter speed of the flash first while CORE.FLASH_SLOWEST is 0,
   1/125 s. */
#define FLASH_GF2_TV_FIRST FLASH_GF2_TV_CODE(7)

/* The factor of the subject distance for each value 1 to 13 of
   CORE.FLASH_GN, GN 4, 6, 8, 10, 12, 14, 16, 20, and 24, then GN 5, 7, 15,
   and 18 (ABI 2.13): the guide number of the GF-2,
   2^(FLASH_GF2_GUIDE / 16), / GN, with 1 as 65536, rounded. The plan then
   takes 16 log2 GN in place of FLASH_GF2_GUIDE. */
#define FLASH_GF2_GUIDE_NUMBERS 13U
static const u16 flash_gf2_scales[FLASH_GF2_GUIDE_NUMBERS]={48393,32262,24196,19357,16131,13826,12098,9679,8065,38714,27653,12905,10754};

/* The factor of the subject distance for each value 1 to 6 of
   CORE.FLASH_OUTPUT, 1/2 to 1/64 of the full output: 2^(n / 2), with 1 as
   65536, rounded. The guide number of a flash at 1/2^n of its output is
   2^(n / 2) times smaller. */
#define FLASH_GF2_OUTPUTS 6U
static const u32 flash_gf2_output_scales[FLASH_GF2_OUTPUTS]={92682,131072,185364,262144,370728,524288};

/* The factor of the subject distance for each value 1 to 9 of
   CORE.FLASH_COMP, +1/3 to +1 EV and -1/3 to -2 EV: 2^(EV / 2), with 1 as
   65536, rounded. The flash then gives the subject that much more or less
   light. */
static const u32 flash_gf2_comp_scales[9]={73562,82570,92682,58386,52016,46341,41285,36781,32768};

/* `distance` times `factor` / 65536, rounded, at most 0xffffffff. */
static u32 flash_gf2_times(u32 distance,u32 factor) {
    unsigned long long v=((unsigned long long)distance*factor+32768U)>>16;
    return v>0xffffffffULL ? 0xffffffffU : (u32)v;
}

/* The subject distance in mm that the plan takes for value `gn` of
   CORE.FLASH_GN, value `output` of CORE.FLASH_OUTPUT, and value `comp` of
   CORE.FLASH_COMP. */
static u32 flash_gf2_scaled(u32 distance,u32 gn,u32 output,u32 comp) {
    if(gn-1U<FLASH_GF2_GUIDE_NUMBERS) distance=flash_gf2_times(distance,flash_gf2_scales[gn-1U]);
    if(output-1U<FLASH_GF2_OUTPUTS) distance=flash_gf2_times(distance,flash_gf2_output_scales[output-1U]);
    if(comp-1U<9U) distance=flash_gf2_times(distance,flash_gf2_comp_scales[comp-1U]);
    return distance;
}

/* The distance in mm that the plan takes from the subject distance of the
   camera, with CORE.FLASH_MODE `mode`, CORE.FLASH_GN `gn`,
   CORE.FLASH_OUTPUT `output`, and CORE.FLASH_COMP `comp`: with Distance, the Snap focus distance `snap` in
   cm (flash_distance) when the camera has none. */
static u32 flash_gf2_planned(u32 distance,u32 mode,u32 snap,u32 gn,u32 output,u32 comp) {
    return flash_gf2_scaled(mode==1 ? flash_distance(distance,snap) : distance,gn,output,comp);
}

/* The Tv code of the shot after the plan of the camera (`tv`, a correct
   exposure of the background, or slower than the slowest shutter speed of
   the camera) with CORE.FLASH_MODE `mode`, CORE.FLASH_AMBIENT `background`,
   and CORE.FLASH_SLOWEST `slowest`. With Distance, value n of the
   background below FLASH_AMBIENT_FIRST is n + 1 EV faster, and the flash
   first is at least the shutter speed of FLASH_SLOWEST, 1/125 s while it is
   0. Then at least the shutter speed of FLASH_SLOWEST. At most 1/4000 s:
   the shutter speed is never slower than that of the camera, so a value of
   1/30 s or slower has an effect only in a slow-sync flash mode. */
static u32 flash_gf2_tv(u32 tv,u32 mode,u32 background,u32 slowest) {
    u32 lowest=flash_gf2_slowest[slowest&7U],t=tv;
    if(mode==1) {
        if(background<FLASH_AMBIENT_FIRST) t+=(background+1U)*FLASH_GF2_EV;
        else if(t<(lowest ? lowest : FLASH_GF2_TV_FIRST)) t=lowest ? lowest : FLASH_GF2_TV_FIRST;
    }
    if(t<lowest) t=lowest;
    if(t>FLASH_GF2_TV_FASTEST) t=tv>FLASH_GF2_TV_FASTEST ? tv : FLASH_GF2_TV_FASTEST;
    return t;
}

/* 16 log2 of a distance in m of `distance` mm, as the plan takes it,
   rounded: the distance in codes. `distance` is not 0. */
static int flash_gf2_distance_code(u32 distance) {
    int v=flash_log2(distance)-FLASH_LOG2_1000;
    return v>=0 ? (v+8)/16 : -((8-v)/16);
}

/* The most difference of a sensitivity within the range of the flash, 1/2
   EV. */
#define FLASH_GF2_RANGE_ERROR (FLASH_GF2_EV/2)
/* Whether the plan misses the exposure of the subject by more than 1/2 EV
   at the distance in mm that it took (`distance`, not 0), with the guide
   number of the plan, 2 EV less with the ND filter in (`nd`). The flash
   needs Sv = Av + D + ISO 100 - G in codes, with D the distance code and G
   the guide number. With ISO Auto (`iso_auto`, Sv codes `lowest` to
   `highest`), the plan takes f/2.8 from 1 m on and closes the aperture by
   half of D nearer, then the Sv code of the flash: it misses where the
   highest ISO stops it, beyond the 8 m that it plans for at most, or where
   the lowest ISO stops it and the aperture takes only half of the rest.
   Below that, a bright scene gets less flash by the choice of the plan,
   which this does not count. With a fixed ISO (Sv code `sv`), the plan
   takes the aperture of the flash, and misses where the lens stops it. */
static u32 flash_gf2_out_of_range(u32 distance,u32 nd,u32 iso_auto,u32 sv,u32 lowest,u32 highest) {
    int guide=nd ? FLASH_GF2_GUIDE_ND : FLASH_GF2_GUIDE,d=flash_gf2_distance_code(distance);
    int planned=flash_gf2_distance_code(distance<FLASH_DISTANCE_FAR ? distance : FLASH_DISTANCE_FAR);
    if(iso_auto) {
        int a=24-planned/2,need,cap,rest;
        if(a<24) a=24;
        if(a>64) a=64;
        need=planned+FLASH_GF2_SV_100-guide+a;
        cap=need<(int)highest ? need : (int)highest;
        if(d+FLASH_GF2_SV_100-guide+a-cap>FLASH_GF2_RANGE_ERROR) return 1;
        rest=(int)lowest-need;
        if(rest<=0) return 0;
        return rest-(rest/2<64-a ? rest/2 : 64-a)>FLASH_GF2_RANGE_ERROR;
    }
    {
        int av=(int)sv+guide-d+FLASH_GF2_CODE_ZERO-FLASH_GF2_SV_100;
        return av<FLASH_GF2_AV_WIDEST-FLASH_GF2_RANGE_ERROR || av>FLASH_GF2_AV_NARROWEST+FLASH_GF2_RANGE_ERROR;
    }
}
#ifdef FLASH_GF2_RECORD
/* The distance in mm that the plan takes from the subject distance of the
   camera. It reads the Snap focus distance only when Distance takes it. */
static u32 flash_gf2_planned_now(volatile u32 *h,u32 distance) {
    u32 mode=flash_setting(h,GRKIT_CORE_FLASH_MODE);
    u32 snap=mode==1 && (!distance || distance>=FLASH_DISTANCE_FAR) ? flash_snap() : 0;
    return flash_gf2_planned(distance,mode,snap,flash_setting(h,GRKIT_CORE_FLASH_GN),
                             flash_setting(h,GRKIT_CORE_FLASH_OUTPUT),flash_setting(h,GRKIT_CORE_FLASH_COMP));
}

/* The distance in mm that the plan of the GF-2 Flash Mode takes, from the
   subject distance of the camera. */
u32 flash_gf2_distance_done(u32 distance) {
    return flash_gf2_planned_now(framing_header(),distance);
}

/* After the plan of the GF-2 Flash Mode, with its exposure record `r`: the
   shutter speed of the background and of CORE.FLASH_SLOWEST. */
void flash_gf2_done(u32 r) {
    volatile u32 *h=framing_header();
    if(!r) return;
    HALF(r,FLASH_GF2_TV)=(u16)flash_gf2_tv(HALF(r,FLASH_GF2_TV),flash_setting(h,GRKIT_CORE_FLASH_MODE),
                                           flash_setting(h,GRKIT_CORE_FLASH_AMBIENT),
                                           flash_setting(h,GRKIT_CORE_FLASH_SLOWEST));
}

/* After the exposure program of a shot (`program`, its object): set
   CORE.FLASH_RANGE from a plan of the GF-2 Flash Mode with Distance, else
   0. The program plans in the GF-2 Flash Mode for a shot with a flash that
   the camera does not set while the mode is on, as the test here. */
void flash_gf2_program_done(u32 program) {
    volatile u32 *h=framing_header();
    u32 r=WORD(program,FLASH_GF2_PROGRAM_RECORD),range=0,distance;
    if(r && !BYTE(r,FLASH_GF2_UNLIT) && !BYTE(r,FLASH_GF2_LINKED) && BYTE(r,FLASH_GF2_ON) &&
       flash_setting(h,GRKIT_CORE_FLASH_MODE)==1) {
        distance=flash_gf2_planned_now(h,WORD(r,FLASH_GF2_DISTANCE));
        if(distance)
            range=flash_gf2_out_of_range(distance,BYTE(r,FLASH_GF2_ND),BYTE(r,FLASH_GF2_ISO_AUTO),HALF(r,FLASH_GF2_SV),
                                         HALF(r,FLASH_GF2_ISO_LOWEST),HALF(r,FLASH_GF2_ISO_HIGHEST)) ? 2U : 1U;
    }
    flash_range_set(h,CAPABILITY_USED(h,GRKIT_CORE_FLASH_RANGE) ? range : 0U);
}
#endif
#endif
