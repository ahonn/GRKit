#ifndef GRKIT_CONTROL_WIRELESS_H
#define GRKIT_CONTROL_WIRELESS_H
/* The commands of the Wi-Fi service for Wireless Transfer (grkit_core::abi,
   CONTROL_WIRELESS_READ and after; runtime/wireless.h). None changes a row that
   the person edits, so they apply while a GRKit page shows. */
/* Camera Name in MENU of GR IV. GR III has none. */
#if defined(FW_CAMERA_NAME) && !defined(WIRELESS_NAME_GET)
#define WIRELESS_NAME_GET(to) CALL2(FW_CAMERA_NAME)(CALL0(FW_SETTINGS)(),(u32)(to))
#endif
/* Whether each of n texts ends before its last word. */
static CONTROL_FRAME u32 control_wireless_texts(const u8 *in,u32 n) {
    u32 i;
    for(i=1;i<=n;++i) if(control_word(in+i*WIRELESS_TEXT_BYTES-4U)) return 0;
    return 1;
}
static CONTROL_FRAME u32 control_wireless_read(volatile u32 *h,struct control_request *request,u32 *size) {
    u8 *out=request->payload;
    u32 name=16U+GRKIT_WIRELESS_PHOTO_BYTES, i;
    if(request->length) return GRKIT_CONTROL_BAD_LENGTH;
    control_put(out,wireless_word(h,WIRELESS_EDITS)[0]);
    control_put(out+4,wireless_word(h,WIRELESS_REQUEST)[0]);
    control_put(out+8,wireless_word(h,WIRELESS_LOADED)[0]);
    control_put(out+12,wireless_word(h,WIRELESS_FORMATS)[0]);
    for(i=0;i<GRKIT_WIRELESS_PHOTO_BYTES/4U;++i) control_put(out+16+4U*i,wireless_word(h,WIRELESS_PHOTO)[i]);
    for(i=0;i<GRKIT_WIRELESS_NAME_BYTES/4U;++i) control_put(out+name+4U*i,0);
#ifdef WIRELESS_NAME_GET
    WIRELESS_NAME_GET(out+name);
#endif
    for(i=0;i<GRKIT_CONTROL_WIRELESS_SETTINGS_BYTES/4U;++i)
        control_put(out+GRKIT_CONTROL_WIRELESS_HEADER+4U*i,wireless_word(h,WIRELESS_SETTINGS)[i]);
    *size=GRKIT_CONTROL_WIRELESS_HEADER+GRKIT_CONTROL_WIRELESS_SETTINGS_BYTES;
    return 0;
}
static CONTROL_FRAME u32 control_wireless_settings(volatile u32 *h,const struct control_request *request) {
    const u8 *in=request->payload;
    u32 i;
    if(request->length!=GRKIT_CONTROL_WIRELESS_SETTINGS_BYTES) return GRKIT_CONTROL_BAD_LENGTH;
    if(!control_wireless_texts(in,GRKIT_WIRELESS_FIELDS)) return GRKIT_CONTROL_INVALID;
    if(wireless_word(h,WIRELESS_LOADED)[0]) return 0;
    for(i=0;i<GRKIT_CONTROL_WIRELESS_SETTINGS_BYTES/4U;++i)
        wireless_word(h,WIRELESS_SETTINGS)[i]=control_word(in+4U*i);
    wireless_word(h,WIRELESS_LOADED)[0]=1;
    wireless_redraw(h);
    wireless_step(h);
    return 0;
}
/* The scan for the networks ended: their page shows them. */
static CONTROL_FRAME void wireless_scan_ends(volatile u32 *h) {
    u32 row;
    wireless_word(h,WIRELESS_REQUEST)[0]=0;
    wireless_searched(h,GRKIT_WIRELESS_LIST_NETWORKS)[0]=1;
    if(wireless_page(h)!=WIRELESS_ROW_NETWORK) return;
    /* The networks take the row that Forget Network had. */
    row=wireless_list_row(h);
    wireless_again(h,row>wireless_has_network(h) ? 0 : row);
}
static CONTROL_FRAME u32 control_wireless_list(volatile u32 *h,const struct control_request *request) {
    const u8 *in=request->payload;
    u32 list, flags, networks, rows=0, row, changed, cursor, i;
    volatile u32 *to;
    if(request->length<GRKIT_CONTROL_WIRELESS_LIST_HEADER) return GRKIT_CONTROL_BAD_LENGTH;
    list=control_word(in); flags=control_word(in+4);
    if(list>GRKIT_WIRELESS_LIST_RECEIVERS) return GRKIT_CONTROL_INVALID;
    for(i=GRKIT_CONTROL_WIRELESS_LIST_HEADER;i<request->length;i+=WIRELESS_TEXT_BYTES) ++rows;
    if(i!=request->length) return GRKIT_CONTROL_BAD_LENGTH;
    in+=GRKIT_CONTROL_WIRELESS_LIST_HEADER;
    networks=list==GRKIT_WIRELESS_LIST_NETWORKS;
    if(rows>wireless_list_size(list) || flags>(networks ? 0 : GRKIT_WIRELESS_LIST_AWAY|GRKIT_WIRELESS_LIST_ENDED) ||
       !control_wireless_texts(in,rows)) return GRKIT_CONTROL_INVALID;
    /* A list that no open page waits for is late. */
    if(networks ? wireless_word(h,WIRELESS_REQUEST)[0]!=GRKIT_WIRELESS_SCAN :
       wireless_page(h)!=WIRELESS_ROW_SEND || wireless_word(h,WIRELESS_PHASE)[0]!=WIRELESS_PHASE_SEARCH ||
       wireless_word(h,WIRELESS_REQUEST)[0]==GRKIT_WIRELESS_FIND) return 0;
    to=(volatile u32 *)wireless_item(h,list,0);
    changed=wireless_count(h,list)[0]!=rows || (!networks && wireless_word(h,WIRELESS_FLAGS)[0]!=flags);
    /* An OK is for the device that the person saw: when another text takes
       the row under the cursor, as a device does with the hint, the cursor
       goes back to the row of the search. */
    cursor=networks ? 0 : wireless_list_row(h);
    if(cursor>rows || cursor>wireless_count(h,list)[0]) cursor=0;
    for(row=1;row<=rows;++row) for(i=0;i<WIRELESS_TEXT_BYTES/4U;++i,++to,in+=4) {
        if(*to!=control_word(in)) { changed=1; if(cursor==row) cursor=0; }
        *to=control_word(in);
    }
    wireless_count(h,list)[0]=rows;
    if(networks) { wireless_scan_ends(h); return 0; }
    /* The person has the whole wait after the end of the search. */
    if(flags&~wireless_word(h,WIRELESS_FLAGS)[0]&GRKIT_WIRELESS_LIST_ENDED) wireless_word(h,WIRELESS_STEPS)[0]=0;
    wireless_word(h,WIRELESS_FLAGS)[0]=flags;
    if(changed) wireless_again(h,cursor);
    return 0;
}
static CONTROL_FRAME u32 control_wireless_state(volatile u32 *h,const struct control_request *request) {
    const u8 *in=request->payload;
    u32 state, done, total, taken, detail, seconds, percent;
    if(request->length!=GRKIT_CONTROL_WIRELESS_STATE_BYTES) return GRKIT_CONTROL_BAD_LENGTH;
    state=control_word(in); done=control_word(in+4); total=control_word(in+8);
    taken=control_word(in+12); detail=control_word(in+16); seconds=control_word(in+20); percent=control_word(in+24);
    if(state>GRKIT_WIRELESS_FAILED || done>total || detail>GRKIT_WIRELESS_DETAIL_BUSY || percent>100U) return GRKIT_CONTROL_INVALID;
    /* A last report can come after the end of the wireless LAN
       (wireless_lan_ends). */
    if(!h[GRKIT_HOST_WLAN/4] && (state==GRKIT_WIRELESS_SEARCHING || wireless_sends(state))) state=GRKIT_WIRELESS_IDLE;
    /* The service took the request that it read. A later one stays, and what
       the program did before it is late. */
    if(taken && wireless_word(h,WIRELESS_REQUEST)[0]==taken) {
        wireless_word(h,WIRELESS_REQUEST)[0]=0;
        if(taken==GRKIT_WIRELESS_SCAN) wireless_scan_ends(h);
        /* The choice comes during the search, before the program shows it. */
        if(taken==GRKIT_WIRELESS_START && state==GRKIT_WIRELESS_SEARCHING) state=GRKIT_WIRELESS_CONNECTING;
    } else if(wireless_word(h,WIRELESS_REQUEST)[0] && state!=GRKIT_WIRELESS_FAILED) return 0;
    wireless_word(h,WIRELESS_DONE)[0]=done;
    wireless_word(h,WIRELESS_TOTAL)[0]=total;
    wireless_word(h,WIRELESS_STATE)[0]=state;
    wireless_word(h,WIRELESS_DETAIL)[0]=detail;
    wireless_word(h,WIRELESS_PERCENT)[0]=percent;
    wireless_word(h,WIRELESS_COUNTED)[0]=seconds!=GRKIT_WIRELESS_NOT_COUNTED;
    wireless_word(h,WIRELESS_SECONDS)[0]=seconds;
    if(state!=GRKIT_WIRELESS_FAILED) wireless_word(h,WIRELESS_SEEN)[0]=0;
    wireless_redraw(h);
    wireless_step(h);
    menu_wireless_row(h);
    return 0;
}
static CONTROL_FRAME u32 control_wireless(volatile u32 *h,struct control_request *request,u32 *size) {
    if(!h[GRKIT_HOST_SERVICES/4]) return GRKIT_CONTROL_UNSUPPORTED;
    *size=0;
    switch(request->command) {
    case GRKIT_CONTROL_WIRELESS_READ: return control_wireless_read(h,request,size);
    case GRKIT_CONTROL_WIRELESS_SETTINGS: return control_wireless_settings(h,request);
    case GRKIT_CONTROL_WIRELESS_LIST: return control_wireless_list(h,request);
    default: return control_wireless_state(h,request);
    }
}
#endif
