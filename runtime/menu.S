#include "firmware.h"
#include "abi.h"
#include "hooks.h"
/* Each build has the Fn parameter page (PARAMETER_KINDS), the settings page
   (SETTINGS_SUBMENU), and the checkbox options page (FW_CHECK_ITEM) of
   menu.c. The hooks of each page come from the site tables of the target
   (hooks.h). */
#if !defined(PARAMETER_KINDS) || !defined(HOOK_MENU_PARAMETER_START)
#error "The build header defines PARAMETER_KINDS, and the target has the menu_parameter_* hooks"
#endif
#if !defined(SETTINGS_SUBMENU) || !defined(HOOK_MENU_SETTINGS_CHANGE)
#error "The build header defines SETTINGS_SUBMENU, and the target has the menu_settings_* hooks"
#endif
#if !defined(FW_CHECK_ITEM) || !defined(HOOK_MENU_CHECK_FACTORY)
#error "The build header defines FW_CHECK_ITEM, and the target has the menu_check_* hooks"
#endif
#if !defined(KEYBOARD_CONTROLLER) || !defined(HOOK_MENU_KEYBOARD_LOAD)
#error "The build header defines KEYBOARD_CONTROLLER, and the target has the menu_keyboard_* hooks"
#endif
.syntax unified
.arm
.text
/* Function types let the linker emit BLX for calls from Thumb menu C. */
.global menu_header
.type menu_header, %function
menu_header:
    ldr r0, =GRKIT_HEADER_REFERENCE
    bx lr
.global menu_text_measure
.type menu_text_measure, %function
menu_text_measure:
    /* r7 is the text ID and r5 the view. A text that menu.c gives
       (menu_text_override) replaces the table entry: the effect name in the
       title of a GRKit parameter page, or a settings page text. Bit 0 of the
       result asks for the font of the menu language. */
    push {r0-r3, r12, lr}
    mov r0, r5
    mov r1, r7
    bl menu_text_override
    movs r1, r0
    beq measure_table
    bic r7, r1, #1
    tst r1, #1
    beq measure_override_done
    bl menu_table_index
    mov r9, r0
measure_override_done:
    pop {r0-r3, r12, lr}
    b measure_resume
measure_table:
    pop {r0-r3, r12, lr}
    ldr r7, [r3, r7, lsl #2]
    push {r0-r3, lr}
    ldr r0, =GRKIT_HEADER_REFERENCE
    ldr r1, [r0, #GRKIT_HOST_MENU_LEVEL]
    cmp r1, #0
    beq measure_done
    ldr r1, [r0, #GRKIT_HOST_MENU_CONTROLLER]
    ldr r2, [r1, #ADJ_TITLE]
    cmp r5, r2
    addeq r7, r0, #GRKIT_HOST_MENU_TITLE
    beq measure_language
    ldr r2, [r1, #ADJ_DETAIL]
    cmp r5, r2
    bne measure_done
    add r7, r0, #GRKIT_HOST_MENU_DETAIL
measure_language:
    /* r9 is the language table index, which selects the font. menu.c picks
       the index of the text language. r12 may be live after the hook. */
    push {r12}
    bl menu_table_index
    mov r9, r0
    pop {r12}
measure_done:
    pop {r0-r3, lr}
measure_resume:
    ldr pc, =HOOK_MENU_TEXT_MEASURE_RESUME
.global menu_text_draw
.type menu_text_draw, %function
menu_text_draw:
    /* r7 is the text ID, r4 the view, r3 the table, and r0 the language table
       index. As at the measure hook, a text that menu.c gives replaces the
       table entry. It replaces the saved r3, so the pop loads it. */
    push {r0-r3, r12, lr}
    mov r0, r4
    mov r1, r7
    bl menu_text_override
    movs r1, r0
    beq draw_table
    bic r2, r1, #1
    str r2, [sp, #12]
    tst r1, #1
    beq draw_override_done
    bl menu_table_index
    str r0, [sp]
draw_override_done:
    pop {r0-r3, r12, lr}
    b draw_resume
draw_table:
    pop {r0-r3, r12, lr}
    ldr r3, [r3, r7, lsl #2]
    push {r1, r2, r12, lr}
    ldr r12, =GRKIT_HEADER_REFERENCE
    ldr r1, [r12, #GRKIT_HOST_MENU_LEVEL]
    cmp r1, #0
    beq draw_done
    ldr r1, [r12, #GRKIT_HOST_MENU_CONTROLLER]
    ldr r2, [r1, #ADJ_TITLE]
    cmp r4, r2
    addeq r3, r12, #GRKIT_HOST_MENU_TITLE
    beq draw_language
    ldr r2, [r1, #ADJ_DETAIL]
    cmp r4, r2
    bne draw_done
    add r3, r12, #GRKIT_HOST_MENU_DETAIL
draw_language:
    /* r0 is the language table index, as at the measure hook. */
    push {r3, lr}
    bl menu_table_index
    pop {r3, lr}
draw_done:
    pop {r1, r2, r12, lr}
draw_resume:
    ldr pc, =HOOK_MENU_TEXT_DRAW_RESUME
.global menu_event_original
.type menu_event_original, %function
menu_event_original:
    .inst HOOK_MENU_EVENT_STOCK
    ldr pc, =HOOK_MENU_EVENT_RESUME
.global menu_exit_original
.type menu_exit_original, %function
menu_exit_original:
    .inst HOOK_MENU_EXIT_STOCK
    ldr pc, =HOOK_MENU_EXIT_RESUME
.global menu_destroy_original
.type menu_destroy_original, %function
menu_destroy_original:
    mov r12, sp
    ldr pc, =HOOK_MENU_DESTROY_RESUME
.global menu_refresh_original
.type menu_refresh_original, %function
menu_refresh_original:
    mov r12, sp
    ldr pc, =HOOK_MENU_REFRESH_RESUME
.global menu_changed_original
.type menu_changed_original, %function
menu_changed_original:
    mov r12, sp
    ldr pc, =HOOK_MENU_CHANGED_RESUME
.global menu_apply_original
.type menu_apply_original, %function
menu_apply_original:
    mov r12, sp
    ldr pc, =HOOK_MENU_APPLY_RESUME
.ltorg
#ifdef HOOK_MENU_ICON_WIDTH
.global menu_icon_width
.type menu_icon_width, %function
menu_icon_width:
    /* A private icon gives the width of its descriptor (u16 at +0). */
    push {r1-r3, lr}
    mov r0, r1
    bl menu_icon
    cmp r0, #0
    ldrhne r0, [r0]
    pop {r1-r3, lr}
    bxne lr
    movw r3, #670
    ldr pc, =HOOK_MENU_ICON_WIDTH_RESUME
.global menu_icon_height
.type menu_icon_height, %function
menu_icon_height:
    /* And the height (u16 at +2). */
    push {r1-r3, lr}
    mov r0, r1
    bl menu_icon
    cmp r0, #0
    ldrhne r0, [r0, #2]
    pop {r1-r3, lr}
    bxne lr
    movw r3, #670
    ldr pc, =HOOK_MENU_ICON_HEIGHT_RESUME
.global menu_icon_guard
.type menu_icon_guard, %function
menu_icon_guard:
    push {r0, r2, r3, lr}
    mov r0, r3
    bl menu_icon
    cmp r0, #0
    pop {r0, r2, r3, lr}
    movwne r1, #65535
    movweq r1, #670
    ldr pc, =HOOK_MENU_ICON_GUARD_RESUME
.global menu_icon_descriptor
.type menu_icon_descriptor, %function
menu_icon_descriptor:
    push {r0-r5, r12, lr}
    mrs r4, cpsr
    mov r0, r3
    bl menu_icon
    mov r5, r0
    pop {r0-r3}
    cmp r5, #0
    movne r3, r5
    ldreq r3, [r2, r3, lsl #2]
    msr APSR_nzcvq, r4
    pop {r4, r5, r12, lr}
    ldr pc, =HOOK_MENU_ICON_DESCRIPTOR_RESUME
.ltorg
#endif

#ifdef HOOK_MENU_NATIVE_ADJ_APPLY
/* Native pages apply each highlighted Image Control immediately. Preview it in
   the live view (GRKIT_HOST_PREVIEW = 1) and keep the private selection until a native OK,
   or a half-press on the ADJ slot with another type (runtime/menu.c: native_ic_chosen). */
.macro NATIVE_APPLY name, resume
.global \name
.type \name, %function
\name:
    push {r0-r2, r12}
    mrs r12, cpsr
    ldr r0, =GRKIT_HEADER_REFERENCE
    ldr r1, [r0, #GRKIT_HOST_MENU_REBUILDING]
    cmp r1, #0
    moveq r2, #1
    streq r2, [r0, #GRKIT_HOST_PREVIEW]
    msr APSR_nzcvq, r12
    pop {r0-r2, r12}
    mov r12, sp
    ldr pc, =\resume
.endm
NATIVE_APPLY menu_native_adj_apply, HOOK_MENU_NATIVE_ADJ_APPLY_RESUME
NATIVE_APPLY menu_native_dialog_apply, HOOK_MENU_NATIVE_DIALOG_APPLY_RESUME

/* OK on the native Image Control page keeps its value and disables the private
   effect. Cancel and shooting exits keep the private effect. */
.global menu_native_page_event
.type menu_native_page_event, %function
menu_native_page_event:
    push {r0, r2}
    ldrh r2, [r1]
    cmp r2, #EV_CONFIRM
    ldr r0, =GRKIT_HEADER_REFERENCE
    moveq r2, #0
    streq r2, [r0, #GRKIT_HOST_ACTIVE]
    streq r2, [r0, #GRKIT_HOST_PREVIEW]
    /* A change of the saved effect (GRKIT_STATE_CHANGED). */
    ldreq r2, [r0, #GRKIT_HOST_STATE_CHANGES]
    addeq r2, r2, #1
    streq r2, [r0, #GRKIT_HOST_STATE_CHANGES]
    pop {r0, r2}
    mov r12, sp
    ldr pc, =HOOK_MENU_NATIVE_PAGE_EVENT_RESUME

/* Leaving the native Image Control page ends its live-view preview. */
.global menu_native_page_exit
.type menu_native_page_exit, %function
menu_native_page_exit:
    push {r0}
    ldr r12, =GRKIT_HEADER_REFERENCE
    mov r0, #0
    str r0, [r12, #GRKIT_HOST_PREVIEW]
    pop {r0}
    mov r12, sp
    ldr pc, =HOOK_MENU_NATIVE_PAGE_EXIT_RESUME
.ltorg
#endif

#ifdef HOOK_MENU_PLAYBACK_ICON
/* Playback DISP: keep the native Image Control icon, or show the private icon
   for the code recorded at capture. Replaces the BL to the icon getter, which
   ignores its arguments and returns an icon ID. */
.global menu_playback_icon
.type menu_playback_icon, %function
menu_playback_icon:
    push {r4, lr}
    ldr r12, =HOOK_MENU_PLAYBACK_ICON_TARGET
    blx r12
    cmp r0, #0
    bleq menu_playback_private
    pop {r4, pc}
.ltorg
#endif

#ifdef HOOK_MENU_PLAYBACK_DETAIL
/* Playback detail: show a GRKit photo's recorded adjustments as Standard
   parameters. Replaces the BL to the type getter (r0 = metadata singleton,
   r1 = type byte), which fails for non-native tags. Key 0x25 at METADATA_TONE
   holds such a tag as 0x10000 | (tag - 0x100). GRKit codes have bit 15 set. */
.global menu_playback_detail
.type menu_playback_detail, %function
menu_playback_detail:
    push {r0, r1, r4, lr}
    ldr r12, =HOOK_MENU_PLAYBACK_DETAIL_TARGET
    blx r12
    cmp r0, #0
    bne detail_done
    ldr r2, [sp]
    ldr r2, [r2, #METADATA_TONE]
    lsr r3, r2, #16
    cmp r3, #1
    bne detail_done
    add r2, r2, #0x100
    tst r2, #0x8000
    beq detail_done
    ldr r1, [sp, #4]
    mov r2, #0xb
    strb r2, [r1]
    mov r0, #1
detail_done:
    add sp, sp, #8
    pop {r4, pc}
.ltorg
#endif

/* Native touch thunks return early for the saved slot, even in private mode. */
.macro NATIVE_TOUCH slot
.global menu_native_touch_\slot
.type menu_native_touch_\slot, %function
menu_native_touch_\slot:
    mov r1, #\slot
    b menu_native_touch
.endm
NATIVE_TOUCH 0
NATIVE_TOUCH 1
NATIVE_TOUCH 2
NATIVE_TOUCH 3
NATIVE_TOUCH 4

#ifdef HOOK_MENU_VIEWFINDER_ICON
/* Preserve the native mapper, then substitute the active private still icon. */
.global menu_viewfinder_icon
.type menu_viewfinder_icon, %function
menu_viewfinder_icon:
    push {r4,lr}
    ldr r12,=HOOK_MENU_VIEWFINDER_ICON_TARGET
    blx r12
    ldrb r1,[r4,#LIVEVIEW_MOVIE]
    bl menu_viewfinder_icon_select
    pop {r4,pc}
.ltorg
#endif

#ifdef HOOK_MENU_ICON_LOOKUP
/* GR IV icon lookup (id in r0, returns a descriptor). A private ID returns its
   GRKit descriptor. Other IDs continue with the native lookup. */
.global menu_icon_lookup
.type menu_icon_lookup, %function
menu_icon_lookup:
    push {r1-r3, r12, lr}
    push {r0}
    bl menu_icon
    cmp r0, #0
    addne sp, sp, #4
    popne {r1-r3, r12, pc}
    pop {r0}
    pop {r1-r3, r12, lr}
    mov r12, sp
    ldr pc, =HOOK_MENU_ICON_LOOKUP_RESUME
/* GR IV icon draw: replaces the limit check of the icon ID in r7, `cmp r7, r2`
   with the native limit in r2, or `cmp r7, #NATIVE_ICON_LIMIT` when the
   target defines it. A private ID passes the check: with an immediate limit,
   the native branch after the check is `bhi` or `bhs`, and `cmn r7, #0`
   clears C, so neither is taken. */
.global menu_icon_limit
.type menu_icon_limit, %function
menu_icon_limit:
    push {r0-r3, r12, lr}
    mov r0, r7
    bl menu_icon
    cmp r0, #0
    pop {r0-r3, r12, lr}
#ifdef NATIVE_ICON_LIMIT
    beq 1f
    cmn r7, #0
    ldr pc, =HOOK_MENU_ICON_LIMIT_RESUME
1:  cmp r7, #NATIVE_ICON_LIMIT
#else
    movwne r2, #0xffff
    cmp r7, r2
#endif
    ldr pc, =HOOK_MENU_ICON_LIMIT_RESUME
/* GR IV icon draw: replaces `ldr r3, [r0, r7, lsl #2]` (table entry). A private
   ID uses its GRKit descriptor, whose first byte is nonzero. */
.global menu_icon_entry
.type menu_icon_entry, %function
menu_icon_entry:
    push {r0-r2, r12, lr}
    mov r0, r7
    bl menu_icon
    movs r3, r0
    pop {r0-r2, r12, lr}
    ldreq r3, [r0, r7, lsl #2]
    ldr pc, =HOOK_MENU_ICON_ENTRY_RESUME
.ltorg
#endif

#ifdef HOOK_MENU_SCALE_METERS
/* The manual focus scale in feet (runtime/distance.h). Each replaces the BL
   to IconView::SetIcon(view, id) of one label of the normal scale: the unit,
   then 5, 3, 1, and 0.3 m. menu_scale_icon gives the icon of the label. */
.macro SCALE_ICON name, site, target
.global \name
.type \name, %function
\name:
    push {r0, r2, r3, lr}
    mov r0, #\site
    bl menu_scale_icon
    mov r1, r0
    pop {r0, r2, r3, lr}
    ldr pc, =\target
.endm
SCALE_ICON menu_scale_meters, 0, HOOK_MENU_SCALE_METERS_TARGET
SCALE_ICON menu_scale_five, 1, HOOK_MENU_SCALE_FIVE_TARGET
SCALE_ICON menu_scale_three, 2, HOOK_MENU_SCALE_THREE_TARGET
SCALE_ICON menu_scale_one, 3, HOOK_MENU_SCALE_ONE_TARGET
SCALE_ICON menu_scale_tenth, 4, HOOK_MENU_SCALE_TENTH_TARGET
.ltorg
/* The entry of the update of a manual focus scale (r0), which replaces its
   first instruction, `mov r12, sp`: menu_scale_update sets the icons again
   after a change of the unit. */
.global menu_scale_update_entry
.type menu_scale_update_entry, %function
menu_scale_update_entry:
    push {r0-r3, r12, lr}
    bl menu_scale_update
    pop {r0-r3, r12, lr}
    mov r12, sp
    ldr pc, =HOOK_MENU_SCALE_UPDATE_ENTRY_RESUME
/* The entry of the string view text setter (view r0, text ID r1), which
   replaces its first instruction, the load of the current text ID that the
   setter compares with r1. A Snap distance that menu_string_text lays out
   again loads an ID that no text has, so the setter lays it out. */
.global menu_string_text_entry
.type menu_string_text_entry, %function
menu_string_text_entry:
    push {r0-r3, r12, lr}
    bl menu_string_text
    str r0, [sp, #16]
    pop {r0-r3, r12, lr}
    ldrh r3, [r0, #STRING_VIEW_TEXT]
    cmp r12, #0
    movne r3, #0x10000
    ldr pc, =HOOK_MENU_STRING_TEXT_ENTRY_RESUME
.ltorg
#endif

#ifdef HOOK_MENU_BATTERY_MODE
/* Simplified Info. Battery (runtime/manage.h). Replaces `cmp r3, #3` of
   UpdateViewBattery of LiveViewController, where r3 is the display mode that
   DISP selects: 0 full, 1 simple, 2 no information, 3 display off. The jump
   table after it shows the battery icon at each level in mode 0, and only a
   low battery in modes 1 and 2. With the setting on, the simple information
   takes the entry of the full information. The live view calls this at each
   update of its information. */
.global menu_battery_mode
.type menu_battery_mode, %function
menu_battery_mode:
    cmp r3, #1
    bne 1f
    push {r0-r3, r12, lr}
    bl menu_battery_simple
    cmp r0, #0
    pop {r0-r3, r12, lr}
    movne r3, #0
1:  cmp r3, #3
    ldr pc, =HOOK_MENU_BATTERY_MODE_RESUME
.ltorg
#endif

#ifdef HOOK_MENU_BATTERY_ICON
/* Battery Percentage (runtime/battery_percent.h). Replaces `cmp r1, #1` at the
   entry of GetBatteryIcon, where r1 is the source of the power, 1 for the
   battery, and r2 is the native level. A private icon ID returns at once. */
.global menu_battery_icon
.type menu_battery_icon, %function
menu_battery_icon:
    cmp r1, #1
    bne 1f
    push {r0-r3, r12, lr}
    mov r0, r2
    bl menu_battery_percent_icon
    cmp r0, #0
    addne sp, sp, #4
    popne {r1-r3, r12, pc}
    pop {r0-r3, r12, lr}
    cmp r1, #1
1:  ldr pc, =HOOK_MENU_BATTERY_ICON_RESUME
.ltorg
#endif

#ifdef HOOK_MENU_GOODBYE
/* Custom Picture of Shutdown Screen (runtime/goodbye.h). */
.global menu_goodbye
.type menu_goodbye, %function
menu_goodbye:
    push {r0-r3, r4, r5, r12, lr}
#if FW_GOODBYE_INDEXES
    /* Replaces `ldr r1, [ip, r1, lsl #2]` of the function that makes the
       playback request of a picture of the JPEG table: r1 is the index of
       the picture and ip the table. The record of the card picture takes
       the place of the record of a picture of the power-off. */
    mov r0, r1
    bl menu_goodbye_record
    cmp r0, #0
    strne r0, [sp, #4]
    pop {r0-r3, r4, r5, r12, lr}
    ldreq r1, [r12, r1, lsl #2]
    ldr pc, =HOOK_MENU_GOODBYE_RESUME
#else
    /* Replaces the BL of the GoodBye controller to the ending screen
       service, which gives the picture of the power-off: r1 is the path
       buffer, r2 the place of the width, and r3 that of the height. The
       controller does not read what the service returns. */
    mov r0, r1
    mov r1, r2
    mov r2, r3
    bl menu_goodbye_select
    cmp r0, #0
    pop {r0-r3, r4, r5, r12, lr}
    ldrne pc, =HOOK_MENU_GOODBYE_RESUME
    ldr lr, =HOOK_MENU_GOODBYE_RESUME
    ldr pc, =HOOK_MENU_GOODBYE_TARGET
#endif
.ltorg
#endif

#ifdef HOOK_MENU_GOODBYE_TEXT_0
/* Show Text of Shutdown Screen (runtime/goodbye.h). Each hook replaces the first
   instruction, `mov r12, sp`, of a function of the GoodBye controller, r0,
   that shows the text over the picture of the power-off: the shots of
   today, or those with the total and the firmware version. */
.macro GOODBYE_TEXT index, resume
.global menu_goodbye_text_\index
.type menu_goodbye_text_\index, %function
menu_goodbye_text_\index:
    push {r0-r3, r4, r5, r12, lr}
    bl menu_goodbye_text_hide
    cmp r0, #0
    pop {r0-r3, r4, r5, r12, lr}
    bxne lr
    mov r12, sp
    ldr pc, =\resume
.endm
GOODBYE_TEXT 0, HOOK_MENU_GOODBYE_TEXT_0_RESUME
GOODBYE_TEXT 1, HOOK_MENU_GOODBYE_TEXT_1_RESUME
.ltorg
#endif

/* The native parameter page edits the adjustments of a GRKit effect while
   GRKIT_HOST_PARAMETERS holds its record (menu.c). Each hook replaces the
   first instruction, `mov r12, sp`, of an Image Control model getter or setter
   of one Standard adjustment. Only the parameter page calls them. */
.macro PARAMETER_GET index, resume
.global menu_parameter_get_\index
.type menu_parameter_get_\index, %function
/* The getter has no arguments and returns the native value. */
menu_parameter_get_\index:
    push {r1-r3, lr}
    mov r0, #\index
    bl menu_parameter_get
    subs r0, r0, #1
    popge {r1-r3, pc}
    pop {r1-r3, lr}
    mov r12, sp
    ldr pc, =\resume
.endm
.macro PARAMETER_SET index, resume
.global menu_parameter_set_\index
.type menu_parameter_set_\index, %function
/* r0 = the model, r1 = the native value. The setter returns nothing. */
menu_parameter_set_\index:
    push {r0-r3, r12, lr}
    mov r0, #\index
    bl menu_parameter_set
    cmp r0, #0
    pop {r0-r3, r12, lr}
    bxne lr
    mov r12, sp
    ldr pc, =\resume
.endm
PARAMETER_GET 0, HOOK_MENU_PARAMETER_GET_0_RESUME
PARAMETER_GET 1, HOOK_MENU_PARAMETER_GET_1_RESUME
PARAMETER_GET 2, HOOK_MENU_PARAMETER_GET_2_RESUME
PARAMETER_GET 3, HOOK_MENU_PARAMETER_GET_3_RESUME
PARAMETER_GET 4, HOOK_MENU_PARAMETER_GET_4_RESUME
PARAMETER_GET 5, HOOK_MENU_PARAMETER_GET_5_RESUME
PARAMETER_GET 6, HOOK_MENU_PARAMETER_GET_6_RESUME
PARAMETER_GET 7, HOOK_MENU_PARAMETER_GET_7_RESUME
PARAMETER_GET 8, HOOK_MENU_PARAMETER_GET_8_RESUME
#ifdef HOOK_MENU_PARAMETER_GET_9_RESUME
/* Toning, the row of PARAMETER_TONING_KIND (runtime/toning.h). */
PARAMETER_GET 9, HOOK_MENU_PARAMETER_GET_9_RESUME
#endif
.ltorg
PARAMETER_SET 0, HOOK_MENU_PARAMETER_SET_0_RESUME
PARAMETER_SET 1, HOOK_MENU_PARAMETER_SET_1_RESUME
PARAMETER_SET 2, HOOK_MENU_PARAMETER_SET_2_RESUME
PARAMETER_SET 3, HOOK_MENU_PARAMETER_SET_3_RESUME
PARAMETER_SET 4, HOOK_MENU_PARAMETER_SET_4_RESUME
PARAMETER_SET 5, HOOK_MENU_PARAMETER_SET_5_RESUME
PARAMETER_SET 6, HOOK_MENU_PARAMETER_SET_6_RESUME
PARAMETER_SET 7, HOOK_MENU_PARAMETER_SET_7_RESUME
PARAMETER_SET 8, HOOK_MENU_PARAMETER_SET_8_RESUME
#ifdef HOOK_MENU_PARAMETER_SET_9_RESUME
PARAMETER_SET 9, HOOK_MENU_PARAMETER_SET_9_RESUME
#endif
.ltorg

/* Replace the BL to the native value read of a list row of the page. The
   read keeps its arguments, so a native read is a tail call. */
.macro PARAMETER_ROW index, target
.global menu_parameter_row_\index
.type menu_parameter_row_\index, %function
menu_parameter_row_\index:
    push {r0-r4, lr}
    mov r0, #\index
    bl menu_parameter_get
    subs r4, r0, #1
    movge r0, r4
    addge sp, sp, #4
    popge {r1-r4, pc}
    pop {r0-r4, lr}
    ldr r12, =\target
    bx r12
.endm
PARAMETER_ROW 0, HOOK_MENU_PARAMETER_ROW_0_TARGET
PARAMETER_ROW 1, HOOK_MENU_PARAMETER_ROW_1_TARGET
PARAMETER_ROW 2, HOOK_MENU_PARAMETER_ROW_2_TARGET
PARAMETER_ROW 3, HOOK_MENU_PARAMETER_ROW_3_TARGET
PARAMETER_ROW 4, HOOK_MENU_PARAMETER_ROW_4_TARGET
PARAMETER_ROW 5, HOOK_MENU_PARAMETER_ROW_5_TARGET
PARAMETER_ROW 6, HOOK_MENU_PARAMETER_ROW_6_TARGET
PARAMETER_ROW 7, HOOK_MENU_PARAMETER_ROW_7_TARGET
PARAMETER_ROW 8, HOOK_MENU_PARAMETER_ROW_8_TARGET
#ifdef HOOK_MENU_PARAMETER_ROW_9_TARGET
PARAMETER_ROW 9, HOOK_MENU_PARAMETER_ROW_9_TARGET
#endif
.ltorg

/* Replace the call of the slider setup of a row to the native default of the
   type, which places the marker of the slider. The read keeps its arguments,
   so a native read is a tail call. */
.macro PARAMETER_MARK index, target
.global menu_parameter_mark_\index
.type menu_parameter_mark_\index, %function
menu_parameter_mark_\index:
    push {r0-r4, lr}
    mov r0, #\index
    bl menu_parameter_mark
    subs r4, r0, #1
    movge r0, r4
    addge sp, sp, #4
    popge {r1-r4, pc}
    pop {r0-r4, lr}
    ldr r12, =\target
    bx r12
.endm
#ifdef HOOK_MENU_PARAMETER_MARK_0
PARAMETER_MARK 0, HOOK_MENU_PARAMETER_MARK_0_TARGET
PARAMETER_MARK 1, HOOK_MENU_PARAMETER_MARK_1_TARGET
PARAMETER_MARK 2, HOOK_MENU_PARAMETER_MARK_2_TARGET
PARAMETER_MARK 3, HOOK_MENU_PARAMETER_MARK_3_TARGET
PARAMETER_MARK 4, HOOK_MENU_PARAMETER_MARK_4_TARGET
PARAMETER_MARK 5, HOOK_MENU_PARAMETER_MARK_5_TARGET
PARAMETER_MARK 6, HOOK_MENU_PARAMETER_MARK_6_TARGET
PARAMETER_MARK 7, HOOK_MENU_PARAMETER_MARK_7_TARGET
PARAMETER_MARK 8, HOOK_MENU_PARAMETER_MARK_8_TARGET
.ltorg
#endif
#ifdef HOOK_MENU_PARAMETER_MARK_9
PARAMETER_MARK 9, HOOK_MENU_PARAMETER_MARK_9_TARGET
/* The call of the Toning row to the slider setup: the arguments go on to
   menu_parameter_toning_slider (menu.c), which calls the setup. */
.global menu_parameter_toning_init
.type menu_parameter_toning_init, %function
menu_parameter_toning_init:
    b menu_parameter_toning_slider
/* The end of the Toning row text, which asks for the native text of a value. r1 =
   the text. The row text returns the length of the text. */
.global menu_parameter_toning_text
.type menu_parameter_toning_text, %function
menu_parameter_toning_text:
    push {r0-r3, r12, lr}
    mov r0, r1
    bl menu_parameter_toning_label
    cmp r0, #0
    strne r0, [sp]
    pop {r0-r3, r12, lr}
    bxne lr
    ldr r12, =HOOK_MENU_PARAMETER_TONING_TEXT_TARGET
    bx r12
.ltorg
#endif

#ifdef HOOK_MENU_PARAMETER_SET_10_RESUME
/* Partial Color of a monochrome effect, on the Filter Effect row of
   PARAMETER_KEEP_KIND (runtime/keep_color.h): the model setter, the BL of
   the slider to the model getter of its current value, the BL of the slider
   setup to the native default, and the BL of the setup to FW_SLIDER_INIT.
   The model getter itself keeps the native value, so the Fn hint and Fn,
   which open the native custom filter, stay off: the page shows Standard. */
PARAMETER_SET 10, HOOK_MENU_PARAMETER_SET_10_RESUME
PARAMETER_ROW 10, HOOK_MENU_PARAMETER_ROW_10_TARGET
PARAMETER_MARK 10, HOOK_MENU_PARAMETER_MARK_10_TARGET
.global menu_parameter_filter_init
.type menu_parameter_filter_init, %function
menu_parameter_filter_init:
    b menu_parameter_filter_slider
/* The end of the Filter Effect row text, a branch to the native text of a
   value. r1 = the text. The row text returns the length of the text. */
.global menu_parameter_filter_text
.type menu_parameter_filter_text, %function
menu_parameter_filter_text:
    push {r0-r3, r12, lr}
    mov r0, r1
    bl menu_parameter_filter_label
    cmp r0, #0
    strne r0, [sp]
    pop {r0-r3, r12, lr}
    bxne lr
    ldr r12, =HOOK_MENU_PARAMETER_FILTER_TEXT_TARGET
    bx r12
.ltorg

/* The reads of the row table of the page (menu.c: menu_parameter_rows).
   Each replaces one instruction that uses the native table base in a
   register: `load` gives dst = the word of entry index of the table, and
   `address` gives dst = the address of that entry. The table comes from
   menu_parameter_rows. Registers other than dst and lr keep their values;
   the flags do not. r0-r3 and r12 are read from and written to their saved
   slots, and r4-r11 directly, which the C call keeps. */
.macro ROWS_READ out, reg
.ifc \reg,r0
    ldr \out, [sp, #0]
.else
.ifc \reg,r1
    ldr \out, [sp, #4]
.else
.ifc \reg,r2
    ldr \out, [sp, #8]
.else
.ifc \reg,r3
    ldr \out, [sp, #12]
.else
.ifc \reg,ip
    ldr \out, [sp, #16]
.else
    mov \out, \reg
.endif
.endif
.endif
.endif
.endif
.endm
.macro ROWS_WRITE reg
.ifc \reg,r0
    str r0, [sp, #0]
.else
.ifc \reg,r1
    str r0, [sp, #4]
.else
.ifc \reg,r2
    str r0, [sp, #8]
.else
.ifc \reg,r3
    str r0, [sp, #12]
.else
.ifc \reg,ip
    str r0, [sp, #16]
.else
    mov \reg, r0
.endif
.endif
.endif
.endif
.endif
.endm
.macro PARAMETER_ROWS name, kind, dst, base, index
.global \name
.type \name, %function
\name:
    push {r0-r3, ip, lr}
    ROWS_READ r0, \base
    bl menu_parameter_rows
    ROWS_READ r1, \index
.ifc \kind,load
    ldr r0, [r0, r1, lsl #3]
.else
    add r0, r0, r1, lsl #3
.endif
    ROWS_WRITE \dst
    pop {r0-r3, ip, pc}
.endm
PARAMETER_ROWS menu_parameter_rows_0, PARAMETER_ROWS_0
PARAMETER_ROWS menu_parameter_rows_1, PARAMETER_ROWS_1
PARAMETER_ROWS menu_parameter_rows_2, PARAMETER_ROWS_2
PARAMETER_ROWS menu_parameter_rows_3, PARAMETER_ROWS_3

/* The native row has five levels, and the page maps a level to a value and
   back through a table of five values. Partial Color has a level for each color
   and its value is its level: the BL after the read of the current value to
   the native map of a value to a level (r0 = the value), and the load of the
   value of level r6 before the call of the model setter. */
.global menu_parameter_keep_level
.type menu_parameter_keep_level, %function
menu_parameter_keep_level:
    push {r0-r4, lr}
    bl menu_parameter_keep_session
    cmp r0, #0
    pop {r0-r4, lr}
    bxne lr
    ldr r12, =HOOK_MENU_PARAMETER_KEEP_LEVEL_TARGET
    bx r12
.global menu_parameter_keep_value
.type menu_parameter_keep_value, %function
menu_parameter_keep_value:
    push {r0, r2, r3, r4, r12, lr}
    bl menu_parameter_keep_session
    cmp r0, #0
    pop {r0, r2, r3, r4, r12, lr}
    movne r1, r6
    ldrbeq r1, [r3, r6]
    bx lr
.ltorg
#endif

#ifdef HOOK_MENU_DEVELOP_KINDS
/* The parameter page of the development (menu.c: menu_develop_toning_base).
   The call of the page to the base kind of its type: r0 = the page, r1 = the
   type; the base kind goes on to menu_develop_toning_base. */
.global menu_develop_kinds
.type menu_develop_kinds, %function
menu_develop_kinds:
    push {r4, lr}
    ldr r12, =HOOK_MENU_DEVELOP_KINDS_TARGET
    blx r12
    bl menu_develop_toning_base
    pop {r4, pc}
/* The call of the slider setup of a row to the native default of the type, as
   on the page of a record (PARAMETER_MARK). */
.macro DEVELOP_MARK index, target
.global menu_develop_mark_\index
.type menu_develop_mark_\index, %function
menu_develop_mark_\index:
    push {r0-r4, lr}
    mov r0, #\index
    bl menu_develop_mark
    subs r4, r0, #1
    movge r0, r4
    addge sp, sp, #4
    popge {r1-r4, pc}
    pop {r0-r4, lr}
    ldr r12, =\target
    bx r12
.endm
DEVELOP_MARK 0, HOOK_MENU_DEVELOP_MARK_0_TARGET
DEVELOP_MARK 1, HOOK_MENU_DEVELOP_MARK_1_TARGET
DEVELOP_MARK 2, HOOK_MENU_DEVELOP_MARK_2_TARGET
DEVELOP_MARK 3, HOOK_MENU_DEVELOP_MARK_3_TARGET
DEVELOP_MARK 4, HOOK_MENU_DEVELOP_MARK_4_TARGET
DEVELOP_MARK 5, HOOK_MENU_DEVELOP_MARK_5_TARGET
DEVELOP_MARK 6, HOOK_MENU_DEVELOP_MARK_6_TARGET
DEVELOP_MARK 7, HOOK_MENU_DEVELOP_MARK_7_TARGET
DEVELOP_MARK 8, HOOK_MENU_DEVELOP_MARK_8_TARGET
DEVELOP_MARK 9, HOOK_MENU_DEVELOP_MARK_9_TARGET
.ltorg
/* The call of the Toning row of the development to the slider setup. */
.global menu_develop_toning_init
.type menu_develop_toning_init, %function
menu_develop_toning_init:
    b menu_develop_toning_slider
/* The entry of the model setter of Toning in the development (r0 = the
   model, r1 = the value). The native setter refuses Standard, so the core
   stores the value of an effect with Toning and the model updates as after
   a native store (menu.c: menu_develop_toning_store). Then the curves of the
   development follow the set (menu.c: menu_develop_toning_changed). */
.global menu_develop_toning_set
.type menu_develop_toning_set, %function
menu_develop_toning_set:
    push {r0, r1, r4, lr}
    bl menu_develop_toning_store
    cmp r0, #0
    pop {r0, r1}
    beq 2f
    ldr r12, =FW_DEVELOP_TONING_UPDATE
    blx r12
    b 3f
2:
    bl 1f
3:
    bl menu_develop_toning_changed
    pop {r4, pc}
1:
    .inst HOOK_MENU_DEVELOP_TONING_SET_STOCK
    ldr pc, =HOOK_MENU_DEVELOP_TONING_SET_RESUME
/* The call of the Toning row text of the development to the native text of a
   value: r1 = the text, r2 = the value. */
.global menu_develop_toning_text
.type menu_develop_toning_text, %function
menu_develop_toning_text:
    push {r0-r3, r12, lr}
    mov r0, r1
    mov r1, r2
    bl menu_develop_toning_label
    cmp r0, #0
    strne r0, [sp]
    pop {r0-r3, r12, lr}
    bxne lr
    ldr r12, =HOOK_MENU_DEVELOP_TONING_TEXT_TARGET
    bx r12
.ltorg
#endif

#ifdef HOOK_MENU_DEVELOP_GET_10
/* Partial Color on the parameter page of the development (menu.c:
   menu_develop_keep_session). The reads of the row table of the page: the
   entry at table + 8 x index goes to menu_develop_rows, which can give
   another one. */
.macro DEVELOP_ROWS name, kind, dst, base, index
.global \name
.type \name, %function
\name:
    push {r0-r3, ip, lr}
    ROWS_READ r0, \base
    ROWS_READ r1, \index
    add r0, r0, r1, lsl #3
    bl menu_develop_rows
.ifc \kind,load
    ldr r0, [r0]
.endif
    ROWS_WRITE \dst
    pop {r0-r3, ip, pc}
.endm
#ifdef DEVELOP_ROWS_0
DEVELOP_ROWS menu_develop_rows_0, DEVELOP_ROWS_0
#endif
#ifdef DEVELOP_ROWS_1
DEVELOP_ROWS menu_develop_rows_1, DEVELOP_ROWS_1
#endif
#ifdef DEVELOP_ROWS_2
DEVELOP_ROWS menu_develop_rows_2, DEVELOP_ROWS_2
#endif
#ifdef DEVELOP_ROWS_3
DEVELOP_ROWS menu_develop_rows_3, DEVELOP_ROWS_3
#endif
#ifdef DEVELOP_ROWS_4
DEVELOP_ROWS menu_develop_rows_4, DEVELOP_ROWS_4
#endif
#ifdef DEVELOP_ROWS_5
DEVELOP_ROWS menu_develop_rows_5, DEVELOP_ROWS_5
#endif
#ifdef DEVELOP_ROWS_6
DEVELOP_ROWS menu_develop_rows_6, DEVELOP_ROWS_6
#endif
#ifdef DEVELOP_ROWS_7
DEVELOP_ROWS menu_develop_rows_7, DEVELOP_ROWS_7
#endif
#ifdef DEVELOP_ROWS_8
DEVELOP_ROWS menu_develop_rows_8, DEVELOP_ROWS_8
#endif
#ifdef DEVELOP_ROWS_9
DEVELOP_ROWS menu_develop_rows_9, DEVELOP_ROWS_9
#endif
#ifdef DEVELOP_ROWS_10
DEVELOP_ROWS menu_develop_rows_10, DEVELOP_ROWS_10
#endif
#ifdef DEVELOP_ROWS_11
DEVELOP_ROWS menu_develop_rows_11, DEVELOP_ROWS_11
#endif
#ifdef DEVELOP_ROWS_12
DEVELOP_ROWS menu_develop_rows_12, DEVELOP_ROWS_12
#endif
#ifdef DEVELOP_ROWS_13
DEVELOP_ROWS menu_develop_rows_13, DEVELOP_ROWS_13
#endif
#ifdef DEVELOP_ROWS_14
DEVELOP_ROWS menu_develop_rows_14, DEVELOP_ROWS_14
#endif
/* The entry of the model getter of the filter (r0 = the model). */
.global menu_develop_get_10
.type menu_develop_get_10, %function
menu_develop_get_10:
    push {r0-r3, r12, lr}
    bl menu_develop_keep_get
    subs r0, r0, #1
    strge r0, [sp]
    pop {r0-r3, r12, lr}
    bxge lr
    .inst HOOK_MENU_DEVELOP_GET_10_STOCK
    ldr pc, =HOOK_MENU_DEVELOP_GET_10_RESUME
/* The entry of the model setter of the filter (r0 = the model, r1 = the
   value). For Partial Color, the core stores the value and the model updates as
   after a native store; then the record follows the set (menu.c:
   menu_develop_keep_changed). */
.global menu_develop_set_10
.type menu_develop_set_10, %function
menu_develop_set_10:
    push {r0, r1, r4, lr}
    bl menu_develop_keep_store
    cmp r0, #0
    pop {r0, r1}
    beq 2f
    ldr r12, =FW_DEVELOP_FILTER_UPDATE
    blx r12
    b 3f
2:
    bl 1f
3:
    bl menu_develop_keep_changed
    pop {r4, pc}
1:
    .inst HOOK_MENU_DEVELOP_SET_10_STOCK
    ldr pc, =HOOK_MENU_DEVELOP_SET_10_RESUME
/* The entry of the map of a filter value to a level (r0 = the value): the
   level of a kept color is its value. */
.global menu_develop_keep_level
.type menu_develop_keep_level, %function
menu_develop_keep_level:
    push {r0-r3, r12, lr}
    bl menu_develop_keep_session
    cmp r0, #0
    pop {r0-r3, r12, lr}
    bxne lr
    mov r12, sp
    ldr pc, =HOOK_MENU_DEVELOP_KEEP_LEVEL_RESUME
/* The load of the value of a level from the table of filter values before
   the call of the model setter (DEVELOP_KEEP_VALUE: the value, the table,
   the level). */
.macro DEVELOP_KEEP_LOAD value, table, level
.global menu_develop_keep_value
.type menu_develop_keep_value, %function
menu_develop_keep_value:
    push {r0-r3, r12, lr}
    bl menu_develop_keep_session
    cmp r0, #0
    pop {r0-r3, r12, lr}
    movne \value, \level
    ldrbeq \value, [\table, \level]
    bx lr
.endm
DEVELOP_KEEP_LOAD DEVELOP_KEEP_VALUE
/* The call of the slider setup of the filter row to the native default of
   the type, whose mark shows Off for Partial Color, and to FW_SLIDER_INIT. */
.global menu_develop_mark_10
.type menu_develop_mark_10, %function
menu_develop_mark_10:
    push {r0-r3, r12, lr}
    bl menu_develop_keep_session
    cmp r0, #0
    pop {r0-r3, r12, lr}
    movne r0, #0
    bxne lr
    ldr r12, =HOOK_MENU_DEVELOP_MARK_10_TARGET
    bx r12
.global menu_develop_filter_init
.type menu_develop_filter_init, %function
menu_develop_filter_init:
    b menu_develop_filter_slider
/* The call of the filter row text to the native text of a value: r1 = the
   text, r2 = the value. */
.global menu_develop_filter_text
.type menu_develop_filter_text, %function
menu_develop_filter_text:
    push {r0-r3, r12, lr}
    mov r0, r1
    mov r1, r2
    bl menu_develop_filter_label
    cmp r0, #0
    strne r0, [sp]
    pop {r0-r3, r12, lr}
    bxne lr
    ldr r12, =HOOK_MENU_DEVELOP_FILTER_TEXT_TARGET
    bx r12
.ltorg
#endif

/* The page start method. r0 = the page. */
.global menu_parameter_start
.type menu_parameter_start, %function
menu_parameter_start:
    push {r0-r3, r12, lr}
    bl menu_parameter_page_start
    pop {r0-r3, r12, lr}
    mov r12, sp
    ldr pc, =HOOK_MENU_PARAMETER_START_RESUME

/* Replaces the BL to the method that reads the type and the set kinds of the
   page. r0 = the page. */
.global menu_parameter_kinds
.type menu_parameter_kinds, %function
menu_parameter_kinds:
    push {r4, lr}
    mov r4, r0
    ldr r12, =HOOK_MENU_PARAMETER_KINDS_TARGET
    blx r12
    mov r0, r4
    bl menu_parameter_page_kinds
    pop {r4, pc}

/* Replace the two BLs of the page start to the model method that loads the
   snapshot of the adjustments. r0 = the model. */
.macro PARAMETER_SNAPSHOT index, target
.global menu_parameter_snapshot_\index
.type menu_parameter_snapshot_\index, %function
menu_parameter_snapshot_\index:
    push {r4, lr}
    mov r4, r0
    ldr r12, =\target
    blx r12
    mov r0, r4
    bl menu_parameter_page_snapshot
    pop {r4, pc}
.endm
PARAMETER_SNAPSHOT 0, HOOK_MENU_PARAMETER_SNAPSHOT_0_TARGET
PARAMETER_SNAPSHOT 1, HOOK_MENU_PARAMETER_SNAPSHOT_1_TARGET

/* The page event handler. Replaces `ldrh r3, [r1]`, the event kind. r0 = the
   page, r1 = the event. */
.global menu_parameter_event
.type menu_parameter_event, %function
menu_parameter_event:
    ldrh r3, [r1]
    cmp r3, #DETAIL_EV_SUBPAGE
    bne parameter_event_resume
    push {r0-r3, r12, lr}
    bl menu_parameter_session
    cmp r0, #0
    pop {r0-r3, r12, lr}
    movne r0, #0
    bxne lr
parameter_event_resume:
    ldr pc, =HOOK_MENU_PARAMETER_EVENT_RESUME
.ltorg

/* The native settings page of a GRKit root row (menu.c). ChangeController
   entry: r1 is the controller that opens. */
.global menu_settings_change
.type menu_settings_change, %function
menu_settings_change:
    push {r0-r3, r12, lr}
    bl menu_settings_transition
    /* The C function gives the controller to change to, in r1, or 0: no
       change happens. */
    cmp r0, #0
    beq 1f
    str r0, [sp, #4]
    pop {r0-r3, r12, lr}
    .inst HOOK_MENU_SETTINGS_CHANGE_STOCK
    ldr pc, =HOOK_MENU_SETTINGS_CHANGE_RESUME
1:
    pop {r0-r3, r12, lr}
    bx lr

/* A touch of a tab icon of MENU (runtime/menu_tab.h). The C function gives the
   tab for the native method, or -1 when the touch is done. */
.global menu_tab_tap
.type menu_tab_tap, %function
menu_tab_tap:
    push {r0-r3, r12, lr}
    bl menu_tab_touched
    cmp r0, #0
    str r0, [sp, #4]
    pop {r0-r3, r12, lr}
    bxlt lr
    .inst HOOK_MENU_TAB_TAP_STOCK
    ldr pc, =HOOK_MENU_TAB_TAP_RESUME

/* The entry of the controller factory (r0 the factory, r1 the controller
   ID): the checkbox page of an options page (menu_check_controller), else
   the native factory. */
.global menu_check_factory
.type menu_check_factory, %function
menu_check_factory:
    push {r0-r3, r12, lr}
    bl menu_check_controller
    cmp r0, #0
    beq 1f
    add sp, sp, #4
    pop {r1-r3, r12, lr}
    bx lr
1:
    pop {r0-r3, r12, lr}
    .inst HOOK_MENU_CHECK_FACTORY_STOCK
    ldr pc, =HOOK_MENU_CHECK_FACTORY_RESUME

/* The options of the native file transfer in playback, with those of GRKit
   after them (runtime/wireless_playback.h). The camera reads them from a table row
   at r3: the count, when it builds the list and when the cursor goes down,
   the text of slot r4 of r8 options, and the member pointer that OK calls,
   which is 0 in a slot after the native options. For OK, r3 is 4 bytes before
   that pointer. */
.global menu_transfer_count
.type menu_transfer_count, %function
menu_transfer_count:
    .inst HOOK_MENU_TRANSFER_COUNT_STOCK
    push {r0-r3, r12, lr}
    mov r0, r3
    bl menu_wireless_option
    add r8, r8, r0
    pop {r0-r3, r12, pc}
.global menu_transfer_text
.type menu_transfer_text, %function
menu_transfer_text:
    .inst HOOK_MENU_TRANSFER_TEXT_STOCK
    cmp r6, #0
    bxne lr
    add r12, r4, #1
    cmp r12, r8
    ldreq r6, =SETTINGS_TITLE_TEXT
    add r12, r4, #2
    cmp r12, r8
    ldreq r6, =WIRELESS_OPTION_TEXT
    bx lr
.global menu_transfer_down
.type menu_transfer_down, %function
menu_transfer_down:
    push {r0-r3, r12, lr}
    mov r0, r3
    bl menu_wireless_option
    ldr r3, [sp, #12]
    .inst HOOK_MENU_TRANSFER_DOWN_STOCK
    add r3, r3, r0
    str r3, [sp, #12]
    pop {r0-r3, r12, pc}
.global menu_transfer_ok
.type menu_transfer_ok, %function
menu_transfer_ok:
    mov r12, r3
    .inst HOOK_MENU_TRANSFER_OK_STOCK
    cmp r2, #0
    bxne lr
    mov r1, r12
    ldr r2, =menu_wireless_direct
    mov r3, #0
    bx lr

/* The keyboard of the camera, which GRKit borrows for text
   (runtime/ui_keyboard.h). The copyright text load and store of
   SoftwareKeyboardController end in a tail call to the settings getter or
   setter, with the settings in r0 and the text of the keyboard in r1. While GRKit holds the keyboard, they take
   the GRKit text instead, and the stores return 1 as the setter does. */
.global menu_keyboard_load
.type menu_keyboard_load, %function
menu_keyboard_load:
    push {r0, r1, r12, lr}
    bl menu_keyboard_text_in
    cmp r0, #0
    pop {r0, r1, r12, lr}
    bxne lr
    ldr pc, =HOOK_MENU_KEYBOARD_LOAD_TARGET
.global menu_keyboard_store
.type menu_keyboard_store, %function
menu_keyboard_store:
    push {r0, r1, r12, lr}
    bl menu_keyboard_text_out
    cmp r0, #0
    pop {r0, r1, r12, lr}
    movne r0, #1
    bxne lr
    ldr pc, =HOOK_MENU_KEYBOARD_STORE_TARGET
/* The entry of the text length method (r0 the keyboard): the GRKit length,
   else the native method. */
#ifdef HOOK_MENU_WLAN_ENDS
/* The camera turns its wireless LAN off, with the model of its connections
   (runtime/wireless.h: menu_wireless_keeps_lan). */
.global menu_wlan_ends
.type menu_wlan_ends, %function
menu_wlan_ends:
    push {r0-r3, r12, lr}
    bl menu_wireless_keeps_lan
    cmp r0, #0
    pop {r0-r3, r12, lr}
    bxne lr
    .inst HOOK_MENU_WLAN_ENDS_STOCK
    ldr pc, =HOOK_MENU_WLAN_ENDS_RESUME
.ltorg
#endif

.global menu_keyboard_length
.type menu_keyboard_length, %function
menu_keyboard_length:
    push {r0-r3, r12, lr}
    bl menu_keyboard_limit
    cmp r0, #0
    beq 1f
    add sp, sp, #4
    pop {r1-r3, r12, pc}
1:
    pop {r0-r3, r12, lr}
    .inst HOOK_MENU_KEYBOARD_LENGTH_STOCK
    ldr pc, =HOOK_MENU_KEYBOARD_LENGTH_RESUME
.ltorg

#ifdef HOOK_MENU_INFO_UPDATE
/* The update of the camera information page (menu.c: menu_info_fill). The
   entry hook keeps r0 (the controller) and lr, and returns into
   menu_info_after: the stock prologue copies sp, so its epilogue restores
   this frame and returns here. */
.global menu_info_update
.type menu_info_update, %function
menu_info_update:
    push {r0, lr}
    ldr lr, =menu_info_after
    .inst HOOK_MENU_INFO_UPDATE_STOCK
    ldr pc, =HOOK_MENU_INFO_UPDATE_RESUME
menu_info_after:
    pop {r0, lr}
    push {r4, lr}
    bl menu_info_fill
    pop {r4, pc}
.ltorg
#endif

#ifdef HOOK_MENU_TIMER_DISPATCH
/* The dispatch of the expired timers of the App task (menu.c:
   menu_timers_due), before it reads its timer list. r0 is the timer
   service. */
.global menu_timer_dispatch
.type menu_timer_dispatch, %function
menu_timer_dispatch:
    push {r0-r3, r12, lr}
    bl menu_timers_due
    pop {r0-r3, r12, lr}
    .inst HOOK_MENU_TIMER_DISPATCH_STOCK
    ldr pc, =HOOK_MENU_TIMER_DISPATCH_RESUME
.ltorg
#endif

/* Each replaces the MOVT of the submenu kind table base with a BL, after the
   function has saved lr. The register gets the whole base. Other registers and
   the flags keep their values. A base in r0 to r3 goes to its saved slot. */
.macro SETTINGS_KINDS_SAVED name, slot
.global \name
.type \name, %function
\name:
    push {r0-r3, r12, lr}
    mrs r0, cpsr
    push {r0, r1}
    bl menu_settings_kinds
    str r0, [sp, #8+4*\slot]
    pop {r0, r1}
    msr APSR_nzcvq, r0
    pop {r0-r3, r12, pc}
.endm
.macro SETTINGS_KINDS_REGISTER name, register
.global \name
.type \name, %function
\name:
    push {r0-r3, r12, lr}
    mrs r0, cpsr
    push {r0, r1}
    bl menu_settings_kinds
    mov \register, r0
    pop {r0, r1}
    msr APSR_nzcvq, r0
    pop {r0-r3, r12, pc}
.endm
SETTINGS_KINDS_SAVED menu_settings_kinds_r3_0, 3
SETTINGS_KINDS_SAVED menu_settings_kinds_r2, 2
SETTINGS_KINDS_REGISTER menu_settings_kinds_r5, r5
/* The title of a submenu page: r0 holds its string view, which the next
   call sets to the title ID of the kind entry. The C function resets the
   view first. The base goes to the saved r3. */
.global menu_settings_kinds_r3_1
.type menu_settings_kinds_r3_1, %function
menu_settings_kinds_r3_1:
    push {r0-r3, r12, lr}
    mrs r1, cpsr
    push {r1, r2}
    bl menu_settings_title
    bl menu_settings_kinds
    str r0, [sp, #8+4*3]
    pop {r1, r2}
    msr APSR_nzcvq, r1
    pop {r0-r3, r12, pc}
/* The base in the draw, which has loaded its row list into r6: the C function
   also fits the rows of a GRKit page to the views of the list. */
.global menu_settings_kinds_r8
.type menu_settings_kinds_r8, %function
menu_settings_kinds_r8:
    push {r0-r3, r12, lr}
    mrs r0, cpsr
    push {r0, r1}
    mov r0, r6
    bl menu_settings_kinds_draw
    mov r8, r0
    pop {r0, r1}
    msr APSR_nzcvq, r0
    pop {r0-r3, r12, pc}

/* A submenu built after INSTALL has GRKIT_SUBMENU_ROWS row views instead of
   five (core.h: SUBMENU_ROWS). Its constructor builds the list from five row types on the
   stack, and the stack guard follows at fp - 0x18: the stub replaces the
   store of the fifth and gives the list the types of menu_settings_types. */
.global menu_settings_build
.type menu_settings_build, %function
menu_settings_build:
    ldr r1, =menu_settings_types
    mov r2, #GRKIT_SUBMENU_ROWS
    bx lr
.ltorg
/* The draw hides the rows from the row count to the last view of its list
   (r6): the two compares with the last row. The last view comes from the list,
   because a submenu that the firmware built before INSTALL has five views
   (menu_settings_kinds_draw). Only the flags change. */
.macro SETTINGS_LAST_VIEW name, register
.global \name
.type \name, %function
\name:
    push {r0, r1}
    ldr r0, [r6, #LIST_ROWS]
    ldr r1, [r6, #LIST_ROWS+4]
    sub r1, r1, r0
    lsr r1, r1, #2
    sub r1, r1, #1
    cmp \register, r1
    pop {r0, r1}
    bx lr
.endm
SETTINGS_LAST_VIEW menu_settings_hide_first, r7
SETTINGS_LAST_VIEW menu_settings_hide_next, r4
/* The kind of row r4 from the kind table (r8 its base, r3 the word index of
   the kind). The entry has room for the kinds of five rows: a later row
   takes the kind of the first, whose word index is r3 - r4. */
.global menu_settings_row_kind
.type menu_settings_row_kind, %function
menu_settings_row_kind:
    cmp r4, #5
    ldrlo r1, [r8, r3, lsl #2]
    subhs r1, r3, r4
    ldrhs r1, [r8, r1, lsl #2]
    bx lr
/* The label of row r4 in the draw (r3 + 8 its entry slot, r0 the row view):
   the C function gives the text ID in r1. The entry has room for the labels
   of six rows. */
.global menu_settings_label
.type menu_settings_label, %function
menu_settings_label:
    push {r0, r2, r3, r4, r12, lr}
    mov r1, r0
    ldrh r0, [r3, #8]
    mov r2, r4
    bl menu_settings_row_label
    mov r1, r0
    pop {r0, r2, r3, r4, r12, pc}
/* The controller of the row that OK opens (r2 + 0x14 its entry slot, r0
   the cursor row): the C function gives it in r5. The entry has room for
   the controllers of five rows. */
.global menu_settings_open
.type menu_settings_open, %function
menu_settings_open:
    push {r0-r5, r12, lr}
    mov r1, r0
    ldr r0, [r2, #0x14]
    bl menu_settings_row_controller
    str r0, [sp, #20]
    pop {r0-r5, r12, pc}
/* Each build stores type 0x22 for each of the five stack rows. */
.section .rodata
menu_settings_types:
    .rept GRKIT_SUBMENU_ROWS
    .byte 0x22
    .endr
.text

/* The entry of a value page method: r0 is the page, r1 and r2 the arguments.
   The C function gets r1, r2, and the row of the setting. It returns 0 for
   the native method, else the result + 1. */
.macro SETTINGS_METHOD name, function, setting, stock, resume
.global \name
.type \name, %function
\name:
    push {r0-r3, r12, lr}
    mov r0, r1
    mov r1, r2
    mov r2, #\setting
    bl \function
    subs r3, r0, #1
    blt 1f
    mov r0, r3
    add sp, sp, #4
    pop {r1-r3, r12, pc}
1:
    pop {r0-r3, r12, lr}
    .inst \stock
    ldr pc, =\resume
.endm
SETTINGS_METHOD menu_settings_count_0, menu_settings_count, 0, HOOK_MENU_SETTINGS_COUNT_0_STOCK, HOOK_MENU_SETTINGS_COUNT_0_RESUME
SETTINGS_METHOD menu_settings_draw_0, menu_settings_draw, 0, HOOK_MENU_SETTINGS_DRAW_0_STOCK, HOOK_MENU_SETTINGS_DRAW_0_RESUME
SETTINGS_METHOD menu_settings_apply_0, menu_settings_apply, 0, HOOK_MENU_SETTINGS_APPLY_0_STOCK, HOOK_MENU_SETTINGS_APPLY_0_RESUME
SETTINGS_METHOD menu_settings_current_0, menu_settings_current, 0, HOOK_MENU_SETTINGS_CURRENT_0_STOCK, HOOK_MENU_SETTINGS_CURRENT_0_RESUME
.ltorg
SETTINGS_METHOD menu_settings_count_1, menu_settings_count, 1, HOOK_MENU_SETTINGS_COUNT_1_STOCK, HOOK_MENU_SETTINGS_COUNT_1_RESUME
SETTINGS_METHOD menu_settings_draw_1, menu_settings_draw, 1, HOOK_MENU_SETTINGS_DRAW_1_STOCK, HOOK_MENU_SETTINGS_DRAW_1_RESUME
SETTINGS_METHOD menu_settings_apply_1, menu_settings_apply, 1, HOOK_MENU_SETTINGS_APPLY_1_STOCK, HOOK_MENU_SETTINGS_APPLY_1_RESUME
SETTINGS_METHOD menu_settings_current_1, menu_settings_current, 1, HOOK_MENU_SETTINGS_CURRENT_1_STOCK, HOOK_MENU_SETTINGS_CURRENT_1_RESUME
.ltorg
SETTINGS_METHOD menu_settings_count_2, menu_settings_count, 2, HOOK_MENU_SETTINGS_COUNT_2_STOCK, HOOK_MENU_SETTINGS_COUNT_2_RESUME
SETTINGS_METHOD menu_settings_draw_2, menu_settings_draw, 2, HOOK_MENU_SETTINGS_DRAW_2_STOCK, HOOK_MENU_SETTINGS_DRAW_2_RESUME
SETTINGS_METHOD menu_settings_apply_2, menu_settings_apply, 2, HOOK_MENU_SETTINGS_APPLY_2_STOCK, HOOK_MENU_SETTINGS_APPLY_2_RESUME
SETTINGS_METHOD menu_settings_current_2, menu_settings_current, 2, HOOK_MENU_SETTINGS_CURRENT_2_STOCK, HOOK_MENU_SETTINGS_CURRENT_2_RESUME
.ltorg
SETTINGS_METHOD menu_settings_count_3, menu_settings_count, 3, HOOK_MENU_SETTINGS_COUNT_3_STOCK, HOOK_MENU_SETTINGS_COUNT_3_RESUME
SETTINGS_METHOD menu_settings_draw_3, menu_settings_draw, 3, HOOK_MENU_SETTINGS_DRAW_3_STOCK, HOOK_MENU_SETTINGS_DRAW_3_RESUME
SETTINGS_METHOD menu_settings_apply_3, menu_settings_apply, 3, HOOK_MENU_SETTINGS_APPLY_3_STOCK, HOOK_MENU_SETTINGS_APPLY_3_RESUME
SETTINGS_METHOD menu_settings_current_3, menu_settings_current, 3, HOOK_MENU_SETTINGS_CURRENT_3_STOCK, HOOK_MENU_SETTINGS_CURRENT_3_RESUME
.ltorg
SETTINGS_METHOD menu_settings_count_4, menu_settings_count, 4, HOOK_MENU_SETTINGS_COUNT_4_STOCK, HOOK_MENU_SETTINGS_COUNT_4_RESUME
SETTINGS_METHOD menu_settings_draw_4, menu_settings_draw, 4, HOOK_MENU_SETTINGS_DRAW_4_STOCK, HOOK_MENU_SETTINGS_DRAW_4_RESUME
SETTINGS_METHOD menu_settings_apply_4, menu_settings_apply, 4, HOOK_MENU_SETTINGS_APPLY_4_STOCK, HOOK_MENU_SETTINGS_APPLY_4_RESUME
SETTINGS_METHOD menu_settings_current_4, menu_settings_current, 4, HOOK_MENU_SETTINGS_CURRENT_4_STOCK, HOOK_MENU_SETTINGS_CURRENT_4_RESUME
.ltorg

#ifdef HOOK_MENU_DEVELOP_COUNT
/* The Image Control list of a RAW development (runtime/menu.c). Each entry
   hook replaces the first instruction of its function. */
/* GetListItemCount: run it, then give the count of a GRKit list. */
.global menu_develop_count
.type menu_develop_count, %function
menu_develop_count:
    push {r0,lr}
    adr lr, 1f
    mov ip, sp
    ldr pc, =HOOK_MENU_DEVELOP_COUNT_RESUME
1:  pop {r1,lr}
    b menu_develop_count_after
/* An entry that menu.c answers for a GRKit row: menu.c returns the value,
   or -1 to run the native function from its second instruction. */
.macro DEVELOP_ANSWER name, helper, first, resume
.global \name
.type \name, %function
\name:
    push {r0-r3,r12,lr}
    bl \helper
    cmn r0, #1
    beq 1f
    add sp, sp, #4
    pop {r1-r3,r12,lr}
    bx lr
1:  pop {r0-r3,r12,lr}
    \first
    ldr pc, =\resume
.endm
DEVELOP_ANSWER menu_develop_category, menu_develop_category_answer, DEVELOP_CATEGORY_FIRST, HOOK_MENU_DEVELOP_CATEGORY_RESUME
DEVELOP_ANSWER menu_develop_value, menu_develop_value_answer, "mov ip, sp", HOOK_MENU_DEVELOP_VALUE_RESUME
DEVELOP_ANSWER menu_develop_row, menu_develop_row_answer, "mov ip, sp", HOOK_MENU_DEVELOP_ROW_RESUME
DEVELOP_ANSWER menu_develop_current, menu_develop_current_answer, "mov ip, sp", HOOK_MENU_DEVELOP_CURRENT_RESUME
DEVELOP_ANSWER menu_develop_fn, menu_develop_fn_answer, "mov ip, sp", HOOK_MENU_DEVELOP_FN_RESUME
/* An entry that menu.c sees first, then the native function runs. */
.macro DEVELOP_BEFORE name, helper, resume
.global \name
.type \name, %function
\name:
    push {r0-r3,r12,lr}
    bl \helper
    pop {r0-r3,r12,lr}
    mov ip, sp
    ldr pc, =\resume
.endm
DEVELOP_BEFORE menu_develop_decide, menu_develop_choose, HOOK_MENU_DEVELOP_DECIDE_RESUME
DEVELOP_BEFORE menu_develop_open, menu_develop_opened, HOOK_MENU_DEVELOP_OPEN_RESUME
/* The BL to the model restore at Cancel. */
.global menu_develop_restore
.type menu_develop_restore, %function
menu_develop_restore:
    push {r0-r3,r12,lr}
    bl menu_develop_restored
    /* 0: the GRKit list changed nothing of the model, which keeps its
       values. */
    cmp r0, #0
    pop {r0-r3,r12,lr}
    bxeq lr
    ldr pc, =HOOK_MENU_DEVELOP_RESTORE_TARGET
/* The BLs to the label (model, category, value) of the subtitles: r3 gets
   the subtitle view. */
.global menu_develop_list_text
.type menu_develop_list_text, %function
menu_develop_list_text:
    DEVELOP_LIST_TITLE
    b menu_develop_list_label
.global menu_develop_top_text
.type menu_develop_top_text, %function
menu_develop_top_text:
    DEVELOP_TOP_TITLE
    b menu_develop_label
.ltorg
#ifdef HOOK_MENU_DEVELOP_ASPECT_VALUE
/* The aspect list of a RAW development (runtime/menu.c): the entry of the
   row value of the model, the entry of the choice of a row, the BL to the
   model restore at Cancel, and the BLs to the label (model, value) of an
   aspect in the subtitles. The BL to the icon of an aspect in the rows of
   RawDevelopmentTopController goes to menu_develop_aspect_top_icon (C). */
DEVELOP_ANSWER menu_develop_aspect_value, menu_develop_aspect_value_answer, DEVELOP_ASPECT_VALUE_FIRST, HOOK_MENU_DEVELOP_ASPECT_VALUE_RESUME
DEVELOP_BEFORE menu_develop_aspect_decide, menu_develop_aspect_choose, HOOK_MENU_DEVELOP_ASPECT_DECIDE_RESUME
.global menu_develop_aspect_restore
.type menu_develop_aspect_restore, %function
menu_develop_aspect_restore:
    push {r0-r3,r12,lr}
    bl menu_develop_aspect_restored
    pop {r0-r3,r12,lr}
    ldr pc, =HOOK_MENU_DEVELOP_ASPECT_RESTORE_TARGET
.global menu_develop_aspect_list_text
.type menu_develop_aspect_list_text, %function
menu_develop_aspect_list_text:
    DEVELOP_LIST_TITLE
    b menu_develop_aspect_label
.global menu_develop_aspect_top_text
.type menu_develop_aspect_top_text, %function
menu_develop_aspect_top_text:
    DEVELOP_TOP_TITLE
    b menu_develop_aspect_label
.ltorg
#endif
#endif
#ifdef HOOK_MENU_DEVELOP_TOP_DECIDE
/* RawDevelopmentTopController: one GRKit row before its DEVELOP_TOP_ROWS
   native rows (runtime/menu.c). The default of the switch of the rows that
   opens a screen opens the GRKit list; the defaults of the row name and the
   subtitle switches name the row, and the subtitle opens the list again for
   its next step (r5 the controller). DEVELOP_TOP_ROW holds the kind of the
   row: a native row, or DEVELOP_TOP_ROWS for the GRKit row. */
/* r4 the controller. */
.global menu_develop_top_decide
.type menu_develop_top_decide, %function
menu_develop_top_decide:
    cmp DEVELOP_TOP_ROW, #DEVELOP_TOP_ROWS
    ldrne pc, =HOOK_MENU_DEVELOP_TOP_DECIDE_TARGET
    mov r0, r4
    bl menu_develop_top_open
    DEVELOP_TOP_DECIDE_END
.global menu_develop_top_name
.type menu_develop_top_name, %function
menu_develop_top_name:
    cmp DEVELOP_TOP_ROW, #DEVELOP_TOP_ROWS
    ldrne pc, =HOOK_MENU_DEVELOP_TOP_NAME_TARGET
    bl menu_develop_top_text_id
    DEVELOP_TOP_NAME_END
.global menu_develop_top_value
.type menu_develop_top_value, %function
menu_develop_top_value:
    cmp DEVELOP_TOP_ROW, #DEVELOP_TOP_ROWS
    ldrne pc, =HOOK_MENU_DEVELOP_TOP_VALUE_TARGET
    push {r0-r3, r12, lr}
    mov r0, r5
    bl menu_develop_top_shown
    pop {r0-r3, r12, lr}
    ldr pc, =HOOK_MENU_DEVELOP_TOP_VALUE_TARGET+DEVELOP_TOP_NO_VALUE
.ltorg
#endif
#ifdef HOOK_MENU_DEVELOP_TOP_CELLS
/* GR III: the rows are DEVELOP_TOP_ROWS cells. The BL to the list setup
   gets a layout for each row, the BL to the row count and the setup loop
   of the rows count the GRKit row, and the end of the fill of the rows
   fills it. A native row has its number as its kind, so the BLs to the
   highlighted row of the decide, subtitle, and row name methods give the
   kind (menu_develop_top_index_*), and the BLs of the fill to the view of a
   native row take the view after it (menu_develop_top_view_*). */
.global menu_develop_top_cells
.type menu_develop_top_cells, %function
menu_develop_top_cells:
    push {r4, lr}
    sub sp, sp, #16
    ldrb r12, [r1]
    mov r2, #0
1:  strb r12, [sp, r2]
    add r2, r2, #1
    cmp r2, #DEVELOP_TOP_ROWS+1
    bne 1b
    mov r1, sp
    ldr r12, =HOOK_MENU_DEVELOP_TOP_CELLS_TARGET
    blx r12
    add sp, sp, #16
    pop {r4, pc}
.global menu_develop_top_count
.type menu_develop_top_count, %function
menu_develop_top_count:
    mov r1, #DEVELOP_TOP_ROWS+1
    ldr pc, =HOOK_MENU_DEVELOP_TOP_COUNT_TARGET
.global menu_develop_top_setup
.type menu_develop_top_setup, %function
menu_develop_top_setup:
    cmp r4, #DEVELOP_TOP_ROWS+1
    ldr pc, =HOOK_MENU_DEVELOP_TOP_SETUP_RESUME
.macro DEVELOP_TOP_INDEX name, target
.global \name
.type \name, %function
\name:
    push {r4, lr}
    ldr r12, =\target
    blx r12
    subs r0, r0, #1
    movmi r0, #DEVELOP_TOP_ROWS
    pop {r4, pc}
.endm
DEVELOP_TOP_INDEX menu_develop_top_index_0, HOOK_MENU_DEVELOP_TOP_INDEX_0_TARGET
DEVELOP_TOP_INDEX menu_develop_top_index_1, HOOK_MENU_DEVELOP_TOP_INDEX_1_TARGET
DEVELOP_TOP_INDEX menu_develop_top_index_2, HOOK_MENU_DEVELOP_TOP_INDEX_2_TARGET
.macro DEVELOP_TOP_VIEW name, target
.global \name
.type \name, %function
\name:
    add r1, r1, #1
    ldr pc, =\target
.endm
DEVELOP_TOP_VIEW menu_develop_top_view_0, HOOK_MENU_DEVELOP_TOP_VIEW_0_TARGET
DEVELOP_TOP_VIEW menu_develop_top_view_1, HOOK_MENU_DEVELOP_TOP_VIEW_1_TARGET
DEVELOP_TOP_VIEW menu_develop_top_view_2, HOOK_MENU_DEVELOP_TOP_VIEW_2_TARGET
/* r9 the list view. menu_develop_top_row returns to the end of the fill. */
.global menu_develop_top_fill
.type menu_develop_top_fill, %function
menu_develop_top_fill:
    mov r0, r9
    ldr lr, =HOOK_MENU_DEVELOP_TOP_FILL_TARGET
    b menu_develop_top_row
.ltorg
#endif
#ifdef HOOK_MENU_DEVELOP_TOP_AVAILABLE
/* GR IV: the rows are the kinds of row that the development has, which a
   loop over the kinds finds. The default of the check of a kind takes the
   GRKit kind, both ends of the loop take one kind more, the start of a pass
   gives the GRKit kind first, and the default of the fill of a kind gives it
   the GRKit icon. */
/* r4 the kind. */
.global menu_develop_top_available
.type menu_develop_top_available, %function
menu_develop_top_available:
    cmp r4, #DEVELOP_TOP_ROWS
    ldrne pc, =HOOK_MENU_DEVELOP_TOP_AVAILABLE_TARGET
    mov r0, #1
    DEVELOP_TOP_AVAILABLE_END
.global menu_develop_top_kinds_0
.type menu_develop_top_kinds_0, %function
menu_develop_top_kinds_0:
    cmp r4, #DEVELOP_TOP_ROWS+1
    ldr pc, =HOOK_MENU_DEVELOP_TOP_KINDS_0_RESUME
.global menu_develop_top_kinds_1
.type menu_develop_top_kinds_1, %function
menu_develop_top_kinds_1:
    cmp r4, #DEVELOP_TOP_ROWS+1
    ldr pc, =HOOK_MENU_DEVELOP_TOP_KINDS_1_RESUME
/* r4 the pass, r6 its kind. */
.global menu_develop_top_kind
.type menu_develop_top_kind, %function
menu_develop_top_kind:
    subs r6, r4, #1
    movmi r6, #DEVELOP_TOP_ROWS
    ldr pc, =HOOK_MENU_DEVELOP_TOP_KIND_RESUME
/* r2 the kind: the icon in r7, and no mark (DEVELOP_TOP_FILL_MARK). */
.global menu_develop_top_kind_fill
.type menu_develop_top_kind_fill, %function
menu_develop_top_kind_fill:
    cmp r2, #DEVELOP_TOP_ROWS
    ldrne pc, =HOOK_MENU_DEVELOP_TOP_KIND_FILL_TARGET
    ldr r7, =DEVELOP_TOP_ICON
    mov DEVELOP_TOP_FILL_MARK, #0
    ldr pc, =HOOK_MENU_DEVELOP_TOP_KIND_FILL_TARGET+DEVELOP_TOP_FILL_ROW
.ltorg
#endif
#include "crop.S"
#include "focus.S"
#include "snap_dial.S"
/* The exposure compensation of recipes (runtime/native_look.h) goes to the
   setter of the EV buttons, FW_EXPOSURE_SET, which keeps a value within the
   limits of the camera, then sets it as the UserData setting does. C uses
   soft-float; the setter takes the stops in s0. native_exposure_sixths
   takes r0 sixths of a stop, the float nearest to it, and
   native_exposure_bits the float bits r0. */
.fpu vfpv3
.arm
.global native_exposure_sixths
.type native_exposure_sixths, %function
native_exposure_sixths:
    vmov s0, r0
    vcvt.f32.s32 s0, s0
    vmov.f32 s1, #6.0
    vdiv.f32 s0, s0, s1
    b 1f
.global native_exposure_bits
.type native_exposure_bits, %function
native_exposure_bits:
    vmov s0, r0
1:  ldr r12, =FW_EXPOSURE_SET
    bx r12
.ltorg
#ifdef HOOK_CROP_BUTTON
.arm
/* The entry of the camera's crop button (ChangeCrop): with CORE.CROP in
   use, the button steps its crops (runtime/menu.c: crop_button_press) and
   the camera's own step does not run. */
.global crop_button
.type crop_button, %function
crop_button:
    push {r0-r3,r12,lr}
    bl crop_button_press
    cmp r0, #0
    pop {r0-r3,r12,lr}
    bxne lr
    mov r12, sp
    ldr pc, =HOOK_CROP_BUTTON_RESUME
.ltorg
#endif

/* The mode dial (runtime/mode_dial.h): the firmware applies a dial
   position. Each build of a family hooks the same place: on GR III the entry
   of the apply of a dial position, which each event of the dial reaches, and
   on GR IV the BL to the setter of the user mode in the apply of a dial
   position. The hook notes the move (menu_dial_moved starts a timer of the
   App task) and the firmware code runs as it would: the replaced
   instruction, or the call of the BL target with the caller's return
   address. */
#if !defined(HOOK_MENU_DIAL)
#error "The family has the menu_dial hook"
#endif
.global menu_dial
.type menu_dial, %function
menu_dial:
    push {r0-r3, r12, lr}
    bl menu_dial_moved
    pop {r0-r3, r12, lr}
#ifdef HOOK_MENU_DIAL_TARGET
    ldr pc, =HOOK_MENU_DIAL_TARGET
#else
    .inst HOOK_MENU_DIAL_STOCK
    ldr pc, =HOOK_MENU_DIAL_RESUME
#endif
.ltorg

/* The save of a native slot of a user mode (runtime/mode_dial.h): the entry
   of the function of DIAL_SLOT_SAVE, which the native menu and the core call
   with the slot in r1. The hook notes the save (menu_dial_saved forgets each
   snapshot that the slot held) before the firmware copies the settings, then
   the firmware code runs as it would: the replaced instruction, which is no
   branch. */
#if !defined(HOOK_MENU_DIAL_SAVE) || defined(HOOK_MENU_DIAL_SAVE_TARGET)
#error "The family has the menu_dial_save hook on an instruction that is no branch"
#endif
.global menu_dial_save
.type menu_dial_save, %function
menu_dial_save:
    push {r0-r3, r12, lr}
    bl menu_dial_saved
    pop {r0-r3, r12, lr}
    .inst HOOK_MENU_DIAL_SAVE_STOCK
    ldr pc, =HOOK_MENU_DIAL_SAVE_RESUME
.ltorg
