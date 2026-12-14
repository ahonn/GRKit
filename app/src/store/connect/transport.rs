//! Network probes, advertisement wait and Bluetooth wake for a single attempt.
use super::*;
use crate::domain::auto_connect::{self, Reach};
use crate::domain::connect_policy::OUTER_TIMEOUT;
use crate::domain::saved_connect::{
    PEEK_TIMEOUT, Peek, SavedRoute, SavedTransport, WakePlan, plan_saved,
};
use crate::domain::{BoxFut, Probe};
use crate::link::CameraLink;
use crate::platform::link_support;
use std::time::Duration;

impl AppState {
    pub(super) async fn reach_camera(
        self,
        kind: AttemptKind,
        peripheral_id: &PeripheralId,
        model_hint: CameraModel,
        options: &mut ConnectOptions,
        generation: u64,
    ) -> Result<Reached, LinkError> {
        if kind == AttemptKind::Saved {
            let mut steps = SavedSteps {
                app: self,
                peripheral_id,
                model: model_hint,
                expected: self.remembered().and_then(|r| r.device_id),
            };
            match plan_saved(&mut steps).await {
                SavedRoute::Direct((status, package)) => {
                    app_info!("saved camera answered on the network");
                    return Ok(Reached::Network { status, package });
                }
                SavedRoute::Wake(WakePlan {
                    advertised_powered_on,
                    unseen,
                }) => {
                    app_info!(
                        "saved camera wake powered_on={advertised_powered_on} unseen={unseen}"
                    );
                    options.advertised_powered_on = advertised_powered_on;
                    options.unseen = unseen;
                }
            }
        }
        self.wake(peripheral_id, model_hint, *options, generation)
            .await
            .map(|connected| Reached::Wake(Box::new(connected)))
    }

    pub(super) async fn reach_silently(
        link: &dyn CameraLink,
        model: CameraModel,
    ) -> Option<(CameraStatus, PackageInfo)> {
        let mut reach = ServiceReach(link);
        if !auto_connect::poll_until_reachable(&mut reach).await {
            return None;
        }
        link.read_camera(model, auto_connect::VERIFY_TIMEOUT)
            .await
            .ok()
    }
    /// The link's connect (the Bluetooth wake and Wi-Fi join), bounded by
    /// `OUTER_TIMEOUT` of foreground time. Each step shows on the sheet.
    async fn wake(
        self,
        peripheral_id: &PeripheralId,
        model_hint: CameraModel,
        options: ConnectOptions,
        generation: u64,
    ) -> Result<Connected, LinkError> {
        let on_step = Box::new(move |step: ConnectStep| {
            if self.connect.connect_generation.get() != generation {
                return;
            }
            if !self.connect.initial_connect.get() {
                self.sheet.set(Some(Sheet::Connecting { step }));
            }
        });
        self.link()
            .connect(
                peripheral_id,
                model_hint,
                options,
                Some(OUTER_TIMEOUT),
                on_step,
            )
            .await
    }

    /// Listen for this camera's advertisement within `timeout`. A frame from
    /// the last few seconds counts: the camera is advertising now.
    async fn peek(self, peripheral_id: &PeripheralId, timeout: Duration) -> Peek {
        let heard = |power: AdvertisedPower| Peek {
            found: true,
            powered_on: match power {
                AdvertisedPower::On => Some(true),
                AdvertisedPower::Standby => Some(false),
                AdvertisedPower::Unknown => None,
            },
        };
        let recent = self.connect.nearby_watch.with(|w| {
            w.borrow()
                .heard_since(peripheral_id, PEEK_TIMEOUT.as_millis() as u64, now_ms())
        });
        if let Some(power) = recent {
            return heard(power);
        }
        let (tx, rx) = futures_channel::oneshot::channel();
        self.connect
            .peek_waiter
            .with(|slot| *slot.borrow_mut() = Some((peripheral_id.to_owned(), tx)));
        let answer = platform::with_timeout(rx, timeout).await;
        self.connect
            .peek_waiter
            .with(|slot| slot.borrow_mut().take());
        match answer {
            Some(Ok(power)) => heard(power),
            _ => Peek::default(),
        }
    }
}
/// The opening steps of a saved-camera connect, on this app.
struct SavedSteps<'a> {
    app: AppState,
    peripheral_id: &'a PeripheralId,
    model: CameraModel,
    /// The remembered camera body, when a connect has read it.
    expected: Option<String>,
}

impl SavedTransport for SavedSteps<'_> {
    type Camera = (CameraStatus, PackageInfo);

    fn direct(&mut self, timeout: Duration) -> BoxFut<'_, Option<Self::Camera>> {
        Box::pin(async move {
            let (status, package) = self
                .app
                .link()
                .read_camera(self.model, timeout)
                .await
                .ok()?;
            let same = same_camera(self.expected.as_deref(), self.model, &status);
            if !same {
                app_info!("another camera answered the saved-camera probe");
            }
            same.then_some((status, package))
        })
    }

    fn peek(&mut self, timeout: Duration) -> BoxFut<'_, Peek> {
        Box::pin(self.app.peek(self.peripheral_id, timeout))
    }
}

/// Reachability of the GRKit service over the link, for the silent connect.
struct ServiceReach<'a>(&'a dyn CameraLink);

impl Reach for ServiceReach<'_> {
    fn probe(&mut self, timeout: Duration) -> BoxFut<'_, Probe> {
        self.0.probe(timeout)
    }

    fn pause(&mut self, duration: Duration) -> BoxFut<'_, ()> {
        Box::pin(timer(duration))
    }

    fn clock(&mut self) -> Duration {
        link_support::foreground_clock()
    }
}
