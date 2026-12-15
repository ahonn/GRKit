//! Power cycle and rejoin. The caller owns presentation of a failed install.
use super::*;
use crate::domain::{CameraModel, LinkError, link_health::DownReason};
use nsh_core::time::now;
use std::time::Duration;

#[derive(PartialEq, Eq)]
pub(super) enum RestartOutcome {
    Connected,
    Pending,
    InstallFailed,
}

/// How long the phone waits for a camera it turned off to advertise again
/// before it asks the person to restart the camera.
const STANDBY_WAIT: Duration = Duration::from_secs(15);
/// How long the service of a camera that has just installed an update may
/// take to start, past the connect's own wait.
const FIRST_START_WAIT: Duration = Duration::from_secs(30);

impl AppState {
    /// Restart the camera so it reads changed Look files: off and on as an
    /// update's restart does, then the usual connect. Without a camera in
    /// standby, the person restarts it. Not while an update runs: its
    /// connect would not run, and the camera would stay off.
    pub fn restart_camera_now(self) {
        if !self.camera_online() || self.camera_restarting.get() || self.update_running() {
            return;
        }
        let Some(camera) = self.remembered() else {
            return;
        };
        let id = camera.peripheral_id;
        self.camera_restarting.set(true);
        self.notify(Notice::Restarting);
        self.spawn_task(async move {
            if self.turn_off_to_standby(&id, || {}).await {
                self.camera_restarting.set(false);
                self.connect_camera(&id);
                return;
            }
            app_info!("look restart: no standby camera; manual restart");
            self.ask(Alert::ManualRestart).await;
            self.camera_restarting.set(false);
            // The phone turned the camera off, not the person: silent
            // connects may find it again.
            self.connect.auto_suppressed.set(false);
        });
    }

    /// Turn the camera `id` off (`turn_camera_off`), run `off`, and wait for
    /// it to advertise in standby, from where a Bluetooth wake turns it on.
    /// Whether it did within `STANDBY_WAIT`. A frame that says the camera
    /// is on, as after a power-off that did not happen, is not standby.
    async fn turn_off_to_standby(self, id: &PeripheralId, off: impl FnOnce()) -> bool {
        let off_at = now_ms();
        self.turn_camera_off(id).await;
        off();
        let started = now();
        while now().duration_since(started) < STANDBY_WAIT {
            timer(Duration::from_millis(500)).await;
            let heard = self.connect.nearby_watch.with(|w| {
                let window = now_ms().saturating_sub(off_at);
                w.borrow().standby_since(id, window, now_ms())
            });
            if heard {
                return true;
            }
        }
        false
    }

    /// The phone restarts the camera: off over its API (else Bluetooth),
    /// then on over Bluetooth once it advertises in standby. Without a
    /// standby camera the person restarts it.
    pub(super) async fn restart_camera(self, intent: &UpdateIntent) -> RestartOutcome {
        let kind = intent.kind;
        self.update.phase.set(UpdatePhase::Restarting {
            kind,
            step: RestartStep::PoweringOff,
        });
        let on = move || {
            self.update.phase.set(UpdatePhase::Restarting {
                kind,
                step: RestartStep::PoweringOn,
            })
        };
        let heard = self.turn_off_to_standby(&intent.camera_id, on).await;
        if !heard {
            app_info!("update restart: no standby camera; manual restart");
            self.update.phase.set(UpdatePhase::ManualRestart { kind });
            return RestartOutcome::Pending;
        }
        self.update.phase.set(UpdatePhase::Restarting {
            kind,
            step: RestartStep::Reconnecting,
        });
        self.rejoin_for_update(intent).await
    }

    /// Wake and join the camera of `intent` again. A camera whose confirmed
    /// update left GRKit off answers without the service: that update did
    /// not install. The first start after an install takes longer, so the
    /// service gets `FIRST_START_WAIT` and one more connect first.
    pub(super) async fn rejoin_for_update(self, intent: &UpdateIntent) -> RestartOutcome {
        let mut waited = false;
        loop {
            match self.rejoin_once(intent).await {
                Err(LinkError::NeedsGrkit) if intent.confirmed && !waited => {
                    app_info!("update reconnect: no service yet; wait for the first start");
                    waited = true;
                    timer(FIRST_START_WAIT).await;
                    if self.update_cancelling() {
                        return RestartOutcome::Pending;
                    }
                }
                Err(LinkError::NeedsGrkit) if intent.confirmed => {
                    self.update.phase.set(UpdatePhase::Idle);
                    return RestartOutcome::InstallFailed;
                }
                Err(error) => {
                    app_info!("update reconnect failed: {error:?}");
                    self.update
                        .phase
                        .set(UpdatePhase::ManualRestart { kind: intent.kind });
                    return RestartOutcome::Pending;
                }
                Ok(()) => return RestartOutcome::Connected,
            }
        }
    }

    /// One wake and join of the camera of `intent`; the session starts on
    /// success.
    async fn rejoin_once(self, intent: &UpdateIntent) -> Result<(), LinkError> {
        let model = self
            .remembered()
            .map(|r| r.model)
            .or_else(|| self.status.get().map(|s| s.camera.model))
            .unwrap_or(CameraModel::Gr3);
        let options = self.records().connect_options(&intent.camera_id);
        // The link of a camera the person restarted by hand can still count
        // as up: its session ends before the reconnect starts the next one.
        if self.camera_online() {
            self.health_step(|h| h.down(DownReason::User));
        }
        let connect =
            self.link()
                .connect(&intent.camera_id, model, options, None, Box::new(|_| {}));
        let connected = connect.await?;
        self.adopt_update_reconnect(&intent.camera_id, connected, options);
        Ok(())
    }
}
