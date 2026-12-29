/* The pixel kernels of Softness (softness.c), in NEON on the camera and in C on the host
   and with SOFTNESS_SCALAR. Both give the same result. */
#ifndef SOFTNESS_KERNELS_H
#define SOFTNESS_KERNELS_H
#include "grkit.h"

#if defined(__arm__) && !defined(SOFTNESS_SCALAR)
#define SOFTNESS_NEON 1
#else
#define SOFTNESS_NEON 0
#endif

/* A sample of a smaller plane holds 4 times its level, and a sample of D
   (softness.c) 16 times its level. A gain is in 1/64, and below 1. */
#define GAIN_ONE 64U
/* The samples of a row of D that one block of an enlarging kernel takes: it
   makes two rows of 16 samples. The kernels read one block before and one
   block after them. */
#define BLOCK 8U

/* The three rows of D around two rows of the larger one: the
   row above, the row that covers both, and the row below. */
typedef struct {
    const u16 *above, *at, *below;
} SoftnessRows;

/* The sums of 2 x 2 samples of two luma rows: 32 samples of each row give 16
   sums, for each of `blocks`. */
void softness_halve_luma(const u8 *a, const u8 *b, u16 *out, u32 blocks);
/* The means of 2 x 2 samples of two rows: 16 samples give 8. */
void softness_halve(const u16 *a, const u16 *b, u16 *out, u32 blocks);
/* Two rows out[0] and out[1] of 16 samples for each block: the bilinear
   enlargement of `rows` plus `gain` times own[0] and own[1], in the scale
   of D. */
void softness_enlarge(const SoftnessRows *rows, const u16 *const own[2], u16 *const out[2], u32 gain, u32 blocks);
/* As softness_enlarge, for two luma rows in place. */
void softness_enlarge_luma(const SoftnessRows *rows, u8 *const luma[2], u32 gain, u32 blocks);
/* One luma sample of softness_enlarge_luma at column x of the upper (row 0)
   or the lower row. */
static inline u8 softness_luma(const SoftnessRows *rows, u32 row, u32 x, u32 level, u32 gain)
{
    const u16 *far = row ? rows->below : rows->above;
    s32 i = (s32)(x >> 1), side = x & 1U ? i + 1 : i - 1;
    u32 sum = 3U * (3U * rows->at[i] + far[i]) + 3U * rows->at[side] + far[side];
    u32 value = (sum + level * gain * 4U + 128U) >> 8;
    return (u8)(value > 255U ? 255U : value);
}
#endif
