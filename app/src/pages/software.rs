//! Updates page (push): the GRKit on the camera, the version the
//! phone can install, or why it cannot.

use nsh_core::prelude::*;

use crate::ui::ty::text;

use crate::domain::release_notes::{
    FOLDED_ITEMS, fold, history, items_of, items_since, own_items_first,
};
use crate::domain::{ReleaseProblem, SiteFailure, UpdateKind};
use crate::store::{
    AppState, INSTALL_URL, InstallableModule, RELEASES_URL, ReleaseState, Route, SavedCheck,
    SavedDownload, SavedRelease, app_store_url,
};
use crate::strings::tr;
use crate::ui::PageTitle;
use crate::ui::{
    ButtonKind, ButtonSize, SECTION_RADIUS, TileTone, button, glyph, icon_tile, list_note,
    list_row, list_section, notice_card, quiet_spinner, text_link, token,
};

/// The camera maker's firmware download page.
const FIRMWARE_URL: &str = "https://www.ricoh-imaging.co.jp/english/support/digital/";

pub fn software_page(app: AppState, on_dismiss: impl Fn() + 'static) -> impl IntoElement {
    // Notes stay folded until "Show All", for as long as the page is open.
    let expanded = signal(false);
    crate::ui::app_page()
        .page_title(move || tr("software.title", &[]), false)
        .on_dismiss(on_dismiss)
        .child(dynamic(move || match app.saved_release() {
            Some(release) => saved_content(app, release, expanded).into_element(),
            None => software_content(app, expanded).into_element(),
        }))
}

/// Why only a computer installs GRKit `version` on GR IV Monochrome.
fn computer_body(installed: &str, version: &str) -> String {
    tr(
        "software.computer_body",
        &[("installed", installed), ("version", version)],
    )
}

/// The install guide of the site, for the computer.
fn site_link() -> AnyElement {
    text_link(tr("update.open_site", &[]), true, || {
        open(INSTALL_URL.to_owned())
    })
    .into_element()
}

/// GRKit with the version of an update, when it is known.
pub(crate) fn update_name(version: Option<String>) -> String {
    match version.filter(|version| !version.is_empty()) {
        Some(version) => format!("GRKit {version}"),
        None => "GRKit".to_owned(),
    }
}

pub(crate) fn open(url: String) {
    spawn(async move {
        let _ = open_url(&url).await;
    });
}

fn software_content(app: AppState, expanded: Signal<bool>) -> impl IntoElement {
    let package = app.package();
    let installed = package
        .as_ref()
        .map(|p| p.installed.clone())
        .unwrap_or_default();
    let firmware = package
        .as_ref()
        .map(|p| super::firmware_text(p.firmware.as_deref()))
        .unwrap_or_default();
    let model = format!("RICOH {}", app.model_name());
    let state = app.release_state();
    let refresh = move || app.refresh_update_info();
    let mut changes = app.module_changes();
    // The new modules of the version on offer, each with Add. Their own rows
    // show those that the person added.
    let new_modules = match &state {
        ReleaseState::Available(_) if pending_state(app).is_none() => app.new_modules(),
        _ => Vec::new(),
    };
    changes.retain(|(id, _, _)| new_modules.iter().all(|module| module.id != *id));
    let on_release = package
        .as_ref()
        .is_some_and(|p| p.available.as_deref() == Some(p.installed.as_str()));
    let blocked = app.module_draft_blocked();
    // A version the phone knows stays while it checks again or fails to.
    let checking = app.release_checking();
    let failed = app.release_problem().is_some();
    let failure_body = || match app.release_problem() {
        Some(ReleaseProblem::Network(failure)) => app.site_failure_body(failure),
        _ => app.site_failure_body(SiteFailure::NoAnswer),
    };
    let update_button = move || {
        button(
            tr("software.update", &[]),
            ButtonKind::Primary,
            ButtonSize::Medium,
            move || app.begin_update(UpdateKind::Install),
        )
        .enabled(!blocked)
        .into_element()
    };
    // An action below the page's content; `external` opens a page outside the app.
    let link_button = |title: String, external: bool, on_press: Box<dyn Fn()>| {
        text_link(title, external, on_press)
    };
    // The row: its version and line, a spinner, and the button at its end.
    // Under it: a caption, the check button and, below the info rows, a
    // link button.
    let card = |version: &String, subtitle: String| VersionCard {
        version: version.clone(),
        subtitle,
        ..VersionCard::default()
    };
    let card = match &state {
        // A check under way shows its spinner, not a line of its own (R5).
        ReleaseState::Available(version) => VersionCard {
            spinner: checking,
            pill: Some(update_button()),
            caption: failed.then(|| tr("software.check_failed", &[])),
            link: failed.then(|| link_button(tr("error.try_again", &[]), false, Box::new(refresh))),
            ..card(
                version,
                if installed.is_empty() {
                    model.clone()
                } else {
                    format!("{installed} → {version}")
                },
            )
        },
        // The release is the installed version: a change of the modules
        // never installs an older GRKit.
        ReleaseState::UpToDate if !changes.is_empty() && on_release => VersionCard {
            spinner: checking,
            pill: Some(update_button()),
            caption: Some(tr("software.module_note", &[])),
            ..card(
                &installed,
                tr(
                    "software.module_changes",
                    &[("count", &changes.len().to_string()), ("model", &model)],
                ),
            )
        },
        ReleaseState::UpToDate => VersionCard {
            caption: failed.then(failure_body),
            // Check for Updates, or Try Again after a failed check, as a
            // button across the page under the card: at the row's end it
            // took half the card and pushed the version onto more lines. It
            // spins while a check runs, so the line has no spinner.
            check: Some(
                button(
                    tr(
                        if failed {
                            "error.try_again"
                        } else {
                            "software.check"
                        },
                        &[],
                    ),
                    ButtonKind::Tinted,
                    ButtonSize::Large,
                    refresh,
                )
                .loading(checking)
                .into_element(),
            ),
            ..card(
                &installed,
                if checking {
                    model.clone()
                } else if failed {
                    tr("software.check_failed", &[])
                } else {
                    tr("software.latest_sub", &[("model", &model)])
                },
            )
        },
        // The first check: a bar holds the line's place (`update_card`).
        ReleaseState::Checking => card(&installed, String::new()),
        ReleaseState::Problem(problem) => match problem {
            ReleaseProblem::Network(failure) => VersionCard {
                pill: Some(
                    button(
                        tr("error.try_again", &[]),
                        ButtonKind::Primary,
                        ButtonSize::Medium,
                        refresh,
                    )
                    .into_element(),
                ),
                caption: Some(app.site_failure_body(*failure)),
                ..card(&installed, tr("software.check_failed", &[]))
            },
            ReleaseProblem::FirmwareTooOld { required } => VersionCard {
                caption: Some(tr(
                    "software.firmware_old_body",
                    &[("model", &model), ("firmware", required)],
                )),
                link: Some(link_button(
                    tr("software.firmware_how", &[]),
                    true,
                    Box::new(|| open(FIRMWARE_URL.to_owned())),
                )),
                ..card(&installed, tr("software.firmware_old", &[]))
            },
            ReleaseProblem::FirmwareTooNew => VersionCard {
                caption: Some(tr("software.firmware_new_body", &[("firmware", &firmware)])),
                ..card(&installed, tr("software.firmware_new", &[]))
            },
            ReleaseProblem::AppTooOld => VersionCard {
                caption: Some(tr("software.app_old_body", &[])),
                link: Some(link_button(
                    tr("app.store", &[]),
                    true,
                    Box::new(|| open(app_store_url())),
                )),
                ..card(&installed, tr("software.app_old", &[]))
            },
            ReleaseProblem::NeedsComputer { version } => VersionCard {
                caption: Some(computer_body(&installed, version)),
                link: Some(site_link()),
                ..card(&installed, tr("software.computer", &[]))
            },
        },
    };
    // The notes of the version on offer, or of the one installed.
    let notes = app.release_notes();
    let (items, notes_title) = match &state {
        ReleaseState::Available(version) => (
            items_since(&notes, &installed, version),
            tr("software.whats_new", &[]),
        ),
        ReleaseState::UpToDate => (
            items_of(&notes, &installed),
            tr("software.whats_new_here", &[]),
        ),
        _ => (Vec::new(), String::new()),
    };
    let items = match app.selected_model() {
        Some(model) => own_items_first(items, model),
        None => items,
    };
    let has_history = !history(&notes).is_empty();

    let mut info = vec![list_row(tr("connected.firmware", &[])).value(firmware)];
    if has_history {
        info.push(
            list_row(tr("software.history", &[])).page(move || app.push(Route::ReleaseHistory)),
        );
    }

    view().flex_1().bg(move || token("list-background")).child(
        crate::pages::page_scroll()
            .refresh(Some(crate::store::Surface::SoftwareUpdate))
            .flex_1()
            .child(
                view()
                    .gap(px(24.0))
                    .px_4()
                    .pt_4()
                    .pb(px(crate::ui::PAGE_FOOT))
                    .child(match pending_state(app) {
                        // An update on the camera: where it is and the one
                        // step the person takes next.
                        Some(pending) => pending_card(app, pending).into_element(),
                        None => view()
                            .gap_2()
                            .child(
                                app.update_notice()
                                    .map(|error| view().pb_4().child(error_notice(app, error))),
                            )
                            .child(update_card(
                                card.version,
                                card.subtitle,
                                card.spinner,
                                matches!(state, ReleaseState::Checking),
                                card.pill,
                            ))
                            .child(card.caption.map(list_note))
                            .child(card.check)
                            .into_element(),
                    })
                    .child(blocked.then(|| notice_card(tr("modules.film_alone", &[]))))
                    .child((!new_modules.is_empty()).then(|| new_modules_card(app, new_modules)))
                    .child((!changes.is_empty()).then(|| module_changes_card(app, changes)))
                    // Its own dynamic: "Show All" redraws the notes alone and
                    // keeps the scroll position.
                    .child((!items.is_empty()).then(|| {
                        view()
                            .gap_2()
                            .child(list_note(notes_title).role(AccessibilityRole::Header))
                            .child(dynamic(move || notes_card(items.clone(), expanded)))
                    }))
                    .child(list_section(info))
                    .child(card.link),
            ),
    )
}

/// Updates while no camera is connected: the GRKit on the saved camera and
/// the newest one for it, its notes, and what the camera had at its last
/// connect. Check for Updates asks the site again; Connect sends an update
/// from there. An update that the camera confirmed shows as one to install,
/// not as one to send.
fn saved_content(app: AppState, release: SavedRelease, expanded: Signal<bool>) -> impl IntoElement {
    let model = format!("RICOH {}", release.model.display_name());
    let checking = app.saved_checking();
    let connect = move || {
        button(
            tr("nearby.connect", &[]),
            ButtonKind::Primary,
            ButtonSize::Medium,
            move || app.connect_saved(),
        )
        .enabled(!app.camera_restarting())
        .into_element()
    };
    let check_button = |retry: bool| {
        button(
            tr(
                if retry {
                    "error.try_again"
                } else {
                    "software.check"
                },
                &[],
            ),
            ButtonKind::Tinted,
            ButtonSize::Large,
            move || app.check_saved_release(),
        )
        .loading(checking)
        .into_element()
    };
    let failed_line = tr("software.check_failed", &[]);
    let card = |version: &str, subtitle: String| VersionCard {
        version: version.to_owned(),
        subtitle,
        ..VersionCard::default()
    };
    let installed = release.installed.as_str();
    let latest = release.latest.clone().unwrap_or_default();
    let card = match release.check {
        // The first check: a bar holds the line's place (`update_card`).
        SavedCheck::Checking => card(installed, String::new()),
        SavedCheck::NeedsConnect => VersionCard {
            pill: Some(connect()),
            caption: Some(tr("software.saved_connect_note", &[])),
            ..card(installed, model.clone())
        },
        SavedCheck::Failed => VersionCard {
            check: Some(check_button(true)),
            ..card(installed, failed_line.clone())
        },
        SavedCheck::UpToDate => VersionCard {
            check: Some(check_button(release.stale)),
            ..card(
                installed,
                if checking {
                    model.clone()
                } else if release.stale {
                    failed_line.clone()
                } else {
                    tr("software.latest_sub", &[("model", &model)])
                },
            )
        },
        SavedCheck::NeedsComputer => VersionCard {
            caption: Some(computer_body(installed, &latest)),
            link: Some(site_link()),
            ..card(installed, tr("software.computer", &[]))
        },
        SavedCheck::Available(download) => {
            let (subtitle, spinner) = match download {
                SavedDownload::Ready => (tr("software.saved_ready", &[("model", &model)]), false),
                SavedDownload::Downloading(_) => {
                    (tr("software.saved_downloading", &[("model", &model)]), true)
                }
                SavedDownload::Waiting => (model.clone(), checking),
            };
            VersionCard {
                spinner,
                pill: Some(connect()),
                caption: release.stale.then(|| failed_line.clone()),
                link: release.stale.then(|| {
                    text_link(
                        tr("error.try_again", &[]),
                        false,
                        Box::new(move || app.check_saved_release()),
                    )
                }),
                ..card(&latest, subtitle)
            }
        }
    };
    let restart = app
        .update_restart_pending()
        .then(|| pending_state(app))
        .flatten();
    let link = card.link.filter(|_| restart.is_none());
    let card = match restart {
        Some(pending) => {
            let end = (pending != Pending::Restarting).then(connect);
            pending_row(app, pending, end).into_element()
        }
        None => view()
            .gap_2()
            .child(update_card(
                card.version,
                card.subtitle,
                card.spinner,
                matches!(release.check, SavedCheck::Checking),
                card.pill,
            ))
            .child(card.caption.map(list_note))
            .child(card.check)
            .into_element(),
    };
    // The notes of the version on offer, or of the one installed.
    let (items, notes_title) = match release.check {
        SavedCheck::Available(_) => (
            items_since(&release.notes, installed, &latest),
            tr("software.whats_new", &[]),
        ),
        SavedCheck::UpToDate => (
            items_of(&release.notes, installed),
            tr("software.whats_new_here", &[]),
        ),
        _ => (Vec::new(), String::new()),
    };
    let items = own_items_first(items, release.model);
    let mut info = vec![
        list_row(tr("software.on_camera", &[])).value(update_name(Some(release.installed.clone()))),
        list_row(tr("connected.firmware", &[]))
            .value(super::firmware_text(release.firmware.as_deref())),
    ];
    if !history(&release.notes).is_empty() {
        info.push(
            list_row(tr("software.history", &[])).page(move || app.push(Route::ReleaseHistory)),
        );
    }
    let info = list_section(info).footer(tr("software.last_seen_note", &[]));
    view().flex_1().bg(move || token("list-background")).child(
        crate::pages::page_scroll().flex_1().child(
            view()
                .gap(px(24.0))
                .px_4()
                .pt_4()
                .pb(px(crate::ui::PAGE_FOOT))
                .child(card)
                .child((!items.is_empty()).then(|| {
                    view()
                        .gap_2()
                        .child(list_note(notes_title).role(AccessibilityRole::Header))
                        .child(dynamic(move || notes_card(items.clone(), expanded)))
                }))
                .child(info)
                .child(link),
        ),
    )
}

/// The modules that came after the installed GRKit. An update keeps the
/// modules of the camera, so the person adds a new one here.
fn new_modules_card(app: AppState, modules: Vec<InstallableModule>) -> impl IntoElement {
    let draft = app.module_draft();
    let added = modules.iter().any(|module| draft.add.contains(&module.id));
    let section =
        super::modules::install_rows(app, modules).header(tr("software.new_modules", &[]));
    if added {
        section.footer(tr("software.new_modules_note", &[]))
    } else {
        section
    }
}

/// The other modules that this update adds and removes.
fn module_changes_card(app: AppState, changes: Vec<(String, String, bool)>) -> impl IntoElement {
    let rows = changes.into_iter().map(|(id, title, add)| {
        list_row(title)
            .leading(crate::pages::modules::module_tile(app, id, 32.0, !add))
            .trailing(
                text(tr(
                    if add {
                        "modules.add"
                    } else {
                        "modules.delete_short"
                    },
                    &[],
                ))
                .text_size(px(crate::ui::ty::BODY))
                .text_color(move || {
                    if add {
                        token("list-secondary")
                    } else {
                        token("destructive-text")
                    }
                }),
            )
    });
    list_section(rows).header(tr("software.modules", &[]))
}

/// The notes of one version, folded after [`FOLDED_ITEMS`] items until
/// "Show All". The items are plain English text.
fn notes_card(items: Vec<String>, expanded: Signal<bool>) -> impl IntoElement {
    let (shown, more) = if expanded.get() {
        (&items[..], false)
    } else {
        fold(&items, FOLDED_ITEMS)
    };
    text_card()
        .gap_3()
        .child(bullets(shown.to_vec()))
        .child(more.then(|| {
            view()
                .flex_row()
                .child(text_link(tr("software.show_all", &[]), false, move || {
                    expanded.set(true)
                }))
        }))
}

/// A card of words, as wide as a list section.
fn text_card() -> View {
    view()
        .p_4()
        .rounded(px(SECTION_RADIUS))
        .bg(move || token("list-card"))
}

fn bullets(items: Vec<String>) -> impl IntoElement {
    view().gap_2().children(items.into_iter().map(|item| {
        view()
            .flex_row()
            .gap_2()
            .child(
                text("•")
                    .text_size(px(crate::ui::ty::SUBHEADLINE))
                    .line_height(px(22.0))
                    .text_color(move || token("list-secondary")),
            )
            .child(
                text(item)
                    .flex_1()
                    .text_size(px(crate::ui::ty::SUBHEADLINE))
                    .line_height(px(22.0)),
            )
    }))
}

/// Update History (push): the notes of every version in the release index,
/// newest first, and a link to every release on GitHub.
pub fn release_history_page(app: AppState, on_dismiss: impl Fn() + 'static) -> impl IntoElement {
    crate::ui::app_page()
        .page_title(move || tr("software.history", &[]), false)
        .on_dismiss(on_dismiss)
        .child(dynamic(move || {
            let versions = history(&app.release_notes());
            view().flex_1().bg(move || token("list-background")).child(
                crate::pages::page_scroll().flex_1().child(
                    view()
                        .gap_4()
                        .px_4()
                        .pt_4()
                        .pb(px(crate::ui::PAGE_FOOT))
                        .children(versions.into_iter().map(|section| {
                            text_card()
                                .gap_3()
                                .child(
                                    text(format!("GRKit {}", section.version))
                                        .text_size(px(crate::ui::ty::HEADLINE))
                                        .font_weight(FontWeight::SEMIBOLD),
                                )
                                .child(bullets(section.items))
                        }))
                        .child(text_link(tr("software.history_github", &[]), true, || {
                            open(RELEASES_URL.to_owned())
                        })),
                ),
            )
        }))
}

/// The GRKit on the camera, or the version on offer, in one row: the
/// update mark, the version and its line, and the page's main button at its
/// end.
/// While the first check runs (`reading`), a bar holds the line's place.
/// The card of the version installed or on offer, and what shows under it.
#[derive(Default)]
struct VersionCard {
    /// The version in the row's title.
    version: String,
    /// The line under the title.
    subtitle: String,
    /// A check under way spins at the end of the line.
    spinner: bool,
    /// The button at the row's end.
    pill: Option<AnyElement>,
    /// The words under the card.
    caption: Option<String>,
    /// Check for Updates or Try Again, across the page under the card.
    check: Option<AnyElement>,
    /// An action below the info rows.
    link: Option<AnyElement>,
}

fn update_card(
    version: String,
    subtitle: String,
    spinner: bool,
    reading: bool,
    action: Option<AnyElement>,
) -> impl IntoElement {
    let title = if version.is_empty() {
        "GRKit".to_owned()
    } else {
        format!("GRKit {version}")
    };
    let line = if reading {
        view()
            .h(px(18.0))
            .justify_center()
            .label(tr("loading.reading", &[]))
            .accessibility_state(crate::ui::busy_state(true))
            .child(crate::ui::skeleton_bar(LINE_BAR, 10.0))
            .into_element()
    } else {
        version_line(subtitle, spinner, false)
    };
    version_row(title, line, action)
}

/// The width of the bar in place of the line under the version: about the
/// length of its words.
const LINE_BAR: f32 = 140.0;

/// The row of the version card: the update mark, the title and its line,
/// and what ends the row.
fn version_row(title: String, line: AnyElement, end: Option<AnyElement>) -> View {
    view()
        .flex_row()
        .items_center()
        .gap(px(12.0))
        .px_4()
        .py(px(14.0))
        .rounded(px(SECTION_RADIUS))
        .bg(move || token("list-card"))
        .child(icon_tile(glyph::DOWNLOAD, 52.0, TileTone::Camera))
        .child(
            view()
                .flex_1()
                .gap(px(2.0))
                .child(
                    text(title)
                        .text_size(px(crate::ui::ty::HEADLINE))
                        .font_weight(FontWeight::SEMIBOLD)
                        .role(AccessibilityRole::Header),
                )
                .child(line),
        )
        .child(end)
}

/// The line under the version: a spinner while something runs, in the
/// tint when the person has a step to take.
fn version_line(subtitle: String, spinner: bool, tint: bool) -> AnyElement {
    view()
        .flex_row()
        .items_center()
        .gap(px(6.0))
        .child(spinner.then(|| quiet_spinner(12.0)))
        .child(
            text(subtitle)
                .flex_shrink(1.0)
                .text_size(px(crate::ui::ty::FOOTNOTE))
                .text_color(move || {
                    if tint {
                        token("tint")
                    } else {
                        token("list-secondary")
                    }
                }),
        )
        .into_element()
}

/// Where an update on the camera is, after its send.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Pending {
    /// It waits for its confirmation on the camera.
    Waiting,
    /// Confirmed: the next start of the camera installs it.
    Ready,
    /// The phone is turning the camera off and on.
    Restarting,
    /// The phone could not restart the camera: the person does.
    Manual,
}

fn pending_state(app: AppState) -> Option<Pending> {
    use crate::domain::{JournalState, UpdatePhase};
    match app.flow_phase() {
        UpdatePhase::Restarting { .. } => return Some(Pending::Restarting),
        UpdatePhase::ManualRestart { .. } => return Some(Pending::Manual),
        UpdatePhase::WaitingConfirm { .. } => return Some(Pending::Waiting),
        UpdatePhase::Confirmed { .. } | UpdatePhase::Restart { .. } => {
            return Some(Pending::Ready);
        }
        // The send has its own sheet.
        UpdatePhase::Downloading { .. } | UpdatePhase::Sending { .. } => return None,
        _ => {}
    }
    match app.camera_journal() {
        Some(JournalState::Waiting) => Some(Pending::Waiting),
        Some(JournalState::Confirmed) => Some(Pending::Ready),
        _ => None,
    }
}

/// The title and the line of an update on the camera: where it is.
fn pending_words(app: AppState, pending: Pending) -> (String, String) {
    let title = tr(
        if pending == Pending::Waiting {
            "cam.update_waiting"
        } else {
            "cam.update_ready"
        },
        &[("name", &update_name(app.pending_version()))],
    );
    let subtitle = match pending {
        Pending::Waiting => tr("cam.update_waiting_sub", &[]),
        Pending::Ready => tr("cam.update_ready_sub", &[]),
        Pending::Restarting => tr("restart.running_title", &[]),
        // The row names no button: Reconnect is in the sheet that it opens.
        Pending::Manual => tr("cam.update_manual_sub", &[]),
    };
    (title, subtitle)
}

/// The version card's row of an update on the camera, in the tint when the
/// person has a step to take.
fn pending_row(app: AppState, pending: Pending, end: Option<AnyElement>) -> View {
    let (title, subtitle) = pending_words(app, pending);
    let restarting = pending == Pending::Restarting;
    version_row(title, version_line(subtitle, restarting, !restarting), end)
}

/// The update on the connected camera. The sheet has its steps and buttons,
/// so the row opens it.
fn pending_card(app: AppState, pending: Pending) -> impl IntoElement {
    let (title, subtitle) = pending_words(app, pending);
    let label = format!("{title}, {subtitle}");
    pending_row(app, pending, Some(crate::ui::chevron().into_element()))
        .role(AccessibilityRole::Button)
        .label(label)
        .on_press(move || app.open_pending_update())
        .active(|s| s.opacity(0.72))
}

/// Why the last update stopped after its send.
fn error_notice(app: AppState, error: crate::domain::UpdateError) -> impl IntoElement {
    let (title, body) = super::sheets::update_error_copy(app, &error);
    notice_card(title).subtitle(body)
}
