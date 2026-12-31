/* What the film grain (grain.c) and the dust (dust.c) of a picture share:
   the plane that they measure by, the seed, and the arithmetic. */
#ifndef PICTURE_SEED_H
#define PICTURE_SEED_H
#include "grkit.h"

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

/* The seed of what `kind` tells apart: each picture gets its own grain and its
   own marks, and the same picture the same. */
static u32 picture_seed(const PictureSet *set, u32 kind) { return set->seed ^ kind; }
#endif
