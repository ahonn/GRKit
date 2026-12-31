//! Power cycle and rejoin. The caller owns presentation of a failed install.
use super::*;
use crate::domain::nearby_watch::AdvertisedPower;
use crate::domain::{CameraModel, ConnectOptions, LinkError, link_health::DownReason};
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
/// How long a camera in standby gets to finish its shutdown before the phone
/// connects. Standby shows in the advertisement before the shutdown ends,
/// and a connect in between can leave the camera off and silent.
const SHUTDOWN_SETTLE: Duration = Duration::from_secs(5);
/// A camera that advertised as on this recently did not turn off.
const STILL_ON_WINDOW: Duration = Duration::from_secs(5);
/// How long the service of a camera that has just installed an update may
/// take to start, past the connect's own wait.
const FIRST_START_WAIT: Duration = Duration::from_secs(30);

/// What the phone heard from a camera that it turned off.
#[derive(Clone, Copy, PartialEq, Eq)]
enum AfterPowerOff {
    /// In standby, with its shutdown finished.
    Standby,
    /// The person restarts it: it still advertises as on, its Bluetooth goes
    /// off with it, or this link has no Bluetooth wake.
    Manual,
    /// Nothing that tells: the scan can miss a camera in standby.
    Unheard,
}

impl AppState {
    /// Restart the camera so it reads changed Look files: off and on as an
    /// update's restart does, then the usual connect, which looks for a
    /// camera that was not heard. The person restarts one that stayed on.
    /// Not while an update runs: its connect would not run, and the camera
    /// would stay off.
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
            if self.turn_off_to_standby(&id, || {}).await != AfterPowerOff::Manual {
                self.camera_restarting.set(false);
                self.connect_camera(&id);
                return;
            }
            app_info!("look restart: manual restart");
            self.ask(Alert::ManualRestart).await;
            self.camera_restarting.set(false);
            // The phone turned the camera off, not the person: silent
            // connects may find it again.
            self.connect.auto_suppressed.set(false);
        });
    }

    /// Turn the camera `id` off (`turn_camera_off`), run `off`, and wait for
    /// it to advertise in standby, from where a Bluetooth wake turns it on.
    async fn turn_off_to_standby(self, id: &PeripheralId, off: impl FnOnce()) -> AfterPowerOff {
        let goes_off = self.link().wakes_saved() && self.link().bluetooth_goes_off().await;
        let off_at = now_ms();
        self.turn_camera_off(id).await;
        off();
        if goes_off {
            // The person turns on a camera that finished its shutdown.
            timer(SHUTDOWN_SETTLE).await;
            return AfterPowerOff::Manual;
        }
        let started = now();
        while now().duration_since(started) < STANDBY_WAIT {
            timer(Duration::from_millis(500)).await;
            if self.heard_standby(id, off_at) {
                app_info!(
                    "restart: standby heard {} ms after the power off",
                    now_ms().saturating_sub(off_at)
                );
                timer(SHUTDOWN_SETTLE).await;
                return AfterPowerOff::Standby;
            }
        }
        let heard = self.connect.nearby_watch.with(|w| {
            w.borrow()
                .heard_since(id, STILL_ON_WINDOW.as_millis() as u64, now_ms())
        });
        let since_off = self.connect.nearby_watch.with(|w| {
            let now = now_ms();
            w.borrow().heard_since(id, now.saturating_sub(off_at), now)
        });
        app_info!(
            "restart: no standby camera, last heard {heard:?}, since the power off {since_off:?}"
        );
        if heard == Some(AdvertisedPower::On) || !self.link().wakes_saved() {
            AfterPowerOff::Manual
        } else {
            AfterPowerOff::Unheard
        }
    }

    /// The phone restarts the camera: off over its API (else Bluetooth),
    /// then on over Bluetooth once it advertises in standby. A camera that
    /// was not heard gets one bounded connect. The person restarts a camera
    /// that stayed on or that the connect does not reach.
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
        let after = self.turn_off_to_standby(&intent.camera_id, on).await;
        if after == AfterPowerOff::Manual {
            app_info!("update restart: manual restart");
            self.update.phase.set(UpdatePhase::ManualRestart { kind });
            return RestartOutcome::Pending;
        }
        self.update.phase.set(UpdatePhase::Restarting {
            kind,
            step: RestartStep::Reconnecting,
        });
        self.rejoin_for_update(intent, after == AfterPowerOff::Unheard)
            .await
    }

    /// Wake and join the camera of `intent` again. A camera whose confirmed
    /// update left GRKit off answers without the service: that update did
    /// not install. The first start after an install takes longer, so the
    /// service gets `FIRST_START_WAIT` and one more connect first. The first
    /// connect to an `unseen` camera is bounded (`ConnectOptions::unseen`).
    pub(super) async fn rejoin_for_update(
        self,
        intent: &UpdateIntent,
        unseen: bool,
    ) -> RestartOutcome {
        let mut waited = false;
        loop {
            match self.rejoin_once(intent, unseen && !waited).await {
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
    async fn rejoin_once(self, intent: &UpdateIntent, unseen: bool) -> Result<(), LinkError> {
        let model = self
            .remembered()
            .map(|r| r.model)
            .or_else(|| self.status.get().map(|s| s.camera.model))
            .unwrap_or(CameraModel::Gr3);
        let options = ConnectOptions {
            unseen,
            ..self.records().connect_options(&intent.camera_id)
        };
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
