/* The host test of Dust & Scratches (grkit module test): the marks on flat
   pictures. */
#include <assert.h>
#include "grkit_module.h"

void dust_apply(PictureSet *set, u32 level);
void dust_draw(PictureSet *set, u32 level, u32 seed);

/* The planes for the dust: a 3:2 picture of one tone. */
#define DUST_WIDTH 1536U
#define DUST_HEIGHT 1024U
static PictureSet dust_picture(u32 half, u32 mono)
{
    PictureSet s = {0};
    Plane p = {GRKIT_TEST_PLANES, GRKIT_TEST_PLANES + DUST_WIDTH * DUST_HEIGHT, DUST_WIDTH, DUST_HEIGHT, DUST_WIDTH, half, 0, 0, DUST_WIDTH, DUST_HEIGHT};
    s.planes[0] = p;
    s.count = 1;
    s.mono = mono;
    s.scratch = grkit_test_scratch;
    for (u32 i = 0; i < DUST_WIDTH * DUST_HEIGHT; ++i) {
        GRKIT_BYTES(p.y + i)[0] = 100;
        GRKIT_BYTES(p.c + i)[0] = 90;
    }
    return s;
}
/* The changed bytes of the luma (0) or the chroma (1), and their hash. */
static u32 dust_changed(const PictureSet *s, u32 chroma, u32 *hash)
{
    u32 n = 0, h = 0, at = chroma ? s->planes[0].c : s->planes[0].y;
    for (u32 i = 0; i < DUST_WIDTH * DUST_HEIGHT; ++i) {
        u32 v = GRKIT_BYTES(at + i)[0];
        if (v != (chroma ? 90U : 100U)) {
            ++n;
            h = (h ^ i ^ v) * 0x01000193U;
        }
    }
    if (hash) *hash = h;
    return n;
}

int main(void)
{
    assert(SETTING_LEVEL == GRKIT_SETTING(0) && SETTING_ICON == GRKIT_SETTING(1));
    PictureSet s = dust_picture(0, 0);
    dust_draw(&s, 0, 1);
    dust_draw(&s, 4, 1);
    assert(!dust_changed(&s, 0, 0) && !dust_changed(&s, 1, 0));

    /* Each level has more marks than the one before, and all are sparse. */
    u32 total[4] = {0}, seen[8], again;
    for (u32 level = 1; level <= 3U; ++level) {
        for (u32 seed = 0; seed < 8U; ++seed) {
            s = dust_picture(0, 0);
            dust_draw(&s, level, seed);
            u32 n = dust_changed(&s, 0, &seen[seed]);
            assert(n < DUST_WIDTH * DUST_HEIGHT / 50U);
            total[level] += n;
            for (u32 k = 0; k < seed; ++k) assert(seen[k] != seen[seed]);
        }
        assert(total[level] > total[level - 1U] * 3U / 2U);
    }
    /* The same seed gives the same marks. */
    s = dust_picture(0, 0);
    dust_draw(&s, 3, 7);
    dust_changed(&s, 0, &again);
    assert(again == seen[7]);
    assert(dust_changed(&s, 1, 0));

    /* So does the same picture through the filter. */
    s = dust_picture(0, 0);
    dust_apply(&s, 2);
    dust_changed(&s, 0, &again);
    s = dust_picture(0, 0);
    dust_apply(&s, 2);
    dust_changed(&s, 0, &seen[0]);
    assert(again == seen[0]);

    /* A picture without a visible area stays as it is. */
    s = dust_picture(0, 0);
    s.planes[0].right = 0;
    dust_apply(&s, 3);
    s.count = 0;
    dust_apply(&s, 3);
    assert(!dust_changed(&s, 0, 0));

    /* A mono picture keeps its chroma. */
    s = dust_picture(0, 1);
    dust_draw(&s, 3, 7);
    assert(dust_changed(&s, 0, 0) && !dust_changed(&s, 1, 0));

    /* Only the visible area changes, also at odd edges and in 4:2:0. */
    for (u32 half = 0; half < 2U; ++half)
        for (u32 seed = 0; seed < 8U; ++seed) {
            s = dust_picture(half, 0);
            Plane *p = &s.planes[0];
            p->left = 101;
            p->top = 51;
            p->right = DUST_WIDTH - 99U;
            p->bottom = DUST_HEIGHT - 49U;
            dust_draw(&s, 3, seed);
            for (u32 y = 0; y < DUST_HEIGHT; ++y)
                for (u32 x = 0; x < DUST_WIDTH; ++x) {
                    if (x < 101U || x >= DUST_WIDTH - 99U || y < 51U || y >= DUST_HEIGHT - 49U)
                        assert(GRKIT_BYTES(p->y + y * DUST_WIDTH + x)[0] == 100);
                    u32 row = half ? 2U * y : y;
                    if ((x | 1U) < 101U || (x & ~1U) >= DUST_WIDTH - 99U || (row | half) < 51U || row >= DUST_HEIGHT - 49U)
                        assert(GRKIT_BYTES(p->c + y * DUST_WIDTH + x)[0] == 90);
                }
        }
    return 0;
}
