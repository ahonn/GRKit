#ifndef GRKIT_FOCUS_TEXT_H
#define GRKIT_FOCUS_TEXT_H
/* The focus distance of the lens and its text, for the Snap distance texts
   of the focus settings (runtime/distance.h) and the focus distance in the
   live view (runtime/viewfinder.h). The includer defines u16, u32, and
   WORD. */

/* The farthest distance with a text, in mm. Before the first AF of a start,
   the lens reports 1000000. */
#define FOCUS_DISTANCE_MOST 100000
/* The UTF-16 units of a text with its NUL. */
#define FOCUS_TEXT_UNITS 8U
/* The bits of GRKIT_HOST_FOCUS_SHOWN. FOCUS_SHOWN_ON: GRKit is on and the
   focus mode is an AF mode (runtime/focus.h: focus_sync).
   FOCUS_SHOWN_DRAWN: the live view shows the distance. FOCUS_SHOWN_OFF:
   GRKit was Off at the last focus_sync. */
#define FOCUS_SHOWN_ON 1U
#define FOCUS_SHOWN_DRAWN 2U
#define FOCUS_SHOWN_OFF 4U

#ifdef FOCUS_LENS_MM
/* The focus distance of the lens in mm, or 0 before the settings exist:
   settings domain +0x518 -> control -> payload (runtime/targets). The read
   takes no lock, as the AF task writes the word whole. */
__attribute__((unused)) static int focus_lens_mm(void) {
    u32 at=WORD(FW_SETTINGS_DOMAIN,0);
    if(at) at=WORD(at,0x518);
    if(at) at=WORD(at,0);
    return at ? (int)WORD(at,FOCUS_LENS_MM) : 0;
}
#endif

/* n / d without the division that the core cannot link. */
static u32 focus_divide(u32 n,u32 d) {
    u32 q=0,r=0;
    int i;
    for(i=31;i>=0;--i) {
        r=r<<1|(n>>i&1U);
        if(r>=d) { r-=d; q|=1U<<i; }
    }
    return q;
}
static u32 focus_digits(u16 *out,u32 n,u32 value) {
    u16 digits[10];
    u32 count=0;
    do { u32 rest=focus_divide(value,10U); digits[count++]=(u16)('0'+value-10U*rest); value=rest; } while(value);
    while(count) out[n++]=digits[--count];
    return n;
}
/* Write distance `mm` into `out`, FOCUS_TEXT_UNITS units with the NUL: in
   meters as 48cm, 1.6m, or 12m, or in feet as 5.2ft or 39ft. A whole number
   of meters or feet has no tenth. The length, or 0 and no text for a
   distance of 0 or less or past FOCUS_DISTANCE_MOST. */
static u32 focus_distance_text(u16 *out,int mm,u32 feet) {
    u32 n=0,tenths;
    if(mm<=0 || mm>FOCUS_DISTANCE_MOST) { out[0]=0; return 0; }
    if(!feet && mm<995) {
        n=focus_digits(out,0,focus_divide((u32)mm+5U,10U));
        out[n++]='c'; out[n++]='m'; out[n]=0;
        return n;
    }
    /* 1 ft is 304.8 mm. */
    tenths=feet ? focus_divide((u32)mm*100U+1524U,3048U) : focus_divide((u32)mm+50U,100U);
    if(tenths>=100U) n=focus_digits(out,0,focus_divide(tenths+5U,10U));
    else {
        u32 whole=focus_divide(tenths,10U);
        n=focus_digits(out,0,whole);
        if(tenths!=whole*10U) { out[n++]='.'; out[n++]=(u16)('0'+tenths-whole*10U); }
    }
    if(feet) { out[n++]='f'; out[n++]='t'; } else out[n++]='m';
    out[n]=0;
    return n;
}
#endif
