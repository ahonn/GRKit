#ifndef GRKIT_FLASH_H
#define GRKIT_FLASH_H
/* Flash compensation (CORE.FLASH_COMP). With a flash whose output the camera
   sets, the camera computes the flash exposure of a shot in EV from the
   distance of the subject, the aperture, the sensitivity, and its own
   corrections, then sets the output from it: each EV is a step of the
   output that doubles or halves the light. The hook at the end of that
   computation (runtime/framing.S: flash_exposure) adds the EV of
   flash_compensation, so the flash gives that much more or less light,
   within the output range of the flash. The exposure of the background
   does not change.

   The includer defines u32 and CAPABILITY_USED (runtime/aspect.h), and
   includes runtime/settings.h. */

/* The EV of each value as float bits: 0, +1/3, +2/3, +1, then -1/3 to -2. */
static const u32 flash_comp_bits[GRKIT_CORE_FLASH_COMP_VALUES]={
    0x00000000U,0x3eaaaaabU,0x3f2aaaabU,0x3f800000U,
    0xbeaaaaabU,0xbf2aaaabU,0xbf800000U,0xbfaaaaabU,0xbfd55555U,0xc0000000U};

/* The EV to add to the flash exposure of a shot, as float bits: 0 while no
   loaded module uses CORE.FLASH_COMP. */
u32 flash_compensation(void) {
    volatile u32 *h=framing_header();
    if(!CAPABILITY_USED(h,GRKIT_CORE_FLASH_COMP)) return 0;
    return flash_comp_bits[setting_value(h,GRKIT_CORE_FLASH_COMP)];
}
#endif
