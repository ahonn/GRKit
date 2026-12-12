//! The v1 resources: the reply of a request, and the service that answers
//! each route (`route::Route`).
use crate::update::{
    JournalState, SoftwareContext, SoftwarePhase, SoftwareRequest, SoftwareStatus,
};
use crate::{
    changes::{Changed, Changes},
    protocol::{Problem, ProblemCode},
    route::Route,
    Env, Request,
};
use grkit_protocol::{
    props::{Access, Capabilities, PropsCamera, PropsGrkit, PropsResponse, PropsStorage},
    update::{
        RequestError, RequestPhase, RequestResult, RequestStatus, RequiredAction,
        SoftwareRequestSummary, UpdateResource,
    },
};
use serde_json::{json, Value};

pub struct Reply {
    pub status: u16,
    pub body: Vec<u8>,
    headers: Vec<(String, String)>,
}
impl Reply {
    pub fn json(status: u16, body: Value) -> Self {
        Self {
            status,
            body: serde_json::to_vec(&body).expect("JSON value"),
            headers: vec![
                (
                    "Content-Type".into(),
                    if status >= 400 {
                        "application/problem+json"
                    } else {
                        "application/json"
                    }
                    .into(),
                ),
                ("Cache-Control".into(), "no-store".into()),
            ],
        }
    }
    /// A reply without a body, such as 204.
    pub fn empty(status: u16) -> Self {
        Self {
            status,
            body: Vec::new(),
            headers: vec![("Cache-Control".into(), "no-store".into())],
        }
    }
    pub fn binary(status: u16, body: Vec<u8>, content_type: &str) -> Self {
        Self {
            status,
            body,
            headers: vec![("Cache-Control".into(), "no-cache".into())],
        }
        .header("Content-Type", content_type.to_owned())
    }
    /// The value of a response header.
    #[cfg(test)]
    pub(crate) fn header_value(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }
    /// The JSON body of the reply.
    #[cfg(test)]
    pub(crate) fn value(&self) -> Value {
        serde_json::from_slice(&self.body).expect("a JSON body")
    }
    /// The code of a problem reply, or an empty text.
    #[cfg(test)]
    pub(crate) fn code(&self) -> String {
        self.value()["code"].as_str().unwrap_or("").to_owned()
    }
    pub fn header(mut self, name: &str, value: String) -> Self {
        if name.is_empty()
            || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            || value.bytes().any(|b| b < 32 || b == 127)
        {
            return Self::problem(Problem::new(
                500,
                ProblemCode::InvalidResponseHeader,
                "The server could not construct a response header.",
            ));
        }
        self.headers
            .retain(|(key, _)| !key.eq_ignore_ascii_case(name));
        self.headers.push((name.to_owned(), value));
        self
    }
    /// A problem with the code of its status (`crate::error_code`).
    pub fn error(status: u16, detail: &str) -> Self {
        Self::problem(Problem::new(status, crate::error_code(status), detail))
    }
    pub fn problem(problem: Problem) -> Self {
        Self::json(
            problem.status,
            serde_json::to_value(crate::protocol::Document::of(&problem)).expect("problem JSON"),
        )
    }
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut head = format!(
            "HTTP/1.1 {} {}\r\nContent-Length: {}\r\nConnection: close\r\n",
            self.status,
            crate::reason(self.status),
            self.body.len()
        );
        for (name, value) in &self.headers {
            head.push_str(&format!("{name}: {value}\r\n"));
        }
        head.push_str("\r\n");
        let mut bytes = head.into_bytes();
        bytes.extend_from_slice(&self.body);
        bytes
    }
}

pub struct Service {
    pub changes: Changes,
    pub boot_id: String,
    card_identity: fn(&std::path::Path) -> anyhow::Result<String>,
    request_id: fn() -> anyhow::Result<String>,
    looks: crate::resources::Resources,
    photos: crate::photos::Photos,
    /// The recipe family of the camera, once its API answered: the model
    /// does not change while the service runs.
    family: std::sync::OnceLock<Option<grkit_core::recipes::Family>>,
    /// What the last props read from the card (`props_from_last_read`).
    card_props: std::sync::Mutex<Option<CardProps>>,
}
/// What the props read from the card.
#[derive(Clone)]
struct CardProps {
    readable: bool,
    version: Option<String>,
    active: Option<SoftwareRequestSummary>,
}
impl Service {
    pub fn new(boot_id: String) -> Self {
        Self::with_runtime_backend(
            boot_id,
            Box::new(crate::runtime_backend::UnavailableBackend),
        )
    }
    pub fn with_runtime_backend(
        boot_id: String,
        backend: Box<dyn crate::runtime_backend::RuntimeBackend>,
    ) -> Self {
        Self {
            changes: Changes::default(),
            card_identity: crate::identity::session_card_id,
            request_id: crate::identity::request_id,
            looks: crate::resources::Resources::new(backend),
            photos: crate::photos::Photos::default(),
            family: std::sync::OnceLock::new(),
            card_props: std::sync::Mutex::new(None),
            boot_id,
        }
    }
    /// The identity of the card: its marker file (`identity::card_id`).
    pub fn current_card_id(&self, root: &std::path::Path) -> anyhow::Result<String> {
        (self.card_identity)(root)
    }
    /// The count of setting changes of the running camera, for the change
    /// stream (`changes`). None while the service has no session with it.
    pub fn setting_changes(&self) -> Option<u32> {
        self.looks.state_changes()
    }
    /// Mark the service as running or stopped for the camera, whose resident
    /// loader starts and stops it with the access point.
    pub fn announce(&self, running: bool) -> bool {
        self.looks.announce(running)
    }
    pub fn handle(&self, request: &Request, body: &[u8], env: &Env<'_>) -> Reply {
        let reply = self.answer(request, body, env);
        // The card drops its summary after its own writes. The Looks, the
        // recipes, and the camera's runtime change the card in other ways:
        // only a request that is not a read can change it.
        if request.method != "GET" {
            env.card.forget_summary();
        }
        reply
    }
    fn answer(&self, request: &Request, body: &[u8], env: &Env<'_>) -> Reply {
        let method = request.method.as_str();
        let Some(route) = Route::parse(&request.path) else {
            return not_found();
        };
        if !route.methods().contains(&method) {
            return Reply::problem(Problem::new(
                405,
                ProblemCode::MethodNotAllowed,
                "This method is not supported for the resource.",
            ));
        }
        if method != "GET" {
            if let Err(reply) = self.admit(&route, request, env) {
                return reply;
            }
        }
        match &route {
            Route::Ping => Reply::json(
                200,
                json!({"protocol":crate::PROTOCOL,"bootId":self.boot_id}),
            ),
            // The transport keeps this connection open (`changes`).
            Route::Changes => not_found(),
            Route::Props => self.props(env),
            Route::Diagnostics => crate::diagnostics(env),
            Route::Update if method == "GET" => self.software(env),
            Route::Update | Route::UpdateCancel => {
                self.mutate_software(route == Route::UpdateCancel, request, body, env)
            }
            Route::Looks(looks) => {
                self.looks
                    .handle(looks, request, body, &self.look_context(env), &self.changes)
            }
            Route::Recipes(recipes) => self.looks.handle_recipes(
                recipes,
                request,
                body,
                &self.look_context(env),
                &self.changes,
            ),
            Route::Modules(modules) => {
                self.looks
                    .handle_modules(modules, request, body, &self.look_context(env))
            }
            Route::Settings(settings) => {
                self.looks
                    .handle_settings(settings, request, body, &self.look_context(env))
            }
            Route::Photos(photos) => self.photos(photos, request, env),
        }
    }
    /// The photos of the card and their previews (`photos`).
    fn photos(&self, route: &crate::route::PhotoRoute, request: &Request, env: &Env<'_>) -> Reply {
        let root = env.card.root();
        let answer = match route {
            crate::route::PhotoRoute::List => {
                let Some(query) = crate::photos::query(request.query.as_deref()) else {
                    return Reply::problem(Problem::new(
                        400,
                        ProblemCode::InvalidQuery,
                        "This request accepts no such query.",
                    ));
                };
                self.photos.list(root, &query).map(|answer| {
                    Reply::json(200, serde_json::to_value(answer).expect("photos serialize"))
                })
            }
            crate::route::PhotoRoute::Preview { folder, file } => {
                match self.photos.preview(root, folder, file) {
                    Ok(Some(jpeg)) => Ok(Reply::binary(200, jpeg, "image/jpeg")),
                    Ok(None) => return not_found(),
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                        return not_found();
                    }
                    Err(error) => Err(error),
                }
            }
        };
        answer.unwrap_or_else(|_| {
            Reply::problem(Problem::new(
                503,
                ProblemCode::CardUnavailable,
                "The card cannot be read.",
            ))
        })
    }
    /// The checks that each change shares: it names the start of the camera
    /// that the phone read, it has no query but the one of its route, and no
    /// software request waits, except for the cancel of that request.
    fn admit(&self, route: &Route, request: &Request, env: &Env<'_>) -> Result<(), Reply> {
        // `parse` keeps each header name in lowercase.
        let boot_id = grkit_protocol::BOOT_ID_HEADER.to_ascii_lowercase();
        if request.headers.get(&boot_id) != Some(&self.boot_id) {
            return Err(Reply::problem(Problem::new(
                409,
                ProblemCode::ContextChanged,
                "The camera started again. Read its state before changing it.",
            )));
        }
        if request.query.is_some()
            && request.query.as_deref() != route.change_query(&request.method)
        {
            return Err(Reply::problem(Problem::new(
                400,
                ProblemCode::InvalidQuery,
                "This request accepts no such query.",
            )));
        }
        if *route != Route::UpdateCancel {
            if let Some(reply) = software_pending(env.card) {
                return Err(reply);
            }
        }
        Ok(())
    }
    /// What the Looks, recipes, modules, and settings of a request read.
    fn look_context<'a>(&'a self, env: &'a Env<'_>) -> crate::resources::RequestContext<'a> {
        let card_id = self.current_card_id(env.card.root()).ok();
        crate::resources::RequestContext {
            boot_id: &self.boot_id,
            card_id,
            root: env.card.root(),
            slot: env.card.slot(),
            release_keys: env.card.release_keys(),
            family: self.family(env),
        }
    }
    /// The recipe family of the camera, from its API at the first request
    /// that it answers.
    fn family(&self, env: &Env<'_>) -> Option<grkit_core::recipes::Family> {
        if let Some(family) = self.family.get() {
            return *family;
        }
        let device = (env.device)().ok()?;
        *self
            .family
            .get_or_init(|| grkit_core::recipes::Family::of_api_model(&device.model))
    }
    fn props(&self, env: &Env<'_>) -> Reply {
        let card_id = self.current_card_id(env.card.root()).ok();
        let card = CardProps {
            readable: env.card.ensure_readable().is_ok(),
            version: env.card.package().ok().and_then(|package| package.version),
            active: env
                .card
                .software_request()
                .ok()
                .flatten()
                .filter(|request| {
                    request.status == SoftwareStatus::Running
                        && card_id.as_deref() == Some(&request.card_id)
                })
                .map(|request| software_summary(&request)),
        };
        *crate::sync::lock(&self.card_props) = Some(card.clone());
        self.props_of(env, card_id, card)
    }
    /// The props while another request holds the card, with what the last
    /// props read from it. The props answer the phone's checks of the link,
    /// which a long read of the Looks would otherwise hold. None before a
    /// props read the card.
    pub fn props_from_last_read(&self, env: &Env<'_>) -> Option<Reply> {
        let card = crate::sync::lock(&self.card_props).clone()?;
        let card_id = self.current_card_id(env.card.root()).ok();
        Some(self.props_of(env, card_id, card))
    }
    fn props_of(&self, env: &Env<'_>, card_id: Option<String>, card: CardProps) -> Reply {
        let CardProps {
            readable,
            version,
            active,
        } = card;
        let runtime = match card_id.as_deref() {
            Some(id) => self.looks.runtime_properties(id),
            None => json!({"state":"unavailable","busyReason":"card_identity_unavailable"}),
        };
        let looks_access = runtime
            .get("capabilities")
            .and_then(|capabilities| serde_json::from_value(capabilities.clone()).ok())
            .unwrap_or_default();
        let camera = (env.device)().ok();
        let writable = readable && card_id.is_some();
        let module_settings = self.looks.module_settings();
        // The runtime that answers CONTROL_SETTINGS_READ also answers
        // CONTROL_MODULES_LAYOUT: the two commands came together.
        let camera_settings = self.looks.camera_settings();
        let access = |allowed: bool| Access {
            read: allowed,
            write: allowed,
        };
        let props = PropsResponse {
            device_id: camera
                .as_ref()
                .and_then(|c| c.serial_number.as_ref())
                .map(|serial| {
                    format!(
                        "camera-{}",
                        grkit_core::packaging::sha256(serial.as_bytes())
                    )
                }),
            boot_id: self.boot_id.clone(),
            card_id,
            camera: camera.as_ref().map(|c| PropsCamera {
                model: Some(c.model.clone()),
                firmware_version: Some(c.firmware.clone()),
            }),
            grkit: PropsGrkit { version },
            storage: Some(PropsStorage {
                state: Some(if readable { "ready" } else { "unavailable" }.to_owned()),
                writable,
                free_bytes: camera.as_ref().and_then(|c| c.free_bytes),
            }),
            capabilities: Capabilities {
                looks: looks_access,
                recipes: access(true),
                module_settings: access(module_settings),
                camera_settings: access(camera_settings),
                module_layout: access(module_settings && camera_settings),
                shutdown_picture: access(writable),
                // The runtime of this package reads the film of a Look file.
                film_looks: true,
                // The camera takes each feature that the service reads.
                named_look_features: Some(grkit_core::effects::FEATURES),
            },
        };
        Reply::json(
            200,
            serde_json::to_value(Props {
                props,
                runtime,
                write_access: json!({"allowed":writable,"reason":if writable {None} else {Some("identity_unavailable")}}),
                limits: json!({"loadedLooks":crate::resources::MAX_LOADED,"listedLooks":crate::looks::MAX_LISTED,
                    "lookNameAsciiCharacters":grkit_core::effects::NAME_MAX,"maxLookBytes":grkit_core::effects::SIZE_WITH_LEVELS,
                    "maxPackageBytes":crate::update::MAX_PACKAGE}),
                active_requests: active.into_iter().collect(),
            })
            .expect("the props serialize"),
        )
    }
    /// The update resource: what the card holds, and the request that waits
    /// or the last one that ended.
    fn software(&self, env: &Env<'_>) -> Reply {
        let card_id = self.current_card_id(env.card.root()).ok();
        let request = match env.card.software_request() {
            Ok(value) => value
                .filter(|request| card_id.as_deref() == Some(&request.card_id))
                .map(|request| software_summary(&request)),
            Err(error) => return unavailable(ProblemCode::RecoveryRequired, &format!("{error:#}")),
        };
        match env.card.inventory() {
            Ok(inventory) => Reply::json(
                200,
                serde_json::to_value(UpdateResource { inventory, request })
                    .expect("the update resource serializes"),
            ),
            Err(error) => unavailable(ProblemCode::CardUnavailable, &format!("{error:#}")),
        }
    }

    /// The checks of an update that need no body. The transport runs them
    /// before it receives a package of several megabytes, and answers at once
    /// when one fails. The request repeats them after the body.
    pub fn precheck(&self, request: &Request, env: &Env<'_>) -> Option<Reply> {
        if request.method != "PUT" || Route::parse(&request.path) != Some(Route::Update) {
            return None;
        }
        self.admit(&Route::Update, request, env)
            .and_then(|()| self.software_card_id(env).map(drop))
            .err()
    }
    /// The card identity that a software request names.
    fn software_card_id(&self, env: &Env<'_>) -> Result<String, Reply> {
        self.current_card_id(env.card.root()).map_err(|_| {
            unavailable(
                ProblemCode::CardIdentityUnavailable,
                "The card identity is unavailable.",
            )
        })
    }
    /// Stage an update, or cancel the one that waits. Each answers when it
    /// ends. A package that the phone sends again after an unknown result
    /// meets the request that waits (`software_pending`): the phone then reads
    /// the resource.
    fn mutate_software(
        &self,
        cancel: bool,
        request: &Request,
        body: &[u8],
        env: &Env<'_>,
    ) -> Reply {
        let card_id = match self.software_card_id(env) {
            Ok(card_id) => card_id,
            Err(reply) => return reply,
        };
        let rejected = |error: anyhow::Error| {
            if let Some(full) = error.downcast_ref::<crate::update::CardFull>() {
                let mut problem = Problem::new(507, ProblemCode::CardFull, full.to_string());
                problem.bytes_needed = Some(full.bytes_needed);
                return Reply::problem(problem);
            }
            Reply::problem(Problem::new(
                if request.method == "PUT" { 422 } else { 409 },
                ProblemCode::SoftwareRequestRejected,
                format!("{error:#}"),
            ))
        };
        let outcome = if cancel {
            match env.card.software_request() {
                Ok(Some(target)) if target.card_id == card_id => {
                    env.card.cancel_software_request(&target.request_id)
                }
                Ok(_) => {
                    return Reply::problem(Problem::new(
                        409,
                        ProblemCode::NoSoftwareRequest,
                        "No request of this kind waits on the card.",
                    ))
                }
                Err(error) => {
                    return unavailable(ProblemCode::RecoveryRequired, &format!("{error:#}"))
                }
            }
        } else {
            let context = match (self.request_id)() {
                Ok(request_id) => SoftwareContext {
                    request_id,
                    boot_id: self.boot_id.clone(),
                    card_id: card_id.clone(),
                },
                Err(error) => {
                    return unavailable(ProblemCode::CoordinatorUnavailable, &format!("{error:#}"))
                }
            };
            let staged = match (env.device)() {
                Ok(device) => crate::update::stage_request(env.card, body, &device, &context),
                Err(error) => {
                    return unavailable(ProblemCode::CameraUnavailable, &format!("{error:#}"))
                }
            };
            // A failed journal publication can follow a durable request
            // checkpoint. Report that request instead of declaring failure.
            staged.or_else(|error| match env.card.software_request() {
                Ok(Some(record)) if record.request_id == context.request_id => Ok(record),
                _ => Err(error),
            })
        };
        // An error can also come after the cancellation is durable.
        let outcome = outcome.or_else(|error| match env.card.software_request() {
            Ok(Some(record))
                if cancel
                    && (record.status == SoftwareStatus::Cancelled
                        || record.error.as_deref() == Some(crate::update::SOFTWARE_REPLACED))
                    && record.card_id == card_id =>
            {
                Ok(record)
            }
            _ => Err(error),
        });
        match outcome {
            Ok(result) => {
                self.changes.note(Changed::Software);
                let status = if result.status == SoftwareStatus::Running {
                    202
                } else {
                    200
                };
                Reply::json(
                    status,
                    serde_json::to_value(software_summary(&result))
                        .expect("the summary serializes"),
                )
            }
            Err(error) => rejected(error),
        }
    }
}

/// The props: what the app reads (`PropsResponse`), and what only a person
/// who reads the service needs.
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Props {
    #[serde(flatten)]
    props: PropsResponse,
    runtime: Value,
    write_access: Value,
    limits: Value,
    active_requests: Vec<SoftwareRequestSummary>,
}

/// A software request of the card, as the phone reads it.
fn software_summary(request: &SoftwareRequest) -> SoftwareRequestSummary {
    let detail = |code: &str| match code {
        crate::update::REQUEST_REMOVED => "The request left the card without an install.",
        crate::update::STAGING_FAILED => "The update could not be written to the card.",
        crate::update::SOFTWARE_REPLACED => "The card holds another signed release.",
        crate::update::UPDATE_FAILED => {
            "The update did not start. The camera runs the software before it."
        }
        _ => "The request failed.",
    };
    SoftwareRequestSummary {
        request_id: request.request_id.clone(),
        domain: "update".to_owned(),
        boot_id: request.boot_id.clone(),
        card_id: request.card_id.clone(),
        status: match request.status {
            SoftwareStatus::Running => RequestStatus::Running,
            SoftwareStatus::Succeeded => RequestStatus::Succeeded,
            SoftwareStatus::Cancelled => RequestStatus::Cancelled,
            SoftwareStatus::Failed => RequestStatus::Failed,
        },
        phase: match request.phase {
            SoftwarePhase::AwaitingConfirmation => RequestPhase::AwaitingConfirmation,
            SoftwarePhase::AwaitingRestart => RequestPhase::AwaitingRestart,
            SoftwarePhase::Cancelling => RequestPhase::Cancelling,
            SoftwarePhase::Recovering => RequestPhase::Recovering,
            SoftwarePhase::Completed => RequestPhase::Completed,
        },
        progress: None,
        cancellable: request.cancellable,
        required_action: match request.phase {
            SoftwarePhase::AwaitingConfirmation => Some(RequiredAction::ConfirmOnCamera),
            SoftwarePhase::AwaitingRestart => Some(RequiredAction::RestartCamera),
            _ => None,
        },
        package_sha256: request.package_sha256.clone(),
        result: (request.status == SoftwareStatus::Succeeded).then(|| RequestResult {
            identity: request.expected.digest.clone(),
        }),
        error: request.error.as_deref().map(|code| RequestError {
            code: code.to_owned(),
            detail: detail(code).to_owned(),
        }),
    }
}

/// A request that waits on the camera, or an earlier one whose outcome is
/// not yet known, blocks a new update.
fn software_pending(card: &crate::update::Card) -> Option<Reply> {
    let pending = || {
        Some(Reply::problem(Problem::new(
            409,
            ProblemCode::SoftwarePending,
            "Finish or cancel the pending software request first.",
        )))
    };
    match card.state() {
        Ok(JournalState::None) => {}
        Ok(_) => return pending(),
        Err(error) => {
            return Some(unavailable(
                ProblemCode::CardNotReady,
                &format!("{error:#}"),
            ))
        }
    }
    match card.software_request() {
        Ok(Some(previous)) if previous.status == SoftwareStatus::Running => pending(),
        Ok(_) => None,
        Err(error) => Some(unavailable(
            ProblemCode::RecoveryRequired,
            &format!("{error:#}"),
        )),
    }
}

fn not_found() -> Reply {
    Reply::problem(Problem::new(
        404,
        ProblemCode::NotFound,
        "The resource does not exist.",
    ))
}

fn unavailable(code: ProblemCode, detail: &str) -> Reply {
    Reply::problem(Problem::new(503, code, detail))
}

#[cfg(test)]
mod tests {
    use super::*;
    use grkit_core::{camera, packaging, testing};
    fn service(boot: &str) -> Service {
        let mut service = Service::new(boot.into());
        service.card_identity = |_| Ok("card-test".into());
        service
    }
    fn card() -> (tempfile::TempDir, crate::update::Card) {
        let root = tempfile::tempdir().unwrap();
        let zip = testing::signed_package(&camera::GR3, "1.6.2", &["first"]);
        for (path, bytes) in packaging::card_files(&zip).unwrap() {
            let path = root.path().join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, bytes).unwrap();
        }
        let card = crate::update::Card::with_keys(
            root.path(),
            grkit_core::runtime::update::Slot::Base,
            vec![testing::release_key()],
        );
        (root, card)
    }
    fn request(service: &Service, method: &str, path: &str, length: usize) -> Request {
        let mut request = crate::parse(
            format!("{method} {path} HTTP/1.1\r\nContent-Length: {length}\r\n\r\n").as_bytes(),
        )
        .unwrap();
        request
            .headers
            .insert("x-grkit-boot-id".into(), service.boot_id.clone());
        request
    }
    fn with_env<T>(card: &crate::update::Card, run: impl FnOnce(&Env<'_>) -> T) -> T {
        run(&Env {
            files: &crate::System,
            connection: &crate::Connection {
                local: "127.0.0.1:8080".into(),
                peer: "127.0.0.1:50000".into(),
            },
            card,
            device: &|| {
                Ok(crate::update::Device {
                    model: "RICOH GR III".into(),
                    firmware: "2.21".into(),
                    free_bytes: Some(1 << 30),
                    serial_number: Some("test-camera".into()),
                })
            },
        })
    }
    fn call(
        service: &Service,
        card: &crate::update::Card,
        method: &str,
        path: &str,
        body: &[u8],
    ) -> Reply {
        let request = request(service, method, path, body.len());
        with_env(card, |env| service.handle(&request, body, env))
    }
    fn body(reply: &Reply) -> Value {
        reply.value()
    }
    fn update() -> Vec<u8> {
        testing::signed_package(&camera::GR3, "1.7.0", &["second"])
    }

    #[test]
    fn an_update_that_cannot_succeed_is_answered_before_its_package() {
        let (_root, card) = card();
        let service = service("boot-test");
        let precheck = |boot: &str| {
            let mut request = request(&service, "PUT", "/v1/update", 5_000_000);
            request
                .headers
                .insert("x-grkit-boot-id".into(), boot.into());
            with_env(&card, |env| service.precheck(&request, env))
                .map(|reply| (reply.status, body(&reply)["code"].clone()))
        };
        assert_eq!(precheck("boot-test"), None);
        assert_eq!(
            precheck("boot-before").unwrap(),
            (409, json!("context_changed"))
        );
        // A request that waits on the camera blocks the next one.
        let staged = call(&service, &card, "PUT", "/v1/update", &update());
        assert_eq!(staged.status, 202, "{}", body(&staged));
        assert_eq!(
            precheck("boot-test").unwrap(),
            (409, json!("software_pending"))
        );
        // Only an update has a body to answer before.
        let cancel = request(&service, "POST", "/v1/update/cancel", 0);
        assert!(with_env(&card, |env| service.precheck(&cancel, env)).is_none());
    }

    #[test]
    fn an_update_waits_for_the_camera_and_can_be_cancelled_after_a_restart() {
        let (_root, card) = card();
        let service = service("boot-test");
        assert!(body(&call(&service, &card, "GET", "/v1/update", b""))["request"].is_null());
        let before = service.changes.counts();
        let staged = call(&service, &card, "PUT", "/v1/update", &update());
        assert_eq!(staged.status, 202, "{}", body(&staged));
        let summary = body(&staged);
        assert_eq!(summary["status"], "running");
        assert_eq!(summary["phase"], "awaitingConfirmation");
        assert_eq!(summary["requiredAction"], "confirmOnCamera");
        assert_ne!(
            service.changes.counts(),
            before,
            "the stream tells the phone"
        );
        assert_eq!(
            body(&call(&service, &card, "GET", "/v1/update", b""))["request"],
            summary
        );
        assert_eq!(
            body(&call(&service, &card, "GET", "/v1/props", b""))["activeRequests"],
            json!([summary])
        );
        // The same package again, as after an answer that did not arrive:
        // nothing changes, and the resource has the request that waits.
        let again = call(&service, &card, "PUT", "/v1/update", &update());
        assert_eq!(again.status, 409);
        assert_eq!(body(&again)["code"], "software_pending");

        // The service of the next start reads the request from the card.
        let restarted = self::service("boot-next");
        assert_eq!(
            body(&call(&restarted, &card, "GET", "/v1/update", b""))["request"]["requestId"],
            summary["requestId"]
        );
        let cancelled = call(&restarted, &card, "POST", "/v1/update/cancel", b"");
        assert_eq!(cancelled.status, 200, "{}", body(&cancelled));
        assert_eq!(body(&cancelled)["status"], "cancelled");
        assert_eq!(card.state().unwrap(), JournalState::None);
        // A cancel that the phone sends again has the same answer.
        let repeated = call(&restarted, &card, "POST", "/v1/update/cancel", b"");
        assert_eq!(body(&repeated)["status"], "cancelled");
        // The card takes the next update.
        let next = call(&restarted, &card, "PUT", "/v1/update", &update());
        assert_eq!(next.status, 202, "{}", body(&next));
    }

    #[test]
    fn a_change_names_the_start_that_the_phone_read() {
        let (_root, card) = card();
        let service = service("boot-test");
        for (method, path) in [("PUT", "/v1/update"), ("POST", "/v1/update/cancel")] {
            let mut request = request(&service, method, path, 0);
            request
                .headers
                .insert("x-grkit-boot-id".into(), "boot-before".into());
            let reply = with_env(&card, |env| service.handle(&request, b"", env));
            assert_eq!(body(&reply)["code"], "context_changed", "{path}");
            request.headers.remove("x-grkit-boot-id");
            let reply = with_env(&card, |env| service.handle(&request, b"", env));
            assert_eq!(body(&reply)["code"], "context_changed", "{path}");
        }
        let query = call(&service, &card, "POST", "/v1/update/cancel?force=1", b"");
        assert_eq!(body(&query)["code"], "invalid_query");
        assert_eq!(card.state().unwrap(), JournalState::None);
    }

    #[test]
    fn each_change_is_admitted_once_for_its_route() {
        let (_root, card) = card();
        let service = service("boot-test");
        let mut request = request(&service, "PATCH", "/v1/looks/alpha", 0);
        request
            .headers
            .insert("x-grkit-boot-id".into(), "boot-before".into());
        let reply = with_env(&card, |env| service.handle(&request, b"", env));
        assert_eq!(body(&reply)["code"], "context_changed");
        let query = call(&service, &card, "PATCH", "/v1/looks/alpha?force=1", b"");
        assert_eq!(body(&query)["code"], "invalid_query");
        let off = call(&service, &card, "DELETE", "/v1/looks/alpha?active=off", b"");
        assert_ne!(body(&off)["code"], "invalid_query");
        assert_eq!(
            call(&service, &card, "DELETE", "/v1/recipes/order", b"").status,
            405
        );
        // A request that waits blocks each change but its cancel.
        assert_eq!(
            call(&service, &card, "PUT", "/v1/update", &update()).status,
            202
        );
        for (method, path) in [
            ("PATCH", "/v1/looks/alpha"),
            ("POST", "/v1/recipes/undo"),
            ("PUT", "/v1/params/modules/order"),
            ("DELETE", "/v1/shutdown-picture"),
        ] {
            let reply = call(&service, &card, method, path, b"");
            assert_eq!(body(&reply)["code"], "software_pending", "{method} {path}");
        }
    }

    #[test]
    fn a_request_without_its_condition_is_rejected() {
        let (_root, card) = card();
        let service = service("boot-test");
        // Nothing waits.
        let cancel = call(&service, &card, "POST", "/v1/update/cancel", b"");
        assert_eq!(body(&cancel)["code"], "no_software_request");
        // Not a signed package.
        let invalid = call(&service, &card, "PUT", "/v1/update", b"not a package");
        assert_eq!(invalid.status, 422);
        assert_eq!(body(&invalid)["code"], "software_request_rejected");
        assert_eq!(card.state().unwrap(), JournalState::None);
    }

    #[test]
    fn a_full_card_names_the_bytes_that_it_needs() {
        let (_root, card) = card();
        let service = service("boot-test");
        let package = update();
        let request = request(&service, "PUT", "/v1/update", package.len());
        let reply = service.handle(
            &request,
            &package,
            &Env {
                files: &crate::System,
                connection: &crate::Connection {
                    local: "127.0.0.1:8080".into(),
                    peer: "127.0.0.1:50000".into(),
                },
                card: &card,
                device: &|| {
                    Ok(crate::update::Device {
                        model: "RICOH GR III".into(),
                        firmware: "2.21".into(),
                        free_bytes: Some(0),
                        serial_number: None,
                    })
                },
            },
        );
        assert_eq!((reply.status, reply.code()), (507, "card_full".to_owned()));
        assert!(body(&reply)["bytesNeeded"]
            .as_u64()
            .is_some_and(|bytes| bytes > 0));
    }

    #[test]
    fn the_request_of_another_card_is_not_shown_or_cancelled() {
        let (_root, card) = card();
        let service = service("boot-test");
        assert_eq!(
            call(&service, &card, "PUT", "/v1/update", &update()).status,
            202
        );
        // The same files under another card identity: a copy of the folder.
        let mut other = self::service("boot-test");
        other.card_identity = |_| Ok("card-other".into());
        assert!(body(&call(&other, &card, "GET", "/v1/update", b""))["request"].is_null());
        let cancel = call(&other, &card, "POST", "/v1/update/cancel", b"");
        assert_eq!(body(&cancel)["code"], "no_software_request");
        assert_eq!(card.state().unwrap(), JournalState::Waiting);
    }

    #[test]
    fn props_and_errors_have_their_media_types() {
        let (_root, card) = card();
        let service = service("boot-test");
        let props = call(&service, &card, "GET", "/v1/props", b"");
        assert_eq!(props.status, 200);
        assert_eq!(props.header_value("Content-Type"), Some("application/json"));
        assert_eq!(props.header_value("ETag"), None);
        let value = body(&props);
        assert_eq!(value["bootId"], "boot-test");
        assert_eq!(value["cardId"], "card-test");
        assert_eq!(value["camera"]["model"], "RICOH GR III");
        assert_eq!(value["grkit"]["version"], "1.6.2");
        assert_eq!(value["writeAccess"]["allowed"], true);
        // The app reads the props with the wire contract.
        let props: grkit_protocol::props::PropsResponse =
            serde_json::from_value(value.clone()).unwrap();
        assert_eq!(props.card_id.as_deref(), Some("card-test"));
        // A camera without a runtime session has no settings commands; the
        // card takes the shutdown picture.
        let capabilities = props.capabilities;
        assert!(capabilities.film_looks);
        assert_eq!(value["capabilities"]["lookFeatures"], 251);
        assert_eq!(capabilities.look_features(), grkit_core::effects::FEATURES);
        assert_eq!(capabilities.camera_settings, Access::default());
        assert_eq!(capabilities.module_layout, Access::default());
        assert_eq!(
            capabilities.shutdown_picture,
            Access {
                read: true,
                write: true
            }
        );
        let picture = call(&service, &card, "GET", "/v1/shutdown-picture", b"");
        assert_eq!(
            (picture.status, body(&picture)["code"].clone()),
            (404, json!("not_found"))
        );
        let missing = call(&service, &card, "GET", "/v1/other", b"");
        assert_eq!(missing.status, 404);
        assert_eq!(
            missing.header_value("Content-Type"),
            Some("application/problem+json")
        );
        let ping = call(&service, &card, "GET", "/v1/ping", b"");
        assert_eq!(body(&ping), json!({"protocol":1,"bootId":"boot-test"}));
    }

    #[test]
    fn props_answer_with_their_last_read_of_the_card_while_it_is_busy() {
        let (_root, card) = card();
        let service = service("boot-test");
        // No read yet: the props wait for the card.
        assert!(with_env(&card, |env| service.props_from_last_read(env)).is_none());
        let read = body(&call(&service, &card, "GET", "/v1/props", b""));
        let last = body(&with_env(&card, |env| service.props_from_last_read(env)).unwrap());
        assert_eq!(last, read);
        assert_eq!(last["grkit"]["version"], "1.6.2");
    }
}
