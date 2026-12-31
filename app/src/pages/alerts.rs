//! What the store tells the person, worded here: the alerts
//! (`store::Alert`), the notices at the bottom of the screen
//! (`store::Notice`), the modal of a task (`store::HudTask`), and the
//! question before an update stops.

use nsh_base::alert_dialog;
use nsh_core::prelude::*;

use crate::domain::{LookError, SiteFailure, recipes::RecipeError, share::ShareError};
use crate::store::{Alert, AlertRequest, AppState, HudState, HudTask, Notice, SUPPORT_EMAIL, Tab};
use crate::strings::tr;

/// Show each alert and notice that the store asks for, for as long as the
/// app runs. Alerts that come while one shows wait for none: each has its
/// dialog.
pub fn present_alerts(app: AppState, toasts: crate::ui::Toasts) {
    spawn(async move {
        while let Some(request) = app.next_alert().await {
            spawn(present(app, request));
        }
    });
    spawn(async move {
        while let Some(notice) = app.next_notice().await {
            show_notice(app, toasts, notice);
        }
    });
}

async fn present(app: AppState, request: AlertRequest) {
    let AlertRequest { alert, closed } = request;
    let (title, body, ok) = words(app, &alert);
    let mut dialog = alert_dialog().title(title).description(body);
    dialog = match alert {
        Alert::ManualRestart => dialog.action("ok", ok),
        // A question: its action confirms.
        Alert::ShareRights => dialog
            .cancel("cancel", tr("looks.cancel", &[]))
            .action("ok", ok),
        _ => dialog.cancel("ok", ok),
    };
    let answer = dialog.show().await;
    let chose = matches!(answer, Ok(a) if a.action.as_deref() == Some("ok"));
    if let Some(closed) = closed {
        let _ = closed.send(chose);
    }
}

/// The title, the body and the button of an alert.
fn words(app: AppState, alert: &Alert) -> (String, String, String) {
    match alert {
        Alert::Look(error) => {
            let (title, body) = error.keys();
            let limits = app.looks_snapshot();
            let max = match error {
                LookError::NoRoom => limits.map(|s| s.max_loaded),
                LookError::CardFull => limits.map(|s| s.max_listed),
                _ => None,
            }
            .unwrap_or_default()
            .to_string();
            // The body says what to do; the detail is for the log only.
            if let LookError::Service(detail) = error {
                app_warn!("Film Look change failed: {detail}");
            }
            (
                tr(title, &[]),
                tr(body, &[("max", &max)]),
                tr("looks.ok", &[]),
            )
        }
        Alert::Module(error) => {
            let (title, body) = error.keys();
            if let Some(detail) = error.detail() {
                app_warn!("Module change failed: {detail}");
            }
            (tr(title, &[]), tr(body, &[]), tr("looks.ok", &[]))
        }
        Alert::Recipe(error) => {
            let (title, body) = error.keys();
            let limits = app.recipes_snapshot();
            let max = match error {
                RecipeError::MenuFull => limits.map(|s| s.max_on),
                RecipeError::CardFull => limits.map(|s| s.max_listed),
                _ => None,
            }
            .unwrap_or_default()
            .to_string();
            let detail = match error {
                RecipeError::Service(error) => error.detail(),
                RecipeError::Look(LookError::Service(detail)) => Some(detail.clone()),
                _ => None,
            };
            if let Some(detail) = detail {
                app_warn!("Recipe change failed: {detail}");
            }
            (
                tr(title, &[]),
                tr(body, &[("max", &max)]),
                tr("looks.ok", &[]),
            )
        }
        Alert::Setting(error) => {
            let (_, body) = error.keys();
            if let Some(detail) = error.detail() {
                app_warn!("Setting change failed: {detail}");
            }
            (
                tr("grkit.save_failed", &[]),
                tr(body, &[]),
                tr("looks.ok", &[]),
            )
        }
        Alert::Share(error) => {
            let (title, body) = error.keys();
            let body = if *error == ShareError::Offline {
                app.site_failure_body(SiteFailure::NoAnswer)
            } else {
                tr(body, &[])
            };
            (tr(title, &[]), body, tr("looks.ok", &[]))
        }
        Alert::ShareRights => (
            tr("share.rights_title", &[]),
            tr("share.rights_body", &[]),
            tr("share.button", &[]),
        ),
        Alert::PhotoUnreadable => (
            tr("looks.photo_unreadable_title", &[]),
            tr("service.error.lost_body", &[]),
            tr("looks.ok", &[]),
        ),
        Alert::LogsExportFailed => (
            tr("diag.export_failed_title", &[]),
            tr("diag.export_failed_body", &[]),
            tr("looks.ok", &[]),
        ),
        // The pages offer Connect Camera, not the update's Reconnect.
        Alert::ManualRestart => (
            tr("restart.title", &[]),
            tr(
                "restart.manual_connect_body",
                &[("connect", &tr("looks.connect", &[]))],
            ),
            tr("looks.ok", &[]),
        ),
    }
}

/// Show a notice, with Undo after a recipe applied.
fn show_notice(app: AppState, toasts: crate::ui::Toasts, notice: Notice) {
    let list = |names: &[String], separator: &str| names.join(&tr(separator, &[]));
    let text = match &notice {
        Notice::ChangeLost => tr("looks.lost_toast", &[]),
        Notice::LookApplied { name } => tr("looks.applied", &[("name", name)]),
        Notice::RecipeApplied { name, skipped } => {
            let message = if skipped.is_empty() {
                tr("looks.applied", &[("name", name)])
            } else {
                tr(
                    "recipes.applied_partial",
                    &[
                        ("name", name),
                        ("modules", &list(skipped, "recipes.list_separator")),
                    ],
                )
            };
            toasts.show_action(message, tr("recipes.undo", &[]), move || app.undo_recipe());
            return;
        }
        Notice::RecipeUndoing => tr("recipes.undoing", &[]),
        Notice::RecipeUndone => tr("recipes.undone", &[]),
        Notice::RecipeAdded { name, restart } | Notice::ShareAdded { name, restart }
            if *restart =>
        {
            // The Look it added works after a restart: the toast offers it.
            toasts.show_action(
                tr("share.added_restart", &[("name", name)]),
                tr("looks.restart_confirm", &[]),
                move || crate::pages::looks::confirm_restart(app),
            );
            return;
        }
        Notice::RecipeAdded { name, .. } => tr("recipes.added", &[("name", name)]),
        Notice::ShareAdded { name, .. } => tr("share.added", &[("name", name)]),
        Notice::LinkCopied => tr("share.copied", &[]),
        Notice::EmailCopied => tr("settings.email_copied", &[("email", SUPPORT_EMAIL)]),
        Notice::PhoneSaved { name, new } => tr(
            if *new {
                "phone.saved"
            } else {
                "phone.already_saved"
            },
            &[("name", name)],
        ),
        Notice::PhoneSaveFailed => tr("phone.save_failed", &[]),
        Notice::PhoneDeleteFailed => tr("phone.delete_failed", &[]),
        Notice::PhoneNameInvalid => tr("phone.name_invalid", &[]),
        Notice::FeatureOff(tab) => tr(
            if *tab == Tab::Recipes {
                "modules.recipes_off"
            } else {
                "modules.looks_off"
            },
            &[],
        ),
        Notice::FirmwareWrong(firmware) => tr(firmware.wrong_key(), &[]),
        Notice::UnlockFailed { names } => tr(
            "looks.unlock_failed",
            &[("names", &list(names, "looks.use_separator"))],
        ),
        Notice::PictureFailed => tr("grkit.picture_failed", &[]),
        Notice::PictureFormat => tr("grkit.picture_format", &[]),
        Notice::Restarting => tr("restart.running_title", &[]),
        Notice::Updated { version } => tr("update.updated_toast", &[("version", version)]),
    };
    toasts.show(text);
}

/// The modal of the task that holds the app, worded.
pub fn hud_words(hud: HudState) -> crate::ui::Hud {
    let title = match &hud.task {
        HudTask::PreparingShare => tr("share.preparing", &[]),
        HudTask::OpeningShare => tr("share.opening", &[]),
        HudTask::ReadingPhoto => tr("looks.photo_reading", &[]),
        HudTask::Importing { name } => tr("looks.import_progress_title", &[("name", name)]),
    };
    crate::ui::Hud {
        title,
        progress: hud.progress,
        cancel: hud.cancel.map(|cancel| (tr("looks.cancel", &[]), cancel)),
    }
}

/// Ask before an update stops: the cancel button and a swipe down.
pub fn ask_cancel_update(app: AppState) {
    if app.update_cancelling() {
        return;
    }
    spawn(async move {
        let answer = alert_dialog()
            .title(tr("update.cancel_title", &[]))
            .description(tr("update.cancel_body", &[]))
            .cancel("keep", tr("update.cancel_keep", &[]))
            .destructive("cancel", tr("update.cancel", &[]))
            .show()
            .await;
        if answer.ok().and_then(|a| a.action).as_deref() == Some("cancel") {
            app.cancel_update();
        }
    });
}
