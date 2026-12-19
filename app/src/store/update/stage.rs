//! Prepare the update package, stage it on the camera and resolve uncertain sends.
use super::*;
use crate::camera_api::DownloadError;
use crate::domain::card_shortfall;
use std::time::Duration;

/// How many times a request of the send asks again while another request
/// holds the card. A GRKit before 1.8.0 holds it through each photo answer
/// and through its first read of the update resource, each for some
/// seconds; the camera answers after 3 s of waiting, so this is up to
/// about 2 minutes.
const CARD_TRIES: u32 = 24;
/// The pause before a request asks again.
const CARD_PAUSE: Duration = Duration::from_secs(2);
/// How many times a read of the send asks again when no answer comes in
/// time: the first read of the update resource reads every package file.
const READ_TRIES: u32 = 3;

impl AppState {
    /// The answer of `request`, which asks again while the card is busy
    /// (`CARD_TRIES`). A busy answer means that the request did not start,
    /// so it is safe for a write too. With `read`, it also asks again when
    /// no answer came (`READ_TRIES`); a write does not, as it may have run.
    async fn when_card_free<T, F>(
        self,
        name: &str,
        read: bool,
        request: impl Fn() -> F,
    ) -> Result<T, UpdateError>
    where
        F: std::future::Future<Output = Result<T, UpdateError>>,
    {
        let (mut busy, mut lost) = (0, 0);
        loop {
            let result = request().await;
            match &result {
                Err(UpdateError::CardBusy) if busy + 1 < CARD_TRIES => busy += 1,
                Err(UpdateError::ConnectionLost) if read && lost + 1 < READ_TRIES => lost += 1,
                _ => return result,
            }
            if self.update_cancelling() {
                return result;
            }
            app_info!("update: {name} asks again (card busy {busy}, no answer {lost})");
            timer(CARD_PAUSE).await;
        }
    }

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
        app_info!("update: start {} -> {}", intent.baseline, intent.target);
        // No photo read loads the card during the send; one under way ends
        // first.
        let reads = self.camera_reads();
        let _no_photo_reads = reads.lock().await;
        let state = self
            .when_card_free("the update resource", true, || api.update_snapshot())
            .await?;
        // The start of the camera that these reads saw: the request names
        // it, so the camera refuses the request after a restart.
        let boot_id = self
            .when_card_free("the camera start", true, || api.boot_id())
            .await?;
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
        let fresh = self
            .when_card_free("the update resource", true, || api.update_snapshot())
            .await?;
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
        app_info!("update: send {} bytes", body.len());
        // Do not abort an in-flight PUT: cancellation must run after it settles.
        let staged = self
            .when_card_free("the send", false, || {
                api.stage_update(body.clone(), &boot_id)
            })
            .await;
        app_info!("update: send ended: {staged:?}");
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
                // Only a fresh camera response can resolve an uncertain
                // mutation. A camera that got the whole request goes on
                // with it after the connection ended, and holds the card
                // until it is done: wait for its answer.
                let after = self
                    .when_card_free("the update resource", true, || api.update_snapshot())
                    .await;
                app_info!(
                    "update: after the send: {:?}",
                    after.as_ref().map(|s| s.state)
                );
                match after {
                    Ok(s) if s.state == JournalState::None => {
                        self.records().clear_intent();
                        Err(error)
                    }
                    // The request waits on the camera: the send did its work.
                    Ok(_) if error == UpdateError::ConnectionLost => Ok(()),
                    _ => Err(error),
                }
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
