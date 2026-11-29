//! What the phone keeps, on the Film Looks and Recipes tabs: the collection
//! ("On This Phone", `domain::library`) and, without a camera, the saved
//! camera's snapshot. And the page of an item of the collection.

use std::rc::Rc;

use grkit_core::recipes::Family;
use nsh_base::alert_dialog;
use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;

use crate::domain::Look;
use crate::domain::library::{Item, Kind};
use crate::domain::recipes::RecipeItem;
use crate::pages::looks::{ROW_GAP, RowMode, look_grid, section, section_counted};
use crate::pages::recipe_pages::{Actions, line_name, shared_view};
use crate::store::{AppState, RecipeAction, Route, Tab};
use crate::strings::tr;
use crate::ui::{
    CaptionTone, cover_cell, cover_grid, cover_thumb, empty_state, glyph, list_row, list_section,
};

/// The month and day of `secs` (seconds since 1970) in local time: "11-29".
pub fn month_day(secs: u64) -> String {
    let time = secs as libc::time_t;
    // SAFETY: `localtime_r` writes the zeroed `tm` that it is given.
    let tm = unsafe {
        let mut tm: libc::tm = std::mem::zeroed();
        libc::localtime_r(&time, &mut tm);
        tm
    };
    format!("{:02}-{:02}", tm.tm_mon + 1, tm.tm_mday)
}

/// The title of the saved camera's snapshot: "GR III · Last Connected 11-29".
fn snapshot_title(app: AppState) -> Option<String> {
    let camera = app.remembered()?;
    let model = camera.model.display_name().to_owned();
    Some(match app.snapshot_saved() {
        Some(secs) => tr(
            "phone.snapshot_title",
            &[("camera", &model), ("date", &month_day(secs))],
        ),
        None => model,
    })
}

fn kind_items(app: AppState, kind: Kind) -> Vec<Item> {
    app.phone_items()
        .into_iter()
        .filter(|item| item.file.kind == kind)
        .collect()
}

// --- Film Looks ----------------------------------------------------------------

/// A Look of the camera has this item's file.
fn on_camera(app: AppState, item: &Item) -> bool {
    app.looks_snapshot().is_some_and(|snapshot| {
        snapshot.looks.iter().chain(&snapshot.stored).any(|look| {
            app.phone_item_of_look(look)
                .is_some_and(|i| i.id == item.id)
        })
    })
}

fn phone_look_grid(app: AppState, items: Vec<Item>) -> AnyElement {
    let online = app.camera_online();
    cover_grid(items.into_iter().map(move |item| {
        let id = item.id.clone();
        let cover = item
            .look
            .as_ref()
            .map(|look| look.cover.clone())
            .unwrap_or_else(|| grkit_core::cover::Cover::for_name(&item.file.name));
        let mut cell = cover_cell(cover, item.file.name.clone())
            .photo(app.phone_preview(&item).map(ImageSrc::from))
            .test_id(format!("phone:{id}"));
        if online && on_camera(app, &item) {
            cell = cell.caption(tr("phone.on_camera", &[]), CaptionTone::Plain);
        }
        cell.open(move || app.push(Route::PhoneItem(id.clone())))
    }))
}

/// "On This Phone" on the Film Looks tab, when the phone keeps a Look.
pub(crate) fn phone_looks_section(app: AppState) -> Option<AnyElement> {
    let items = kind_items(app, Kind::Look);
    if items.is_empty() {
        return None;
    }
    let note = if app.camera_online() {
        tr("phone.on_phone_note_online", &[])
    } else {
        tr("phone.on_phone_note", &[])
    };
    // With a camera, the Local segment names the section.
    let (title, count) = if app.camera_online() {
        (String::new(), None)
    } else {
        (
            tr("phone.on_phone", &[]),
            Some(crate::pages::looks::Count {
                words: tr("phone.count", &[("count", &items.len().to_string())]),
                alert: false,
            }),
        )
    };
    Some(
        section_counted(
            title,
            count,
            || false,
            phone_look_grid(app, items),
            Some(note),
        )
        .into_element(),
    )
}

/// The Film Looks tab without a camera: the collection, then the imported
/// Looks of the saved camera as the phone last read them.
pub(crate) fn offline_looks(app: AppState) -> AnyElement {
    let phone = phone_looks_section(app);
    let snapshot: Vec<Look> = app
        .offline_looks()
        .map(|snapshot| {
            snapshot
                .looks
                .into_iter()
                .chain(snapshot.stored)
                .filter(|look| crate::domain::share::is_imported(&look.id))
                .collect()
        })
        .unwrap_or_default();
    if phone.is_none() && snapshot.is_empty() {
        return empty_state(glyph::PICTURE, tr("phone.looks_empty_title", &[]))
            .body(tr("phone.looks_empty_body", &[]))
            .action(tr("phone.import", &[]), move || {
                app.set_sheet(Some(crate::store::Sheet::ImportLook))
            })
            .action(tr("share.connect", &[]), move || connect(app))
            .into_element();
    }
    let snapshot_section = (!snapshot.is_empty()).then(|| {
        let count = crate::pages::looks::Count {
            words: tr("phone.count", &[("count", &snapshot.len().to_string())]),
            alert: false,
        };
        section_counted(
            snapshot_title(app).unwrap_or_default(),
            Some(count),
            || false,
            look_grid(app, snapshot, RowMode::ReadOnly),
            None,
        )
    });
    // The saved camera's card first: it connects, and says what shows.
    let card = app
        .offline_looks()
        .is_some()
        .then(|| crate::pages::looks::offline_card(app));
    view()
        .gap(px(ROW_GAP))
        .child(card)
        .child(phone)
        .child(snapshot_section)
        .into_element()
}

fn connect(app: AppState) {
    app.set_tab(Tab::Camera);
    app.connect_saved();
}

// --- Recipes -------------------------------------------------------------------

fn phone_recipe_row(app: AppState, item: Item) -> crate::ui::ListRow {
    let id = item.id.clone();
    let summary = item
        .file
        .recipe
        .as_ref()
        .map(|recipe| crate::pages::recipes::summary_of(app, recipe, look_title(app, &item)))
        .unwrap_or_default();
    list_row(item.file.name.clone())
        .subtitle(summary)
        .leading(phone_recipe_tile(app, &item, 40.0))
        .page(move || app.push(Route::PhoneItem(id.clone())))
}

/// The name of the Look of a recipe item.
fn look_title(app: AppState, item: &Item) -> Option<String> {
    if let Some(look) = &item.look {
        return grkit_core::effects::decode(&look.grf)
            .ok()
            .map(|(effect, _)| effect.name);
    }
    let id = item.file.look_id.as_deref()?;
    if let Some(name) = &item.file.look_name {
        return Some(name.clone());
    }
    Some(
        app.catalog_items()
            .and_then(|items| {
                items
                    .into_iter()
                    .find(|i| i.look.id == id)
                    .map(|i| i.look.name)
            })
            .unwrap_or_else(|| crate::pages::recipe_pages::look_title(id)),
    )
}

/// The tile of a recipe item: the cover of its imported Look, else the
/// camera's icon of its Image Control type, else its name.
fn phone_recipe_tile(app: AppState, item: &Item, size: f32) -> AnyElement {
    if let Some(look) = &item.look {
        return cover_thumb(&look.cover, size, false);
    }
    if let Some(look) = item.file.look_id.as_deref().and_then(|id| app.look(id)) {
        return cover_thumb(&look.shown_cover(), size, false);
    }
    match item.file.recipe.as_ref().map(|r| &r.look) {
        Some(grkit_core::recipes::Look::Native(native)) => {
            crate::ui::image_control_tile(native.image_type, size, false)
        }
        _ => crate::pages::recipes::native_tile(item.file.name.clone(), size, false),
    }
}

/// The recipes of the collection: the connected camera's line first, other
/// lines in one row that opens them.
pub(crate) fn phone_recipe_sections(app: AppState, expanded: Signal<bool>) -> Vec<AnyElement> {
    let items = kind_items(app, Kind::Recipe);
    if items.is_empty() {
        return Vec::new();
    }
    let note = |online: bool| {
        if online {
            tr("phone.on_phone_note_online", &[])
        } else {
            tr("phone.on_phone_note", &[])
        }
    };
    let Some(line) = app.camera_online().then(|| app.recipe_family()).flatten() else {
        // Without a camera, one section for each camera line.
        let mut sections = Vec::new();
        let lines = [Family::Gr3, Family::Gr4, Family::Gr4Monochrome];
        let shown: Vec<Family> = lines
            .into_iter()
            .filter(|line| items.iter().any(|i| i.family() == Some(*line)))
            .collect();
        let last = shown.len().saturating_sub(1);
        for (index, line) in shown.into_iter().enumerate() {
            let rows = items
                .iter()
                .filter(|i| i.family() == Some(line))
                .cloned()
                .map(|item| phone_recipe_row(app, item));
            sections.push(
                section(
                    tr("phone.on_phone_line", &[("line", &line_name(line))]),
                    || false,
                    list_section(rows),
                    (index == last).then(|| note(false)),
                )
                .into_element(),
            );
        }
        return sections;
    };
    let (mine, other): (Vec<Item>, Vec<Item>) =
        items.into_iter().partition(|i| i.family() == Some(line));
    let mut sections = Vec::new();
    if !mine.is_empty() {
        sections.push(
            section(
                String::new(),
                || false,
                list_section(mine.into_iter().map(|item| phone_recipe_row(app, item))),
                Some(note(true)),
            )
            .into_element(),
        );
    }
    if !other.is_empty() {
        let mut lines: Vec<Family> = other.iter().filter_map(Item::family).collect();
        lines.dedup();
        let label = lines
            .iter()
            .map(|l| line_name(*l))
            .collect::<Vec<_>>()
            .join(" · ");
        let open = expanded.get();
        let mut rows = vec![
            list_row(label)
                .subtitle(tr(
                    "phone.recipe_count",
                    &[("count", &other.len().to_string())],
                ))
                .press(move || expanded.set(!open)),
        ];
        if open {
            rows.extend(other.into_iter().map(|item| phone_recipe_row(app, item)));
        }
        sections.push(
            section(
                tr("phone.other_lines", &[]),
                || false,
                list_section(rows),
                Some(tr("phone.other_lines_note", &[])),
            )
            .into_element(),
        );
    }
    sections
}

/// The Recipes tab without a camera: the collection, then the saved
/// camera's recipes as the phone last read them.
pub(crate) fn offline_recipes(app: AppState, expanded: Signal<bool>) -> AnyElement {
    let phone = phone_recipe_sections(app, expanded);
    let snapshot: Vec<RecipeItem> = app.offline_recipes().map(|s| s.recipes).unwrap_or_default();
    if phone.is_empty() && snapshot.is_empty() {
        return empty_state(glyph::RECIPE, tr("phone.recipes_empty_title", &[]))
            .body(tr("phone.recipes_empty_body", &[]))
            .action(tr("share.connect", &[]), move || connect(app))
            .into_element();
    }
    let snapshot_section = (!snapshot.is_empty()).then(|| {
        section(
            snapshot_title(app).unwrap_or_default(),
            || false,
            list_section(
                snapshot
                    .into_iter()
                    .map(|item| crate::pages::recipes::read_only_row(app, item)),
            ),
            None,
        )
    });
    let card = app
        .offline_recipes()
        .is_some()
        .then(|| crate::pages::looks::offline_card(app));
    view()
        .gap(px(ROW_GAP))
        .child(card)
        .children(phone)
        .child(snapshot_section)
        .into_element()
}

// --- The page of an item ---------------------------------------------------------

/// An item of the collection (`Route::PhoneItem`): put it on the camera,
/// share, rename, delete from the phone.
pub fn phone_item_page(
    app: AppState,
    id: String,
    on_dismiss: impl Fn() + 'static,
) -> impl IntoElement {
    let (ios, android, body) = (id.clone(), id.clone(), id);
    crate::ui::photo_page(|| false)
        .header_right_items(move || {
            let id = ios.clone();
            let share = id.clone();
            crate::pages::recipe_pages::share_header_item(
                app,
                format!("phone:{id}"),
                false,
                move || app.share_phone_item(&share),
            )
        })
        .header_right(dynamic(move || {
            let id = android.clone();
            let share = id.clone();
            crate::pages::recipe_pages::share_header_button(
                app,
                format!("phone:{id}"),
                false,
                move || app.share_phone_item(&share),
            )
        }))
        .on_dismiss(on_dismiss)
        .child(crate::pages::recipe_pages::page_body(move || {
            app.phone_item(&body).map(|item| item_content(app, item))
        }))
}

fn item_content(app: AppState, item: Item) -> AnyElement {
    let id = item.id.clone();
    let key = format!("phone:{id}");
    let sub = match (item.file.kind, item.family()) {
        (Kind::Recipe, Some(line)) => tr("phone.recipe_sub", &[("line", &line_name(line))]),
        _ => tr("phone.look_sub", &[]),
    };
    let Some(shared) = item.shared() else {
        // An item of a newer app: its name only.
        return view()
            .child(crate::pages::recipe_pages::page_top(
                crate::pages::recipes::native_tile(item.file.name.clone(), 88.0, false),
                item.file.name.clone(),
                tr("phone.newer_item", &[]),
                false,
            ))
            .into_element();
    };
    let add_id = id.clone();
    let actions = Actions {
        plan: app.camera_online().then(|| app.plan_for(&shared)).flatten(),
        adding: app.recipe_working(&key, RecipeAction::Add),
        add: Rc::new(move || app.put_phone_item_on_camera(&add_id)),
        connect: Rc::new(move || connect(app)),
        save: None,
    };
    let (rename_id, delete_id, name) = (id.clone(), id, item.file.name.clone());
    view()
        .child(shared_view(app, shared, actions, Some(sub)))
        .child(
            crate::pages::recipe_pages::page_rest()
                .child(list_section([list_row(tr("recipes.rename", &[]))
                    .press(move || app.ask_rename_phone_item(rename_id.clone()))]))
                .child(list_section([list_row(tr("phone.delete", &[]))
                    .destructive()
                    .press(move || {
                        confirm_delete(app, delete_id.clone(), name.clone())
                    })])),
        )
        .into_element()
}

fn confirm_delete(app: AppState, id: String, name: String) {
    spawn(async move {
        let answer = alert_dialog()
            .title(tr("phone.delete_title", &[("name", &name)]))
            .description(tr("phone.delete_body", &[]))
            .cancel("cancel", tr("looks.cancel", &[]))
            .destructive("delete", tr("looks.delete_action", &[]))
            .show()
            .await;
        if answer.ok().and_then(|a| a.action).as_deref() == Some("delete") {
            app.close_phone_item(&id);
            app.delete_phone_item(&id);
        }
    });
}
