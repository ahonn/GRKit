//! Health of the camera link and what happens around it: HTTP decides
//! whether the camera is still there, a recent frame of the change stream
//! makes a periodic probe wait, a Bluetooth disconnect or a return to the
//! foreground makes the next probe come at once, and a lost camera never
//! brings up a system Wi-Fi dialog. While no camera is connected, the same
//! loop watches for the phone getting a lease from a camera network.

use nsh_core::platform::Lifecycle;
use nsh_core::prelude::*;

use super::session::{SessionEvent, now_ms};
use super::{AppState, Route, Tab};
use crate::domain::auto_connect::{AutoTrigger, LEASE_DEBOUNCE, observe_lease};
use crate::domain::link_health::{
    DownReason, FOREGROUND_RESUME_PROBE_TIMEOUT, FOREGROUND_RESUME_RETRY_DELAY,
    FOREGROUND_RESUME_TRIES, LOOP_INTERVAL, LinkHealth, LinkState, Next, ProbeOutcome,
    WARM_PROBE_TIMEOUT, same_camera,
};
use crate::domain::{PeripheralId, UpdatePhase};
use crate::platform;

/// What woke the loop.
enum Wake {
    Tick,
    /// The camera's Bluetooth link dropped: probe now.
    Bluetooth,
    /// The phone dropped the camera network.
    NetworkLost,
}

impl AppState {
    /// One loop for the link: probe a connected camera every few seconds in
    /// the foreground, at once after a Bluetooth disconnect and after a
    /// return to the foreground; watch for a camera lease while disconnected.
    pub(super) fn watch_link(self) {
        let (tx, rx) = async_channel::unbounded();
        let (loss_tx, loss_rx) = async_channel::unbounded();
        // A link that hears no disconnects closes the channel, which ends
        // the loop at once.
        self.link().watch(tx, loss_tx);
        spawn(async move {
            use futures_util::future::{Either, select};
            let mut was_active = true;
            loop {
                let lost = async {
                    // Platforms that never report a loss close the channel.
                    match loss_rx.recv().await {
                        Ok(()) => Wake::NetworkLost,
                        Err(_) => std::future::pending().await,
                    }
                };
                let disconnect = async {
                    match rx.recv().await {
                        Ok(_) => Some(Wake::Bluetooth),
                        Err(_) => None,
                    }
                };
                let wake = match select(
                    Box::pin(select(Box::pin(disconnect), Box::pin(lost))),
                    Box::pin(timer(LOOP_INTERVAL)),
                )
                .await
                {
                    Either::Left((Either::Left((None, _)), _)) => break,
                    Either::Left((Either::Left((Some(wake), _)), _)) => wake,
                    Either::Left((Either::Right((wake, _)), _)) => wake,
                    Either::Right(_) => Wake::Tick,
                };
                let active = lifecycle() == Lifecycle::Active;
                let resumed = active && !was_active;
                was_active = active;
                if !active || !matches!(self.flow_phase(), UpdatePhase::Idle) {
                    continue;
                }
                if !self.camera_online() {
                    if resumed {
                        self.auto_connect(AutoTrigger::Foreground);
                    }
                    self.watch_lease().await;
                    continue;
                }
                if matches!(wake, Wake::NetworkLost) {
                    // Camera requests have no route left; nothing to probe.
                    if !self.connect_in_flight() {
                        self.health_step(|h| h.down(DownReason::NetworkLost));
                    }
                    continue;
                }
                if self.sheet().is_some() {
                    continue;
                }
                // A recent frame of the change stream shows that the camera
                // answers; a wake for a reason still probes at once.
                if matches!(wake, Wake::Tick) && !resumed && self.change_stream_fresh() {
                    continue;
                }
                self.check_link(resumed).await;
            }
        });
    }

    /// Probe the connected camera and apply the result.
    async fn check_link(self, resumed: bool) {
        let Some(status) = self.status.get() else {
            return;
        };
        let session = self.session();
        let expected = status.device_id.clone();
        let model = status.camera.model;
        let link = self.link();
        let probe = |timeout| {
            let expected = expected.clone();
            let read = link.read_props(timeout);
            async move {
                let outcome = match read.await {
                    None => ProbeOutcome::Failed,
                    Some(props) if same_camera(&props, expected.as_deref(), model) => {
                        ProbeOutcome::Ok
                    }
                    Some(_) => ProbeOutcome::Mismatch,
                };
                if outcome == ProbeOutcome::Ok && self.in_session(session) {
                    self.link_answered();
                }
                outcome
            }
        };
        // A connect, cancel, the session's end, or a sheet may have come up
        // during a probe.
        let current = move || self.in_session(session) && self.sheet().is_none();
        let next = if resumed {
            let mut outcome = ProbeOutcome::Failed;
            for attempt in 0..FOREGROUND_RESUME_TRIES {
                outcome = probe(FOREGROUND_RESUME_PROBE_TIMEOUT).await;
                if outcome != ProbeOutcome::Failed {
                    break;
                }
                if attempt + 1 < FOREGROUND_RESUME_TRIES {
                    timer(FOREGROUND_RESUME_RETRY_DELAY).await;
                }
            }
            if !current() {
                return;
            }
            self.health_step(|h| h.resumed(outcome))
        } else {
            let outcome = probe(WARM_PROBE_TIMEOUT).await;
            if !current() {
                return;
            }
            self.health_step(|h| h.warm_probe(outcome))
        };
        if next == Next::Recover {
            let outcome = probe(WARM_PROBE_TIMEOUT).await;
            if current() {
                self.health_step(|h| h.recovered(outcome));
            }
        }
    }

    /// Apply one step to the session's link health, publish its state, and
    /// end the link when it went down.
    pub(super) fn health_step(self, step: impl FnOnce(&mut LinkHealth) -> Next) -> Next {
        let (next, state) = self.connect.health.with(|h| {
            let mut h = h.borrow_mut();
            let next = step(&mut h);
            (next, h.state())
        });
        if self.connect.link_state.get() != state {
            app_info!("camera link {state:?}");
            self.connect.link_state.set(state);
        }
        if let Next::Down(reason) = next {
            self.link_down(reason);
        }
        next
    }

    /// A connect succeeded: a new session starts ready.
    pub(super) fn start_link_session(self) {
        self.connect
            .health
            .with(|h| *h.borrow_mut() = LinkHealth::ready());
        self.connect.link_state.set(LinkState::Ready);
    }

    /// The user disconnects: the camera closes its access point and the phone
    /// returns to its own network. The app stops at once; closing the access
    /// point is best effort, over the camera's API and then Bluetooth.
    pub fn disconnect_camera(self) {
        self.end_session(false);
    }

    /// The user turns the camera off, over the camera's API and then
    /// Bluetooth. When neither works, the access point still closes.
    pub fn power_off_camera(self) {
        self.end_session(true);
    }

    /// The phone is turning the camera off.
    pub fn powering_off(self) -> bool {
        self.powering_off.get()
    }

    fn end_session(self, power_off: bool) {
        if !self.camera_online() || self.powering_off.get() {
            return;
        }
        let peripheral = self.remembered().map(|r| r.peripheral_id);
        self.connect.auto_suppressed.set(true);
        self.powering_off.set(power_off);
        let link = self.link();
        let epoch = self.session_epoch();
        self.spawn_task(async move {
            let mut finished = false;
            if power_off {
                finished = link.finish(true).await;
                if !finished && let Some(id) = &peripheral {
                    finished = link.end_session_over_bluetooth(id, true).await;
                }
                app_info!("camera power off finished={finished}");
            }
            // The access point request goes out before the link stops.
            let closing = (!finished).then(|| link.finish(false));
            self.powering_off.set(false);
            // The power-off may have taken the link down already, and a
            // connect may have started another session since.
            if self.session_epoch() == epoch {
                self.health_step(|h| h.down(DownReason::User));
            }
            if let Some(closing) = closing
                && !closing.await
                && let Some(id) = &peripheral
            {
                link.end_session_over_bluetooth(id, false).await;
            }
        });
    }

    /// Turn the camera off and end the link the way the person's own power
    /// off does, without a notice: the first half of a restart by the phone
    /// (for an update, or for changed Looks). The Bluetooth link goes first:
    /// a camera that finishes its shutdown with the phone still linked stops
    /// advertising, and no Bluetooth wake reaches it.
    pub(super) async fn turn_camera_off(self, peripheral_id: &PeripheralId) {
        let epoch = self.session_epoch();
        let off_at = now_ms();
        self.connect.auto_suppressed.set(true);
        // Neither way may hold the restart step: a camera that does not
        // answer, or a phone without Bluetooth, falls back to a restart by
        // hand.
        let link = self.link();
        link.release(peripheral_id);
        let mut finished =
            platform::with_timeout(link.finish(true), std::time::Duration::from_secs(8))
                .await
                .unwrap_or(false);
        // The answer can be lost while the camera turns off: a connect to
        // such a camera would disturb its shutdown.
        if !finished && self.heard_standby(peripheral_id, off_at) {
            app_info!("restart: no power off answer, but the camera is in standby");
            finished = true;
        }
        if !finished {
            finished = platform::with_timeout(
                link.end_session_over_bluetooth(peripheral_id, true),
                std::time::Duration::from_secs(10),
            )
            .await
            .unwrap_or(false);
        }
        app_info!("restart: power off finished={finished}");
        // Only the session that the power-off ended: not one that a connect
        // started meanwhile.
        if self.camera_online() && self.session_epoch() == epoch {
            self.health_step(|h| h.down(DownReason::User));
        }
    }

    /// The camera advertised standby since `since_ms`.
    pub(super) fn heard_standby(self, peripheral_id: &PeripheralId, since_ms: u64) -> bool {
        self.connect.nearby_watch.with(|w| {
            let now = now_ms();
            w.borrow()
                .standby_since(peripheral_id, now.saturating_sub(since_ms), now)
        })
    }

    /// Moves on with each start and end of a session (`session_event`).
    fn session_epoch(self) -> u64 {
        self.session_epoch.with(|epoch| *epoch)
    }

    /// The connected camera advertised that it powered off: it is gone.
    pub(super) fn camera_powered_off(self, peripheral_id: &PeripheralId) {
        let ours = self
            .remembered()
            .is_some_and(|r| r.peripheral_id == *peripheral_id);
        if ours && self.camera_online() && self.sheet().is_none() {
            self.health_step(|h| h.down(DownReason::PoweredOff));
        }
    }

    /// The camera is gone. Keep its nearby prompt away for this power-on and
    /// give up the Bluetooth link the connect kept: a camera on an open link
    /// does not advertise, so the nearby watch could not see it power on
    /// again. Pages that need the camera close, and after a loss the user
    /// did not cause one silent connect tries the network.
    fn link_down(self, reason: DownReason) {
        app_info!("camera link down: {reason:?}");
        // A change under way is cut off; the session's end frees its slot.
        let cut = self.look_busy().is_some() || self.recipe_busy().is_some() || self.module_busy();
        self.session_event(SessionEvent::Ended);
        // The phone's own restart for an update keeps Updates, which
        // shows its steps; the person's own restart goes to the camera tab.
        let phone_restart = matches!(self.flow_phase(), UpdatePhase::Restarting { .. });
        if !phone_restart {
            self.close_software_pages();
        }
        if let Some(remembered) = self.remembered() {
            self.suppress_nearby(&remembered.peripheral_id);
            if self.connect.attempt.get() != super::connect::ConnectAttempt::Manual {
                self.link().release(&remembered.peripheral_id);
            }
        }
        // A restart for changed Looks or by the phone for an update keeps
        // the page, and connects when it ends.
        if self.camera_restarting.get() || phone_restart {
            return;
        }
        // The person restarts the camera for an update, without the loss
        // toast; the update reconnects when the camera is back.
        if self.update_restart_pending() || !reason.unexpected() {
            self.leave_camera_pages();
            return;
        }
        // A change the loss cut off says it was not saved; a plain loss
        // shows on the Camera tab and in the cards of the other tabs. A
        // change that failed for this loss before the link went down
        // already told it.
        self.tell_loss(cut);
        self.leave_camera_pages();
        if lifecycle() == Lifecycle::Active {
            self.auto_connect(AutoTrigger::UnexpectedDrop);
        }
    }

    /// Close the pages that need the camera, from the first one up. The
    /// person stays on the tab: the Looks and Recipes tabs show what the
    /// phone keeps, and the pages of the phone's items, a share and an
    /// import stay open.
    fn leave_camera_pages(self) {
        self.close_modules_page();
        for tab in [Tab::Camera, Tab::Looks, Tab::Recipes, Tab::Settings] {
            if let Some(depth) = (0..super::MAX_DEPTH)
                .find(|depth| self.route_at(tab, *depth).is_some_and(|r| r.needs_camera()))
            {
                self.pop_to(tab, depth);
            }
        }
    }

    /// Updates reads the camera: without one, it and the pages above
    /// it close. A sheet of an update under way stays over the camera tab.
    fn close_software_pages(self) {
        let page = Some(Route::SoftwareUpdate);
        if let Some(depth) =
            (0..super::MAX_DEPTH).find(|depth| self.route_at(Tab::Camera, *depth) == page)
        {
            self.pop_to(Tab::Camera, depth);
        }
    }

    /// Sample the route while disconnected; a new camera lease, once it
    /// held for the debounce, starts a silent connect.
    async fn watch_lease(self) {
        if !self.sample_lease().await {
            return;
        }
        timer(LEASE_DEBOUNCE).await;
        self.sample_lease().await;
        if self
            .connect
            .lease
            .with(|l| l.borrow_mut().take_due(now_ms()))
        {
            self.auto_connect(AutoTrigger::Subnet);
        }
    }

    /// One look at the route. Returns whether a probe waits for its debounce.
    async fn sample_lease(self) -> bool {
        let models: Vec<_> = self.remembered().map(|r| r.model).into_iter().collect();
        let snapshot = self.link().network().await;
        let disconnected = !self.camera_online() && !self.connect_in_flight();
        self.connect.lease.with(|l| {
            l.borrow_mut()
                .observe(observe_lease(snapshot, &models), disconnected, now_ms())
        })
    }
}
