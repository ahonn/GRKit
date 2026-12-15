#ifndef GRKIT_RECIPE_CARD_H
#define GRKIT_RECIPE_CARD_H
/* The tile of a recipe in ADJ: the stacked cards of the Recipes module and,
   below them, the abbreviation of the name of the recipe, so that the rows
   of recipes on the same look differ (docs/icon-guidelines.md: a symbol
   with a caption). The name is the one that the person gave, else the
   automatic name in English.

   The abbreviation follows runtime/recipe_abbreviation.h.

   The tile of recipe e has the icon ID GRKIT_ICON_RECIPE(e). The installer
   keeps the tile without a caption (grkit_core::artwork::
   recipe_card_pixels) in the host slot GRKIT_ICON_SLOT_RECIPE_TILE and in
   the RECIPE_CARD_SLOTS host slots of GRKIT_ICON_SLOT_RECIPE_CARDS, which
   the core writes: when
   the camera draws the icon of a recipe, the core finds the slot with its
   abbreviation, or writes the abbreviation into the next slot in turn
   (runtime/services.h: SERVICES_CARDS). A list shows fewer rows than the
   slots, so the slots of the rows on screen stay as they are while the
   camera draws them. The caption glyphs come from the label table
   (GRKIT_CAPTION_FIRST): their pixels are the coverage of the text, which
   blends GRKIT_CAPTION_INK over the fill of the tile.

   The includer defines u8, u16, u32, HALF, and WORD, and includes
   runtime/services.h, runtime/recipes.h, and runtime/recipe_page.h. */
#include "recipe_abbreviation.h"
/* The pixels of a tile and the label table at their camera addresses; a
   host test maps them. */
#ifndef CARD_MAP
#define CARD_MAP(address) ((volatile u32 *)(address))
#endif
_Static_assert(GRKIT_ICON_SLOT_RECIPE_CARDS==GRKIT_ICON_SLOT_RECIPE_TILE+1U,
               "the tiles of recipes are written from the tile without a caption before them");

/* The abbreviation of recipe e: of the name that the person gave, else of
   the automatic name in English. */
static __attribute__((noinline)) u32 recipe_card_key(volatile u32 *h,u32 e) {
    u16 name[RECIPE_UNITS];
    u32 n=recipe_name_length(h,e), i;
    if(n) {
        for(i=0;i<n && i+1U<RECIPE_UNITS;++i) name[i]=(u16)recipe_name_char(h,e,i);
        name[i]=0;
    }
    else recipe_append_automatic(h,(volatile u16 *)name,0,e,1);
    return recipe_abbreviation(name,RECIPE_UNITS);
}
/* A field of the label table, little-endian. */
static u32 card_field(const volatile u8 *table,u32 at,u32 bytes) {
    u32 value=0, i;
    for(i=0;i<bytes;++i) value|=(u32)table[at+i]<<(8U*i);
    return value;
}
/* The caption glyph of character c, or 0 for a character without one. */
static u32 card_glyph(u32 c) {
    static const char characters[]=GRKIT_CAPTION_CHARACTERS;
    u32 i;
    for(i=0;characters[i];++i) if((u32)(u8)characters[i]==c) return GRKIT_CAPTION_FIRST+i;
    return 0;
}
/* Write caption `key` centered on the tile at the pixels `to`, with the
   top row of its glyphs at row `top`, without the characters that pass the
   inside of the frame. */
static void card_caption(volatile u32 *h,volatile u32 *to,u32 key,u32 top) {
    const volatile u8 *table=(const volatile u8 *)CARD_MAP(GRKIT_LABELS(h)), *at;
    u32 glyph[RECIPE_CARD_UNITS], n=0, width=0, i, k, x, y, w, rows, spans, first, length, gray;
    for(k=0;k<RECIPE_CARD_UNITS;++k) {
        u32 g=card_glyph(key>>(8U*k)&0xffU);
        if(!g) continue;
        w=card_field(table,g*8U,2);
        if(width+w>36U) break;
        glyph[n++]=g;
        width+=w;
    }
    x=20U-width/2U;
    for(k=0;k<n;++k) {
        w=card_field(table,glyph[k]*8U,2);
        rows=card_field(table,glyph[k]*8U+2U,2);
        at=table+card_field(table,glyph[k]*8U+4U,4);
        for(y=0;y<rows;++y) {
            spans=*at++;
            while(spans--) {
                first=card_field(at,0,2); length=card_field(at,2,2); at+=4;
                for(i=0;i<length;++i) {
                    /* (ink - fill) * coverage / 255, rounded, without a division. */
                    gray=GRKIT_TILE_FILL+(((GRKIT_CAPTION_INK-GRKIT_TILE_FILL)*at[i]*257U+32768U)>>16);
                    to[(top+y)*40U+x+first+i]=0xff000000U|gray*0x010101U;
                }
                at+=length;
            }
        }
        x+=w;
    }
}
/* Write the tile of abbreviation `key` at the pixels `to`: the base tile,
   then the caption. */
static void recipe_card_write(volatile u32 *h,volatile u32 *to,const volatile u32 *from,u32 key) {
    u32 i;
    for(i=0;i<40U*40U;++i) to[i]=from[i];
    card_caption(h,to,key,GRKIT_CAPTION_TOP);
}
/* The pixels of card slot k. */
static volatile u32 *card_pixels(volatile u32 *h,u32 k) {
    return CARD_MAP(GRKIT_HOST_ICON(h,GRKIT_ICON_SLOT_RECIPE_CARDS+k)+GRKIT_ICON_STRIDE-GRKIT_GRF_ICON_SIZE);
}
/* The descriptor of the tile of recipe e, or 0. */
static u32 recipe_card_address(volatile u32 *h,u32 e) {
    volatile u32 *cards;
    u32 grkit=h[GRKIT_HOST_GRKIT_ICON/4], key, k, slot, next;
    if(!grkit || !h[GRKIT_HOST_SERVICES/4] || e>=GRKIT_RECIPE_SLOTS || !(recipe_words(h,e)[0]&RECIPE_USED)) return 0;
    cards=services_word(h,SERVICES_CARDS);
    key=recipe_card_key(h,e);
    for(k=0;k<RECIPE_CARD_SLOTS;++k)
        if(cards[CARD_KEYS/4+k]==key) return GRKIT_HOST_ICON(h,GRKIT_ICON_SLOT_RECIPE_CARDS+k);
    next=cards[CARD_NEXT/4];
    slot=next<RECIPE_CARD_SLOTS ? next : 0;
    cards[CARD_NEXT/4]=slot+1U<RECIPE_CARD_SLOTS ? slot+1U : 0;
    cards[CARD_KEYS/4+slot]=key;
    recipe_card_write(h,card_pixels(h,slot),
                      CARD_MAP(GRKIT_HOST_ICON(h,GRKIT_ICON_SLOT_RECIPE_TILE)+GRKIT_ICON_STRIDE-GRKIT_GRF_ICON_SIZE),key);
    return GRKIT_HOST_ICON(h,GRKIT_ICON_SLOT_RECIPE_CARDS+slot);
}
/* The tile of a value of a settings row in the GRKit list of a RAW
   development (runtime/menu.c: develop_tiles): the gray frame of a list
   tile with abbreviation `key` (GrkitPage.row_abbreviations) at its middle,
   as the text tiles of Date have their text. The list writes the tile of
   its row k to card slot k when it opens, and its rows show the IDs of the
   slots, so no draw writes a tile. ADJ, whose rows show the recipe tiles,
   never shows with the list. The key of such a slot has CARD_VALUE, which
   no abbreviation of a recipe has (an abbreviation holds ASCII only), so a
   recipe writes its own tile again. */
#define CARD_VALUE 0x80000000U
#define CARD_VALUE_TOP 15U
static u32 card_value_id(volatile u32 *h,u32 k,u32 key) {
    volatile u32 *cards, *to;
    u32 x, y, edge;
    if(!h[GRKIT_HOST_GRKIT_ICON/4] || !h[GRKIT_HOST_SERVICES/4] || k>=RECIPE_CARD_SLOTS || !key) return 0;
    cards=services_word(h,SERVICES_CARDS);
    if(cards[CARD_KEYS/4+k]!=(key|CARD_VALUE)) {
        cards[CARD_KEYS/4+k]=key|CARD_VALUE;
        to=card_pixels(h,k);
        /* The frame of a list tile: rows 2 to 37 and columns 1 to 38, its
           edge in mid gray around the fill, transparent outside. */
        for(y=0;y<40U;++y)
            for(x=0;x<40U;++x) {
                edge=x==1U || x==38U || y==2U || y==37U;
                to[y*40U+x]=x<1U || x>38U || y<2U || y>37U ? 0 :
                    0xff000000U|(edge ? 128U : GRKIT_TILE_FILL)*0x010101U;
            }
        card_caption(h,to,key,CARD_VALUE_TOP);
    }
    return GRKIT_HOST_ICON_TOP-(GRKIT_ICON_SLOT_RECIPE_CARDS+k);
}
#endif
