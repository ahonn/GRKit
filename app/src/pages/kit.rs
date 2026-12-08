//! The parts that the pages share: the scroll body of a page, the sections,
//! notices and Edit header of the Looks, Recipes and Modules lists, and the
//! top and settings of a recipe's page.

use nsh_core::element::header::HeaderItem;
use nsh_core::prelude::*;

use grkit_core::recipes::Look;

use crate::pages::recipe_text::{Group, Icon, Setting, State};
use crate::store::{AppState, EditList, Part, Route, Tab, native_type_name};
use crate::strings::tr;
use crate::ui::setting_icons::setting_icon;
use crate::ui::ty::text;
use crate::ui::{
    ButtonKind, ButtonSize, ChipTone, ListRow, TAB_BAR_CLEARANCE, button, empty_state, glyph,
    header_buttons, header_icon, header_text, list_note, list_row, list_section, notice_card,
    quiet_spinner, row_chip, token,
};

// --- The body of a page ------------------------------------------------------

/// The space around the content of a [`page_body`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Inset {
    /// None: the content draws its own top and sides.
    None,
    /// The margins of a list, with a gap between its parts.
    List,
}

/// A page's scroll view on the grouped background around `content`, clear
/// of the tab bar. With a `dynamic` content the scroll view stays while the
/// data changes: only the content follows it, so a change does not move the
/// page back to the top.
pub(crate) fn page_body(inset: Inset, content: impl IntoElement) -> impl IntoElement {
    let body = view().pb(px(TAB_BAR_CLEARANCE));
    let body = match inset {
        Inset::None => body,
        Inset::List => body.px_4().pt_4().gap(px(24.0)),
    };
    crate::pages::page_scroll()
        .flex_1()
        .bg(move || token("list-background"))
        .child(body.child(content))
}

/// The part of a page under its top, with the margins of a list.
pub(crate) fn page_rest() -> View {
    view().px_4().pt(px(24.0)).gap(px(24.0))
}

/// The width of the tile at the top of a recipe, preset or share page.
pub(crate) const HERO_TILE: f32 = 88.0;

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
        .child(current.then(|| row_chip(tr("looks.in_use", &[]), ChipTone::Current)))
        .into_element()
}

// --- The lists of Looks, Recipes and Modules -----------------------------------

/// The gap between the parts of a list page.
pub(crate) const ROW_GAP: f32 = 18.0;

/// The side of the cover in a row of an edited list.
pub(crate) const ROW_COVER: f32 = 40.0;

/// What a list offers: Browse opens an item when it is pressed; Edit shows
/// the checks and the drag handles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RowMode {
    Browse,
    Edit,
}

/// The segmented control over a tab's parts: each part is one press away,
/// and none waits at the bottom of a long list.
pub(crate) fn part_control(part: Signal<Part>, parts: &[(Part, &'static str)]) -> AnyElement {
    let chosen = part.get();
    crate::ui::system_segmented(
        parts
            .iter()
            .map(|&(value, key)| -> crate::ui::Segment {
                (
                    tr(key, &[]),
                    chosen == value,
                    Box::new(move || part.set(value)),
                )
            })
            .collect(),
    )
}

/// The phone keeps items of `kind` (`domain::library`).
pub(crate) fn has_phone_items(app: AppState, kind: crate::domain::library::Kind) -> bool {
    app.phone_items().iter().any(|item| item.file.kind == kind)
}

/// A part with nothing in it: a short note.
pub(crate) fn part_empty(note: String) -> AnyElement {
    list_note(note).into_element()
}

/// The count at the end of a section title. An alert count, such as a full
/// camera, takes the tint.
pub(crate) struct Count {
    pub words: String,
    pub alert: bool,
}

/// A titled group with a note, in the words of a list section's header and
/// footer.
pub(crate) fn section(
    title: String,
    working: impl Fn() -> bool + 'static,
    content: impl IntoElement,
    note: Option<String>,
) -> impl IntoElement {
    section_counted(title, None, working, content, note)
}

/// A [`section`] with a count at the end of its title line.
pub(crate) fn section_counted(
    title: String,
    count: Option<Count>,
    working: impl Fn() -> bool + 'static,
    content: impl IntoElement,
    note: Option<String>,
) -> impl IntoElement {
    // A part of a segmented tab needs no title: the segment names it.
    let titled = !title.is_empty() || count.is_some();
    view()
        .gap_2()
        .child(titled.then(|| {
            // The words of a list section's header, with the count at the
            // end of its line.
            view()
                .flex_row()
                .items_center()
                .gap_2()
                .px_4()
                .child(
                    list_note(title)
                        .px_0()
                        .flex_1()
                        .role(AccessibilityRole::Header),
                )
                // Its own dynamic: a read does not redraw the list.
                .child(dynamic(move || working().then(|| quiet_spinner(14.0))))
                .child(count.map(|count| {
                    let alert = count.alert;
                    list_note(count.words)
                        .px_0()
                        .when(alert, |words| words.text_color(move || token("tint")))
                }))
        }))
        .child(content)
        .child(note.map(list_note))
}

/// The bodies of a failed read that say why it failed and what to do. The
/// others speak of a change, which a read is not.
const READ_BODIES: &[&str] = &[
    "looks.error.lost_body",
    "looks.error.not_ready_body",
    "looks.error.camera_body",
    "looks.error.grkit_old_body",
    "looks.error.pending_body",
    "service.error.lost_body",
    "service.error.not_ready_body",
    "service.error.camera_body",
    "service.error.grkit_old_body",
    "service.error.pending_body",
];

/// The last read of a list failed; the list below is the one read before.
/// `body`: the body key of the error, said under the title when it fits a
/// read.
pub(crate) fn refresh_notice(
    loading: bool,
    body: Option<&'static str>,
    on_retry: impl Fn() + 'static,
) -> impl IntoElement {
    let mut card = notice_card(tr("looks.refresh_failed", &[]));
    if let Some(body) = body.filter(|body| READ_BODIES.contains(body)) {
        card = card.subtitle(tr(body, &[]));
    }
    card.action(
        button(
            tr("looks.retry", &[]),
            ButtonKind::Tinted,
            ButtonSize::Small,
            on_retry,
        )
        .loading(loading),
    )
}

/// Not connected: Connect. `body`: what the list below is, when it is the
/// last one read and not what the phone keeps.
pub(crate) fn offline_card(app: AppState, body: Option<&str>) -> impl IntoElement {
    let mut card = notice_card(tr("looks.offline_title", &[]));
    if let Some(body) = body {
        card = card.subtitle(tr(body, &[]));
    }
    card.action(dynamic(move || {
        button(
            tr("looks.connect", &[]),
            ButtonKind::Tinted,
            ButtonSize::Small,
            move || {
                app.set_tab(Tab::Camera);
                app.connect_saved();
            },
        )
        .loading(app.camera_restarting() || app.auto_connecting())
    }))
}

/// No camera connected and no list read before: what the page shows once
/// connected (`body`, a string key), and Connect.
pub(crate) fn no_camera(app: AppState, body: &str) -> impl IntoElement {
    empty_state(glyph::CAMERA, tr("looks.no_camera_title", &[]))
        .body(tr(body, &[]))
        .action(tr("looks.connect", &[]), move || {
            app.set_tab(Tab::Camera);
            app.connect_saved();
        })
}

// --- Edit and Done in the header ---------------------------------------------

const PLUS: &str = "M12 5v14M5 12h14";

/// Edit, or Done while Edit is open on `list`, in the system bar (iOS),
/// listed from the trailing edge. `add` comes first while Edit is closed;
/// Edit shows when the list is `editable`. Done sends the order
/// (`AppState::finish_edit`) and waits while the camera takes it.
pub(crate) fn edit_header_items(
    app: AppState,
    list: EditList,
    editable: bool,
    add: Option<HeaderItem>,
) -> Vec<HeaderItem> {
    let saving = app.order_saving(list);
    if app.editing(list) {
        return vec![
            HeaderItem::new(tr("recipes.done", &[]))
                .key("done")
                .disabled(saving)
                .on_press(move || app.finish_edit(list)),
        ];
    }
    let mut items: Vec<HeaderItem> = add.into_iter().collect();
    if editable {
        items.push(
            HeaderItem::new(tr("recipes.edit", &[]))
                .key("edit")
                .disabled(saving)
                .on_press(move || app.start_edit(list)),
        );
    }
    items
}

/// Edit or Done, and `add` (its label and action) while Edit is closed, in
/// the header (Android). Edit shows when the list is `editable`; Done spins
/// while the camera takes the order.
pub(crate) fn edit_header_buttons(
    app: AppState,
    list: EditList,
    editable: bool,
    add: Option<(String, Box<dyn Fn()>)>,
) -> AnyElement {
    let on = app.editing(list);
    let mut buttons = Vec::new();
    if editable {
        buttons.push(if on && app.order_saving(list) {
            crate::ui::header_text_busy(tr("recipes.done", &[]))
        } else if on {
            header_text(tr("recipes.done", &[]), move || app.finish_edit(list))
        } else {
            header_text(tr("recipes.edit", &[]), move || app.start_edit(list))
        });
    }
    if !on && let Some((label, on_add)) = add {
        buttons.push(header_icon(PLUS, label, true, on_add));
    }
    header_buttons(buttons).into_element()
}

// --- The settings of a recipe ---------------------------------------------------

/// The side of the icon at the start of a setting's row.
pub(crate) const SETTING_ICON: f32 = 28.0;

/// The settings of a recipe: a section of each group with the settings that
/// the recipe sets, then one section that names the settings it leaves
/// alone, turns off or sets to 0. `look_icon` draws the Film Look or Image
/// Control type, and `open_look` opens the Film Look's page.
pub(crate) fn settings_view(
    app: AppState,
    groups: Vec<Group>,
    look_icon: AnyElement,
    open_look: Option<String>,
) -> Vec<AnyElement> {
    settings_view_with(app, groups, look_icon, open_look, None)
}

/// [`settings_view`] with `extra`, a section before the one of the settings
/// that the recipe leaves alone.
pub(crate) fn settings_view_with(
    app: AppState,
    groups: Vec<Group>,
    look_icon: AnyElement,
    open_look: Option<String>,
    extra: Option<AnyElement>,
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
    sections.extend(extra);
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

/// The look setting of a recipe: its Film Look or its Image Control type.
pub(crate) fn look_row(item_look: &Look, effect: Option<String>, looks_on: bool) -> Setting {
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
