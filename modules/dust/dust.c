/* Dust, hairs, and scratches: a plane filter that draws the marks of a film
   that nobody cleaned before its scan.

   The marks are not images. Each one is a path of points with a radius and
   an opacity, drawn as a chain of round segments with a soft edge:

   - a speck is one point, or a few that overlap, with an edge that a noise
     makes uneven;
   - lint is a short, curled fiber, and a hair a long one whose bend changes
     along its way, and which leaves the focus where it lifts off the film;
   - a scratch runs along the transport of the film, the long side of the
     sensor, wanders a little, and comes and goes along its way. Some come
     in groups, as one grain of sand makes them; some are short handling
     marks in any direction.

   Dust on a negative holds back the light of the print, so its marks are
   white. A few marks are dark and softer: dust that lay on the film in the
   camera. Most specks are small, few are large, and a part of them lies in
   clusters.

   The lengths are in units of 1/6000 of the long side of a 3:2 picture,
   about 6 um on 35 mm film, and follow the size of the visible area. Each
   plane of a picture, the screennail and the thumbnail too, gets the same
   marks at its own size. The filter touches only the pixels of the marks:
   it draws the coverage of a mark into a small tile, then blends the tile.
   All of it is in integers: Q6 for lengths, Q14 for directions, and 256 for
   an opacity of 1. */
#include "grkit_module.h"

/* splitmix32. */
static u32 mix(u32 *state)
{
    u32 z = *state += 0x9e3779b9U;
    z = (z ^ (z >> 16)) * 0x85ebca6bU;
    z = (z ^ (z >> 13)) * 0xc2b2ae35U;
    return z ^ (z >> 16);
}

/* The integer square root. */
static u32 root(u32 v)
{
    u32 r = 0, b = 1U << 30;
    while (b > v) b >>= 2;
    while (b) {
        if (v >= r + b) {
            v -= r + b;
            r = (r >> 1) + b;
        } else {
            r >>= 1;
        }
        b >>= 2;
    }
    return r;
}

/* The widest plane of the set, the main picture, or 0 without a visible
   area. */
static const Plane *main_plane(const PictureSet *set)
{
    const Plane *main = &set->planes[0];
    if (!set->count) return 0;
    for (u32 i = 1; i < set->count; ++i)
        if (set->planes[i].width > main->width) main = &set->planes[i];
    return main->right > main->left && main->bottom > main->top ? main : 0;
}

#define POINTS 128U
#define TILE 128
/* The most points of a speck; a fiber or a scratch has more. */
#define FLAKE 5U
/* 1.0 of a length. */
#define ONE 64

typedef struct {
    s32 x, y;    /* from the place of the mark */
    s32 r;       /* half the width */
    s32 opacity; /* 0 to 256 */
} Point;

typedef struct {
    Point points[POINTS];
    u32 count;
    s32 place_x, place_y; /* of the visible area, 0 to 65535 */
    s32 soft;             /* the width of the edge */
    s32 lift;             /* what the edge gains along the path */
    s32 rough;            /* the noise of the edge, 256 is the radius */
    s32 grit;             /* the noise of the opacity, 256 is all of it */
    s32 focus;            /* how much sharper the noise makes the edge */
    s32 target;           /* the luma of the mark */
    u32 noise;            /* the seed of the noise */
} Mark;

/* The part of a row of the tile that a mark can cover. */
typedef struct { s32 left, right; } Span;

typedef struct {
    Mark mark;
    Point path[POINTS]; /* the points in the pixels of a plane, Q6 */
    /* The coverage of a part of a mark. It is 0 between two parts. */
    u32 tile[TILE * TILE / 4];
    Span spans[TILE];
} Scratch;
_Static_assert(sizeof(Scratch) <= GRKIT_PLANE_SCRATCH, "The scratch holds the mark and its tile");

/* The marks of a level: how many of each kind a usual picture has, in
   quarters, the largest radius of a speck, and how many of 256 hairs may
   close to a ring. */
typedef struct {
    u16 specks, lint, hairs, scratches, scuffs, largest, rings;
} Level;
static const Level levels[3] = {
    {300, 40, 13, 4, 5, 180, 0},
    {1000, 124, 30, 12, 15, 240, 0},
    {2900, 340, 72, 38, 46, 320, 30},
};

/* A number from `low` to `high`; the range is below 65536. */
static s32 between(u32 *state, s32 low, s32 high)
{
    return low + (s32)((mix(state) >> 16) * (u32)(high - low + 1) >> 16);
}
/* As between, but most numbers are near `low`: a square, which `steep` more
   squares follow. */
static s32 mostly_low(u32 *state, s32 low, s32 high, u32 steep)
{
    u32 u = mix(state) >> 16;
    u = u * u >> 16;
    while (steep--) u = u * u >> 16;
    return low + (s32)(u * (u32)(high - low) >> 16);
}
static u32 chance(u32 *state, u32 of_256) { return (mix(state) >> 24) < of_256; }

static s32 magnitude(s32 v) { return v < 0 ? -v : v; }
static s32 least(s32 a, s32 b) { return a < b ? a : b; }
static s32 most(s32 a, s32 b) { return a > b ? a : b; }

/* ---- The marks ---- */

/* A direction of length 1 in Q14. */
typedef struct { s32 x, y; } Way;
static void normalize(Way *w)
{
    s32 length = (s32)root((u32)(w->x * w->x + w->y * w->y));
    if (length < 16) {
        w->x = 1 << 14;
        w->y = 0;
        return;
    }
    s32 over = (s32)divide(1U << 28, (u32)length);
    w->x = w->x * over >> 14;
    w->y = w->y * over >> 14;
}
static Way any_way(u32 *state)
{
    Way w;
    do {
        w.x = between(state, -16384, 16384);
        w.y = between(state, -16384, 16384);
    } while (w.x * w.x + w.y * w.y > 1 << 28 || w.x * w.x + w.y * w.y < 1 << 20);
    normalize(&w);
    return w;
}

/* How a fiber bends, in Q14 for each step: the bend starts at `bend`,
   changes by up to `change`, and returns to `bend`; at a kink, which
   `kinks` of 256 steps have, the fiber turns at once by up to `kink`. The
   fiber ends where its directions are more than `widest` apart, about in
   Q14 radians; 0 is no limit. */
typedef struct { s32 bend, change, kinks, kink, widest; } Bends;

/* A path of up to `count` points, `step` apart. The place of the mark is the
   middle of the path. */
static void walk(Mark *m, u32 *state, Way way, u32 count, s32 step, const Bends *b)
{
    s32 x = 0, y = 0, now = b->bend, turned_by = 0, low = 0, high = 0;
    for (u32 i = 0; i < count; ++i) {
        m->points[i].x = x;
        m->points[i].y = y;
        x += way.x * step >> 14;
        y += way.y * step >> 14;
        now += between(state, -b->change, b->change) + ((b->bend - now) >> 3);
        s32 turn = now;
        if (b->kinks && chance(state, (u32)b->kinks)) turn += between(state, -b->kink, b->kink);
        Way turned = {way.x - (way.y * turn >> 14), way.y + (way.x * turn >> 14)};
        normalize(&turned);
        way = turned;
        turned_by += turn;
        low = least(low, turned_by);
        high = most(high, turned_by);
        if (b->widest && high - low > b->widest && i >= 2U * FLAKE) count = i + 1U;
    }
    m->count = count;
    s32 mx = m->points[count >> 1].x, my = m->points[count >> 1].y;
    for (u32 i = 0; i < count; ++i) {
        m->points[i].x -= mx;
        m->points[i].y -= my;
    }
}

/* The width and the opacity of a fiber. Both go slowly to a new value, which
   changes after a different number of points each time, so that no rhythm
   shows. The ends are thinner. */
static void fiber(Mark *m, u32 *state, s32 r, s32 opacity)
{
    s32 wide = between(state, 190, 280), dense = between(state, 150, 256), to_wide = wide, to_dense = dense;
    u32 left = 0;
    for (u32 i = 0; i < m->count; ++i) {
        s32 end = (s32)(i < m->count - 1U - i ? i : m->count - 1U - i);
        if (!left--) {
            left = (u32)between(state, 3, 16);
            to_wide = between(state, 180, 290);
            to_dense = between(state, 85, 300);
        }
        wide += (to_wide - wide) >> 2;
        dense += (to_dense - dense) >> 2;
        m->points[i].r = (r * wide >> 8) * (end < 3 ? 150 + 35 * end : 256) >> 8;
        m->points[i].opacity = opacity * least(dense, 256) >> 8;
    }
    m->rough = 50;
    m->grit = 60;
    m->focus = 200;
}

/* One grain of dust, or a flake: a few points that overlap. A flake is
   thin at its edge and uneven inside. */
static void speck(Mark *m, u32 *state, s32 largest)
{
    s32 r = mostly_low(state, 70, largest, 2), opacity = between(state, 170, 256);
    Way way = any_way(state);
    m->count = r > 90 ? (u32)between(state, 2, 5) : 1U + chance(state, 110);
    s32 x = 0, y = 0, stretch = between(state, 1, 5);
    for (u32 i = 0; i < m->count; ++i) {
        Way side = any_way(state);
        m->points[i].x = x;
        m->points[i].y = y;
        m->points[i].r = r * between(state, 90, 270) >> 8;
        m->points[i].opacity = opacity * between(state, 150, 256) >> 8;
        x += ((way.x * stretch + side.x * 3) * 51 >> 8) * r >> 14;
        y += ((way.y * stretch + side.y * 3) * 51 >> 8) * r >> 14;
    }
    m->soft += r * between(state, 40, 200) >> 8;
    m->rough = 190;
    m->grit = r > 90 ? 150 : 60;
    m->focus = 420;
}

static void lint(Mark *m, u32 *state)
{
    Bends b = {between(state, -2600, 2600), between(state, 500, 2600), 30, 11000, 0};
    walk(m, state, any_way(state), (u32)mostly_low(state, 6, 30, 0), between(state, 160, 320), &b);
    fiber(m, state, between(state, 48, 110), between(state, 160, 256));
}

static void hair(Mark *m, u32 *state, u32 rings)
{
    /* Straight and stiff, wavy, or curled. */
    u32 style = mix(state) >> 30;
    Bends b = {between(state, -260, 260), 200, 5, 5000, 0};
    if (style) {
        b.change = between(state, 380, 900);
        b.kinks = 12;
    }
    if (style == 3U) {
        /* The bend changes much. A ring draws the eye more than any other
           mark, so nearly each hair ends after a turn of about 140 degrees. */
        b.bend = between(state, 0, 1) ? between(state, 500, 1500) : between(state, -1500, -500);
        b.change = between(state, 900, 1700);
    }
    if (!chance(state, rings)) b.widest = 40000;
    walk(m, state, any_way(state), (u32)mostly_low(state, 14, 96, 0), between(state, 380, 620), &b);
    fiber(m, state, between(state, 76, 156), between(state, 190, 256));
    /* One end lifts off the film. */
    m->lift = chance(state, 150) ? between(state, 60, 260) : 0;
}

/* The opacity of a scratch: it comes and goes, and fades at its ends. */
static void worn(Mark *m, u32 *state, s32 r, s32 opacity, u32 gaps)
{
    s32 now = 0, target = opacity;
    u32 left = 4;
    for (u32 i = 0; i < m->count; ++i) {
        if (!left--) {
            left = (u32)between(state, 2, 11);
            target = chance(state, gaps) ? 0 : opacity * between(state, 80, 256) >> 8;
        }
        if (i + 4U >= m->count) target = 0;
        now += (target - now) >> 1;
        m->points[i].opacity = now;
        m->points[i].r = r * between(state, 150, 320) >> 8;
        m->points[i].y += between(state, -20, 20);
    }
    m->grit = 150;
}

static void scratch(Mark *m, u32 *state)
{
    Way way = {1 << 14, between(state, -260, 260)};
    normalize(&way);
    Bends b = {0, 26, 0, 0, 0};
    walk(m, state, way, (u32)mostly_low(state, 26, 127, 0), 20 * ONE, &b);
    worn(m, state, between(state, 28, 62), between(state, 120, 256), 64);
}

static void scuff(Mark *m, u32 *state)
{
    Way way = {1 << 14, between(state, -5200, 5200)};
    if (chance(state, 60)) way = any_way(state);
    normalize(&way);
    Bends b = {between(state, -90, 90), 60, 0, 0, 0};
    walk(m, state, way, (u32)mostly_low(state, 9, 44, 0), 7 * ONE, &b);
    worn(m, state, between(state, 26, 54), between(state, 110, 250), 40);
}

/* ---- The drawing ---- */

/* A smooth noise of about 0 to 255, whose cells are 256 wide, and the
   corners of its last cell: the next sample is mostly in the same one. */
typedef struct { s32 cx, cy, value[4]; u32 seed; } Noise;
static s32 noise_at(Noise *n, s32 x, s32 y)
{
    s32 fx = x & 255, fy = y & 255, *value = n->value;
    if (x >> 8 != n->cx || y >> 8 != n->cy) {
        n->cx = x >> 8;
        n->cy = y >> 8;
        for (u32 i = 0; i < 4U; ++i) {
            u32 h = n->seed ^ (u32)(n->cx + (s32)(i & 1U)) * 0x9e3779b1U ^ (u32)(n->cy + (s32)(i >> 1)) * 0x85ebca77U;
            h = (h ^ h >> 15) * 0x2c1b3c6dU;
            value[i] = (s32)(h >> 24);
        }
    }
    s32 top = value[0] * (256 - fx) + value[1] * fx, bottom = value[2] * (256 - fx) + value[3] * fx;
    return (top * (256 - fy) + bottom * fy) >> 16;
}

/* An edge: 0 to 256 as t goes from -1/2 to 1/2 of the width of the edge;
   `k` is 65536 over that width. */
static s32 edge(s32 t, s32 k)
{
    s32 c = 128 + (t * k >> 8);
    if (c <= 0) return 0;
    if (c >= 256) return 256;
    return c * c * (768 - 2 * c) >> 16;
}

typedef struct { s32 left, top, right, bottom; } Box;

static void box_of(Box *b, const Point *p, u32 count, s32 margin)
{
    Box out = {p->x - p->r, p->y - p->r, p->x + p->r, p->y + p->r};
    for (u32 i = 1; i < count; ++i) {
        out.left = least(out.left, p[i].x - p[i].r);
        out.top = least(out.top, p[i].y - p[i].r);
        out.right = most(out.right, p[i].x + p[i].r);
        out.bottom = most(out.bottom, p[i].y + p[i].r);
    }
    b->left = (out.left - margin) >> 6;
    b->top = (out.top - margin) >> 6;
    b->right = ((out.right + margin) >> 6) + 1;
    b->bottom = ((out.bottom + margin) >> 6) + 1;
}

/* Draw the segment from a to b into the tile of `box`: the larger of what is
   there and its own opacity. `cell` is 65536 over the cell of the noise.
   The spans of its rows grow by what the segment touches. */
static void segment(u8 *tile, Span *spans, const Box *box, const Point *a, const Point *b, s32 soft, const Mark *m, const Point *origin, s32 cell)
{
    Point ends[2] = {*a, *b};
    Box own;
    /* The noise moves the edge out by up to `rough`. */
    s32 grow = most(a->r, b->r) * m->rough >> 8;
    box_of(&own, ends, 2, (soft >> 1) + grow);
    s32 left = most(own.left, box->left), right = least(own.right, box->right);
    s32 top = most(own.top, box->top), bottom = least(own.bottom, box->bottom);
    if (left >= right || top >= bottom || (!a->opacity && !b->opacity)) return;
    Noise coarse = {1 << 30, 0, {0}, m->noise}, fine = {1 << 30, 0, {0}, ~m->noise};
    s32 dx = b->x - a->x, dy = b->y - a->y;
    s32 length = (s32)root((u32)(dx * dx + dy * dy)), ux = 0, uy = 0, widen = 0, fade = 0;
    if (length) {
        s32 inverse = (s32)divide(1U << 20, (u32)length);
        ux = dx * inverse >> 6;
        uy = dy * inverse >> 6;
        widen = (b->r - a->r) * inverse >> 8;
        fade = (b->opacity - a->opacity) * inverse >> 8;
    }
    s32 k = (s32)divide(65536U, (u32)soft), sharp = k;
    /* A steep segment covers a short span of each row: `lean` is its x over
       y, and `reach` the half of the span, both in Q8 and Q6. */
    s32 lean = 0, reach = 0;
    if (magnitude(uy) > 3000) {
        s32 steep = (s32)divide(1U << 22, (u32)magnitude(uy));
        lean = (uy < 0 ? -ux : ux) * steep >> 14;
        reach = ((most(a->r, b->r) + grow + (soft >> 1)) * steep >> 8) + (ONE >> 1) + 4;
    }
    for (s32 y = top; y < bottom; ++y) {
        u8 *row = tile + y * TILE;
        s32 from = left, to = right;
        if (reach) {
            s32 middle = a->x + ((y * ONE + (ONE >> 1) - a->y) * lean >> 8);
            from = most(from, (middle - reach) >> 6);
            to = least(to, (middle + reach) >> 6);
        }
        if (from >= to) continue;
        spans[y].left = least(spans[y].left, from);
        spans[y].right = most(spans[y].right, to);
        for (s32 x = from; x < to; ++x) {
            s32 px = x * ONE + (ONE >> 1) - a->x, py = y * ONE + (ONE >> 1) - a->y;
            s32 along = (px * ux + py * uy) >> 14, off = magnitude((px * uy - py * ux) >> 14);
            s32 over = along < 0 ? -along : along > length ? along - length : 0;
            s32 at = along < 0 ? 0 : least(along, length);
            if (!length) {
                over = magnitude(px);
                off = magnitude(py);
            }
            if (over) {
                s32 big = most(over, off), small = least(over, off);
                off = most(big, (big * 15 >> 4) + (small * 15 >> 5));
            }
            s32 r = a->r + (widen * at >> 12);
            if (off >= r + (r * m->rough >> 8) + (soft >> 1)) continue;
            s32 n = 128;
            if (m->rough) {
                s32 nx = ((px + a->x - origin->x) >> 2) * cell >> 6, ny = ((py + a->y - origin->y) >> 2) * cell >> 6;
                n = noise_at(&coarse, nx, ny);
                r = most(r + ((n - 128) * (r * m->rough >> 8) >> 7), 1);
                sharp = k + (k * (n * m->focus >> 8) >> 8);
                if (m->count <= FLAKE) {
                    n = (n + noise_at(&fine, nx * 5 >> 1, ny * 5 >> 1)) >> 1;
                    n = least(most((n - 64) * 2, 0), 255);
                }
            } else if (m->grit) {
                n = noise_at(&coarse, (px + a->x - origin->x) >> 1, 0);
            }
            s32 c = edge(r - off, sharp) - edge(-r - off, sharp);
            c = c * (a->opacity + (fade * at >> 12)) >> 8;
            /* The density of the mark is not even either. */
            c = c * (256 - ((255 - n) * m->grit >> 8)) >> 8;
            if (c > 255) c = 255;
            if (c > row[x]) row[x] = (u8)c;
        }
    }
}

/* Blend the spans of the tile `b` into a plane, and clear them. The left and
   the top of the tile are even. `tile` is the address that (0, 0) of the
   plane would have, and `spans` that of its row 0. */
static void blend(const Plane *p, u8 *tile, const Span *spans, const Box *b, s32 target, u32 mono)
{
    s32 rows = p->half ? 2 : 1;
    for (s32 y = b->top; y < b->bottom; y += rows) {
        u8 *chroma = (u8 *)GRKIT_BYTES(p->c + ((u32)y >> (p->half ? 1 : 0)) * p->pitch);
        s32 left = spans[y].left, right = spans[y].right;
        if (rows == 2 && y + 1 < b->bottom) {
            left = least(left, spans[y + 1].left);
            right = most(right, spans[y + 1].right);
        }
        for (s32 x = b->left + ((left - b->left) & ~3); x < right; x += 4) {
            u32 *words[2], any = 0;
            for (s32 k = 0; k < rows; ++k) {
                words[k] = (u32 *)(void *)(tile + (y + k) * TILE + x);
                any |= *words[k];
            }
            if (!any) continue;
            s32 cover[2] = {0, 0};
            for (s32 k = 0; k < rows; ++k) {
                if (!*words[k]) continue;
                u8 *part = (u8 *)words[k], *luma = (u8 *)GRKIT_BYTES(p->y + (u32)(y + k) * p->pitch);
                for (s32 i = 0; i < 4; ++i) {
                    if (!part[i]) continue;
                    luma[x + i] = (u8)(luma[x + i] + (((target - luma[x + i]) * part[i] + 128) >> 8));
                    cover[i >> 1] += part[i];
                }
                *words[k] = 0;
            }
            if (mono) continue;
            for (s32 i = 0; i < 4; ++i) {
                s32 c = cover[i >> 1] >> rows;
                if (c) chroma[x + i] = (u8)(chroma[x + i] + (((128 - chroma[x + i]) * c + 128) >> 8));
            }
        }
    }
}

/* Draw the mark into a plane. `scale` is the pixels of a unit, in Q12. */
static void draw(const Plane *p, Scratch *s, s32 scale, u32 mono)
{
    const Mark *m = &s->mark;
    Point origin = {0, 0, 0, 0};
    origin.x = (s32)(p->left * ONE + ((p->right - p->left) * (u32)m->place_x >> 10));
    origin.y = (s32)(p->top * ONE + ((p->bottom - p->top) * (u32)m->place_y >> 10));
    s32 largest = 1;
    for (u32 i = 0; i < m->count; ++i) {
        s->path[i].x = origin.x + (m->points[i].x * scale >> 12);
        s->path[i].y = origin.y + (m->points[i].y * scale >> 12);
        s->path[i].r = most(m->points[i].r * scale >> 12, 1);
        s->path[i].opacity = m->points[i].opacity;
        largest = most(largest, s->path[i].r);
    }
    s32 widest = most((m->soft + m->lift) * scale >> 12, ONE), sharpest = most(m->soft * scale >> 12, ONE);
    /* A speck smaller than a pixel covers a part of it in each direction. */
    if (m->count <= FLAKE && 2 * largest < sharpest)
        for (u32 i = 0; i < m->count; ++i) s->path[i].opacity = s->path[i].opacity * 2 * largest >> 6;
    Box all, visible = {(s32)p->left, (s32)p->top, (s32)p->right, (s32)p->bottom};
    box_of(&all, s->path, m->count, (widest >> 1) + (largest * m->rough >> 8));
    all.left = most(all.left, visible.left) & ~1;
    all.top = most(all.top, visible.top) & ~1;
    all.right = least(all.right, visible.right);
    all.bottom = least(all.bottom, visible.bottom);
    /* The noise of a fiber is long against its width: a short one would show
       as beads on a string. */
    s32 cell = (s32)divide(65536U, (u32)(m->count > FLAKE ? most(14 * largest, 10 * ONE) : most(largest, ONE))), segments = m->count > 1U ? (s32)m->count - 1 : 1;
    s32 more = (s32)divide((u32)(widest - sharpest) * 16U, (u32)segments);
    for (s32 top = all.top; top < all.bottom; top += TILE)
        for (s32 left = all.left; left < all.right; left += TILE) {
            Box b = {left, top, least(left + TILE, all.right), least(top + TILE, all.bottom)};
            /* The even left and top of the tile can lie outside the visible
               area, and a segment draws inside it only. */
            Box inside = {most(left, visible.left), most(top, visible.top), b.right, b.bottom};
            u8 *tile = (u8 *)s->tile - top * TILE - left;
            Span *spans = s->spans - top;
            for (s32 y = b.top; y < b.bottom; ++y) {
                spans[y].left = b.right;
                spans[y].right = b.left;
            }
            for (s32 i = 0; i < segments; ++i) {
                const Point *from = &s->path[i], *to = m->count > 1U ? from + 1 : from;
                segment(tile, spans, &inside, from, to, sharpest + (more * i >> 4), m, &origin, cell);
            }
            blend(p, tile, spans, &b, m->target, mono);
        }
}

/* The marks of one kind and their number, from a number in quarters: more in
   some pictures than in others. */
static u32 number(u32 *state, u32 quarters, u32 busy)
{
    u32 n = quarters * busy >> 8;
    return (n + (mix(state) >> 30)) >> 2;
}

static void marks(const Plane *p, Scratch *s, const Level *level, u32 seed, u32 mono)
{
    u32 state = seed, busy = (u32)between(&state, 190, 380), counts[5];
    s32 scale = (s32)divide((p->right - p->left + p->bottom - p->top) << 12, 10000U);
    s32 cluster_x[4], cluster_y[4];
    for (u32 i = 0; i < 4U; ++i) {
        cluster_x[i] = between(&state, 0, 65535);
        cluster_y[i] = between(&state, 0, 65535);
    }
    counts[0] = number(&state, level->specks, busy);
    counts[1] = number(&state, level->lint, busy);
    counts[2] = number(&state, level->hairs, busy);
    counts[3] = number(&state, level->scratches, busy);
    counts[4] = number(&state, level->scuffs, busy);
    Mark *m = &s->mark;
    for (u32 kind = 0; kind < 5U; ++kind)
        for (u32 i = 0; i < counts[kind]; ++i) {
            /* The marks before and after keep their numbers when the draws
               of a kind change. */
            u32 own = mix(&state), dark = chance(&own, kind ? 20 : 34);
            m->lift = 0;
            m->rough = 0;
            m->focus = 0;
            m->noise = mix(&own);
            m->soft = between(&own, 80, 144);
            m->target = between(&own, 238, 254);
            m->place_x = between(&own, 0, 65535);
            m->place_y = between(&own, 0, 65535);
            if (kind < 2U && chance(&own, 90)) {
                u32 c = mix(&own) >> 30;
                m->place_x = cluster_x[c] + between(&own, -4200, 4200) + between(&own, -4200, 4200);
                m->place_y = cluster_y[c] + between(&own, -6300, 6300) + between(&own, -6300, 6300);
                if (m->place_x < 0 || m->place_x > 65535 || m->place_y < 0 || m->place_y > 65535) continue;
            }
            u32 together = 1;
            if (kind == 0) speck(m, &own, dark ? least(level->largest, 170) : level->largest);
            else if (kind == 1) lint(m, &own);
            else if (kind == 2) hair(m, &own, level->rings);
            else if (kind == 3) scratch(m, &own);
            else scuff(m, &own);
            if (kind >= 3U) {
                m->soft = between(&own, 60, 84);
                if (chance(&own, 80)) together = (u32)between(&own, 2, 4);
            }
            if (dark) {
                m->target = between(&own, 20, 60);
                m->soft += between(&own, 60, 190);
                for (u32 k = 0; k < m->count; ++k) m->points[k].opacity = m->points[k].opacity * 3 >> 2;
            }
            while (together--) {
                draw(p, s, scale, mono);
                if (!together) break;
                /* The next scratch of a group: the same way, but its own
                   start, slope, wear, and strength. */
                s32 slope = between(&own, -90, 90);
                for (u32 k = 0; k < m->count; ++k) m->points[k].y += m->points[k].x * slope >> 14;
                worn(m, &own, between(&own, 22, 50), between(&own, 60, 220), 90);
                m->noise = mix(&own);
                m->place_x = least(most(m->place_x + between(&own, -6500, 6500), 0), 65535);
                m->place_y = least(most(m->place_y + mostly_low(&own, 30, 520, 0) * (chance(&own, 128) ? 1 : -1), 0), 65535);
            }
        }
}

/* The marks of `level` 1 to 3 on each plane of the set. */
void dust_draw(PictureSet *set, u32 level, u32 seed)
{
    if (!level || level > 3U) return;
    Scratch *s = (Scratch *)(void *)set->scratch;
    for (u32 i = 0; i < TILE * TILE / 4U; ++i) ((volatile u32 *)s->tile)[i] = 0;
    for (u32 i = set->preview; i < set->count; ++i) {
        const Plane *p = &set->planes[i];
        if (p->right <= p->left || p->bottom <= p->top) continue;
        marks(p, s, &levels[level - 1U], seed, set->mono);
    }
}

/* The filter of DUST.LEVEL. */
void dust_apply(PictureSet *set, u32 level)
{
    if (main_plane(set)) dust_draw(set, level, set->seed ^ 0x3c6ef372U);
}
