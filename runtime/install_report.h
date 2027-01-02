#ifndef GRKIT_INSTALL_REPORT_H
#define GRKIT_INSTALL_REPORT_H
/* A part of the installer: GRKIT/REPORT.TXT. installer.c includes it once, in
   its order, after the helpers and the state that this part uses.

   The result of each boot for a person: the modules and why one did not
   load, the effects, and the safe mode. INSTALL writes it only when its text
   changes, in place: on GR IV exFAT a rename that replaces a file made the
   later requests of the camera fail. */
#define REPORT_MAX 8192U
static char report_text[REPORT_MAX + 1], report_old[REPORT_MAX + 1];
static u32 report_length;
_Static_assert(GRKIT_RECIPE_MODULES == 4U, "the report names the modules of the recipe settings: Glow, Border, Grain, Dust & Scratches");
static void say(const char *text)
{
    while (*text && report_length < REPORT_MAX) report_text[report_length++] = *text++;
}
static void say_number(u32 value)
{
    char digits[12]; u32 n = sizeof(digits) - 1;
    digits[n] = 0;
    do { digits[--n] = (char)('0' + value % 10); value /= 10; } while (value);
    say(digits + n);
}
/* Why a module did not load (runtime/module_link.h). */
static const char *module_reason(u32 status)
{
    switch (status) {
    case GRM_BAD_FILE: return "it is not a module file that this GRKit reads";
    case GRM_BAD_ABI: return "it needs another version of GRKit";
    case GRM_MISSING_IMPORT: return "it calls a function that GRKit does not have: ";
    case GRM_BAD_DESCRIPTOR: return "its description is not valid";
    case GRM_NO_ROOM: return "the modules need more memory than GRKit has";
    case GRM_MISSING_SETTING: return "it uses a setting that no module has: ";
    case GRM_POINT_UNAVAILABLE: return "this build of the camera firmware lacks a part that it needs";
    default: return "INSTALL stopped";
    }
}
/* The camera line (read_camera in installer.c), such as "GR IIIx 1.70". */
static void say_camera(void)
{
    if (!camera_read) return;
    say("Camera: ");
    if (camera_name) { say(camera_name); say(camera_model); say(" "); }
    else say("unknown, firmware ");
    say_number(camera_major); say(camera_minor < 10 ? ".0" : "."); say_number(camera_minor); say("\r\n");
}
/* The recipes part of REPORT.TXT: the count, the recipes that are on, those
   that INSTALL turned off past GRKIT_RECIPE_ON_MAX, the import of a package
   library, then each recipe that is on and cannot apply in full
   (check_recipes). */
static void say_recipes(void)
{
    if (!recipes_count && recipes_import == RECIPES_IMPORT_NONE) return;
    say("\r\nRecipes (GRKIT\\RECIPES.TXT): "); say_number(recipes_count); say(" of "); say_number(GRKIT_RECIPE_SLOTS);
    say(", "); say_number(recipes_on); say(" on of "); say_number(GRKIT_RECIPE_ON_MAX);
    if (recipes_turned_off) { say(", "); say_number(recipes_turned_off); say(" turned off"); }
    say("\r\n");
    if (recipes_import == RECIPES_IMPORT_DAMAGED)
        say("The recipes of the package are damaged: none added. Download GRKit again.\r\n");
    else if (recipes_import == RECIPES_IMPORT_READ) {
        say("From the package: "); say_number(recipes_added); say(" added");
        if (recipes_same) { say(", "); say_number(recipes_same); say(" already there"); }
        if (recipes_switched) { say(", "); say_number(recipes_switched); say(" turned on or off"); }
        if (recipes_full) { say(", "); say_number(recipes_full); say(" left out: at most "); say_number(GRKIT_RECIPE_SLOTS); }
        if (recipes_other) { say(", "); say_number(recipes_other); say(" of another camera"); }
        if (recipes_bad) { say(", "); say_number(recipes_bad); say(" not valid"); }
        say("\r\n");
    }
    if (!recipe_problem_count) return;
    say("Recipes that do not apply in full:\r\n");
    for (u32 i = 0; i < recipe_problem_count; ++i) {
        const struct recipe_problem *p = &recipe_problems[i];
        if (p->name[0]) say(p->name);
        else { say("recipe "); say_number(p->recipe); }
        say(p->problem == RECIPE_PROBLEM_EFFECT ? ": its effect is not installed, or Film Look does not run\r\n" :
            p->problem == RECIPE_PROBLEM_GRAIN ? ": its Grain needs the Grain module\r\n" :
            p->problem == RECIPE_PROBLEM_MODULE(0) ? ": its Glow needs the Glow module\r\n" :
            p->problem == RECIPE_PROBLEM_MODULE(1) ? ": its Border needs the Border module\r\n" :
            p->problem == RECIPE_PROBLEM_MODULE(2) ? ": its Grain style needs the Grain module\r\n" :
            ": its Dust & Scratches needs the Dust & Scratches module\r\n");
    }
    if (recipe_problems_more) { say("and "); say_number(recipe_problems_more); say(" more\r\n"); }
}
static void write_report(int status)
{
    report_length = 0;
    say("GRKit "); say(GRKIT_VERSION); say(" ("); say(target_marker + sizeof("GRKIT_TARGET=") - 1); say(")\r\n");
    say_camera();
    if (status) { say("\r\nGRKit did not install: error "); say_number((u32)status); say(".\r\n"); }
    /* The check of the plan that failed (installer.c: PLAN_CHECK_*). */
    if (status == STATUS_PLAN && install_plan_check) {
        say("Plan check "); say_number(install_plan_check); say(", value "); say_number(install_plan_value); say(".\r\n");
    }
    if (safe_mode) say("\r\nSafe mode: GRKIT\\SAFE exists, so no module loads. Delete it to load the modules.\r\n");
    if (profile_mode) say("\r\nProfile: GRKIT\\PROFILE exists, so GRKit writes its CPU use to GRKIT\\PROFILE.LOG. Delete it to stop.\r\n");
    say("\r\nModules (the package, and GRKIT\\MODULES):\r\n");
    if (!module_count) say("none\r\n");
    for (u32 i = 0; i < module_count; ++i) {
        say(module_names[i]);
        if (module_source[i]) say(" (GRKIT\\MODULES)");
        u32 result = module_status[i];
        if (!result && (module_usable >> i & 1))
            say(module_off[i] ? "  loaded, stopped: Enable is Off in the GRKit tab of MENU\r\n" :
                !all_off ? "  loaded\r\n" :
                start_choice == MANAGE_START_OFF ? "  loaded, stopped: Enable at Start is Off in the GRKit tab of MENU\r\n" :
                "  loaded, stopped: Enable GRKit is Off in the GRKit tab of MENU\r\n");
        else if (result == MANAGE_SAFE) say("  not loaded: safe mode\r\n");
        else if (result == GRM_COLOR_ONLY) say("  not loaded: it needs a camera with a color sensor\r\n");
        else {
            say("  not loaded: error "); say_number(result); say(", "); say(module_reason(result));
            say(module_detail[i]); say("\r\n");
        }
    }
    if (module_overflow) {
        say_number(module_overflow);
        say(" more module files are not loaded. GRKit loads at most "); say_number(GRKIT_MODULES_MAX); say(" modules.\r\n");
    }
    say("\r\nEffects (GRKIT\\EFFECTS):\r\n");
    if (!listed_count) say(tone_used() ? "none\r\n" : "none: no module uses them\r\n");
    for (u32 i = 0; i < listed_count; ++i) {
        char name[CATALOG_EFFECT_NAME_MAX + 1]; u32 k = 0;
        while (k < CATALOG_EFFECT_NAME_MAX && listed[i][CATALOG_EFFECT_NAME + k]) { name[k] = (char)listed[i][CATALOG_EFFECT_NAME + k]; ++k; }
        name[k] = 0;
        say(name); say(" ("); say(names[i]); say(")");
        if (listed_status[i] == EFFECT_LOADED)
            /* After INSTALL, the effects are of no use without a loaded
               module that uses them, such as Film Look. */
            say(status || (capabilities_used & GRKIT_CORE_TONE_BIT) ? "  loaded\r\n" : "  not used: no loaded module uses effects\r\n");
        else if (listed_status[i] == EFFECT_OFF && listed_record[i] != EFFECTS_NO_RECORD)
            say("  loaded, hidden: Off in the GRKit tab of MENU\r\n");
        else if (listed_status[i] == EFFECT_OFF) say("  not loaded: Off in the GRKit tab of MENU\r\n");
        else if (listed_status[i] == EFFECT_OVER) { say("  not loaded: GRKit installs at most "); say_number(MAX_COUNT); say(" effects\r\n"); }
        else if (listed_status[i] == EFFECT_CODE_TAKEN) say("  not loaded: an effect with a smaller ID has its code, so a recipe could not tell them apart\r\n");
        else if (listed_status[i] == EFFECT_COLOR) say("  not used: a color effect on a camera with a monochrome sensor\r\n");
        else say("  not loaded: the file changed during the start\r\n");
    }
    if (overflow_count) {
        say_number(overflow_count);
        say(" more effect files are not listed. GRKit lists at most "); say_number(EFFECTS_LISTED); say(" effects.\r\n");
    }
    if (monochrome_card) say("This camera has a monochrome sensor: GRKit lists only monochrome effects.\r\n");
    say_recipes();
    /* A new card has no GRKIT folder until this start. */
    long made = syscall6(39, (u32)data_path, 0755, 0, 0, 0, 0);
    if (made < 0 && made != -17) return;
    long had = read_text(report_path, (u8 *)report_old, sizeof(report_old));
    if (had == (long)report_length && equal((const u8 *)report_old, (const u8 *)report_text, report_length)) return;
    write_file(report_path, (const u8 *)report_text, report_length);
}
#endif
