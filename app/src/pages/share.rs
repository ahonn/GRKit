//! A share that the person opened, an item of the phone shown as a share,
//! and the share button of a recipe, Look or phone item page.

use std::rc::Rc;

use nsh_core::prelude::*;

use grkit_core::recipes::{Family, Look};
use grkit_core::share::{Shared, SharedLook};

use crate::domain::share::{LookStep, Plan};
use crate::pages::kit::{
    HERO_TILE, Inset, SETTING_ICON, look_row, page_body, page_rest, page_top, settings_view,
};
use crate::pages::recipe_text::groups;
use crate::pages::recipes::native_tile;
use crate::store::native_looks::Firmware;
use crate::store::{
    AppState, Availability, RecipeAction, RecipeKey, Route, SaveTarget, ShareTarget,
};
use crate::strings::tr;
use crate::ui::{ButtonKind, ButtonSize, button, cover_thumb, notice_card};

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
        .child(page_body(
            Inset::None,
            dynamic(move || {
                app.incoming_share()
                    .map(|shared| shared_content(app, shared))
            }),
        ))
}

fn shared_content(app: AppState, shared: Shared) -> AnyElement {
    let actions = Actions {
        plan: app.share_plan(),
        adding: app.recipe_working(&RecipeKey::Share, RecipeAction::Add),
        add: Rc::new(move || app.add_share()),
        connect: Rc::new(move || app.connect_for_share()),
        save: Some((
            app.phone_saving(&SaveTarget::Share),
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

/// The name of the GRKit Look `id` of a share: its data, else as the store
/// names it (`AppState::look_ref`).
fn shared_look_name(app: AppState, id: &str, data: Option<&SharedLook>) -> String {
    if let Some((effect, _)) = data.and_then(|d| grkit_core::effects::decode(&d.grf).ok()) {
        return effect.name;
    }
    app.look_ref(id).name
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
    if let Some(cover) = look_id.and_then(|id| app.look_ref(id).cover) {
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
        // What adding takes is being read: its button's place holds still.
        None => vec![crate::ui::button_skeleton()],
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
                    let firmware = match app.look_ref(&id).availability {
                        Availability::Unlock(firmware) => firmware,
                        _ => Firmware::Gr4,
                    };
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
    key: ShareTarget,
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

/// Share in the header (Android): a spinner while the link is made. Over
/// the page's photo (`over_photo`) the button has a container that reads
/// on it.
pub(crate) fn share_header_button(
    app: AppState,
    key: ShareTarget,
    needs_camera: bool,
    over_photo: bool,
    share: impl Fn() + 'static,
) -> Option<AnyElement> {
    if needs_camera && !app.camera_online() {
        return None;
    }
    let button = if app.share_working(&key) {
        crate::ui::header_busy(tr("share.button", &[]))
    } else if over_photo {
        crate::ui::header_photo_icon(SHARE_PATH, tr("share.button", &[]), share)
    } else {
        crate::ui::header_icon(SHARE_PATH, tr("share.button", &[]), true, share)
    };
    Some(crate::ui::header_buttons([button]).into_element())
}
