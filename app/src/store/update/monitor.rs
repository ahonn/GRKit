//! Apply update decisions to the current camera session and the visible UI.
use super::restart::RestartOutcome;
use super::*;
use crate::domain::{
    CameraModel,
    link_health::DownReason,
    observe_update,
    update_monitor::{Recovery, Transition, UpdateMonitor},
};
use nsh_core::time::now;
use std::time::Duration;

impl AppState {
    pub(super) async fn monitor_update(self, mut intent: UpdateIntent) {
        let api = self.api();
        if self.records().intent().is_none() {
            return;
        }
        // The time limit counts from the last answer of the camera that
        // waits for the confirmation, or from the person's last step, so an
        // update that waits for the person never runs out.
        let mut started = now();
        let mut monitor = UpdateMonitor::default();
        loop {
            if self.update_cancelling() {
                match self.cancel_staged().await {
                    Ok(()) => {
                        self.records().clear_intent();
                        self.update.journal.set(None);
                        self.dismiss_error();
                        self.refresh_camera_package().await;
                    }
                    Err(error) => self.fail_update(error),
                }
                return;
            }
            if self.update.restart_request.get() {
                self.update.restart_request.set(false);
                if self.restart_camera(&intent).await == RestartOutcome::InstallFailed {
                    self.sheet.set(Some(Sheet::InstallFailed));
                    return;
                }
            }
            if self.update.reconnect.get() {
                self.update.reconnect.set(false);
                self.update.phase.set(UpdatePhase::Restarting {
                    kind: intent.kind,
                    step: RestartStep::Reconnecting,
                });
                match self.rejoin_for_update(&intent, false).await {
                    RestartOutcome::Connected => {}
                    RestartOutcome::InstallFailed => {
                        self.sheet.set(Some(Sheet::InstallFailed));
                        return;
                    }
                    RestartOutcome::Pending => {
                        timer(Duration::from_secs(1)).await;
                        continue;
                    }
                }
            }
            // The camera tab's connect owns the sheet until it ends. The
            // journal of another camera, which the person may connect to
            // during a restart by hand, is not this update's.
            let other_camera = self.session_camera().as_ref() != Some(&intent.camera_id);
            if other_camera
                || self.flow_phase().restarting()
                    && (!self.camera_online() || self.connect_in_flight())
            {
                timer(Duration::from_millis(500)).await;
                continue;
            }
            // An answer from a session that ended during the read may be
            // another camera's.
            let Some(read) = self.within_session(api.update_snapshot()).await else {
                continue;
            };
            let read = match read {
                Ok(state) => {
                    self.note_journal(state.state);
                    let version = state.package.version.unwrap_or_default();
                    let observation = observe_update(
                        state.state,
                        &version,
                        state.package.modules.as_ref(),
                        &intent,
                    );
                    match monitor.observed(observation, &mut intent, &self.flow_phase()) {
                        Some(transition) => Read::Decided(transition, version),
                        None => Read::Unread,
                    }
                }
                Err(_) => Read::Failed,
            };
            // The reconnect that the person started ends at the first answer
            // that decides: a later restart shows as one. An update that ends
            // keeps it until the sheet shows the end.
            let retried = self.update.retry.get();
            if let Read::Decided(transition, _) = &read
                && !matches!(transition, Transition::Cancelled | Transition::NotInstalled)
            {
                self.update.retry.set(false);
            }
            match read {
                Read::Decided(transition, version) => match transition {
                    Transition::WaitForConfirmation => {
                        started = now();
                        // A camera that waits for its confirmation is
                        // not restarted for it.
                        self.update.restart_request.set(false);
                        self.update
                            .phase
                            .set(UpdatePhase::WaitingConfirm { kind: intent.kind });
                    }
                    Transition::Restart {
                        persist_confirmation,
                        prompt,
                    } => {
                        if persist_confirmation {
                            let _ = self.records().save_intent(&intent);
                        }
                        if prompt {
                            self.update
                                .phase
                                .set(UpdatePhase::Restart { kind: intent.kind });
                        }
                    }
                    Transition::Installed => {
                        self.update_installed(&intent, &version).await;
                        return;
                    }
                    outcome @ (Transition::Cancelled | Transition::NotInstalled) => {
                        self.records().clear_intent();
                        self.update.journal.set(None);
                        self.refresh_camera_package().await;
                        if outcome == Transition::NotInstalled {
                            // The camera confirmed the update and started
                            // again on the version it had: the install
                            // did not run.
                            self.fail_update(UpdateError::NotInstalled { version });
                            return;
                        }
                        // The update left the camera without an
                        // install, as when another phone cancelled it: the
                        // pages show the camera as it is. After a send that
                        // stopped, the sheet that still shows its error
                        // says that nothing waits on the camera, as does a
                        // reconnect that the person started from it.
                        if self.update.shown.get()
                            && (retried
                                || matches!(self.update.phase.get(), UpdatePhase::Failed(_)))
                        {
                            let version = if version.is_empty() {
                                intent.baseline.clone()
                            } else {
                                version
                            };
                            self.fail_update(UpdateError::NotSent { version });
                            return;
                        }
                        self.update.phase.set(UpdatePhase::Idle);
                        self.sheet.set(None);
                        self.update.shown.set(false);
                        return;
                    }
                },
                // The service answers, so the link is up: only the props can
                // tell sooner than the card that the new version runs.
                Read::Unread => {
                    if self.camera_runs(&intent.target).await {
                        app_info!("update: the card does not tell; the props name the new version");
                        self.update_installed(&intent, &intent.target).await;
                        return;
                    }
                }
                Read::Failed => {
                    if monitor.read_failed(&intent) && self.camera_runs(&intent.target).await {
                        app_info!("update: no update resource; the props name the new version");
                        self.update_installed(&intent, &intent.target).await;
                        return;
                    }
                    match monitor.recovery(&self.flow_phase(), self.camera_online()) {
                        Recovery::ConnectionLost => {
                            self.fail_update(UpdateError::ConnectionLost);
                            return;
                        }
                        Recovery::WaitForReconnect => {
                            self.update
                                .phase
                                .set(UpdatePhase::ManualRestart { kind: intent.kind });
                            self.health_step(|h| h.down(DownReason::RecoveryExhausted));
                        }
                        Recovery::Retry => {}
                    }
                }
            }
            // Leave the intent for a later reconnect; never infer success or
            // delete on timeout. A restart the person runs may take longer.
            if self.flow_phase().waits_for_person() {
                started = now();
            } else if now().duration_since(started) > Duration::from_secs(600) {
                self.fail_update(UpdateError::ConnectionLost);
                return;
            }
            timer(Duration::from_secs(1)).await;
        }
    }

    /// Whether the props of the camera name GRKit `version`. The props need
    /// neither the update resource nor GRKit's answer.
    async fn camera_runs(self, version: &str) -> bool {
        let model = self
            .status
            .get()
            .map(|s| s.camera.model)
            .unwrap_or(CameraModel::Gr3);
        matches!(
            self.within_session(self.api().read_package(model)).await,
            Some(Ok((_, package))) if package.installed == version
        )
    }

    /// The camera runs the update of `intent`, at `version` as it reports
    /// it: the update ends, and the sheet or a notice says so.
    async fn update_installed(self, intent: &UpdateIntent, version: &str) {
        self.refresh_camera_package().await;
        let version = if intent.target.is_empty() {
            version.to_owned()
        } else {
            intent.target.clone()
        };
        self.update.phase.set(UpdatePhase::Installed {
            kind: intent.kind,
            version: version.clone(),
        });
        self.update.journal.set(None);
        self.update.staged.with(|staged| *staged = None);
        self.records().clear_intent();
        if !intent.modules.is_empty() {
            self.clear_module_draft();
        }
        self.records()
            .save_seen_version(&intent.camera_id, &version);
        if self.update.shown.get() {
            haptic(Haptic::Notification(HapticNotification::Success));
            self.sheet.set(Some(Sheet::Installed {
                version,
                previous: intent.baseline.clone(),
            }));
        } else {
            // Updates reads the new version; a toast says it once,
            // and the flow is idle.
            self.review_after_update(&intent.baseline, &version);
            self.notify(Notice::Updated { version });
            self.update.phase.set(UpdatePhase::Idle);
        }
    }
}

/// What one read of the update resource gives.
enum Read {
    Decided(Transition, String),
    /// The card does not tell the version yet.
    Unread,
    Failed,
}
