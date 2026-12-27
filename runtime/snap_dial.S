/* The key hooks of Snap Dial (runtime/snap_dial.h). runtime/menu.S includes
   this file. Each replaces a BL of the key map of the shooting screen, which
   only the event of its key reaches: the BL that runs the commands of the key
   (r0 the runner, r1 the command list). The core gets the key and the list,
   then the camera runs the commands as without the hook.

   The functions that make the lists are no place for a hook: the live view
   also calls them at each update, for its key guides. */
#ifdef HOOK_SNAP_DIAL_UP
.arm
.macro snap_dial_key name, key, target
.global \name
.type \name, %function
\name:
    push {r0-r2, lr}
    mov r0, #\key
    bl menu_snap_dial_key
    pop {r0-r2, lr}
    ldr pc, =\target
.ltorg
.endm
/* The release of Up, a step of the rear dial to plus and to minus, and the
   press of Up. */
snap_dial_key snap_dial_up, 0, HOOK_SNAP_DIAL_UP_TARGET
snap_dial_key snap_dial_plus, 1, HOOK_SNAP_DIAL_PLUS_TARGET
snap_dial_key snap_dial_minus, 2, HOOK_SNAP_DIAL_MINUS_TARGET
snap_dial_key snap_dial_press, 3, HOOK_SNAP_DIAL_PRESS_TARGET
/* BLs of the live view to a getter, whose result (r0) the core can change: the
   state of the native Snap adjustment for the mark of the Snap distance, and
   for its text with less information, then the icon of the dial that changes
   the exposure compensation. And the BL of the command of the ISO button to
   the state of the ISO setting. */
.macro snap_dial_getter name, entry, target
.global \name
.type \name, %function
\name:
    push {r4, lr}
    ldr r12, =\target
    blx r12
    bl \entry
    pop {r4, pc}
.ltorg
.endm
snap_dial_getter snap_dial_mark, menu_snap_dial_shown, HOOK_SNAP_DIAL_MARK_TARGET
snap_dial_getter snap_dial_text, menu_snap_dial_shown, HOOK_SNAP_DIAL_TEXT_TARGET
snap_dial_getter snap_dial_exposure, menu_snap_dial_exposure, HOOK_SNAP_DIAL_EXPOSURE_TARGET
snap_dial_getter snap_dial_iso, menu_snap_dial_iso, HOOK_SNAP_DIAL_ISO_TARGET
/* BLs of the live view to the icons of the dials that change the aperture and
   the shutter speed: the getter runs as with Up released. */
.macro snap_dial_icon name, target
.global \name
.type \name, %function
\name:
    push {r0-r4, lr}
    bl menu_snap_dial_free
    mov r4, r0
    ldm sp, {r0-r3}
    ldr r12, =\target
    blx r12
    str r0, [sp]
    mov r0, r4
    bl menu_snap_dial_hold
    pop {r0-r4, pc}
.ltorg
.endm
snap_dial_icon snap_dial_aperture, HOOK_SNAP_DIAL_APERTURE_TARGET
snap_dial_icon snap_dial_speed, HOOK_SNAP_DIAL_SPEED_TARGET
#endif
