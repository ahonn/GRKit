//! The Modules tab with the real store and HTTP transport, against a camera
//! that the test controls.

use std::{
    env, fs,
    path::PathBuf,
    sync::{Arc, Mutex},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use grkit_app::App;
use nsh_core::{
    platform::{HttpBody, HttpRequest, Os},
    time::Clock,
};
use nsh_engine::{CacheLocation, CacheOptions, EngineConfig, Root};
use nsh_testing::{DialogAnswer, Headless, StubNetwork, StubResponse, StubRoute};
use serde_json::{Value, json};

const WAIT: Duration = Duration::from_secs(10);
const HASH: &str = "00112233aabbccdd";
/// A module icon as the camera serves it: a 40 x 40 PNG.
const PNG: &[u8] = include_bytes!("../../modules/grain/tiles/0-module.png");
static ENV_LOCK: Mutex<()> = Mutex::new(());

struct Camera {
    settings: Option<Value>,
    busy_reads: usize,
    capable: bool,
    schema: u64,
    place: &'static str,
    enabled: bool,
    level: i64,
    refuse: Option<(u16, &'static str)>,
}

impl Camera {
    fn new() -> Self {
        Self {
            settings: None,
            busy_reads: 0,
            capable: true,
            schema: 1,
            place: "root",
            enabled: true,
            level: 1,
            refuse: None,
        }
    }

    fn modules(&self) -> Value {
        // A second movable module makes the layout editor available.
        json!({
            "revision": if self.place == "root" { 1 } else { 2 },
            "grkitEnabled": true, "toolbarMax": 4,
            "features": {"looks": self.enabled, "recipes": true},
            "modules": [self.module(), {
                "id": "GLOW", "enabled": true, "status": "running",
                "place": "root", "placeable": true, "orderable": true
            }]
        })
    }

    fn module(&self) -> Value {
        json!({
            "id": "GRAIN", "enabled": self.enabled, "status": "running", "place": self.place, "placeable": true,
            "orderable": true, "values": {"level": self.level},
            "hiddenValues": [], "valueOrder": [], "revision": 2, "later": {"field": true}
        })
    }
}

fn response(status: u16, value: Value) -> StubResponse {
    let mut response = StubResponse::default();
    response.status = status;
    response.body = serde_json::to_vec(&value).unwrap();
    response
}

fn header<'a>(request: &'a HttpRequest, name: &str) -> Option<&'a str> {
    request
        .headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(name))
        .map(|(_, v)| v.as_str())
}

fn answer(camera: &mut Camera, request: &HttpRequest) -> StubResponse {
    let url = request.url.strip_prefix("http://camera.test").unwrap();
    let path = url.split('?').next().unwrap();
    match (request.method.as_str(), path) {
        ("GET", "/v1/ping") => response(200, json!({"protocol": 1, "bootId": "boot-test"})),
        ("GET", "/v1/props") => response(
            200,
            json!({
                "bootId": "boot-test", "cardId": "card-test",
                "camera": {"model": "RICOH GR III", "firmwareVersion": "2.21"},
                "grkit": {"version": "1.7.0"}, "storage": {"state": "ready"},
                "capabilities": {"moduleSettings": {"read": camera.capable, "write": camera.capable}}
            }),
        ),
        ("GET", "/v1/update") => response(
            200,
            json!({"inventory": {"package": {"version": "1.7.0", "modules": [], "effects": [],
                   "left_out": []}, "state": "none"}, "request": null}),
        ),
        ("GET", "/v1/looks") => response(
            200,
            json!({"bootId": "boot-test", "looks": [], "limits": {"loaded": 40, "listed": 64}}),
        ),
        ("GET", "/v1/recipes") => response(
            200,
            json!({"recipes": [], "limits": {"on": 40, "listed": 64}, "bootId": "boot-test"}),
        ),
        ("GET", "/v1/modules/catalog") => {
            let tag = format!("\"{HASH}\"");
            if header(request, "If-None-Match") == Some(tag.as_str()) {
                return response(304, Value::Null);
            }
            response(
                200,
                json!({
                    "schema": camera.schema, "catalog": HASH, "language": "en",
                    "modules": [{"id": "GLOW", "title": "Glow", "settings": []}, {
                        "id": "GRAIN", "title": "Grain", "managed": null, "options": null,
                        "settings": [{"key": "level", "group": null, "label": "Level", "values": [
                            {"value": 0, "label": "Off"}, {"value": 1, "label": "Low"},
                            {"value": 2, "label": "High"}
                        ]}]
                    }]
                }),
            )
        }
        ("GET", "/v1/modules/GRAIN/icon" | "/v1/modules/GLOW/icon") => {
            let mut icon = StubResponse::default();
            icon.status = 200;
            icon.body = PNG.to_vec();
            icon
        }
        ("GET", "/v1/params/settings") if camera.settings.is_some() => {
            if camera.busy_reads > 0 {
                camera.busy_reads -= 1;
                return response(503, json!({"status":503,"code":"runtime_busy"}));
            }
            response(200, json!({"settings":camera.settings}))
        }
        ("PATCH", "/v1/params/settings") => {
            assert_eq!(header(request, "X-GRKit-Boot-Id"), Some("boot-test"));
            let HttpBody::Bytes(body) = &request.body else {
                panic!()
            };
            let patch: Value = serde_json::from_slice(body).unwrap();
            let fields = patch.as_object().unwrap();
            assert_eq!(fields.len(), 1);
            let failure = camera.refuse.take();
            if failure.is_none() || failure == Some((503, "runtime_late")) {
                camera
                    .settings
                    .as_mut()
                    .unwrap()
                    .as_object_mut()
                    .unwrap()
                    .extend(fields.clone());
            }
            let mut reply = match failure {
                Some((status, code)) => response(status, json!({"status":status,"code":code})),
                None => response(200, json!({"settings":camera.settings})),
            };
            reply.delay = Duration::from_millis(600);
            reply
        }
        // A GRKit from before the phone could change its GRKit Settings.
        ("GET", "/v1/params/settings") => {
            response(404, json!({"status": 404, "code": "not_found"}))
        }
        ("GET", "/v1/params/modules") => response(200, camera.modules()),
        ("PUT", "/v1/params/modules/layout") => {
            assert_eq!(header(request, "X-GRKit-Boot-Id"), Some("boot-test"));
            let HttpBody::Bytes(body) = &request.body else {
                panic!("a layout has a body");
            };
            assert_eq!(
                serde_json::from_slice::<Value>(body).unwrap(),
                json!({"toolbar": ["GRAIN"], "root": ["GLOW"], "hidden": []})
            );
            if let Some((status, code)) = camera.refuse.take() {
                return response(status, json!({"status": status, "code": code}));
            }
            camera.place = "toolbar";
            response(200, camera.modules())
        }
        ("PATCH", "/v1/params/modules/GRAIN") => {
            assert_eq!(header(request, "X-GRKit-Boot-Id"), Some("boot-test"));
            if let Some((status, code)) = camera.refuse.take() {
                return response(status, json!({"status": status, "code": code}));
            }
            let HttpBody::Bytes(body) = &request.body else {
                panic!("a change has a body");
            };
            let patch: Value = serde_json::from_slice(body).unwrap();
            if let Some(enabled) = patch["enabled"].as_bool() {
                camera.enabled = enabled;
            } else {
                camera.level = patch["values"]["level"].as_i64().unwrap();
            }
            response(200, camera.module())
        }
        _ => panic!("unexpected request: {} {}", request.method, request.url),
    }
}

/// A phone whose data directory outlives one app start.
struct Phone {
    directory: PathBuf,
}

impl Phone {
    fn new() -> Self {
        unsafe {
            env::remove_var("GRKIT_DEMO");
            env::remove_var("GRKIT_DEMO_SCREEN");
            env::remove_var("GRKIT_DEMO_FAIL");
            env::set_var("GRKIT_CAMERA_URL", "http://camera.test");
            env::set_var("GRKIT_RELEASE_BASE", "https://release.test");
        }
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        Self {
            directory: env::temp_dir().join(format!(
                "grkit-modules-test-{}-{unique}",
                std::process::id()
            )),
        }
    }

    fn start(&self, camera: &Arc<Mutex<Camera>>) -> (Headless, Arc<StubNetwork>) {
        let shared = camera.clone();
        let handler = StubRoute::Handler(Arc::new(move |request, reply| {
            let reply_with = answer(&mut shared.lock().unwrap(), &request);
            reply.send(reply_with);
        }));
        let mut missing = StubResponse::default();
        missing.status = 404;
        let clock = Clock::manual(SystemTime::now());
        let network = Arc::new(
            StubNetwork::new(vec![
                ("GET http://camera.test/*".into(), handler.clone()),
                ("PATCH http://camera.test/*".into(), handler.clone()),
                ("PUT http://camera.test/*".into(), handler.clone()),
                ("POST http://camera.test/*".into(), handler),
                (
                    "GET https://release.test/*".into(),
                    StubRoute::Response(missing),
                ),
            ])
            .with_clock(clock.clone()),
        );
        let mut config =
            EngineConfig::new(Root::of::<App>().translations(grkit_app::translations()));
        config.clock = clock;
        config.environment.os = Os::Web;
        config.data_dir = Some(self.directory.clone());
        config.cache = CacheOptions::at(CacheLocation::Dir(self.directory.join("cache")));
        config.network = Some(network.clone());
        let mut app = Headless::start(config).unwrap();
        app.wait_for_within("label:Disconnect", WAIT).unwrap();
        // The Modules page opens from its row on the camera tab.
        // The camera tab draws its rows again once the Looks read ends.
        app.wait_for_within("Couldn’t read the Film Looks on the camera.", WAIT)
            .unwrap();
        app.press(r"label:/Modules/").unwrap();
        (app, network)
    }
}

impl Drop for Phone {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.directory);
        unsafe {
            env::remove_var("GRKIT_CAMERA_URL");
            env::remove_var("GRKIT_RELEASE_BASE");
        }
    }
}

/// Step the app until `done`, for at most about 5 s.
#[track_caller]
fn until(app: &mut Headless, mut done: impl FnMut() -> bool) {
    for _ in 0..100 {
        if done() {
            return;
        }
        app.wait(Duration::from_millis(50)).unwrap();
    }
    panic!("timed out");
}

fn count(network: &StubNetwork, method: &str, suffix: &str) -> usize {
    network
        .requests()
        .iter()
        .filter(|r| r.method == method && r.url.ends_with(suffix))
        .count()
}

#[test]
fn a_value_waits_for_the_camera_and_the_catalog_comes_from_the_cache() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let phone = Phone::new();
    let camera = Arc::new(Mutex::new(Camera::new()));
    let (mut app, network) = phone.start(&camera);
    app.wait_for_within("text:Grain", WAIT).unwrap();
    // The camera tab reads the catalog at the connect; the page asks again
    // only with the cached version.
    let full_reads = network
        .requests()
        .iter()
        .filter(|r| {
            r.url.ends_with("/v1/modules/catalog?language=en")
                && header(r, "If-None-Match").is_none()
        })
        .count();
    assert_eq!(full_reads, 1);

    app.press("text:Grain").unwrap();
    app.wait_for_within("role:button[Level, Low]", WAIT)
        .unwrap();
    camera.lock().unwrap().refuse = Some((503, "camera_busy"));
    app.on_dialog(|dialog| {
        DialogAnswer::Press(
            if dialog.title.as_deref() == Some("Level") {
                "High"
            } else {
                "OK"
            }
            .into(),
        )
    });
    app.press("role:button[Level, Low]").unwrap();
    for _ in 0..100 {
        if count(&network, "PATCH", "/v1/params/modules/GRAIN") == 1 {
            break;
        }
        app.wait(Duration::from_millis(50)).unwrap();
    }
    app.wait(Duration::from_millis(200)).unwrap();
    assert_eq!(camera.lock().unwrap().level, 1);
    app.wait_for_within("role:button[Level, Low]", WAIT)
        .unwrap();

    app.press("role:button[Level, Low]").unwrap();
    app.wait_for_within("role:button[Level, High]", WAIT)
        .unwrap();
    assert_eq!(camera.lock().unwrap().level, 2);
    drop(app);

    let (mut app, network) = phone.start(&camera);
    app.wait_for_within("text:Grain", WAIT).unwrap();
    app.wait(Duration::from_millis(200)).unwrap();
    let catalog = network
        .requests()
        .into_iter()
        .find(|r| r.url.contains("/v1/modules/catalog"))
        .unwrap();
    assert_eq!(
        header(&catalog, "If-None-Match"),
        Some(format!("\"{HASH}\"").as_str())
    );
    assert_eq!(count(&network, "GET", "/v1/modules/GRAIN/icon"), 0);
}

#[test]
fn an_older_grkit_or_a_newer_catalog_shows_a_message() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let phone = Phone::new();
    let camera = Arc::new(Mutex::new(Camera::new()));
    camera.lock().unwrap().capable = false;
    let (mut app, network) = phone.start(&camera);
    app.wait_for_within("Update GRKit on the Camera", WAIT)
        .unwrap();
    assert_eq!(count(&network, "GET", "/v1/params/modules"), 0);
    drop(app);

    {
        let mut camera = camera.lock().unwrap();
        camera.capable = true;
        camera.schema = 2;
    }
    let (mut app, _network) = phone.start(&camera);
    app.wait_for_within("Update the App", WAIT).unwrap();
}

#[test]
fn settings_wait_for_a_late_write_and_reconcile_before_sending_the_next() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let phone = Phone::new();
    let mut state = Camera::new();
    state.settings = Some(json!({"batteryPercent":false,"playbackIcons":false}));
    state.refuse = Some((503, "runtime_late"));
    let camera = Arc::new(Mutex::new(state));
    let (mut app, network) = phone.start(&camera);
    app.answer_dialogs_myself();
    app.press("role:button[Settings]").unwrap();
    app.wait_for_within("Display Settings", WAIT).unwrap();
    app.press("Display Settings").unwrap();
    app.wait_for_within("Battery Percentage", WAIT).unwrap();
    camera.lock().unwrap().busy_reads = 1;
    app.press("role:switch[Battery Percentage]").unwrap();
    app.press("role:switch[Effect Icons in Playback]").unwrap();
    assert_eq!(count(&network, "PATCH", "/v1/params/settings"), 1);
    for _ in 0..40 {
        app.wait(Duration::from_millis(50)).unwrap();
    }
    let requests = network.requests();
    let actions: Vec<_> = requests
        .iter()
        .filter(|r| r.url.ends_with("/v1/params/settings"))
        .map(|r| r.method.as_str())
        .skip_while(|m| *m != "PATCH")
        .collect();
    assert_eq!(actions, ["PATCH", "GET", "GET", "PATCH"]);
    assert_eq!(
        camera.lock().unwrap().settings,
        Some(json!({"batteryPercent":true,"playbackIcons":true}))
    );
    // The read found the late change made: nothing to tell.
    assert!(app.pending_dialog().is_none());
}

#[test]
fn a_refused_or_unmade_setting_tells_once_and_the_queue_goes_on() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let phone = Phone::new();
    let mut state = Camera::new();
    state.settings = Some(json!({"batteryPercent":false,"playbackIcons":false}));
    state.refuse = Some((503, "camera_busy"));
    let camera = Arc::new(Mutex::new(state));
    let (mut app, network) = phone.start(&camera);
    app.answer_dialogs_myself();
    app.press("role:button[Settings]").unwrap();
    app.wait_for_within("Display Settings", WAIT).unwrap();
    app.press("Display Settings").unwrap();
    app.wait_for_within("Battery Percentage", WAIT).unwrap();
    app.press("role:switch[Battery Percentage]").unwrap();
    app.press("role:switch[Effect Icons in Playback]").unwrap();
    let refused = next_alert(&mut app);
    until(&mut app, || {
        count(&network, "PATCH", "/v1/params/settings") == 2
    });
    // A busy runtime leaves the result unknown, and the read finds it unmade.
    camera.lock().unwrap().refuse = Some((503, "runtime_busy"));
    let reads = count(&network, "GET", "/v1/params/settings");
    app.press("role:switch[Battery Percentage]").unwrap();
    let unmade = next_alert(&mut app);
    assert!(count(&network, "GET", "/v1/params/settings") > reads);
    assert_eq!(
        [refused.as_str(), unmade.as_str()],
        ["Couldn’t Change the Setting"; 2]
    );
    assert_eq!(
        camera.lock().unwrap().settings,
        Some(json!({"batteryPercent":false,"playbackIcons":true}))
    );
}

/// The title of the next alert, which the person closes with OK.
#[track_caller]
fn next_alert(app: &mut Headless) -> String {
    for _ in 0..100 {
        if app.pending_dialog().is_some() {
            break;
        }
        app.wait(Duration::from_millis(50)).unwrap();
    }
    let title = app
        .pending_dialog()
        .unwrap()
        .title
        .clone()
        .unwrap_or_default();
    app.answer_dialog(DialogAnswer::Press("OK".into())).unwrap();
    title
}

#[test]
fn a_changed_camera_context_drops_pending_settings() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let phone = Phone::new();
    let mut state = Camera::new();
    state.settings = Some(json!({"batteryPercent":false,"playbackIcons":false}));
    state.refuse = Some((409, "context_changed"));
    let camera = Arc::new(Mutex::new(state));
    let (mut app, network) = phone.start(&camera);
    app.on_dialog(|_| DialogAnswer::Press("OK".into()));
    app.press("role:button[Settings]").unwrap();
    app.wait_for_within("Display Settings", WAIT).unwrap();
    app.press("Display Settings").unwrap();
    app.wait_for_within("Battery Percentage", WAIT).unwrap();
    app.press("role:switch[Battery Percentage]").unwrap();
    app.press("role:switch[Effect Icons in Playback]").unwrap();
    for _ in 0..40 {
        app.wait(Duration::from_millis(50)).unwrap();
    }
    assert_eq!(count(&network, "PATCH", "/v1/params/settings"), 1);
    assert!(count(&network, "GET", "/v1/params/settings") >= 2);
    assert_eq!(
        camera.lock().unwrap().settings,
        Some(json!({"batteryPercent":false,"playbackIcons":false}))
    );
}

#[test]
fn changing_enable_refreshes_the_feature_tabs_after_confirmation() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let phone = Phone::new();
    let camera = Arc::new(Mutex::new(Camera::new()));
    let (mut app, network) = phone.start(&camera);
    app.wait_for_within("text:Grain", WAIT).unwrap();
    app.press("text:Grain").unwrap();
    let toggle = "role:switch[Enable]";
    let tab = "role:button[Film Looks]";
    app.wait_for_within(toggle, WAIT).unwrap();
    app.wait_for_within(tab, WAIT).unwrap();
    app.press(toggle).unwrap();
    for _ in 0..100 {
        app.wait(Duration::from_millis(50)).unwrap();
        if app.wait_for_within(tab, Duration::from_millis(5)).is_err() {
            break;
        }
    }
    assert!(!camera.lock().unwrap().enabled);
    assert!(
        app.wait_for_within(tab, Duration::from_millis(100))
            .is_err()
    );
    app.press(toggle).unwrap();
    app.wait_for_within(tab, WAIT).unwrap();
    assert!(camera.lock().unwrap().enabled);
    assert_eq!(count(&network, "PATCH", "/v1/params/modules/GRAIN"), 2);
}

#[test]
fn a_refused_layout_rolls_back_and_the_next_edit_can_save() {
    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let phone = Phone::new();
    let camera = Arc::new(Mutex::new(Camera::new()));
    let (mut app, network) = phone.start(&camera);
    app.wait_for_within("text:Grain", WAIT).unwrap();
    app.on_dialog(|d| {
        DialogAnswer::Press(
            if d.title.as_deref() == Some("Grain") {
                "Move to ADJ"
            } else {
                "OK"
            }
            .into(),
        )
    });
    camera.lock().unwrap().refuse = Some((503, "camera_busy"));
    // The first Done is refused. The next edit must begin with the original layout.
    for n in 0..2 {
        app.wait_for_within("role:button[Edit]", WAIT).unwrap();
        app.press("role:button[Edit]").unwrap();
        app.wait_for_within("ADJ · 0/4", WAIT).unwrap();
        app.press("text:Grain").unwrap();
        app.wait_for_within("ADJ · 1/4", WAIT).unwrap();
        assert_eq!(count(&network, "PUT", "/v1/params/modules/layout"), n);
        app.press("role:button[Done]").unwrap();
        app.wait_for_within("role:button[Edit]", WAIT).unwrap();
        assert_eq!(count(&network, "PUT", "/v1/params/modules/layout"), n + 1);
    }
    assert_eq!(camera.lock().unwrap().place, "toolbar");
    app.press("role:button[Edit]").unwrap();
    app.wait_for_within("ADJ · 1/4", WAIT).unwrap();
}
