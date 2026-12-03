//! Which network the phone uses now: one reading of the system's default
//! path (Network framework `nw_path_monitor`).

use std::ffi::c_void;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use block2::{Block, RcBlock};
use dispatch2::DispatchQueue;
use futures_channel::oneshot;
use futures_util::future::{Either, select};

/// Without a path by then the network is unknown, and counts as not Wi-Fi.
const READ_TIMEOUT: Duration = Duration::from_secs(2);

const NW_PATH_STATUS_SATISFIED: i32 = 1;
const NW_INTERFACE_TYPE_WIFI: i32 = 1;

type NwObject = *mut c_void;

#[link(name = "Network", kind = "framework")]
unsafe extern "C" {
    fn nw_path_monitor_create() -> NwObject;
    fn nw_path_monitor_set_queue(monitor: NwObject, queue: &DispatchQueue);
    fn nw_path_monitor_set_update_handler(monitor: NwObject, handler: &Block<dyn Fn(NwObject)>);
    fn nw_path_monitor_start(monitor: NwObject);
    fn nw_path_monitor_cancel(monitor: NwObject);

    fn nw_path_get_status(path: NwObject) -> i32;
    fn nw_path_uses_interface_type(path: NwObject, interface_type: i32) -> bool;
    fn nw_path_is_expensive(path: NwObject) -> bool;
    fn nw_path_is_constrained(path: NwObject) -> bool;

    fn nw_release(object: NwObject);
}

/// Whether the default path is up over Wi-Fi that the system does not count
/// as expensive (a personal hotspot) or constrained (Low Data Mode).
pub async fn internet_on_wifi() -> bool {
    let (tx, rx) = oneshot::channel();
    let answer = Arc::new(Mutex::new(Some(tx)));
    let queue = DispatchQueue::new("grkit.network-path", None);
    let update = RcBlock::new(move |path: NwObject| {
        // SAFETY: the framework passes a valid path for the call.
        let wifi = unsafe {
            nw_path_get_status(path) == NW_PATH_STATUS_SATISFIED
                && nw_path_uses_interface_type(path, NW_INTERFACE_TYPE_WIFI)
                && !nw_path_is_expensive(path)
                && !nw_path_is_constrained(path)
        };
        if let Some(tx) = answer.lock().unwrap().take() {
            let _ = tx.send(wifi);
        }
    });
    // SAFETY: the monitor is created here, used only through the calls
    // below, cancelled before release, and released once. The framework
    // copies the handler block.
    let monitor = unsafe {
        let monitor = nw_path_monitor_create();
        if monitor.is_null() {
            return false;
        }
        nw_path_monitor_set_queue(monitor, &queue);
        nw_path_monitor_set_update_handler(monitor, &update);
        nw_path_monitor_start(monitor);
        monitor
    };
    let wifi = match select(rx, Box::pin(nsh_core::prelude::timer(READ_TIMEOUT))).await {
        Either::Left((Ok(wifi), _)) => wifi,
        _ => false,
    };
    // SAFETY: the monitor was created above and is released exactly once.
    unsafe {
        nw_path_monitor_cancel(monitor);
        nw_release(monitor);
    }
    wifi
}
