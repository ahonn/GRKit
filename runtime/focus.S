/* The AF hooks of the focus settings (runtime/focus.h). runtime/menu.S
   includes this file. Each hook keeps the registers and the flags of its
   site, except the registers that its site sets. The fields of the header
   that they read lie past 4095 bytes, so focus_word adds FOCUS_HEADER_PAGE
   first. */
#ifdef HOOK_FOCUS_STATE
#define FOCUS_HEADER_PAGE 0x2000
.if GRKIT_HOST_FOCUS_LOW < FOCUS_HEADER_PAGE || GRKIT_HOST_FOCUS_DELTAS + 12 - FOCUS_HEADER_PAGE > 4095
.error "The AF hooks read the focus fields of the header within one page"
.endif
.macro focus_word rd, field
    ldr \rd, =GRKIT_HEADER_REFERENCE
    add \rd, \rd, #FOCUS_HEADER_PAGE
    ldr \rd, [\rd, #(\field - FOCUS_HEADER_PAGE)]
.endm
.fpu vfpv3
.arm
/* The store of the AF state (r0) to its cache (r3) in
   FocusModel::OnInfoUpdate, which a BL replaces. The function goes on with
   r0, r2, and r3, and its prologue saved lr. */
.global focus_state
.type focus_state, %function
focus_state:
    strb r0, [r3]
    push {r0-r3, r12, lr}
    bl menu_focus_state
    pop {r0-r3, r12, lr}
    bx lr
/* The junction of ApplySnapDistance, `mov r0, r5`, which a BL replaces: r1
   holds the distance in mm (-1 for Infinity), FOCUS_SNAP_CM the Snap
   distance in cm, and r5 the FocusModel. menu_focus_snap gives the distance
   that the lens takes. */
.global focus_snap
.type focus_snap, %function
focus_snap:
    push {r2, r3, r12, lr}
    mov r0, FOCUS_SNAP_CM
    bl menu_focus_snap
    mov r1, r0
    pop {r2, r3, r12, lr}
    mov r0, r5
    bx lr
/* The branch past the square root of the AF margin (s0), at its `bhi`. With
   Low-Light AF, the margin that takes the branch is s0^0.875: s0 divided by
   its eighth root (X875 of nils-fl/RicohGR). r3 and s14 are free there. */
.global focus_margin
.type focus_margin, %function
focus_margin:
    ldrls pc, =HOOK_FOCUS_MARGIN_RESUME
    focus_word r3, GRKIT_HOST_FOCUS_LOW
    cmp r3, #0
    beq 1f
    vsqrt.f32 s14, s0
    vsqrt.f32 s14, s14
    vsqrt.f32 s14, s14
    vdiv.f32 s0, s0, s14
1:  ldr pc, =HOOK_FOCUS_MARGIN_TARGET
.ltorg
/* The MOVT of the address of an AF table: the stock address plus the delta
   of the table (GRKIT_HOST_FOCUS_DELTAS), 0 or the offset of the tuned copy
   in the header. */
.macro focus_table name, rd, index, table, resume
.global \name
.type \name, %function
\name:
.ifc \rd, r0
    push {r1}
    ldr r0, =\table
    focus_word r1, (GRKIT_HOST_FOCUS_DELTAS+4*\index)
    add r0, r0, r1
    pop {r1}
.else
    push {r0}
    ldr \rd, =\table
    focus_word r0, (GRKIT_HOST_FOCUS_DELTAS+4*\index)
    add \rd, \rd, r0
    pop {r0}
.endif
    ldr pc, =\resume
.ltorg
.endm
#ifdef HOOK_FOCUS_BASE
focus_table focus_base, FOCUS_BASE_REG, 0, FOCUS_BASE_TABLE, HOOK_FOCUS_BASE_RESUME
#endif
#ifdef HOOK_FOCUS_FALLS_0
focus_table focus_falls_0, FOCUS_FALLS_REG, 1, FOCUS_FALLS_TABLE, HOOK_FOCUS_FALLS_0_RESUME
#endif
#ifdef HOOK_FOCUS_FALLS_1
focus_table focus_falls_1, FOCUS_FALLS_REG, 1, FOCUS_FALLS_TABLE, HOOK_FOCUS_FALLS_1_RESUME
#endif
#ifdef HOOK_FOCUS_FLOOR_0
focus_table focus_floor_0, FOCUS_FLOOR_REG, 2, FOCUS_FLOOR_TABLE, HOOK_FOCUS_FLOOR_0_RESUME
#endif
#ifdef HOOK_FOCUS_FLOOR_1
focus_table focus_floor_1, FOCUS_FLOOR_REG, 2, FOCUS_FLOOR_TABLE, HOOK_FOCUS_FLOOR_1_RESUME
#endif
#ifdef HOOK_FOCUS_LEVEL
/* `movhi r3, #3` of the drive level function: the drive level of the
   darkest light. Low-Light AF takes level 2 there (NO29 of nils-fl/
   RicohGR). Without hi, the code after it sets r3 again. */
.global focus_level
.type focus_level, %function
focus_level:
    focus_word r3, GRKIT_HOST_FOCUS_LOW
    rsb r3, r3, #3
    ldr pc, =HOOK_FOCUS_LEVEL_RESUME
.ltorg
#endif
/* `movne FOCUS_AFC_REG, #1` of the drive choice of AF-C: AF-C Fast takes 1,
   the drive of the continuous AF, each time. r1 is free there. */
.global focus_afc
.type focus_afc, %function
focus_afc:
    movne FOCUS_AFC_REG, #1
    focus_word r1, GRKIT_HOST_FOCUS_AFC
    orr FOCUS_AFC_REG, FOCUS_AFC_REG, r1
    ldr pc, =HOOK_FOCUS_AFC_RESUME
.ltorg
/* Scale r1 floats at r0 by 0.32, in place: the margin bases of Low-Light
   AF. C uses soft-float. */
.global focus_scale
.type focus_scale, %function
focus_scale:
    vldr s1, 2f
1:  subs r1, r1, #1
    bxmi lr
    vldr s0, [r0]
    vmul.f32 s0, s0, s1
    vstr s0, [r0]
    add r0, r0, #4
    b 1b
2:  .word 0x3ea3d70a
#endif
