//! What the phone keeps, on the Film Looks and Recipes tabs: the collection
//! ("On This Phone", `domain::library`) and, without a camera, the saved
//! camera's snapshot. And the page of an item of the collection.

use std::rc::Rc;

use grkit_core::recipes::Family;
use nsh_base::alert_dialog;
use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;

use crate::domain::library::{Item, Kind};
use crate::pages::kit::{
    Count, HERO_TILE, Inset, ROW_GAP, offline_card, page_body, page_rest, page_top, section,
    section_counted,
};
use crate::pages::share::{Actions, line_name, shared_view};
use crate::store::{AppState, RecipeAction, RecipeKey, Route, ShareTarget, Tab};
use crate::strings::tr;
use crate::ui::{
    CaptionTone, cover_cell, cover_grid, cover_thumb, empty_state, glyph, list_row, list_section,
};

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
            cell = cell.caption(tr("recipes.on_camera", &[]), CaptionTone::Plain);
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
    // With a camera, the Local segment names the section.
    let (title, count) = if app.camera_online() {
        (String::new(), None)
    } else {
        (
            tr("phone.on_phone", &[]),
            Some(Count {
                words: tr("phone.count", &[("count", &items.len().to_string())]),
                alert: false,
            }),
        )
    };
    Some(section_counted(title, count, || false, phone_look_grid(app, items), None).into_element())
}

/// The Film Looks tab without a camera: the collection only. What the
/// saved camera had at the last connection does not show.
pub(crate) fn offline_looks(app: AppState) -> AnyElement {
    let Some(phone) = phone_looks_section(app) else {
        // A restart takes the camera away for a moment: the page says so,
        // not that the phone has no Looks.
        if app.camera_restarting() {
            return empty_state(glyph::PICTURE, tr("restart.running_title", &[]))
                .body(tr("restart.running_body", &[]))
                .into_element();
        }
        // + imports a LUT: the page offers the camera only.
        return empty_state(glyph::PICTURE, tr("phone.looks_empty_title", &[]))
            .body(tr("phone.looks_empty_body", &[]))
            .action(tr("looks.connect", &[]), move || connect(app))
            .into_element();
    };
    with_offline_card(app, phone)
}

/// The phone's items under a card that says the saved camera is not
/// connected: a loss keeps the person on the tab, so the tab says it.
fn with_offline_card(app: AppState, content: AnyElement) -> AnyElement {
    if app.remembered().is_none() {
        return content;
    }
    view()
        .gap(px(ROW_GAP))
        .child(offline_card(app, None))
        .child(content)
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
        return grkit_core::effects::Header::read(&look.grf)
            .ok()
            .map(|header| header.name);
    }
    let id = item.file.look_id.as_deref()?;
    if let Some(name) = &item.file.look_name {
        return Some(name.clone());
    }
    Some(app.look_ref(id).name)
}

/// The tile of a recipe item: the cover of its imported Look, else the
/// camera's icon of its Image Control type, else its name.
fn phone_recipe_tile(app: AppState, item: &Item, size: f32) -> AnyElement {
    if let Some(look) = &item.look {
        return cover_thumb(&look.cover, size, false);
    }
    if let Some(cover) = item
        .file
        .look_id
        .as_deref()
        .and_then(|id| app.look_ref(id).cover)
    {
        return cover_thumb(&cover, size, false);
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
    let Some(line) = app.camera_online().then(|| app.recipe_family()).flatten() else {
        // Without a camera, one section for each camera line.
        let mut sections = Vec::new();
        let lines = [Family::Gr3, Family::Gr4, Family::Gr4Monochrome];
        let shown: Vec<Family> = lines
            .into_iter()
            .filter(|line| items.iter().any(|i| i.family() == Some(*line)))
            .collect();
        for line in shown {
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
                    None,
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
                None,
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
                None,
            )
            .into_element(),
        );
    }
    sections
}

/// The Recipes tab without a camera: the collection only. What the saved
/// camera had at the last connection does not show.
pub(crate) fn offline_recipes(app: AppState, expanded: Signal<bool>) -> AnyElement {
    let phone = phone_recipe_sections(app, expanded);
    if phone.is_empty() {
        return empty_state(glyph::RECIPE, tr("phone.recipes_empty_title", &[]))
            .body(tr("phone.recipes_empty_body", &[]))
            .action(tr("looks.connect", &[]), move || connect(app))
            .into_element();
    }
    with_offline_card(app, view().gap(px(ROW_GAP)).children(phone).into_element())
}

// --- The page of an item ---------------------------------------------------------

/// An item of the collection (`Route::PhoneItem`): put it on the camera,
/// share, rename, delete from the phone.
pub fn phone_item_page(
    app: AppState,
    id: String,
    on_dismiss: impl Fn() + 'static,
) -> impl IntoElement {
    let (ios, android, photo, body) = (id.clone(), id.clone(), id.clone(), id);
    // A Look item shows its sample photo under the bar, as a Look of the
    // camera does.
    crate::ui::photo_page(move || {
        app.phone_item(&photo)
            .is_some_and(|item| item.look.is_some())
    })
    .header_right_items(move || {
        let id = ios.clone();
        let share = id.clone();
        crate::pages::share::share_header_item(app, ShareTarget::PhoneItem(id), false, move || {
            app.share_phone_item(&share)
        })
    })
    .header_right(dynamic(move || {
        let id = android.clone();
        let share = id.clone();
        // A Look's page shows its sample photo once it is made.
        let over_photo = app
            .phone_item(&id)
            .is_some_and(|item| app.phone_preview(&item).is_some());
        crate::pages::share::share_header_button(
            app,
            ShareTarget::PhoneItem(id),
            false,
            over_photo,
            move || app.share_phone_item(&share),
        )
    }))
    .on_dismiss(on_dismiss)
    .child(page_body(
        Inset::None,
        dynamic(move || app.phone_item(&body).map(|item| item_content(app, item))),
    ))
}

fn item_content(app: AppState, item: Item) -> AnyElement {
    let id = item.id.clone();
    let key = RecipeKey::PhoneItem(id.clone());
    let sub = match (item.file.kind, item.family()) {
        (Kind::Recipe, Some(line)) => tr("phone.recipe_sub", &[("line", &line_name(line))]),
        _ => tr("phone.look_sub", &[]),
    };
    let Some(shared) = item.shared() else {
        // An item of a newer app: its name only.
        return view()
            .child(page_top(
                crate::pages::recipes::native_tile(item.file.name.clone(), HERO_TILE, false),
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
    let (rename_id, delete_id, name) = (id.clone(), id.clone(), item.file.name.clone());
    let mut rows = vec![
        list_row(tr("looks.rename_title", &[]))
            .press(move || app.ask_rename_phone_item(rename_id.clone())),
    ];
    // A Look item's cover is the one that a share sends.
    if let Some(look) = &item.look {
        rows.push(
            list_row(tr("looks.cover", &[]))
                .trailing(cover_thumb(
                    &look.cover,
                    crate::pages::look_pages::SMALL_COVER,
                    false,
                ))
                .page(move || app.push(Route::PhoneCover(id.clone()))),
        );
    }
    view()
        .child(shared_view(app, shared, actions, Some(sub), None))
        .child(
            page_rest()
                .child(list_section(rows))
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
