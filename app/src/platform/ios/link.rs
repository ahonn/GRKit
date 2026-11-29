//! The iOS radio of the shared connect flow (`run_connect`).

use std::cell::Cell;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use crate::domain::connect_policy::NetworkSnapshot;
use crate::domain::{
    BleSetup, BoxFut, CameraModel, ConnectOptions, ConnectReport, ConnectStep, Join, LinkError,
    LocalNetworkAccess, WifiCredentials, run_connect,
};

use super::{ble, local_network, wifi};
use crate::platform::AttemptEnd;
use crate::platform::link_support::{self, Radio, ServiceTransport};

/// The latest connect attempt. A cancelled attempt's teardown stops once a
/// newer attempt starts, so it never drops the successor's link.
static ATTEMPT: AtomicU64 = AtomicU64::new(0);

struct LinkAttempt {
    peripheral_id: String,
    generation: u64,
    /// The Bluetooth link came up during this attempt.
    ble_connected: Rc<Cell<bool>>,
    /// The attempt ran to a result; dropped before that, it was cancelled
    /// or ran out of time.
    finished: bool,
    succeeded: bool,
    end: AttemptEnd,
}

impl Drop for LinkAttempt {
    fn drop(&mut self) {
        let user_cancel = !self.finished && !self.end.timed_out();
        if user_cancel && self.ble_connected.get() {
            // Close the camera access point before dropping the link. Drop
            // cannot wait, so a bounded task does it.
            let peripheral_id = self.peripheral_id.clone();
            let generation = self.generation;
            app_info!("connect cancelled; closing access point");
            nsh_core::prelude::spawn(async move {
                let owns = || ATTEMPT.load(Ordering::SeqCst) == generation;
                ble::close_access_point(&peripheral_id, owns).await;
            });
        } else if !self.succeeded {
            ble::cancel_connection(&self.peripheral_id);
        }
        ble::resume_scanning();
    }
}

struct IosRadio {
    model_hint: CameraModel,
    powered_on: bool,
    ble_budget: (Duration, u32),
    ble_connected: Rc<Cell<bool>>,
}

impl Radio for IosRadio {
    fn ble_setup(&mut self, peripheral_id: &str) -> BoxFut<'_, Result<BleSetup, LinkError>> {
        let model_hint = self.model_hint;
        let peripheral_id = peripheral_id.to_owned();
        let connected = self.ble_connected.clone();
        let powered_on = self.powered_on;
        let budget = self.ble_budget;
        Box::pin(async move {
            app_info!("connect step Bluetooth");
            let setup =
                ble::ble_setup(&peripheral_id, model_hint, powered_on, budget, &connected).await;
            // The model the camera reports names it in the accessory picker.
            if let Ok(setup) = &setup {
                self.model_hint = setup.model;
            }
            setup
        })
    }

    fn wait_foreground(&mut self) -> BoxFut<'_, ()> {
        Box::pin(link_support::wait_foreground())
    }

    fn join_wifi(
        &mut self,
        creds: &WifiCredentials,
        force: bool,
    ) -> BoxFut<'_, Result<Join, LinkError>> {
        let creds = creds.clone();
        // The accessory picker names the camera by its model, as the camera tab does.
        let name = format!("RICOH {}", self.model_hint.display_name());
        Box::pin(async move {
            app_info!("connect step Wi-Fi force={force}");
            wifi::join(&creds, &name, force).await
        })
    }

    fn network(&mut self) -> BoxFut<'_, NetworkSnapshot> {
        Box::pin(async { link_support::network_snapshot() })
    }

    fn local_network_access(&mut self) -> BoxFut<'_, LocalNetworkAccess> {
        Box::pin(local_network::check_access())
    }
}

/// Connect to a nearby camera. `end` says why the caller dropped an
/// attempt that had not returned.
pub async fn connect(
    peripheral_id: &str,
    model_hint: CameraModel,
    options: ConnectOptions,
    on_step: &mut dyn FnMut(ConnectStep),
    end: AttemptEnd,
) -> Result<ConnectReport, LinkError> {
    app_info!("link connect {}", short_id(peripheral_id));
    let ble_connected = Rc::new(Cell::new(false));
    let mut attempt = LinkAttempt {
        peripheral_id: peripheral_id.to_owned(),
        generation: ATTEMPT.fetch_add(1, Ordering::SeqCst) + 1,
        ble_connected: ble_connected.clone(),
        finished: false,
        succeeded: false,
        end,
    };
    let mut transport = ServiceTransport(IosRadio {
        model_hint,
        powered_on: options.advertised_powered_on,
        ble_budget: options.ble_connect_budget(),
        ble_connected,
    });
    let result = run_connect(&mut transport, peripheral_id, options, on_step).await;
    attempt.finished = true;
    attempt.succeeded = result.is_ok();
    match &result {
        Ok(_) => app_info!("connect ok {}", short_id(peripheral_id)),
        Err(e) => log::warn!("connect failed {}: {e:?}", short_id(peripheral_id)),
    }
    result
}

fn short_id(id: &str) -> &str {
    id.get(..8).unwrap_or(id)
}
