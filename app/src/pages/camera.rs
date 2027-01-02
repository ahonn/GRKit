//! Camera tab: the first camera to add, the saved cameras, and the
//! connected camera with its update, modules, Looks and recipes.

use nsh_base::alert_dialog;
use nsh_core::element::ImageSrc;
use nsh_core::element::header::HeaderItem;
use nsh_core::prelude::*;

use crate::ui::TAB_BAR_CLEARANCE;
use crate::ui::ty::text;

use crate::domain::{CameraModel, ReleaseProblem, RememberedCamera};
use crate::pages::software::update_name;
use crate::store::{
    AppState, ReleaseLine, Route, SavedCheck, SavedDownload, SavedRelease, Tab, UpdateSummary,
};
use crate::strings::tr;
use crate::ui::PageTitle;
use crate::ui::{
    ButtonKind, ButtonSize, Choice, Choices, ListRow, TileTone, button, camera_art, glyph,
    header_busy, header_buttons, header_icon, held_view, icon_tile, list_row, list_section,
    notice_card, photo_hero, quiet_spinner, status_line, steps_card, token,
};

/// A plus: Add Camera.
const PLUS: &str = "M12 5v14M5 12h14";

/// Three dots: More.
/// Disconnect: Wi-Fi with a slash through it.
const DISCONNECT_PATH: &str = "M12 20h.01M8.5 16.4a5 5 0 0 1 7 0M5 12.9a10 10 0 0 1 5.2-2.7M19 12.9a10 10 0 0 0-2-1.5M2 8.8a15 15 0 0 1 4.2-2.6M22 8.8a15 15 0 0 0-11.3-3.8M2 2l20 20";
/// Turn Off: the power symbol.
const POWER_PATH: &str = "M12 3v8M7 6.3a8 8 0 1 0 10 0";
pub(crate) const MORE_PATH: &str = "M4 12a1 1 0 1 0 2 0a1 1 0 1 0-2 0M11 12a1 1 0 1 0 2 0a1 1 0 1 0-2 0M18 12a1 1 0 1 0 2 0a1 1 0 1 0-2 0";

/// The camera tab: Connect while no camera is connected, then the camera.
pub fn camera_root(app: AppState) -> impl IntoElement {
    let online = move || app.camera_online() && app.status().is_some() && !app.initial_connect();
    crate::ui::app_page()
        .page_title(
            move || match app.status().filter(|_| online()) {
                Some(status) => format!("RICOH {}", status.camera.model.display_name()),
                // The Connect tab names the page: the bar stays empty.
                None => String::new(),
            },
            true,
        )
        // Without a camera the page has no bar to see: a see-through one,
        // as iOS brings a hidden bar back only with a page that comes in.
        // The first connect shows the connected page's layout under the
        // same bar, so the page does not move when the camera answers.
        .header_transparent(move || !online() && !app.initial_connect())
        // The back button of the pages above is the arrow alone, not the
        // camera's name.
        .header_back_title("")
        .header_right_items(move || native_header(app))
        .header_right(dynamic(move || header_actions(app)))
        .child({
            // The page stays while the status refreshes: only a connect, a
            // disconnect or another model makes it again.
            let model = computed(move || {
                (!app.initial_connect() && app.camera_online())
                    .then(|| app.status().map(|s| s.camera.model))
                    .flatten()
            });
            dynamic(move || {
                if app.initial_connect() {
                    return connecting_home().into_element();
                }
                if model.get().is_some() {
                    return untracked(|| connected(app).into_element());
                }
                match app.remembered() {
                    Some(camera) => untracked(|| saved_home(app, camera).into_element()),
                    None => empty_home(app).into_element(),
                }
            })
        })
}

/// The first connect to a saved camera: the connected page's layout with
/// nothing read yet, so the page does not move when the camera answers.
fn connecting_home() -> impl IntoElement {
    crate::pages::page_scroll()
        .top_of(Some(crate::store::Tab::Camera.key().to_owned()))
        .flex_1()
        .bg(move || token("list-background"))
        .child(
            view()
                .gap(px(24.0))
                .pt_4()
                .px_4()
                .pb(px(crate::ui::PAGE_FOOT))
                .child(current_card_frame(
                    crate::ui::hero_skeleton(),
                    Some(crate::ui::cover_row_skeleton()),
                ))
                .child(
                    list_section([
                        list_row(tr("software.title", &[]))
                            .leading(software_tile())
                            .subtitle_placeholder(SOFTWARE_BAR)
                            .trailing(crate::ui::chevron()),
                        list_row(tr("modules.title", &[]))
                            .leading(modules_tile())
                            .subtitle_placeholder(MODULES_BAR)
                            .trailing(crate::ui::chevron()),
                    ])
                    .footer_placeholder(VERSIONS_BAR),
                ),
        )
}

/// The widths of the bars in place of the words that the camera tab reads:
/// about the length of the words.
const SOFTWARE_BAR: f32 = 110.0;
const MODULES_BAR: f32 = 150.0;
const VERSIONS_BAR: f32 = 150.0;

/// What the foot of the Connect page takes with one Large button: the tab
/// bar, the margin over it and the button.
const ONE_BUTTON_FOOT: f32 = TAB_BAR_CLEARANCE + 20.0 + 50.0;

/// The height of the Connect page's title, one line of 30 pt words.
const TITLE_HEIGHT: f32 = 38.0;

/// The height of the line under the Connect page's title: a status with a
/// spinner, or nothing on the first run.
const LINE_HEIGHT: f32 = 22.0;

/// The Connect page: the camera, its title and a line under it, and the
/// actions at the foot, within reach of the thumb. The bar over the page is
/// see-through, so the page keeps clear of the status bar only.
///
/// The camera stays in the same place in every state: it is centered over
/// a foot of one button, whatever the actions are. Only where taller
/// actions (the first-run steps) would reach it on a short screen does it
/// rise by what they would cover.
fn connect_frame(
    app: AppState,
    art: impl IntoElement,
    title: String,
    line: Option<AnyElement>,
    actions: impl IntoElement,
) -> impl IntoElement {
    let page = signal(0.0_f32);
    let hero = signal(0.0_f32);
    let foot = signal(0.0_f32);
    let lift = move || {
        let top = safe_area().top.0;
        let centered_bottom = top + (page.get() - top - ONE_BUTTON_FOOT + hero.get()) / 2.0;
        let limit = page.get() - foot.get() - 16.0;
        (centered_bottom - limit).max(0.0)
    };
    view()
        .flex_1()
        .bg(move || token("list-background"))
        .on_layout(move |bounds: &Bounds<Points>| page.set(bounds.size.height.0))
        .child(
            view()
                .absolute()
                .left(px(0.0))
                .right(px(0.0))
                .top(px(0.0))
                .bottom(px(0.0))
                .px_5()
                .pt(move || px(safe_area().top.0))
                .pb(move || px(ONE_BUTTON_FOOT + 2.0 * lift()))
                .items_center()
                .justify_center()
                .child(
                    view()
                        .items_center()
                        .on_layout(move |bounds: &Bounds<Points>| hero.set(bounds.size.height.0))
                        .child(art)
                        // The title keeps one height for Latin and CJK
                        // words, so the camera does not move between the
                        // states.
                        .child(
                            view()
                                .mt(px(28.0))
                                .h(px(TITLE_HEIGHT))
                                .justify_center()
                                .child(
                                    text(title)
                                        .text_size(px(30.0))
                                        .font_weight(FontWeight::BOLD)
                                        .text_center()
                                        .role(AccessibilityRole::Header),
                                ),
                        )
                        // The line keeps its height without words, so the
                        // camera does not move between the states.
                        .child(
                            view()
                                .mt(px(10.0))
                                .h(px(LINE_HEIGHT))
                                .justify_center()
                                .child(line),
                        ),
                ),
        )
        .child(
            // Notices show above the actions, not over them.
            view()
                .absolute()
                .left(px(0.0))
                .right(px(0.0))
                .bottom(px(TAB_BAR_CLEARANCE + 20.0))
                .px_5()
                .on_layout(move |bounds: &Bounds<Points>| {
                    let height = TAB_BAR_CLEARANCE + 20.0 + bounds.size.height.0;
                    foot.set(height);
                    app.set_connect_foot(height);
                })
                .child(actions),
        )
}

/// No camera saved yet: the camera, the steps on it before the first
/// connect, and Add Camera under them.
fn empty_home(app: AppState) -> impl IntoElement {
    connect_frame(
        app,
        camera_art(CameraModel::Gr3, 290.0, false),
        tr("home.title", &[]),
        None,
        view()
            .gap(px(16.0))
            .child(steps_card(
                tr("home.steps_title", &[]),
                vec![
                    tr("home.step_on", &[]),
                    tr(
                        "home.step_pair",
                        &[("path", &crate::pages::sheets::connect::pairing_paths())],
                    ),
                    tr("home.step_add", &[]),
                ],
            ))
            .child(button(
                tr("home.add", &[]),
                ButtonKind::Primary,
                ButtonSize::Large,
                move || app.open_scan(),
            )),
    )
}

/// Whether the nearby watch sees this camera powered on.
fn seen_nearby(app: AppState, camera: &RememberedCamera) -> bool {
    app.nearby_cameras()
        .iter()
        .any(|c| c.powered_on && c.peripheral_id == camera.peripheral_id)
}

/// "On · Nearby" with a green dot, "Not connected", or the connect under way.
fn presence_line(app: AppState, camera: RememberedCamera) -> impl IntoElement {
    dynamic(move || {
        let working = if app.camera_restarting() {
            Some(tr("restart.running_title", &[]))
        } else if app.auto_connecting() {
            Some(tr("cam.auto_connecting", &[]))
        } else {
            None
        };
        if let Some(status) = working {
            return view()
                .flex_row()
                .items_center()
                .gap_2()
                .child(quiet_spinner(14.0))
                .child(status_line(status, false))
                .into_element();
        }
        if seen_nearby(app, &camera) {
            status_line(tr("cam.nearby", &[]), true)
        } else {
            status_line(tr("connected.offline", &[]), false)
        }
    })
}

/// The most recent saved camera while none is connected: Connect, which
/// waits while the camera restarts; Add Camera is in the bar. Press and hold
/// the camera for its menu; the other saved cameras are in Settings.
fn saved_home(app: AppState, camera: RememberedCamera) -> impl IntoElement {
    let menu_camera = camera.clone();
    let art = held_view(
        move || Some(camera_menu(app, &menu_camera)),
        view().child(camera_art(camera.model, 290.0, false)),
    );
    connect_frame(
        app,
        art,
        format!("RICOH {}", camera.model.display_name()),
        Some(presence_line(app, camera).into_element()),
        dynamic(move || {
            view()
                .gap(px(16.0))
                .child(
                    app.saved_release()
                        .map(|release| saved_update_row(app, release)),
                )
                .child(
                    button(
                        tr("nearby.connect", &[]),
                        ButtonKind::Primary,
                        ButtonSize::Large,
                        move || app.connect_saved(),
                    )
                    .enabled(!app.camera_restarting()),
                )
                .into_element()
        }),
    )
}

/// The Updates row of the saved camera: a newer GRKit, and whether the
/// phone holds it. It opens Updates without a connect.
fn saved_update_row(app: AppState, release: SavedRelease) -> impl IntoElement {
    let installed = update_name(Some(release.installed));
    let row = list_row(tr("software.title", &[]))
        .leading(software_tile())
        .page(move || app.open_software_update());
    // An update that the camera confirmed: the restart installs it, so it
    // is not one to send.
    if app.update_restart_pending() {
        let name = update_name(app.pending_version());
        return list_section(vec![
            row.subtitle(tr("cam.update_ready", &[("name", &name)]))
                .tint_subtitle(),
        ]);
    }
    let row = match release.check {
        SavedCheck::Checking => row.subtitle(installed),
        SavedCheck::NeedsConnect => {
            row.subtitle(tr("cam.saved_check_on_connect", &[("name", &installed)]))
        }
        SavedCheck::Failed => row.subtitle(tr("cam.saved_check_failed", &[("name", &installed)])),
        SavedCheck::UpToDate => row.subtitle(tr("cam.saved_up_to_date", &[("name", &installed)])),
        SavedCheck::NeedsComputer => row.subtitle(tr("software.computer", &[])),
        SavedCheck::Available(download) => {
            let name = update_name(release.latest);
            match download {
                SavedDownload::Ready => row
                    .subtitle(tr("cam.update_downloaded", &[("name", &name)]))
                    .tint_subtitle(),
                SavedDownload::Downloading(_) => {
                    row.subtitle(tr("cam.update_downloading", &[("name", &name)]))
                }
                SavedDownload::Waiting => row
                    .subtitle(tr("cam.update_available", &[("name", &name)]))
                    .tint_subtitle(),
            }
        }
    };
    list_section(vec![row])
}

/// One saved camera: tap to connect, press and hold for its menu. While
/// another camera is connected it only shows.
pub fn saved_row(app: AppState, camera: RememberedCamera, connected: bool) -> ListRow {
    let name = format!("RICOH {}", camera.model.display_name());
    let id = camera.peripheral_id.clone();
    let menu_camera = camera.clone();
    let busy = app.camera_online();
    let mut row = list_row(name)
        .subtitle(camera.last_ssid.clone())
        .leading(camera_art(camera.model, 44.0, false))
        .test_id(format!("camera:{id}"));
    if connected {
        row = row.trailing(status_line(tr("cam.connected", &[]), true));
    } else {
        row = row.held(move || Some(camera_menu(app, &menu_camera)));
    }
    if !busy {
        row = row
            .trailing(
                text(tr("nearby.connect", &[]))
                    .text_size(px(crate::ui::ty::BODY))
                    .text_color(move || token("tint")),
            )
            .press(move || app.connect_camera(&id));
    }
    row
}

/// The long-press menu of a saved camera: connect, or remove it.
pub fn camera_menu(app: AppState, camera: &RememberedCamera) -> Choices {
    let name = format!("RICOH {}", camera.model.display_name());
    let mut choices = Vec::new();
    if !app.camera_online() {
        choices.push(Choice::new("connect", tr("nearby.connect", &[])));
    }
    choices.push(Choice::new("remove", tr("cam.remove", &[])).destructive());
    let camera = camera.clone();
    Choices::new(name.clone(), choices, move |chosen| match chosen {
        "connect" => app.connect_camera(&camera.peripheral_id),
        "remove" => {
            let (camera, name) = (camera.clone(), name.clone());
            spawn(async move { confirm_remove(app, camera, name).await });
        }
        _ => {}
    })
}

async fn confirm_remove(app: AppState, camera: RememberedCamera, name: String) {
    let answer = alert_dialog()
        .title(tr("cam.remove", &[]))
        .description(tr("cam.remove_body", &[("name", &name)]))
        .cancel("cancel", tr("cam.cancel", &[]))
        .destructive("remove", tr("cam.remove_confirm", &[]))
        .show()
        .await;
    if answer.ok().and_then(|a| a.action).as_deref() == Some("remove") {
        app.forget_camera(&camera.peripheral_id);
    }
}

fn connected(app: AppState) -> impl IntoElement {
    crate::pages::page_scroll()
        .top_of(Some(crate::store::Tab::Camera.key().to_owned()))
        .refresh(Some(crate::store::Surface::Camera))
        .flex_1()
        .bg(move || token("list-background"))
        .child(
            view()
                .gap(px(24.0))
                .pt_4()
                .px_4()
                .pb(px(crate::ui::PAGE_FOOT))
                // Each part has its own dynamic: a list that finishes
                // loading must not redraw another part under a finger.
                .child(dynamic(move || restart_card(app)))
                .child(dynamic(move || current_card(app)))
                .child(dynamic(move || grkit_card(app))),
        )
}

/// Changes of the Looks that wait for a restart, as the Film Looks tab
/// lists them: a share or a preset may have added one from another tab.
fn restart_card(app: AppState) -> Option<AnyElement> {
    let snapshot = app.looks_snapshot()?;
    snapshot
        .looks
        .iter()
        .any(|look| look.pending.is_some())
        .then(|| {
            let enabled = app.looks_blocked().is_none();
            crate::pages::looks::restart_banner(app, &snapshot.looks, enabled).into_element()
        })
}

/// The words of a release problem, as Updates says it.
pub(crate) fn problem_line(problem: &ReleaseProblem) -> String {
    tr(
        match problem {
            ReleaseProblem::Network(_) => "software.check_failed",
            ReleaseProblem::FirmwareTooOld { .. } => "software.firmware_old",
            ReleaseProblem::FirmwareTooNew => "software.firmware_new",
            ReleaseProblem::AppTooOld => "software.app_old",
            ReleaseProblem::NeedsComputer { .. } => "software.computer",
        },
        &[],
    )
}

/// The Updates row. An update to install, or one that waits on
/// the camera for its confirmation or a restart, shows as red text; one
/// that waits on the camera opens Updates with its steps over it.
fn software_row(app: AppState) -> Option<ListRow> {
    let row = list_row(tr("software.title", &[])).leading(software_tile());
    let Some(update) = app.update_summary() else {
        // The camera's versions are not read yet: the row holds its place.
        return Some(
            row.subtitle_placeholder(SOFTWARE_BAR)
                .page(move || app.open_software_update()),
        );
    };
    let pending = matches!(update, UpdateSummary::Pending { .. });
    let row = row.page(move || {
        app.open_software_update();
        if pending {
            app.open_pending_update();
        }
    });
    // The version and where it is; its sheet has the steps.
    let tinted = |row: ListRow, title: String| row.subtitle(title).tint_subtitle();
    Some(match update {
        UpdateSummary::Pending { version, confirmed } => tinted(
            row,
            tr(
                if confirmed {
                    "cam.update_ready"
                } else {
                    "cam.update_waiting"
                },
                &[("name", &update_name(version))],
            ),
        ),
        UpdateSummary::Available { version } => tinted(
            row,
            tr(
                "cam.update_available",
                &[("name", &update_name(Some(version)))],
            ),
        ),
        UpdateSummary::ModuleChanges { count } => {
            row.subtitle(tr("modules.changes", &[("count", &count.to_string())]))
        }
        // Up to date, or no answer from the release check yet: the row
        // still opens Updates, and says what its card says.
        UpdateSummary::Current(Some(ReleaseLine::UpToDate)) => {
            row.subtitle(tr("software.up_to_date", &[]))
        }
        UpdateSummary::Current(Some(ReleaseLine::Problem(problem))) => {
            row.subtitle(problem_line(&problem))
        }
        // The first check is under way: the line holds its place.
        UpdateSummary::Current(None) => row.subtitle_placeholder(SOFTWARE_BAR),
    })
}

/// The Updates row's tile: the update mark, white on the dark tile
/// of the camera.
fn software_tile() -> AnyElement {
    icon_tile(glyph::DOWNLOAD, 32.0, TileTone::Camera)
}

/// Updates and Modules, with the versions on the camera under them.
/// The versions name GRKit, so the group has no title.
fn grkit_card(app: AppState) -> Option<AnyElement> {
    let rows: Vec<ListRow> = [software_row(app), modules_row(app)]
        .into_iter()
        .flatten()
        .collect();
    if rows.is_empty() {
        return None;
    }
    Some(
        list_section(rows)
            .footer(version_line(app))
            .footer_placeholder(VERSIONS_BAR)
            .into_element(),
    )
}

/// What the camera uses now: the Look in use on the sample photo and the
/// recipe that matches the camera. Browsing and switching stay on their
/// tabs, so the card opens the detail.
fn current_card(app: AppState) -> Option<AnyElement> {
    if app.grkit_paused() || app.safe_mode() {
        let (title, body) = if app.safe_mode() {
            ("modules.safe", "modules.safe_body")
        } else {
            ("modules.grkit_off", "modules.grkit_off_body")
        };
        return Some(
            notice_card(tr(title, &[]))
                .subtitle(tr(body, &[]))
                .into_element(),
        );
    }
    let (recipes_on, looks_on) = (app.recipes_available(), app.looks_available());
    if !recipes_on && !looks_on {
        return None;
    }
    let recipes = app.recipes_snapshot();
    let looks = app.looks_snapshot();
    // A list that the phone has not read is being read, or its read failed.
    // Its part of the card holds its place until then.
    let recipes_unread = recipes_on && recipes.is_none();
    let looks_unread = looks_on && looks.is_none();
    let recipes_failed = recipes_unread && !app.recipes_loading() && app.recipes_error().is_some();
    let looks_failed = looks_unread && !app.looks_loading() && app.looks_error().is_some();
    let recipe = recipes
        .as_ref()
        .filter(|_| recipes_on)
        .and_then(|s| s.recipes.iter().find(|r| r.current).cloned());
    let look = looks
        .as_ref()
        .filter(|_| looks_on)
        .and_then(|s| s.looks.iter().find(|l| l.selected).cloned());
    // The recipe whose settings changed on the camera since, while none
    // matches them.
    let changed = recipe
        .is_none()
        .then(|| app.changed_recipe())
        .flatten()
        .filter(|_| recipes_on);
    let recipe_row = |item: &crate::domain::recipes::RecipeItem, changed: bool| {
        let id = item.id;
        let subtitle = if changed {
            "cam.changed_recipe"
        } else {
            "cam.current_recipe"
        };
        list_row(app.recipe_name(item))
            .subtitle(tr(subtitle, &[]))
            .leading(crate::ui::recipe_badge(
                crate::pages::recipes::recipe_tile(app, item, 40.0, false),
                40.0,
                false,
            ))
            .page(move || open_detail(app, Tab::Recipes, Route::RecipeDetail(id)))
            .into_element()
    };
    // The photo shows the Look in use, else the recipe in use: it waits for
    // the Looks, and for the recipes while no Look is in use.
    let hero: AnyElement = if looks_unread {
        if looks_failed {
            failed_hero(tr("looks.read_failed", &[]), move || app.refresh_looks())
        } else {
            crate::ui::hero_skeleton()
        }
    } else if look.is_none() && recipes_unread {
        if recipes_failed {
            failed_hero(tr("recipes.read_failed", &[]), move || {
                app.refresh_recipes()
            })
        } else {
            crate::ui::hero_skeleton()
        }
    } else {
        match (&look, &recipe) {
            // The Look in use on the sample.
            (Some(look), _) => {
                let id = look.id.clone();
                let mut hero = photo_hero(tr("cam.current_look", &[]), look.name.clone())
                    .cover(look.shown_cover())
                    .zoom(crate::ui::look_zoom(&look.id))
                    .open(move || app.push(Route::LookDetail(id.clone())));
                let picture_id = look.id.clone();
                hero = hero.photo_with(move || app.look_picture(&picture_id).map(ImageSrc::from));
                hero.into_element()
            }
            // A recipe of the camera's own Image Control: its icon, and no Look.
            (None, Some(item)) => {
                let id = item.id;
                photo_hero(tr("cam.current_recipe", &[]), app.recipe_name(item))
                    .center(crate::pages::recipes::recipe_tile(app, item, 112.0, false))
                    .open(move || open_detail(app, Tab::Recipes, Route::RecipeDetail(id)))
                    .into_element()
            }
            // Neither: the camera's own Image Control, else nothing in use,
            // on the sample.
            (None, None) => {
                let native = recipes.as_ref().and_then(|s| s.image_control);
                let mut hero = match native {
                    Some(image_type) => photo_hero(
                        tr("recipes.image_control", &[]),
                        crate::store::native_type_name(image_type),
                    )
                    .image_control(image_type),
                    None => photo_hero(String::new(), tr("cam.current_none", &[])).empty_mark(),
                };
                if let Some(photo) = app.standard_preview() {
                    hero = hero.photo(ImageSrc::from(photo));
                }
                hero.into_element()
            }
        }
    };
    let row: Option<AnyElement> = if recipes_unread {
        match (recipes_failed, look.is_some() || looks_unread) {
            // Under a Look: the recipe row says why it is missing.
            (true, true) => Some(
                list_row(tr("tab.recipes", &[]))
                    .subtitle(tr("recipes.read_failed", &[]))
                    .leading(cover_box())
                    .press(move || app.set_tab(Tab::Recipes))
                    .into_element(),
            ),
            // Without a Look, the photo says it.
            (true, false) => None,
            (false, _) => Some(crate::ui::cover_row_skeleton()),
        }
    } else {
        // The row stays without a recipe in use: the list below must not
        // move up under a finger once the recipes are read.
        let no_recipe = || {
            recipes_on.then(|| {
                list_row(tr("tab.recipes", &[]))
                    .subtitle(tr("modules.not_used", &[]))
                    .leading(cover_box())
                    .press(move || app.set_tab(Tab::Recipes))
                    .into_element()
            })
        };
        match (&look, &recipe) {
            (Some(_), Some(item)) => Some(recipe_row(item, false)),
            (None, Some(_)) => looks_on.then(|| {
                list_row(tr("tab.looks", &[]))
                    .value(tr("modules.not_used", &[]))
                    .into_element()
            }),
            (_, None) => changed
                .as_ref()
                .map(|item| recipe_row(item, true))
                .or_else(no_recipe),
        }
    };
    Some(current_card_frame(hero, row))
}

/// The card of what the camera uses: the photo, and a row under it.
fn current_card_frame(hero: AnyElement, row: Option<AnyElement>) -> AnyElement {
    view()
        .rounded(px(crate::ui::SECTION_RADIUS))
        .overflow_hidden()
        .bg(move || token("list-card"))
        .child(hero)
        .child(row)
        .into_element()
}

/// The photo's place when a list could not be read: why, and another try.
fn failed_hero(message: String, retry: impl Fn() + 'static) -> AnyElement {
    view()
        .w_full()
        .h(px(crate::ui::HERO_HEIGHT))
        .bg(move || token("skeleton-area"))
        .items_center()
        .justify_center()
        .gap_3()
        .px(px(24.0))
        .child(
            text(message)
                .text_size(px(crate::ui::ty::SUBHEADLINE))
                .line_height(px(20.0))
                .text_center()
                .text_color(move || token("list-secondary")),
        )
        .child(button(
            tr("looks.retry", &[]),
            ButtonKind::Tinted,
            ButtonSize::Small,
            retry,
        ))
        .into_element()
}

/// The place of a cover in a row whose list is not read.
fn cover_box() -> AnyElement {
    view()
        .w(px(40.0))
        .h(px(40.0 * 34.0 / 40.0))
        .rounded(px(3.0))
        .bg(move || token("skeleton"))
        .into_element()
}

/// The modules that run, with their values. It opens the Modules page.
/// GRKit off and safe mode stop every module, and the current card says so.
fn modules_row(app: AppState) -> Option<ListRow> {
    if app.grkit_paused() || app.safe_mode() {
        return None;
    }
    let Some(rows) = app.module_rows() else {
        return Some(unread_modules_row(app));
    };
    // The modules in use by name; while none is, how many are on.
    let on: Vec<_> = rows
        .iter()
        .filter(|row| row.state.enabled && row.managed().is_none() && !row.failed())
        .collect();
    let in_use: Vec<_> = on
        .iter()
        .filter(|row| row.in_use())
        .map(|row| row.title())
        .collect();
    let subtitle = if on.is_empty() {
        String::new()
    } else if in_use.is_empty() {
        tr("cam.modules_none_used", &[("count", &on.len().to_string())])
    } else {
        in_use.join(" · ")
    };
    Some(
        list_row(tr("modules.title", &[]))
            .subtitle(subtitle)
            .leading(modules_tile())
            .page(move || app.open_modules_page()),
    )
}

/// The Modules row before the phone has the modules. It is the only way to
/// the Modules page, so it shows while they are read, after a failed read,
/// and when the camera cannot serve them.
fn unread_modules_row(app: AppState) -> ListRow {
    use crate::store::ModulesBlock;
    let (loading, subtitle) = match app.modules_block() {
        Some(ModulesBlock::Unsupported) => (false, "modules.unsupported_title"),
        Some(ModulesBlock::AppTooOld) => (false, "modules.app_old_title"),
        None if app.modules_error().is_some() => (false, "modules.read_failed"),
        None => (true, ""),
    };
    let mut row = list_row(tr("modules.title", &[]))
        .leading(modules_tile())
        .page(move || app.open_modules_page());
    if loading {
        // While loading, the line holds its place.
        row = row.subtitle_placeholder(MODULES_BAR);
    } else {
        row = row.subtitle(tr(subtitle, &[]));
    }
    row
}

/// The Modules row's tile: sliders, white on the dark tile of the camera,
/// as the Updates row's.
fn modules_tile() -> AnyElement {
    icon_tile(glyph::SLIDERS, 32.0, TileTone::Camera)
}

/// Open a detail page on its tab, over the tab's list.
fn open_detail(app: AppState, tab: Tab, route: Route) {
    app.pop_to(tab, 0);
    app.set_tab(tab);
    app.push(route);
}

/// The versions on the camera, as text: Updates opens from the
/// update row.
fn version_line(app: AppState) -> String {
    let Some(package) = app.package() else {
        return String::new();
    };
    format!(
        "{} {} · {} {}",
        tr("connected.grkit", &[]),
        package.installed,
        tr("connected.firmware", &[]),
        super::firmware_text(package.firmware.as_deref())
    )
}

/// Whether the Connect page shows a saved camera: Add Camera is then in
/// the bar, as the page's own button is Connect.
fn adds_from_bar(app: AppState) -> bool {
    !app.initial_connect() && !app.camera_online() && app.remembered().is_some()
}

/// The header (iOS): Add Camera over a saved camera; with a camera,
/// Disconnect and Turn Off, each after a confirm, in one group of bar
/// buttons (the first item is the rightmost, so Turn Off comes first).
/// Both stay in place, disabled, while the camera turns off.
fn native_header(app: AppState) -> Vec<HeaderItem> {
    if adds_from_bar(app) {
        return vec![
            HeaderItem::symbol("plus")
                .key("add")
                .label(tr("home.add", &[]))
                .on_press(move || app.open_scan()),
        ];
    }
    if !app.camera_online() {
        return Vec::new();
    }
    let busy = app.powering_off();
    vec![
        HeaderItem::symbol("power")
            .key("power")
            .label(tr("cam.power", &[]))
            .disabled(busy)
            .on_press(move || crate::pages::confirm_power_off(app)),
        HeaderItem::symbol("wifi.slash")
            .key("disconnect")
            .label(tr("cam.disconnect", &[]))
            .disabled(busy)
            .on_press(move || crate::pages::confirm_disconnect(app)),
    ]
}

/// The header (Android): Add Camera over a saved camera; with a camera,
/// Disconnect and Turn Off icon buttons, each after a confirm. While the
/// camera turns off, Disconnect is disabled and a spinner takes Turn
/// Off's place.
fn header_actions(app: AppState) -> Option<AnyElement> {
    if adds_from_bar(app) {
        let add = header_icon(PLUS, tr("home.add", &[]), true, move || app.open_scan());
        return Some(header_buttons([add]).into_element());
    }
    if !app.camera_online() {
        return None;
    }
    let busy = app.powering_off();
    let disconnect = header_icon(
        DISCONNECT_PATH,
        tr("cam.disconnect", &[]),
        !busy,
        move || crate::pages::confirm_disconnect(app),
    );
    let power = if busy {
        header_busy(tr("cam.power", &[]))
    } else {
        header_icon(POWER_PATH, tr("cam.power", &[]), true, move || {
            crate::pages::confirm_power_off(app)
        })
    };
    Some(header_buttons([disconnect, power]).into_element())
}
