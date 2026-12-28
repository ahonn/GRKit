#ifndef GRKIT_WIRELESS_PLAYBACK_H
#define GRKIT_WIRELESS_PLAYBACK_H
/* Send: the last option of the native file transfer of a photo in playback,
   which the VIDEO key and MENU open. It sends the photo that playback shows with the
   page of Send Photos (runtime/wireless.h), and leaves the reservations of the
   other photos. A photo with a RAW file and a JPEG file has an option for each,
   as the native transfer does.

   The camera reads its options from a read-only table: a row for a photo of
   one file, and one for a photo with a RAW file and a JPEG file. The hooks of
   runtime/menu.S (menu_transfer_count) add the options after those of the two
   rows, but not for a movie, nor without the module.

   The includer is runtime/menu.c. */
#define PLAYBACK_OPTION_STRIDE 0x3cU
/* The place of the first option after the three of a photo with two files: its
   member pointer in the second row, less 4 bytes. */
#define PLAYBACK_OPTION_JPEG (FW_PLAYBACK_TRANSFERS+PLAYBACK_OPTION_STRIDE+0x10U+3U*8U)
/* The page slot of the module while it is on, or GRKIT_MODULE_PAGES_MAX. */
static u32 wireless_slot(volatile u32 *h) {
    u32 choice=h[GRKIT_HOST_MODULE_CHOICE/4], slot, listed;
    for(slot=0;slot<module_pages(h) && menu_page(h,slot)!=&wireless_module;++slot) {}
    h[GRKIT_HOST_MODULE_CHOICE/4]=choice;
    if(slot==module_pages(h)) return GRKIT_MODULE_PAGES_MAX;
    listed=page_listed(h,slot);
    return listed<MANAGE_MODULES && !manage_halted(h,listed) ? slot : GRKIT_MODULE_PAGES_MAX;
}
/* The path in DCIM of the photo that playback shows, whose length is `*n`, or
   0 for a movie or a photo that is not known. */
static const u8 *wireless_shows(u8 *path,u32 *n) {
    static const u8 types[2][4]={{'.','J','P','G'},{'.','D','N','G'}};
    u32 end, i, k;
    if(!playback_shown(path)) return 0;
    for(end=0;path[end];++end) {}
    path+=8; end-=8;
    if(end>=GRKIT_WIRELESS_PHOTO_BYTES) return 0;
    for(i=0;path[i] && path[i]!='\\';++i) {}
    if(!path[i]) return 0;
    path[i]='/';
    *n=end;
    for(i=0;i<2U;++i) {
        for(k=0;k<4U && path[end-4U+k]==types[i][k];++k) {}
        if(k==4U) return path;
    }
    return 0;
}
/* OK on an option, with the controller of the options and the place of the
   option in the table (menu.S: menu_transfer_ok): 1 closes them, as after the
   native ones. */
A32_ENTRY u32 menu_wireless_direct(u32 controller,u32 at) {
    volatile u32 *h=menu_header();
    u8 shown[PLAYBACK_PATH_BYTES];
    const u8 *photo;
    u32 slot=h[GRKIT_HOST_SERVICES/4] ? wireless_slot(h) : GRKIT_MODULE_PAGES_MAX, n, i;
    volatile u8 *to;
    if(slot==GRKIT_MODULE_PAGES_MAX || !wireless_shown(h) || !(photo=wireless_shows(shown,&n))) return 0;
    /* The page shows a send that runs. */
    if(!wireless_running(h)) {
        to=(volatile u8 *)wireless_word(h,WIRELESS_PHOTO);
        for(i=0;i<GRKIT_WIRELESS_PHOTO_BYTES;++i) to[i]=i<n ? photo[i] : 0;
        wireless_word(h,WIRELESS_FORMATS)[0]=at<PLAYBACK_OPTION_JPEG ? 0 :
            at==PLAYBACK_OPTION_JPEG ? GRKIT_WIRELESS_FORMAT_JPEG : GRKIT_WIRELESS_FORMAT_RAW;
    }
    /* The page returns to the photo, not to the menu that had the option. */
    wireless_word(h,WIRELESS_HOME)[0]=PLAYBACK_SINGLE;
    services_word(h,SERVICES_MENU+MENU_ROWS_LISTED)[0]=page_listed(h,slot);
    services_word(h,SERVICES_MENU+MENU_ROWS_PAGE)[0]=slot;
    settings_open(h,LISTED_PAGE,0);
    CALL3(FW_CHANGE_CONTROLLER)(controller,wireless_page_id(h,WIRELESS_ROW_SEND),PLAYBACK_SINGLE);
    return 1;
}
/* The last option has SETTINGS_TITLE_TEXT, and the one before it
   WIRELESS_OPTION_TEXT. How many options of GRKit follow those of the table row at `row`
   (menu.S: menu_transfer_count). */
A32_ENTRY u32 menu_wireless_option(u32 row) {
    volatile u32 *h=menu_header();
    u8 shown[PLAYBACK_PATH_BYTES];
    u32 two=row!=FW_PLAYBACK_TRANSFERS, n;
    if(two && row!=FW_PLAYBACK_TRANSFERS+PLAYBACK_OPTION_STRIDE) return 0;
    if(!h[GRKIT_HOST_SERVICES/4] || !wireless_shown(h) || wireless_slot(h)==GRKIT_MODULE_PAGES_MAX) return 0;
    if(!wireless_shows(shown,&n)) return 0;
    descriptor(wireless_word(h,WIRELESS_OPTION),text(h,WIRELESS_SAYS_DIRECT+2U*two));
    descriptor(wireless_word(h,WIRELESS_OPTION+8U),text(h,WIRELESS_SAYS_DIRECT+1U));
    wireless_word(h,WIRELESS_OPTION_AT)[0]=services_word(h,SERVICES_MENU+MENU_ROWS_CURRENT)[0];
    return 1U+two;
}
/* The text of an option, or 0 (menu_text_override). Another controller shows
   its own text with these IDs. */
static u32 wireless_option_text(volatile u32 *h,u32 id) {
    u32 at=wireless_word(h,WIRELESS_OPTION_AT)[0];
    if(!at || services_word(h,SERVICES_MENU+MENU_ROWS_CURRENT)[0]!=at) return 0;
    if(id==SETTINGS_TITLE_TEXT) return (u32)wireless_word(h,WIRELESS_OPTION)|1U;
    return id==WIRELESS_OPTION_TEXT ? (u32)wireless_word(h,WIRELESS_OPTION+8U)|1U : 0;
}
#endif
