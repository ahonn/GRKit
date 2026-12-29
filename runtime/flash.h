#ifndef GRKIT_FLASH_H
#define GRKIT_FLASH_H
/* The flash on the hot shoe of GR IV. GR III and GR IIIx:
   runtime/flash_gf2.h, which takes the helpers of this header but not its
   plan.

   Flash compensation (CORE.FLASH_COMP). With a flash whose output the
   camera sets, the camera computes the flash exposure of a shot in EV from
   the distance of the subject, the aperture, the sensitivity, and its own
   corrections, then sets the output from it: each EV is a step of the
   output that doubles or halves the light. The hook at the end of that
   computation (runtime/framing.S: flash_exposure) adds the EV of
   flash_compensation, so the flash gives that much more or less light,
   within the output range of the flash. A manual output does not use that
   computation.

   The exposure (CORE.FLASH_MODE, CORE.FLASH_AMBIENT, CORE.FLASH_SLOWEST).
   After the exposure program of a shot with the flash, the hook
   runtime/framing.S: flash_program gives its exposure record to
   flash_program_done, which can set another shutter speed, aperture,
   sensitivity, and ND filter. The camera then computes the flash exposure
   from them. FLASH_MODE 1 plans the exposure from the subject distance and
   the guide number of the GF-2 (flash_plan): the flash at full output and
   the light of the scene together give a correct exposure of the subject,
   and the shutter speed sets how dark the background is. Without a subject
   distance, as when the focus fails, the camera takes the subject at 8 m;
   the plan then takes the Snap focus distance of the camera settings
   (flash_distance). FLASH_MODE 0 keeps the exposure of the camera, with a
   shutter speed no slower than FLASH_SLOWEST in P and Av (flash_slowest).
   The slowest shutter speed of the camera is 1/32 s, and 32 s in a slow-sync
   flash mode, so the values of FLASH_SLOWEST from 1/30 s down are for such a
   mode (flash_lowest).

   Another flash (CORE.FLASH_GN, CORE.FLASH_OUTPUT). The camera sets the
   output only of the GF-2. A flash with only the trigger contact looks
   like no flash to the camera, which still fires the trigger with each
   shot. With a guide number in FLASH_GN, FLASH_MODE 1 plans for that flash
   at the output of FLASH_OUTPUT, which stays (flash_guide), while the
   camera knows no flash. A GF-2 keeps its own plan.

   Range (CORE.FLASH_RANGE). The core sets it from each plan of FLASH_MODE
   1: 1 within the range of the flash, 2 when the plan misses the exposure
   of the subject by more than 1/2 EV or finds none, as when the subject is
   too far for the flash, and 0 without a plan, as without a GF-2. The
   status icon of the module shows it.

   Keep on (CORE.FLASH_POWER). When the camera turns off, it sends the flash
   a command that turns it off. The hook runtime/framing.S: flash_power_off
   skips that command while flash_power_kept is not 0.

   Sync (CORE.FLASH_SYNC). The exposure control of a shot starts two timers
   together: the first ends the exposure, the second fires the flash near
   its start. With FLASH_SYNC 1, the hook
   runtime/framing.S: flash_sync makes the second end FLASH_SYNC_LEAD µs
   before the first, so the flash fires at the end of the exposure
   (flash_sync_timer). An exposure too short for that keeps the time of the
   camera. After the trigger, the same timer holds it for 1.5 ms or, for
   some shots, until 1.5 ms before the end of the exposure as timed from a
   trigger at its start. The hook flash_sync_hold makes that hold shorter
   by the delay, so that it ends when it does without the delay. The end
   of the exposure stops both timers, so each hold must end first:
   FLASH_SYNC_LEAD is longer than 1.5 ms.

   The plan uses whole numbers in 1/256 EV (APEX: Sv 5 is ISO 100, Av is
   2 log2 of the f-number, Tv is log2 of 1 / the shutter speed), as the core
   has no floating point. Without FLASH_RECORD and FLASH_GF2_RECORD (a host
   test), only the plan is here.

   The includer defines u32, and with FLASH_RECORD or FLASH_GF2_RECORD it
   defines WORD, HALF, BYTE, CAPABILITY_USED (runtime/aspect.h),
   FRAMING_SETTINGS, and the record fields (runtime/targets/gr4.h or
   runtime/targets/gr3.h), and includes runtime/settings.h. */

/* The EV of each value of CORE.FLASH_COMP as float bits: 0, +1/3, +2/3, +1,
   then -1/3 to -2. */
static const u32 flash_comp_bits[10]={
    0x00000000U,0x3eaaaaabU,0x3f2aaaabU,0x3f800000U,
    0xbeaaaaabU,0xbf2aaaabU,0xbf800000U,0xbfaaaaabU,0xbfd55555U,0xc0000000U};

#define FLASH_EV_ONE 256
/* 2 log2 of the guide number of the GF-2 at ISO 100 in metres, 3. */
#define FLASH_GUIDE 812
/* log2 1000, for a distance in mm. */
#define FLASH_LOG2_1000 2551
/* The fastest shutter speed that the flash syncs with, 1/2500 s. */
#define FLASH_TV_SYNC 2890
/* The fastest shutter speed of a plan for a flash that the camera does not
   set, 1/1000 s: the full output of such a flash can last longer than a
   faster exposure. */
#define FLASH_TV_OTHER 2551
/* The Tv of each value of CORE.FLASH_SLOWEST: 1/30 s for 0, then 1/60,
   1/125, and 1/250 s, and since ABI 2.15 1/4, 1/8, 1/15, and 1/30 s, as the
   camera names them. */
#define FLASH_SLOWESTS 8U
static const u8 flash_slowest_tv[FLASH_SLOWESTS]={5,6,7,8,2,3,4,5};
/* The shutter speed of the flash first while FLASH_SLOWEST is 0, 1/125 s. */
#define FLASH_TV_FIRST (7*FLASH_EV_ONE)
/* The aperture that P takes first, f/5.6, and Sv 5. */
#define FLASH_AV_P (5*FLASH_EV_ONE)
#define FLASH_SV_100 (5*FLASH_EV_ONE)
/* The EV of the ND filter. */
#define FLASH_ND_EV (2*FLASH_EV_ONE)
/* The most error of a plan, else the camera keeps its own exposure, except
   for a flash that alone is too bright (flash_plan). */
#define FLASH_ERROR_MOST FLASH_EV_ONE
/* The background of FLASH_AMBIENT 0 to 2, b = 1 to 3 EV darker than a
   correct exposure, takes 2^-b of the exposure, and the flash the rest:
   log2(1 - 2^-b). */
static const int flash_fill[3]={-256,-106,-49};
#define FLASH_AMBIENT_FIRST 3U

/* A float as a whole number of 1/256 EV, rounded. The exposure values are
   well inside +-32768 EV. */
static int flash_ev(u32 bits) {
    u32 m=(bits&0x7fffffU)|0x800000U;
    int e=(int)(bits>>23&255U)-127,v;
    if(e<-9) return 0;
    if(e>14) e=14;
    v=(int)((m+(1U<<(14-e)))>>(15-e));
    return bits>>31 ? -v : v;
}

/* 1/256 EV as float bits, exact. */
static u32 flash_float(int v) {
    u32 sign=0,m,p=31;
    if(!v) return 0;
    if(v<0) { sign=0x80000000U; m=(u32)-v; } else m=(u32)v;
    while(!(m>>p)) --p;
    m=p>23 ? m>>(p-23) : m<<(23-p);
    return sign|(p-8+127)<<23|(m&0x7fffffU);
}

/* log2 x in 1/256, x > 0, rounded down. */
static int flash_log2(u32 x) {
    u32 p=31,m,i,fraction=0;
    while(!(x>>p)) --p;
    m=p>16 ? x>>(p-16) : x<<(16-p);
    for(i=0;i<8;++i) {
        m=(u32)((unsigned long long)m*m>>16);
        fraction<<=1;
        if(m>=0x20000U) { m>>=1; fraction|=1; }
    }
    return (int)(p<<8|fraction);
}

/* 2^-(2^-k) for k = 1 to 8, with 1 as 65536. */
static const u32 flash_exp2[8]={46341,55109,60097,62757,64132,64830,65182,65359};

/* 2^-d with 1 as 65536, d >= 0. */
static u32 flash_fraction(int d) {
    u32 t=65536,i;
    if(d>=16*FLASH_EV_ONE) return 0;
    for(i=0;i<8;++i) if(d>>(7-i)&1) t=t*flash_exp2[i]>>16;
    return t>>(d>>8);
}

/* log2(2^a + 2^b): the EV of two lights together. */
static int flash_sum(int a,int b) {
    int high=a>b ? a : b;
    return high+flash_log2(65536+flash_fraction(a>b ? a-b : b-a))-16*FLASH_EV_ONE;
}

/* log2(1 - 2^a), a < 0: the EV of the light that a light of a EV leaves
   to a correct exposure. */
static int flash_rest(int a) {
    u32 t=65536-flash_fraction(-a);
    return t ? flash_log2(t)-16*FLASH_EV_ONE : -16*FLASH_EV_ONE;
}

static int flash_clamp(int v,int low,int high) {
    return v<low ? low : v>high ? high : v;
}

/* The camera takes a subject distance from 8 m on as 8 m, as it takes a
   distance that it does not have. */
#define FLASH_DISTANCE_FAR 8000U

/* The subject distance of a plan in mm: the distance of the camera, else the
   Snap focus distance `snap` in cm, which is -1 for Infinity. Without
   either, the distance of the camera stays: 0 has no plan, and 8 m and more
   is out of the range of the flash. */
static u32 flash_distance(u32 distance,u32 snap) {
    if(distance && distance<FLASH_DISTANCE_FAR) return distance;
    return snap && snap<FLASH_DISTANCE_FAR/10U ? snap*10U : distance;
}

static int flash_abs(int v) { return v<0 ? -v : v; }

#ifndef FLASH_GF2_RECORD
/* The plan of GR IV, with the modes of its exposure record (FLASH_MODE_P and
   the others, runtime/targets/gr4.h). */

/* What the plan of a shot needs, in 1/256 EV: the exposure that the camera
   set, the Ev of the scene at ISO 100, the ranges of the camera, the mode
   (FLASH_MODE_P and the others), the subject distance in mm, the ND filter
   (FLASH_ND_MODE), and the settings. */
typedef struct {
    int tv,av,sv,ev;
    int sv_low,sv_high,av_low,av_high,tv_high;
    u32 mode,distance,nd_mode;
    int comp;
    u32 background,slowest,slow_sync;
    /* Not 0 for a flash that the camera does not set: the value of
       CORE.FLASH_GN, with `output` that of CORE.FLASH_OUTPUT. */
    u32 gn,output;
} FlashShot;

/* `over` is not 0 when the flash alone is too bright for the plan. */
typedef struct { int tv,av,sv,error; u32 nd,over; } FlashPlan;

/* The slowest shutter speed of a plan: that of the setting, but only a
   slow-sync flash mode (`slow_sync`) takes one slower than 1/30 s. */
static int flash_lowest(const FlashShot *s) {
    int tv=flash_slowest_tv[s->slowest<FLASH_SLOWESTS ? s->slowest : 0U];
    if(!s->slow_sync && tv<flash_slowest_tv[0]) tv=flash_slowest_tv[0];
    return tv*FLASH_EV_ONE;
}

/* The plan with the ND filter in or not. The mode keeps what the person
   set: Tv its shutter speed, Av its aperture, M both. The shutter speed sets
   the background, between the slowest shutter speed and the sync speed.
   Then the light of the flash at full output and of the scene give the
   subject a correct exposure, with the aperture f/5.6 first in P and Tv,
   then the sensitivity and the aperture within their ranges. The camera
   computes the output of the flash from this aperture and sensitivity, so
   it lowers the output of a flash that alone is too bright for them; a
   faster shutter speed, at most FLASH_TV_STRETCH, then takes the light of
   the scene that is too much. A flash that the camera does not set
   (`gn` not 0) has the guide number of the settings and keeps its output.
   error is the EV of the subject past a correct exposure. */
#define FLASH_TV_STRETCH (2*FLASH_EV_ONE)
/* 2 log2 of the guide number of each value 1 to 13 of CORE.FLASH_GN: GN 4,
   6, 8, 10, 12, 14, 16, 20, and 24, then GN 5, 7, 15, and 18. */
#define FLASH_GUIDES 13U
static const u16 flash_guides[FLASH_GUIDES]={1024,1324,1536,1701,1836,1949,2048,2213,2348,1189,1437,2000,2135};
/* 2 log2 of the guide number of a plan: that of the GF-2 for `gn` 0, else
   that of value `gn` of CORE.FLASH_GN at value `output` of
   CORE.FLASH_OUTPUT, 1 EV less for each halving. */
static int flash_guide(u32 gn,u32 output) {
    if(gn-1U>=FLASH_GUIDES) return FLASH_GUIDE;
    return (int)flash_guides[gn-1U]-(int)(output<=6U ? output : 0U)*FLASH_EV_ONE;
}
static void flash_plan_nd(const FlashShot *s,u32 nd,FlashPlan *p) {
    int flash,scene,tv,av,sv,y,lowest,most;
    u32 free_tv=s->mode==FLASH_MODE_P || s->mode==FLASH_MODE_AV;
    u32 free_av=s->mode==FLASH_MODE_P || s->mode==FLASH_MODE_TV;
    /* The Av of a correct exposure by the flash alone at ISO 100, and the Ev
       of the scene, through the ND filter. */
    u32 distance=s->distance<100U ? 100U : s->distance>FLASH_DISTANCE_FAR ? FLASH_DISTANCE_FAR : s->distance;
    flash=flash_guide(s->gn,s->output)-2*(flash_log2(distance)-FLASH_LOG2_1000)-s->comp-(int)nd*FLASH_ND_EV;
    scene=s->ev-(int)nd*FLASH_ND_EV;
    lowest=flash_lowest(s);
    tv=s->tv;
    if(free_tv) {
        if(s->background>=FLASH_AMBIENT_FIRST) tv=s->slowest ? lowest : FLASH_TV_FIRST;
        else tv=scene-flash+flash_fill[s->background]+((int)s->background+1)*FLASH_EV_ONE;
        tv=flash_clamp(tv,lowest,s->tv_high);
    }
    /* y is Av - Sv + Sv 5 of a correct exposure of the subject. */
    y=flash_sum(flash,scene-tv);
    sv=flash_clamp((free_av ? FLASH_AV_P : s->av)+FLASH_SV_100-y,s->sv_low,s->sv_high);
    av=free_av ? flash_clamp(sv+y-FLASH_SV_100,s->av_low,s->av_high) : s->av;
    y=av-sv+FLASH_SV_100;
    /* The EV of the flash after the camera lowers its output. A flash that
       the camera does not set keeps its output. */
    if(!s->gn && flash>y) flash=y;
    if(free_tv && flash_sum(flash-y,scene-tv-y)>FLASH_EV_ONE/32) {
        most=tv+FLASH_TV_STRETCH<s->tv_high ? tv+FLASH_TV_STRETCH : s->tv_high;
        tv=flash<y ? scene-y-flash_rest(flash-y) : most;
        tv=flash_clamp(tv,lowest,most);
    }
    p->error=flash_sum(flash-y,scene-tv-y);
    p->tv=tv; p->av=av; p->sv=sv; p->nd=nd; p->over=flash>y;
}

/* The plan of FLASH_MODE 1: 0 when no plan is within FLASH_ERROR_MOST, so
   that the camera keeps its own exposure. A flash that alone is too bright,
   as one that the camera does not set close up, keeps the plan: its
   sensitivity and aperture are then at their limits, and the camera, which
   does not know the flash, would make the subject brighter still. ND Auto
   puts the ND filter in for a subject 1/2 EV too bright when it makes the
   error 1/4 EV smaller. */
static u32 flash_plan(const FlashShot *s,FlashPlan *p) {
    FlashPlan nd;
    flash_plan_nd(s,s->nd_mode==1,p);
    if(s->nd_mode==0 && p->error>FLASH_EV_ONE/2) {
        flash_plan_nd(s,1,&nd);
        if(nd.error>-FLASH_EV_ONE/2 && flash_abs(nd.error)<p->error-FLASH_EV_ONE/4) *p=nd;
    }
    return p->over || flash_abs(p->error)<=FLASH_ERROR_MOST;
}

/* The most error of a plan within the range of the flash, 1/2 EV. */
#define FLASH_RANGE_ERROR (FLASH_EV_ONE/2)
/* Whether a plan of FLASH_MODE 1 is out of the range of the flash: 1 when
   flash_plan found none (`planned` 0) or its error is more than
   FLASH_RANGE_ERROR. */
static u32 flash_out_of_range(u32 planned,const FlashPlan *p) {
    return !planned || flash_abs(p->error)>FLASH_RANGE_ERROR;
}

/* FLASH_MODE 0 in P and Av with FLASH_SLOWEST: a shutter speed no slower
   than it, with the exposure that it takes from the sensitivity, within
   ISO Auto, and in P then from the aperture. Returns 0 when the shutter
   speed of the camera is fast enough. */
static u32 flash_slowest(const FlashShot *s,FlashPlan *p) {
    int lowest=flash_lowest(s),d;
    if(!s->slowest || s->tv>=lowest) return 0;
    d=lowest-s->tv;
    p->tv=lowest;
    p->sv=s->sv+d>s->sv_high ? (s->sv>s->sv_high ? s->sv : s->sv_high) : s->sv+d;
    d-=p->sv-s->sv;
    p->av=s->av;
    if(s->mode==FLASH_MODE_P && d>0) {
        p->av=s->av-d<s->av_low ? (s->av<s->av_low ? s->av : s->av_low) : s->av-d;
        d-=s->av-p->av;
    }
    p->error=-d;
    return 1;
}
#endif

/* The time from the end of the exposure at which CORE.FLASH_SYNC 1 fires
   the flash, in µs. It is longer than the 1.5 ms hold of the trigger. */
#define FLASH_SYNC_LEAD 2000U

/* The delay of the flash trigger in µs for the value `sync` of
   CORE.FLASH_SYNC: 0, or with 1 the delay that fires it FLASH_SYNC_LEAD
   µs before `end` (the timer that ends the exposure) in place of at
   `front` (the camera's timer), when that is later. */
static __attribute__((unused)) u32 flash_sync_delay_of(u32 sync,u32 front,u32 end) {
    if(sync!=1 || end<FLASH_SYNC_LEAD || end-FLASH_SYNC_LEAD<=front) return 0;
    return end-FLASH_SYNC_LEAD-front;
}

#if defined(FLASH_RECORD) || defined(FLASH_GF2_RECORD)
static u32 flash_setting(volatile u32 *h,u32 handle) {
    return CAPABILITY_USED(h,handle) ? setting_value(h,handle) : 0;
}

/* Set CORE.FLASH_RANGE. A change redraws the live view once:
   GRKIT_HOST_FRAME_CHANGES then differs from GRKIT_HOST_STATE_CHANGES until
   the next bind (runtime/viewfinder.h). The count of changes stays, as the
   state file keeps no copy. This runs in another task than the bind: a
   redraw that a bind misses comes with the next periodic one, as the icon
   that shows the value keeps the status row active. */
static void flash_range_set(volatile u32 *h,u32 range) {
    if(h[GRKIT_HOST_FLASH_RANGE/4]==range) return;
    h[GRKIT_HOST_FLASH_RANGE/4]=range;
    h[GRKIT_HOST_FRAME_CHANGES/4]=h[GRKIT_HOST_STATE_CHANGES/4]-1U;
}

/* The Snap focus distance of the camera settings in cm, -1 for Infinity. */
static u32 flash_snap(void) {
    u32 settings=FRAMING_SETTINGS();
#ifdef NATIVE_RECORD
    if(settings) settings=WORD(settings,NATIVE_RECORD);
#endif
    return settings ? WORD(settings,NATIVE_SNAP_DISTANCE_FIELD) : 0xffffffffU;
}
#endif


#ifdef FLASH_RECORD
/* The EV to add to the flash exposure of a shot, as float bits: 0 while no
   loaded module uses CORE.FLASH_COMP. */
u32 flash_compensation(void) {
    volatile u32 *h=framing_header();
    if(!CAPABILITY_USED(h,GRKIT_CORE_FLASH_COMP)) return 0;
    return flash_comp_bits[setting_value(h,GRKIT_CORE_FLASH_COMP)];
}

/* Read the exposure record `r` into `s`. ISO Auto limits the sensitivity to
   its range; without it the sensitivity stays. */
static void flash_shot(volatile u32 *h,u32 r,FlashShot *s) {
    int a,b;
    s->mode=BYTE(r,FLASH_PROGRAM_MODE);
    s->tv=flash_ev(WORD(r,FLASH_TV));
    s->av=flash_ev(WORD(r,FLASH_AV));
    s->sv=flash_ev(WORD(r,FLASH_SV));
    s->sv_low=flash_ev(WORD(r,FLASH_SV_LOWEST));
    s->sv_high=flash_ev(WORD(r,FLASH_SV_HIGHEST));
    if(BYTE(r,FLASH_ISO_AUTO)) {
        a=flash_ev(WORD(r,FLASH_ISO_AUTO_LOW));
        b=flash_ev(WORD(r,FLASH_ISO_AUTO_HIGH));
        if(a>b) { int t=a; a=b; b=t; }
        if(a>s->sv_low) s->sv_low=a;
        if(b<s->sv_high) s->sv_high=b;
        if(s->sv_low>s->sv_high) s->sv_high=s->sv_low;
    } else s->sv_low=s->sv_high=s->sv;
    s->av_low=flash_ev(WORD(r,FLASH_AV_LOWEST));
    s->av_high=flash_ev(WORD(r,FLASH_AV_HIGHEST));
    s->tv_high=flash_ev(WORD(r,FLASH_TV_HIGHEST));
    if(s->tv_high>FLASH_TV_SYNC) s->tv_high=FLASH_TV_SYNC;
    s->ev=flash_ev(WORD(r,FLASH_EV));
    s->distance=WORD(r,FLASH_DISTANCE);
    s->nd_mode=BYTE(r,FLASH_ND_MODE);
    s->comp=flash_ev(flash_comp_bits[flash_setting(h,GRKIT_CORE_FLASH_COMP)]);
    s->background=flash_setting(h,GRKIT_CORE_FLASH_AMBIENT);
    s->slowest=flash_setting(h,GRKIT_CORE_FLASH_SLOWEST);
    s->slow_sync=(u32)HALF(r,FLASH_NATIVE_MODE)-FLASH_NATIVE_SLOW_SYNC<=1U;
    s->gn=s->output=0;
}

/* After the exposure program of a shot with the flash (`program`, its
   object): the plan of FLASH_MODE 1, else FLASH_SLOWEST. For the GF-2 with
   the output that the camera sets, in P, Tv, Av, and M with ISO Auto, and
   not with Snap Distance Priority. With a guide number in CORE.FLASH_GN,
   FLASH_MODE 1 also plans for a flash that the camera does not know
   (FLASH_KIND_NONE), which a hot shoe without a flash looks like too: a
   still picture then has the exposure of that flash at the output of
   CORE.FLASH_OUTPUT, with a shutter speed of FLASH_TV_OTHER at most. Each
   call sets CORE.FLASH_RANGE. */
void flash_program_done(u32 program) {
    volatile u32 *h=framing_header();
    u32 r=WORD(program,FLASH_RECORD),done=0,range=0,other=0;
    FlashShot s;
    FlashPlan p;
    if(r && HALF(r,FLASH_KIND)==FLASH_KIND_NONE && !BYTE(r,FLASH_MOVIE) &&
       flash_setting(h,GRKIT_CORE_FLASH_MODE)==1)
        other=flash_setting(h,GRKIT_CORE_FLASH_GN);
    if(r && (other || (HALF(r,FLASH_KIND)==FLASH_KIND_GF2 && !BYTE(r,FLASH_MANUAL))) &&
       BYTE(r,FLASH_PROGRAM_MODE)<=FLASH_MODE_M_AUTO_ISO) {
        flash_shot(h,r,&s);
        s.gn=other;
        s.output=other ? flash_setting(h,GRKIT_CORE_FLASH_OUTPUT) : 0;
        if(other && s.tv_high>FLASH_TV_OTHER) s.tv_high=FLASH_TV_OTHER;
        p.nd=BYTE(r,FLASH_ND);
        if(flash_setting(h,GRKIT_CORE_FLASH_MODE)==1) {
            if(!s.distance || s.distance>=FLASH_DISTANCE_FAR) s.distance=flash_distance(s.distance,flash_snap());
            if(s.distance && HALF(r,FLASH_NATIVE_MODE)!=FLASH_NATIVE_SNAP_PRIORITY) {
                done=flash_plan(&s,&p);
                range=flash_out_of_range(done,&p) ? 2U : 1U;
            }
        } else done=(s.mode==FLASH_MODE_P || s.mode==FLASH_MODE_AV) && flash_slowest(&s,&p);
        if(done) {
            WORD(r,FLASH_TV)=flash_float(p.tv);
            WORD(r,FLASH_AV)=flash_float(p.av);
            WORD(r,FLASH_SV)=flash_float(p.sv);
            BYTE(r,FLASH_ND)=(u8)p.nd;
        }
    }
    flash_range_set(h,CAPABILITY_USED(h,GRKIT_CORE_FLASH_RANGE) ? range : 0U);
}

/* Not 0 to keep the flash on when the camera turns off. */
u32 flash_power_kept(void) {
    return flash_setting(framing_header(),GRKIT_CORE_FLASH_POWER)==1;
}

#ifdef FLASH_SYNC_END
/* The length of the timer that fires the flash in µs: `front`, that of the
   camera, or with CORE.FLASH_SYNC 1, FLASH_SYNC_LEAD µs before `end`, the
   length of the timer that ends the exposure, when that is later. It keeps
   the delay for flash_sync_delay. */
u32 flash_sync_timer(u32 front,u32 end) {
    volatile u32 *h=framing_header();
    u32 delay=flash_sync_delay_of(flash_setting(h,GRKIT_CORE_FLASH_SYNC),front,end);
    h[GRKIT_HOST_FLASH_SYNC_DELAY/4]=delay;
    return front+delay;
}

/* The delay of the flash of the last shot in µs (flash_sync_timer). */
u32 flash_sync_delay(void) {
    return framing_header()[GRKIT_HOST_FLASH_SYNC_DELAY/4];
}
#endif
#endif
#endif
