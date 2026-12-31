/* The Softness of Glow: the luma of a recorded picture with the resolution of
   film. The effect is a falling MTF. Each band of detail, from the finest one
   of about 2 samples to one of about 16, keeps a part of its contrast, and a
   finer band keeps less than a coarser one. So the picture loses the hard
   detail of a digital camera, but an edge keeps its place and its core, which
   a blur or a missed focus does not leave.

   The bands are those of a Laplacian pyramid: band k is plane k minus the
   enlarged plane k + 1, where a plane is half as wide and high as the one
   before it. With the gain g(k) of each band, the picture is

     g(0) plane 0 + enlarged(D(1)),
     D(k) = (g(k) - g(k - 1)) plane k + enlarged(D(k + 1)),
     D(BANDS) = (1 - g(BANDS - 1)) plane BANDS.

   No gain is smaller than the one before it, so each term is at least 0 and
   the weights have the sum 1: a flat area keeps its level.

   The picture has no second copy: the filter works in place from top to
   bottom and holds some rows of the smaller planes. A row of D(1) needs the
   planes further down, so plane 1 is made twice: to make the smaller planes,
   and again for D(1), from luma rows that still have their first values.

   Softness is the first filter of the module. The light of Bloom and Halation
   lies on the softer picture with its own edge, so the narrow rim of Halation
   stays, and both take their sources from the picture that the photo shows.
   The grain and the date come later (module.toml) and stay sharp. */
#include "grkit_module.h"
#include "softness_kernels.h"

#define BANDS 4U
/* The widest picture. */
#define MAX_WIDTH 6400U
/* Free samples on each side of a row for the kernels, and a whole block of
   the luma kernel at its end. */
#define PAD 8U
#define ROW(level) ((MAX_WIDTH >> (level)) + 32U + 2U * PAD)
/* The rows of D that the next level reads, and of plane 2 and 3 between the
   smaller planes and D. */
#define D_ROWS 4U
#define PLANE2_ROWS 16U
#define PLANE3_ROWS 4U

typedef struct {
    u16 d1[D_ROWS][ROW(1)], d2[D_ROWS][ROW(2)], d3[D_ROWS][ROW(3)], d4[D_ROWS][ROW(4)];
    u16 plane1[2][ROW(1)], plane2[PLANE2_ROWS][ROW(2)], plane3[PLANE3_ROWS][ROW(3)];
    u8 tail[2][64];
} Scratch;
_Static_assert(sizeof(Scratch) <= GRKIT_PLANE_SCRATCH, "The rows fit the scratch memory");

/* The gains of the bands of each strength in 1/64, the finest band first. */
static const u8 gains[3][BANDS] = {
    {35, 54, 61, 64},
    {18, 40, 56, 62},
    {12, 30, 49, 59},
};

typedef struct {
    Scratch *s;
    const Plane *p;
    u32 width[BANDS + 1U], height[BANDS + 1U];
    u32 weight[BANDS + 1U];
    /* The rows of D(k) and of plane 4 that are ready. */
    u32 ready[BANDS + 1U], fed;
} Softness;

static u32 at_most(u32 a, u32 b) { return a < b ? a : b; }

static u16 *d_row(const Softness *f, u32 level, u32 y)
{
    Scratch *s = f->s;
    u16 *row = level == 1U ? s->d1[y % D_ROWS] : level == 2U ? s->d2[y % D_ROWS] : level == 3U ? s->d3[y % D_ROWS] : s->d4[y % D_ROWS];
    return row + PAD;
}
static u16 *plane2(const Softness *f, u32 y) { return f->s->plane2[y % PLANE2_ROWS] + PAD; }
static u16 *plane3(const Softness *f, u32 y) { return f->s->plane3[y % PLANE3_ROWS] + PAD; }

/* The sample at each end of a row again outside it. */
static void pad_row(u16 *row, u32 width)
{
    row[-1] = row[0];
    row[width] = row[width - 1U];
}

/* The luma row y of the visible area, and the last row below it. */
static u8 *luma_row(const Softness *f, u32 y)
{
    const Plane *p = f->p;
    return (u8 *)GRKIT_BYTES(p->y + (p->top + at_most(y, f->height[0] - 1U)) * p->pitch + p->left);
}

/* Row y of plane 1 from two luma rows. */
static void make_plane1(const Softness *f, u32 y, u16 *out)
{
    const u8 *a = luma_row(f, 2U * y), *b = luma_row(f, 2U * y + 1U);
    u32 width = f->width[0], blocks = width >> 5;
    softness_halve_luma(a, b, out, blocks);
    for (u32 x = blocks << 5; x < width; x += 2U) {
        u32 next = at_most(x + 1U, width - 1U);
        out[x >> 1] = (u16)(a[x] + a[next] + b[x] + b[next]);
    }
    pad_row(out, f->width[1]);
}

/* A row of plane `level` (2 to 4) from two rows of the plane before it. */
static void halve_row(const Softness *f, u32 level, const u16 *a, const u16 *b, u16 *out)
{
    softness_halve(a, b, out, (f->width[level] + 7U) >> 3);
    pad_row(out, f->width[level]);
}

/* The next row of plane 4, with the rows of plane 2 and 3 for it, and its
   row of D(4). Rows after the last one repeat it. */
static void feed(Softness *f)
{
    u32 y = f->fed++;
    u16 *d = d_row(f, 4U, y);
    for (u32 i = 0; i < 2U; ++i) {
        u32 y3 = 2U * y + i;
        for (u32 j = 0; j < 2U; ++j) {
            u32 y2 = 2U * y3 + j;
            u16 *a = f->s->plane1[0] + PAD, *b = f->s->plane1[1] + PAD;
            make_plane1(f, at_most(2U * y2, f->height[1] - 1U), a);
            make_plane1(f, at_most(2U * y2 + 1U, f->height[1] - 1U), b);
            halve_row(f, 2U, a, b, plane2(f, y2));
        }
        halve_row(f, 3U, plane2(f, 2U * y3), plane2(f, 2U * y3 + 1U), plane3(f, y3));
    }
    halve_row(f, 4U, plane3(f, 2U * y), plane3(f, 2U * y + 1U), d);
    for (u32 x = 0; x < f->width[4] + 2U; ++x) d[(s32)x - 1] = (u16)((d[(s32)x - 1] * f->weight[4] + 8U) >> 4);
}

/* The rows of D(level) around row y: 0 above the first row and the last row
   below it give the row at the edge. */
static void rows_around(const Softness *f, u32 level, u32 y, SoftnessRows *rows)
{
    rows->above = d_row(f, level, y ? y - 1U : 0);
    rows->at = d_row(f, level, y);
    rows->below = d_row(f, level, at_most(y + 1U, f->height[level] - 1U));
}

/* Make row y of D(1) to D(4) ready, with each row that it needs. The levels
   go from D(4) to `level`, without a recursion: a level needs the row below
   half of its own row in the level after it. */
static void make_ready(Softness *f, u32 level, u32 y)
{
    u32 need[BANDS + 1U];
    need[level] = at_most(y, f->height[level] - 1U);
    for (u32 k = level; k < BANDS; ++k) need[k + 1U] = at_most((need[k] >> 1) + 1U, f->height[k + 1U] - 1U);
    while (f->fed <= need[BANDS]) feed(f);
    for (u32 k = BANDS - 1U; k >= level; --k) {
        while (f->ready[k] <= need[k]) {
            u32 row = f->ready[k];
            const u16 *own[2];
            u16 *out[2] = {d_row(f, k, row), d_row(f, k, row + 1U)};
            SoftnessRows rows;
            if (k == 1U) {
                own[0] = f->s->plane1[0] + PAD;
                own[1] = f->s->plane1[1] + PAD;
                make_plane1(f, row, f->s->plane1[0] + PAD);
                make_plane1(f, at_most(row + 1U, f->height[1] - 1U), f->s->plane1[1] + PAD);
            } else {
                own[0] = k == 2U ? plane2(f, row) : plane3(f, row);
                own[1] = k == 2U ? plane2(f, row + 1U) : plane3(f, row + 1U);
            }
            rows_around(f, k + 1U, row >> 1, &rows);
            softness_enlarge(&rows, own, out, f->weight[k], (f->width[k] + 15U) >> 4);
            pad_row(out[0], f->width[k]);
            pad_row(out[1], f->width[k]);
            f->ready[k] += 2U;
        }
    }
}

/* The softness of `gain` (BANDS gains) on the visible area of plane p. */
static void soften(const Plane *p, Scratch *s, const u8 *gain)
{
    Softness f;
    f.s = s;
    f.p = p;
    f.width[0] = p->right - p->left;
    f.height[0] = p->bottom - p->top;
    for (u32 k = 1; k <= BANDS; ++k) {
        f.width[k] = (f.width[k - 1U] + 1U) >> 1;
        f.height[k] = (f.height[k - 1U] + 1U) >> 1;
        f.weight[k] = (k < BANDS ? gain[k] : GAIN_ONE) - gain[k - 1U];
        f.ready[k] = 0;
    }
    f.fed = 0;
    u32 width = f.width[0], blocks = width >> 4;
    for (u32 y = 0; y < f.height[0]; y += 2U) {
        SoftnessRows rows;
        u8 *luma[2] = {luma_row(&f, y), y + 1U < f.height[0] ? luma_row(&f, y + 1U) : s->tail[0]};
        make_ready(&f, 1U, (y >> 1) + 1U);
        rows_around(&f, 1U, y >> 1, &rows);
        if (y + 1U < f.height[0]) softness_enlarge_luma(&rows, luma, gain[0], blocks);
        for (u32 row = 0; row < 2U && y + row < f.height[0]; ++row)
            for (u32 x = y + 1U < f.height[0] ? blocks << 4 : 0; x < width; ++x)
                luma[row][x] = softness_luma(&rows, row, x, luma[row][x], gain[0]);
    }
}

/* The softness on the picture of a preview, whose sample spans 2^k samples of
   the main picture: its band 0 is band k of the main picture. */
static void soften_preview(PictureSet *set, const Plane *main, const u8 *gain)
{
    const Plane *p = &set->planes[1];
    u8 bands[BANDS];
    u32 k = 0;
    if (p->right < p->left + 64U || p->bottom < p->top + 64U) return;
    while (p->width << (k + 1U) <= main->width) ++k;
    if (k >= BANDS) return;
    for (u32 i = 0; i < BANDS; ++i) bands[i] = i + k < BANDS ? gain[i + k] : GAIN_ONE;
    soften(p, (Scratch *)(void *)set->scratch, bands);
}

/* The filter of STRENGTH (1 to 3). The bands are those of the full size, so
   only the main picture changes: the screennail and the thumbnail are too
   small to show them. */
void softness_apply(PictureSet *set, u32 strength)
{
    if (!strength || strength > 3U || !set->count) return;
    const Plane *main = &set->planes[0];
    for (u32 i = 1; i < set->count; ++i)
        if (set->planes[i].width > main->width) main = &set->planes[i];
    if (main->right < main->left + 64U || main->bottom < main->top + 64U || main->right - main->left > MAX_WIDTH) return;
    if (set->preview) soften_preview(set, main, gains[strength - 1U]);
    else soften(main, (Scratch *)(void *)set->scratch, gains[strength - 1U]);
}
