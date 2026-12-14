//! Prepare the update package, stage it on the camera and resolve uncertain sends.
use super::*;
use crate::camera_api::DownloadError;
use crate::domain::card_shortfall;
use std::time::Duration;

impl AppState {
    /// The package for `intent`: the one assembled for a send that did not
    /// finish, else a new download. `None` after a cancel.
    async fn package_for(
        self,
        intent: &UpdateIntent,
        before: &crate::domain::PackageResponse,
    ) -> Result<Option<Vec<u8>>, UpdateError> {
        // A package holds the modules of this update as well as its version.
        let mut before = before.clone();
        if !intent.modules.is_empty() {
            before.modules = Some(serde_json::json!(intent.modules));
        }
        let before = &before;
        if let Some(body) = self.update.staged.with(|staged| {
            staged
                .as_ref()
                .filter(|staged| {
                    staged.camera_id == intent.camera_id
                        && staged.target == intent.target
                        && staged.before == *before
                })
                .map(|staged| staged.body.clone())
        }) {
            return Ok(Some(body));
        }
        let release = self
            .offered_release()
            .ok_or_else(|| UpdateError::Download(self.site_failure_body(SiteFailure::NoAnswer)))?;
        if release.version != intent.target {
            return Err(UpdateError::Download(crate::strings::tr(
                "error.release_changed_body",
                &[],
            )));
        }
        let kind = intent.kind;
        let cancelled = async {
            while !self.update_cancelling() {
                timer(Duration::from_millis(100)).await;
            }
        };
        let progress = move |progress: f32| {
            self.update
                .phase
                .set(UpdatePhase::Downloading { progress, kind });
        };
        match futures_util::future::select(
            release.package.download(before, Box::new(progress)),
            Box::pin(cancelled),
        )
        .await
        {
            futures_util::future::Either::Left((result, _)) => {
                let body = result.map_err(|error| {
                    app_warn!("Release download failed: {error}");
                    match error {
                        DownloadError::Network(error) => {
                            UpdateError::Download(self.site_failure_body(error.failure()))
                        }
                        DownloadError::ModuleNotKept(id) => UpdateError::ModuleNotKept(id),
                        DownloadError::Package(_) => UpdateError::PackageInvalid,
                    }
                })?;
                self.update.staged.with(|staged| {
                    *staged = Some(StagedPackage {
                        camera_id: intent.camera_id.clone(),
                        target: intent.target.clone(),
                        before: before.clone(),
                        body: body.clone(),
                    })
                });
                Ok(Some(body))
            }
            futures_util::future::Either::Right(_) => Ok(None),
        }
    }

    pub(super) async fn prepare_and_stage(self, intent: &UpdateIntent) -> Result<(), UpdateError> {
        let api = self.api();
        let state = api.update_snapshot().await?;
        // The start of the camera that these reads saw: the request names
        // it, so the camera refuses the request after a restart.
        let boot_id = api.boot_id().await?;
        if state.state != JournalState::None {
            return Err(UpdateError::Service(crate::strings::tr(
                "service.error.pending_body",
                &[],
            )));
        }
        let before = state.package.clone();
        if before.version.as_deref() != Some(&intent.baseline) {
            return Err(UpdateError::Service(crate::strings::tr(
                "error.camera_changed_body",
                &[],
            )));
        }
        let Some(body) = self.package_for(intent, &before).await? else {
            self.dismiss_error();
            return Ok(());
        };
        if self.update_cancelling() {
            self.dismiss_error();
            return Ok(());
        }
        self.update.phase.set(UpdatePhase::Sending {
            progress: -1.0,
            kind: intent.kind,
        });
        // Room on the card, before the send rather than after it.
        if let Some(bytes_needed) = card_shortfall(body.len() as u64, api.free_bytes().await) {
            return Err(UpdateError::CardFull { bytes_needed });
        }
        // Recheck after downloading. Do not overwrite changes made by another client.
        let fresh = api.update_snapshot().await?;
        if fresh.package != before || fresh.state != JournalState::None {
            return Err(UpdateError::Service(crate::strings::tr(
                "error.camera_changed_body",
                &[],
            )));
        }
        if self.update_cancelling() {
            self.dismiss_error();
            return Ok(());
        }
        self.records().save_intent(intent)?;
        // Do not abort an in-flight PUT: cancellation must run after it settles.
        let staged = api.stage_update(body, &boot_id).await;
        if self.update_cancelling() {
            // A request can wait even when its answer did not arrive; a
            // cancel without one changes nothing. The record stays until the
            // camera says that nothing waits, as a later connect resumes it.
            let cancelled = self.cancel_staged().await.is_ok()
                || api
                    .update_snapshot()
                    .await
                    .is_ok_and(|s| s.state == JournalState::None);
            if !cancelled {
                return Err(UpdateError::ConnectionLost);
            }
            self.records().clear_intent();
            self.dismiss_error();
            return Ok(());
        }
        match staged {
            Ok(()) => Ok(()),
            Err(error) => {
                // Only a fresh camera response can resolve an uncertain mutation.
                if api
                    .update_snapshot()
                    .await
                    .is_ok_and(|s| s.state == JournalState::None)
                {
                    self.records().clear_intent();
                }
                Err(error)
            }
        }
    }

    /// Cancel the update that waits on the camera.
    pub(super) async fn cancel_staged(self) -> Result<(), UpdateError> {
        let api = self.api();
        let boot_id = api.boot_id().await?;
        api.cancel_update(&boot_id).await
    }
}
