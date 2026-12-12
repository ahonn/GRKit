//! Pages pushed from the Looks tab: one Look, import.
//! The cover editor is in `cover_editor`.

use nsh_base::{alert_dialog, input};
use nsh_core::element::ImageSrc;
use nsh_core::element::desktop::MenuItem;
use nsh_core::element::header::HeaderItem;
use nsh_core::prelude::*;

use crate::ui::ty::text;

use grkit_core::{color::Encoding, fit::Grade};

use crate::domain::looks::{MoveOff, NAME_MAX, Removal, RemovalPlace};
use crate::domain::{Look, LookSource};
use crate::pages::kit::{Inset, page_body};
use crate::records::{PictureSource, PictureStyle};
use crate::store::{AppState, ImportDraft, LookAction, Route, SaveTarget, ShareTarget};
use crate::strings::tr;
use crate::ui::{
    ButtonKind, ButtonSize, ChipTone, ListRow, SECTION_RADIUS, button, chip, cover_thumb,
    detail_header, list_note, list_row, list_section, notice_card, photo_hero, system_switch,
    token,
};
use crate::ui::{Choice, Choices, PageTitle, TAB_BAR_CLEARANCE};

/// The side of the cover in a settings row.
pub(crate) const SMALL_COVER: f32 = 32.0;

// --- One Look ---------------------------------------------------------------

pub fn look_page(app: AppState, id: String, on_dismiss: impl Fn() + 'static) -> impl IntoElement {
    let title_id = id.clone();
    let (ios_id, android_id) = (id.clone(), id.clone());
    // Only an imported Look travels in a share link.
    let shareable = move |id: &str| crate::domain::share::is_imported(id) && app.look(id).is_some();
    crate::ui::photo_page()
        // From its cell on the Film Looks tab, on iOS 18 and later.
        .ios_zoom_transition(Some(crate::ui::look_zoom(&id)))
        .title(move || app.look(&title_id).map(|l| l.name).unwrap_or_default())
        .header_right_items(move || {
            let id = ios_id.clone();
            let mut items = more_header_item(app, &id);
            if shareable(&id) {
                let share_id = id.clone();
                items.extend(crate::pages::share::share_header_item(
                    app,
                    ShareTarget::Look(id),
                    true,
                    move || app.share_look(share_id.clone()),
                ));
            }
            items
        })
        .header_right(dynamic(move || {
            let id = android_id.clone();
            let share = shareable(&id).then(|| {
                let share_id = id.clone();
                crate::pages::share::share_header_button(
                    app,
                    ShareTarget::Look(id.clone()),
                    true,
                    move || app.share_look(share_id.clone()),
                )
            });
            let more = more_header_button(app, &id);
            let buttons: Vec<AnyElement> = share.flatten().into_iter().chain(more).collect();
            (!buttons.is_empty()).then(|| crate::ui::header_buttons(buttons).into_element())
        }))
        .on_dismiss(on_dismiss)
        .child(dynamic(move || match app.look(&id) {
            Some(look) => look_content(app, look).into_element(),
            None => view()
                .flex_1()
                .bg(move || token("list-background"))
                .into_element(),
        }))
}

/// Whether the camera has no room for one more Look, with the note that
/// says so when the camera reports how many it holds.
pub(crate) fn camera_room(app: AppState) -> (bool, Option<String>) {
    let snapshot = app.looks_snapshot();
    let full = snapshot.as_ref().is_some_and(|s| s.camera_full());
    let note = snapshot
        .as_ref()
        .and_then(|s| s.max_camera.map(|max| (s.looks.len(), max)))
        .filter(|_| full)
        .map(|(count, max)| {
            tr(
                "looks.camera_full_note",
                &[("count", &count.to_string()), ("max", &max.to_string())],
            )
        });
    (full, note)
}

fn look_content(app: AppState, look: Look) -> impl IntoElement {
    let busy = app.look_busy().is_some();
    let blocked = app.looks_blocked().is_some();
    let editable = !busy && !blocked;
    let kind = crate::pages::looks::look_kind(&look);
    let source = match look.source {
        LookSource::Official => tr("looks.official", &[]),
        LookSource::Custom => tr("looks.imported", &[]),
        LookSource::Native => tr("looks.native", &[]),
        LookSource::Unknown => tr("looks.unknown", &[]),
    };
    // Where it is from, its film group, and a change that waits.
    let mut subtitle = match look.source {
        LookSource::Official => format!("{source} · {kind}"),
        _ => source,
    };
    if look.pending.is_some() {
        subtitle = format!("{subtitle} · {}", tr("looks.after_restart", &[]));
    }
    if look.stored {
        subtitle = tr("looks.card_section", &[]);
    }
    // An imported Look can be kept on the phone (`domain::library`).
    let custom = crate::domain::share::is_imported(&look.id);
    let saved = custom && app.phone_item_of_look(&look).is_some();
    if saved {
        subtitle = format!("{subtitle} · {}", tr("phone.saved_subtitle", &[]));
    }

    // The photo stays at the top while the page scrolls over it.
    let scroll = animated_value(0.0);
    provide_context(crate::pages::FollowedScroll(scroll));
    let follow = crate::ui::ScrollFollow::new();
    provide_context(follow);
    load_photos_near_end(app, follow, look.id.clone());
    let mut header = detail_header(look.name.clone())
        .subtitle(subtitle)
        .cover(look.shown_cover())
        .parallax(scroll);
    if look.selected {
        header = header.chip(chip(tr("looks.in_use", &[]), ChipTone::Current));
    }
    let picture_id = look.id.clone();
    header = header.photo_with(move || app.look_page_picture(&picture_id).map(ImageSrc::from));

    let page = |content: AnyElement| {
        view().flex_1().bg(move || token("list-background")).child(
            crate::pages::page_scroll().follows(true).flex_1().child(
                view().child(header).child(
                    // Filled: the photo moves down behind it as the page
                    // scrolls (`DetailHeader::parallax`).
                    view()
                        .bg(move || token("list-background"))
                        .pt(px(24.0))
                        .pb(px(crate::ui::PAGE_FOOT))
                        .gap(px(28.0))
                        .child(view().px_4().child(content))
                        // The photos run to the edges of the page.
                        .child(photos_section(app, look.id.clone())),
                ),
            ),
        )
    };
    let moving = app.look_working(&look.id, LookAction::Move);
    // On the card only: the one action puts it back on the camera.
    if look.stored {
        let (full, full_note) = camera_room(app);
        let note = full_note.unwrap_or_else(|| tr("looks.move_to_camera_note", &[]));
        let id = look.id.clone();
        let action = view()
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
            .child(list_note(note));
        return page(
            view()
                .gap(px(28.0))
                .child(action)
                .child({
                    // The picture row follows the photos and the choice
                    // alone, without the page made again.
                    let look = look.clone();
                    dynamic(move || {
                        let rows: Vec<ListRow> = cover_row(app, &look, editable)
                            .into_iter()
                            .chain(picture_row(app, &look))
                            .collect();
                        (!rows.is_empty()).then(|| list_section(rows))
                    })
                })
                .child(used_by_section(app, &look.id))
                .into_element(),
        );
    }

    // The camera shows or hides only a Look that it lists.
    let saving = app.look_working(&look.id, LookAction::Toggle);
    let settings_look = look.clone();
    // The picture row follows the photos and the choice alone, without the
    // page made again.
    let settings = dynamic(move || {
        let look = &settings_look;
        let toggle_id = look.id.clone();
        let mut settings = vec![
            list_row(tr("looks.show_in_menu", &[])).trailing(system_switch(
                look.enabled != saving,
                tr("looks.show_in_menu", &[]),
                editable && look.listed(),
                saving,
                move |on| app.set_look_enabled(toggle_id.clone(), on),
            )),
        ];
        settings.extend(cover_row(app, look, editable));
        settings.extend(picture_row(app, look));
        list_section(settings)
    });
    // The camera takes as its Film Look only a Look that its menu shows.
    // The Look in use keeps the button, done, so that the page holds still.
    let applying = app.look_working(&look.id, LookAction::Apply);
    let applied = look.selected && !applying;
    let apply = (look.enabled && look.loaded).then(|| {
        let id = look.id.clone();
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
            move || app.apply_look(id.clone()),
        )
        .enabled(editable && !applied)
        .loading(applying)
    });
    page(
        view()
            .gap(px(28.0))
            .child(apply)
            .child(settings)
            .into_element(),
    )
}

/// The cover of a Look that the phone can change, on the camera or on the
/// card: a row that opens the cover editor.
fn cover_row(app: AppState, look: &Look, editable: bool) -> Option<ListRow> {
    if !look.editable() {
        return None;
    }
    let id = look.id.clone();
    let row = list_row(tr("looks.cover", &[]))
        .trailing(cover_thumb(&look.shown_cover(), SMALL_COVER, false))
        .busy(
            app.look_working(&look.id, LookAction::Cover)
                || app.look_working(&look.id, LookAction::DefaultCover),
        );
    Some(if editable {
        row.page(move || app.push(Route::LookCover(id.clone())))
    } else {
        row
    })
}

/// Which of the person's photos shows over the Look when the Looks show
/// them: its newest photo, or the photo chosen on a photo's page. A phone
/// setting, so it needs no camera; shown once the camera lists photos, or
/// with a chosen photo. Without one, the newest photo is the only choice.
fn picture_row(app: AppState, look: &Look) -> Option<ListRow> {
    if app.picture_style() != PictureStyle::Mine {
        return None;
    }
    let picture = app.look_picture_choice(&look.id);
    if app.look_photos(&look.id).is_none() && picture.chosen.is_none() {
        return None;
    }
    let label = |source| {
        tr(
            match source {
                PictureSource::Latest => "looks.picture_latest",
                PictureSource::Chosen => "looks.picture_chosen",
            },
            &[],
        )
    };
    let row = list_row(tr("looks.picture", &[]))
        .value(label(picture.shows))
        .busy(app.choosing_look_picture(&look.id));
    if picture.chosen.is_none() {
        return Some(row);
    }
    let key = |source| match source {
        PictureSource::Latest => "latest",
        PictureSource::Chosen => "chosen",
    };
    let sources = [PictureSource::Latest, PictureSource::Chosen];
    let choices = sources
        .iter()
        .map(|&source| Choice::new(key(source), label(source)).checked(source == picture.shows))
        .collect();
    let id = look.id.clone();
    let menu = Choices::new(tr("looks.picture", &[]), choices, move |chosen| {
        if let Some(&source) = sources.iter().find(|&&source| key(source) == chosen) {
            app.set_look_picture(&id, source);
        }
    });
    Some(row.menu(menu))
}

/// One action of the More menu of a Look's page.
struct MoreAction {
    label: String,
    /// The SF Symbol of the iOS menu.
    symbol: &'static str,
    destructive: bool,
    run: std::rc::Rc<dyn Fn()>,
}

/// The actions of a Look's page besides its main one, in its More menu:
/// the name, a copy on the phone, the move to the card, and Delete last.
fn more_actions(app: AppState, look: &Look) -> Vec<MoreAction> {
    let action = |label: String, symbol, run: std::rc::Rc<dyn Fn()>| MoreAction {
        label,
        symbol,
        destructive: false,
        run,
    };
    let mut actions = Vec::new();
    if look.editable() {
        // Rename asks for the name in an alert, as for a recipe.
        let id = look.id.clone();
        actions.push(action(
            tr("looks.rename_title", &[]),
            "pencil",
            std::rc::Rc::new(move || app.ask_rename_look(id.clone())),
        ));
        // A built-in Look renamed can take its own name back.
        if let Some(name) = app
            .default_look_name(look)
            .filter(|name| *name != look.name)
        {
            let id = look.id.clone();
            actions.push(action(
                tr("looks.name_default", &[]),
                "arrow.uturn.backward",
                std::rc::Rc::new(move || app.rename_look(id.clone(), name.clone())),
            ));
        }
    }
    // An imported Look can be kept on the phone (`domain::library`).
    if crate::domain::share::is_imported(&look.id) && app.phone_item_of_look(look).is_none() {
        let id = look.id.clone();
        actions.push(action(
            tr("phone.save", &[]),
            "square.and.arrow.down",
            std::rc::Rc::new(move || app.save_camera_look(id.clone())),
        ));
    }
    // A camera that keeps Looks on the card only can take this one off.
    let to_card = app.looks_snapshot().is_some_and(|s| s.max_camera.is_some());
    if to_card && !look.stored {
        let look = look.clone();
        actions.push(action(
            tr("looks.move_to_card", &[]),
            "sdcard",
            std::rc::Rc::new(move || confirm_move_to_card(app, look.clone())),
        ));
    }
    let look = look.clone();
    actions.push(MoreAction {
        label: tr("looks.delete", &[]),
        symbol: "trash",
        destructive: true,
        run: std::rc::Rc::new(move || confirm_delete(app, look.clone())),
    });
    actions
}

/// Whether an action of the More menu runs on the Look, or none can start:
/// the menu then waits.
fn more_busy(app: AppState, look: &Look) -> bool {
    let id = &look.id;
    app.look_busy().is_some()
        || app.looks_blocked().is_some()
        || [LookAction::Rename, LookAction::Move, LookAction::Delete]
            .into_iter()
            .any(|action| app.look_working(id, action))
        || app.phone_saving(&SaveTarget::Look(id.clone()))
}

/// More in the header (iOS): the native menu of [`more_actions`].
fn more_header_item(app: AppState, id: &str) -> Vec<HeaderItem> {
    let Some(look) = app.look(id) else {
        return Vec::new();
    };
    let items = more_actions(app, &look).into_iter().map(|action| {
        let run = action.run;
        MenuItem::new(action.label)
            .symbol(action.symbol)
            .destructive(action.destructive)
            .on_select(move || run())
    });
    vec![
        HeaderItem::symbol("ellipsis.circle")
            .key("more")
            .label(tr("cam.more", &[]))
            .disabled(more_busy(app, &look))
            .menu(items),
    ]
}

/// More in the header (Android): [`more_actions`] in an action sheet, a
/// spinner while one runs.
fn more_header_button(app: AppState, id: &str) -> Option<AnyElement> {
    let look = app.look(id)?;
    if more_busy(app, &look) {
        return Some(crate::ui::header_busy(tr("cam.more", &[])));
    }
    let open = move || {
        let actions = more_actions(app, &look);
        let title = look.name.clone();
        spawn(async move {
            let mut sheet = alert_dialog().title(title).action_sheet();
            for (index, action) in actions.iter().enumerate() {
                let key = index.to_string();
                sheet = if action.destructive {
                    sheet.destructive(key, action.label.clone())
                } else {
                    sheet.action(key, action.label.clone())
                };
            }
            let answer = sheet.cancel("cancel", tr("looks.cancel", &[])).show().await;
            let chosen = answer
                .ok()
                .and_then(|a| a.action)
                .and_then(|key| key.parse::<usize>().ok())
                .and_then(|index| actions.get(index));
            if let Some(action) = chosen {
                (action.run)();
            }
        });
    };
    let more = crate::pages::camera::MORE_PATH;
    Some(crate::ui::header_icon(
        more,
        tr("cam.more", &[]),
        true,
        open,
    ))
}

/// The photos of the card taken with the Look `id`, in rows of three from
/// edge to edge, newest first. Older ones come when the page scrolls near
/// its end ([`load_photos_near_end`]); after a failed read, Try Again. A
/// photo opens on its own page. Nothing shows without a camera, without
/// such a photo, or with a GRKit that does not list photos.
fn photos_section(app: AppState, id: String) -> impl IntoElement {
    dynamic(move || {
        let list = app.look_photos(&id)?;
        if list.photos.is_empty() && !list.loading && !list.more {
            return None;
        }
        let cell = || {
            view()
                .aspect_ratio(1.0)
                .overflow_hidden()
                .bg(move || token("skeleton-area"))
        };
        let mut grid = view().grid().grid_cols(3).gap(px(2.0));
        for photo in list.photos {
            let route = Route::LookPhoto {
                look: id.clone(),
                path: photo.path.clone(),
            };
            let name = crate::pages::photo_viewer::file_name(&photo.path).to_owned();
            grid = grid.child(
                cell()
                    .role(AccessibilityRole::Button)
                    .label(name)
                    .on_press(move || app.push(route.clone()))
                    .active(|s| s.opacity(0.72))
                    .child(dynamic(move || {
                        app.photo_preview(&photo).map(|uri| {
                            image(ImageSrc::from(uri))
                                .absolute()
                                .inset_0()
                                .object_fit(ResizeMode::Cover)
                        })
                    })),
            );
        }
        // A row under the grid while photos are read. It leaves when the
        // read ends, so the page's height changes and
        // `load_photos_near_end` looks again.
        let reading = list.loading.then(|| {
            view()
                .h(px(56.0))
                .items_center()
                .justify_center()
                .label(tr("loading.reading", &[]))
                .child(crate::ui::quiet_spinner(20.0))
        });
        let retry = list.failed.then(|| {
            let id = id.clone();
            view().px_4().items_center().child(button(
                tr("looks.retry", &[]),
                ButtonKind::Tinted,
                ButtonSize::Small,
                move || app.retry_look_photos(&id),
            ))
        });
        Some(
            view()
                .gap_2()
                .child(view().px_4().child(
                    list_note(tr("looks.photos_section", &[])).role(AccessibilityRole::Header),
                ))
                .child(grid)
                .child(reading)
                .child(retry),
        )
    })
}

/// Read the next photos of the Look `id` once the page, scrolled as
/// `follow` reports, has less than a third of a screen left below. Only the
/// page's scroll and size start a read: when a read ends, its photos are not
/// laid out yet, and the old height would start the next read at once.
/// The reading row under the grid leaves when a read ends, so the height
/// always changes then.
fn load_photos_near_end(app: AppState, follow: crate::ui::ScrollFollow, id: String) {
    effect(move || {
        let viewport = follow.viewport.get();
        let (top, bottom) = follow.insets.get();
        let left = follow.content.get() + top + bottom - viewport - follow.offset.get();
        if viewport > 0.0 && left < viewport / 3.0 {
            untracked(|| app.more_look_photos(&id));
        }
    });
}

/// Ask before a Look leaves the camera when a recipe uses it or it is the
/// Look in use; else move it at once.
pub(crate) fn confirm_move_to_card(app: AppState, look: Look) {
    let MoveOff::Ask { used, active_off } = look.move_off() else {
        app.move_look(look.id, true, false);
        return;
    };
    spawn(async move {
        let body = if used {
            move_blocked_body(&look)
        } else {
            tr("looks.move_active_body", &[])
        };
        let answer = alert_dialog()
            .title(tr("looks.move_title", &[("name", &look.name)]))
            .description(body)
            .cancel("cancel", tr("looks.cancel", &[]))
            .action("move", tr("looks.move_action", &[]))
            .show()
            .await;
        if matches!(answer, Ok(r) if r.action.as_deref() == Some("move")) {
            app.move_look(look.id.clone(), true, active_off);
        }
    });
}

/// The recipes and dial modes that cannot apply while `look` is off the
/// camera.
fn move_blocked_body(look: &Look) -> String {
    let (names, more) = crate::domain::looks::use_labels(
        look,
        |name| tr("looks.use_recipe", &[("name", name)]),
        |mode| tr("looks.use_dial", &[("mode", &mode.to_string())]),
    );
    if names.is_empty() {
        return tr("looks.move_used_body", &[]);
    }
    let mut list = names.join(&tr("looks.use_separator", &[]));
    if more > 0 {
        let total = (names.len() + more).to_string();
        list += &tr(
            "looks.use_more",
            &[("more", &more.to_string()), ("total", &total)],
        );
    }
    capitalized(tr("looks.move_used_names", &[("names", &list)]))
}

/// Ask before deleting. A Look that recipes use cannot be deleted; the Look
/// in use is deleted with the camera switching to Off.
pub fn confirm_delete(app: AppState, look: Look) {
    let removal = app.look_removal(&look);
    spawn(async move {
        let Removal::Delete {
            from,
            active_off,
            phone_copy,
        } = removal
        else {
            let _ = alert_dialog()
                .title(tr("looks.cannot_delete_title", &[("name", &look.name)]))
                .description(delete_blocked_body(&look))
                .cancel("ok", tr("looks.ok", &[]))
                .show()
                .await;
            return;
        };
        // A Look on the card only leaves the card; any other leaves the camera.
        let mut body = tr(
            match from {
                RemovalPlace::InUse => "looks.delete_active_body",
                RemovalPlace::Card => "looks.delete_body",
                RemovalPlace::Camera => "looks.delete_camera_body",
            },
            &[],
        );
        match phone_copy {
            Some(true) => body.push_str(&tr("phone.copy_stays", &[])),
            Some(false) => body.push_str(&tr("phone.not_saved", &[])),
            None => {}
        }
        let mut dialog = alert_dialog()
            .title(tr("looks.delete_title", &[("name", &look.name)]))
            .description(body);
        if phone_copy == Some(false) {
            dialog = dialog.action("save", tr("phone.save_and_delete", &[]));
        }
        let answer = dialog
            .destructive("delete", tr("looks.delete_action", &[]))
            .cancel("cancel", tr("looks.cancel", &[]))
            .show()
            .await;
        match answer.ok().and_then(|r| r.action).as_deref() {
            Some("delete") => app.delete_look(look.id.clone(), active_off),
            Some("save") => app.save_then_delete_look(look.id.clone(), active_off),
            _ => {}
        }
    });
}

/// Why `look` cannot go: the recipes and dial modes that use it, by name,
/// when the camera names them.
pub fn delete_blocked_body(look: &Look) -> String {
    let (names, more) = crate::domain::looks::use_labels(
        look,
        |name| tr("looks.use_recipe", &[("name", name)]),
        |mode| tr("looks.use_dial", &[("mode", &mode.to_string())]),
    );
    if names.is_empty() {
        return tr("looks.cannot_delete_body", &[]);
    }
    let mut list = names.join(&tr("looks.use_separator", &[]));
    if more > 0 {
        let total = (names.len() + more).to_string();
        list += &tr(
            "looks.use_more",
            &[("more", &more.to_string()), ("total", &total)],
        );
    }
    capitalized(tr("looks.cannot_delete_names", &[("names", &list)]))
}

/// The text with its first letter in upper case (no effect on Chinese).
fn capitalized(text: String) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => text,
    }
}

fn name_field(
    title: String,
    name: Signal<String>,
    on_change: impl Fn(String) + 'static,
    on_submit: impl Fn() + 'static,
) -> impl IntoElement {
    view()
        .gap_2()
        .child(crate::ui::list_note(title.clone()).role(AccessibilityRole::Header))
        .child(
            view()
                .flex_row()
                .items_center()
                .min_h(px(48.0))
                .px_4()
                .gap_2()
                .rounded(px(SECTION_RADIUS))
                .bg(move || token("list-card"))
                .child(
                    input()
                        .flex_1()
                        .value(move || name.get())
                        .max_length(NAME_MAX as u32)
                        .auto_correct(false)
                        .label(title)
                        .text_size(px(crate::ui::ty::BODY))
                        .on_change(move |value: &str| on_change(value.to_owned()))
                        .on_submit(move |_: &str| on_submit()),
                )
                .child(
                    text(move || format!("{}/{NAME_MAX}", name.get().len()))
                        .text_size(px(crate::ui::ty::SUBHEADLINE))
                        .text_color(move || token("list-secondary")),
                ),
        )
}

// --- Import -------------------------------------------------------------------

/// The LUT inputs, in the order the site offers them.
const INPUTS: [Encoding; 7] = Encoding::ALL;

/// The name of a LUT input; Standard and sRGB with what they are. Standard
/// is translated; the other inputs keep their technical names.
fn input_name(input: Encoding, long: bool) -> String {
    match (input, long) {
        (Encoding::Standard, true) => tr("looks.input_standard", &[]),
        (Encoding::Srgb, true) => tr("looks.input_srgb", &[]),
        (Encoding::Standard, false) => tr("looks.input_standard_short", &[]),
        (Encoding::Srgb, false) => "sRGB".into(),
        (Encoding::Linear, _) => "Linear".into(),
        (Encoding::Vlog, _) => "V-Log".into(),
        (Encoding::Flog, _) => "F-Log".into(),
        (Encoding::Flog2, _) => "F-Log2".into(),
        (Encoding::Flog2C, _) => "F-Log2 C".into(),
    }
}

fn grade_summary(grade: Grade) -> String {
    tr(&format!("looks.fit.{}", grade.letter()), &[])
}

pub fn import_page(app: AppState, on_dismiss: impl Fn() + 'static) -> impl IntoElement {
    crate::ui::app_page()
        .page_title(move || tr("looks.new_title", &[]), false)
        // Import starts the work, as Save does on the cover page; the result
        // offers another import. iOS shows them in its own bar.
        .header_right_items(move || {
            let Some(draft) = app.import_draft() else {
                return Vec::new();
            };
            if draft.converted.is_none() {
                return vec![
                    HeaderItem::new(tr("looks.import", &[]))
                        .key("import")
                        .disabled(!app.import_ready())
                        .on_press(move || app.run_import()),
                ];
            }
            if draft.sending {
                return Vec::new();
            }
            vec![
                HeaderItem::new(tr("looks.import_again", &[]))
                    .key("again")
                    .on_press(move || app.begin_import()),
            ]
        })
        .header_right(dynamic(move || {
            let draft = app.import_draft()?;
            if draft.converted.is_none() {
                return Some(crate::ui::header_text_enabled(
                    tr("looks.import", &[]),
                    app.import_ready(),
                    move || app.run_import(),
                ));
            }
            (!draft.sending).then(|| {
                crate::ui::header_text(tr("looks.import_again", &[]), move || app.begin_import())
            })
        }))
        .on_dismiss(move || {
            // Leaving the page drops an import under way.
            app.discard_import();
            on_dismiss();
        })
        .child(import_content(app))
}

/// The form, or the result once Import made the Look. The page is made
/// again only when that changes or another file comes: a change of the
/// form (its name, input or cover) keeps the page, and where it scrolled.
fn import_content(app: AppState) -> impl IntoElement {
    let stage = computed(move || {
        app.import_draft()
            .map(|draft| (draft.file_name, draft.converted.is_some()))
    });
    dynamic(move || {
        let Some((_, converted)) = stage.get() else {
            return view()
                .flex_1()
                .bg(move || token("list-background"))
                .into_element();
        };
        let Some(draft) = untracked(|| app.import_draft()) else {
            return view().into_element();
        };
        if converted {
            return import_result(app, draft).into_element();
        }
        import_form(app, draft).into_element()
    })
}

/// The form of the new Look, in the order of the site's: the file and its
/// LUT input, the name, then the cover, which opens the cover editor of the
/// Look page. Import runs in a modal (`AppState::run_import`).
fn import_form(app: AppState, draft: ImportDraft) -> impl IntoElement {
    let name = signal(draft.name.clone());
    let preset = draft.preset();
    let lut = dynamic(move || {
        let draft = app.import_draft()?;
        let mut rows = vec![
            list_row(tr("looks.import_file", &[]))
                .value(draft.file_name.clone())
                .page(move || app.begin_import()),
        ];
        if !preset {
            let value = match draft.input {
                Some(input) => input_name(input, false),
                None => tr("looks.input_auto_plain", &[]),
            };
            rows.push(
                list_row(tr("looks.input", &[]))
                    .value(value)
                    .menu(input_menu(app, draft.input)),
            );
        }
        let mut lut = list_section(rows).header(tr("looks.lut_section", &[]));
        if !preset {
            lut = lut.footer(tr(
                match draft.input {
                    Some(input) if !input.is_display() => "looks.input_log_note",
                    _ => "looks.input_note",
                },
                &[],
            ));
        }
        Some(lut)
    });
    let cover = list_row(tr("looks.cover", &[]))
        .trailing(dynamic(move || {
            app.import_cover()
                .map(|cover| cover_thumb(&cover, SMALL_COVER, false))
        }))
        .page(move || app.push(Route::LookImportCover));
    let error = dynamic(move || {
        let (title, body) = app.import_draft()?.error?.keys();
        Some(
            notice_card(tr(title, &[]))
                .subtitle(tr(body, &[]))
                .action(button(
                    tr("looks.retry", &[]),
                    ButtonKind::Tinted,
                    ButtonSize::Small,
                    move || app.run_import(),
                )),
        )
    });
    page_body(
        Inset::List,
        view()
            .gap(px(22.0))
            .child(error)
            .child(
                view()
                    .gap_2()
                    .child(lut)
                    .child(list_note(tr("looks.import_fit_note", &[]))),
            )
            .child(
                view()
                    .gap_2()
                    .child(name_field(
                        tr("looks.name", &[]),
                        name,
                        move |value| {
                            name.set(value.clone());
                            app.set_import_name(value);
                        },
                        move || app.run_import(),
                    ))
                    .child(list_note(tr("looks.name_note", &[]))),
            )
            .child(list_section([cover]).footer(tr("looks.cover_note", &[]))),
    )
}

/// The LUT inputs as the form's menu, `current` checked: Auto lets
/// Import guess the input when it runs.
fn input_menu(app: AppState, current: Option<Encoding>) -> crate::ui::Choices {
    let mut choices = vec![
        crate::ui::Choice::new("auto", tr("looks.input_auto_plain", &[]))
            .checked(current.is_none()),
    ];
    choices.extend(INPUTS.into_iter().map(|input| {
        crate::ui::Choice::new(input.name(), input_name(input, true))
            .checked(current == Some(input))
    }));
    crate::ui::Choices::new(tr("looks.input", &[]), choices, move |id| match id {
        "auto" => app.set_import_input(None),
        name => {
            if let Ok(input) = name.parse::<Encoding>() {
                app.set_import_input(Some(input));
            }
        }
    })
}

/// Choose another LUT input in an action sheet, and run Import again with
/// it: the button of a result the camera cannot make.
fn choose_input(app: AppState) {
    spawn(async move {
        // Import guesses the input when it runs.
        let mut sheet = alert_dialog()
            .title(tr("looks.input", &[]))
            .action_sheet()
            .action("auto", tr("looks.input_auto_plain", &[]));
        for input in INPUTS {
            sheet = sheet.action(input.name(), input_name(input, true));
        }
        let answer = sheet.cancel("cancel", tr("looks.cancel", &[])).show().await;
        let Ok(answer) = answer else { return };
        match answer.action.as_deref() {
            Some("auto") => app.set_import_input(None),
            Some(name) => match name.parse::<Encoding>() {
                Ok(input) => app.set_import_input(Some(input)),
                Err(_) => return,
            },
            None => return,
        }
        app.run_import();
    });
}

/// The converted Look: the sample photo through it, with its cover, name
/// and input, then its grade. With a camera it goes on the camera or stays
/// on the phone; without one it stays on the phone. A LUT that the camera
/// cannot make (grade D) offers another LUT input first, and putting it on
/// the camera becomes a second choice.
fn import_result(app: AppState, draft: ImportDraft) -> impl IntoElement {
    let sending = draft.sending;
    let saving = app.phone_saving(&SaveTarget::Import);
    let online = app.camera_online();
    let (input, grade) = draft.converted.unwrap_or((None, Grade::D));
    let retry_input = grade == Grade::D && input.is_some();
    let kind = match input {
        Some(input) => tr(
            "looks.imported_with",
            &[("input", &input_name(input, false))],
        ),
        None => tr("looks.imported_preset", &[]),
    };
    let name = draft.name.trim().to_owned();
    let hero = dynamic(move || {
        let mut hero = photo_hero(kind.clone(), name.clone());
        if let Some(cover) = app.import_cover() {
            hero = hero.cover(cover);
        }
        if let Some(photo) = app.import_preview() {
            hero = hero.photo(ImageSrc::from(photo));
        }
        Some(
            view()
                .rounded(px(SECTION_RADIUS))
                .overflow_hidden()
                .child(hero),
        )
    });
    // The one main button: another input when the fit is poor, else Put on
    // Camera, else Save to Phone.
    let kind_of = |main: bool| {
        if main {
            ButtonKind::Primary
        } else {
            ButtonKind::Tinted
        }
    };
    view()
        .flex_1()
        .bg(move || token("list-background"))
        .child(page_body(
            Inset::List,
            view()
                .gap(px(18.0))
                .child(hero)
                // How close the camera comes to the LUT, in words: a letter
                // grade would need a scale to read.
                .child(list_section([list_row(grade_summary(grade))]).header(tr("looks.fit", &[]))),
        ))
        .child(
            // Over the floating tab bar, as the main button of the Connect page.
            view()
                .px_4()
                .gap_3()
                .pb(px(TAB_BAR_CLEARANCE + 20.0))
                .child(retry_input.then(|| {
                    button(
                        tr("looks.try_input", &[]),
                        ButtonKind::Primary,
                        ButtonSize::Large,
                        move || choose_input(app),
                    )
                    .enabled(!sending && !saving)
                }))
                .child(online.then(|| {
                    button(
                        tr("looks.move_to_camera", &[]),
                        kind_of(!retry_input),
                        ButtonSize::Large,
                        move || app.send_import(),
                    )
                    .enabled(!saving)
                    .loading(sending)
                }))
                .child(
                    button(
                        tr("phone.save", &[]),
                        kind_of(!retry_input && !online),
                        ButtonSize::Large,
                        move || app.save_import(),
                    )
                    .enabled(!sending)
                    .loading(saving),
                ),
        )
}

/// The recipes that use a Look on the card only: each opens, and none
/// applies until the Look is back on the camera.
fn used_by_section(app: AppState, look_id: &str) -> Option<AnyElement> {
    let recipes: Vec<_> = app
        .recipes_snapshot()?
        .recipes
        .into_iter()
        .filter(|item| item.effect_id.as_deref() == Some(look_id))
        .collect();
    if recipes.is_empty() {
        return None;
    }
    let note = if recipes.len() == 1 {
        "looks.used_by_note"
    } else {
        "looks.used_by_note_many"
    };
    let rows: Vec<ListRow> = recipes
        .into_iter()
        .map(|item| {
            let id = item.id;
            list_row(app.recipe_name(&item))
                .leading(crate::ui::recipe_badge(
                    crate::pages::recipes::recipe_tile(app, &item, 40.0, false),
                    40.0,
                    false,
                ))
                .page(move || app.push(Route::RecipeDetail(id)))
        })
        .collect();
    Some(
        list_section(rows)
            .header(tr("looks.used_by_section", &[]))
            .footer(tr(note, &[]))
            .into_element(),
    )
}
