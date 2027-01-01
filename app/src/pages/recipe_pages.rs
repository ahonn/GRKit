//! The page of one recipe and the presets of the site. A share that the
//! person opened is in `share`.
//! The settings of a recipe show read-only: the camera saves recipes.

use nsh_core::prelude::*;

use grkit_core::recipes::Look;

use crate::domain::recipes::{PresetItem, RecipeItem};
use crate::pages::kit::{
    HERO_TILE, Inset, SETTING_ICON, look_row, page_body, page_rest, page_top, settings_view,
};
use crate::pages::recipe_text::groups;
use crate::pages::recipes::{confirm_delete_recipe, native_tile, recipe_summary, recipe_tile};
use crate::pages::share::{share_header_button, share_header_item};
use crate::store::Pasted;
use crate::store::{
    AppState, Availability, LookAction, LookRef, RecipeAction, RecipeKey, Route, SaveTarget,
    ShareTarget,
};
use crate::strings::tr;
use crate::ui::PageTitle;
use crate::ui::{
    ButtonKind, ButtonSize, ChipTone, ListRow, TileTone, button, cover_thumb, glyph, icon_tile,
    list_row, list_section, notice_card, row_chip, system_segmented, system_switch, token,
};

/// The Film Look of a recipe on the camera.
fn recipe_look(app: AppState, item: &RecipeItem) -> Option<crate::domain::Look> {
    item.effect_id.as_deref().and_then(|id| app.look(id))
}

/// For a recipe whose Film Look is on the card only: the button that puts
/// the Look back on the camera, as on the Look's own page, and a note that
/// says why the recipe cannot apply yet, or that the camera is full.
fn stored_look_action(app: AppState, item: &RecipeItem) -> AnyElement {
    let note = crate::ui::list_note(tr("looks.used_by_note_recipe", &[])).text_center();
    let Some(look) = recipe_look(app, item).filter(|look| look.stored) else {
        return note.into_element();
    };
    let (full, full_note) = crate::pages::look_pages::camera_room(app);
    let note = match full_note {
        Some(full_note) => crate::ui::list_note(full_note).text_center(),
        None => note,
    };
    let editable = app.look_busy().is_none() && app.looks_blocked().is_none();
    let moving = app.look_working(&look.id, LookAction::Move);
    let id = look.id;
    view()
        .gap_2()
        .child(
            button(
                tr("looks.move_to_camera", &[]),
                ButtonKind::Primary,
                ButtonSize::Large,
                move || app.move_look(id.clone(), false, false),
            )
            .enabled(editable && !full)
            .loading(moving),
        )
        .child(note)
        .into_element()
}

pub fn recipe_page(app: AppState, id: u32, on_dismiss: impl Fn() + 'static) -> impl IntoElement {
    let key = ShareTarget::Recipe(id);
    let android_key = key.clone();
    // The page shows the name under the tile, so the bar has no title.
    crate::ui::photo_page()
        .header_right_items(move || {
            share_header_item(app, key.clone(), true, move || app.share_recipe(id))
        })
        .header_right(dynamic(move || {
            share_header_button(app, android_key.clone(), true, move || app.share_recipe(id))
        }))
        .on_dismiss(on_dismiss)
        .child(page_body(
            Inset::None,
            dynamic(move || app.recipe(id).map(|item| recipe_content(app, item))),
        ))
}

fn recipe_content(app: AppState, item: RecipeItem) -> impl IntoElement {
    let name = app.recipe_name(&item);
    let editable = app.recipe_busy().is_none();
    let key = RecipeKey::Recipe(item.id);
    let applying = app.recipe_working(&key, RecipeAction::Apply);
    let toggling = app.recipe_working(&key, RecipeAction::Toggle);
    let deleting = app.recipe_working(&key, RecipeAction::Delete);
    let position = app.recipes_snapshot().and_then(|s| {
        s.recipes
            .iter()
            .filter(|r| r.enabled)
            .position(|r| r.id == item.id)
    });
    let sub = match position {
        Some(n) => tr("recipes.position", &[("n", &(n + 1).to_string())]),
        None => tr("recipes.is_off", &[]),
    };
    let sub = if item.ready {
        sub
    } else {
        recipe_summary(app, &item)
    };
    // The recipe can be kept on the phone (`domain::library`).
    let saved = app.phone_item_of_recipe(&item).is_some();
    let sub = if saved {
        format!("{sub} · {}", tr("phone.saved_subtitle", &[]))
    } else {
        sub
    };
    let id = item.id;
    let save = (!saved).then(|| {
        button(
            tr("phone.save", &[]),
            ButtonKind::Tinted,
            ButtonSize::Large,
            move || app.save_camera_recipe(id),
        )
        .loading(app.phone_saving(&SaveTarget::Recipe(id)))
    });
    let (enabled, hidden) = (item.enabled, item.recipe.hidden);
    let open_look = recipe_look(app, &item).map(|look| look.id);
    let fn_values = app.recipe_fn_values(&item.recipe, open_look.as_deref());
    let settings = settings_view(
        app,
        groups(
            &item.recipe,
            look_row(
                &item.recipe.look,
                item.effect_name.clone(),
                app.looks_available(),
            ),
            fn_values,
        ),
        recipe_tile(app, &item, SETTING_ICON, false),
        open_look,
    );
    // The recipe in use keeps the button, done, so that the page holds
    // still.
    let applied = item.current && !applying;
    let rest = page_rest()
        .child(item.ready.then(|| {
            button(
                tr(
                    if applied {
                        "looks.apply_done"
                    } else {
                        "looks.apply"
                    },
                    &[],
                ),
                ButtonKind::Primary,
                ButtonSize::Large,
                move || app.apply_recipe(id),
            )
            .enabled(editable && !applied)
            .loading(applying)
        }))
        // The Look is on the card only: the recipe applies after the Look
        // is on the camera again.
        .child((!item.ready && item.effect_stored).then(|| stored_look_action(app, &item)))
        .children(settings)
        .child(edit_steps(item.current, enabled));
    let mut shown: Vec<ListRow> =
        vec![
            list_row(tr("recipes.show_in_menu", &[])).trailing(system_switch(
                enabled != toggling,
                tr("recipes.show_in_menu", &[]),
                editable,
                toggling,
                move |on| app.set_recipe_enabled(id, on),
            )),
        ];
    if hidden {
        shown.push(list_row(tr("recipes.in_adj", &[])).value(tr("recipes.hidden", &[])));
    }
    // The camera takes the name a moment later: the row says so meanwhile.
    let renaming = app.recipe_working(&key, RecipeAction::Rename);
    let rename = list_row(tr("looks.rename_title", &[])).busy(renaming);
    shown.push(if editable && !renaming {
        rename.press(move || app.ask_rename_recipe(id))
    } else {
        rename
    });
    let mut shown = list_section(shown);
    if hidden {
        shown = shown.footer(tr("recipes.hidden_note", &[]));
    }
    let delete = list_row(tr("recipes.delete", &[]))
        .destructive()
        .busy(deleting);
    let delete = if editable {
        let name = name.clone();
        delete.press(move || confirm_delete_recipe(app, id, name.clone()))
    } else {
        delete
    };
    view()
        .child(page_top(
            recipe_tile(app, &item, HERO_TILE, false),
            name.clone(),
            sub,
            item.current,
        ))
        .child(rest.child(shown).child(save).child(list_section([delete])))
}

/// How to change a recipe's settings: the camera saves recipes, so the
/// phone shows the steps. The current recipe's settings are already on the
/// camera, so its steps start at the camera. The camera lists only the
/// recipes that are on (`enabled`), so only those can take an update.
fn edit_steps(current: bool, enabled: bool) -> impl IntoElement {
    let (title, last) = if enabled {
        ("recipes.change_title", "recipes.step3_update")
    } else {
        ("recipes.steps_title", "recipes.step3")
    };
    let keys = ["recipes.step1", "recipes.step2", last];
    crate::ui::steps_card(
        tr(title, &[]),
        keys[usize::from(current)..]
            .iter()
            .map(|key| tr(key, &[]))
            .collect(),
    )
}

/// Which presets show.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Filter {
    All,
    Color,
    Mono,
}

/// Add Recipe: Paste, New Recipe, Find Recipes, then the presets of the
/// site.
pub fn presets_page(app: AppState, on_dismiss: impl Fn() + 'static) -> impl IntoElement {
    let filter = signal(Filter::All);
    crate::ui::app_page()
        .page_title(move || tr("recipes.add_recipe_title", &[]), false)
        .on_dismiss(move || {
            app.clear_pasted();
            on_dismiss();
        })
        .child(page_body(
            Inset::None,
            dynamic(move || view().px_4().pt_4().child(presets_content(app, filter))),
        ))
}

fn presets_content(app: AppState, filter: Signal<Filter>) -> impl IntoElement {
    let chosen = filter.get();
    let chips = system_segmented(
        [
            (Filter::All, "looks.filter.all"),
            (Filter::Color, "looks.filter.color"),
            (Filter::Mono, "looks.filter.mono"),
        ]
        .into_iter()
        .map(|(value, key)| -> crate::ui::Segment {
            (
                tr(key, &[]),
                chosen == value,
                Box::new(move || filter.set(value)),
            )
        })
        .collect(),
    );
    let all = app.recipe_presets();
    let none = all.is_empty();
    let presets: Vec<PresetItem> = all
        .into_iter()
        .filter(|p| match chosen {
            Filter::All => true,
            Filter::Color => !p.monochrome(),
            Filter::Mono => p.monochrome(),
        })
        .collect();
    // The first read: the place of the list, and why it is empty when the
    // read failed.
    let skeleton = || crate::ui::rows_skeleton(LOADING_PRESETS, crate::ui::RowTile::Cover(40.0));
    let state: Option<AnyElement> = if none && app.release_checking() {
        Some(skeleton())
    } else if none {
        Some(crate::ui::load_failed(
            skeleton(),
            tr("recipes.presets_offline", &[]),
            move || app.refresh_update_info(),
        ))
    } else {
        None
    };
    let has_presets = !presets.is_empty();
    let rows = presets.into_iter().map(|preset| preset_row(app, preset));
    view()
        .gap(px(crate::pages::kit::ROW_GAP))
        .child(paste_card(app))
        .child(list_section([
            list_row(tr("recipes.new_recipe", &[]))
                .subtitle(tr("recipes.new_recipe_sub", &[]))
                .leading(icon_tile(glyph::SLIDERS, 32.0, TileTone::Tint))
                .page(move || app.push(Route::RecipeNew)),
            list_row(tr("recipes.find_recipes", &[]))
                .subtitle(FIND_RECIPES_SITE)
                .leading(icon_tile(glyph::RECIPE, 32.0, TileTone::Tint))
                .external(|| open_page(format!("https://{FIND_RECIPES_SITE}"))),
        ]))
        .child((!app.no_presets_for_camera()).then(|| {
            crate::pages::kit::section(
                tr("recipes.presets_title", &[]),
                || false,
                view()
                    .gap(px(crate::pages::kit::ROW_GAP))
                    .child(chips)
                    .child(state)
                    .child(has_presets.then(|| list_section(rows))),
                None,
            )
        }))
}

/// The site that Find Recipes opens.
const FIND_RECIPES_SITE: &str = "ricohcookbook.com";

fn open_page(url: String) {
    spawn(async move {
        let _ = open_url(url).await;
    });
}

/// Paste, and what it found when it opened no recipe: the steps that copy
/// the settings of a recipe site's page, or that it found nothing.
fn paste_card(app: AppState) -> impl IntoElement {
    let found: Option<AnyElement> = match app.pasted() {
        None => None,
        Some(Pasted::Nothing) => Some(
            text(tr("recipes.paste_nothing", &[]))
                .text_size(px(crate::ui::ty::FOOTNOTE))
                .text_color(move || token("destructive-text"))
                .into_element(),
        ),
        Some(Pasted::SiteLink { site, url }) => {
            let copy = if site == FIND_RECIPES_SITE {
                "recipes.site_step_cookbook"
            } else {
                "recipes.site_step_copy"
            };
            let steps = [tr(copy, &[]), tr("recipes.site_step_back", &[])];
            let step = |n: usize, words: String| {
                view()
                    .flex_row()
                    .items_start()
                    .gap(px(10.0))
                    .child(
                        view()
                            .size(px(22.0))
                            .rounded_full()
                            .items_center()
                            .justify_center()
                            .bg(move || token("tint"))
                            .child(
                                text(n.to_string())
                                    .text_size(px(crate::ui::ty::CAPTION))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(0xFFFFFF)),
                            ),
                    )
                    .child(
                        text(words)
                            .flex_1()
                            .text_size(px(crate::ui::ty::SUBHEADLINE))
                            .line_height(px(22.0)),
                    )
            };
            Some(
                view()
                    .rounded(px(12.0))
                    .p_3()
                    .gap(px(10.0))
                    .bg(move || token("list-background"))
                    .child(
                        text(site)
                            .text_size(px(crate::ui::ty::SUBHEADLINE))
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .children(
                        steps
                            .into_iter()
                            .enumerate()
                            .map(|(i, words)| step(i + 1, words).into_element()),
                    )
                    .child(button(
                        tr("recipes.open_page", &[]),
                        ButtonKind::Tinted,
                        ButtonSize::Medium,
                        move || open_page(url.clone()),
                    ))
                    .into_element(),
            )
        }
    };
    view()
        .rounded(px(crate::ui::SECTION_RADIUS))
        .p_4()
        .gap(px(12.0))
        .bg(move || token("list-card"))
        .child(
            view()
                .gap(px(4.0))
                .child(
                    text(tr("recipes.paste_title", &[]))
                        .text_size(px(crate::ui::ty::HEADLINE))
                        .font_weight(FontWeight::SEMIBOLD),
                )
                .child(
                    text(tr("recipes.paste_body", &[]))
                        .text_size(px(crate::ui::ty::FOOTNOTE))
                        .text_color(move || token("list-secondary")),
                ),
        )
        .child(button(
            tr("recipes.paste", &[]),
            ButtonKind::Primary,
            ButtonSize::Medium,
            move || app.paste_recipe(),
        ))
        .child(found)
}

/// How many rows hold the place of the presets while they are read first.
const LOADING_PRESETS: usize = 5;

/// Ask to add the preset `id`, as its Add does (demo screens).
#[cfg(demo)]
pub(crate) fn ask_add_preset(app: AppState, id: &str) {
    if let Some(preset) = app.recipe_presets().into_iter().find(|p| p.id == id) {
        add_preset_asking(app, &preset);
    }
}

/// Add a preset. One that also puts an official Film Look on the camera
/// asks first: that Look works after the camera restarts.
fn add_preset_asking(app: AppState, preset: &PresetItem) {
    let id = preset.id.clone();
    let Some(look) = missing_look(app, preset) else {
        app.add_preset(id);
        return;
    };
    let name = preset.recipe.name.clone();
    spawn(async move {
        let answer = nsh_base::alert_dialog()
            .title(tr("looks.add_confirm_title", &[("name", &name)]))
            .description(tr("recipes.adds_look_note", &[("look", &look)]))
            .cancel("cancel", tr("looks.cancel", &[]))
            .action("add", tr("looks.add_action", &[]))
            .show()
            .await;
        if matches!(answer, Ok(r) if r.action.as_deref() == Some("add")) {
            app.add_preset(id);
        }
    });
}

/// The tile of a preset: the cover of its official Look, from the camera or,
/// before the preset adds it, from the site catalog; else its type.
fn preset_tile(app: AppState, preset: &PresetItem, size: f32) -> AnyElement {
    let look = preset.effect.as_deref().map(|id| app.look_ref(id));
    match (&preset.recipe.look, look) {
        (
            _,
            Some(LookRef {
                availability: Availability::OnCamera,
                cover: Some(cover),
                ..
            }),
        ) => cover_thumb(&cover, size, false),
        (Look::Native(native), _) => crate::ui::image_control_tile(native.image_type, size, false),
        (
            _,
            Some(LookRef {
                cover: Some(cover), ..
            }),
        ) => cover_thumb(&cover, size, false),
        _ => native_tile(preset.recipe.name.clone(), size, false),
    }
}

/// The official Look that a preset needs and the camera does not have.
fn missing_look(app: AppState, preset: &PresetItem) -> Option<String> {
    let look = app.look_ref(preset.effect.as_deref()?);
    (look.availability != Availability::OnCamera).then_some(look.name)
}

fn preset_text(preset: &PresetItem) -> String {
    let language = crate::strings::app_language();
    // A preset without an author is GRKit's own, said in the same form.
    let author = preset.author.as_deref().unwrap_or("GRKit");
    let by = tr("recipes.by", &[("name", author)]);
    match preset.text_in(language) {
        Some(text) => format!("{by} · {text}"),
        None => by,
    }
}

/// A preset: its tile, name, author and words. It opens the preset; Add
/// puts it on the camera, with the official Look it needs.
fn preset_row(app: AppState, preset: PresetItem) -> ListRow {
    let added = app.preset_added(&preset);
    let busy = app.recipe_busy();
    let adding = app.preset_adding(&preset.id);
    let missing = missing_look(app, &preset);
    let (id, open_id, name) = (
        preset.id.clone(),
        preset.id.clone(),
        preset.recipe.name.clone(),
    );
    let mut sub = preset_text(&preset);
    if let Some(look) = missing.filter(|_| !added) {
        sub = format!("{sub}\n{}", tr("recipes.adds_look", &[("look", &look)]));
    }
    let row = list_row(name.clone())
        .subtitle(sub)
        .leading(crate::ui::recipe_badge(
            preset_tile(app, &preset, 40.0),
            40.0,
            false,
        ))
        .test_id(format!("preset:{id}"))
        .page(move || app.push(Route::RecipePreset(open_id.clone())));
    if added {
        row.trailing(row_chip(tr("recipes.on_camera", &[]), ChipTone::Neutral))
    } else {
        row.trailing(
            button(
                tr("looks.add_action", &[]),
                ButtonKind::Tinted,
                ButtonSize::Small,
                move || add_preset_asking(app, &preset),
            )
            .label(tr("recipes.add_named", &[("name", &name)]))
            .enabled(busy.is_none())
            .loading(adding),
        )
    }
}

pub fn preset_page(app: AppState, id: String, on_dismiss: impl Fn() + 'static) -> impl IntoElement {
    let find = move |id: &str| app.recipe_presets().into_iter().find(|p| p.id == id);
    // The page shows the name under the tile, so the bar has no title.
    crate::ui::photo_page()
        .on_dismiss(on_dismiss)
        .child(page_body(
            Inset::None,
            dynamic(move || find(&id).map(|preset| preset_content(app, preset))),
        ))
}

/// The Film Look of a preset on the camera.
fn preset_look(app: AppState, preset: &PresetItem) -> Option<crate::domain::Look> {
    preset.effect.as_deref().and_then(|id| app.look(id))
}

fn preset_content(app: AppState, preset: PresetItem) -> impl IntoElement {
    let added = app.preset_added(&preset);
    let missing = missing_look(app, &preset);
    let look = preset_look(app, &preset);
    let look_name = missing
        .clone()
        .or_else(|| look.as_ref().map(|l| l.name.clone()));
    let id = preset.id.clone();
    let adding = app.preset_adding(&id);
    let settings = settings_view(
        app,
        groups(
            &preset.recipe,
            look_row(&preset.recipe.look, look_name, true),
            app.recipe_fn_values(&preset.recipe, look.as_ref().map(|l| l.id.as_str())),
        ),
        preset_tile(app, &preset, SETTING_ICON),
        look.map(|look| look.id),
    );
    let rest = page_rest()
        .child(if added {
            crate::ui::list_note(tr("recipes.on_camera", &[]))
                .text_center()
                .into_element()
        } else {
            let preset = preset.clone();
            button(
                tr("recipes.add_to_camera", &[]),
                ButtonKind::Primary,
                ButtonSize::Large,
                move || add_preset_asking(app, &preset),
            )
            .enabled(adding || app.recipe_busy().is_none())
            .loading(adding)
            .into_element()
        })
        .child(missing.map(|look| notice_card(tr("recipes.adds_look_note", &[("look", &look)]))))
        .children(settings);
    view()
        .child(page_top(
            preset_tile(app, &preset, HERO_TILE),
            preset.recipe.name.clone(),
            preset_text(&preset),
            false,
        ))
        .child(rest)
}
