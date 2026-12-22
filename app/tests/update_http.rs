//! Real store and HTTP transport with a camera journal controlled by the test.
use std::{
    env,
    ffi::OsString,
    fs,
    path::PathBuf,
    sync::{Arc, Mutex},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

mod support;

use grkit_app::App;
use nsh_core::{
    platform::{HttpBody, HttpRequest, Os},
    time::Clock,
};
use nsh_engine::{CacheLocation, CacheOptions, EngineConfig, Root};
use nsh_testing::{DialogAnswer, Headless, StubNetwork, StubResponse, StubRoute};
use serde_json::json;
use support::phone::wait_for_sheet_closed;

const WAIT: Duration = Duration::from_secs(10);
static ENV_LOCK: Mutex<()> = Mutex::new(());

struct TestEnvironment {
    previous: Vec<(&'static str, Option<OsString>)>,
    directory: PathBuf,
}
impl TestEnvironment {
    fn new() -> Self {
        let changes = [
            ("GRKIT_DEMO", None),
            ("GRKIT_DEMO_SCREEN", None),
            ("GRKIT_DEMO_FAIL", None),
            ("GRKIT_CAMERA_URL", Some("http://camera.test")),
            ("GRKIT_RELEASE_BASE", Some("https://release.test")),
        ];
        let previous = changes
            .iter()
            .map(|(key, _)| (*key, env::var_os(key)))
            .collect();
        for (key, value) in changes {
            unsafe {
                match value {
                    Some(value) => env::set_var(key, value),
                    None => env::remove_var(key),
                }
            }
        }
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let directory =
            env::temp_dir().join(format!("grkit-update-test-{}-{unique}", std::process::id()));
        Self {
            previous,
            directory,
        }
    }
}
impl Drop for TestEnvironment {
    fn drop(&mut self) {
        for (key, value) in &self.previous {
            unsafe {
                match value {
                    Some(value) => env::set_var(key, value),
                    None => env::remove_var(key),
                }
            }
        }
        let _ = fs::remove_dir_all(&self.directory);
    }
}

struct Camera {
    version: &'static str,
    journal: &'static str,
    /// The update request that waits on the camera.
    request_id: Option<String>,
    /// The card is busy: the update resource answers 503.
    update_busy: bool,
}

fn json_response(body: serde_json::Value) -> StubResponse {
    let mut response = StubResponse::default();
    response.status = 200;
    response.body = serde_json::to_vec(&body).unwrap();
    response
}

/// A software request names the camera start and nothing else, and has no
/// body.
fn require_context(request: &HttpRequest) {
    let header = |name: &str| {
        request
            .headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    };
    assert_eq!(
        header("X-GRKit-Boot-Id"),
        Some("boot-test"),
        "mutation requires matching boot id"
    );
    for removed in [
        "X-GRKit-Request-Id",
        "X-GRKit-Card-Id",
        "X-GRKit-Content-SHA256",
        "If-Match",
    ] {
        assert_eq!(header(removed), None, "{removed} is not sent");
    }
    assert!(request_body(request).is_empty(), "no body");
}

fn summary(id: &str, status: &str, phase: &str) -> serde_json::Value {
    json!({
        "requestId": id,
        "domain": "update",
        "bootId": "boot-test",
        "cardId": "card-test",
        "status": status,
        "phase": phase,
        "progress": null,
        "cancellable": status == "running",
        "requiredAction": if phase == "awaitingConfirmation" { json!("confirmOnCamera") } else { json!(null) },
        "packageSha256": "0".repeat(64),
        "result": null,
        "error": null
    })
}

fn request_body(request: &HttpRequest) -> &[u8] {
    match &request.body {
        HttpBody::Bytes(bytes) => bytes,
        HttpBody::Empty => &[],
        HttpBody::Stream => panic!("unexpected streamed body"),
    }
}

fn start_phone(
    environment: &TestEnvironment,
    camera: Camera,
) -> (Headless, Arc<Mutex<Camera>>, Arc<StubNetwork>) {
    start_phone_with_delay(environment, camera, Duration::ZERO)
}

fn index_reads(network: &StubNetwork) -> usize {
    network
        .requests()
        .iter()
        .filter(|r| r.method == "GET" && r.url.ends_with("/release/index.json"))
        .count()
}

fn camera() -> Camera {
    Camera {
        version: "1.7.0",
        journal: "none",
        request_id: None,
        update_busy: false,
    }
}

/// The phone saves what it updates before it sends the package. Here the
/// answer to `PUT /v1/update` did not arrive, and the update waits on the
/// camera for its confirmation.
fn start_phone_after_a_lost_answer(
    environment: &TestEnvironment,
) -> (Headless, Arc<Mutex<Camera>>, Arc<StubNetwork>) {
    // The engine's data folder is the app's own.
    let data = environment.directory.clone();
    fs::create_dir_all(&data).unwrap();
    fs::write(
        data.join("pending_update.json"),
        r#"{"camera_id":"dev-url","kind":"Install","baseline":"1.7.0","target":"1.8.0"}"#,
    )
    .unwrap();
    start_phone(
        environment,
        Camera {
            journal: "waiting",
            request_id: Some("request-test".into()),
            ..camera()
        },
    )
}

fn sent_packages(network: &StubNetwork) -> usize {
    network
        .requests()
        .iter()
        .filter(|r| r.method == "PUT" && r.url.ends_with("/v1/update"))
        .count()
}

fn start_phone_with_delay(
    environment: &TestEnvironment,
    camera: Camera,
    delay: Duration,
) -> (Headless, Arc<Mutex<Camera>>, Arc<StubNetwork>) {
    start_phone_with_delays(environment, camera, delay, Duration::ZERO)
}

fn start_phone_with_delays(
    environment: &TestEnvironment,
    camera: Camera,
    delay: Duration,
    release_delay: Duration,
) -> (Headless, Arc<Mutex<Camera>>, Arc<StubNetwork>) {
    let camera = Arc::new(Mutex::new(camera));
    let handler_camera = camera.clone();
    let handler = StubRoute::Handler(Arc::new(move |request, reply| {
        let mut camera = handler_camera.lock().unwrap();
        // A camera without GRKit settings, as the app reads them at a connect.
        if request.url == "http://camera.test/v1/params/settings" {
            let mut missing = json_response(json!({"status": 404, "code": "not_found"}));
            missing.status = 404;
            reply.send(missing);
            return;
        }
        if camera.update_busy && request.url == "http://camera.test/v1/update" {
            let mut busy = json_response(json!({"status": 503, "code": "card_unavailable"}));
            busy.status = 503;
            reply.send(busy);
            return;
        }
        let body = match (request.method.as_str(), request.url.as_str()) {
            ("GET", "http://camera.test/v1/props") => json!({
                "bootId": "boot-test",
                "cardId": "card-test",
                "camera": {"model": "RICOH GR III", "firmwareVersion": "2.21"},
                "grkit": {"version": camera.version},
                "storage": {"state": "ready", "writable": true, "freeBytes": 1_000_000_000u64},
                "runtime": {"state": "ready", "busyReason": null},
                "writeAccess": {"allowed": true, "reason": null},
                "capabilities": {
                    "looks": {"read": true, "write": true},
                    "recipes": {"read": false, "write": false},
                    "moduleSettings": {"read": false, "write": false}
                },
                "limits": {},
                "activeRequests": []
            }),
            ("GET", "http://camera.test/v1/ping") => json!({"protocol": 1, "bootId": "boot-test"}),
            ("GET", "http://camera.test/v1/update") => json!({
                "inventory": {
                    "package": {
                        "version": camera.version,
                        "modules": [],
                        "effects": [],
                        "left_out": []
                    },
                    "contentHashes": {},
                    "state": camera.journal
                },
                "request": camera.request_id.as_ref().map(|id| summary(
                    id,
                    "running",
                    if camera.journal == "confirmed" { "awaitingRestart" } else { "awaitingConfirmation" }
                ))
            }),
            // The camera tab reads the Looks after a connect.
            ("GET", "http://camera.test/v1/looks") => json!({
                "looks": [],
                "counts": {"loaded": 0},
                "limits": {"loadedLooks": 40, "listedLooks": 64},
                "bootId": "boot-test",
                "cardId": "card-test"
            }),
            // And the recipes, for the current recipe.
            ("GET", "http://camera.test/v1/recipes") => json!({
                "recipes": [],
                "limits": {"on": 40, "listed": 64},
                "bootId": "boot-test"
            }),
            ("POST", "http://camera.test/v1/device/wlan/finish") => json!({"errCode": 200}),
            ("POST", "http://camera.test/v1/device/finish") => json!({"errCode": 200}),
            ("POST", "http://camera.test/v1/update/cancel") => {
                require_context(&request);
                let id = camera.request_id.take().expect("an update waits");
                camera.journal = "none";
                summary(&id, "cancelled", "completed")
            }
            _ => panic!(
                "unexpected camera request: {} {}",
                request.method, request.url
            ),
        };
        let mut response = json_response(body);
        response.delay = delay;
        reply.send(response);
    }));
    let mut release_missing = StubResponse::default();
    release_missing.status = 404;
    release_missing.body = b"not published".to_vec();
    release_missing.delay = release_delay;
    // A manual clock: the waits of the update (the camera's start, the
    // release index's timeout) pass as fast as the app gets through them.
    let clock = Clock::manual(SystemTime::now());
    let network = Arc::new(
        StubNetwork::new([
            ("GET http://camera.test/*".into(), handler.clone()),
            ("PUT http://camera.test/*".into(), handler.clone()),
            ("POST http://camera.test/*".into(), handler),
            (
                "GET https://release.test/*".into(),
                StubRoute::Response(release_missing),
            ),
        ])
        .with_clock(clock.clone()),
    );
    let mut config = EngineConfig::new(Root::of::<App>().translations(grkit_app::translations()));
    config.environment.os = Os::Web;
    config.data_dir = Some(environment.directory.clone());
    config.cache = CacheOptions::at(CacheLocation::Dir(environment.directory.join("cache")));
    config.network = Some(network.clone());
    config.clock = clock;
    let app = Headless::start(config).unwrap();
    (app, camera, network)
}

/// Longer than the wait for a camera in standby.
const MANUAL_RESTART_WAIT: Duration = Duration::from_secs(40);

#[test]
fn an_update_whose_answer_was_lost_is_found_on_the_camera_and_completes() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let environment = TestEnvironment::new();
    let (mut app, camera, network) = start_phone_after_a_lost_answer(&environment);
    // The update found on the camera shows first on the camera tab's
    // Updates row.
    let to_confirm = "GRKit 1.8.0 Waiting to Confirm";
    app.wait_for_within(to_confirm, WAIT).unwrap();
    app.press(to_confirm).unwrap();
    // The update sheet opens at its step: what to do on the camera.
    app.wait_for_within("Choose MOD at the end of the list, then Update 1.8.0", WAIT)
        .unwrap();
    camera.lock().unwrap().journal = "confirmed";
    app.wait_for_within("GRKit 1.8.0 Ready to Install", WAIT)
        .unwrap();
    {
        let mut camera = camera.lock().unwrap();
        camera.journal = "none";
        camera.version = "1.8.0";
        camera.request_id = None;
    }
    // No camera answers in standby, so the person restarts it.
    app.press("Restart Camera").unwrap();
    app.wait_for_within(
        "Turn the camera off and on, then tap Reconnect.",
        MANUAL_RESTART_WAIT,
    )
    .unwrap();
    // The camera refuses to cancel an update that it confirmed.
    app.wait_for_gone("Cancel Update", WAIT).unwrap();
    app.press("Reconnect").unwrap();
    // The open sheet ends with the new version.
    app.wait_for_within("GRKit 1.8.0 Is Installed on the Camera", WAIT)
        .unwrap();
    // The phone read the update resource instead of sending again.
    assert_eq!(sent_packages(&network), 0);
}

#[test]
fn a_confirmed_update_ends_when_the_props_name_its_version_and_the_card_is_busy() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let environment = TestEnvironment::new();
    let (mut app, camera, _) = start_phone_after_a_lost_answer(&environment);
    let to_confirm = "GRKit 1.8.0 Waiting to Confirm";
    app.wait_for_within(to_confirm, WAIT).unwrap();
    app.press(to_confirm).unwrap();
    camera.lock().unwrap().journal = "confirmed";
    app.wait_for_within("GRKit 1.8.0 Ready to Install", WAIT)
        .unwrap();
    // The camera starts on the new version, and its card stays busy.
    {
        let mut camera = camera.lock().unwrap();
        camera.journal = "none";
        camera.version = "1.8.0";
        camera.request_id = None;
        camera.update_busy = true;
    }
    app.press("Restart Camera").unwrap();
    app.wait_for_within(
        "Turn the camera off and on, then tap Reconnect.",
        MANUAL_RESTART_WAIT,
    )
    .unwrap();
    app.press("Reconnect").unwrap();
    app.wait_for_within("GRKit 1.8.0 Is Installed on the Camera", WAIT)
        .unwrap();
}

#[test]
fn a_connect_after_a_restart_by_hand_waits_for_grkit_to_start() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let environment = TestEnvironment::new();
    let (mut app, camera, _) = start_phone_after_a_lost_answer(&environment);
    let to_confirm = "GRKit 1.8.0 Waiting to Confirm";
    app.wait_for_within(to_confirm, WAIT).unwrap();
    app.press(to_confirm).unwrap();
    camera.lock().unwrap().journal = "confirmed";
    app.wait_for_within("GRKit 1.8.0 Ready to Install", WAIT)
        .unwrap();
    app.press("Restart Manually").unwrap();
    // The camera tab's root, where the camera connects.
    app.press("Camera").unwrap();
    app.wait_for_within("label:Disconnect", WAIT).unwrap();
    app.on_dialog(|_| DialogAnswer::Press("Disconnect".into()));
    app.press("label:Disconnect").unwrap();
    app.wait_for_within("role:button[Connect]", WAIT).unwrap();
    // The camera starts on the new version, and GRKit's service is not up
    // yet when the camera tab connects.
    {
        let mut camera = camera.lock().unwrap();
        camera.journal = "none";
        camera.version = "";
        camera.request_id = None;
    }
    app.press("role:button[Connect] >> nth=0").unwrap();
    app.wait_for_within("Restarting the Camera", MANUAL_RESTART_WAIT)
        .unwrap();
    // The update waits for the service instead of saying it failed.
    app.wait(Duration::from_secs(5)).unwrap();
    app.wait_for_within("Restarting the Camera", WAIT).unwrap();
    camera.lock().unwrap().version = "1.8.0";
    app.wait_for_within(
        "GRKit 1.8.0 Is Installed on the Camera",
        MANUAL_RESTART_WAIT,
    )
    .unwrap();
}

#[test]
fn a_confirmed_update_that_leaves_the_version_says_it_did_not_install() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let environment = TestEnvironment::new();
    let (mut app, camera, _) = start_phone_after_a_lost_answer(&environment);
    let to_confirm = "GRKit 1.8.0 Waiting to Confirm";
    app.wait_for_within(to_confirm, WAIT).unwrap();
    app.press(to_confirm).unwrap();
    camera.lock().unwrap().journal = "confirmed";
    app.wait_for_within("GRKit 1.8.0 Ready to Install", WAIT)
        .unwrap();
    // The journal ends at the version the camera had.
    {
        let mut camera = camera.lock().unwrap();
        camera.journal = "none";
        camera.request_id = None;
    }
    app.wait_for_within("The Update Didn’t Install", WAIT)
        .unwrap();
    app.wait_for_within(
        "The camera still runs GRKit 1.7.0. Try the update again.",
        WAIT,
    )
    .unwrap();
}

#[test]
fn a_confirmed_update_waits_while_the_card_does_not_tell_its_version() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let environment = TestEnvironment::new();
    let (mut app, camera, _) = start_phone_after_a_lost_answer(&environment);
    let to_confirm = "GRKit 1.8.0 Waiting to Confirm";
    app.wait_for_within(to_confirm, WAIT).unwrap();
    app.press(to_confirm).unwrap();
    camera.lock().unwrap().journal = "confirmed";
    app.wait_for_within("GRKit 1.8.0 Ready to Install", WAIT)
        .unwrap();
    // Early in the next start the card does not give the version yet.
    {
        let mut camera = camera.lock().unwrap();
        camera.journal = "none";
        camera.version = "";
        camera.request_id = None;
    }
    app.wait(Duration::from_secs(5)).unwrap();
    assert!(
        app.wait_for_within("The Update Didn’t Install", Duration::from_millis(10))
            .is_err()
    );
    camera.lock().unwrap().version = "1.8.0";
    app.wait_for_within("GRKit 1.8.0 Is Installed on the Camera", WAIT)
        .unwrap();
}

#[test]
fn an_update_of_another_camera_keeps_this_cameras_waiting_update_closed() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let environment = TestEnvironment::new();
    fs::create_dir_all(&environment.directory).unwrap();
    fs::write(
        environment.directory.join("pending_update.json"),
        r#"{"camera_id":"another-camera","kind":"Install","baseline":"1.7.0","target":"1.8.0"}"#,
    )
    .unwrap();
    // Another phone sent the update that waits on this camera.
    let (mut app, _, _) = start_phone(
        &environment,
        Camera {
            journal: "waiting",
            request_id: Some("request-test".into()),
            ..camera()
        },
    );
    let to_confirm = "label:/Waiting to Confirm/";
    app.wait_for_within(to_confirm, WAIT).unwrap();
    app.press(to_confirm).unwrap();
    // No sheet whose steps nothing follows: the phone says why.
    app.wait_for_within(
        "An earlier update isn’t finished. Reconnect to that camera first.",
        WAIT,
    )
    .unwrap();
    app.wait_for_gone("Choose Execute", WAIT).unwrap();
}

#[test]
fn cancelling_an_update_posts_cancel_and_verifies_the_camera_journal() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let environment = TestEnvironment::new();
    let (mut app, camera, network) = start_phone_after_a_lost_answer(&environment);
    // The update found on the camera shows first on the camera tab's
    // Updates row.
    let to_confirm = "GRKit 1.8.0 Waiting to Confirm";
    app.wait_for_within(to_confirm, WAIT).unwrap();
    app.press(to_confirm).unwrap();
    app.wait_for_within("Choose Execute", WAIT).unwrap();
    app.on_dialog(|_| DialogAnswer::Press("Cancel Update".into()));
    app.press("role:button[Cancel Update]").unwrap();
    app.wait_for_gone("Choose Execute", WAIT).unwrap();
    // The camera tab no longer offers the cancelled update.
    app.wait_for_gone("GRKit 1.8.0 Waiting to Confirm", WAIT)
        .unwrap();
    let requests = network.requests();
    let cancellation = requests
        .iter()
        .position(|r| r.method == "POST" && r.url.ends_with("/v1/update/cancel"))
        .expect("cancel must reach the camera");
    assert!(
        requests[cancellation + 1..]
            .iter()
            .any(|r| r.method == "GET" && r.url.ends_with("/v1/update")),
        "cancel must verify the resulting journal"
    );
    assert_eq!(camera.lock().unwrap().journal, "none");
    assert_eq!(sent_packages(&network), 0);
}

#[test]
fn automatic_connection_starts_with_a_local_placeholder() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let environment = TestEnvironment::new();
    let (mut app, _, _) =
        start_phone_with_delay(&environment, camera(), Duration::from_millis(300));
    // The connected page's layout, with nothing read yet.
    app.wait_for("label:Updates, Reading…").unwrap();
    app.wait_for_gone("Add Your Camera", WAIT).unwrap();
    app.wait_for_gone("Connecting to RICOH GR III", WAIT)
        .unwrap();
    app.wait_for_within("label:Disconnect", WAIT).unwrap();
}

#[test]
fn a_check_that_a_reconnect_overtakes_runs_again() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let environment = TestEnvironment::new();
    let (mut app, _, network) = start_phone_with_delays(
        &environment,
        camera(),
        Duration::ZERO,
        Duration::from_millis(1500),
    );
    app.wait_for_within("label:Disconnect", WAIT).unwrap();
    app.on_dialog(|_| DialogAnswer::Press("Disconnect".into()));
    app.press("label:Disconnect").unwrap();
    // The saved camera can show Updates again once its check ends.
    app.wait_for_within("Not Connected", WAIT).unwrap();
    // The saved camera's Connect; the Connect tab comes after it.
    app.press("role:button[Connect] >> nth=0").unwrap();
    app.wait_for_within("label:Disconnect", WAIT).unwrap();
    for _ in 0..100 {
        if index_reads(&network) >= 2 {
            break;
        }
        app.wait(Duration::from_millis(100)).unwrap();
    }
    assert_eq!(index_reads(&network), 2);
    // A failed check does not make the camera tab say it is up to date.
    app.wait_for_gone("GRKit on the camera is up to date", WAIT)
        .unwrap();
    wait_for_sheet_closed(&mut app);
    app.press("label:/^Updates/").unwrap();
    // The page ends in a state with a way forward, not in a spinner.
    app.wait_for_within("Couldn’t check for updates", WAIT)
        .unwrap();
    app.wait_for_within("role:button[Try Again]", WAIT).unwrap();
    // The site answered with an error: no advice about cellular data.
    app.wait_for_within("grkit.app isn’t responding. Try again later.", WAIT)
        .unwrap();
}
