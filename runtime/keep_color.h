#ifndef GRKIT_KEEP_COLOR_H
#define GRKIT_KEEP_COLOR_H
/* Keep Color of a monochrome effect (grkit_core::keep_color): the picture
   keeps one color, and the rest is black and white. The gray of a
   monochrome effect is the one row of its matrix. INSTALL writes that row
   to GRKIT_RECORD_KEEP_COLOR, and the look matrix of each look of Keep
   Color (GRKIT_KEEP_COLOR_LOOK_TYPES) to GRKIT_HOST_KEEP_LOOKS. A kept color
   puts the matrix of the look that Keep Color Base chooses in the record
   (runtime/manage.h: keep_look_matrix), clears bit 0 of
   GRKIT_RECORD_MONOCHROME, so the record renders color, and turns on
   selective color for the hue range of the color
   (GRKIT_KEEP_COLOR_SELECTIVE), which removes the chroma of the other hues
   from the recorded picture. The tone curves stay those of the effect. The
   camera's MultiAxial (hue sector) stage removes the chroma of the other hues
   before the tone curves, in the live view and in the picture, with the
   bounds and banks of the color (GRKIT_KEEP_COLOR_BOUNDS, _BANKS): bank 0
   keeps the color, bank 1 removes its chroma, and bank 2 half of it. So the
   live view and the review show the kept color, and selective color in the
   recorded picture then removes the faint chroma of grays that the stage
   keeps. The stored color is the byte of GRKIT_RECORD_TONING, which a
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

/* Store color `stored` (above GRKIT_KEEP_COLORS - 1 is Off) in the record of
   a monochrome effect, and give the record its matrix, its monochrome bit,
   and its selective color. A kept color takes the look matrix at `look`
   (i16[9]). */
static __attribute__((unused)) void keep_color_apply(u32 record, u32 stored, u32 look) {
    static const u8 selective[] = GRKIT_KEEP_COLOR_SELECTIVE;
    static const u16 bounds[] = GRKIT_KEEP_COLOR_BOUNDS;
    static const u8 banks[] = GRKIT_KEEP_COLOR_BANKS;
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
    for (u32 i = 0; i < 18; i += 2) KEEP_HALF(matrix + i) = KEEP_HALF(look + i);
    for (u32 i = 0; i < GRKIT_GRF_SELECTIVE_SIZE; ++i)
        KEEP_BYTE(record + GRKIT_RECORD_SELECTIVE + i) = selective[(stored - 1) * GRKIT_GRF_SELECTIVE_SIZE + i];
    for (u32 i = 0; i < 16; ++i) KEEP_HALF(slot + 0x20 + i * 2) = bounds[(stored - 1) * 16 + i];
    for (u32 i = 0; i < 20; ++i) KEEP_BYTE(slot + 0x40 + i) = banks[(stored - 1) * 20 + i];
    /* The stage runs only with the set that INSTALL wrote. */
    if (KEEP_WORD(slot)) features |= GRKIT_FEATURE_HUE;
    KEEP_WORD(record + GRKIT_RECORD_FEATURES) = features | GRKIT_FEATURE_SELECTIVE;
    KEEP_WORD(record + GRKIT_RECORD_MONOCHROME) = mono & ~1U;
}
#endif
