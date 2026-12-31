#ifndef GRKIT_MENU_RECIPES_H
#define GRKIT_MENU_RECIPES_H
/* The page of the Recipes module in the GRKit tab of MENU
   (runtime/menu_listed.h). The person chooses a recipe first, then what to
   do with it.

   - Enable, then Options, which chooses the recipes that ADJ shows, as the
     Options of other modules choose their values (runtime/menu_listed.h),
     then Order, which orders the recipes (recipe_move).
   - Recipes shows the recipe that the current settings match, else Off
     while they match Off. Its value page lists Off, then each recipe that
     is on (runtime/recipes.h), also those that ADJ does not show, with the
     mark on that entry and the cursor on it, else on the first recipe. The
     camera keeps the recipes that are off for the site and does not list
     them.
   - OK on Off applies it (RECIPE_ENTRY_OFF) and returns to the Recipes
     page, as Apply does.
   - OK on a recipe shows the page of the recipe in place of the list, with
     the name of the recipe as its title: Apply, View, Update, Rename, and
     Delete.
     MENU there returns to the list, with the cursor on the recipe. A list
     that has the mark starts with the cursor on the mark
     (recipes_row_cursor).
     - Apply applies the recipe and returns to the Recipes page, with the
       cursor on Recipes, as Update and OK on Off do. The messages are those
       of ADJ: each setting that the apply left out, before the return, or
       the reason of a recipe that cannot apply, whose page stays.
     - View opens the camera information page, as About GRKit does, with
       the name of the recipe as its title and its own lines hidden. The
       live view paints the settings of the recipe on its canvas
       (runtime/menu_about.h, runtime/viewfinder.h: view_paint). MENU there
       returns to the actions with the cursor on View.
     - Update asks with the confirm box, as Delete does. Execute writes the
       current settings into the recipe, as Save Settings captures them
       (recipe_update), and returns to the Recipes page. The recipe keeps
       its name, its place, and whether ADJ shows it.
     - Rename opens the keyboard of the camera with the name, and the
       keyboard returns to the page of the recipe.
     - Delete asks with the confirm box of the core, Execute or Cancel, the
       cursor on Cancel. Execute deletes the recipe and returns to the list
       with the cursor on the recipe after it, or on the last recipe, unless
       the list has the mark. With fewer than 2 recipes left, the Order row
       goes, so it returns to the Recipes page instead, with the cursor on
       Recipes.
   - Save Settings adds a recipe that is on, then opens the keyboard with
     its name. OK keeps the recipe; MENU on the keyboard takes it back
     (recipe_save_left). Its row shows the number of recipes that are on and the most
     of them, and while no recipe can be on, OK does nothing.
   - Without a recipe, Recipes lists only Off. The undo steps show only in
     ADJ.

   The list and the page of a recipe are one own value page of the Recipes
   row, which shows the page of a recipe while MENU_ROWS_PAGE_STATE holds
   it. So MENU, OK, the boxes, and a half-press work as on any own value
   page (core.h: Setting, runtime/menu_settings.h, runtime/ui.h,
   runtime/ui_keyboard.h). The includer is runtime/menu.c, after
   runtime/menu_settings.h. */
/* The texts of the page (runtime/abi.h: the RECIPE run). */
#define RECIPE_TEXT_APPLY (TEXT_RECIPE+13U)

#define RECIPE_TEXT_VIEW (TEXT_RECIPE+14U)
#define RECIPE_TEXT_UPDATE (TEXT_RECIPE+15U)

/* MENU_ROWS_PAGE_STATE: RECIPE_PAGE_SHOWN with the recipe whose page shows,
   with RECIPE_PAGE_VIEWED after View, which puts the cursor on View when the
   page shows again; or the recipe of the last action + 1, where the list
   puts its cursor without a recipe that the settings match, or 0. */
#define RECIPE_PAGE_SHOWN 0x10000U
#define RECIPE_PAGE_VIEWED 0x40000U
#define RECIPE_PAGE_ACTIONS 5U
#define RECIPE_ACTION_APPLY 0U
#define RECIPE_ACTION_VIEW 1U
#define RECIPE_ACTION_UPDATE 2U
#define RECIPE_ACTION_RENAME 3U
static volatile u32 *recipe_page_state(volatile u32 *h) { return services_word(h,SERVICES_MENU+MENU_ROWS_PAGE_STATE); }
/* The recipe whose page shows, or RECIPE_NONE while the list shows. */
static u32 recipe_page_shown(volatile u32 *h) {
    u32 state=recipe_page_state(h)[0];
    return state&RECIPE_PAGE_SHOWN ? state&0xffffU : RECIPE_NONE;
}
/* Whether the listed module has the Recipes page. menu_page selects it. */
static u32 recipe_listed(volatile u32 *h) {
    return listed_slot(h)<module_pages(h) && menu_page(h,listed_slot(h))==&recipe_module;
}
/* The name of recipe e in the text buffer of its ADJ row: ADJ does not show
   while MENU does. A value row of MENU has no room for the missing mark
   (entry_text). */
static const u16 *menu_recipe_name(volatile u32 *h,u32 e) {
    volatile u16 *to=recipe_text_at(h,(e+1U)*RECIPE_TEXT_SIZE);
    recipe_append_name(h,to,0,e);
    return (const u16 *)to;
}
/* The text of entry e: Default, the name of a recipe, or no value. */
static const u16 *recipe_list_text(volatile u32 *h,u32 e) {
    if(e==RECIPE_ENTRY_OFF) return text(h,RECIPE_TEXT_DEFAULT);
    return e<recipe_entries(h) ? menu_recipe_name(h,e) : no_value_text;
}
/* The values of the list: Off, then entry e as value e + 1. */
#define RECIPE_LIST_OFF 0U
static u32 recipe_list_entry(u32 value) { return value==RECIPE_LIST_OFF ? RECIPE_ENTRY_OFF : value-1U; }
/* The entry that the current settings match: MENU also lists the recipes
   that ADJ does not show. */
static u32 recipe_list_matching(volatile u32 *h) { return recipe_entry_matching(h,0); }
static u32 recipe_list_value(u32 e) { return e==RECIPE_ENTRY_OFF ? RECIPE_LIST_OFF : e+1U; }

/* ---- The page of a recipe --------------------------------------------------- */
/* Return to the Recipes page with the cursor on the Recipes row, as MENU
   does. The page and its value page share the native submenu, so the OK
   on the value page left the row of the value as the cursor of the page. */
static void recipe_page_again(volatile u32 *h) {
    recipe_page_state(h)[0]=0;
    services_word(h,SERVICES_MENU+MENU_ROWS_MOVED)[0]=MENU_MOVED_SETTING;
    settings_value_again(h,1);
}
/* Show the list again, with the cursor on recipe e, or return to the
   Recipes page without a recipe. */
static void recipe_list_again(volatile u32 *h,u32 e) {
    u32 n=recipe_entries(h);
    recipe_page_state(h)[0]=n ? (e<n ? e : n-1U)+1U : 0;
    settings_value_again(h,!n);
}
/* The return from the keyboard that renames recipe e: the text of an OK,
   then the page of the recipe with its new name as the title. */
static void recipe_menu_renamed(u32 e) {
    volatile u32 *h=menu_header();
    recipe_keyboard_name(h,e);
    if(e<recipe_entries(h)) menu_recipe_name(h,e);
}
/* Execute or Cancel of the box of Delete on recipe e. */
static void recipe_menu_deleted(u32 executed,u32 e) {
    volatile u32 *h=menu_header();
    if(!executed || e>=recipe_entries(h)) return;
    recipe_delete(h,e);
    /* The list shows on the borrowed page of its row (CHECK_SETTING). With
       fewer than 2 recipes, the Order row goes and Recipes moves up a row,
       so a start of that page again would show the row after it. */
    if(recipe_entries(h)<2U) recipe_page_again(h);
    else recipe_list_again(h,e);
}
/* Execute or Cancel of the box of Update on recipe e. */
static void recipe_menu_updated(u32 executed,u32 e) {
    volatile u32 *h=menu_header();
    if(!executed || e>=recipe_entries(h)) return;
    recipe_update(h,e);
    recipe_page_again(h);
}
/* The box of an action that asks first, on recipe e: `before`, the name of
   the recipe, and `after`. */
static void recipe_menu_ask(volatile u32 *h,u32 controller,u32 e,u32 before,u32 after,void (*done)(u32,u32)) {
    volatile u16 *to=recipe_text_at(h,RECIPE_BOX_AT);
    recipe_append(to,recipe_append_name(h,to,recipe_append(to,0,text(h,before)),e),text(h,after));
    ui_confirm_on(h,controller,recipe_box(h),done,e);
}
/* After an apply: the message of the first of the RECIPE_SKIPPED bits
   `skipped`, whose OK shows the next one, then the Recipes page. */
static void recipe_menu_applied(u32 skipped) {
    volatile u32 *h=menu_header();
    u32 controller=check_word(h,CHECK_SHOWN)[0];
    if(skipped) {
        recipe_append(recipe_text_at(h,RECIPE_BOX_AT),0,text(h,recipe_skipped_text(&skipped)));
        if(controller && ui_message_on(h,controller,recipe_box(h),recipe_menu_applied,skipped)) return;
    }
    recipe_page_again(h);
}
/* Apply entry e, a recipe or Off, on the own page `controller`. */
static void recipe_menu_apply(volatile u32 *h,u32 controller,u32 e) {
    u32 result=recipe_apply(h,e), reason=recipe_reason_text(result);
    if(!reason) { recipe_menu_applied(RECIPE_SKIPPED(result)); return; }
    recipe_append(recipe_text_at(h,RECIPE_BOX_AT),0,text(h,reason));
    ui_message_on(h,controller,recipe_box(h),0,0);
}
/* An action on recipe e: Apply, View, Update, Rename, or Delete. */
static void recipe_action(volatile u32 *h,u32 controller,u32 e,u32 action) {
    if(e>=recipe_entries(h)) return;
    if(action==RECIPE_ACTION_APPLY) recipe_menu_apply(h,controller,e);
    else if(action==RECIPE_ACTION_UPDATE)
        recipe_menu_ask(h,controller,e,DIAL_TEXT_OVERWRITE,DIAL_TEXT_OVERWRITE_AFTER,recipe_menu_updated);
    else if(action==RECIPE_ACTION_VIEW) {
        recipe_details_build(h,e);
        /* The View opens on its first page. */
        services_word(h,SERVICES_DETAILS+DETAIL_VIEW_PAGE)[0]=0;
        recipe_page_state(h)[0]=RECIPE_PAGE_SHOWN|RECIPE_PAGE_VIEWED|e;
        services_word(h,SERVICES_MENU+MENU_ROWS_ABOUT)[0]=MENU_ABOUT_RECIPE;
        CALL3(FW_CHANGE_CONTROLLER)(controller,INFO_CONTROLLER,check_word(h,CHECK_ID)[0]);
    }
    else if(action==RECIPE_ACTION_RENAME) ui_keyboard_on(h,controller,recipe_keyboard_text(h,e),UI_KEYBOARD_SHORT,recipe_menu_renamed,e);
    else recipe_menu_ask(h,controller,e,RECIPE_TEXT_DELETE,RECIPE_TEXT_DELETE_AFTER,recipe_menu_deleted);
}

/* ---- The rows --------------------------------------------------------------- */
/* Recipes: the list, or the actions on the recipe whose page shows. */
static const u16 *recipes_row_label(volatile u32 *h) { return recipe_title(h); }
static u32 recipes_row_values(volatile u32 *h) {
    return recipe_page_shown(h)!=RECIPE_NONE ? RECIPE_PAGE_ACTIONS : recipe_entries(h)+1U;
}
static const u16 *recipes_row_text(volatile u32 *h,u32 value) {
    static const u32 actions[RECIPE_PAGE_ACTIONS]={RECIPE_TEXT_APPLY,RECIPE_TEXT_VIEW,RECIPE_TEXT_UPDATE,
                                                      RECIPE_TEXT_RENAME,RECIPE_TEXT_REMOVE};
    if(recipe_page_shown(h)==RECIPE_NONE)
        return value<=recipe_entries(h) ? recipe_list_text(h,recipe_list_entry(value)) : no_value_text;
    return value<RECIPE_PAGE_ACTIONS ? text(h,actions[value]) : no_value_text;
}
/* The mark is on the entry that the settings match; the actions have
   none. */
static u32 recipes_row_get(volatile u32 *h) {
    u32 e=recipe_page_shown(h)!=RECIPE_NONE ? RECIPE_NONE : recipe_list_matching(h);
    return e!=RECIPE_NONE ? recipe_list_value(e) : RECIPE_NONE;
}
/* The camera shows the mark only on the row where the cursor starts
   (menu_check_dot), so the cursor starts on the entry that the settings
   match. Without a match, it starts on the recipe of the last action, else
   on the first recipe, or on Off without one. */
static u32 recipes_row_cursor(volatile u32 *h) {
    u32 state=recipe_page_state(h)[0], e;
    if(state&RECIPE_PAGE_SHOWN) return state&RECIPE_PAGE_VIEWED ? RECIPE_ACTION_VIEW : 0;
    e=recipe_list_matching(h);
    if(e!=RECIPE_NONE) return recipe_list_value(e);
    if(state) return recipe_list_value(state-1U);
    return recipe_entries(h) ? recipe_list_value(0) : RECIPE_LIST_OFF;
}
/* The page of a recipe has the name of the recipe as its title, which its
   text buffer holds since OK on the recipe or the return from the
   keyboard. */
static const u16 *recipes_row_title(volatile u32 *h) {
    u32 e=recipe_page_shown(h);
    return e<GRKIT_RECIPE_ON_MAX ? (const u16 *)recipe_text_at(h,(e+1U)*RECIPE_TEXT_SIZE) : 0;
}
/* OK on Off applies it, and OK on a recipe shows its page; OK on an
   action does it. MENU on the page of a recipe returns to the list. */
static u32 recipes_row_select(volatile u32 *h,u32 controller,u32 value) {
    u32 e=recipe_page_shown(h);
    if(e==RECIPE_NONE) {
        if(value>recipe_entries(h)) return 0;
        e=recipe_list_entry(value);
        if(e==RECIPE_ENTRY_OFF) {
            recipe_menu_apply(h,controller,e);
            return 1;
        }
        menu_recipe_name(h,e);
        recipe_page_state(h)[0]=RECIPE_PAGE_SHOWN|e;
        settings_value_again(h,0);
        return 1;
    }
    if(value==SETTING_BACK) recipe_list_again(h,e);
    else if(value<RECIPE_PAGE_ACTIONS) recipe_action(h,controller,e,value);
    return 1;
}
static const u16 *save_row_label(volatile u32 *h) { return text(h,RECIPE_TEXT_SAVE); }
/* The number of recipes that are on and the most of them, such as 12/40, in
   the first text buffer, which no recipe has. */
static const u16 *save_row_text(volatile u32 *h,u32 value) {
    static const u16 slash[2]={'/',0};
    volatile u16 *to=recipe_text_at(h,0);
    (void)value;
    recipe_append_number(to,recipe_append(to,recipe_append_number(to,0,recipe_entries(h)),slash),GRKIT_RECIPE_ON_MAX);
    return (const u16 *)to;
}
/* The return from the keyboard that names the new recipe e: the text of an
   OK. MENU takes the recipe back. */
static void recipe_named(u32 e) {
    volatile u32 *h=menu_header();
    if(e<recipe_entries(h) && !recipe_save_left(h,e)) recipe_keyboard_name(h,e);
}
/* OK on Save Settings: the keyboard with the name of the new recipe, which
   returns to the page, or 0 when the page stays: no recipe can be on
   (recipe_save), or another use holds the keyboard. */
static u32 save_row_select(volatile u32 *h,u32 controller,u32 value) {
    u32 e;
    (void)controller; (void)value;
    if(!recipe_listed(h)) return 0;
    e=recipe_save(h);
    if(e==RECIPE_FULL) return 0;
    if(!ui_keyboard_prepare(h,recipe_keyboard_text(h,e),UI_KEYBOARD_SHORT,recipe_named,e)) {
        recipe_kept(h,e);
        return 0;
    }
    /* A second recipe adds the Order row: the cursor stays on Save Settings,
       the second setting of the page, when the page shows again. */
    services_word(h,SERVICES_MENU+MENU_ROWS_MOVED)[0]=MENU_MOVED_SETTING+1U;
    return KEYBOARD_CONTROLLER;
}
/* Recipes, then Save Settings. Recipes shows also without a recipe: it
   lists Off. */
static const Setting recipe_menu_settings[2]={
    {recipes_row_label,recipes_row_values,recipes_row_text,recipes_row_get,no_set,recipes_row_select,
     SETTING_OWN_PAGE,recipes_row_cursor,recipes_row_title},
    {save_row_label,one_value,save_row_text,no_value,no_set,save_row_select,SETTING_ACTION},
};
static const Setting *recipe_menu_base(volatile u32 *h,u32 *n) {
    (void)h;
    *n=2U;
    return recipe_menu_settings;
}
/* The row of the module shows the entry that the settings match. */
static const u16 *recipe_menu_value(volatile u32 *h) { return recipe_list_text(h,recipe_list_matching(h)); }
/* The options are the recipes that are on: an option is on while ADJ shows
   the recipe. */
static u32 recipe_option_off(volatile u32 *h,u32 e) { return !recipe_shown(h,e); }
static void recipe_option_set(volatile u32 *h,u32 e,u32 off) { recipe_show_in_adj(h,e,!off); }
static const MenuListing recipe_listing={recipe_menu_base,recipe_menu_value,recipe_entries,menu_recipe_name,
    recipe_option_off,recipe_option_set,recipe_move};
#endif /* GRKIT_MENU_RECIPES_H */
