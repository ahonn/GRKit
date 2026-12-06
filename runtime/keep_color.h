#ifndef GRKIT_KEEP_COLOR_H
#define GRKIT_KEEP_COLOR_H
/* Partial Color of a monochrome effect (grkit_core::keep_color): the picture
   keeps one color, and the rest is black and white. The gray of a
   monochrome effect is the one row of its matrix. INSTALL writes that row
   to GRKIT_RECORD_KEEP_COLOR, and the look matrix of each look of Keep
   Color (GRKIT_KEEP_COLOR_LOOK_TYPES) to GRKIT_HOST_KEEP_LOOKS. A kept color
   puts the matrix of the look that Partial Color Base chooses in the record
   (runtime/manage.h: keep_look_matrix), clears bit 0 of
   GRKIT_RECORD_MONOCHROME, so the record renders color, and turns on
   selective color for the hue range of the color
   (GRKIT_KEEP_COLOR_SELECTIVE), which removes the chroma of the other hues
   from the recorded picture. The tone curves stay those of the effect. The
   camera's MultiAxial (hue sector) stage removes the chroma of the other hues
   before the tone curves, in the live view and in the picture: bank 0 keeps
   the color, bank 1 removes its chroma, and bank 2 half of it. The stage
   sees the light before the tone curves, and the curves of a monochrome
   effect turn the hue of a color on its way to the picture (a hard curve
   turns orange toward red), so keep_color_sectors places the banks for the
   curves of each record: the live view and the review show the colors that
   selective color keeps in the recorded picture, which then removes the
   faint chroma of grays that the stage keeps. The stored color is the byte of GRKIT_RECORD_TONING, which a
   monochrome effect does not use for Toning.
   The includer defines u8, u16, and u32. */

/* The memory of a record. The includer may map it, as the installer does. */
#ifndef KEEP_HALF
#define KEEP_HALF(address) (*(volatile u16 *)(address))
#endif
#ifndef KEEP_BYTE
#define KEEP_BYTE(address) (*(volatile u8 *)(address))
#endif
#ifndef KEEP_WORD
#define KEEP_WORD(address) (*(volatile u32 *)(address))
#endif

/* Write the gray row of `record`, whose matrix holds the one of the GRF, to
   GRKIT_RECORD_KEEP_COLOR. */
static __attribute__((unused)) void keep_color_rows(u32 record) {
    u32 matrix = record + GRKIT_RECORD_COEFFICIENTS, keep = record + GRKIT_RECORD_KEEP_COLOR;
    for (u32 i = 0; i < 6; i += 2) KEEP_HALF(keep + i) = KEEP_HALF(matrix + i);
}

/* Write the MultiAxial set of a monochrome effect to RECORD_MULTIAXIAL, in
   the layout of runtime/install_effects.h (multiaxial): the pointers, the
   control fields of a weight of 1 at each luminance and no levels, and the
   matrices of each bank and level. The set for highlight correction is the
   same set, as the weight does not follow the luminance. `stock` is the set
   of Standard, which gives the region values and the YCbCr matrix.
   keep_color_apply writes the bounds and banks of a color. */
static __attribute__((unused)) void keep_color_multiaxial(u32 record, u32 stock) {
    static const int gray[3] = GRKIT_KEEP_COLOR_DESATURATE;
    static const u16 borders[3] = GRKIT_HUE_BORDERS;
    u32 slot = record + GRKIT_RECORD_MULTIAXIAL, table = slot + 0x98;
    KEEP_WORD(slot) = slot + 8;
    KEEP_WORD(slot + 4) = slot + 8;
    KEEP_WORD(slot + 8) = slot + 0x20;
    KEEP_WORD(slot + 12) = slot + 0x40;
    KEEP_WORD(slot + 16) = slot + 0x58;
    KEEP_WORD(slot + 20) = KEEP_WORD(stock + 12);
    KEEP_WORD(slot + 24) = slot + 0x6c;
    KEEP_WORD(slot + 28) = KEEP_WORD(stock + 20);
    for (u32 k = 0; k < 5; ++k) KEEP_WORD(slot + 0x58 + k * 4) = table;
    for (u32 k = 0; k < 21; ++k) {
        u32 value = k >= 1 && k <= 8 ? 0xfffU : k >= 10 && k <= 13 ? 1024U : 0U;
        if (k >= 18) value = borders[k - 18];
        KEEP_HALF(slot + 0x6c + k * 2) = (u16)value;
    }
    for (u32 bank = 0; bank < 12; ++bank)
        for (u32 level = 0; level < 5; ++level)
            for (u32 r = 0; r < 3; ++r)
                for (u32 c = 0; c < 3; ++c) {
                    int one = r == c ? 1024 : 0;
                    int value = bank == 1 ? gray[c] : bank == 2 ? (gray[c] + one) >> 1 : one;
                    KEEP_WORD(table + (bank * 5 + level) * 36 + (r * 3 + c) * 4) = (u32)value;
                }
}

/* Same MultiAxial set as keep_color_multiaxial, built into cached record
   buffer `buf` for physical address `record`. */
static __attribute__((unused)) void keep_color_multiaxial_into(u32 record, u8 *buf, u32 stock_12, u32 stock_20) {
    static const int gray[3] = GRKIT_KEEP_COLOR_DESATURATE;
    static const u16 borders[3] = GRKIT_HUE_BORDERS;
    u32 slot = record + GRKIT_RECORD_MULTIAXIAL, table = slot + 0x98;
    u32 *dst = (u32 *)(buf + GRKIT_RECORD_MULTIAXIAL);
    u16 *ctrl = (u16 *)(buf + GRKIT_RECORD_MULTIAXIAL + 0x6c);
    u32 *dst_table = (u32 *)(buf + GRKIT_RECORD_MULTIAXIAL + 0x98);
    dst[0] = slot + 8;
    dst[1] = slot + 8;
    dst[2] = slot + 0x20;
    dst[3] = slot + 0x40;
    dst[4] = slot + 0x58;
    dst[5] = stock_12;
    dst[6] = slot + 0x6c;
    dst[7] = stock_20;
    for (u32 k = 0; k < 5; ++k) dst[0x58 / 4 + k] = table;
    for (u32 k = 0; k < 21; ++k) {
        u32 value = k >= 1 && k <= 8 ? 0xfffU : k >= 10 && k <= 13 ? 1024U : 0U;
        if (k >= 18) value = borders[k - 18];
        ctrl[k] = (u16)value;
    }
    for (u32 bank = 0; bank < 12; ++bank) {
        u32 m[9];
        for (u32 r = 0; r < 3; ++r)
            for (u32 c = 0; c < 3; ++c) {
                int one = r == c ? 1024 : 0;
                m[r * 3 + c] = (u32)(bank == 1 ? gray[c] : bank == 2 ? (gray[c] + one) >> 1 : one);
            }
        for (u32 level = 0; level < 5; ++level) {
            u32 *out = dst_table + (bank * 5 + level) * 9;
            for (u32 k = 0; k < 9; ++k) out[k] = m[k];
        }
    }
}

/* Unsigned division by shift and subtract: neither the installer nor the core
   links the division helpers of the compiler. */
static __attribute__((unused)) u32 keep_divide(u32 n, u32 d) {
    u32 q = 0, r = 0;
    if (!d) return 0;
    for (int i = 31; i >= 0; --i) {
        r = (r << 1) | ((n >> i) & 1U);
        if (r >= d) { r -= d; q |= 1U << i; }
    }
    return q;
}

/* The picture level (Q14) of channel `c` of `record` for the base-gamma index
   `i` (0..255) of the light: the curve of the record at the base gamma
   (u16[256] at `gamma`) of that light, as the camera builds its gamma. */
static __attribute__((unused)) u32 keep_level(u32 record, u32 gamma, u32 c, u32 i) {
    u32 curve = record + GRKIT_RECORD_CURVES + c * GRKIT_RECORD_CURVE_SIZE;
    u32 g = KEEP_HALF(gamma + i * 2), entry = g >> 6;
    int a, b;
    if (entry >= 255) return KEEP_HALF(curve + 255 * 2);
    a = KEEP_HALF(curve + entry * 2); b = KEEP_HALF(curve + entry * 2 + 2);
    return (u32)(a + (((b - a) * (int)(g & 63U)) >> 6));
}

/* The light (base-gamma index, Q8) whose picture level of channel `c` is
   `level` (Q14). */
static __attribute__((unused)) u32 keep_light(u32 record, u32 gamma, u32 c, u32 level) {
    u32 before = keep_level(record, gamma, c, 0), now;
    if (before >= level) return 0;
    for (u32 i = 1; i < 256; ++i) {
        now = keep_level(record, gamma, c, i);
        if (now >= level) return (i - 1) * 256 + keep_divide((level - before) * 256, now - before);
        before = now;
    }
    return 255 * 256;
}

/* The keep weight (0..256) of selective color `s` (14 bytes, grkit_core::
   selective) for the chroma (u, v), as runtime/selective.h computes it. */
static __attribute__((unused)) u32 keep_weight(const u8 *s, int u, int v) {
    int hc = (short)(s[0] | s[1] << 8), hs = (short)(s[2] | s[3] << 8);
    int along = (u * hc + v * hs) >> 12, across = (v * hc - u * hs) >> 12;
    u32 side = across > 0, b = (u32)(across < 0 ? -across : across), a, t0, t1, limit, w;
    u32 c0 = s[12], c1 = s[13];
    if (along <= 0) return 0;
    a = (u32)along;
    t0 = (u32)(s[4 + side * 4] | s[5 + side * 4] << 8);
    t1 = (u32)(s[6 + side * 4] | s[7 + side * 4] << 8);
    limit = t1 * a;
    if ((b << 8) >= limit || a <= c0) return 0;
    w = (b << 8) <= t0 * a ? 256U : keep_divide((limit - (b << 8)) * 256U, (t1 - t0) * a);
    if (a < c1) w = keep_divide(w * (a - c0), c1 - c0);
    return w;
}

/* Bins of the hue coordinate of the stage (0..8192), 32 for each quarter. */
#define KEEP_BINS 128U
/* Levels of each channel of the grid of picture colors. */
#define KEEP_GRID 17U
#define KEEP_SCRATCH (9U * KEEP_BINS + 12U * KEEP_GRID)
_Static_assert(KEEP_SCRATCH <= GRKIT_HOST_KEEP_SCRATCH_WORDS * 4U, "The work area of Partial Color fits its header field");

/* Place the banks of the MultiAxial set of `record` for kept color `stored`
   (1 and on): the share of chroma that selective color `s` leaves to the
   colors of each bin of the stage's hue coordinate, over a grid of picture
   colors whose light the curves of the record and the base gamma at `gamma`
   give, from a chroma of 6. A share of 0.1 keeps the bin (bank 0), of 1/32
   halves it (bank 2), and less removes its chroma (bank 1). A bin holds
   colors of several picture hues, as the curves turn a hue by its light, and
   faint colors of a kept hue share bins with strong colors of other hues, so
   the stage keeps a bin that selective color keeps in part: chroma that the
   stage removes, selective color cannot give back, and the recorded picture
   follows selective color. `scratch` holds KEEP_BINS sums of
   kept and of all chroma (u32 each), the bank of each bin, and the light of
   each level of each channel (u32), KEEP_SCRATCH bytes. Each quarter
   of the coordinate has four bounds and five banks, so a run shorter than
   two bins joins the run before it, and a quarter with more runs drops its
   shortest ones. */
static __attribute__((unused)) void keep_color_sectors(u32 record, const u8 *s, u32 gamma, u32 scratch) {
    static const u8 quadrant_at[4] = {0, 3, 2, 1};
    u32 slot = record + GRKIT_RECORD_MULTIAXIAL, kept = scratch, all = scratch + 4 * KEEP_BINS;
    u32 banks = scratch + 8 * KEEP_BINS, light = scratch + 9 * KEEP_BINS;
    for (u32 c = 0; c < 3; ++c)
        for (u32 k = 0; k < KEEP_GRID; ++k)
            KEEP_WORD(light + (c * KEEP_GRID + k) * 4) = keep_light(record, gamma, c, k * (16384U / (KEEP_GRID - 1U)));
    for (u32 i = 0; i < KEEP_BINS; ++i) { KEEP_WORD(kept + i * 4) = 0; KEEP_WORD(all + i * 4) = 0; }
    for (u32 r = 0; r < KEEP_GRID; ++r)
        for (u32 g = 0; g < KEEP_GRID; ++g)
            for (u32 b = 0; b < KEEP_GRID; ++b) {
                /* The chroma of the picture color, 8-bit BT.601. */
                int pr = (int)((r * 255U + 8U) >> 4), pg = (int)((g * 255U + 8U) >> 4), pb = (int)((b * 255U + 8U) >> 4);
                int u = (-43 * pr - 85 * pg + 128 * pb) >> 8, v = (128 * pr - 107 * pg - 21 * pb) >> 8;
                u32 au = (u32)(u < 0 ? -u : u), av = (u32)(v < 0 ? -v : v);
                u32 chroma = au > av ? au + (av >> 1) : av + (au >> 1);
                if (chroma < 6U) continue;
                /* The hue coordinate of its light at the stage (runtime/install_effects.h). */
                int lr = (int)KEEP_WORD(light + r * 4), lg = (int)KEEP_WORD(light + (KEEP_GRID + g) * 4);
                int lb = (int)KEEP_WORD(light + (2 * KEEP_GRID + b) * 4);
                int cb = -43 * lr - 85 * lg + 128 * lb, cr = 128 * lr - 107 * lg - 21 * lb;
                u32 q, x, y, bin;
                if (cr >= 0) { if (cb >= 0) { q = 0; x = (u32)cr; y = (u32)cb; } else { q = 3; x = (u32)-cb; y = (u32)cr; } }
                else if (cb >= 0) { q = 1; x = (u32)cb; y = (u32)-cr; }
                else { q = 2; x = (u32)-cr; y = (u32)-cb; }
                if (!(x + y)) continue;
                bin = keep_divide(32U * y, x + y);
                if (bin > 31U) bin = 31U;
                bin += q * 32U;
                KEEP_WORD(kept + bin * 4) += (keep_weight(s, u, v) >> 2) * chroma;
                KEEP_WORD(all + bin * 4) += 64U * chroma;
            }
    for (u32 i = 0, last = 1; i < KEEP_BINS; ++i) {
        u32 k = KEEP_WORD(kept + i * 4), n = KEEP_WORD(all + i * 4);
        if (n) last = k * 10U >= n ? 0U : k >= n >> 5 ? 2U : 1U;
        KEEP_BYTE(banks + i) = (u8)last;
    }
    for (u32 pass = 0, changed = 1; changed && pass < 16; ++pass) {
        changed = 0;
        for (u32 start = 0, end; start < KEEP_BINS; start = end) {
            u32 bank = KEEP_BYTE(banks + start), before = KEEP_BYTE(banks + ((start + KEEP_BINS - 1) & (KEEP_BINS - 1)));
            for (end = start; end < KEEP_BINS && KEEP_BYTE(banks + end) == bank; ++end) {}
            if (end - start < 2U && before != bank) {
                for (u32 i = start; i < end; ++i) KEEP_BYTE(banks + i) = (u8)before;
                changed = 1;
            }
        }
    }
    for (u32 t = 0; t < 4; ++t) {
        u32 q = quadrant_at[t], top = t * 32U + 31U, n = 0;
        u8 run_bank[32], run_low[32];
        /* The runs of one bank from the top of the quarter down, each with its lowest bin. */
        for (int i = (int)top; i >= (int)(t * 32U); --i) {
            u32 bank = KEEP_BYTE(banks + (u32)i);
            if (n && run_bank[n - 1] == bank) run_low[n - 1] = (u8)i;
            else { run_bank[n] = (u8)bank; run_low[n] = (u8)i; ++n; }
        }
        while (n > 5) {
            u32 shortest = 0, length = 33;
            for (u32 k = 0; k < n; ++k) {
                u32 high = k ? run_low[k - 1] - 1U : top, len = high - run_low[k] + 1U;
                if (len < length) { length = len; shortest = k; }
            }
            /* The run joins the one above it, or the one below for the top run. */
            if (shortest) run_low[shortest - 1] = run_low[shortest];
            for (u32 k = shortest; k + 1 < n; ++k) { run_bank[k] = run_bank[k + 1]; run_low[k] = run_low[k + 1]; }
            --n;
            for (u32 k = 1; k < n;) {
                if (run_bank[k] == run_bank[k - 1]) {
                    run_low[k - 1] = run_low[k];
                    for (u32 j = k; j + 1 < n; ++j) { run_bank[j] = run_bank[j + 1]; run_low[j] = run_low[j + 1]; }
                    --n;
                } else ++k;
            }
        }
        for (u32 k = 0; k < 4; ++k)
            KEEP_HALF(slot + 0x20 + (q * 4 + k) * 2) = (u16)(k + 1 < n ? (run_low[k] - t * 32U) * 64U : 0U);
        for (u32 k = 0; k < 5; ++k) KEEP_BYTE(slot + 0x40 + q * 5 + k) = (u8)(k < n ? run_bank[k] : 0U);
    }
}

/* Store color `stored` (above GRKIT_KEEP_COLORS - 1 is Off) in the record of
   a monochrome effect, and give the record its matrix, its monochrome bit,
   its selective color, and its hue sectors. A kept color takes the look
   matrix at `look` (i16[9]) times the gain and turn of the color
   (GRKIT_KEEP_COLOR_ADJUST); `gamma` and `scratch` are those of
   keep_color_sectors, and a `gamma` of 0 leaves the stage off. */
static __attribute__((unused)) void keep_color_apply(u32 record, u32 stored, u32 look, u32 gamma, u32 scratch) {
    static const u8 selective[] = GRKIT_KEEP_COLOR_SELECTIVE;
    static const int adjust[] = GRKIT_KEEP_COLOR_ADJUST;
    u32 slot = record + GRKIT_RECORD_MULTIAXIAL;
    u32 matrix = record + GRKIT_RECORD_COEFFICIENTS, keep = record + GRKIT_RECORD_KEEP_COLOR;
    u32 features = KEEP_WORD(record + GRKIT_RECORD_FEATURES), mono = KEEP_WORD(record + GRKIT_RECORD_MONOCHROME);
    if (stored >= GRKIT_KEEP_COLORS) stored = 0;
    KEEP_BYTE(record + GRKIT_RECORD_TONING) = (u8)stored;
    if (!stored) {
        u16 red = KEEP_HALF(keep), green = KEEP_HALF(keep + 2), blue = KEEP_HALF(keep + 4);
        /* Three stores a row: a loop over the nine would need a remainder. */
        for (u32 r = 0; r < 18; r += 6) {
            KEEP_HALF(matrix + r) = red;
            KEEP_HALF(matrix + r + 2) = green;
            KEEP_HALF(matrix + r + 4) = blue;
        }
        KEEP_WORD(record + GRKIT_RECORD_FEATURES) = features & ~(u32)(GRKIT_FEATURE_SELECTIVE | GRKIT_FEATURE_HUE);
        KEEP_WORD(record + GRKIT_RECORD_MONOCHROME) = mono | 1U;
        return;
    }
    /* The look matrix times the gain and turn of the color (Q12), Q13. */
    for (u32 r = 0; r < 3; ++r)
        for (u32 c = 0; c < 3; ++c) {
            int sum = 2048;
            for (u32 k = 0; k < 3; ++k)
                sum += adjust[(stored - 1) * 9 + r * 3 + k] * (short)KEEP_HALF(look + (k * 3 + c) * 2);
            sum >>= 12;
            if (sum > 32767) sum = 32767;
            if (sum < -32768) sum = -32768;
            KEEP_HALF(matrix + (r * 3 + c) * 2) = (u16)sum;
        }
    for (u32 i = 0; i < GRKIT_GRF_SELECTIVE_SIZE; ++i)
        KEEP_BYTE(record + GRKIT_RECORD_SELECTIVE + i) = selective[(stored - 1) * GRKIT_GRF_SELECTIVE_SIZE + i];
    /* The stage runs only with the set that INSTALL wrote. */
    features &= ~(u32)GRKIT_FEATURE_HUE;
    if (KEEP_WORD(slot) && gamma) {
        keep_color_sectors(record, selective + (stored - 1) * GRKIT_GRF_SELECTIVE_SIZE, gamma, scratch);
        features |= GRKIT_FEATURE_HUE;
    }
    KEEP_WORD(record + GRKIT_RECORD_FEATURES) = features | GRKIT_FEATURE_SELECTIVE;
    KEEP_WORD(record + GRKIT_RECORD_MONOCHROME) = mono & ~1U;
}
#endif
