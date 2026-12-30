#ifndef GRKIT_WIRELESS_H
#define GRKIT_WIRELESS_H
/* Wireless Transfer: the page of a module that uses CORE.WIRELESS. It sends the
   photos with a native transfer reservation to a device with LocalSend on the
   network of the person, or to an Apple device with AirDrop, and shows only in
   MENU.
   The camera holds the settings and the state of the send (runtime/services.h:
   SERVICES_WIRELESS). The program of the module does the work: the Wi-Fi
   service starts it after the count of changes moves. It reads the page with
   GRKIT_CONTROL_WIRELESS_READ, and gives its progress with
   GRKIT_CONTROL_WIRELESS_STATE and the lists with
   GRKIT_CONTROL_WIRELESS_LIST. The live view shows the state on the Wi-Fi icon
   of the camera (runtime/wireless_badge.h).

   The service runs only with the wireless LAN, so the page of the module turns
   it on, and GRKit turns it off again later (wireless_lan_done).

   Send Photos is one page from the search to the end: the list of the devices,
   then a box over it (wireless_step). The list shows at once: the start of the
   wireless LAN and of the service is a part of the search. The person always
   chooses the device. The guides of the camera at the bottom of the page tell
   what MENU and OK do (wireless_guides). The includer is
   runtime/menu_settings.h. */
/* The texts of the run WIRELESS (grkit_core::menu_text), in its order. '#' in a
   text is a number, and '@' a second number. */
enum {
    WIRELESS_LABEL_SEND=TEXT_WIRELESS,
    WIRELESS_LABEL_METHOD,
    WIRELESS_LABEL_NETWORK,
    WIRELESS_SAYS_FORGET,
    WIRELESS_SAYS_NOT_SET,
    WIRELESS_SAYS_AGAIN,
    WIRELESS_SAYS_CONNECTING,
    WIRELESS_SAYS_DONE,
    WIRELESS_SAYS_FAILED,
    WIRELESS_SAYS_SEARCHING,
    WIRELESS_SAYS_NONE_RESERVED,
    /* A text for each GRKIT_WIRELESS_DETAIL_* but NONE. */
    WIRELESS_SAYS_DETAILS,
    WIRELESS_SAYS_NO_LAN=WIRELESS_SAYS_DETAILS+GRKIT_WIRELESS_DETAIL_BUSY,
    WIRELESS_SAYS_EVERYONE,
    WIRELESS_SAYS_GUIDE,
    WIRELESS_SAYS_SENDING,
    WIRELESS_SAYS_SENT,
    WIRELESS_SAYS_STOP,
    WIRELESS_SAYS_CHOOSE,
    WIRELESS_SAYS_COUNT,
    WIRELESS_SAYS_PERCENT,
    WIRELESS_SAYS_PASSWORD,
    /* Of a photo of one file, then of its JPEG file and its RAW file. */
    WIRELESS_SAYS_DIRECT
};
#define WIRELESS_SAYS_DETAIL(detail) (WIRELESS_SAYS_DETAILS+(detail)-1U)
static volatile u16 *wireless_text(volatile u32 *h,u32 field) {
    return (volatile u16 *)wireless_word(h,WIRELESS_TEXTS+field*WIRELESS_TEXT_BYTES);
}
/* The page needs the mailbox of the service. */
static u32 wireless_shown(volatile u32 *h) { return h[GRKIT_HOST_SERVICES/4] && h[GRKIT_HOST_CONTROL_WORD/4]; }
/* The service sees the count of changes in its mailbox (runtime/control.h:
   control_publish). */
static void wireless_changed(volatile u32 *h) { ++wireless_word(h,WIRELESS_EDITS)[0]; }
static void wireless_ask(volatile u32 *h,u32 request) {
    wireless_word(h,WIRELESS_REQUEST)[0]=request;
    wireless_changed(h);
}
static u32 wireless_airdrop(volatile u32 *h) { return wireless_text(h,GRKIT_WIRELESS_METHOD)[0]!=0; }
static u32 wireless_has_network(volatile u32 *h) { return wireless_text(h,GRKIT_WIRELESS_NETWORK)[0]!=0; }
/* The person chose a device, and the send did not end. */
static u32 wireless_sends(u32 state) { return state==GRKIT_WIRELESS_CONNECTING || state==GRKIT_WIRELESS_SENDING; }
static u32 wireless_sending(volatile u32 *h) {
    u32 request=wireless_word(h,WIRELESS_REQUEST)[0];
    return request==GRKIT_WIRELESS_START || (request!=GRKIT_WIRELESS_STOP && wireless_sends(wireless_word(h,WIRELESS_STATE)[0]));
}
/* The program uses the Wi-Fi for a search or a send. */
static u32 wireless_running(volatile u32 *h) {
    u32 state=wireless_word(h,WIRELESS_STATE)[0], request=wireless_word(h,WIRELESS_REQUEST)[0];
    return state==GRKIT_WIRELESS_SEARCHING || wireless_sends(state) ||
           request==GRKIT_WIRELESS_START || request==GRKIT_WIRELESS_FIND;
}
/* The settings can change once the page has the saved ones, while nothing
   runs. */
static u32 wireless_free(volatile u32 *h) { return wireless_word(h,WIRELESS_LOADED)[0] && !wireless_running(h); }
/* A setting changed: the end of the last send is old, and the number of the
   photos can be another. */
static void wireless_set_changed(volatile u32 *h) {
    wireless_word(h,WIRELESS_STATE)[0]=GRKIT_WIRELESS_IDLE;
    wireless_word(h,WIRELESS_COUNTED)[0]=0;
    wireless_ask(h,GRKIT_WIRELESS_COUNT);
}
/* The wireless LAN went off, and the service with it: nobody ends a send that
   the page shows. A person who turned it off keeps it so. */
static void wireless_lan_ends(volatile u32 *h) {
    wireless_word(h,WIRELESS_LAN_OURS)[0]=0;
    if(!wireless_running(h)) return;
    wireless_word(h,WIRELESS_STATE)[0]=GRKIT_WIRELESS_IDLE;
    wireless_word(h,WIRELESS_REQUEST)[0]=0;
    wireless_word(h,WIRELESS_COUNTED)[0]=0;
}
/* The page of the module opens: it asks for its saved settings and the number
   of the photos. The reason of a failure stays. */
static u32 wireless_listed(volatile u32 *h) {
    return listed_slot(h)<module_pages(h) && menu_page(h,listed_slot(h))==&wireless_module;
}
/* The send is of one photo that playback showed (runtime/wireless_playback.h). */
static u32 wireless_single(volatile u32 *h) { return wireless_word(h,WIRELESS_PHOTO)[0]!=0; }
static void wireless_lan_needed(volatile u32 *h);
static void wireless_opens(volatile u32 *h) {
    if(!h[GRKIT_HOST_SERVICES/4]) return;
    wireless_word(h,WIRELESS_HOME)[0]=0;
    if(!wireless_running(h)) wireless_word(h,WIRELESS_PHOTO)[0]=0;
    if(!wireless_listed(h) || !wireless_shown(h) || wireless_running(h)) return;
    if(wireless_word(h,WIRELESS_LOADED)[0] && wireless_word(h,WIRELESS_STATE)[0]==GRKIT_WIRELESS_FAILED) return;
    if(h[GRKIT_HOST_WLAN/4]) wireless_ask(h,GRKIT_WIRELESS_COUNT);
    else if(!manage_off(h,listed(h))) wireless_lan_needed(h);
}

/* ---- Texts ---------------------------------------------------------------- */
/* The core has no division routine. */
static u32 wireless_append_number(volatile u16 *to,u32 at,u32 n) {
    static const u16 units[]={10000,1000,100,10,1};
    u16 digit[2]={0,0};
    u32 i, shown=0;
    if(n>99999U) n=99999U;
    for(i=0;i<5U;++i) {
        for(digit[0]='0';n>=units[i];n-=units[i]) ++digit[0];
        if(digit[0]!='0' || shown || i==4U) { shown=1; at=recipe_append(to,at,digit); }
    }
    return at;
}
static u32 wireless_append(volatile u32 *h,volatile u16 *to,u32 at,u32 id,u32 first,u32 second) {
    const u16 *from=text(h,id);
    u16 one[2]={0,0};
    for(;*from;++from) {
        if(*from=='#') at=wireless_append_number(to,at,first);
        else if(*from=='@') at=wireless_append_number(to,at,second);
        else { one[0]=*from; at=recipe_append(to,at,one); }
    }
    return at;
}
/* The text of a row or a title, until the next one. */
static const u16 *wireless_says(volatile u32 *h,u32 id,u32 first,u32 second) {
    volatile u16 *to=(volatile u16 *)wireless_word(h,WIRELESS_PROGRESS);
    to[0]=0;
    wireless_append(h,to,0,id,first,second);
    return (const u16 *)to;
}
/* The photos with a transfer reservation and the minutes of their send. */
static const u16 *wireless_count_text(volatile u32 *h) {
    u32 total=wireless_word(h,WIRELESS_TOTAL)[0], seconds=wireless_word(h,WIRELESS_SECONDS)[0], minutes=0;
    if(!total) return text(h,WIRELESS_SAYS_NONE_RESERVED);
    while(seconds && minutes<999U) { ++minutes; seconds-=seconds<60U ? seconds : 60U; }
    return wireless_says(h,WIRELESS_SAYS_COUNT,total,minutes);
}
static const u16 wireless_nothing[]={0};
/* How many ticks the start of the wireless LAN and of the service has. */
#define WIRELESS_LAN_TICKS 40U
/* A value that the service did not tell yet. Without the service, or once it
   failed, nobody tells it. */
static const u16 *wireless_waits(volatile u32 *h) {
    u32 comes=wireless_word(h,WIRELESS_LAN_OURS)[0] && wireless_word(h,WIRELESS_STEPS)[0]<WIRELESS_LAN_TICKS;
    return (h[GRKIT_HOST_WLAN/4] || comes) && wireless_word(h,WIRELESS_STATE)[0]!=GRKIT_WIRELESS_FAILED ? text(h,WIRELESS_SAYS_CONNECTING) : wireless_nothing;
}
/* What the person does on the device while the camera does not reach it. */
static u32 wireless_says_open(volatile u32 *h) {
    return wireless_airdrop(h) ? WIRELESS_SAYS_EVERYONE : WIRELESS_SAYS_DETAIL(GRKIT_WIRELESS_DETAIL_NO_RECEIVER);
}
/* Why a send failed. */
static u32 wireless_says_why(volatile u32 *h) {
    u32 detail=wireless_word(h,WIRELESS_DETAIL)[0];
    if(detail==GRKIT_WIRELESS_DETAIL_NO_RECEIVER) return wireless_says_open(h);
    return detail ? WIRELESS_SAYS_DETAIL(detail) : WIRELESS_SAYS_FAILED;
}
static const u16 *wireless_state_text(volatile u32 *h) {
    u32 state=wireless_word(h,WIRELESS_STATE)[0], detail=wireless_word(h,WIRELESS_DETAIL)[0];
    if(state==GRKIT_WIRELESS_SENDING) return wireless_says(h,WIRELESS_SAYS_PERCENT,wireless_word(h,WIRELESS_PERCENT)[0],0);
    if(wireless_running(h)) return text(h,detail && wireless_sends(state) ? WIRELESS_SAYS_DETAIL(detail) : WIRELESS_SAYS_CONNECTING);
    if(state==GRKIT_WIRELESS_DONE) return text(h,WIRELESS_SAYS_DONE);
    if(state==GRKIT_WIRELESS_FAILED) return text(h,wireless_says_why(h));
    if(!wireless_word(h,WIRELESS_LOADED)[0]) return wireless_waits(h);
    /* Without the service, the camera does not know its photos. */
    if(!h[GRKIT_HOST_WLAN/4]) return wireless_waits(h);
    if(!wireless_word(h,WIRELESS_COUNTED)[0])
        return wireless_word(h,WIRELESS_REQUEST)[0]==GRKIT_WIRELESS_COUNT ? wireless_waits(h) : wireless_nothing;
    return wireless_count_text(h);
}

/* ---- Lists ---------------------------------------------------------------- */
static u32 wireless_list_size(u32 list) {
    return list==GRKIT_WIRELESS_LIST_NETWORKS ? GRKIT_WIRELESS_NETWORKS : GRKIT_WIRELESS_RECEIVERS;
}
static volatile u32 *wireless_count(volatile u32 *h,u32 list) { return wireless_word(h,WIRELESS_COUNTS+4U*list); }
static volatile u32 *wireless_searched(volatile u32 *h,u32 list) { return wireless_word(h,WIRELESS_SEARCHED+4U*list); }
static volatile u16 *wireless_item(volatile u32 *h,u32 list,u32 row) {
    return (volatile u16 *)wireless_word(h,WIRELESS_LISTS+
        (list==GRKIT_WIRELESS_LIST_NETWORKS ? row : GRKIT_WIRELESS_NETWORKS+row)*WIRELESS_TEXT_BYTES);
}
static void wireless_copy(volatile u16 *to,const volatile u16 *from) {
    u32 i;
    for(i=0;i<WIRELESS_TEXT_UNITS;++i) to[i]=from[i];
}
static u32 wireless_same(const volatile u16 *one,const volatile u16 *other) {
    u32 k;
    for(k=0;k<WIRELESS_TEXT_UNITS && one[k]==other[k];++k) if(!one[k]) return 1;
    return 0;
}

/* ---- The pages ------------------------------------------------------------ */
/* The rows follow Enable (listed_kind): the page has no Options and no
   Order. AirDrop needs no network, so that row is the last one. */
#define WIRELESS_FIRST_ROW 1U
#define WIRELESS_ROW_SEND 0U
#define WIRELESS_ROW_METHOD 1U
#define WIRELESS_ROW_NETWORK 2U
static u32 wireless_open(volatile u32 *h) {
    return (h[GRKIT_HOST_SETTINGS/4]&0xffffU)==LISTED_PAGE+1U && wireless_listed(h);
}
/* The row whose own page shows, or WIRELESS_ROWS. */
static u32 wireless_page(volatile u32 *h) {
    u32 page=wireless_word(h,WIRELESS_PAGE)[0];
    return page ? page-1U : WIRELESS_ROWS;
}
/* The controller ID of the page of row `row`. */
static u32 wireless_page_id(volatile u32 *h,u32 row) {
    u32 i;
    for(i=0;i<SETTINGS_BORROWED;++i) if(settings_alias(h,i)==WIRELESS_FIRST_ROW+row) return settings_pages[i];
    return SETTINGS_SUBMENU;
}
/* Back to the page of the module, with the cursor on the row of this page, or
   to playback. */
static void wireless_leave(volatile u32 *h) {
    if(!wireless_word(h,WIRELESS_HOME)[0])
        services_word(h,SERVICES_MENU+MENU_ROWS_MOVED)[0]=MENU_MOVED_SETTING+wireless_page(h);
    wireless_word(h,WIRELESS_FLOW)[0]=0;
    settings_value_leave(h);
}
static void wireless_go(volatile u32 *h,u32 row) {
    CALL3(FW_CHANGE_CONTROLLER)(wireless_word(h,WIRELESS_CONTROLLER)[0],wireless_page_id(h,row),SETTINGS_SUBMENU);
}
#ifndef WIRELESS_LIST_CURSOR
#define WIRELESS_LIST_CURSOR(list) CALL1(FW_LIST_CURSOR)(list)
#endif
/* The row under the cursor of the open page. */
static u32 wireless_list_row(volatile u32 *h) {
    u32 list=check_list(h,CHECK_PAGE_RADIO)[0];
    return list ? WIRELESS_LIST_CURSOR(list) : 0;
}
/* The rows of the open page changed: it starts again, with the cursor on row
   `row`. */
static void wireless_again(volatile u32 *h,u32 row) {
    if(wireless_word(h,WIRELESS_BOX)[0]) return;
    wireless_word(h,WIRELESS_CURSOR)[0]=row;
    settings_value_again(h,0);
}
static u32 wireless_cursor(volatile u32 *h) { return wireless_word(h,WIRELESS_CURSOR)[0]; }

/* Send Photos: the row of the search, then the devices, or what the person
   does on the device while there is none. */
static const u16 *wireless_send_label(volatile u32 *h) { return text(h,WIRELESS_LABEL_SEND); }
#define WIRELESS_VALUE_STATE 0xffffU
static u32 wireless_devices(volatile u32 *h) { return wireless_count(h,GRKIT_WIRELESS_LIST_RECEIVERS)[0]; }
/* The page searches, or sends to a device that it found. */
static u32 wireless_looking(volatile u32 *h) {
    u32 phase=wireless_word(h,WIRELESS_PHASE)[0];
    return phase==WIRELESS_PHASE_SEARCH || phase==WIRELESS_PHASE_SEND;
}
/* What the device needs shows only once the camera searches: before that, the
   camera may still need a network. */
static u32 wireless_send_values(volatile u32 *h) { u32 n=wireless_devices(h); return 1U+(n ? n : wireless_looking(h)); }
static u32 wireless_ended(volatile u32 *h) { return wireless_word(h,WIRELESS_FLAGS)[0]&GRKIT_WIRELESS_LIST_ENDED; }
/* The mark of the network or the device that the camera has. */
static const u16 wireless_dot[]={0x2022,' ',0};
static const u16 *wireless_send_text(volatile u32 *h,u32 value) {
    static const u16 waits[]={' ','.','.','.',0};
    volatile u16 *to=(volatile u16 *)wireless_word(h,WIRELESS_PROGRESS);
    const volatile u16 *name;
    u32 at=0;
    if(value==WIRELESS_VALUE_STATE) return wireless_state_text(h);
    if(!value) return text(h,wireless_ended(h) ? WIRELESS_SAYS_AGAIN : WIRELESS_SAYS_SEARCHING);
    if(value>wireless_devices(h))
        return text(h,wireless_says_open(h));
    name=wireless_item(h,GRKIT_WIRELESS_LIST_RECEIVERS,value-1U);
    to[0]=0;
    /* AirDrop knows only the name of the last device: another can have it. */
    if(wireless_airdrop(h) && wireless_same(name,wireless_text(h,GRKIT_WIRELESS_RECEIVER))) at=recipe_append(to,at,wireless_dot);
    at=recipe_append(to,at,(const u16 *)name);
    if(value==1U && wireless_word(h,WIRELESS_FLAGS)[0]&GRKIT_WIRELESS_LIST_AWAY) recipe_append(to,at,waits);
    return (const u16 *)to;
}
static u32 wireless_send_get(volatile u32 *h) { (void)h; return WIRELESS_VALUE_STATE; }
/* "Choose Device (#)", or without the number until the camera knows it. */
static const u16 *wireless_send_title(volatile u32 *h) {
    volatile u16 *to=(volatile u16 *)wireless_says(h,WIRELESS_SAYS_CHOOSE,wireless_word(h,WIRELESS_TOTAL)[0],0);
    u32 i;
    if(wireless_looking(h)) return (const u16 *)to;
    for(i=0;to[i] && to[i]!='(' && to[i]!=0xff08U;++i) {}
    if(i && to[i-1U]==' ') --i;
    to[i]=0;
    return (const u16 *)to;
}
/* The device of the last send waits in its row from the start of a search. */
static void wireless_find(volatile u32 *h) {
    u32 waits=!wireless_airdrop(h) && wireless_text(h,GRKIT_WIRELESS_RECEIVER)[0];
    if(waits) wireless_copy(wireless_item(h,GRKIT_WIRELESS_LIST_RECEIVERS,0),wireless_text(h,GRKIT_WIRELESS_RECEIVER));
    wireless_count(h,GRKIT_WIRELESS_LIST_RECEIVERS)[0]=waits;
    wireless_word(h,WIRELESS_FLAGS)[0]=waits ? GRKIT_WIRELESS_LIST_AWAY : 0;
    wireless_word(h,WIRELESS_CURSOR)[0]=0;
    wireless_ask(h,GRKIT_WIRELESS_FIND);
}
static void wireless_step(volatile u32 *h);
static u32 wireless_send_select(volatile u32 *h,u32 controller,u32 value) {
    (void)controller;
    if(value==SETTING_BACK) { wireless_leave(h); return 1; }
    if(wireless_word(h,WIRELESS_PHASE)[0]!=WIRELESS_PHASE_SEARCH) return 1;
    if(!value) {
        if(wireless_ended(h)) { wireless_find(h); settings_value_again(h,0); }
        return 1;
    }
    /* The program waits for the answer of a device that is away. */
    if(value>wireless_devices(h)) return 1;
    wireless_copy(wireless_text(h,GRKIT_WIRELESS_RECEIVER),wireless_item(h,GRKIT_WIRELESS_LIST_RECEIVERS,value-1U));
    wireless_word(h,WIRELESS_STATE)[0]=GRKIT_WIRELESS_CONNECTING;
    wireless_word(h,WIRELESS_DETAIL)[0]=GRKIT_WIRELESS_DETAIL_NONE;
    wireless_word(h,WIRELESS_PHASE)[0]=WIRELESS_PHASE_SEND;
    wireless_ask(h,GRKIT_WIRELESS_START);
    wireless_step(h);
    return 1;
}

/* Send With: the names of the two methods are the same in each language. The
   device of one is not that of the other. */
static const u16 wireless_localsend_text[]={'L','o','c','a','l','S','e','n','d',0};
static const u16 wireless_airdrop_text[]={'A','i','r','D','r','o','p',0};
static const u16 *wireless_method_label(volatile u32 *h) { return text(h,WIRELESS_LABEL_METHOD); }
/* The page has one row until it knows the method that the card holds. Its
   first texts come before wireless_page_starts. */
static u32 wireless_method_values(volatile u32 *h) { return wireless_word(h,WIRELESS_LOADED)[0] ? 2U : 1U; }
static const u16 *wireless_method_text(volatile u32 *h,u32 value) {
    if(!wireless_word(h,WIRELESS_LOADED)[0]) return settings_value_row(h)==WIRELESS_FIRST_ROW+WIRELESS_ROW_METHOD ? text(h,WIRELESS_SAYS_CONNECTING) : wireless_waits(h);
    return value ? wireless_airdrop_text : wireless_localsend_text;
}
static u32 wireless_method_select(volatile u32 *h,u32 controller,u32 value) {
    (void)controller;
    if(value!=SETTING_BACK && !wireless_word(h,WIRELESS_LOADED)[0]) return 1;
    if(value!=SETTING_BACK && wireless_free(h) && value<2U && value!=wireless_airdrop(h)) {
        wireless_text(h,GRKIT_WIRELESS_METHOD)[0]=0;
        if(value) recipe_append(wireless_text(h,GRKIT_WIRELESS_METHOD),0,wireless_airdrop_text);
        wireless_text(h,GRKIT_WIRELESS_RECEIVER)[0]=0;
        wireless_set_changed(h);
    }
    wireless_leave(h);
    return 1;
}

/* Wi-Fi Network: the row of the search, the network that the camera has, the
   other ones that it found, then Forget Network while it has one. */
static const u16 *wireless_network_label(volatile u32 *h) { return text(h,WIRELESS_LABEL_NETWORK); }
/* What the camera can join. */
static const u16 *wireless_network_title(volatile u32 *h) {
    static const u16 joins[]=WIRELESS_JOINS;
    volatile u16 *to=(volatile u16 *)wireless_word(h,WIRELESS_PROGRESS);
    recipe_append(to,recipe_append(to,0,text(h,WIRELESS_LABEL_NETWORK)),joins);
    return (const u16 *)to;
}
static u32 wireless_network_found(volatile u32 *h) {
    return wireless_searched(h,GRKIT_WIRELESS_LIST_NETWORKS)[0] ? wireless_count(h,GRKIT_WIRELESS_LIST_NETWORKS)[0] : 0;
}
/* The network of row `value`, or 0 for another row. */
static const volatile u16 *wireless_network_at(volatile u32 *h,u32 value) {
    const volatile u16 *has=wireless_has_network(h) ? wireless_text(h,GRKIT_WIRELESS_NETWORK) : 0, *item;
    u32 n=wireless_network_found(h), row;
    if(!value || (has && value==1U)) return value ? has : 0;
    value-=has ? 2U : 1U;
    for(row=0;row<n;++row) {
        item=wireless_item(h,GRKIT_WIRELESS_LIST_NETWORKS,row);
        if((!has || !wireless_same(item,has)) && !value--) return item;
    }
    return 0;
}
/* The rows before Forget Network. */
static u32 wireless_network_rows(volatile u32 *h) { u32 n=1; while(wireless_network_at(h,n)) ++n; return n; }
static u32 wireless_network_values(volatile u32 *h) { return wireless_network_rows(h)+wireless_has_network(h); }
static const u16 *wireless_network_text(volatile u32 *h,u32 value) {
    const volatile u16 *name;
    volatile u16 *to=(volatile u16 *)wireless_word(h,WIRELESS_PROGRESS);
    if(value==WIRELESS_VALUE_STATE)
        /* Without the service, the camera does not know its network. */
        return wireless_has_network(h) ? (const u16 *)wireless_text(h,GRKIT_WIRELESS_NETWORK) :
               wireless_word(h,WIRELESS_LOADED)[0] ? text(h,WIRELESS_SAYS_NOT_SET) : wireless_waits(h);
    name=wireless_network_at(h,value);
    if(name) {
        if(value!=1U || !wireless_has_network(h)) return (const u16 *)name;
        recipe_append(to,recipe_append(to,0,wireless_dot),(const u16 *)name);
        return (const u16 *)to;
    }
    if(value) return text(h,WIRELESS_SAYS_FORGET);
    if(wireless_running(h)) return wireless_state_text(h);
    return text(h,wireless_searched(h,GRKIT_WIRELESS_LIST_NETWORKS)[0] ? WIRELESS_SAYS_AGAIN : WIRELESS_SAYS_SEARCHING);
}
/* Take the network of row `row` with the typed password. */
static void wireless_network_take(volatile u32 *h,u32 row,const volatile u8 *typed) {
    volatile u16 *to=wireless_text(h,GRKIT_WIRELESS_PASSWORD);
    u32 i=0;
    wireless_copy(wireless_text(h,GRKIT_WIRELESS_NETWORK),wireless_network_at(h,row));
    for(;i<UI_KEYBOARD_CHARS && typed[i];++i) to[i]=typed[i];
    to[i]=0;
    wireless_set_changed(h);
}
/* The return from the keyboard, which goes back to the networks
   (wireless_redirect). No password has fewer than 8 characters: the page then
   says so, and changes nothing. */
static void wireless_password_typed(u32 row) {
    volatile u32 *h=menu_header();
    const volatile u8 *typed=ui_keyboard_result(h);
    u32 n=0;
    if(!typed || !wireless_network_at(h,row)) return;
    while(n<8U && typed[n]) ++n;
    if(n<8U) { wireless_word(h,WIRELESS_RETURNS)[0]=WIRELESS_RETURNS_SHORT; return; }
    wireless_network_take(h,row,typed);
    wireless_word(h,WIRELESS_RETURNS)[0]=WIRELESS_RETURNS_TAKEN;
}
/* The controller to change to instead of `id`: a new network goes on with the
   send that asked for it, or else back to the page of the module. */
static u32 wireless_redirect(volatile u32 *h,u32 id) {
    if(wireless_word(h,WIRELESS_RETURNS)[0]!=WIRELESS_RETURNS_TAKEN) return id;
    wireless_word(h,WIRELESS_RETURNS)[0]=0;
    if(!wireless_open(h) || id!=wireless_page_id(h,WIRELESS_ROW_NETWORK)) return id;
    if(!wireless_word(h,WIRELESS_FLOW)[0]) return SETTINGS_SUBMENU;
    return wireless_page_id(h,WIRELESS_ROW_SEND);
}
/* OK on a network asks for its password, and the next OK opens the keyboard
   (wireless_key). */
static void wireless_box_asks(volatile u32 *h,u32 value);
static u32 wireless_network_select(volatile u32 *h,u32 controller,u32 value) {
    u32 i;
    (void)controller;
    if(value==SETTING_BACK) { wireless_leave(h); return 1; }
    if(!wireless_free(h)) return 1;
    if(wireless_network_at(h,value)) { wireless_box_asks(h,value); return 1; }
    if(!value) {
        if(!wireless_searched(h,GRKIT_WIRELESS_LIST_NETWORKS)[0]) return 1;
        wireless_searched(h,GRKIT_WIRELESS_LIST_NETWORKS)[0]=0;
        wireless_word(h,WIRELESS_CURSOR)[0]=0;
        wireless_ask(h,GRKIT_WIRELESS_SCAN);
        settings_value_again(h,0);
        return 1;
    }
    for(i=0;i<WIRELESS_TEXT_UNITS;++i)
        wireless_text(h,GRKIT_WIRELESS_NETWORK)[i]=wireless_text(h,GRKIT_WIRELESS_PASSWORD)[i]=0;
    wireless_set_changed(h);
    wireless_leave(h);
    return 1;
}
static const Setting wireless_settings[WIRELESS_ROWS]={
    {wireless_send_label,wireless_send_values,wireless_send_text,wireless_send_get,no_set,
     wireless_send_select,SETTING_OWN_PAGE,wireless_cursor,wireless_send_title},
    {wireless_method_label,wireless_method_values,wireless_method_text,wireless_airdrop,no_set,
     wireless_method_select,SETTING_OWN_PAGE,wireless_airdrop},
    {wireless_network_label,wireless_network_values,wireless_network_text,wireless_send_get,no_set,
     wireless_network_select,SETTING_OWN_PAGE,wireless_cursor,wireless_network_title},
};
static const Setting *wireless_listed_settings(volatile u32 *h,u32 *n) {
    *n=!wireless_shown(h) ? 0 : wireless_airdrop(h) ? WIRELESS_ROW_NETWORK : WIRELESS_ROWS;
    return wireless_settings;
}
/* The row of the module shows a send that runs. */
static const u16 *wireless_listed_value(volatile u32 *h) {
    return wireless_running(h) ? wireless_state_text(h) : text(h,TEXT_ON);
}
static const MenuListing wireless_listing={wireless_listed_settings,wireless_listed_value};
/* The page drew row `row` with the view `view`. */
static void wireless_row_shows(volatile u32 *h,u32 row,u32 view) {
    if(row>=WIRELESS_FIRST_ROW && row<WIRELESS_FIRST_ROW+WIRELESS_ROWS && wireless_open(h))
        wireless_word(h,WIRELESS_ROW_VIEWS)[row-WIRELESS_FIRST_ROW]=view;
}

/* ---- The boxes ------------------------------------------------------------ */
/* The timer of a page, and of the wireless LAN that GRKit turned on. */
#define WIRELESS_TICK_MS 500U
/* Whether the cursor of the confirm box is on Execute. */
#ifndef WIRELESS_EXECUTES
#define WIRELESS_EXECUTES(h) (!(CALL1(FW_MESSAGE_GET_CURSOR)(ui_word(h,UI_VIEW)[0])&0xff))
#endif
#ifndef WIRELESS_TIMER_START
#define WIRELESS_TIMER_START(ms) ui_timer_start(ms)
#endif
static void wireless_timer(volatile u32 *h) {
    if(!wireless_word(h,WIRELESS_TIMER)[0]) wireless_word(h,WIRELESS_TIMER)[0]=WIRELESS_TIMER_START(WIRELESS_TICK_MS);
}
/* How many ticks the devices wait for a key after the search, how long the box
   of a good send shows, and how long the camera shows the end of a send before
   its wireless LAN goes off. The press that chose the device or the network can
   come twice: the box takes no OK for the first ticks. */
#define WIRELESS_KEY_TICKS 120U
#define WIRELESS_DONE_TICKS 4U
#define WIRELESS_END_TICKS 20U
#define WIRELESS_PRESS_TICKS 2U
/* The Wi-Fi network is the reason of the failure that the box shows: OK leads
   to the networks. */
static u32 wireless_network_failed(volatile u32 *h) {
    u32 detail=wireless_word(h,WIRELESS_DETAIL)[0];
    return wireless_page(h)==WIRELESS_ROW_SEND && !wireless_airdrop(h) && wireless_word(h,WIRELESS_STATE)[0]==GRKIT_WIRELESS_FAILED &&
           (detail==GRKIT_WIRELESS_DETAIL_PASSWORD || detail==GRKIT_WIRELESS_DETAIL_NETWORK);
}
/* The guides of the camera at the bottom of the page: that of MENU has the
   native Cancel, the return icon, or nothing, and that of OK the native OK or
   a text of its own (wireless_guide_text). */
#define WIRELESS_GUIDE_CANCEL 0U
#define WIRELESS_GUIDE_RETURN 1U
#define WIRELESS_GUIDE_HIDDEN 2U
#define WIRELESS_GUIDE_MENU 3U
#define WIRELESS_GUIDE_STOP 4U
#define WIRELESS_GUIDE_NETWORK 8U
#ifndef WIRELESS_GUIDES_SHOW
/* A guide has its key icon at GUIDE_KEY and its text at GUIDE_TEXT. The text
   view measures its text only when the ID changes. */
static void wireless_guide(u32 guide,u32 id) {
    CALL3(FW_STRING_VIEW_RESET)(WORD(guide,GUIDE_TEXT),0,0);
    CALL3(FW_GUIDE_SET_TEXT)(guide,HALF(WORD(guide,GUIDE_KEY),STRING_VIEW_TEXT),id);
}
static void WIRELESS_GUIDES_SHOW(volatile u32 *h,u32 controller,u32 guides) {
    u32 menu=WORD(controller,SELECT_GUIDE_MENU), shows=guides&WIRELESS_GUIDE_MENU;
    (void)h;
    if(shows==WIRELESS_GUIDE_RETURN)
        CALL3(FW_GUIDE_SET_ICON)(menu,HALF(WORD(menu,GUIDE_KEY),STRING_VIEW_TEXT),GUIDE_ICON_RETURN);
    else if(shows==WIRELESS_GUIDE_CANCEL) wireless_guide(menu,SELECT_GUIDE_BACK_TEXT);
    CALL2(FW_VIEW_SET_VISIBLE)(menu,shows!=WIRELESS_GUIDE_HIDDEN);
    wireless_guide(WORD(controller,SELECT_GUIDE_OK),SELECT_GUIDE_OK_TEXT);
}
#endif
static void wireless_guides(volatile u32 *h) {
    u32 box=wireless_word(h,WIRELESS_BOX)[0], guides=WIRELESS_GUIDE_HIDDEN;
    if(wireless_page(h)==WIRELESS_ROWS) return;
    if(!box || box==WIRELESS_BOX_STOP || box==WIRELESS_BOX_ASK) guides=WIRELESS_GUIDE_CANCEL;
    else if(box==WIRELESS_BOX_SEND) guides=WIRELESS_GUIDE_RETURN|WIRELESS_GUIDE_STOP;
    else if(box==WIRELESS_BOX_END && wireless_network_failed(h)) guides=WIRELESS_GUIDE_CANCEL|WIRELESS_GUIDE_NETWORK;
    if(wireless_word(h,WIRELESS_GUIDES)[0]==guides) return;
    wireless_word(h,WIRELESS_GUIDES)[0]=guides;
    WIRELESS_GUIDES_SHOW(h,wireless_word(h,WIRELESS_CONTROLLER)[0],guides);
}
/* The own text of the OK guide, or 0 for the native one. A guide has the room
   of about 10 letters. */
static const u16 *wireless_guide_text(volatile u32 *h) {
    static const u16 network[]=u"Wi-Fi";
    u32 guides=wireless_word(h,WIRELESS_GUIDES)[0];
    if(wireless_page(h)==WIRELESS_ROWS) return 0;
    return guides&WIRELESS_GUIDE_STOP ? text(h,WIRELESS_SAYS_GUIDE) :
           guides&WIRELESS_GUIDE_NETWORK ? network : 0;
}
/* Show box `box` with the text in the box buffer. */
static void wireless_box(volatile u32 *h,u32 box) {
    u32 controller=wireless_word(h,WIRELESS_CONTROLLER)[0], bar=box==WIRELESS_BOX_SEND && wireless_word(h,WIRELESS_STATE)[0]==GRKIT_WIRELESS_SENDING;
    u32 shows=ui_box_on(h,controller);
    if(wireless_word(h,WIRELESS_BOX)[0]!=box) {
        if(shows) ui_close(h);
        shows=0;
        wireless_word(h,WIRELESS_BOX)[0]=box;
        wireless_word(h,WIRELESS_STEPS)[0]=0;
    }
    wireless_guides(h);
    /* A box that did not open gets another try with the next step. */
    if(shows) ui_set_text(h,recipe_box(h));
    else if(!(box==WIRELESS_BOX_STOP ? ui_confirm_on(h,controller,recipe_box(h),0,0) :
              ui_open_on(h,controller,UI_PROGRESS,recipe_box(h),0))) return;
    if(bar) {
        if(!ui_word(h,UI_BAR)[0]) ui_bar(h);
        ui_percent(h,wireless_word(h,WIRELESS_PERCENT)[0]);
    }
}
static void wireless_box_says(volatile u32 *h,u32 box,u32 id) {
    if(wireless_word(h,WIRELESS_BOX)[0]==box && ui_box_on(h,wireless_word(h,WIRELESS_CONTROLLER)[0])) return;
    wireless_append(h,recipe_text_at(h,RECIPE_BOX_AT),0,id,0,0);
    wireless_box(h,box);
}
/* The network of row `value` and that the camera needs its password. */
static void wireless_box_asks(volatile u32 *h,u32 value) {
    static const u16 line[]={'\n',0};
    volatile u16 *to=recipe_text_at(h,RECIPE_BOX_AT);
    u32 at=recipe_append(to,0,(const u16 *)wireless_network_at(h,value));
    wireless_append(h,to,recipe_append(to,at,line),WIRELESS_SAYS_PASSWORD,0,0);
    wireless_box(h,WIRELESS_BOX_ASK);
}
/* One line: what the camera waits for, then the photo that goes. */
static void wireless_box_send(volatile u32 *h) {
    volatile u16 *to=recipe_text_at(h,RECIPE_BOX_AT);
    u32 detail=wireless_word(h,WIRELESS_DETAIL)[0], total=wireless_word(h,WIRELESS_TOTAL)[0], done=wireless_word(h,WIRELESS_DONE)[0];
    if(wireless_word(h,WIRELESS_STATE)[0]==GRKIT_WIRELESS_SENDING)
        wireless_append(h,to,0,WIRELESS_SAYS_SENDING,done<total ? done+1U : total,total);
    else wireless_append(h,to,0,detail ? WIRELESS_SAYS_DETAIL(detail) : WIRELESS_SAYS_CONNECTING,0,0);
    wireless_box(h,WIRELESS_BOX_SEND);
}
/* The end of a send: the photos that went, and why the others did not. */
static void wireless_box_end(volatile u32 *h) {
    static const u16 line[]={'\n',0};
    volatile u16 *to=recipe_text_at(h,RECIPE_BOX_AT);
    u32 done=wireless_word(h,WIRELESS_DONE)[0], at=0;
    u32 good=wireless_word(h,WIRELESS_STATE)[0]==GRKIT_WIRELESS_DONE;
    if(good || done) at=wireless_append(h,to,0,WIRELESS_SAYS_SENT,done,0);
    if(!good) {
        if(at) at=recipe_append(to,at,line);
        wireless_append(h,to,at,wireless_says_why(h),0,0);
    }
    wireless_box(h,WIRELESS_BOX_END);
}
/* Turn the wireless LAN on for the page, once until it went off again. */
static void wireless_lan_needed(volatile u32 *h) {
    if(wireless_word(h,WIRELESS_LAN_OURS)[0]) return;
    wireless_word(h,WIRELESS_LAN_OURS)[0]=1;
    wireless_word(h,WIRELESS_STEPS)[0]=0;
    MENU_WLAN_SET(1);
    wireless_ask(h,GRKIT_WIRELESS_COUNT);
    wireless_timer(h);
}
/* The page has the wireless LAN and its saved settings. */
static u32 wireless_gate(volatile u32 *h) {
    u32 failed=wireless_word(h,WIRELESS_STATE)[0]==GRKIT_WIRELESS_FAILED;
    if(h[GRKIT_HOST_WLAN/4] && wireless_word(h,WIRELESS_LOADED)[0]) return 1;
    /* The service found no program. */
    if(h[GRKIT_HOST_WLAN/4] && failed) { wireless_box_end(h); return 0; }
    if(!h[GRKIT_HOST_WLAN/4]) wireless_lan_needed(h);
    return 0;
}
static void wireless_moves(volatile u32 *h) {
    volatile u32 *phase=wireless_word(h,WIRELESS_PHASE);
    u32 page=wireless_page(h), box=wireless_word(h,WIRELESS_BOX)[0], state=wireless_word(h,WIRELESS_STATE)[0];
    u32 steps=wireless_word(h,WIRELESS_STEPS)[0], waits=phase[0]==WIRELESS_PHASE_WAIT;
    if(page==WIRELESS_ROWS || phase[0]==WIRELESS_PHASE_LIST) return;
    if(box==WIRELESS_BOX_END && state==GRKIT_WIRELESS_DONE && steps>=WIRELESS_DONE_TICKS) { wireless_leave(h); return; }
    if(box>=WIRELESS_BOX_KEY) return;
    if(phase[0]==WIRELESS_PHASE_SEND) {
        if(wireless_sending(h)) { if(box!=WIRELESS_BOX_STOP) wireless_box_send(h); }
        else wireless_box_end(h);
        return;
    }
    if(phase[0]==WIRELESS_PHASE_SEARCH) {
        /* The search failed, or the wireless LAN went off. */
        if(state==GRKIT_WIRELESS_FAILED || !h[GRKIT_HOST_WLAN/4]) wireless_box_end(h);
        else if(wireless_ended(h) && steps>=WIRELESS_KEY_TICKS) {
            wireless_ask(h,GRKIT_WIRELESS_STOP);
            wireless_leave(h);
        }
        return;
    }
    if(steps>=WIRELESS_LAN_TICKS) { wireless_box_says(h,WIRELESS_BOX_NOTE,WIRELESS_SAYS_NO_LAN); return; }
    if(!wireless_gate(h)) return;
    if(page==WIRELESS_ROW_SEND) {
        if(!wireless_word(h,WIRELESS_COUNTED)[0]) {
            /* The camera did not tell its photos yet. */
            if(!wireless_word(h,WIRELESS_REQUEST)[0]) wireless_ask(h,GRKIT_WIRELESS_COUNT);
            return;
        }
        if(!wireless_word(h,WIRELESS_TOTAL)[0]) {
            wireless_box_says(h,WIRELESS_BOX_NOTE,wireless_single(h) ? WIRELESS_SAYS_FAILED : WIRELESS_SAYS_NONE_RESERVED);
            return;
        }
        /* LocalSend needs a network first. The start of the page cannot leave
           it, so that waits for the next tick. */
        if(!wireless_airdrop(h) && !wireless_has_network(h)) {
            if(waits) { wireless_word(h,WIRELESS_FLOW)[0]=1; wireless_go(h,WIRELESS_ROW_NETWORK); }
            return;
        }
    }
    phase[0]=page==WIRELESS_ROW_SEND ? WIRELESS_PHASE_SEARCH : WIRELESS_PHASE_LIST;
    wireless_word(h,WIRELESS_STEPS)[0]=0;
    if(page==WIRELESS_ROW_SEND) wireless_find(h);
    else if(page==WIRELESS_ROW_NETWORK && !wireless_running(h) && !wireless_network_found(h)) wireless_ask(h,GRKIT_WIRELESS_SCAN);
    if(waits) settings_value_again(h,0);
}
/* Bring the open page to where its send is: after its start, a report of the
   program, a key, and each tick. A box that waits for a key stays. */
static void wireless_step(volatile u32 *h) {
    wireless_moves(h);
    wireless_guides(h);
}
/* The own page of row `row` started with `controller`, for the first time or
   again (wireless_again). */
static void wireless_page_starts(volatile u32 *h,u32 controller) {
    u32 row=settings_value_row(h)-WIRELESS_FIRST_ROW;
    if(!wireless_open(h) || row>=WIRELESS_ROWS) return;
    wireless_word(h,WIRELESS_CONTROLLER)[0]=controller;
    /* The native start measured the guides while the last page could still have
       a text of its own for OK. */
    wireless_word(h,WIRELESS_GUIDES)[0]=WIRELESS_GUIDE_CANCEL;
    WIRELESS_GUIDES_SHOW(h,controller,WIRELESS_GUIDE_CANCEL);
    /* The keyboard and the networks are steps of a send from playback. */
    if(wireless_word(h,WIRELESS_HOME)[0]) MENU_OBJECT_WORD(controller,SETTINGS_RETURN_TARGET)=wireless_word(h,WIRELESS_HOME)[0];
    if(wireless_page(h)==row) return;
    wireless_word(h,WIRELESS_PAGE)[0]=1U+row;
    wireless_word(h,WIRELESS_BOX)[0]=0;
    wireless_word(h,WIRELESS_STEPS)[0]=0;
    wireless_word(h,WIRELESS_CURSOR)[0]=0;
    wireless_word(h,WIRELESS_PHASE)[0]=WIRELESS_PHASE_START;
    if(row==WIRELESS_ROW_SEND) {
        wireless_word(h,WIRELESS_FLOW)[0]=0;
        if(!wireless_word(h,WIRELESS_HOME)[0] && !wireless_running(h)) wireless_word(h,WIRELESS_PHOTO)[0]=0;
        if(wireless_sending(h)) wireless_word(h,WIRELESS_PHASE)[0]=WIRELESS_PHASE_SEND;
        else {
            /* The end of the last send is old. */
            wireless_word(h,WIRELESS_DETAIL)[0]=GRKIT_WIRELESS_DETAIL_NONE;
            wireless_set_changed(h);
        }
    }
    wireless_timer(h);
    if(wireless_word(h,WIRELESS_RETURNS)[0]==WIRELESS_RETURNS_SHORT)
        wireless_box_says(h,WIRELESS_BOX_PASSWORD,WIRELESS_SAYS_DETAIL(GRKIT_WIRELESS_DETAIL_PASSWORD));
    wireless_word(h,WIRELESS_RETURNS)[0]=0;
    wireless_step(h);
    if(wireless_word(h,WIRELESS_PHASE)[0]==WIRELESS_PHASE_START) wireless_word(h,WIRELESS_PHASE)[0]=WIRELESS_PHASE_WAIT;
}
/* The controller changes to `id`: the open page ends, unless it starts again.
   A send goes on without it, and a search does not. */
static void wireless_page_ends(volatile u32 *h,u32 id) {
    u32 row=wireless_page(h);
    if(row==WIRELESS_ROWS || (id==wireless_page_id(h,row) && wireless_open(h))) return;
    /* The page searches again when it had no network. */
    if(row==WIRELESS_ROW_NETWORK && !wireless_network_found(h)) wireless_searched(h,GRKIT_WIRELESS_LIST_NETWORKS)[0]=0;
    if(row==WIRELESS_ROW_SEND) {
        if(!wireless_sending(h) && wireless_running(h)) wireless_ask(h,GRKIT_WIRELESS_STOP);
        /* The next search starts with an empty list. */
        wireless_count(h,GRKIT_WIRELESS_LIST_RECEIVERS)[0]=wireless_word(h,WIRELESS_FLAGS)[0]=0;
    }
    wireless_word(h,WIRELESS_PAGE)[0]=0;
    wireless_word(h,WIRELESS_PHASE)[0]=WIRELESS_PHASE_START;
    wireless_word(h,WIRELESS_BOX)[0]=0;
    wireless_word(h,WIRELESS_STEPS)[0]=0;
}
/* A key on the open page, whose box takes OK, MENU, and the choice of its
   buttons: 1, or 0 for the list. */
static u32 wireless_key(volatile u32 *h,u32 controller,u32 kind,u32 back) {
    static const u16 none[]={0};
    volatile u32 *box=wireless_word(h,WIRELESS_BOX);
    u32 was=box[0], steps=wireless_word(h,WIRELESS_STEPS)[0], ok=kind==EV_CONFIRM;
    if(wireless_page(h)==WIRELESS_ROWS || controller!=wireless_word(h,WIRELESS_CONTROLLER)[0]) return 0;
    if(!was) {
        /* Each key starts the wait again. */
        if(back || ok || kind==EV_UP || kind==EV_DOWN || kind==EV_DIAL_UP || kind==EV_DIAL_DOWN) wireless_word(h,WIRELESS_STEPS)[0]=0;
        return 0;
    }
    if(!ok && !back) {
        if(was==WIRELESS_BOX_STOP) ui_event(h,kind,0);
        return 1;
    }
    switch(was) {
    case WIRELESS_BOX_SEND:
        if(ok && steps<WIRELESS_PRESS_TICKS) return 1;
        if(ok && wireless_word(h,WIRELESS_STATE)[0]==GRKIT_WIRELESS_SENDING) {
            wireless_append(h,recipe_text_at(h,RECIPE_BOX_AT),0,WIRELESS_SAYS_STOP,0,0);
            wireless_box(h,WIRELESS_BOX_STOP);
            return 1;
        }
        if(ok) wireless_ask(h,GRKIT_WIRELESS_STOP);
        break;
    case WIRELESS_BOX_STOP:
        if(back || !WIRELESS_EXECUTES(h)) {
            box[0]=0; ui_close(h);
            wireless_step(h);
            return 1;
        }
        if(wireless_sending(h)) wireless_ask(h,GRKIT_WIRELESS_STOP);
        break;
    case WIRELESS_BOX_PASSWORD:
        box[0]=0; ui_close(h);
        wireless_step(h);
        return 1;
    case WIRELESS_BOX_ASK:
        if(ok && steps<WIRELESS_PRESS_TICKS) return 1;
        box[0]=0; ui_close(h);
        if(ok) ui_keyboard_on(h,controller,none,UI_KEYBOARD_CHARS,wireless_password_typed,wireless_list_row(h));
        /* The search can have ended under the box. */
        else { wireless_guides(h); wireless_again(h,wireless_list_row(h)); }
        return 1;
    case WIRELESS_BOX_END:
        /* The send goes on after the choice of a network. */
        if(ok && wireless_network_failed(h)) {
            wireless_word(h,WIRELESS_FLOW)[0]=1;
            wireless_go(h,WIRELESS_ROW_NETWORK);
            return 1;
        }
        break;
    default: break;
    }
    wireless_leave(h);
    return 1;
}
/* Turn the wireless LAN off again: after a send, once the camera showed its
   end, or once the person left the page of the module. */
static void wireless_lan_done(volatile u32 *h) {
    u32 state=wireless_word(h,WIRELESS_STATE)[0], steps=wireless_word(h,WIRELESS_STEPS)[0];
    u32 current=services_word(h,SERVICES_MENU+MENU_ROWS_CURRENT)[0];
    if(!wireless_word(h,WIRELESS_LAN_OURS)[0] || wireless_page(h)!=WIRELESS_ROWS || wireless_running(h)) return;
    /* A page that opens now did not start yet. */
    if(wireless_open(h) && (settings_value_row(h)<SUBMENU_ROWS || current==KEYBOARD_CONTROLLER ||
       current==SETTINGS_SUBMENU)) return;
    if(h[GRKIT_HOST_WLAN/4] && steps<WIRELESS_END_TICKS &&
       (wireless_word(h,WIRELESS_REQUEST)[0] || state==GRKIT_WIRELESS_DONE || state==GRKIT_WIRELESS_FAILED)) return;
    wireless_word(h,WIRELESS_LAN_OURS)[0]=0;
    MENU_WLAN_SET(0);
}
#ifdef REMOTE_USB
/* The camera turns its wireless LAN off as it returns to the shooting screen
   (menu.S: menu_wlan_ends): 1 while a send needs it. GRKit then turns it off
   after the send. A USB connection still ends it. */
A32_ENTRY u32 menu_wireless_keeps_lan(u32 model) {
    volatile u32 *h=menu_header();
    if(!h[GRKIT_HOST_SERVICES/4] || BYTE(model,REMOTE_USB) || !wireless_sending(h)) return 0;
    wireless_word(h,WIRELESS_LAN_OURS)[0]=1;
    wireless_timer(h);
    return 1;
}
#endif
static void wireless_redraw(volatile u32 *h);
static u32 wireless_fired(volatile u32 *h,u32 id) {
    if(id!=wireless_word(h,WIRELESS_TIMER)[0]) return 0;
    wireless_word(h,WIRELESS_TIMER)[0]=0;
    if(wireless_running(h) && wireless_page(h)==WIRELESS_ROWS) wireless_word(h,WIRELESS_STEPS)[0]=0;
    else ++wireless_word(h,WIRELESS_STEPS)[0];
    if(!h[GRKIT_HOST_WLAN/4] && wireless_word(h,WIRELESS_STEPS)[0]==WIRELESS_LAN_TICKS) wireless_redraw(h);
    wireless_step(h);
    wireless_lan_done(h);
    if(wireless_page(h)!=WIRELESS_ROWS || wireless_word(h,WIRELESS_LAN_OURS)[0]) wireless_timer(h);
    return 1;
}
#endif
