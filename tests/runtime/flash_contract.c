#include <assert.h>
#include <math.h>
#include <stdlib.h>
#include <string.h>

typedef unsigned char u8;
typedef unsigned int u32;
/* The modes of the exposure record (runtime/targets/gr4.h). */
#define FLASH_MODE_P 0
#define FLASH_MODE_TV 1
#define FLASH_MODE_AV 2
#define FLASH_MODE_M_AUTO_ISO 3
/* The codes of the GF-2 Flash Mode (runtime/targets/gr3.h). */
typedef unsigned short u16;
#define FLASH_GF2_CODE_ZERO 68
#define FLASH_GF2_SV_100 32
#define FLASH_GF2_TV_FASTEST 164
#define FLASH_GF2_GUIDE 25
#define FLASH_GF2_GUIDE_ND 9
#define FLASH_GF2_AV_WIDEST 92
#define FLASH_GF2_AV_NARROWEST 132
#include "flash_gf2.h"

static double ev(int v) { return v / 256.0; }

static float as_float(u32 bits)
{
    float f;
    memcpy(&f, &bits, sizeof f);
    return f;
}

/* The shot of the emulator scene: P, Ev 10.08 at ISO 100, the subject at
   443 mm, ISO Auto 100 to 12800, f/2.8 to f/16. */
static FlashShot scene(void)
{
    FlashShot s = {0};
    s.tv = 1812; s.av = 768; s.sv = 1280; s.ev = 2580;
    s.sv_low = 1280; s.sv_high = 3072; s.av_low = 768; s.av_high = 2048;
    s.tv_high = FLASH_TV_SYNC; s.mode = FLASH_MODE_P; s.distance = 443;
    return s;
}

/* The flash at full output and the scene add up to a correct exposure of the
   subject, and the background is `background` EV below it. */
static void check_exposure(const FlashShot *s, const FlashPlan *p, double background)
{
    double y = ev(p->av - p->sv) + 5;
    double flash = 2 * log2(3.0 / (s->distance / 1000.0)) - ev(s->comp);
    double scene = pow(2, ev(s->ev) - ev(p->tv) - y);
    assert(fabs(log2(pow(2, flash - y) + scene)) < 0.02);
    if (background > 0) assert(fabs(log2(scene) + background) < 0.02);
}

/* The GF-2 Flash Mode of GR III. */
static void gf2(void)
{
    static const int guide_numbers[13] = {4, 6, 8, 10, 12, 14, 16, 20, 24, 5, 7, 15, 18};
    u32 d, gn;
    /* CORE.FLASH_GN: the distance times GN(GF-2) / GN, within 1 mm of the
       rounded product, so that the plan takes 16 log2 GN as its guide
       number. The plan takes at most 8 m, 65 m for GN 24. */
    for (gn = 1; gn <= 13; ++gn)
        for (d = 1; d < 65536; d += 7) {
            double exact = d * pow(2, FLASH_GF2_GUIDE / 16.0) / guide_numbers[gn - 1];
            assert(fabs(flash_gf2_scaled(d, gn, 0, 0) - floor(exact + 0.5)) <= 1);
        }
    assert(flash_gf2_scaled(2500, 0, 0, 0) == 2500 && flash_gf2_scaled(0xffffffffU, 0, 0, 0) == 0xffffffffU);
    /* CORE.FLASH_COMP: the distance times 2^(EV / 2), at most 0xffffffff,
       after the guide number. */
    assert(flash_gf2_scaled(2000, 0, 0, 3) == 2828 && flash_gf2_scaled(2000, 0, 0, 9) == 1000);
    assert(flash_gf2_scaled(2000, 0, 0, 1) == 2245 && flash_gf2_scaled(0xffffffffU, 0, 0, 3) == 0xffffffffU);
    assert(flash_gf2_scaled(2000, 5, 0, 6) == flash_gf2_scaled(flash_gf2_scaled(2000, 5, 0, 0), 0, 0, 6));
    /* CORE.FLASH_OUTPUT: the distance times 2^(n / 2) for 1/2^n of the
       output, so GN 10 at 1/4 plans as GN 5 at the full output. A value
       that is not one of the setting keeps the distance. */
    assert(flash_gf2_scaled(2000, 0, 2, 0) == 4000 && flash_gf2_scaled(2000, 0, 1, 0) == 2828);
    assert(flash_gf2_scaled(1000, 0, 6, 0) == 8000 && flash_gf2_scaled(2000, 0, 7, 0) == 2000);
    assert(fabs((double)flash_gf2_scaled(2000, 4, 2, 0) - flash_gf2_scaled(2000, 10, 0, 0)) <= 1);
    /* Distance takes the Snap focus distance without a distance of the
       camera, 0 or from 8 m on; Camera keeps it. */
    assert(flash_gf2_planned(0, 1, 250, 0, 0, 0) == 2500 && flash_gf2_planned(8000, 1, 250, 0, 0, 0) == 2500);
    assert(flash_gf2_planned(0, 0, 250, 0, 0, 0) == 0 && flash_gf2_planned(1200, 1, 250, 0, 0, 0) == 1200);
    assert(flash_gf2_planned(0, 1, 0xffffffffU, 0, 0, 0) == 0 && flash_gf2_planned(0, 1, 250, 3, 0, 0) == 923);
    assert(flash_gf2_planned(0, 1, 250, 0, 0, 3) == 3536);
    /* The Tv code (8 Tv + 68): the background 1 to 3 EV darker than the
       camera's in Distance, the flash first at 1/125 s or the slowest
       shutter speed, which applies also with Camera, and at most 1/4000 s.
       From 32 s, as in slow sync, value 5 gives 1/8 s; it keeps 1/32 s. */
    assert(flash_gf2_tv(108, 0, 0, 0) == 108 && flash_gf2_tv(108, 1, 0, 0) == 116);
    assert(flash_gf2_tv(108, 1, 2, 0) == 132 && flash_gf2_tv(160, 1, 1, 0) == 164);
    assert(flash_gf2_tv(108, 1, 3, 0) == 124 && flash_gf2_tv(140, 1, 3, 0) == 140);
    assert(flash_gf2_tv(108, 1, 3, 3) == 132 && flash_gf2_tv(108, 0, 0, 1) == 116);
    assert(flash_gf2_tv(130, 0, 0, 2) == 130 && flash_gf2_tv(28, 0, 0, 3) == 132);
    assert(flash_gf2_tv(28, 0, 0, 0) == 28 && flash_gf2_tv(28, 0, 0, 5) == 92 && flash_gf2_tv(108, 0, 0, 5) == 108);
    /* The range, with ISO Auto from ISO 200 to 6400 (Sv codes 40 to 80):
       at 2.5 m the plan of f/2.8 and Sv 52 is within it; at 7 m Sv 76 too,
       but not with ISO 3200 at most; from 8 m on the plan takes 8 m. Near,
       the lowest ISO stops it: at 1 m, ISO 100 at most misses by 1/8 EV,
       ISO 200 by 5/8 EV after the aperture takes half; at 30 cm 1.5 EV. */
    assert(flash_gf2_distance_code(1000) == 0 && flash_gf2_distance_code(500) == -16);
    assert(!flash_gf2_out_of_range(2500, 0, 1, 0, 40, 80) && !flash_gf2_out_of_range(7000, 0, 1, 0, 40, 80));
    assert(flash_gf2_out_of_range(7000, 0, 1, 0, 40, 64) && !flash_gf2_out_of_range(8000, 0, 1, 0, 40, 80));
    assert(flash_gf2_out_of_range(16000, 0, 1, 0, 40, 80) && !flash_gf2_out_of_range(1000, 0, 1, 0, 32, 80));
    assert(flash_gf2_out_of_range(1000, 0, 1, 0, 40, 80) && flash_gf2_out_of_range(300, 0, 1, 0, 40, 80));
    /* With ISO 200 fixed, 1 m takes about f/4.2 and 2.5 m would need f/1.7. */
    assert(!flash_gf2_out_of_range(1000, 0, 0, 40, 0, 0) && flash_gf2_out_of_range(2500, 0, 0, 40, 0, 0));
}

int main(void)
{
    FlashShot s = scene();
    FlashPlan p;
    int i;
    /* Floats and 1/256 EV. */
    assert(flash_ev(0x41214000U) == 2580);
    assert(flash_ev(0xc0000000U) == -512 && flash_ev(0) == 0);
    for (i = -4096; i <= 4096; i += 37) assert(as_float(flash_float(i)) == i / 256.0f);
    for (i = 100; i <= 8000; i += 97) assert(fabs(ev(flash_log2((u32)i)) - log2(i)) < 0.005);
    /* P: the background 1 EV darker wants 1/24 s, so 1/30 s; ISO 100 and a
       smaller aperture than f/5.6 take the rest. */
    assert(flash_plan(&s, &p));
    assert(p.tv == 1280 && p.sv == 1280 && p.av > FLASH_AV_P && p.nd == 0);
    check_exposure(&s, &p, 0);
    /* Indoors at 3 m: f/5.6 with a higher ISO, and the background 1 EV
       darker. */
    s.distance = 3000; s.ev = 8 * 256;
    assert(flash_plan(&s, &p));
    assert(p.av == FLASH_AV_P && p.sv > 1280);
    check_exposure(&s, &p, 1);
    /* 2 EV darker, and +1 EV of flash compensation. */
    s.background = 1; s.comp = 256;
    assert(flash_plan(&s, &p));
    check_exposure(&s, &p, 2);
    /* The flash first: the slowest shutter speed chosen. */
    s.background = FLASH_AMBIENT_FIRST; s.slowest = 2; s.comp = 0;
    assert(flash_plan(&s, &p) && p.tv == 1792);
    check_exposure(&s, &p, 0);
    /* Av keeps the aperture, Tv the shutter speed, M both. */
    s = scene(); s.distance = 3000; s.ev = 8 * 256; s.mode = FLASH_MODE_AV; s.av = 1024;
    assert(flash_plan(&s, &p) && p.av == 1024);
    check_exposure(&s, &p, 0);
    s.mode = FLASH_MODE_TV; s.tv = 2048;
    assert(flash_plan(&s, &p) && p.tv == 2048);
    check_exposure(&s, &p, 0);
    s.mode = FLASH_MODE_M_AUTO_ISO;
    assert(flash_plan(&s, &p) && p.tv == 2048 && p.av == 1024);
    check_exposure(&s, &p, 0);
    /* Too close in bright light at ISO 100 and f/16: the ND filter. */
    s = scene(); s.distance = 100; s.ev = 15 * 256;
    assert(flash_plan(&s, &p) && p.nd == 1);
    /* Too far in the dark at the highest ISO and f/2.8: the camera's own. */
    s = scene(); s.distance = 8000; s.ev = 0; s.sv_high = 1792;
    assert(!flash_plan(&s, &p) && flash_out_of_range(0, &p));
    /* A flash that the camera does not set: GN 5 (value 10) at 2 m indoors
       gives the subject a correct exposure, and GN 10 (value 4) at 1/4 of
       its output has the same plan. */
    s = scene(); s.distance = 2000; s.ev = 8 * 256; s.gn = 10;
    assert(flash_plan(&s, &p));
    {
        double y = ev(p.av - p.sv) + 5, flash = 2 * log2(5.0 / 2.0), light = pow(2, ev(s.ev) - ev(p.tv) - y);
        FlashPlan quarter;
        assert(fabs(log2(pow(2, flash - y) + light)) < 0.02);
        s.gn = 4; s.output = 2;
        assert(flash_plan(&s, &quarter) && abs(quarter.av - p.av) <= 2 && quarter.sv == p.sv && quarter.tv == p.tv);
    }
    /* Its output stays: GN 20 at 50 cm is too much for ISO 100 and f/16
       without the ND filter, where the camera would lower a GF-2. The plan
       stays at these limits, out of range. */
    s = scene(); s.distance = 500; s.ev = 8 * 256; s.nd_mode = 2; s.gn = 8;
    assert(flash_plan(&s, &p) && p.error > FLASH_ERROR_MOST && flash_out_of_range(1, &p));
    assert(p.sv == s.sv_low && p.av == s.av_high);
    s.gn = 0;
    assert(flash_plan(&s, &p) && !flash_out_of_range(1, &p));
    /* Too much light of the scene, not of the flash, keeps the exposure of
       the camera: GN 5 at 2 m in the sun, Av f/2.8, 1/1000 s at most. */
    s = scene(); s.distance = 2000; s.ev = 15 * 256; s.nd_mode = 2; s.gn = 10;
    s.mode = FLASH_MODE_AV; s.tv_high = FLASH_TV_OTHER;
    assert(!flash_plan(&s, &p) && p.error > FLASH_ERROR_MOST);
    assert(flash_guide(0, 3) == FLASH_GUIDE && flash_guide(4, 0) - flash_guide(4, 2) == 512 && flash_guide(14, 0) == FLASH_GUIDE);
    /* Without a subject distance, the Snap focus distance; Infinity is none. */
    assert(flash_distance(443, 250) == 443);
    assert(flash_distance(0, 250) == 2500 && flash_distance(0xffffffffU, 150) == 1500);
    assert(flash_distance(30000, 0xffffffffU) == 30000 && flash_distance(0, 0xffffffffU) == 0);
    /* CORE.FLASH_RANGE: a plan more than 1/2 EV off is out of range. */
    p.error = -FLASH_RANGE_ERROR;
    assert(!flash_out_of_range(1, &p));
    p.error = -FLASH_RANGE_ERROR - 1;
    assert(flash_out_of_range(1, &p));
    /* The slowest shutter speed of the camera mode: the sensitivity, then in
       P the aperture, take the stops, 1 EV each here, and 1 EV is left. */
    s = scene(); s.tv = 1280; s.av = 1024; s.sv = 2816; s.slowest = 3;
    assert(flash_slowest(&s, &p));
    assert(p.tv == 2048 && p.sv == 3072 && p.av == 768 && p.error == -256);
    s.tv = 2100;
    assert(!flash_slowest(&s, &p));
    s.tv = 1280; s.mode = FLASH_MODE_AV;
    assert(flash_slowest(&s, &p) && p.av == 1024 && p.error == -512);
    /* In slow sync, 1/8 s (value 5) in place of the 1 s of the camera, with
       the 3 EV from the sensitivity. */
    s = scene(); s.tv = 0; s.sv = 1280; s.slowest = 5; s.slow_sync = 1;
    assert(flash_slowest(&s, &p) && p.tv == 768 && p.sv == 2048 && p.av == s.av && p.error == 0);
    /* Distance takes it for the background too, but 1/30 s without slow
       sync. */
    s = scene(); s.distance = 3000; s.ev = 0; s.slowest = 5; s.slow_sync = 1;
    flash_plan(&s, &p);
    assert(p.tv == 768);
    s.slow_sync = 0;
    flash_plan(&s, &p);
    assert(p.tv == 1280);
    /* CORE.FLASH_SYNC 1 fires FLASH_SYNC_LEAD µs before the end of a 1 s
       exposure; 0, or an exposure too short to fire later, keeps the time
       of the camera. */
    assert(flash_sync_delay_of(1, 3048, 1003053) == 1003053 - FLASH_SYNC_LEAD - 3048);
    assert(flash_sync_delay_of(0, 3048, 1003053) == 0);
    assert(flash_sync_delay_of(1, 3048, 3048 + FLASH_SYNC_LEAD) == 0);
    assert(flash_sync_delay_of(1, 0, FLASH_SYNC_LEAD - 1) == 0);
    gf2();
    return 0;
}
