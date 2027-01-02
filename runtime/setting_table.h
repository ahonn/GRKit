#ifndef GRKIT_SETTING_TABLE_H
#define GRKIT_SETTING_TABLE_H
/* The layout of the settings (runtime/settings.h), which INSTALL also
   writes. The settings table has the number of settings in word 0 and a
   count of changes in word 1. Then each setting has three words: its state
   file ID (0 when it is not saved), its value, and its number of values (0
   for a saved value that no loaded module has: it stays for the state file).
   The includer defines u16 and the header fields (runtime/abi.h). */
#define SETTINGS_ENTRY(handle) (2U + (handle) * 3U)
/* The capabilities of the core (GRKIT_CORE_<KEY>): each has a header word
   and a number of values. The resident loader saves the words. */
#define CORE_SETTING(handle) ((handle)-GRKIT_CORE_SETTING_BASE)
#define IS_CORE_SETTING(handle) (CORE_SETTING(handle)<GRKIT_CORE_SETTING_COUNT)
static __attribute__((unused)) const u16 core_setting_words[]={GRKIT_CORE_SETTING_WORDS};
static __attribute__((unused)) const u16 core_setting_values[]={GRKIT_CORE_SETTING_VALUES};
/* The module settings that came later than setting `of`, which they are used
   with (state file IDs), and their default (GRKIT_ADDED_SETTINGS). */
static __attribute__((unused)) const struct { u32 of, id, value; } added_settings[]={GRKIT_ADDED_SETTINGS};
#define ADDED_SETTINGS (sizeof(added_settings)/sizeof(added_settings[0]))
#endif
