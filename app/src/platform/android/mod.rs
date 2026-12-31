//! App-owned JNI bridge. Java owns system callbacks; Rust owns connection/update state.
use super::link_support::{Radio, ServiceTransport};
use crate::domain::connect_policy::NetworkSnapshot;
use crate::domain::nearby_watch::{Frame, advertised_power};
use crate::domain::*;
use async_channel::Sender;
use base64::{Engine, engine::general_purpose::STANDARD};
use futures_channel::oneshot;
use jni::{
    JNIEnv, JavaVM,
    objects::{GlobalRef, JClass, JString, JValue},
    sys::jlong,
};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    io,
    net::{SocketAddr, TcpStream},
    sync::{
        Mutex, MutexGuard, OnceLock,
        atomic::{AtomicBool, AtomicI64, Ordering},
    },
    time::Duration,
};

struct Bridge {
    vm: JavaVM,
    class: GlobalRef,
}
static BRIDGE: OnceLock<Bridge> = OnceLock::new();
static CONFIG: OnceLock<HostConfig> = OnceLock::new();
static NEXT: AtomicI64 = AtomicI64::new(1);
type Reply = oneshot::Sender<Result<Value, BridgeError>>;
static PENDING: Mutex<BTreeMap<i64, Reply>> = Mutex::new(BTreeMap::new());
static SCANS: Mutex<Option<Sender<Frame>>> = Mutex::new(None);
static DISCONNECTS: Mutex<Option<Sender<String>>> = Mutex::new(None);
static NETWORK_LOSS: Mutex<Option<Sender<()>>> = Mutex::new(None);
static UNAVAILABLE: AtomicBool = AtomicBool::new(false);

/// The settings that the host passes in (`MainActivity`). All but the store are
/// empty in a release, and the development hooks are read only by a
/// development build (`cfg(demo)`), as elsewhere.
struct HostConfig {
    camera_url: String,
    release_base: String,
    demo_screen: String,
    release_public_key: String,
    /// Where this install gets its updates: Google Play, or the site for the APK.
    store_url: String,
}

pub fn config(name: &str) -> Option<String> {
    let config = CONFIG.get()?;
    let value = match name {
        "GRKIT_CAMERA_URL" if cfg!(demo) => &config.camera_url,
        "GRKIT_RELEASE_BASE" if cfg!(demo) => &config.release_base,
        "GRKIT_DEMO_SCREEN" if cfg!(demo) => &config.demo_screen,
        // The host passes it to a debuggable build only.
        "GRKIT_RELEASE_PUBLIC_KEY" => &config.release_public_key,
        "GRKIT_STORE_URL" => &config.store_url,
        _ => return None,
    };
    Some(value.clone()).filter(|v| !v.is_empty())
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_studio_techflow_grkit_MainActivity_nativeInitialize(
    mut env: JNIEnv,
    _: JClass,
    camera: JString,
    release: JString,
    demo: JString,
    public_key: JString,
    store: JString,
) {
    let result = (|| -> jni::errors::Result<()> {
        let config = HostConfig {
            camera_url: env.get_string(&camera)?.into(),
            release_base: env.get_string(&release)?.into(),
            demo_screen: env.get_string(&demo)?.into(),
            release_public_key: env.get_string(&public_key)?.into(),
            store_url: env.get_string(&store)?.into(),
        };
        let class = env.find_class("studio/techflow/grkit/CameraBridge")?;
        let bridge = Bridge {
            vm: env.get_java_vm()?,
            class: env.new_global_ref(class)?,
        };
        let _ = BRIDGE.set(bridge);
        let _ = CONFIG.set(config);
        Ok(())
    })();
    if let Err(error) = result {
        let _ = env.exception_clear();
        UNAVAILABLE.store(true, Ordering::Relaxed);
        log::error!("Android bridge initialization failed: {error}");
    }
}

// Engine threads can stay attached to the VM for their entire lifetime. Every
// outbound call gets a frame so repeated HTTP polls cannot accumulate local refs.
fn with_env<T>(
    f: impl FnOnce(&mut JNIEnv<'_>, &JClass<'_>) -> jni::errors::Result<T>,
) -> Result<T, String> {
    let bridge = BRIDGE.get().ok_or("Android host is unavailable")?;
    let mut env = bridge
        .vm
        .attach_current_thread()
        .map_err(|e| e.to_string())?;
    let class: &JClass = bridge.class.as_obj().into();
    let result = env.with_local_frame(16, |env| f(env, class));
    if result.is_err() {
        // Never leave a Java exception pending on a reused engine thread.
        let _ = env.exception_clear();
    }
    result.map_err(|e| e.to_string())
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn dispatch(id: i64, operation: &str, data: Value) -> Result<(), String> {
    with_env(|env, class| {
        let operation = env.new_string(operation)?;
        let data = env.new_string(data.to_string())?;
        env.call_static_method(
            class,
            "execute",
            "(JLjava/lang/String;Ljava/lang/String;)V",
            &[
                JValue::Long(id),
                JValue::Object(&operation),
                JValue::Object(&data),
            ],
        )
        .map(|_| ())
    })
}
struct RequestGuard(i64);
impl Drop for RequestGuard {
    fn drop(&mut self) {
        let pending = lock(&PENDING).remove(&self.0).is_some();
        if pending {
            let _ = dispatch(0, "cancelRequest", json!({"id": self.0}));
        }
    }
}
/// Why a bridge call gave no value.
#[derive(Debug)]
enum BridgeError {
    /// No completion within the budget, or the bridge dropped the call.
    NoAnswer,
    /// The error that the bridge reported: a `LinkError` code, or what
    /// failed.
    Native(String),
}

impl std::fmt::Display for BridgeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BridgeError::NoAnswer => f.write_str("The bridge did not answer"),
            BridgeError::Native(error) => f.write_str(error),
        }
    }
}

async fn call(operation: &str, data: Value, budget: Duration) -> Result<Value, BridgeError> {
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    let (tx, rx) = oneshot::channel();
    lock(&PENDING).insert(id, tx);
    let _guard = RequestGuard(id);
    dispatch(id, operation, data).map_err(BridgeError::Native)?;
    super::with_timeout(rx, budget)
        .await
        .ok_or(BridgeError::NoAnswer)?
        .map_err(|_| BridgeError::NoAnswer)?
}
/// An open alert waits for the person, so its budget is not a network one.
const NAME_PROMPT_BUDGET: Duration = Duration::from_secs(24 * 60 * 60);

/// The Android Sharesheet with the link (`CameraBridge` `share`).
pub async fn share_sheet(sheet: super::ShareSheet) -> bool {
    let data = json!({"url": sheet.url, "title": sheet.title});
    call("share", data, Duration::from_secs(10))
        .await
        .ok()
        .and_then(|value| value.as_bool())
        .unwrap_or(false)
}

/// Google Play's rating dialog (`CameraBridge` `review`); a copy of the app
/// from elsewhere shows none.
pub async fn request_review() {
    if let Err(error) = call("review", json!({}), Duration::from_secs(10)).await {
        app_warn!("Could not ask for a review: {error}");
    }
}

pub async fn ask_name(prompt: super::NamePrompt) -> Option<String> {
    let data = json!({
        "title": prompt.title,
        "message": prompt.message,
        "value": prompt.value,
        "max": prompt.max,
        "allowEmpty": prompt.allow_empty,
        "save": prompt.save,
        "cancel": prompt.cancel,
    });
    call("askName", data, NAME_PROMPT_BUDGET)
        .await
        .ok()?
        .as_str()
        .map(str::to_owned)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_studio_techflow_grkit_CameraBridge_complete(
    mut env: JNIEnv,
    _: JClass,
    id: jlong,
    value: JString,
    error: JString,
) {
    let result = if !error.is_null() {
        Err(BridgeError::Native(
            env.get_string(&error)
                .map(String::from)
                .unwrap_or_else(|_| "The bridge error does not read".into()),
        ))
    } else {
        env.get_string(&value)
            .map(String::from)
            .map_err(|e| e.to_string())
            .and_then(|s| serde_json::from_str(&s).map_err(|e| e.to_string()))
            .map_err(BridgeError::Native)
    };
    if result.is_err() {
        let _ = env.exception_clear();
    }
    let pending = lock(&PENDING).remove(&id);
    if let Some(tx) = pending {
        let _ = tx.send(result);
    }
}
#[unsafe(no_mangle)]
pub extern "system" fn Java_studio_techflow_grkit_CameraBridge_event(
    mut env: JNIEnv,
    _: JClass,
    kind: JString,
    value: JString,
) {
    let Ok(kind) = env.get_string(&kind).map(String::from) else {
        let _ = env.exception_clear();
        return;
    };
    let Ok(value) = env.get_string(&value).map(String::from) else {
        let _ = env.exception_clear();
        return;
    };
    let Ok(value) = serde_json::from_str::<Value>(&value) else {
        return;
    };
    match kind.as_str() {
        "unavailable" => UNAVAILABLE.store(value.as_bool().unwrap_or(true), Ordering::Relaxed),
        "scanning" => app_info!("Bluetooth scan running: {value}"),
        "scanFailed" => app_warn!("Bluetooth scan failed: {value}"),
        "disconnected" => {
            if let (Some(tx), Some(id)) = (lock(&DISCONNECTS).as_ref(), value.as_str()) {
                let _ = tx.try_send(id.into());
            }
        }
        "networkLost" => {
            if let Some(tx) = lock(&NETWORK_LOSS).as_ref() {
                let _ = tx.try_send(());
            }
        }
        "scan" => {
            let Some(id) = value["id"].as_str() else {
                return;
            };
            let bytes: Vec<u8> = value["manufacturer"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|b| b.as_u64().and_then(|b| u8::try_from(b).ok()))
                        .collect()
                })
                .unwrap_or_default();
            let services: Vec<String> = value["services"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|s| s.as_str().map(str::to_owned))
                        .collect()
                })
                .unwrap_or_default();
            let adv = parse_advertisement(Some(&bytes), &services);
            if !is_supported_camera(&adv) {
                return;
            }
            let Some(model) = adv.model else {
                return;
            };
            if let Some(tx) = lock(&SCANS).as_ref() {
                let _ = tx.try_send(Frame {
                    peripheral_id: id.into(),
                    model,
                    power: advertised_power(adv.powered_on, adv.advertises_camera_information),
                    name: value["name"]
                        .as_str()
                        .filter(|n| !n.is_empty())
                        .map(str::to_owned),
                    rssi: value["rssi"].as_i64().and_then(|v| i32::try_from(v).ok()),
                });
            }
        }
        _ => {}
    }
}

pub fn bluetooth_unavailable() -> bool {
    UNAVAILABLE.load(Ordering::Relaxed)
}
pub fn start_scanning(tx: Sender<Frame>, remembered: Option<&str>, ask: bool) {
    *lock(&SCANS) = Some(tx);
    let data = json!({
        "remembered_id": remembered,
        "ask": ask,
        "services": [uuids::CAMERA_INFORMATION_SERVICE, uuids::BLUETOOTH_CONTROL_SERVICE],
    });
    if dispatch(0, "scan", data).is_err() {
        UNAVAILABLE.store(true, Ordering::Relaxed);
    }
}
pub fn stop_scanning() {
    *lock(&SCANS) = None;
    let _ = dispatch(0, "stopScan", json!({}));
}
pub fn release_link(_peripheral_id: &str) {
    let _ = dispatch(0, "release", json!({}));
}
pub fn watch_disconnects(tx: Sender<String>) {
    *lock(&DISCONNECTS) = Some(tx);
}
/// Hears each loss of the camera network the app requested.
pub fn watch_network_loss(tx: Sender<()>) {
    *lock(&NETWORK_LOSS) = Some(tx);
}
/// The route to the camera, read from the camera network's link properties,
/// or from the active network when no camera network is up. The interface
/// list cannot tell which `wlan` carries the camera when the phone keeps two
/// Wi-Fi networks at once.
pub async fn network_snapshot() -> NetworkSnapshot {
    match call("network", json!({}), Duration::from_secs(2)).await {
        Ok(value) => NetworkSnapshot {
            wifi: value["wifi"].as_bool().unwrap_or(false),
            address: value["address"].as_str().and_then(|a| a.parse().ok()),
        },
        Err(error) => {
            app_warn!("Network snapshot failed: {error}");
            super::link_support::network_snapshot()
        }
    }
}
/// Close the camera's access point, or turn it off, over Bluetooth.
pub async fn end_session(peripheral_id: &str, power_off: bool) -> bool {
    let characteristic = if power_off {
        uuids::CAMERA_POWER
    } else {
        uuids::NETWORK_TYPE
    };
    call(
        "endSession",
        json!({"id": peripheral_id, "characteristic": characteristic}),
        ANDROID_END_SESSION_BUDGET,
    )
    .await
    .is_ok()
}

/// Whether the default network reaches the Internet over unmetered Wi-Fi.
pub async fn internet_on_wifi() -> bool {
    with_env(|env, class| {
        env.call_static_method(class, "internetOnWifi", "()Z", &[])?
            .z()
    })
    .unwrap_or(false)
}

pub fn load_saved() -> Option<String> {
    with_env(|env, class| {
        let value = env
            .call_static_method(class, "remembered", "()Ljava/lang/String;", &[])?
            .l()?;
        if value.is_null() {
            return Ok(None);
        }
        let value = JString::from(value);
        env.get_string(&value).map(|s| Some(String::from(s)))
    })
    .ok()
    .flatten()
}
pub fn save_saved(text: &str) -> Result<(), String> {
    with_env(|env, class| {
        let value = env.new_string(text)?;
        env.call_static_method(
            class,
            "saveRemembered",
            "(Ljava/lang/String;)V",
            &[JValue::Object(&value)],
        )
        .map(|_| ())
    })
}
/// The link error of a bridge failure. The bridge names its errors by
/// their stable codes (`LinkError::code`). A call without an answer, or a
/// code this build does not know, is a transport that failed without a more
/// specific cause.
fn link_error(error: BridgeError) -> LinkError {
    let BridgeError::Native(code) = error else {
        return LinkError::ConnectionLost;
    };
    LinkError::from_code(&code).unwrap_or_else(|| {
        app_warn!("Unknown bridge error: {code}");
        LinkError::ConnectionLost
    })
}
/// How a connect attempt ended, told to the Java bridge when it is dropped.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Outcome {
    /// Dropped before the flow returned: cancelled, or out of time.
    Dropped,
    Failed,
    Succeeded,
}
struct Attempt {
    outcome: Outcome,
    end: super::AttemptEnd,
}
impl Drop for Attempt {
    fn drop(&mut self) {
        let _ = match self.outcome {
            // Resume the scan the attempt paused.
            Outcome::Succeeded => dispatch(0, "finish", json!({})),
            // A camera the user cancelled is told to close its access point;
            // an attempt that ran out of time leaves it as it is.
            Outcome::Dropped if !self.end.timed_out() => dispatch(
                0,
                "cancel",
                json!({"teardown": true, "network_type": uuids::NETWORK_TYPE}),
            ),
            Outcome::Dropped | Outcome::Failed => dispatch(0, "cancel", json!({})),
        };
    }
}
use crate::domain::connect_policy::platform::{
    ANDROID_BLE_BRIDGE_MARGIN as BLE_BRIDGE_MARGIN, ANDROID_BLE_PAIRING_BUDGET,
    ANDROID_END_SESSION_BUDGET, ANDROID_JOIN_BUDGET, ANDROID_LOCAL_NETWORK_BUDGET,
    JOIN_PERMISSION_TIMEOUT, JOIN_TIMEOUT, LOCAL_NETWORK_REQUEST_TIMEOUT, REASSOCIATE_SETTLE_MIN,
    REASSOCIATE_SETTLE_POLL, REASSOCIATE_SETTLE_TIMEOUT,
};

fn millis(duration: Duration) -> u64 {
    u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)
}

/// The GATT port of one setup over the Java bridge. Each operation is one
/// call on the bridge's radio thread, on the link `bleConnect` opened.
struct AndroidGatt {
    connect: Value,
    /// The link came up: a failed setup closes it.
    connected: bool,
}

impl AndroidGatt {
    fn gatt(
        operation: &'static str,
        data: Value,
        budget: Duration,
    ) -> BoxFut<'static, Result<Value, LinkError>> {
        Box::pin(async move { call(operation, data, budget).await.map_err(link_error) })
    }
}

impl GattPort for AndroidGatt {
    fn connect(&mut self) -> BoxFut<'_, Result<(), LinkError>> {
        let data = self.connect.clone();
        Box::pin(async move {
            Self::gatt("bleConnect", data, ANDROID_BLE_PAIRING_BUDGET).await?;
            self.connected = true;
            Ok(())
        })
    }

    fn read(&mut self, characteristic: &'static str) -> BoxFut<'_, Result<Vec<u8>, LinkError>> {
        let read = Self::gatt(
            "bleRead",
            json!({"uuid": characteristic}),
            ANDROID_BLE_PAIRING_BUDGET,
        );
        Box::pin(async move {
            let value = read.await?;
            STANDARD
                .decode(value.as_str().ok_or(LinkError::ConnectionLost)?)
                .map_err(|_| LinkError::ConnectionLost)
        })
    }

    fn write(
        &mut self,
        characteristic: &'static str,
        value: &'static [u8],
    ) -> BoxFut<'_, Result<(), LinkError>> {
        let data = json!({"uuid": characteristic, "value": STANDARD.encode(value)});
        let write = Self::gatt("bleWrite", data, timing::GATT_TIMEOUT + BLE_BRIDGE_MARGIN);
        Box::pin(async move { write.await.map(|_| ()) })
    }

    fn subscribe(&mut self, characteristic: &'static str) -> BoxFut<'_, Result<(), LinkError>> {
        let data = json!({"uuid": characteristic});
        let subscribe = Self::gatt(
            "bleSubscribe",
            data,
            timing::GATT_TIMEOUT + BLE_BRIDGE_MARGIN,
        );
        Box::pin(async move { subscribe.await.map(|_| ()) })
    }

    fn wait_notify(
        &mut self,
        characteristic: &'static str,
        value: u8,
        timeout: Duration,
    ) -> BoxFut<'_, Result<bool, LinkError>> {
        let data = json!({"uuid": characteristic, "value": value, "timeout_ms": millis(timeout)});
        let wait = Self::gatt("bleWaitNotify", data, timeout + BLE_BRIDGE_MARGIN);
        Box::pin(async move { Ok(wait.await?.as_bool().unwrap_or(false)) })
    }

    fn unsubscribe(&mut self, characteristic: &'static str) {
        let _ = dispatch(0, "bleUnsubscribe", json!({"uuid": characteristic}));
    }

    fn pause(&mut self, duration: Duration) -> BoxFut<'_, ()> {
        Box::pin(nsh_core::prelude::timer(duration))
    }
}

struct AndroidRadio {
    model_hint: CameraModel,
    /// A fresh advertisement says the camera is on: skip the wake write.
    powered_on: bool,
    /// Bluetooth connect timeout and the timeouts it retries.
    ble_budget: (Duration, u32),
}

impl Radio for AndroidRadio {
    fn ble_setup(&mut self, peripheral_id: &str) -> BoxFut<'_, Result<BleSetup, LinkError>> {
        let id = peripheral_id.to_owned();
        let model = self.model_hint;
        let powered_on = self.powered_on;
        let (connect_timeout, timeout_retries) = self.ble_budget;
        Box::pin(async move {
            let mut port = AndroidGatt {
                connect: json!({
                    "id": id,
                    "settle_ms": millis(timing::SCAN_CONNECT_SETTLE),
                    "connect_timeout_ms": millis(connect_timeout),
                    "timeout_retries": timeout_retries,
                    "attempts": timing::BLE_CONNECT_ATTEMPTS,
                    "retry_delay_ms": millis(timing::BLE_CONNECT_RETRY_DELAY),
                    "gatt_timeout_ms": millis(timing::GATT_TIMEOUT),
                    // Watched before the first read of the setup.
                    "power_uuid": uuids::CAMERA_POWER,
                }),
                connected: false,
            };
            let result = run_ble_setup(&mut port, &id, model, powered_on).await;
            if result.is_err() && port.connected {
                // Drop the link and scan again; a cancel still closes the
                // access point over a new link.
                let _ = dispatch(0, "closeLink", json!({}));
            }
            result
        })
    }

    fn wait_foreground(&mut self) -> BoxFut<'_, ()> {
        // Android joins from the background.
        Box::pin(async {})
    }

    fn join_wifi(
        &mut self,
        credentials: &WifiCredentials,
        force: bool,
    ) -> BoxFut<'_, Result<Join, LinkError>> {
        let data = json!({
            "ssid": credentials.ssid,
            "passphrase": credentials.passphrase,
            "force": force,
            "join_timeout_ms": millis(JOIN_TIMEOUT),
            "permission_timeout_ms": millis(JOIN_PERMISSION_TIMEOUT),
            "settle_min_ms": millis(REASSOCIATE_SETTLE_MIN),
            "settle_poll_ms": millis(REASSOCIATE_SETTLE_POLL),
            "settle_timeout_ms": millis(REASSOCIATE_SETTLE_TIMEOUT),
        });
        Box::pin(async move {
            // Permission and network selection each have their own native deadline.
            match call("join", data, ANDROID_JOIN_BUDGET)
                .await
                .map_err(link_error)
            {
                Ok(_) => Ok(Join::Joined),
                Err(error) if error.is_soft_join_failure() => Ok(Join::SoftFailed(error)),
                Err(error) => Err(error),
            }
        })
    }

    fn network(&mut self) -> BoxFut<'_, NetworkSnapshot> {
        Box::pin(network_snapshot())
    }

    fn local_network_access(&mut self) -> BoxFut<'_, LocalNetworkAccess> {
        let data = json!({"request_ms": millis(LOCAL_NETWORK_REQUEST_TIMEOUT)});
        Box::pin(async move {
            // The native request bounds the system dialog itself; a failed
            // check cannot tell.
            match call("localNetwork", data, ANDROID_LOCAL_NETWORK_BUDGET).await {
                Ok(value) if value == "granted" => LocalNetworkAccess::Granted,
                Ok(value) if value == "denied" => LocalNetworkAccess::Denied,
                _ => LocalNetworkAccess::Unknown,
            }
        })
    }
}

pub async fn connect_camera(
    id: &str,
    model: CameraModel,
    options: ConnectOptions,
    on_step: &mut dyn FnMut(ConnectStep),
    end: super::AttemptEnd,
) -> Result<ConnectReport, LinkError> {
    let mut attempt = Attempt {
        outcome: Outcome::Dropped,
        end,
    };
    let mut transport = ServiceTransport(AndroidRadio {
        model_hint: model,
        powered_on: options.advertised_powered_on,
        ble_budget: options.ble_connect_budget(),
    });
    let result = run_connect(&mut transport, id, options, on_step).await;
    attempt.outcome = if result.is_ok() {
        Outcome::Succeeded
    } else {
        Outcome::Failed
    };
    result
}

/// Open this app's details page in Android settings.
pub async fn open_app_settings() {
    if let Err(error) = call("settings", json!({}), Duration::from_secs(5)).await {
        app_warn!("Could not open app settings: {error}");
    }
}

/// Route the socket `fd` over the camera network that the app requested, as
/// `camera_request` does. Without that network the socket keeps the default
/// route.
fn bind_socket(fd: i32) -> Result<(), String> {
    with_env(|env, class| {
        env.call_static_method(class, "bindSocket", "(I)V", &[JValue::Int(fd)])
            .map(|_| ())
    })
}

/// On Android the camera Wi-Fi, which has no internet, is not the default
/// network: the socket goes over the network that the app requested for the
/// camera, as the camera HTTP requests do.
pub fn connect_socket(address: SocketAddr, timeout: Duration) -> io::Result<TcpStream> {
    use std::os::fd::{FromRawFd, OwnedFd};
    // The camera service has an IPv4 address; a development URL may not.
    let SocketAddr::V4(target) = address else {
        return TcpStream::connect_timeout(&address, timeout);
    };
    // SAFETY: `socket` returns a new descriptor or -1.
    let fd = unsafe { libc::socket(libc::AF_INET, libc::SOCK_STREAM | libc::SOCK_CLOEXEC, 0) };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: `fd` is a new descriptor that nothing else owns. Owning it at
    // once closes it on each early return.
    let socket = unsafe { OwnedFd::from_raw_fd(fd) };
    bind_socket(fd).map_err(io::Error::other)?;
    // Linux bounds a blocking connect by the send timeout.
    let send_timeout = libc::timeval {
        tv_sec: timeout.as_secs() as libc::time_t,
        tv_usec: 0,
    };
    // SAFETY: the option value is a `timeval` of the given size.
    let set = unsafe {
        libc::setsockopt(
            fd,
            libc::SOL_SOCKET,
            libc::SO_SNDTIMEO,
            (&raw const send_timeout).cast(),
            size_of::<libc::timeval>() as libc::socklen_t,
        )
    };
    if set != 0 {
        return Err(io::Error::last_os_error());
    }
    let target = libc::sockaddr_in {
        sin_family: libc::AF_INET as libc::sa_family_t,
        sin_port: target.port().to_be(),
        sin_addr: libc::in_addr {
            s_addr: u32::from(*target.ip()).to_be(),
        },
        sin_zero: [0; 8],
    };
    // SAFETY: the address is a `sockaddr_in` of the given size.
    let connected = unsafe {
        libc::connect(
            fd,
            (&raw const target).cast(),
            size_of::<libc::sockaddr_in>() as libc::socklen_t,
        )
    };
    if connected != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(TcpStream::from(socket))
}

pub async fn camera_request(
    method: &str,
    url: String,
    body: Vec<u8>,
    budget: Duration,
    headers: &[(&str, String)],
) -> Result<nsh_core::element::HttpResponse, TransportError> {
    let invalid = |what: &str| TransportError::Failed(format!("Invalid HTTP {what}"));
    let mut header_map = serde_json::Map::new();
    header_map.insert("Cache-Control".into(), json!("no-cache, no-store"));
    for (name, value) in headers {
        header_map.insert((*name).into(), json!(value));
    }
    let value = call(
        "http",
        json!({
            "method": method,
            "url": url,
            "body": STANDARD.encode(body),
            "timeout_ms": budget.as_millis(),
            "headers": header_map,
        }),
        budget,
    )
    .await
    .map_err(|error| match error {
        BridgeError::NoAnswer => TransportError::TimedOut,
        BridgeError::Native(error) => TransportError::Failed(error),
    })?;
    let status = value["status"]
        .as_u64()
        .and_then(|v| u16::try_from(v).ok())
        .ok_or_else(|| invalid("status"))?;
    let response_headers = value["headers"]
        .as_object()
        .map(|h| {
            h.iter()
                .filter_map(|(k, v)| v.as_str().map(|v| (k.clone(), v.to_owned())))
                .collect()
        })
        .unwrap_or_default();
    let body = STANDARD
        .decode(value["body"].as_str().ok_or_else(|| invalid("body"))?)
        .map_err(|_| invalid("body"))?;
    Ok(nsh_core::element::HttpResponse {
        head: nsh_core::platform::HttpHead {
            status,
            status_text: String::new(),
            url,
            redirected: false,
            headers: response_headers,
        },
        body,
    })
}
