//! Looks tab: the camera's Looks in camera menu order, and the covers of the
//! built-in Looks. The cover grid parts serve the Add page.

use nsh_base::alert_dialog;
use nsh_core::element::ImageSrc;
use nsh_core::element::header::HeaderItem;
use nsh_core::prelude::*;

use crate::domain::{Look, LookSource, group_of};
use crate::pages::kit::{
    Count, ROW_COVER, ROW_GAP, RowMode, edit_header_buttons, edit_header_items, has_phone_items,
    part_control, part_empty, refresh_notice, section, section_counted,
};
use crate::store::{AppState, EditList, Part, Route};
use crate::strings::tr;
use crate::ui::PageTitle;
use crate::ui::{
    ButtonKind, ButtonSize, CaptionTone, RowGestures, button, check_circle, cover_cell, cover_grid,
    cover_thumb, drag_handle, empty_state, glyph, list, list_note, list_row, notice_card,
    reorder_list, token,
};

pub fn looks_root(app: AppState) -> impl IntoElement {
    let part = app.looks_part_signal();
    crate::ui::app_page()
        .page_title(move || tr("looks.title", &[]), true)
        .header_right_items(move || native_header(app, part))
        .header_right(dynamic(move || {
            // While the camera's Looks are read, + waits: it would change
            // what it does under the finger.
            if reading(app) {
                return view().into_element();
            }
            // Without a camera whose Looks the phone read, + imports a
            // file to the phone.
            let add: (String, Box<dyn Fn()>) = if can_add(app) {
                (tr("looks.add_title", &[]), Box::new(move || app.open_add()))
            } else {
                (
                    tr("phone.import", &[]),
                    Box::new(move || app.begin_import()),
                )
            };
            edit_header_buttons(app, EditList::Looks, can_sort(app, part), Some(add))
        }))
        .child(looks_content(app, part))
}

/// The camera is connected and its Looks are not read yet.
fn reading(app: AppState) -> bool {
    app.camera_online() && app.looks_snapshot().is_none()
}

/// Add opens with a camera whose Looks the phone read.
fn can_add(app: AppState) -> bool {
    app.camera_online() && app.looks_blocked().is_none() && app.looks_snapshot().is_some()
}

/// Sort shows on the camera's Looks, when there are Looks to order.
fn can_sort(app: AppState, part: Signal<Part>) -> bool {
    part.get() == Part::Camera
        && can_add(app)
        && app.looks_snapshot().is_some_and(|s| !s.looks.is_empty())
}

/// Edit (or Done) and Add in the system bar (iOS), listed from the
/// trailing edge. Add is there once the camera's Looks are read, or
/// imports without a camera.
fn native_header(app: AppState, part: Signal<Part>) -> Vec<HeaderItem> {
    if reading(app) {
        return Vec::new();
    }
    if !can_add(app) {
        return vec![
            HeaderItem::symbol("plus")
                .key("add")
                .label(tr("phone.import", &[]))
                .on_press(move || app.begin_import()),
        ];
    }
    let add = HeaderItem::symbol("plus")
        .key("add")
        .label(tr("looks.add_title", &[]))
        .on_press(move || app.open_add());
    edit_header_items(app, EditList::Looks, can_sort(app, part), Some(add))
}

/// The scroll view stays while the Looks change: only its content follows
/// them, so a change does not move the list back to the top.
fn looks_content(app: AppState, part: Signal<Part>) -> impl IntoElement {
    // The Edit list scrolls this page near its edges.
    crate::ui::following(
        move || app.editing(EditList::Looks),
        move |edit| {
            crate::pages::page_scroll()
                .follows(true)
                .refresh((!edit).then_some(crate::store::Surface::Looks))
                .top_of(Some(crate::store::Tab::Looks.key().to_owned()))
                .flex_1()
                .bg(move || token("list-background"))
                .child(
                    view()
                        .px_4()
                        .pt_4()
                        .pb(px(crate::ui::TAB_BAR_CLEARANCE))
                        .gap(px(ROW_GAP))
                        .child(dynamic(move || {
                            on_camera(app, app.editing(EditList::Looks), part)
                        })),
                )
        },
    )
}

fn on_camera(app: AppState, editing: bool, part: Signal<Part>) -> AnyElement {
    if !app.camera_online() {
        return crate::pages::phone::offline_looks(app);
    }
    let Some(snapshot) = app.looks_snapshot() else {
        // The first read: the place of the list, and why it is empty when
        // the read failed.
        let grid = crate::ui::grid_skeleton(LOADING_CELLS);
        let content = if app.looks_error().is_some() {
            crate::ui::load_failed(grid, tr("looks.read_failed", &[]), move || {
                app.refresh_looks()
            })
        } else {
            grid
        };
        return section(tr("looks.menu", &[]), || false, content, None).into_element();
    };
    let blocked = app.looks_blocked().is_some();
    let editable = !blocked;
    let mode = if editing && editable {
        RowMode::Edit
    } else {
        RowMode::Browse
    };
    let pending = snapshot.looks.iter().any(|look| look.pending.is_some());
    // The phone's part shows only while it has Looks; with the camera part
    // alone there is no control.
    let has_phone = has_phone_items(app, crate::domain::library::Kind::Look);
    let chosen = if has_phone { part.get() } else { Part::Camera };
    let control = (mode != RowMode::Edit && has_phone).then(|| {
        part_control(
            part,
            &[
                (Part::Camera, "phone.part_camera"),
                (Part::Phone, "phone.on_phone"),
            ],
        )
    });
    // The Looks on the card only end the camera's list; Edit orders the
    // camera's own and leaves them out.
    let stored = (mode != RowMode::Edit)
        .then(|| stored_section(app, snapshot.stored.clone()))
        .flatten();
    // The notices take a row only when there is one: an empty row would
    // add its gap above the list.
    // An update that waits on the camera keeps the list read only and says
    // so only on the Camera tab: its Updates row.
    let has_notice = app.looks_error().is_some() || pending;
    let notices = has_notice.then(|| {
        view()
            .gap(px(ROW_GAP))
            .child(dynamic(move || {
                app.looks_error().map(|error| {
                    refresh_notice(app.looks_refreshing(), Some(error.keys().1), move || {
                        app.refresh_looks()
                    })
                    .into_element()
                })
            }))
            .child(pending.then(|| restart_banner(app, &snapshot.looks, editable)))
    });
    if chosen == Part::Phone {
        return view()
            .gap(px(ROW_GAP))
            .child(control)
            .child(notices)
            .child(
                crate::pages::phone::phone_looks_section(app)
                    .unwrap_or_else(|| part_empty(tr("phone.looks_none", &[]))),
            )
            .into_element();
    }
    if snapshot.looks.is_empty() {
        return view()
            .gap(px(ROW_GAP))
            .child(control)
            .child(notices)
            .child({
                let state = empty_state(glyph::PICTURE, tr("looks.empty_title", &[]))
                    .body(tr("looks.empty_body", &[]));
                if editable {
                    state.action(tr("looks.add_title", &[]), move || app.open_add())
                } else {
                    state
                }
            })
            .child(stored)
            .into_element();
    }
    let (shown, hidden): (Vec<Look>, Vec<Look>) = snapshot
        .looks
        .iter()
        .cloned()
        .partition(|look| look.enabled);
    let shown = if mode == RowMode::Edit {
        edit_list(app, shown)
    } else {
        look_grid(app, shown, mode)
    };
    view()
        .gap(px(ROW_GAP))
        .child(control)
        .child(notices)
        .child(section_counted(
            tr("looks.menu", &[]),
            camera_count(&snapshot),
            // Done shows its own wait while the order saves.
            move || app.looks_refreshing() && !app.order_saving(EditList::Looks),
            view()
                .gap_2()
                // A full camera says so under the count: moving Looks off
                // makes room.
                .child(
                    snapshot
                        .camera_full()
                        .then(|| list_note(tr("looks.camera_full_body", &[]))),
                )
                .child(shown),
            None,
        ))
        .child((!hidden.is_empty()).then(|| {
            let content = if mode == RowMode::Edit {
                let last = hidden.len() - 1;
                list(
                    hidden
                        .into_iter()
                        .enumerate()
                        .map(|(index, look)| edit_row(app, look, index == last, None))
                        .collect(),
                )
                .into_element()
            } else {
                look_grid(app, hidden, mode)
            };
            section(tr("looks.off_section", &[]), || false, content, None)
        }))
        .child(stored)
        .into_element()
}

/// How many Looks the camera holds of the most it takes, for a camera that
/// keeps Looks on the card only.
fn camera_count(snapshot: &crate::domain::LooksSnapshot) -> Option<Count> {
    snapshot.max_camera.map(|max| {
        let full = snapshot.camera_full();
        let words = tr(
            if full {
                "looks.camera_count_full"
            } else {
                "looks.camera_count"
            },
            &[
                ("count", &snapshot.looks.len().to_string()),
                ("max", &max.to_string()),
            ],
        );
        Count { words, alert: full }
    })
}

/// The Looks on the card only, with their pictures as the camera's Looks.
/// The card holds hundreds, and a picture reads the Look's photos or its
/// file (`AppState::look_picture`), so only the rows near the screen are
/// made and start theirs. The cover shows until it is ready.
fn stored_section(app: AppState, looks: Vec<Look>) -> Option<AnyElement> {
    if looks.is_empty() {
        return None;
    }
    let keys = looks.iter().map(|look| look.id.clone()).collect();
    let count = looks.len();
    let grid = crate::ui::lazy_cover_grid(count, keys, move |index| {
        let look = &looks[index];
        let id = look.id.clone();
        let picture_id = look.id.clone();
        cover_cell(look.shown_cover(), look.name.clone())
            .photo_with(move || app.look_picture(&picture_id).map(ImageSrc::from))
            .test_id(format!("stored:{}", look.id))
            .zoom(crate::ui::look_zoom(&look.id))
            .open(move || app.push(Route::LookDetail(id.clone())))
    });
    Some(section(tr("looks.card_section", &[]), || false, grid, None).into_element())
}

/// How many cells hold the place of the Looks while they are read first.
const LOADING_CELLS: usize = 6;

/// The Looks of a group as covers. Browse opens a Look when it is
/// pressed.
pub(crate) fn look_grid(app: AppState, looks: Vec<Look>, mode: RowMode) -> AnyElement {
    let cells = looks.into_iter().map(|look| {
        let picture_id = look.id.clone();
        let mut cell = cover_cell(look.shown_cover(), look.name.clone())
            .photo_with(move || app.look_picture(&picture_id).map(ImageSrc::from))
            .faded(!look.enabled)
            .test_id(format!("look:{}", look.id));
        if let Some((caption, tone)) = look_caption(&look) {
            cell = cell.caption(caption, tone);
        }
        if mode == RowMode::Browse {
            let id = look.id.clone();
            cell = cell
                .zoom(crate::ui::look_zoom(&id))
                .open(move || app.push(Route::LookDetail(id.clone())));
        }
        cell
    });
    cover_grid(cells)
}

/// What shows under a Look's name: a change that waits for a restart
/// first, then the Look in use, then a Look the camera did not load.
fn look_caption(look: &Look) -> Option<(String, CaptionTone)> {
    if look.pending.is_some() {
        // The Look in use says so with its change.
        let caption = if look.selected && look.enabled {
            format!(
                "{} · {}",
                tr("looks.in_use", &[]),
                tr("looks.after_restart", &[])
            )
        } else {
            tr("looks.after_restart", &[])
        };
        Some((caption, CaptionTone::Pending))
    } else if look.selected && look.enabled {
        Some((tr("looks.in_use", &[]), CaptionTone::Current))
    } else if look.enabled && !look.loaded {
        Some((tr("looks.not_loaded", &[]), CaptionTone::Plain))
    } else {
        None
    }
}

/// The shown Looks in Edit. A row whose handle is held lifts and follows
/// the finger; the rows it passes move aside, so the gap shows where it
/// lands. The camera menu takes the order where it is let go.
fn edit_list(app: AppState, looks: Vec<Look>) -> AnyElement {
    let count = looks.len();
    let rows = looks.into_iter().map(Some).collect::<Vec<_>>();
    let rows = std::cell::RefCell::new(rows);
    reorder_list(
        count,
        count > 1 && app.look_busy().is_none(),
        move |from, to| app.move_shown_look(from, to),
        move |index, gestures| {
            let look = rows.borrow_mut()[index].take().expect("each row once");
            edit_row(app, look, index + 1 == count, gestures)
        },
    )
    .into_element()
}

/// A Look in Edit: the check that shows or hides it in the camera menu,
/// its cover and name, and the handle that moves it.
fn edit_row(app: AppState, look: Look, last: bool, gestures: Option<RowGestures>) -> AnyElement {
    // The camera shows or hides only a Look that it lists.
    let toggleable = look.listed() && app.look_busy().is_none();
    let working = app.look_row_busy(&look.id);
    let toggle_label = tr(
        if look.enabled {
            "looks.hide_named"
        } else {
            "looks.show_named"
        },
        &[("name", &look.name)],
    );
    let (id, enabled) = (look.id.clone(), look.enabled);
    let leading = view()
        .flex_row()
        .items_center()
        // The check's touch area reaches into the card's margin.
        .ml(px(-10.0))
        .gap(px(4.0))
        .child(check_circle(
            look.enabled,
            toggle_label,
            toggleable,
            working,
            move || app.set_look_enabled(id.clone(), !enabled),
        ))
        .child(cover_thumb(&look.shown_cover(), ROW_COVER, !look.enabled));
    let mut row = list_row(look.name.clone()).leading(leading);
    if let Some((caption, _)) = look_caption(&look) {
        row = row.subtitle(caption);
    }
    if gestures.is_some() {
        row = row.trailing(drag_handle(look.name.clone(), gestures));
    }
    view()
        .bg(move || token("list-card"))
        .child(row.into_row(last))
        .into_element()
}

/// The most pending changes that the restart notice lists by name.
const RESTART_LISTED: usize = 5;

/// New and changed Looks wait: the camera reads its Look files when it
/// starts. The notice lists each change, and Restart Camera turns the camera
/// off and on, then connects again.
pub(crate) fn restart_banner(app: AppState, looks: &[Look], enabled: bool) -> impl IntoElement {
    let pending: Vec<&Look> = looks.iter().filter(|look| look.pending.is_some()).collect();
    let title = match pending.len() {
        1 => tr("looks.restart_one", &[]),
        n => tr("looks.restart_many", &[("count", &n.to_string())]),
    };
    let mut items: Vec<String> = pending
        .iter()
        .take(RESTART_LISTED)
        .map(|look| {
            tr(
                "looks.pending_item",
                &[("name", &look.name), ("change", &pending_change(look))],
            )
        })
        .collect();
    if pending.len() > RESTART_LISTED {
        let more = (pending.len() - RESTART_LISTED).to_string();
        items.push(tr("looks.pending_more", &[("count", &more)]));
    }
    notice_card(title).items(items).action_below(
        button(
            tr("looks.restart_now", &[]),
            ButtonKind::Tinted,
            ButtonSize::Small,
            move || confirm_restart(app),
        )
        .enabled(enabled)
        .loading(app.camera_restarting()),
    )
}

/// The change of a Look that waits for the restart, in words: put back,
/// added, or what changed in it.
fn pending_change(look: &Look) -> String {
    use crate::domain::looks::{LookEdit, PendingChange};
    if look.pending == Some(PendingChange::Add) {
        let key = if look.edits.contains(&LookEdit::Place) {
            "looks.change.put_back"
        } else {
            "looks.change.added"
        };
        return tr(key, &[]);
    }
    let words: Vec<String> = look
        .edits
        .iter()
        .filter_map(|edit| match edit {
            LookEdit::Name => Some("looks.change.renamed"),
            LookEdit::Cover => Some("looks.change.cover"),
            LookEdit::Content => Some("looks.change.content"),
            LookEdit::Place | LookEdit::Unknown => None,
        })
        .map(|key| tr(key, &[]))
        .collect();
    if words.is_empty() {
        tr("looks.change.changed", &[])
    } else {
        words.join(&tr("looks.use_separator", &[]))
    }
}

pub(crate) fn confirm_restart(app: AppState) {
    spawn(async move {
        let answer = alert_dialog()
            .title(tr("looks.restart_confirm_title", &[]))
            .description(tr("looks.restart_confirm_body", &[]))
            .cancel("cancel", tr("looks.cancel", &[]))
            .action("restart", tr("looks.restart_confirm", &[]))
            .show()
            .await;
        if answer.ok().and_then(|a| a.action).as_deref() == Some("restart") {
            app.restart_camera_now();
        }
    });
}

/// The kind of a Look on the camera: its film group, or where it came from.
pub fn look_kind(look: &Look) -> String {
    match look.source {
        LookSource::Official => tr(group_of(&look.id, false).label_key(), &[]),
        LookSource::Custom => tr("looks.imported", &[]),
        LookSource::Native => tr("looks.native", &[]),
        LookSource::Unknown => tr("looks.unknown", &[]),
    }
}
