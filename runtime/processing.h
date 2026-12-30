// The parts of the Image Control processing hooks that each family shares:
// the record check, the shot ring store, and the parameter build hook. The
// processing source of a family (Layout::processing_source) includes this
// file after it defines the registers of the hooked parameter build:
//   PROCESSING_CONTEXT   the context (+0x2ac holds its kind)
//   PROCESSING_OBJECT    the transient object that the build fills
//   PROCESSING_KEPT_BYTE optional: a byte of the filled halfwords that the
//                        native fill does not write, so the fill keeps it
// r4 is the packet and r7 the shot settings in each family.
#if !defined(PROCESSING_CONTEXT) || !defined(PROCESSING_OBJECT)
#error "Define the registers of the parameter build before processing.h"
#endif
#if !defined(SETTINGS_SHADING) || !defined(SETTINGS_CLARITY) || !defined(SETTINGS_GRAIN) || !defined(SETTINGS_HDR)
#error "The build header defines the digital filter values of the shot settings"
#endif

// Return Z=1 only for an owned record pointer in r0. Preserve all registers.
// The live view asks several times a frame. The active record, a record
// whenever it is not 0, is the usual answer, and a pointer outside the
// records, such as a native one, needs no scan.
.if GRKIT_RECORD_SIZE != 17 << 8
.error "The record end is count x 17 x 256"
.endif
.Lowned_record:
    push {r0-r3, lr}
    ldr r1, =GRKIT_HEADER_REFERENCE
    ldr r3, [r1, #GRKIT_HOST_ACTIVE]
    cmp r3, #0
    beq owned_scan
    cmp r0, r3
    beq owned_done
owned_scan:
    ldr r2, [r1, #GRKIT_HOST_COUNT]
    ldr r1, [r1, #GRKIT_HOST_RECORDS]
    cmp r0, r1
    blo owned_no
    add r3, r2, r2, lsl #4
    add r3, r1, r3, lsl #8
    cmp r0, r3
    bhs owned_no
    cmp r2, #0
    beq owned_no
owned_loop:
    cmp r0, r1
    beq owned_done
    add r1, r1, #GRKIT_RECORD_SIZE
    subs r2, r2, #1
    bne owned_loop
owned_no:
    movs r3, #1
owned_done:
    pop {r0-r3, pc}

// The custom-curve path of the native gamma stage composes the record curves
// with the base curve (the first 512 bytes of the gamma object) on every
// live-view frame, then flags the result (GAMMA_UPLOAD) for the table build.
// For a private record the result depends only on the gamma object, the
// record (only the installer writes its curves), the bypass byte of the packet
// (+0x89), and the base curve. GRKIT_HOST_GAMMA_KEY keeps a hash of these
// inputs for the last composition of a private record.
// r0 = gamma object, r1 = the curves, r2 = packet. Return Z=1 when the object
// still holds the composition of these inputs: the key matches and the native
// path has not rebuilt the object since (GAMMA_BUILT is 0). Else store the key
// of these inputs. Preserve all registers.
.Lgamma_cached:
    push {r0-r11, lr}
    ldr r3, =0x01000193
    ldrb r4, [r2, #0x89]
    eor r4, r4, r1
    mla r4, r4, r3, r0
    add r5, r0, #0x200
    // Eight words for each loop test: the live view hashes each frame.
gamma_hash:
    ldm r0!, {r1, r2, r6, r7, r8, r9, r10, r11}
    mla r4, r4, r3, r1
    mla r4, r4, r3, r2
    mla r4, r4, r3, r6
    mla r4, r4, r3, r7
    mla r4, r4, r3, r8
    mla r4, r4, r3, r9
    mla r4, r4, r3, r10
    mla r4, r4, r3, r11
    cmp r0, r5
    bne gamma_hash
    // A key is never 0, which marks no composition.
    orr r4, r4, #1
    ldr r0, [sp]
    add r0, r0, #(GAMMA_BUILT & ~0xff)
    ldr r0, [r0, #(GAMMA_BUILT & 0xff)]
    ldr r1, =GRKIT_HEADER_REFERENCE
    ldr r2, [r1, #GRKIT_HOST_GAMMA_KEY]
    str r4, [r1, #GRKIT_HOST_GAMMA_KEY]
    cmp r0, #0
    cmpeq r2, r4
    pop {r0-r11, pc}

// Fn Highlight below 0 for a record (grkit_core::soft_highlights): r0 = the
// packet of the gamma stage, r5 = the curves of the record or of a
// development. When the last build of this packet keeps a level above 0
// (GRKIT_HOST_SOFT_BUILDS), r5 becomes the curves of its entry in the tail
// (GRKIT_SOFT_CURVES): above mid gray, the mean of the curves blends toward
// the base code itself, and each curve moves by the same amount, so the tint
// of the effect stays. The entry is made again when its curves, level, or
// GRKIT_HOST_CURVE_CHANGES differ; then the gamma key is cleared, so the
// stage composes the new curves. The steps are those of soft_highlights.
// Preserves the other registers.
.if GRKIT_SOFT_TAG != 16 || GRKIT_RECORD_CURVE_SIZE != 512
.error "An entry is a 16-byte tag, then three curves as the record holds them"
.endif
.Lsoft_curves:
    push {r0-r4, r6-r12, lr}
    ldr r1, =GRKIT_HEADER_REFERENCE
    ldr r2, =GRKIT_HOST_SOFT_BUILDS
    add r2, r1, r2
    mov r7, #0
    ldr r3, [r2]
    cmp r3, r0
    beq 1f
    ldr r3, [r2, #8]!
    cmp r3, r0
    bne soft_done
    mov r7, #1
1:
    ldr r6, [r2, #4]
    cmp r6, #0
    beq soft_done
    cmp r6, #4
    movhi r6, #4
    ldr r3, [r1, #GRKIT_HOST_TAIL]
    ldr r8, =GRKIT_SOFT_CURVES
    add r3, r3, r8
    ldr r8, =GRKIT_SOFT_ENTRY_SIZE
    mla r3, r7, r8, r3
    ldr r9, =GRKIT_HOST_CURVE_CHANGES
    ldr r9, [r1, r9]
    ldm r3, {r8, r10, r11}
    cmp r8, r5
    cmpeq r10, r6
    cmpeq r11, r9
    beq soft_use
    // No reader takes a half-made entry: its curves tag stays 0 until the end.
    mov r8, #0
    str r8, [r3]
    str r6, [r3, #4]
    str r9, [r3, #8]
    mov r4, r5
    add r10, r3, #GRKIT_SOFT_TAG
    ldr r1, =30616
    ldr r9, =16383
    mov r11, #0
soft_point:
    // Above point 118 (mid gray), the weight x = (i - 118) * 30616 >> 10
    // (4096 at point 255), w = smoothstep(x) x level in r12; else 0.
    subs r0, r11, #118
    movle r12, #0
    ble 1f
    mul r0, r0, r1
    asr r0, r0, #10
    cmp r0, #4096
    movgt r0, #4096
    mul r12, r0, r0
    asr r12, r12, #12
    rsb r0, r0, #6144
    lsl r0, r0, #1
    mul r12, r12, r0
    asr r12, r12, #12
    mul r12, r12, r6
1:
    // The shift of the three curves at point i: a third of 192 i minus the
    // sum of their codes ((d * 21846) >> 16), times w, + 0x2000 >> 14.
    add r7, r4, r11, lsl #1
    mov r8, #512
    ldrh r0, [r7], r8
    ldrh r2, [r7], r8
    add r0, r0, r2
    ldrh r2, [r7]
    add r0, r0, r2
    add r2, r11, r11, lsl #1
    rsb r0, r0, r2, lsl #6
    ldr r2, =21846
    mul r0, r0, r2
    asr r0, r0, #16
    mul r0, r0, r12
    add r0, r0, #0x2000
    asr r0, r0, #14
    // Each curve moves by the shift, within 0..16383.
    add r7, r4, r11, lsl #1
    add lr, r10, r11, lsl #1
    .rept 3
    ldrh r2, [r7], r8
    adds r2, r2, r0
    movmi r2, #0
    cmp r2, r9
    movgt r2, r9
    strh r2, [lr], r8
    .endr
    add r11, r11, #1
    cmp r11, #256
    bne soft_point
    dmb ish
    str r5, [r3]
    ldr r1, =GRKIT_HEADER_REFERENCE
    mov r0, #0
    str r0, [r1, #GRKIT_HOST_GAMMA_KEY]
soft_use:
    add r5, r3, #GRKIT_SOFT_TAG
soft_done:
    pop {r0-r4, r6-r12, pc}

// Forget the key: a native custom curve replaces the composition.
.Lgamma_forget:
    push {r0, r1}
    ldr r0, =GRKIT_HEADER_REFERENCE
    mov r1, #0
    str r1, [r0, #GRKIT_HOST_GAMMA_KEY]
    pop {r0, r1}
    bx lr

// Store r0, the record of a non-live-view build (0 for native processing),
// the posture and angles of the electronic level, and the effective capture crop in
// the shot ring under the shot settings pointer r7. The live view and movies
// (context kinds 1 and 2) store nothing. A reader in another task checks the key again after it reads the record, so the key
// is cleared while the entry changes. FW_LEVEL is a static object whose second
// word points to the electronic level, or holds 0 before the level exists.
// Preserves all registers.
.if GRKIT_SHOT_STRIDE != 1 << 5
.error "The shot ring index shift assumes 32-byte entries"
.endif
.Lshot_store:
    push {r0-r3, r12, lr}
    ldrb r2, [PROCESSING_CONTEXT, #0x2ac]
    cmp r2, #1
    cmpne r2, #2
    beq shot_done
    ldr r1, =GRKIT_HEADER_REFERENCE
    // The shot ring is in the picture scratch, at the start of the tail.
    ldr r3, [r1, #GRKIT_HOST_TAIL]
    add r3, r3, #(GRKIT_SHOT_RING & ~0xff)
    add r3, r3, #(GRKIT_SHOT_RING & 0xff)
    ldr r2, [r3]
    add r12, r2, #1
    str r12, [r3]
    and r2, r2, #(GRKIT_SHOT_ENTRIES - 1)
    add r2, r3, r2, lsl #5
    mov r12, #0
    str r12, [r2, #(GRKIT_SHOT_ENTRY + GRKIT_SHOT_KEY)]
    dmb ish
    str r0, [r2, #(GRKIT_SHOT_ENTRY + GRKIT_SHOT_RECORD)]
    // Only still captures own the selected crop. RAW development and other
    // non-live-view tasks keep their recorded geometry instead.
    ldrb r12, [PROCESSING_CONTEXT, #0x2ac]
    cmp r12, #0
    ldreq r12, [r1, #GRKIT_HOST_FRAME_CROP]
    movne r12, #0
    str r12, [r2, #(GRKIT_SHOT_ENTRY + GRKIT_SHOT_FRAME_CROP)]
    // The border of a still capture: CORE.BORDER | CORE.BORDER_COLOR << 8
    // | CORE.BORDER_FIT << 16, or 0 without a module that uses CORE.BORDER,
    // as after a soft Off of Border (runtime/manage.h). A RAW development
    // takes the current border (runtime/canvas_shot.h). The flags are still
    // those of the context test.
    mov r12, #0
    bne .Lshot_border
    ldr r3, [r1, #GRKIT_HOST_CAPABILITIES]
    tst r3, #GRKIT_CORE_BORDER_BIT
    beq .Lshot_border
    ldr r12, [r1, #GRKIT_HOST_BORDER_FIT]
    ldr r3, [r1, #GRKIT_HOST_BORDER_COLOR]
    lsl r12, r12, #8
    orr r12, r12, r3
    ldr r3, [r1, #GRKIT_HOST_BORDER]
    orr r12, r3, r12, lsl #8
.Lshot_border:
    str r12, [r2, #(GRKIT_SHOT_ENTRY + GRKIT_SHOT_BORDER)]
    ldr r1, =FW_LEVEL
    ldr r1, [r1, #4]
    // The angles of a still capture. The level of a RAW development is that
    // of the camera now, not of the photo.
    ldrb r12, [PROCESSING_CONTEXT, #0x2ac]
    mvn r0, #0x80000000
    mov r3, r0
    cmp r1, #0
    cmpne r12, #1
    bcs .Lshot_angles
#ifdef LEVEL_FLOAT
    ldr r0, [r1, #LEVEL_ROLL]
    ldr r3, [r1, #LEVEL_PITCH]
#else
    ldrsh r0, [r1, #LEVEL_ROLL]
    ldrsh r3, [r1, #LEVEL_PITCH]
#endif
.Lshot_angles:
    str r0, [r2, #(GRKIT_SHOT_ENTRY + GRKIT_SHOT_ROLL)]
    str r3, [r2, #(GRKIT_SHOT_ENTRY + GRKIT_SHOT_PITCH)]
    cmp r1, #0
    ldrne r1, [r1, #LEVEL_POSTURE]
    str r1, [r2, #(GRKIT_SHOT_ENTRY + GRKIT_SHOT_POSTURE)]
    dmb ish
    str r7, [r2, #(GRKIT_SHOT_ENTRY + GRKIT_SHOT_KEY)]
shot_done:
    pop {r0-r3, r12, pc}

// Replaces the BL to the native parameter normalizer, not its shared entry.
// Snapshot activation before constructing this task's packet. Unsupported
// contexts use the native normalizer and cannot accidentally inherit a
// private record.
module_parameters:
    push {r0-r3, r12, lr}
    ldr r0, =GRKIT_HEADER_REFERENCE
    ldr r3, [r0, #GRKIT_HOST_PROCESSING_CALLS]
    add r3, r3, #1
    str r3, [r0, #GRKIT_HOST_PROCESSING_CALLS]
    // Without a module that uses CORE.TONE, as after a soft Off of Film Look
    // (runtime/manage.h), the native processing runs.
    ldr r3, [r0, #GRKIT_HOST_CAPABILITIES]
#ifdef FW_DEVELOP_MODEL
    // A RAW development applies its own effect (GRKIT_HOST_DEVELOP), not the
    // selected one: 1 is native processing.
    ldr r2, =FW_DEVELOP_GUARD
    ldr r2, [r2]
    tst r2, #1
    ldrne r2, =FW_DEVELOP_MODEL
    ldrbne r2, [r2, #DEVELOP_STATE]
    cmpne r2, #0
    ldrne r0, [r0, #GRKIT_HOST_DEVELOP]
    ldreq r0, [r0, #GRKIT_HOST_ACTIVE]
    cmp r0, #1
    moveq r0, #0
#else
    ldr r0, [r0, #GRKIT_HOST_ACTIVE]
#endif
    tst r3, #GRKIT_CORE_TONE_BIT
    moveq r0, #0
    // Context 1 is the live view (ImageTuningLiveview), 0 is the still path,
    // and 2 is movies: their live view and the recorded frames.
    ldrb r2, [PROCESSING_CONTEXT, #0x2ac]
    cmp r2, #2
    bhi parameters_stock
    // Menu previews change only the live view. Still captures keep the committed record.
    cmp r2, #0
    beq parameters_still
    ldr r3, =GRKIT_HEADER_REFERENCE
    ldr r3, [r3, #GRKIT_HOST_PREVIEW]
    cmp r3, #0
    movne r0, r3
    // +0x2ad is 1 while a movie records, which keeps the effect.
    cmp r2, #2
    beq parameters_committed
parameters_still:
    ldrb r2, [PROCESSING_CONTEXT, #0x2ad]
    cmp r2, #0
    bne parameters_stock
parameters_committed:
    ldrb r2, [PROCESSING_CONTEXT, #0x2b2]
    cmp r2, #0
    bne parameters_stock
    .word 0xeb000000 | (((.Lowned_record - . - 8) >> 2) & 0x00ffffff)
    bne parameters_stock
    str r0, [r4, #8]
    // Capture metadata and the encode read the record of this shot.
    .word 0xeb000000 | (((.Lshot_store - . - 8) >> 2) & 0x00ffffff)
    // Fill the transient object like the native Standard branch, from the
    // adjustments of the record (r0), not from the native settings.
    add r3, r0, #(GRKIT_RECORD_PARAMETERS & ~0xff)
    add r3, r3, #(GRKIT_RECORD_PARAMETERS & 0xff)
#ifdef PROCESSING_KEPT_BYTE
    ldrb r2, [PROCESSING_OBJECT, #PROCESSING_KEPT_BYTE]
    push {r2}
#endif
    // r8 is at the stored bytes: those of the record, or in the live view of
    // the ADJ preview of a recipe of this record, those of the recipe
    // (GRKIT_HOST_PREVIEW_FN, runtime/recipe_preview.h). The defaults stay
    // those of the record.
.if GRKIT_HOST_PREVIEW_FN_BYTES != GRKIT_HOST_PREVIEW_FN + 4
.error "The Fn bytes of the preview follow its record"
.endif
    push {r8}
    mov r8, r3
    ldrb r2, [PROCESSING_CONTEXT, #0x2ac]
    cmp r2, #1
    bne parameters_own
    ldr r2, =GRKIT_HEADER_REFERENCE
    ldr r12, [r2, #GRKIT_HOST_PREVIEW]
    cmp r12, r0
    bne parameters_own
    add r2, r2, #(GRKIT_HOST_PREVIEW_FN & ~0xff)
    add r2, r2, #(GRKIT_HOST_PREVIEW_FN & 0xff)
    ldr r12, [r2], #4
    cmp r12, r0
    moveq r8, r2
parameters_own:
    add r1, PROCESSING_OBJECT, #0x1e0
    add r0, PROCESSING_OBJECT, #0x200
    adr r12, parameters_sources
parameters_fill:
    ldrb r2, [r12], #1
    cmp r2, #9
    subhs r2, r2, #0x10
    bhs parameters_store
    // A stored byte is the change from the default, and a default is
    // (native - 4) mod 9 (zero without a native look). The native value is
    // (stored + default + 4) mod 9. A stored byte above 8 counts as 0.
    add lr, r3, r2
    ldrb r2, [r8, r2]
    cmp r2, #8
    movhi r2, #0
    ldrb lr, [lr, #(GRKIT_RECORD_FN_DEFAULTS - GRKIT_RECORD_PARAMETERS)]
    add r2, r2, lr
    add r2, r2, #4
    cmp r2, #9
    subhs r2, r2, #9
    cmp r2, #9
    subhs r2, r2, #9
parameters_store:
    strh r2, [r1], #2
    cmp r1, r0
    bne parameters_fill
    pop {r8}
#ifdef DEVELOP_PARAMETERS
    // A RAW development takes the Fn adjustments of the record from the
    // Standard parameter set of the development model while the set holds
    // them, so that the parameter page of the development edits them
    // (runtime/develop.h). A value above 8 counts as neutral. r1 is at
    // +0x200, r3 at the adjustments of the record.
    push {r1, r3}
    ldr r0, =GRKIT_HEADER_REFERENCE
    ldr r2, [r0, #GRKIT_HOST_DEVELOP_FILLED]
    sub r12, r3, #(GRKIT_RECORD_PARAMETERS & ~0xff)
    sub r12, r12, #(GRKIT_RECORD_PARAMETERS & 0xff)
    cmp r2, r12
    bne develop_done
    ldr r2, =FW_DEVELOP_GUARD
    ldr r2, [r2]
    tst r2, #1
    beq develop_done
    ldr r2, =FW_DEVELOP_MODEL
    ldrb r12, [r2, #DEVELOP_STATE]
    cmp r12, #0
    beq develop_done
    add r2, r2, #DEVELOP_PARAMETERS
    sub r1, r1, #0x20
    adr r12, develop_slots
develop_copy:
    ldrb r0, [r12], #1
    cmp r0, #0xff
    beq develop_done
    ldrb r3, [r12], #1
    ldrb r0, [r2, r0]
    cmp r0, #8
    movhi r0, #4
    lsl r3, r3, #1
    strh r0, [r1, r3]
    b develop_copy
develop_done:
    pop {r1, r3}
#endif
#ifdef NATIVE_SATURATION_BEFORE_CURVES
    // A native look applies saturation after the tone curves, as GR IV does:
    // picture_post applies it, and the native processing gets the neutral
    // value. 0x20 is GRKIT_FEATURE_NATIVE_LOOK, and r1 is at +0x200.
    ldr r2, [r3, #(GRKIT_RECORD_FEATURES - GRKIT_RECORD_PARAMETERS)]
    tst r2, #0x20
    movne r2, #4
    strhne r2, [r1, #-0x20]
#endif
    // Fn Highlight below 0 also softens the curves of the record
    // (.Lsoft_curves). Keep the packet of this build and its level, 4 minus
    // the native value of the highlight halfword (+0x1e8), at least 0: the
    // live view and movies (context kinds 1 and 2) in the first pair, the
    // other builds in the second.
    ldrh r2, [r1, #-0x18]
    rsbs r2, r2, #4
    movlt r2, #0
    ldr r12, =GRKIT_HEADER_REFERENCE
    ldr r3, =GRKIT_HOST_SOFT_BUILDS
    add r12, r12, r3
    ldrb r3, [PROCESSING_CONTEXT, #0x2ac]
    cmp r3, #1
    cmpne r3, #2
    addne r12, r12, #8
    str r4, [r12]
    str r2, [r12, #4]
    // The grain stage of recorded pictures reads Shading, Clarity, grain, and
    // HDR Tone from the shot settings r7, which the native build writes for
    // the Image Control type. Write them as its Standard branch does: the
    // Shading (+0x1f4) and Clarity (+0x1f6) of the record, no grain (CORE.GRAIN
    // gives its own), and no HDR Tone. Else the native type's values apply.
    // Movies (context kind 2) keep the native bytes: the start of a recording
    // waits until the Shading byte is the one that the movie live view
    // started with, and a different byte holds the camera in that wait.
    ldrb r2, [PROCESSING_CONTEXT, #0x2ac]
    cmp r2, #2
    beq parameters_settings_done
    ldrh r2, [r1, #-0xc]
    ldrh r3, [r1, #-0xa]
    strb r2, [r7, #SETTINGS_SHADING]
    strb r3, [r7, #SETTINGS_CLARITY]
    mov r2, #0
    strb r2, [r7, #SETTINGS_GRAIN]
    strb r2, [r7, #SETTINGS_HDR]
parameters_settings_done:
#ifdef PROCESSING_KEPT_BYTE
    pop {r2}
    strb r2, [PROCESSING_OBJECT, #PROCESSING_KEPT_BYTE]
#endif
    pop {r0-r3, r12, pc}
// Source per halfword at +0x1e0: an index of GRKIT_RECORD_PARAMETERS, or 0x10
// plus a constant. Saturation, hue, key, contrast, highlight, shadow, 1,
// sharpness, 0, 0, shading, clarity, 0, 0, 0, 0.
parameters_sources:
    .byte 0, 1, 2, 3, 4, 5, 0x11, 6, 0x10, 0x10, 7, 8, 0x10, 0x10, 0x10, 0x10
#ifdef DEVELOP_PARAMETERS
// The parameter kind of each Fn adjustment in the set of the development
// model, then its halfword at +0x1e0 (parameters_sources), and 0xff.
develop_slots:
    .byte 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 7
    .byte PARAMETER_KIND_SHADING, 10, PARAMETER_KIND_CLARITY, 11, 0xff
    .balign 4
#endif
parameters_stock:
    mov r0, #0
    str r0, [r4, #8]
    // Other non-live-view builds, such as in-camera RAW development, record no effect.
    .word 0xeb000000 | (((.Lshot_store - . - 8) >> 2) & 0x00ffffff)
    pop {r0-r3, r12, lr}
    ldr pc, =HOOK_MODULE_PARAMETERS_TARGET
