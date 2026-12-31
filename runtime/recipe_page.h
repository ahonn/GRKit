#ifndef GRKIT_RECIPE_PAGE_H
#define GRKIT_RECIPE_PAGE_H
/* The rows of a module page of CORE.RECIPE (runtime/recipes.h), for the
   menu. The rows are Undo while an undo step exists, Default, each recipe that
   is on and shows in ADJ, then Save Settings. The rows are actions, so an
   ADJ exit applies none of them (MENU_PAGE_ACTIONS), except the entry that
   the live view previews (recipe_exit).

   - Default is the entry RECIPE_ENTRY_OFF (runtime/recipes.h): it
     previews, applies, and has its check mark as a recipe does. It has no
     panel and no Fn box.

   - A move of the cursor to a recipe shows it in the live view, as the
     native ADJ previews a highlighted value. MENU writes back the settings
     from before (runtime/recipe_preview.h). A half-press, or another exit
     that keeps the row of a page (runtime/menu.c: exit_commit), applies the
     recipe, so that the picture has the look that the live view showed. The
     page opens without a preview.
   - OK on a recipe applies it and returns to the GRKit list
     (runtime/menu.c: confirm_returns). A recipe that cannot apply shows a
     message with the reason instead. A recipe whose Grain has no effect or
     whose Glow module is not loaded (the RECIPE_SKIPPED bits) applies and
     shows a message, which keeps the page.
   - OK on Undo restores the newest undo step and keeps ADJ open, so that
     a person can undo again or choose a recipe. When no undo step is left,
     the Undo row goes, and the cursor moves to the row that the page
     opens on (recipe_committed).
   - OK on Save saves the current settings as a new recipe with the
     automatic name, then opens the keyboard of the camera with that name
     (runtime/ui_keyboard.h). OK there names the recipe; MENU, or OK on
     the text unchanged, keeps the automatic name. Back on ADJ, a toast shows the name, and ADJ stays on the new
     row. Where the keyboard cannot open, the toast shows at once. While
     GRKIT_RECIPE_ON_MAX recipes are on, or all slots are taken, Save shows
     a message.
   - Fn on a recipe shows a box with Rename and Delete, and MENU cancels it.
     Rename opens the keyboard with the name; Delete asks to delete the
     recipe.
   - A recipe shows the name that the person typed, or the automatic name:
     the name of its effect or native type, and a number.
   - In movie mode (tone_movie) the page applies and undoes only: it has no
     Save Settings, which holds the settings of still pictures, no preview
     of the row under the cursor, and no Fn box.

   The tiles of the module: 0 the module, 1 Undo, 2 Save, 3 Default
   and a recipe without an effect icon or a native type icon. The includer is runtime/modules.h: it defines the
   menu text, the choice functions, and the services; runtime/menu.c
   defines render and includes the UI services (runtime/ui.h,
   runtime/ui_keyboard.h) before it. */
#include "native_look.h"
#include "recipes.h"
#include "recipe_details.h"
#include "recipe_preview.h"
#include "recipe_undo.h"


#define RECIPE_TILE_MODULE 0U
#define RECIPE_TILE_UNDO 1U
#define RECIPE_TILE_SAVE 2U
#define RECIPE_TILE_RECIPE 3U
/* The strings of the RECIPE run of the menu text (runtime/abi.h). */
#define RECIPE_TEXT_UNDO (TEXT_RECIPE+0U)
#define RECIPE_TEXT_SAVE (TEXT_RECIPE+1U)
#define RECIPE_TEXT_SAVED (TEXT_RECIPE+2U)
#define RECIPE_TEXT_DELETE (TEXT_RECIPE+3U)
#define RECIPE_TEXT_DELETE_AFTER (TEXT_RECIPE+4U)
#define RECIPE_TEXT_FULL (TEXT_RECIPE+5U)
#define RECIPE_TEXT_MISSING (TEXT_RECIPE+6U)
#define RECIPE_TEXT_NAME (TEXT_RECIPE+7U)
/* The separator of the root summary, shared with the module groups. */
#define RECIPE_TEXT_SEPARATOR TEXT_SEPARATOR
#define RECIPE_TEXT_UNSUPPORTED (TEXT_RECIPE+8U)
#define RECIPE_TEXT_NO_GRAIN (TEXT_RECIPE+9U)
/* The buttons of Fn on a camera recipe. */
#define RECIPE_TEXT_RENAME (TEXT_RECIPE+10U)
#define RECIPE_TEXT_REMOVE (TEXT_RECIPE+11U)
/* The mark after the name of a recipe whose effect is not installed. */
#define RECIPE_TEXT_MISSING_MARK (TEXT_RECIPE+12U)
/* The message of an apply that left out the settings of module m of
   GRKIT_RECIPE_MODULES, which is not loaded. */
#define RECIPE_TEXT_NO_MODULE(m) (TEXT_RECIPE+16U+(m))
_Static_assert(TEXT_RECIPE+16U+GRKIT_RECIPE_MODULES==TEXT_NATIVE_TYPE,"a message for each module of the recipe settings ends the RECIPE run");
/* The name of RECIPE_ENTRY_OFF, and the mark of recipe_modified. */
#define RECIPE_TEXT_DEFAULT TEXT_RECIPE_STATE
#define RECIPE_TEXT_MODIFIED (TEXT_RECIPE_STATE+1U)
/* The row kinds besides a recipe slot. */
#define RECIPE_ROW_UNDO 0xfffffffeU
#define RECIPE_ROW_SAVE 0xfffffffdU
/* The units of the effect name of a record, with its NUL. */
#define RECIPE_NAME_UNITS 17U
_Static_assert(RECIPE_ROWS_MAX>=GRKIT_RECIPE_ON_MAX+1U,"a text buffer for the MENU row of Save Settings and each recipe that is on");

_Static_assert(RECIPE_ENTRY_OFF!=RECIPE_ROW_UNDO && RECIPE_ENTRY_OFF!=RECIPE_ROW_SAVE &&
               RECIPE_ENTRY_OFF!=RECIPE_NONE,"Off is neither a row kind nor no entry");

/* The row of Off: after Undo, if it shows. */
static u32 recipe_off_row(volatile u32 *h) { return recipe_undo_count(h) ? 1U : 0U; }
/* The row of entry 0: after Off. */
static u32 recipe_first_row(volatile u32 *h) { return recipe_off_row(h)+1U; }
static u32 recipe_rows(volatile u32 *h) { return recipe_first_row(h)+recipe_shown_count(h)+(tone_movie(h) ? 0U : 1U); }
/* The entry of a row (runtime/recipes.h): a recipe or RECIPE_ENTRY_OFF; or
   RECIPE_ROW_UNDO or RECIPE_ROW_SAVE. */
static u32 recipe_row_slot(volatile u32 *h,u32 row) {
    u32 first=recipe_first_row(h);
    if(row<recipe_off_row(h)) return RECIPE_ROW_UNDO;
    if(row<first) return RECIPE_ENTRY_OFF;
    return row-first<recipe_shown_count(h) ? recipe_shown_at(h,row-first) : RECIPE_ROW_SAVE;
}
/* The row of entry e, or Save while a recipe does not show. */
static u32 recipe_row_of(volatile u32 *h,u32 e) {
    u32 i;
    if(e==RECIPE_ENTRY_OFF) return recipe_off_row(h);
    i=recipe_shown_index(h,e);
    return recipe_first_row(h)+(i!=RECIPE_NONE ? i : recipe_shown_count(h));
}

/* ---- Texts ---------------------------------------------------------------- */
static volatile u16 *recipe_text_at(volatile u32 *h,u32 offset) {
    return (volatile u16 *)services_word(h,SERVICES_RECIPES+offset);
}
/* Append a NUL-terminated text at unit `at` of a text buffer. The result
   stays NUL-terminated and within RECIPE_UNITS units. */
static u32 recipe_append(volatile u16 *to,u32 at,const u16 *from) {
    while(at+1U<RECIPE_UNITS && *from) to[at++]=*from++;
    to[at]=0;
    return at;
}
/* Append a number from 1 to 99. n * 205 >> 11 is n / 10 for n below 1024,
   without a division helper. */
static u32 recipe_append_number(volatile u16 *to,u32 at,u32 n) {
    u16 digits[3]={0,0,0};
    u32 tens=n*205U>>11;
    if(tens) { digits[0]=(u16)('0'+tens); digits[1]=(u16)('0'+n-10U*tens); }
    else digits[0]=(u16)('0'+n);
    return recipe_append(to,at,digits);
}
/* Append the name of an effect from its record. */
static u32 recipe_append_effect(volatile u16 *to,u32 at,u32 record) {
    u32 i;
    u16 unit;
    for(i=0;i<RECIPE_NAME_UNITS;++i) {
        unit=HALF(record,GRKIT_RECORD_NAME+2U*i);
        if(!unit || at+1U>=RECIPE_UNITS) break;
        to[at++]=unit;
    }
    to[at]=0;
    return at;
}
/* One string of the label table, in the menu language or in English
   (menu language 0). */
static const u16 *recipe_string(volatile u32 *h,u32 id,u32 english) {
    u32 base=GRKIT_TEXT(h);
    return english ? MENU_TEXT(base+MENU_TEXT(base)[id]) : text(h,id);
}
/* Append the automatic name of recipe e: the name of its effect, of its
   native type, Film Look Off, or Recipe, then its number. A recipe whose
   effect is not installed shows that instead. */
static u32 recipe_append_automatic(volatile u32 *h,volatile u16 *to,u32 at,u32 e,u32 english) {
    static const u16 space[2]={' ',0};
    const volatile u32 *w=recipe_words(h,e);
    u32 index, type=NATIVE_TYPE(w[RECIPE_NATIVE_WORD]);
    if(RECIPE_LOOK(w[0])==RECIPE_LOOK_EFFECT) {
        index=recipe_effect(h,RECIPE_CODE(w[0]));
        if(index>=GRKIT_TEXT_RECORDS) return recipe_append(to,at,recipe_string(h,RECIPE_TEXT_MISSING,english));
        at=recipe_append_effect(to,at,recipe_record(h,index));
    }
    else if(type && type<=NATIVE_TYPES) at=recipe_append(to,at,recipe_string(h,TEXT_NATIVE_TYPE+type-1U,english));
    else at=recipe_append(to,at,recipe_string(h,RECIPE_LOOK(w[0])==RECIPE_LOOK_OFF ? TEXT_IMAGE_OFF_SUMMARY : RECIPE_TEXT_NAME,english));
    if(RECIPE_NUMBER(w[0])) at=recipe_append_number(to,recipe_append(to,at,space),RECIPE_NUMBER(w[0]));
    return at;
}
/* Append the name of recipe e: the name that the person gave, or the
   automatic name. */
static u32 recipe_append_name(volatile u32 *h,volatile u16 *to,u32 at,u32 e) {
    u32 n=recipe_name_length(h,e), i;
    if(!n) return recipe_append_automatic(h,to,at,e,0);
    for(i=0;i<n && at+1U<RECIPE_UNITS;++i) to[at++]=(u16)recipe_name_char(h,e,i);
    to[at]=0;
    return at;
}
/* The text of a box, for each language the same: only the menu language
   shows (runtime/ui.h). */
static const u16 *const *recipe_box(volatile u32 *h) {
    volatile u32 *table=services_word(h,SERVICES_RECIPES+RECIPE_BOX_TABLE_AT);
    u32 i, at=(u32)recipe_text_at(h,RECIPE_BOX_AT);
    for(i=0;i<GRKIT_TEXT_LANGUAGES;++i) table[i]=at;
    return (const u16 *const *)table;
}

/* ---- Boxes ---------------------------------------------------------------- */
/* The core calls the UI services as module code does: in the App task, with
   the App call depth above 0 (runtime/services.h). */
static void recipe_toast(volatile u32 *h) {
    ++services_word(h,SERVICES_APP)[0];
    grkit_export_ui_toast(recipe_box(h),0);
    --services_word(h,SERVICES_APP)[0];
}
static void recipe_message(volatile u32 *h,u32 id) {
    recipe_append(recipe_text_at(h,RECIPE_BOX_AT),0,text(h,id));
    ++services_word(h,SERVICES_APP)[0];
    grkit_export_ui_message(recipe_box(h),0,0);
    --services_word(h,SERVICES_APP)[0];
}
/* The page shows recipe `slot` under the cursor. */
static void recipe_show(volatile u32 *h,u32 slot) {
    u32 controller=h[GRKIT_HOST_MENU_CONTROLLER/4];
    if(slot<recipe_entries(h)) h[GRKIT_HOST_MENU_CURSOR/4]=recipe_row_of(h,slot);
    if(controller && h[GRKIT_HOST_MENU_LEVEL/4]) render(controller);
}
/* The toast after a save, with the name of recipe `slot`. */
static void recipe_saved_toast(volatile u32 *h,u32 slot) {
    volatile u16 *to=recipe_text_at(h,RECIPE_BOX_AT);
    recipe_append_name(h,to,recipe_append(to,0,text(h,RECIPE_TEXT_SAVED)),slot);
    recipe_toast(h);
}
_Static_assert(UI_KEYBOARD_SHORT==GRKIT_RECIPE_NAME_CHARS,"The keyboard takes each recipe name");
/* The text of the keyboard for recipe `slot`: its name. The keyboard takes
   printable ASCII, so an automatic name with other characters starts from
   its English name. */
static const volatile u16 *recipe_keyboard_text(volatile u32 *h,u32 slot) {
    volatile u16 *to=recipe_text_at(h,RECIPE_BOX_AT);
    u32 i;
    recipe_append_name(h,to,0,slot);
    for(i=0;to[i];++i) if(to[i]<0x20U || to[i]>0x7eU) { recipe_append_automatic(h,to,0,slot,1); break; }
    return to;
}
/* The name of recipe `slot` after OK on the keyboard, which started with
   recipe_keyboard_text: the typed text. A recipe with the automatic name
   keeps it while the text is the one that the keyboard started with, so
   the name follows the look and is not cut to the keyboard length. MENU on
   the keyboard gives no text and changes nothing. */
static void recipe_keyboard_name(volatile u32 *h,u32 slot) {
    const volatile u8 *name=ui_keyboard_result(h);
    if(!name || slot>=recipe_entries(h)) return;
    if(!recipe_name_length(h,slot) && ui_keyboard_kept(h,recipe_keyboard_text(h,slot))) return;
    recipe_name_set(h,slot,name);
}
/* After the keyboard that names the new recipe `slot`: delete the recipe
   when the person left the keyboard without OK, and return 1; else the
   recipe stays (recipe_kept). A keyboard that another use held never
   showed, and the recipe keeps its automatic name. */
static u32 recipe_save_left(volatile u32 *h,u32 slot) {
    if(!ui_keyboard_left(h)) {
        recipe_kept(h,slot);
        return 0;
    }
    recipe_delete(h,slot);
    return 1;
}
/* Open the keyboard of the camera with the name of recipe `slot`: 1, or 0
   when it cannot open. Then back(slot) runs on the page. */
static u32 recipe_keyboard(volatile u32 *h,u32 slot,void (*back)(u32)) {
    u32 opened;
    ++services_word(h,SERVICES_APP)[0];
    opened=ui_keyboard_open(h,recipe_keyboard_text(h,slot),back,slot);
    --services_word(h,SERVICES_APP)[0];
    return opened;
}
/* The return from the keyboard after Save: the typed name, if any, then
   the toast. A way out of the keyboard without OK takes the new recipe back,
   so Save saves only with OK (recipe_save_left). */
static void recipe_saved_back(u32 slot) {
    volatile u32 *h=menu_header();
    if(slot>=recipe_entries(h) || recipe_save_left(h,slot)) return;
    recipe_keyboard_name(h,slot);
    recipe_show(h,slot);
    recipe_saved_toast(h,slot);
}
/* The return from the keyboard after Rename. MENU keeps the name. */
static void recipe_renamed_back(u32 slot) {
    volatile u32 *h=menu_header();
    if(slot>=recipe_entries(h)) return;
    recipe_keyboard_name(h,slot);
    recipe_show(h,slot);
}
/* Execute of the delete confirm: delete the recipe and draw the page
   again. The cursor stays on the row, or on the last row. */
static void recipe_delete_done(u32 executed,u32 slot) {
    volatile u32 *h=menu_header();
    u32 controller=h[GRKIT_HOST_MENU_CONTROLLER/4];
    if(!executed) return;
    recipe_delete(h,slot);
    if(h[GRKIT_HOST_MENU_CURSOR/4]>=recipe_rows(h)) h[GRKIT_HOST_MENU_CURSOR/4]=recipe_rows(h)-1U;
    if(controller && h[GRKIT_HOST_MENU_LEVEL/4]) render(controller);
}

/* ---- The page --------------------------------------------------------------- */
static const u16 *recipe_title(volatile u32 *h) { return choice_title(h); }
/* The entry that the current settings match, of the recipes that show in
   ADJ when `shown` is set: a recipe, else Off, or RECIPE_NONE. */
static u32 recipe_entry_matching(volatile u32 *h,u32 shown) {
    u32 e=recipe_matching(h,shown);
    if(e!=RECIPE_NONE) return e;
    return recipe_matches(h,RECIPE_ENTRY_OFF) ? RECIPE_ENTRY_OFF : RECIPE_NONE;
}
/* Append " (mark)". */
static u32 recipe_append_mark(volatile u16 *to,u32 at,const u16 *mark) {
    static const u16 open[3]={' ','(',0}, close[2]={')',0};
    return recipe_append(to,recipe_append(to,recipe_append(to,at,open),mark),close);
}
/* The root row: the title, then the name of the recipe that the current
   settings match, else Default while they match it. A recipe that ADJ does
   not list shows its name too, while none of the list matches. Else the last
   recipe of the person shows with a mark (recipe_modified), as its other
   settings still apply. */
static const u16 *recipe_summary(volatile u32 *h) {
    volatile u16 *to=recipe_text_at(h,RECIPE_SUMMARY_AT);
    u32 e=recipe_modified(h), modified=e!=RECIPE_NONE, at=recipe_append(to,0,choice_title(h));
    if(!modified) e=recipe_current(h);
    if(e==RECIPE_NONE) e=recipe_entry_matching(h,0);
    if(e==RECIPE_NONE) return (const u16 *)to;
    at=recipe_append(to,at,text(h,RECIPE_TEXT_SEPARATOR));
    if(e==RECIPE_ENTRY_OFF) recipe_append(to,at,text(h,RECIPE_TEXT_DEFAULT));
    else {
        at=recipe_append_name(h,to,at,e);
        if(modified) recipe_append_mark(to,at,text(h,RECIPE_TEXT_MODIFIED));
    }
    return (const u16 *)to;
}
/* Append " (mark)" to a name when entry e cannot apply because its effect
   is not installed or Film Look does not run. */
static u32 recipe_append_missing(volatile u32 *h,volatile u16 *to,u32 at,u32 e) {
    if(recipe_entry_reason(h,e)!=RECIPE_MISSING) return at;
    return recipe_append_mark(to,at,text(h,RECIPE_TEXT_MISSING_MARK));
}
/* Recipe n has text buffer n + 1; the first is that of the MENU row of Save
   Settings (runtime/menu_recipes.h). A name that the person gave gets the missing mark; the automatic
   name already says it. */
static const u16 *recipe_label(volatile u32 *h,u32 row) {
    u32 e=recipe_row_slot(h,row), at;
    volatile u16 *to;
    if(e==RECIPE_ROW_SAVE) return text(h,RECIPE_TEXT_SAVE);
    if(e==RECIPE_ENTRY_OFF) return text(h,RECIPE_TEXT_DEFAULT);
    if(e==RECIPE_ROW_UNDO) return text(h,RECIPE_TEXT_UNDO);
    to=recipe_text_at(h,(e+1U)*RECIPE_TEXT_SIZE);
    at=recipe_append_name(h,to,0,e);
    if(recipe_name_length(h,e)) recipe_append_missing(h,to,at,e);
    return (const u16 *)to;
}
#include "recipe_card.h"
/* A recipe shows its tile: the stacked cards with the abbreviation of its
   name (runtime/recipe_card.h), so that the recipes of one look differ. The
   panel of ADJ shows the icon of its look. */
static u32 recipe_icon(volatile u32 *h,u32 row) {
    u32 slot;
    if(h[GRKIT_HOST_MENU_LEVEL/4]==MENU_ROOT) return choice_tile(h,RECIPE_TILE_MODULE);
    slot=recipe_row_slot(h,row);
    if(slot==RECIPE_ROW_UNDO) return choice_tile(h,RECIPE_TILE_UNDO);
    if(slot==RECIPE_ROW_SAVE) return choice_tile(h,RECIPE_TILE_SAVE);
    if(slot==RECIPE_ENTRY_OFF) return choice_tile(h,RECIPE_TILE_RECIPE);
    return slot<GRKIT_RECIPE_SLOTS ? GRKIT_ICON_RECIPE(slot) : choice_tile(h,RECIPE_TILE_RECIPE);
}
/* One row has the mark, also when more recipes match (recipe_matching). */
static u32 recipe_checked(volatile u32 *h,u32 row) {
    u32 e=recipe_row_slot(h,row);
    return e!=RECIPE_ROW_UNDO && e!=RECIPE_ROW_SAVE && e==recipe_entry_matching(h,1);
}
/* The page opens on the recipe that the current settings match, else on
   Off while they match it, else on Save: ADJ shows the name and the panel
   of the recipe under the cursor, so a recipe there would look like the
   current one. Movies have no Save, and there the page opens on Off. */
static u32 recipe_committed(volatile u32 *h) {
    u32 e=recipe_entry_matching(h,1);
    if(e!=RECIPE_NONE) return recipe_row_of(h,e);
    return tone_movie(h) ? recipe_off_row(h) : recipe_rows(h)-1U;
}

/* ---- Messages after an apply ------------------------------------------------ */
/* The text of the reason why an apply changed nothing, or 0 after one that
   applied. */
static u32 recipe_reason_text(u32 result) {
    return result==RECIPE_MISSING ? RECIPE_TEXT_MISSING : result==RECIPE_UNSUPPORTED ? RECIPE_TEXT_UNSUPPORTED : 0U;
}
/* The text of the first RECIPE_SKIPPED bit of `skipped`, which clears it:
   Grain, then each module in order. */
static u32 recipe_skipped_text(u32 *skipped) {
    u32 m;
    if(*skipped&RECIPE_SKIPPED_GRAIN) { *skipped&=~RECIPE_SKIPPED_GRAIN; return RECIPE_TEXT_NO_GRAIN; }
    for(m=0;!(*skipped&RECIPE_SKIPPED_MODULE(m));++m) {}
    *skipped&=~RECIPE_SKIPPED_MODULE(m);
    return RECIPE_TEXT_NO_MODULE(m);
}
/* The messages of an apply that left settings out (the RECIPE_SKIPPED bits
   `skipped`, at least one): one after the other, each after OK on the one
   before it. */
static void recipe_skipped(u32 skipped) {
    volatile u32 *h=menu_header();
    u32 message=recipe_skipped_text(&skipped);
    recipe_append(recipe_text_at(h,RECIPE_BOX_AT),0,text(h,message));
    ++services_word(h,SERVICES_APP)[0];
    grkit_export_ui_message(recipe_box(h),skipped ? recipe_skipped : 0,skipped);
    --services_word(h,SERVICES_APP)[0];
}

/* An apply and an undo write the native type themselves. That is not a
   choice on the native Image Control slot: the type that an exit of ADJ
   compares with (runtime/menu.c: native_ic_chosen) becomes the type that
   the camera shows now. Else an exit through the native list after an undo
   that gives a GRKit effect back would end that effect. A preview needs
   none of this: it ends before such an exit and writes the type back. */
static void recipe_type_written(volatile u32 *h) { h[GRKIT_HOST_ADJ_IC_TYPE/4]=MENU_NATIVE_IC_TYPE(); }
/* Apply entry e of the page: the result of recipe_apply. The preview of
   this entry stays until the apply, so that the undo step holds the
   settings from before the preview, and the native settings that it wrote
   stay. A preview of another entry ends first. */
static u32 recipe_apply_row(volatile u32 *h,u32 e) {
    u32 result;
    if(!recipe_preview_shows(h,e)) recipe_preview_show(h,RECIPE_NONE);
    result=recipe_apply(h,e);
    recipe_preview_drop(h);
    recipe_type_written(h);
    return result;
}
/* ADJ leaves the page with the cursor on an entry that the live view
   previews: apply it, without a message, as no page is left to show one. A
   cursor that is back on the current entry changes nothing. */
static void recipe_exit(volatile u32 *h) {
    u32 e=recipe_row_slot(h,h[GRKIT_HOST_MENU_CURSOR/4]);
    if(recipe_preview_shows(h,e) && e!=recipe_entry_matching(h,1)) recipe_apply_row(h,e);
}
static void recipe_ok(volatile u32 *h,u32 row) {
    u32 slot=recipe_row_slot(h,row), saved, result;
    if(slot==RECIPE_ROW_UNDO) {
        recipe_undo(h);
        recipe_type_written(h);
        if(!recipe_undo_count(h)) h[GRKIT_HOST_MENU_CURSOR/4]=recipe_committed(h);
        return;
    }
    if(slot==RECIPE_ROW_SAVE) {
        saved=recipe_save(h);
        if(saved==RECIPE_FULL) { recipe_message(h,RECIPE_TEXT_FULL); return; }
        h[GRKIT_HOST_MENU_CURSOR/4]=recipe_row_of(h,saved);
        if(!recipe_keyboard(h,saved,recipe_saved_back)) {
            recipe_kept(h,saved);
            recipe_saved_toast(h,saved);
        }
        return;
    }
    saved=recipe_first_row(h);
    result=recipe_apply_row(h,slot);
    if(recipe_reason_text(result)) { recipe_message(h,recipe_reason_text(result)); return; }
    /* Applied. The first undo step adds the Undo row, so the cursor moves
       with the recipe. A message keeps ADJ open, so it shows: the Grain that
       has no effect, then each module whose settings it left out. */
    h[GRKIT_HOST_MENU_CURSOR/4]+=recipe_first_row(h)-saved;
    if(RECIPE_SKIPPED(result)) recipe_skipped(RECIPE_SKIPPED(result));
}
/* Delete recipe `slot` after a confirm, the cursor on Cancel. */
static void recipe_delete_confirm(volatile u32 *h,u32 slot) {
    volatile u16 *to=recipe_text_at(h,RECIPE_BOX_AT);
    u32 at=recipe_append(to,0,text(h,RECIPE_TEXT_DELETE));
    at=recipe_append_name(h,to,at,slot);
    recipe_append(to,at,text(h,RECIPE_TEXT_DELETE_AFTER));
    ++services_word(h,SERVICES_APP)[0];
    grkit_export_ui_confirm(recipe_box(h),recipe_delete_done,slot);
    --services_word(h,SERVICES_APP)[0];
}
/* A button of the box of Fn: 0 Rename, 1 Delete, 2 MENU. */
static void recipe_action_done(u32 choice,u32 slot) {
    volatile u32 *h=menu_header();
    if(slot>=recipe_entries(h)) return;
    if(choice==0U) recipe_keyboard(h,slot,recipe_renamed_back);
    else if(choice==1U) recipe_delete_confirm(h,slot);
}
/* A move of the cursor previews the recipe under it, and ends the preview
   on Undo and Save (runtime/recipe_preview.h). */
static void recipe_highlight(volatile u32 *h) {
    if(!tone_movie(h)) recipe_preview_show(h,recipe_row_slot(h,h[GRKIT_HOST_MENU_CURSOR/4]));
}
/* OK on Undo keeps ADJ open. */
static u32 recipe_stays(volatile u32 *h,u32 row) { return recipe_row_slot(h,row)==RECIPE_ROW_UNDO; }
/* Fn on a recipe shows its name with Rename and Delete: 1 when the page
   took the key. Off has neither. */
static u32 recipe_fn(volatile u32 *h,u32 row) {
    u32 e=recipe_row_slot(h,row);
    if(e==RECIPE_ROW_UNDO || e==RECIPE_ROW_SAVE || e==RECIPE_ENTRY_OFF || tone_movie(h)) return 0;
    recipe_append_name(h,recipe_text_at(h,RECIPE_BOX_AT),0,e);
    ++services_word(h,SERVICES_APP)[0];
    ui_choice(h,recipe_box(h),text(h,RECIPE_TEXT_RENAME),text(h,RECIPE_TEXT_REMOVE),recipe_action_done,e);
    --services_word(h,SERVICES_APP)[0];
    return 1;
}
/* The page in MENU (runtime/menu_recipes.h). */
static const MenuListing recipe_listing;
static const MenuPage recipe_module={recipe_title,recipe_summary,recipe_rows,recipe_label,recipe_icon,
    recipe_checked,recipe_ok,recipe_committed,recipe_highlight,0,0,recipe_fn,MENU_PAGE_ACTIONS,&recipe_listing,recipe_stays,recipe_exit};
#endif
