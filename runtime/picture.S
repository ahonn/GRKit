#include "firmware.h"
#include "abi.h"
#include "hooks.h"
.syntax unified
.arm
.text
/* Picture processing hooks for effect extensions. They link into the Framing
   region. */

/* Only the DNG writer's crop tags call these stubs. Keep native validation
   and unsupported entry types, then restore the RAW crop of a Framing shot. */
.global picture_dng_origin
picture_dng_origin:
    push {r0,r1,r4,lr}
    ldr r12, =HOOK_PICTURE_DNG_ORIGIN_TARGET
    blx r12
    mov r2, #0
    b .Ldng_crop
.global picture_dng_size
picture_dng_size:
    push {r0,r1,r4,lr}
    ldr r12, =HOOK_PICTURE_DNG_SIZE_TARGET
    blx r12
    mov r2, #1
.Ldng_crop:
    pop {r0,r1,r4,lr}
    b picture_dng_crop

/* C uses soft-float; the native rectangle helper takes crop in s0 and
   aspect on the stack. picture_dng_rect(factor, rect): `factor` is the bits
   of the float crop factor, and rect is {width,height,absolute x,absolute y}
   of aspect 3:2. */
.fpu vfpv3
.thumb
.thumb_func
.global picture_dng_rect
picture_dng_rect:
    push {r4,lr}
    sub sp, sp, #8
    mov r4, r1
    vmov s0, r0
    movs r0, #0
    str r0, [sp]
    mov r0, r4
    adds r1, r4, #2
    adds r2, r4, #4
    adds r3, r4, #6
    ldr r4, =FW_DNG_NATIVE_RECT
    blx r4
    add sp, sp, #8
    pop {r4,pc}
.arm

#ifdef HOOK_MODULE_GAMMA_DIRTY
// Z=1 only for an owned record in r0. Preserves all registers.
picture_owned:
    push {r0-r3, lr}
    ldr r1, =GRKIT_HEADER_REFERENCE
    ldr r2, [r1, #GRKIT_HOST_COUNT]
    ldr r1, [r1, #GRKIT_HOST_RECORDS]
    cmp r2, #0
    beq 2f
1:  cmp r0, r1
    beq 3f
    add r1, r1, #GRKIT_RECORD_SIZE
    subs r2, r2, #1
    bne 1b
2:  movs r3, #1
3:  pop {r0-r3, pc}

// Replaces `ldrb r3, [r4, #0xe]` (the gamma stage flag) in the live-view diff.
.global module_gamma_dirty
module_gamma_dirty:
    push {r0-r2, r12, lr}
    ldrb r3, [r4, #0xe]
    ldr r0, [r5, #8]
    bl picture_owned
    movne r0, #0
    // The native diff sets the stage flags from native inputs only. When the
    // live-view record or the adjustments of a private record change, rebuild
    // the curves now, and the color matrix (+5, the monochrome weights and the
    // saturation) and the YCbCr matrix (+7, the post matrix) on the next
    // update: their stages have already run. This hook runs only for
    // ImageTuningLiveview.
    // A record change also forgets the gamma key (.Lgamma_cached). The
    // parametric curve of some native types (such as Cinema in the Image
    // Control preview of ADJ) fills the gamma table without GAMMA_BUILT, so
    // after it the key of the record would still match and skip the upload.
    ldr r1, =GRKIT_HEADER_REFERENCE
    ldr r2, [r1, #GRKIT_HOST_LIVE_RECORD]
    str r0, [r1, #GRKIT_HOST_LIVE_RECORD]
    subs r2, r2, r0
    movne r2, #1
    movne r12, #0
    strne r12, [r1, #GRKIT_HOST_GAMMA_KEY]
    ldr r12, [r1, #GRKIT_HOST_PARAMETER_CHANGES]
    ldr lr, [r1, #GRKIT_HOST_LIVE_PARAMETER_CHANGES]
    str r12, [r1, #GRKIT_HOST_LIVE_PARAMETER_CHANGES]
    cmp r12, lr
    cmpne r0, #0
    movne r2, #1
    cmp r2, #0
    strbne r2, [r4, #5]
    // The MultiAxial stage (+6) holds the hue sectors of a record.
    strbne r2, [r4, #6]
    strbne r2, [r4, #7]
    // Private records and record changes always rebuild the curves.
    orrs r2, r2, r0
    bne dirty_on
    // Native curves must also be rebuilt when leaving a private record.
    ldrb r0, [r5, #0x9b]
    cmp r0, #0
    bne dirty_resume
    ldr r0, [r4, #0x17c]
    add r0, r0, #(GAMMA_BUILT & ~0xff)
    ldr r2, [r0, #(GAMMA_BUILT & 0xff)]
    cmp r2, #0
    bne dirty_resume
dirty_on:
    mov r3, #1
dirty_resume:
    pop {r0-r2, r12, lr}
    ldr pc, =HOOK_MODULE_GAMMA_DIRTY_RESUME
#endif

/* Grain: the native grain stage of DigitalFilterProcess, which runs for
   recorded pictures only. SetEffectParameter reads the grain settings from the
   shot settings (r4 on GR IV, r5 on GR III); these hooks replace each load with
   the Grain level, and Off keeps the native value. The stage gate ignores grain
   for Standard, so the gate wrapper turns the stage on for any level. The gate
   runs before the parameter build of the shot, so for a GRKit effect it reads
   the Shading and Clarity of the native type; the wrapper decides from the
   record instead (picture_gate_flag). Extra Strong (level 4) takes the native
   strong grain, and the amplitude hooks scale its tables by GRAIN_EXTRA / 256. */
#ifndef GRAIN_EXTRA
#define GRAIN_EXTRA 384
#endif
#if defined(HOOK_GRAIN_ENABLE) || defined(HOOK_GRAIN_PARTICLE)
// r3 = the level minus 1: 0 to 3 for Weak to Extra Strong, or a value above 3
// for Off. The flags are those of `cmp r3, #3`. picture_grain_level gives the
// level of the Grain module, or the grain of the look while the module is Off.
// A RAW development reads the level of its own settings.
grain_level:
    push {r0-r2, r12, lr}
    sub sp, sp, #4
    bl picture_grain_level
    sub r3, r0, #1
    add sp, sp, #4
    pop {r0-r2, r12, lr}
    cmp r3, #3
    bx lr

// The flags ne while the Grain module draws the grain itself (its film
// styles, grain_film_like): the native stage then runs as for the System
// style, so whatever else it does stays the same, but with no amplitude,
// and the plane filter of the module adds the grain. Keeps the registers.
grain_module_draws:
    push {r0-r3, r12, lr}
    bl grain_film_like
    cmp r0, #0
    pop {r0-r3, r12, lr}
    bx lr

// Replaces the BL to the stage gate. r0 = plan, r1 = shot settings. The caller
// reloads r0 and r1 after the call.
.global grain_gate
grain_gate:
    push {r0, lr}
    ldr r12, =HOOK_GRAIN_GATE_TARGET
    blx r12
    ldr r0, [sp]
    ldrb r0, [r0, #GRAIN_GATE_FLAG]
    bl picture_gate_flag
    ldr r1, [sp]
    strb r0, [r1, #GRAIN_GATE_FLAG]
    bl grain_level
    pop {r0, lr}
    movls r3, #1
    strbls r3, [r0, #GRAIN_GATE_FLAG]
    bx lr
#endif

#if defined(HOOK_GRAIN_SIZE) || defined(HOOK_GRAIN_FILL)
// r0 = the float bits of the APEX Sv of the shot. Returns in r0 the size 0
// small, 1 medium, or 2 large of CORE.GRAIN_SIZE: 1 to 3 give 0 to 2, and
// Auto (0) follows the ISO: small to ISO 400, medium to ISO 800, large above.
// The native ISO index is round((Sv - 1) * 3), so ISO 400 ends at Sv 43/6 and
// ISO 800 at Sv 49/6. For a positive float, the bit patterns compare as the
// values. A negative value, an infinity, or a NaN gives small grain. Changes r1
// and the flags.
grain_size_of:
    push {r0, r2, r3, r12, lr}
    sub sp, sp, #4
    bl picture_grain_size
    mov r1, r0
    add sp, sp, #4
    pop {r0, r2, r3, r12, lr}
    sub r1, r1, #1
    cmp r1, #2
    movls r0, r1
    bxls lr
    ldr r1, =0x7f800000
    cmp r0, r1
    movhs r0, #0
    bxhs lr
    ldr r1, =0x40e55555
    cmp r0, r1
    movlo r0, #0
    bxlo lr
    ldr r1, =0x4102aaab
    cmp r0, r1
    movlo r0, #1
    movhs r0, #2
    bx lr
#endif

#ifdef GRKIT_ROUGH_GRAIN
// Sets the flags from picture_rough: NE when the look of this shot takes the
// Rough grain of the firmware. Keeps r0 to r2. Changes r3.
grain_rough:
    push {r0-r2, r12, lr}
    sub sp, sp, #4
    bl picture_rough
    mov r3, r0
    add sp, sp, #4
    pop {r0-r2, r12, lr}
    cmp r3, #0
    bx lr

// GR IV replaces `ldrb r3, [r4, #0x79c]`, the type test of SetEffectParameter
// (`cmp r3, #0x1c`), which selects Rough for type 28, Grainy. The other uses of
// the type keep the native value.
.global grain_type
grain_type:
    push {lr}
    bl grain_rough
    pop {lr}
    movne r3, #0x1c
    ldrbeq r3, [r4, #0x79c]
    bx lr
#endif

#ifdef HOOK_GRAIN_ENABLE
// GR IV replaces `ldrb r3, [r4, #0x7b5]` (grain on). A cmp of r3 follows each
// replaced load, so the hooks may change the flags. Rough takes the defaults
// of Grainy: grain on, strength 1, size 1.
.global grain_enable
grain_enable:
    push {lr}
#ifdef GRKIT_ROUGH_GRAIN
    bl grain_rough
    movne r3, #1
    popne {pc}
#endif
    bl grain_level
    pop {lr}
    movls r3, #1
    ldrbhi r3, [r4, #0x7b5]
    bx lr

// Replaces `ldrb r3, [r4, #0x7b7]` (strength 0..2): weak, medium, strong.
// Extra Strong takes strong.
.global grain_strength
grain_strength:
    push {lr}
#ifdef GRKIT_ROUGH_GRAIN
    bl grain_rough
    movne r3, #1
    popne {pc}
#endif
    bl grain_level
    pop {lr}
    ldrbhi r3, [r4, #0x7b7]
    bxhi lr
    cmp r3, #2
    movhi r3, #2
    bx lr

#ifdef HOOK_GRAIN_AMPLITUDE
// GR IV replaces `mov r0, #0x200` after the load of the luma amplitude r5 of
// the grain tables (the 3 x 3 tables at 0x53b4bf3c by strength and size).
// Each table entry is the input plus or minus min(input, 255 - input, r5),
// so a larger r5 stays inside 0..255. Extra Strong scales r5. The default grain
// of a Monochrome look takes the amplitude that GR IV Monochrome reads for a
// full picture at strength 2 and size 1: 80, where a color camera reads 40. A
// small picture reads 13 on both. In the film styles r5 is 0, so each
// entry is its input.
.global grain_amplitude
grain_amplitude:
    push {r0-r3, r12, lr}
    bl picture_look_grain_on
    cmp r0, #0
    beq 2f
    cmp r5, #40
    moveq r5, #80
2:  pop {r0-r3, r12, lr}
    push {r3, lr}
    bl grain_level
    cmp r3, #3
    bne 1f
    mov r3, #GRAIN_EXTRA
    mul r5, r3, r5
    lsr r5, r5, #8
1:  bl grain_module_draws
    movne r5, #0
    pop {r3, lr}
    mov r0, #0x200
    bx lr
#endif
#endif

#ifdef HOOK_GRAIN_SIZE
// Replaces `ldrb r3, [r4, #0x7b6]` (size 0..2) with the size of
// CORE.GRAIN_SIZE (grain_size_of). +0xba0 holds the float APEX Sv that the
// EXIF ISO uses (0x537fe338).
.global grain_size
grain_size:
    push {r0, r1, lr}
#ifdef GRKIT_ROUGH_GRAIN
    bl grain_rough
    movne r3, #1
    popne {r0, r1, pc}
#endif
    bl grain_level
    ldrbhi r3, [r4, #0x7b6]
    bhi 1f
    ldr r0, [r4, #0xba0]
    bl grain_size_of
    mov r3, r0
1:  pop {r0, r1, pc}
#endif

#ifdef HOOK_GRAIN_PARTICLE
// GR III replaces `ldrb r3, [r5, #0x795]` (Particle 0..3). The granulation
// scales the noise amplitude by 256, 128, or 64 for Particle 1, 2, or 3
// (0x5367ae28), so level 1..3 maps to Particle 3..1, and Extra Strong to
// Particle 1 (grain_amplitude then scales it). The hook also stores
// the grain of the shot for the noise fill: 0 for the native noise, else
// the size 1 to 3.
.global grain_particle
grain_particle:
    push {r0, r1, lr}
#ifdef HOOK_GRAIN_FILL
    bl grain_level
    movhi r0, #0
    bhi 1f
    ldr r0, [r5, #GRAIN_SV]
    bl grain_size_of
    add r0, r0, #1
1:  ldr r1, =GRKIT_HEADER_REFERENCE
    str r0, [r1, #GRKIT_HOST_GRAIN_SHOT]
#endif
    bl grain_level
    ldrbhi r3, [r5, #0x795]
    bhi 2f
    cmp r3, #2
    movhi r3, #2
    rsb r3, r3, #3
2:  pop {r0, r1, pc}

#ifdef HOOK_GRAIN_AMPLITUDE
// GR III replaces `cmp r5, #2`, the first test of the amplitude choice by the
// Particle r5 (256, 128, or 64), and goes on after it (0x5367ae40) with r6 =
// the amplitude. Extra Strong takes GRAIN_EXTRA, and the film styles 0
// (the fill is neutral then too, grain_noise). r3 and lr are free here.
.global grain_amplitude
grain_amplitude:
    push {r3, lr}
    bl grain_level
    cmp r3, #3
    moveq r6, #GRAIN_EXTRA
    beq 1f
    cmp r5, #2
    moveq r6, #0x80
    beq 1f
    cmp r5, #3
    moveq r6, #0x40
    movne r6, #0x100
1:  bl grain_module_draws
    movne r6, #0
    pop {r3, lr}
    ldr pc, =FW_GRAIN_AMPLITUDE_DONE
#endif
#endif

#ifdef HOOK_GRAIN_FILL
// GR III replaces the BL to the noise fill of the granulation: r0 = the noise
// plane, r1 = pitch x height. grain_noise (picture.c) also needs the pitch and
// the height, which the granulation keeps in its frame.
.global grain_fill
grain_fill:
    ldr r2, [fp, #-GRAIN_FILL_PITCH]
    ldr r3, [fp, #-GRAIN_FILL_HEIGHT]
    b grain_noise
#endif

/* Capture: record the effect of this shot as the Image Control tag. Replaces
   the ImageTone BL in PentaxMakernoteEntryDataSetter. r1 is the IFD entry, and
   r2 the shot settings. FW_IFD_SET_SHORT(entry, 0, value) stores the u16 tag
   value. A shot without a private record keeps the native tag. A playback
   edit keeps the effect of its photo (picture_capture_tone_record). The maker
   note of a movie has its own ImageTone BL, with the same registers:
   picture_movie_tone records the effect of movies (picture_movie_record). */
.macro CAPTURE_TONE_STUB name, record, target
.global \name
\name:
    push {r0-r4, lr}
    mov r0, r2
    bl \record
    mov r12, r0
    pop {r0-r4, lr}
    cmp r12, #0
    ldreq pc, =\target
    mov r0, r1
    mov r1, #0
    add r12, r12, #(GRKIT_RECORD_CODE & ~0xff)
    ldrh r2, [r12, #(GRKIT_RECORD_CODE & 0xff)]
    ldr pc, =FW_IFD_SET_SHORT
.ltorg
.endm
CAPTURE_TONE_STUB picture_capture_tone, picture_capture_tone_record, HOOK_PICTURE_CAPTURE_TONE_TARGET
CAPTURE_TONE_STUB picture_movie_tone, picture_movie_record, HOOK_PICTURE_MOVIE_TONE_TARGET

/* JPEG header setup of a write and of an in-camera rewrite: the BL to the
   APP1 Exif setup, r0 = writer, r1 = image information. After a successful
   setup, picture_jpeg_xmp (picture.c) adds the XMP segment of the look before
   APP7. The setup result returns. */
.macro JPEG_HEADER_STUB name, target
.global \name
\name:
    push {r0, r1, r4, lr}
    ldr r12, =\target
    blx r12
    movs r4, r0
    beq 1f
    ldr r0, [sp]
    ldr r1, [sp, #4]
    bl picture_jpeg_xmp
1:  mov r0, r4
    add sp, sp, #8
    pop {r4, pc}
.endm
#ifdef HOOK_PICTURE_JPEG_HEADER_TARGET
JPEG_HEADER_STUB picture_jpeg_header, HOOK_PICTURE_JPEG_HEADER_TARGET
#endif
#ifdef HOOK_PICTURE_JPEG_REWRITE_TARGET
JPEG_HEADER_STUB picture_jpeg_rewrite, HOOK_PICTURE_JPEG_REWRITE_TARGET
#endif

#ifdef HOOK_PICTURE_DNG_XMP
/* The DNG writer adds the entries of IFD0 in tag order (r4 the entry
   factory, r5 IFD0). Before the Copyright entry, picture_dng_xmp_add adds
   the XMP entry (tag 700); then the replaced instruction runs. */
.global picture_dng_xmp
picture_dng_xmp:
    push {r0-r3, r12, lr}
    mov r0, r4
    mov r1, r5
    bl picture_dng_xmp_add
    pop {r0-r3, r12, lr}
    .inst HOOK_PICTURE_DNG_XMP_STOCK
    ldr pc, =HOOK_PICTURE_DNG_XMP_RESUME
.ltorg
#endif
/* The tag setter of the DNG writer, at its first instruction: r0 = the
   setter, r1 = the entry of IFD0 to set. picture_dng_xmp_set (picture.c)
   gives the XMP entry the crop of the shot. */
/* The BL of the DNG writer to the layout of its IFDs, once for each DNG:
   r0 = the writer, r1 = the metadata. The writer is made once, so first
   picture_dng_prepare (picture.c) gives its entries the XMP packet and the
   UTC Offset of this DNG; then the layout runs. */
#ifdef HOOK_PICTURE_DNG_LAYOUT_TARGET
.global picture_dng_layout
picture_dng_layout:
    push {r0-r3, r12, lr}
    bl picture_dng_prepare
    pop {r0-r3, r12, lr}
    ldr pc, =HOOK_PICTURE_DNG_LAYOUT_TARGET
.ltorg
#endif
#ifdef HOOK_PICTURE_DNG_SET
.global picture_dng_set
picture_dng_set:
    push {r0-r3, r12, lr}
    bl picture_dng_xmp_set
    pop {r0-r3, r12, lr}
    .inst HOOK_PICTURE_DNG_SET_STOCK
    ldr pc, =HOOK_PICTURE_DNG_SET_RESUME
.ltorg
#endif

/* The BL of the JPEG writer (ExifJpegMetaDataWriter::WriteMetaData) to the
   layout of its Exif segment: r0 = the writer, r1 = the metadata. First
   picture_exif_offset (picture.c) adds or sets the offset entries of UTC
   Offset in the Exif IFD; then the layout runs. */
#ifdef HOOK_PICTURE_EXIF_PREPARE_TARGET
.global picture_exif_prepare
picture_exif_prepare:
    push {r0-r3, r12, lr}
    bl picture_exif_offset
    pop {r0-r3, r12, lr}
    ldr pc, =HOOK_PICTURE_EXIF_PREPARE_TARGET
.ltorg
#endif
/* The BL of the Exif setter of the JPEG writer to the base Exif setter, for
   each entry after the layout: r0 = the setter, r1 = the entry. The base
   setter writes ExifVersion; then picture_exif_version_set (picture.c) makes
   it 0231 for a JPEG with the offset tags. The result of the base setter
   returns. */
#ifdef HOOK_PICTURE_EXIF_VERSION_TARGET
.global picture_exif_version
picture_exif_version:
    push {r0, r1, r4, lr}
    ldr r12, =HOOK_PICTURE_EXIF_VERSION_TARGET
    blx r12
    mov r4, r0
    ldr r0, [sp, #4]
    bl picture_exif_version_set
    mov r0, r4
    add sp, sp, #8
    pop {r4, pc}
.ltorg
#endif
/* The DNG writer adds the entries of the Exif IFD in tag order (r4 the
   entry factory, r5 the IFD). Before the ExposureBiasValue entry,
   picture_dng_offset_add adds the offset entries of UTC Offset; then the
   replaced instruction runs. */
#ifdef HOOK_PICTURE_DNG_OFFSET
.global picture_dng_offset
picture_dng_offset:
    push {r0-r3, r12, lr}
    mov r0, r4
    mov r1, r5
    bl picture_dng_offset_add
    pop {r0-r3, r12, lr}
    .inst HOOK_PICTURE_DNG_OFFSET_STOCK
    ldr pc, =HOOK_PICTURE_DNG_OFFSET_RESUME
.ltorg
#endif

#ifdef HOOK_PICTURE_TRANSFER_SIZE
/* The size check of the copy of a picture for a phone, at its test for the
   end of the lists of sizes that the camera resizes. Before the end, the
   check goes on. At the end, when the check has a size object for the copy,
   picture_transfer_fit (picture.c) gives a size for the copy from the size
   of the picture; the firmware setter stores it, and the check succeeds as
   for a size of a list. Without that size, or for the caller that only asks
   whether the camera resizes the picture, the check fails as the camera's
   does, and the camera sends the whole file. */
.global picture_transfer_size
picture_transfer_size:
    cmp r2, #0
    ldrne pc, =HOOK_PICTURE_TRANSFER_SIZE_RESUME
    cmp r5, #0
    beq 1f
    ldr r1, [r0, #4]
    ldr r0, [r0]
    bl picture_transfer_fit
    movs r2, r0, lsr #16
    beq 1f
    uxth r1, r0
    mov r0, r5
    ldr r3, =FW_TRANSFER_SET
    blx r3
    mov r4, #0
    ldr pc, =FW_TRANSFER_DONE
1:  ldr pc, =FW_TRANSFER_MISS
.ltorg
#endif

/* Capture: the maker-note adjustments (tag 0x247) of a GRKit shot. Replaces
   the BL to the native fill: r0 = the setter + 8, r1 is the IFD entry, and r2
   the shot settings. The native fill runs first, and its result returns. The
   maker note of a movie has its own BL to the fill: picture_movie_parameters
   writes the adjustments of the effect of movies. */
.macro CAPTURE_PARAMETERS_STUB name, record, target
.global \name
\name:
    push {r1, r2, r4, lr}
    ldr r12, =\target
    blx r12
    mov r4, r0
    ldr r0, [sp]
    ldr r1, [sp, #4]
    bl \record
    mov r0, r4
    pop {r1, r2, r4, pc}
.ltorg
.endm
CAPTURE_PARAMETERS_STUB picture_capture_parameters, picture_record_parameters, HOOK_PICTURE_CAPTURE_PARAMETERS_TARGET
CAPTURE_PARAMETERS_STUB picture_movie_parameters, picture_movie_parameters_record, HOOK_PICTURE_MOVIE_PARAMETERS_TARGET

// JpegEncodeMacroProcess::Execute entry: r0 = process, r1 = message. The stub
// keeps every argument and replays the displaced `mov ip, sp`. With a canvas
// pool (runtime/canvas_shot.h), it also calls Execute, which takes only r0
// and r1, and runs picture_encode_done(process, message) after it returns
// with its result.
.global picture_encode_entry
picture_encode_entry:
    push {r0-r3, r12, lr}
    bl picture_encode
    pop {r0-r3, r12, lr}
#ifdef FW_IMAGE_POOL
    push {r0, r1, r4, lr}
    bl 1f
    mov r4, r0
    ldr r0, [sp]
    ldr r1, [sp, #4]
    bl picture_encode_done
    mov r0, r4
    pop {r2, r3, r4, pc}
1:
#endif
    mov r12, sp
    ldr pc, =HOOK_PICTURE_ENCODE_ENTRY_RESUME
.ltorg

#ifdef HOOK_PICTURE_DEVELOP_TONE
/* The start of a RAW development: this replaces the BL that gives its initial
   Image Control. picture_develop_start (runtime/picture.c) sets the effect and
   clears the Framing ratio of the development, then the native conversion
   runs. */
.global picture_develop_tone
picture_develop_tone:
    push {r0-r3,r12,lr}
    bl picture_develop_start
    pop {r0-r3,r12,lr}
    ldr pc, =HOOK_PICTURE_DEVELOP_TONE_TARGET
#endif

#ifdef HOOK_CANVAS_REVIEW
/* The review after a shot (CANVAS_REVIEW). Replaces the BL that copies the
   descriptor of its picture (r1) into the playback (r0). The copy runs
   first, then canvas_review_c(copy), and the result of the copy returns. */
.global canvas_review
canvas_review:
    push {r4, r5, r6, lr}
    mov r4, r0
    ldr r12, =HOOK_CANVAS_REVIEW_TARGET
    blx r12
    mov r5, r0
    mov r0, r4
    bl canvas_review_c
    mov r0, r5
    pop {r4, r5, r6, pc}
.ltorg
#endif

#if defined(HOOK_CANVAS_FILTER_0) && defined(HOOK_CANVAS_FILTER_1)
/* The canvas of CORE.BORDER: the BLs of DigitalFilterProcess to its filter
   step, which runs the Shading and the Clarity of an Image Control on the
   pictures of a job (r1, runtime/canvas_shot.h). The filter step takes its
   arguments in r0 to r2 only, so the stub calls it with a frame of its own:
   the descriptor copies of canvas_filter_c(job, frame) live in that frame
   until the step returns, then canvas_filter_end(job, frame) gives the job
   its own descriptors again. The result of the step returns. */
/* runtime/canvas_shot.h: two saved words and two descriptor copies of 0x40
   bytes; with the six saved registers, sp stays a multiple of 8. */
#define CANVAS_FILTER_FRAME 0x88
.macro CANVAS_FILTER name, target
.global \name
\name:
    push {r4-r8, lr}
    sub sp, sp, #CANVAS_FILTER_FRAME
    mov r4, r0
    mov r5, r1
    mov r6, r2
    mov r7, r3
    mov r0, r1
    mov r1, sp
    bl canvas_filter_c
    mov r0, r4
    mov r1, r5
    mov r2, r6
    mov r3, r7
    ldr r12, =\target
    blx r12
    mov r4, r0
    mov r0, r5
    mov r1, sp
    bl canvas_filter_end
    mov r0, r4
    add sp, sp, #CANVAS_FILTER_FRAME
    pop {r4-r8, pc}
.ltorg
.endm
CANVAS_FILTER canvas_filter_0, HOOK_CANVAS_FILTER_0_TARGET
CANVAS_FILTER canvas_filter_1, HOOK_CANVAS_FILTER_1_TARGET
#endif

#if defined(HOOK_CANVAS_R2Y) && defined(HOOK_CANVAS_RESIZE)
/* The canvas of CORE.BORDER (runtime/canvas_shot.h). Replaces the BL to the
   R2Y stripe send of StillMake: canvas_r2y_c(module, config) runs first,
   then the send with the stock registers. */
.global canvas_r2y
canvas_r2y:
    push {r0-r3,r12,lr}
    sub r0, CANVAS_R2Y_MODULE_REG, #CANVAS_R2Y_MODULE_BIAS
    mov r1, CANVAS_R2Y_CONFIG_REG
    bl canvas_r2y_c
    pop {r0-r3,r12,lr}
    ldr pc, =HOOK_CANVAS_R2Y_TARGET
.ltorg
/* After the resize of BackResize: canvas_resize_c(module, config), then the
   replaced instruction. */
.global canvas_resize
canvas_resize:
    push {r0-r3,r12,lr}
    mov r0, CANVAS_RESIZE_MODULE_REG
    mov r1, CANVAS_RESIZE_CONFIG_REG
    bl canvas_resize_c
    pop {r0-r3,r12,lr}
    CANVAS_RESIZE_STOCK
    ldr pc, =HOOK_CANVAS_RESIZE_RESUME
.ltorg
#endif
