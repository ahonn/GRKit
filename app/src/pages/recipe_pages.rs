//! The page of one recipe and the presets of the site.
//! The settings of a recipe show read-only: the camera saves recipes.

use std::rc::Rc;

use nsh_core::prelude::*;

use crate::ui::ty::text;

use grkit_core::recipes::{Family, Look};
use grkit_core::share::{Shared, SharedLook};

use crate::domain::recipes::{PresetItem, RecipeItem};
use crate::domain::share::{LookStep, Plan};
use crate::pages::recipe_text::{Group, Icon, Setting, State, groups};
use crate::pages::recipes::{confirm_delete_recipe, native_tile, recipe_summary, recipe_tile};
use crate::store::native_looks::Firmware;
use crate::store::{AppState, LookAction, RecipeAction, Route, native_type_name};
use crate::strings::tr;
use crate::ui::PageTitle;
use crate::ui::setting_icons::setting_icon;
use crate::ui::{
    ButtonKind, ButtonSize, ChipTone, ListRow, SECTION_RADIUS, button, cover_thumb, list_row,
    list_section, notice_card, quiet_spinner, row_chip, system_segmented, system_switch, token,
};

/// A page's scroll view around `content`. The scroll view stays while the
/// data changes: only the content follows it, so a change does not move
/// the page back to the top. `content` draws its own top and sides.
pub(crate) fn page_body<E: IntoElements>(content: impl Fn() -> E + 'static) -> impl IntoElement {
    crate::pages::page_scroll()
        .flex_1()
        .bg(move || token("list-background"))
        .child(
            view()
                .pb(px(crate::ui::TAB_BAR_CLEARANCE))
                .child(dynamic(content)),
        )
}

/// The part of a page under its top, with the margins of a list.
pub(crate) fn page_rest() -> View {
    view().px_4().pt(px(24.0)).gap(px(24.0))
}

/// The side of the icon at the start of a setting's row.
const SETTING_ICON: f32 = 28.0;

/// The settings of a recipe: a section of each group with the settings that
/// the recipe sets, then one section that names the settings it leaves
/// alone, turns off or sets to 0. `look_icon` draws the Film Look or Image
/// Control type, and `open_look` opens the Film Look's page.
fn settings_view(
    app: AppState,
    groups: Vec<Group>,
    look_icon: AnyElement,
    open_look: Option<String>,
) -> Vec<AnyElement> {
    let mut look_icon = Some(look_icon);
    let (mut keep, mut off, mut zero) = (Vec::new(), Vec::new(), Vec::new());
    let mut sections = Vec::new();
    for (title, settings) in groups {
        let mut rows = Vec::new();
        for setting in settings {
            match setting.state {
                State::Keep => keep.push(setting.name),
                State::Off => off.push(setting.name),
                State::Zero => zero.push(setting.name),
                State::Set => {
                    let icon = match setting.icon {
                        Icon::Look => look_icon.take(),
                        Icon::Module(id) => Some(module_icon(app, id, &setting.name)),
                        Icon::Glyph(icon) => Some(setting_icon(icon, SETTING_ICON - 4.0)),
                    };
                    let mut row = list_row(setting.name).value(setting.value);
                    if let Some(icon) = icon {
                        row = row.leading(
                            view()
                                .size(px(SETTING_ICON))
                                .items_center()
                                .justify_center()
                                .child(icon),
                        );
                    }
                    if setting.icon == Icon::Look
                        && let Some(id) = open_look.clone()
                    {
                        row = row.page(move || app.push(Route::LookDetail(id.clone())));
                    }
                    rows.push(row);
                }
            }
        }
        if !rows.is_empty() {
            sections.push(list_section(rows).header(title).into_element());
        }
    }
    let separator = tr("recipes.list_separator", &[]);
    let unchanged: Vec<ListRow> = [
        (tr("recipes.keep", &[]), keep.join(&separator)),
        (tr("recipes.unchanged_off", &[]), off.join(&separator)),
        (tr("recipes.unchanged_zero", &[]), zero.join(&separator)),
    ]
    .into_iter()
    .filter(|(_, names)| !names.is_empty())
    .map(|(title, names)| list_row(title).subtitle(names))
    .collect();
    if !unchanged.is_empty() {
        sections.push(
            list_section(unchanged)
                .header(tr("recipes.unchanged", &[]))
                .into_element(),
        );
    }
    sections
}

/// The pixel icon of GRKit module `id` from the camera, else the initial of
/// `name` on the module tile.
fn module_icon(app: AppState, id: &str, name: &str) -> AnyElement {
    let initial = name
        .chars()
        .next()
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_default();
    crate::ui::module_icon_tile(
        app.module_icon(id).as_deref(),
        &initial,
        SETTING_ICON,
        false,
    )
}

/// The top of a recipe or preset page: its tile, name, the line under it
/// and, for the current recipe, Current. No sample photo: the page of its
/// Film Look shows that, and the settings come first here.
pub(crate) fn page_top(tile: AnyElement, name: String, sub: String, current: bool) -> AnyElement {
    view()
        .px_4()
        .pt_4()
        .items_center()
        .gap(px(6.0))
        .child(view().pb(px(4.0)).child(tile))
        .child(
            text(name)
                .text_size(px(crate::ui::ty::TITLE1))
                .font_weight(FontWeight::BOLD)
                .text_center()
                .role(AccessibilityRole::Header),
        )
        .child(
            text(sub)
                .text_size(px(crate::ui::ty::SUBHEADLINE))
                .text_center()
                .text_color(move || token("list-secondary")),
        )
        .child(current.then(|| row_chip(tr("looks.in_use", &[]), ChipTone::Tint)))
        .into_element()
}

/// The Film Look of a recipe on the camera.
fn recipe_look(app: AppState, item: &RecipeItem) -> Option<crate::domain::Look> {
    item.effect_id.as_deref().and_then(|id| app.look(id))
}

/// For a recipe whose Film Look is on the card only: the button that puts
/// the Look back on the camera, as on the Look's own page, and a note that
/// says why the recipe cannot apply yet, or that the camera is full.
fn stored_look_action(app: AppState, item: &RecipeItem) -> AnyElement {
    let note = crate::ui::list_note(tr("looks.used_by_note", &[])).text_center();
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

/// The look setting of a recipe: its Film Look or its Image Control type.
fn look_row(item_look: &Look, effect: Option<String>, looks_on: bool) -> Setting {
    let (name, value, state) = match item_look {
        Look::Native(native) => (
            tr("recipes.image_control", &[]),
            native_type_name(native.image_type),
            State::Set,
        ),
        Look::Effect { .. } => (
            tr("recipes.film_look", &[]),
            effect.unwrap_or_else(|| {
                tr(
                    if looks_on {
                        "recipes.look_missing"
                    } else {
                        "recipes.needs_look"
                    },
                    &[],
                )
            }),
            State::Set,
        ),
        _ => (
            tr("recipes.film_look", &[]),
            tr("recipes.keep", &[]),
            State::Keep,
        ),
    };
    Setting {
        name,
        value,
        state,
        icon: Icon::Look,
    }
}

pub fn recipe_page(app: AppState, id: u32, on_dismiss: impl Fn() + 'static) -> impl IntoElement {
    let key = format!("recipe:{id}");
    let android_key = key.clone();
    // The page shows the name under the tile, so the bar has no title.
    crate::ui::photo_page(|| false)
        .header_right_items(move || {
            share_header_item(app, key.clone(), true, move || app.share_recipe(id))
        })
        .header_right(dynamic(move || {
            share_header_button(app, android_key.clone(), true, move || app.share_recipe(id))
        }))
        .on_dismiss(on_dismiss)
        .child(page_body(move || {
            app.recipe(id).map(|item| recipe_content(app, item))
        }))
}

fn recipe_content(app: AppState, item: RecipeItem) -> impl IntoElement {
    let name = app.recipe_name(&item);
    let editable = app.recipe_busy().is_none();
    let key = item.id.to_string();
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
        .loading(app.phone_saving(&format!("phone:recipe:{id}")))
    });
    let (enabled, hidden) = (item.enabled, item.recipe.hidden);
    let open_look = recipe_look(app, &item).map(|look| look.id);
    let settings = settings_view(
        app,
        groups(
            &item.recipe,
            look_row(
                &item.recipe.look,
                item.effect_name.clone(),
                app.looks_available(),
            ),
        ),
        recipe_tile(app, &item, SETTING_ICON, false),
        open_look,
    );
    let rest = page_rest()
        .child((item.ready && (!item.current || applying)).then(|| {
            button(
                tr("recipes.apply", &[]),
                ButtonKind::Primary,
                ButtonSize::Large,
                move || app.apply_recipe(id),
            )
            .enabled(editable)
            .loading(applying)
        }))
        // The Look is on the card only: the recipe applies after the Look
        // is on the camera again.
        .child((!item.ready && item.effect_stored).then(|| stored_look_action(app, &item)))
        .children(settings)
        .child(edit_steps(item.current));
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
    let rename = list_row(tr("recipes.rename", &[])).busy(renaming);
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

/// The width of the tile at the top of a recipe or preset page.
const HERO_TILE: f32 = 88.0;

/// How to change a recipe's settings: the camera saves recipes, so the
/// phone shows the steps. The current recipe's settings are already on the
/// camera, so its steps start at the camera.
fn edit_steps(current: bool) -> impl IntoElement {
    let keys: &[&'static str] = if current {
        &["recipes.step2", "recipes.step3"]
    } else {
        &["recipes.step1", "recipes.step2", "recipes.step3"]
    };
    let step = |n: u8, key: &'static str| {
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
                text(tr(key, &[]))
                    .flex_1()
                    .text_size(px(crate::ui::ty::SUBHEADLINE))
                    .line_height(px(22.0)),
            )
    };
    view()
        .rounded(px(SECTION_RADIUS))
        .py(px(14.0))
        .px_4()
        .gap(px(10.0))
        .bg(move || token("list-card"))
        .role(AccessibilityRole::Text)
        .label(format!(
            "{}: {}",
            tr("recipes.steps_title", &[]),
            keys.iter()
                .map(|k| tr(k, &[]))
                .collect::<Vec<_>>()
                .join(", ")
        ))
        .child(
            text(tr("recipes.steps_title", &[]))
                .text_size(px(crate::ui::ty::SUBHEADLINE))
                .font_weight(FontWeight::SEMIBOLD),
        )
        .children(
            keys.iter()
                .enumerate()
                .map(|(i, key)| step(i as u8 + 1, key).into_element()),
        )
}

/// Which presets show.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Filter {
    All,
    Color,
    Mono,
}

pub fn presets_page(app: AppState, on_dismiss: impl Fn() + 'static) -> impl IntoElement {
    let filter = signal(Filter::All);
    crate::ui::app_page()
        .page_title(move || tr("recipes.presets_title", &[]), false)
        .on_dismiss(on_dismiss)
        .child(page_body(move || {
            view().px_4().pt_4().child(presets_content(app, filter))
        }))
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
        .gap(px(16.0))
        .child(crate::pages::look_add::link_row(
            app,
            "share.from_link_recipe_sub",
        ))
        .child(chips)
        .child(state)
        .child(has_presets.then(|| list_section(rows)))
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
    let look = preset.effect.as_deref().and_then(|id| app.look(id));
    match (&preset.recipe.look, look) {
        (_, Some(look)) => cover_thumb(&look.shown_cover(), size, false),
        (Look::Native(native), None) => {
            crate::ui::image_control_tile(native.image_type, size, false)
        }
        _ => match catalog_cover(app, preset) {
            Some(cover) => cover_thumb(&cover, size, false),
            None => native_tile(preset.recipe.name.clone(), size, false),
        },
    }
}

/// The cover of the official Look of `preset` in the site catalog.
fn catalog_cover(app: AppState, preset: &PresetItem) -> Option<grkit_core::cover::Cover> {
    let id = preset.effect.as_deref()?;
    app.catalog_items()?
        .into_iter()
        .find(|item| item.look.id == id)
        .map(|item| item.look.shown_cover())
}

/// The official Look that a preset needs and the camera does not have.
fn missing_look(app: AppState, preset: &PresetItem) -> Option<String> {
    let id = preset.effect.as_deref()?;
    if app.look(id).is_some() {
        return None;
    }
    Some(
        app.catalog_items()
            .and_then(|items| {
                items
                    .into_iter()
                    .find(|i| i.look.id == id)
                    .map(|i| i.look.name)
            })
            .unwrap_or_else(|| look_title(id)),
    )
}

/// A readable name from a Look ID, while the catalog is not loaded.
pub(crate) fn look_title(id: &str) -> String {
    id.trim_end_matches("-v1")
        .split('-')
        .map(|word| {
            let mut chars = word.chars();
            chars
                .next()
                .map_or_else(String::new, |c| c.to_uppercase().chain(chars).collect())
        })
        .collect::<Vec<_>>()
        .join(" ")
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
    let adding = busy.as_deref() == Some(preset.id.as_str());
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
                tr("recipes.add", &[]),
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
    crate::ui::photo_page(|| false)
        .on_dismiss(on_dismiss)
        .child(page_body(move || {
            find(&id).map(|preset| preset_content(app, preset))
        }))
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
    let adding = app.recipe_working(&id, RecipeAction::Add);
    let settings = settings_view(
        app,
        groups(
            &preset.recipe,
            look_row(&preset.recipe.look, look_name, true),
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

// --- A share that the person opened -----------------------------------------

/// A share that the person opened (`Route::SharedLink`): a recipe of another
/// person, or an imported Film Look. The page shows no author: a share names
/// nobody.
pub fn shared_page(app: AppState, on_dismiss: impl Fn() + 'static) -> impl IntoElement {
    // A shared Look shows its sample photo under the bar.
    crate::ui::photo_page(move || matches!(app.incoming_share(), Some(Shared::Look(_))))
        .on_dismiss(move || {
            app.close_share();
            on_dismiss();
        })
        .child(page_body(move || {
            app.incoming_share()
                .map(|shared| shared_content(app, shared))
        }))
}

fn shared_content(app: AppState, shared: Shared) -> AnyElement {
    let actions = Actions {
        plan: app.share_plan(),
        adding: app.recipe_working("share", RecipeAction::Add),
        add: Rc::new(move || app.add_share()),
        connect: Rc::new(move || app.connect_for_share()),
        save: Some((
            app.phone_saving("phone:share"),
            Rc::new(move || app.save_share_to_phone()),
        )),
    };
    shared_view(app, shared, actions, None)
}

/// A share or an item of the phone: its recipe or Look, and what adding it
/// to the connected camera takes. `sub` replaces the line under the name.
pub(crate) fn shared_view(
    app: AppState,
    shared: Shared,
    actions: Actions,
    sub: Option<String>,
) -> AnyElement {
    match shared {
        Shared::Recipe {
            recipe,
            look_id,
            look,
        } => shared_recipe(app, recipe, look_id, look, actions, sub),
        Shared::Look(look) => shared_look(app, look, actions, sub),
    }
}

/// What the buttons of a share page do.
pub(crate) struct Actions {
    /// What adding takes on the connected camera, or `None` while it is not
    /// read or without a camera.
    pub plan: Option<Plan>,
    pub adding: bool,
    pub add: Rc<dyn Fn()>,
    pub connect: Rc<dyn Fn()>,
    /// Save to Phone, and whether it is under way; `None` for an item that
    /// the phone keeps.
    pub save: Option<(bool, Rc<dyn Fn()>)>,
}

/// The name of the GRKit Look `id` of a share: its data, the camera, the
/// catalog, or the words of its ID.
fn shared_look_name(app: AppState, id: &str, data: Option<&SharedLook>) -> String {
    if let Some((effect, _)) = data.and_then(|d| grkit_core::effects::decode(&d.grf).ok()) {
        return effect.name;
    }
    if id == grkit_core::gr2_looks::EFFECT_ID || id == grkit_core::gr2_looks::GR4_EFFECT_ID {
        return grkit_core::gr2_looks::NAME.to_owned();
    }
    app.look(id)
        .map(|l| l.name)
        .or_else(|| {
            app.catalog_items().and_then(|items| {
                items
                    .into_iter()
                    .find(|i| i.look.id == id)
                    .map(|i| i.look.name)
            })
        })
        // A GR IV firmware Look that this camera does not have yet.
        .or_else(|| {
            grkit_core::gr4_looks::LOOKS
                .iter()
                .find(|look| look.effect_id == id)
                .map(|look| look.name.to_owned())
        })
        .unwrap_or_else(|| look_title(id))
}

fn shared_tile(
    app: AppState,
    recipe: &grkit_core::recipes::Recipe,
    look_id: Option<&str>,
    data: Option<&SharedLook>,
    size: f32,
) -> AnyElement {
    if let Some(data) = data {
        return cover_thumb(&data.cover, size, false);
    }
    if let Some(look) = look_id.and_then(|id| app.look(id)) {
        return cover_thumb(&look.shown_cover(), size, false);
    }
    if let Some(cover) = look_id.and_then(|id| {
        app.catalog_items()?
            .into_iter()
            .find(|item| item.look.id == id)
            .map(|item| item.look.shown_cover())
    }) {
        return cover_thumb(&cover, size, false);
    }
    match &recipe.look {
        Look::Native(native) => crate::ui::image_control_tile(native.image_type, size, false),
        _ => native_tile(recipe.name.clone(), size, false),
    }
}

pub(crate) fn line_name(family: Family) -> String {
    tr(
        match family {
            Family::Gr3 => "share.line.gr3",
            Family::Gr4 => "share.line.gr4",
            Family::Gr4Monochrome => "share.line.gr4_monochrome",
        },
        &[],
    )
}

/// The firmware that unlocks the Look `id`.
fn unlock_firmware(id: &str) -> Firmware {
    if id == grkit_core::gr2_looks::EFFECT_ID || id == grkit_core::gr2_looks::GR4_EFFECT_ID {
        Firmware::Gr2
    } else {
        Firmware::Gr4
    }
}

/// The action and notes of a share for the connected camera. `put_note`
/// says what happens when the share puts its Film Look on the camera.
fn share_actions(
    app: AppState,
    actions: Actions,
    look_name: &str,
    add_label: String,
    put_note: String,
) -> Vec<AnyElement> {
    let Actions {
        plan,
        adding,
        add,
        connect,
        save,
    } = actions;
    let note = |text: String| notice_card(text).into_element();
    let add = move |label: String| {
        let add = add.clone();
        button(label, ButtonKind::Primary, ButtonSize::Large, move || add())
            .enabled(adding || app.recipe_busy().is_none())
            .loading(adding)
            .into_element()
    };
    let save_button = |kind: ButtonKind| {
        save.clone().map(|(saving, on_save)| {
            button(tr("phone.save", &[]), kind, ButtonSize::Large, move || {
                on_save()
            })
            .loading(saving)
            .into_element()
        })
    };
    let connect_button = |kind: ButtonKind| {
        let connect = connect.clone();
        button(
            tr("looks.connect", &[]),
            kind,
            ButtonSize::Large,
            move || connect(),
        )
        .into_element()
    };
    let mut parts = match plan {
        // Without a camera, a share is kept on the phone first.
        None if !app.camera_online() => match save_button(ButtonKind::Primary) {
            Some(save) => {
                return vec![
                    save,
                    connect_button(ButtonKind::Tinted),
                    note(tr("phone.save_note", &[])),
                ];
            }
            None => vec![
                connect_button(ButtonKind::Primary),
                note(tr("share.connect_note", &[])),
            ],
        },
        None => vec![quiet_spinner(24.0)],
        Some(Plan::OtherFamily(line)) => {
            let have = app.recipe_family().map(line_name).unwrap_or_default();
            vec![note(tr(
                "share.other_family",
                &[("line", &line_name(line)), ("camera", &have)],
            ))]
        }
        Some(Plan::Duplicate(name)) => vec![note(tr("share.duplicate", &[("name", &name)]))],
        Some(Plan::HaveLook(_)) => vec![note(tr("share.have_look", &[]))],
        Some(Plan::Add { look, .. }) => {
            let mut parts = vec![add(add_label)];
            parts.extend(save_button(ButtonKind::Tinted));
            match look {
                LookStep::Catalog(_) | LookStep::Put { .. } => parts.push(note(put_note)),
                LookStep::Stored(_) => {
                    parts.push(note(tr("share.look_stored", &[("look", look_name)])))
                }
                LookStep::Unlock(id) => {
                    parts.push(note(tr("share.unlock_note", &[("look", look_name)])));
                    let firmware = unlock_firmware(&id);
                    parts.push(
                        button(
                            tr("share.unlock", &[]),
                            ButtonKind::Tinted,
                            ButtonSize::Large,
                            move || app.push(Route::LookUnlock(firmware)),
                        )
                        .into_element(),
                    );
                }
                LookStep::None => {}
            }
            return parts;
        }
    };
    // A share that the camera cannot take can still be kept.
    parts.extend(save_button(ButtonKind::Tinted));
    parts
}

fn shared_recipe(
    app: AppState,
    recipe: grkit_core::recipes::Recipe,
    look_id: Option<String>,
    data: Option<SharedLook>,
    actions: Actions,
    sub: Option<String>,
) -> AnyElement {
    let look_name = look_id
        .as_deref()
        .map(|id| shared_look_name(app, id, data.as_ref()))
        .unwrap_or_default();
    let open_look = look_id
        .as_deref()
        .filter(|id| app.look(id).is_some())
        .map(str::to_owned);
    let settings = settings_view(
        app,
        groups(
            &recipe,
            look_row(
                &recipe.look,
                (!look_name.is_empty()).then(|| look_name.clone()),
                true,
            ),
        ),
        shared_tile(
            app,
            &recipe,
            look_id.as_deref(),
            data.as_ref(),
            SETTING_ICON,
        ),
        open_look,
    );
    let name = if recipe.name.is_empty() {
        look_name.clone()
    } else {
        recipe.name.clone()
    };
    let rest = page_rest()
        .children(share_actions(
            app,
            actions,
            &look_name,
            tr("recipes.add_to_camera", &[]),
            tr("recipes.adds_look_note", &[("look", &look_name)]),
        ))
        .children(settings);
    view()
        .child(page_top(
            shared_tile(app, &recipe, look_id.as_deref(), data.as_ref(), HERO_TILE),
            name,
            sub.unwrap_or_else(|| tr("share.recipe_sub", &[("line", &line_name(recipe.family))])),
            false,
        ))
        .child(rest)
        .into_element()
}

fn shared_look(
    app: AppState,
    look: SharedLook,
    actions: Actions,
    sub: Option<String>,
) -> AnyElement {
    let name = shared_look_name(app, "", Some(&look));
    let rest = page_rest().children(share_actions(
        app,
        actions,
        &name,
        tr("share.put_on_camera", &[]),
        tr("looks.move_to_camera_note", &[]),
    ));
    // The page of a Look on the camera: the sample photo through it under
    // the bar, its cover, and its name.
    let mut header = crate::ui::detail_header(name)
        .subtitle(sub.unwrap_or_else(|| tr("share.look_sub", &[])))
        .cover(look.cover.clone());
    if let Some(photo) = app.shared_preview(&look) {
        header = header.photo(nsh_core::element::ImageSrc::from(photo));
    }
    view().child(header).child(rest).into_element()
}

// --- The share button --------------------------------------------------------

/// The share icon of the header on Android (Icon/Share of the design).
const SHARE_PATH: &str = "M12 3.5V14.5M8 7.5L12 3.5L16 7.5M8.5 10H7C6.17 10 5.5 10.67 5.5 11.5V19C5.5 19.83 6.17 20.5 7 20.5H17C17.83 20.5 18.5 19.83 18.5 19V11.5C18.5 10.67 17.83 10 17 10H15.5";

/// Share in the system bar (iOS), for a recipe or a Look of the camera.
pub(crate) fn share_header_item(
    app: AppState,
    key: String,
    needs_camera: bool,
    share: impl Fn() + 'static,
) -> Vec<nsh_core::element::header::HeaderItem> {
    if needs_camera && !app.camera_online() {
        return Vec::new();
    }
    vec![
        nsh_core::element::header::HeaderItem::symbol("square.and.arrow.up")
            .key("share")
            .label(tr("share.button", &[]))
            .disabled(app.share_working(&key))
            .on_press(share),
    ]
}

/// Share in the header (Android): a spinner while the link is made.
pub(crate) fn share_header_button(
    app: AppState,
    key: String,
    needs_camera: bool,
    share: impl Fn() + 'static,
) -> Option<AnyElement> {
    if needs_camera && !app.camera_online() {
        return None;
    }
    let button = if app.share_working(&key) {
        crate::ui::header_busy(tr("share.button", &[]))
    } else {
        crate::ui::header_icon(SHARE_PATH, tr("share.button", &[]), true, share)
    };
    Some(crate::ui::header_buttons([button]).into_element())
}
