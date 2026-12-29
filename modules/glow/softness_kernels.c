#include "softness_kernels.h"

#if SOFTNESS_NEON
/* The enlargement of one block. q0 to q2 hold the column sums 3 at + above of
   the last, this, and the next 8 samples, and q3 to q5 those with the row
   below. SOFTNESS_COLUMNS makes the next ones from r1 (above), r2 (at), and
   r3 (below). SOFTNESS_ACROSS makes 16 sums across in q12 and q13. */
__asm__(
    ".pushsection .text.softness_neon,\"ax\",%progbits\n"
    ".syntax unified\n"
    ".thumb\n"
    ".fpu neon\n"
    ".macro SOFTNESS_COLUMNS above, below\n"
    "    vld1.16 {q8}, [r1]!\n"
    "    vld1.16 {q9}, [r2]!\n"
    "    vld1.16 {q10}, [r3]!\n"
    "    vadd.i16 q11, q9, q9\n"
    "    vadd.i16 q9, q9, q11\n"
    "    vadd.i16 \\above, q9, q8\n"
    "    vadd.i16 \\below, q9, q10\n"
    ".endm\n"
    ".macro SOFTNESS_ACROSS last, this, next\n"
    "    vext.16 q12, \\last, \\this, #7\n"
    "    vext.16 q13, \\this, \\next, #1\n"
    "    vadd.i16 q14, \\this, \\this\n"
    "    vadd.i16 q14, q14, \\this\n"
    "    vadd.i16 q12, q12, q14\n"
    "    vadd.i16 q13, q13, q14\n"
    "    vzip.16 q12, q13\n"
    ".endm\n"
    ".macro SOFTNESS_START\n"
    "    ldm r0, {r1, r2, r3}\n"
    "    sub r1, r1, #16\n"
    "    sub r2, r2, #16\n"
    "    sub r3, r3, #16\n"
    "    SOFTNESS_COLUMNS q0, q3\n"
    "    SOFTNESS_COLUMNS q1, q4\n"
    ".endm\n"
    ".macro SOFTNESS_STEP\n"
    "    vmov q0, q1\n"
    "    vmov q1, q2\n"
    "    vmov q3, q4\n"
    "    vmov q4, q5\n"
    ".endm\n"
    /* softness_halve_luma(a, b, out, blocks) */
    ".p2align 2\n"
    ".global softness_halve_luma\n"
    ".type softness_halve_luma, %function\n"
    ".thumb_func\n"
    "softness_halve_luma:\n"
    "    cbz r3, 9f\n"
    "1:  vld1.8 {q0-q1}, [r0]!\n"
    "    vld1.8 {q2-q3}, [r1]!\n"
    "    pld [r0, #192]\n"
    "    pld [r1, #192]\n"
    "    vpaddl.u8 q8, q0\n"
    "    vpaddl.u8 q9, q1\n"
    "    vpadal.u8 q8, q2\n"
    "    vpadal.u8 q9, q3\n"
    "    subs r3, r3, #1\n"
    "    vst1.16 {q8-q9}, [r2]!\n"
    "    bne 1b\n"
    "9:  bx lr\n"
    ".size softness_halve_luma, .-softness_halve_luma\n"
    /* softness_halve(a, b, out, blocks) */
    ".p2align 2\n"
    ".global softness_halve\n"
    ".type softness_halve, %function\n"
    ".thumb_func\n"
    "softness_halve:\n"
    "    cbz r3, 9f\n"
    "1:  vld1.16 {q0-q1}, [r0]!\n"
    "    vld1.16 {q2-q3}, [r1]!\n"
    "    vadd.i16 q0, q0, q2\n"
    "    vadd.i16 q1, q1, q3\n"
    "    vpadd.i16 d0, d0, d1\n"
    "    vpadd.i16 d1, d2, d3\n"
    "    vrshr.u16 q0, q0, #2\n"
    "    subs r3, r3, #1\n"
    "    vst1.16 {q0}, [r2]!\n"
    "    bne 1b\n"
    "9:  bx lr\n"
    ".size softness_halve, .-softness_halve\n"
    /* softness_enlarge(rows, own, out, gain, blocks) */
    ".p2align 2\n"
    ".global softness_enlarge\n"
    ".type softness_enlarge, %function\n"
    ".thumb_func\n"
    "softness_enlarge:\n"
    "    push {r4, r5, r6, r7, r8, lr}\n"
    "    vpush {d8-d11}\n"
    "    ldr r8, [sp, #56]\n"
    "    cmp r8, #0\n"
    "    beq 9f\n"
    "    ldrd r4, r5, [r1]\n"
    "    ldrd r6, r7, [r2]\n"
    "    vdup.16 q15, r3\n"
    "    SOFTNESS_START\n"
    "1:  SOFTNESS_COLUMNS q2, q5\n"
    "    SOFTNESS_ACROSS q0, q1, q2\n"
    "    vld1.16 {q8-q9}, [r4]!\n"
    "    vmla.i16 q12, q8, q15\n"
    "    vmla.i16 q13, q9, q15\n"
    "    vrshr.u16 q12, q12, #4\n"
    "    vrshr.u16 q13, q13, #4\n"
    "    vst1.16 {q12-q13}, [r6]!\n"
    "    SOFTNESS_ACROSS q3, q4, q5\n"
    "    vld1.16 {q8-q9}, [r5]!\n"
    "    vmla.i16 q12, q8, q15\n"
    "    vmla.i16 q13, q9, q15\n"
    "    vrshr.u16 q12, q12, #4\n"
    "    vrshr.u16 q13, q13, #4\n"
    "    vst1.16 {q12-q13}, [r7]!\n"
    "    SOFTNESS_STEP\n"
    "    subs r8, r8, #1\n"
    "    bne 1b\n"
    "9:  vpop {d8-d11}\n"
    "    pop {r4, r5, r6, r7, r8, pc}\n"
    ".size softness_enlarge, .-softness_enlarge\n"
    /* softness_enlarge_luma(rows, luma, gain, blocks) */
    ".p2align 2\n"
    ".global softness_enlarge_luma\n"
    ".type softness_enlarge_luma, %function\n"
    ".thumb_func\n"
    "softness_enlarge_luma:\n"
    "    cmp r3, #0\n"
    "    beq 9f\n"
    "    push {r4, r5, r6, lr}\n"
    "    vpush {d8-d11}\n"
    "    mov r6, r3\n"
    "    ldrd r4, r5, [r1]\n"
    "    lsl r2, r2, #2\n"
    "    vdup.8 d31, r2\n"
    "    SOFTNESS_START\n"
    "1:  SOFTNESS_COLUMNS q2, q5\n"
    "    SOFTNESS_ACROSS q0, q1, q2\n"
    "    vld1.8 {q14}, [r4]\n"
    "    vmlal.u8 q12, d28, d31\n"
    "    vmlal.u8 q13, d29, d31\n"
    "    vqrshrn.u16 d28, q12, #8\n"
    "    vqrshrn.u16 d29, q13, #8\n"
    "    vst1.8 {q14}, [r4]!\n"
    "    SOFTNESS_ACROSS q3, q4, q5\n"
    "    vld1.8 {q14}, [r5]\n"
    "    vmlal.u8 q12, d28, d31\n"
    "    vmlal.u8 q13, d29, d31\n"
    "    vqrshrn.u16 d28, q12, #8\n"
    "    vqrshrn.u16 d29, q13, #8\n"
    "    vst1.8 {q14}, [r5]!\n"
    "    SOFTNESS_STEP\n"
    "    subs r6, r6, #1\n"
    "    bne 1b\n"
    "    vpop {d8-d11}\n"
    "    pop {r4, r5, r6, pc}\n"
    "9:  bx lr\n"
    ".size softness_enlarge_luma, .-softness_enlarge_luma\n"
    ".purgem SOFTNESS_COLUMNS\n"
    ".purgem SOFTNESS_ACROSS\n"
    ".purgem SOFTNESS_START\n"
    ".purgem SOFTNESS_STEP\n"
    ".popsection\n");
#else
void softness_halve_luma(const u8 *a, const u8 *b, u16 *out, u32 blocks)
{
    for (u32 i = 0; i < blocks * 16U; ++i) out[i] = (u16)(a[2U * i] + a[2U * i + 1U] + b[2U * i] + b[2U * i + 1U]);
}
void softness_halve(const u16 *a, const u16 *b, u16 *out, u32 blocks)
{
    for (u32 i = 0; i < blocks * 8U; ++i) out[i] = (u16)((a[2U * i] + a[2U * i + 1U] + b[2U * i] + b[2U * i + 1U] + 2U) >> 2);
}
void softness_enlarge(const SoftnessRows *rows, const u16 *const own[2], u16 *const out[2], u32 gain, u32 blocks)
{
    for (u32 row = 0; row < 2U; ++row) {
        const u16 *at = rows->at, *far = row ? rows->below : rows->above, *in = own[row];
        u16 *to = out[row];
        u32 last = 3U * at[-1] + far[-1], here = 3U * at[0] + far[0];
        for (u32 i = 0; i < blocks * BLOCK; ++i) {
            u32 next = 3U * at[i + 1U] + far[i + 1U];
            to[2U * i] = (u16)((3U * here + last + in[2U * i] * gain + 8U) >> 4);
            to[2U * i + 1U] = (u16)((3U * here + next + in[2U * i + 1U] * gain + 8U) >> 4);
            last = here;
            here = next;
        }
    }
}
void softness_enlarge_luma(const SoftnessRows *rows, u8 *const luma[2], u32 gain, u32 blocks)
{
    gain *= 4U;
    for (u32 row = 0; row < 2U; ++row) {
        const u16 *at = rows->at, *far = row ? rows->below : rows->above;
        u8 *to = luma[row];
        u32 last = 3U * at[-1] + far[-1], here = 3U * at[0] + far[0];
        for (u32 i = 0; i < blocks * BLOCK; ++i) {
            u32 next = 3U * at[i + 1U] + far[i + 1U];
            u32 even = (3U * here + last + to[2U * i] * gain + 128U) >> 8, odd = (3U * here + next + to[2U * i + 1U] * gain + 128U) >> 8;
            to[2U * i] = (u8)(even > 255U ? 255U : even);
            to[2U * i + 1U] = (u8)(odd > 255U ? 255U : odd);
            last = here;
            here = next;
        }
    }
}
#endif
