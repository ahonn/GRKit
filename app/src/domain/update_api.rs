//! Wire state and persisted intent for an update. A missing journal is not proof of success.
use super::{
    PeripheralId, UpdateError, UpdateKind,
    service::{Problem, ProblemCode, ServiceError},
};
pub use grkit_protocol::update::{
    JournalState, RequestStatus, SoftwareRequestSummary, UpdateResource,
};
use serde::{Deserialize, Serialize};

/// A software request that waits on the camera: for its confirmation or
/// a restart.
pub fn waits(request: &SoftwareRequestSummary) -> bool {
    request.status == RequestStatus::Running
}

#[derive(Clone, Debug)]
pub struct UpdateSnapshot {
    pub state: JournalState,
    pub package: super::PackageResponse,
    /// The update request that waits, or the last one that ended.
    pub request: Option<SoftwareRequestSummary>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateIntent {
    pub camera_id: PeripheralId,
    pub kind: UpdateKind,
    pub baseline: String,
    /// The version the update installs; empty for an update another phone
    /// or the website sent, whose version the camera does not report.
    pub target: String,
    /// The camera confirmed the update: the next start installs it.
    #[serde(default)]
    pub confirmed: bool,
    /// The package modules that the update installs, when it changes them.
    #[serde(default)]
    pub modules: Vec<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum UpdateObservation {
    Waiting,
    Restart,
    Installed,
    Stopped,
    /// The card does not tell the version yet, as early in a start after an
    /// install: read again.
    Unread,
}

/// What the camera's journal says about `intent`, with `installed` the
/// version the camera runs now. Without a known target, a version other
/// than the baseline is the installed update.
pub fn observe_update(
    state: JournalState,
    installed: &str,
    modules: Option<&serde_json::Value>,
    intent: &UpdateIntent,
) -> UpdateObservation {
    // An update of the modules can keep the version, so the version alone
    // does not tell that it installed.
    let has_modules = intent.modules.is_empty()
        || modules
            .and_then(|value| value.as_array())
            .is_some_and(|ids| {
                let mut ids: Vec<&str> = ids.iter().filter_map(|id| id.as_str()).collect();
                ids.sort_unstable();
                ids == intent
                    .modules
                    .iter()
                    .map(String::as_str)
                    .collect::<Vec<_>>()
            });
    match state {
        JournalState::Waiting => UpdateObservation::Waiting,
        JournalState::Confirmed => UpdateObservation::Restart,
        JournalState::None if installed == intent.target && has_modules => {
            UpdateObservation::Installed
        }
        // A confirmed update that ends needs the version to tell whether
        // it installed.
        JournalState::None if intent.confirmed && installed.is_empty() => UpdateObservation::Unread,
        JournalState::None if intent.target.is_empty() && installed != intent.baseline => {
            UpdateObservation::Installed
        }
        JournalState::None => UpdateObservation::Stopped,
    }
}

impl From<ServiceError> for UpdateError {
    fn from(error: ServiceError) -> Self {
        match error {
            ServiceError::Transport(_) => UpdateError::ConnectionLost,
            ServiceError::Problem(Problem {
                code: ProblemCode::CardFull,
                bytes_needed: Some(bytes_needed),
                ..
            }) => UpdateError::CardFull { bytes_needed },
            // The request did not start: the update can ask again.
            ServiceError::Problem(Problem {
                code: ProblemCode::CardBusy,
                ..
            }) => UpdateError::CardBusy,
            // The body says what to do; the detail is for the log only.
            error => {
                app_warn!("Update request failed: {error}");
                UpdateError::Service(crate::strings::tr(error.keys().1, &[]))
            }
        }
    }
}

/// Why the camera did not stage a package. A package that the camera checked
/// and did not take, for its camera, firmware, or signature, is refused;
/// the free space it needs stays a card-full error. A card that cannot be
/// read or written is refused too, and only the log tells these apart.
pub fn stage_error(error: ServiceError) -> UpdateError {
    if error.code() == Some(ProblemCode::SoftwareRequestRejected) {
        app_warn!("The camera refused the update: {error}");
        return UpdateError::Refused;
    }
    error.into()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_missing_journal_only_succeeds_at_the_target_version() {
        let intent = |target: &str| UpdateIntent {
            camera_id: "c".into(),
            kind: UpdateKind::Install,
            baseline: "1.7.0".into(),
            target: target.into(),
            confirmed: false,
            modules: Vec::new(),
        };
        let known = intent("1.8.0");
        assert_eq!(
            observe_update(JournalState::None, "1.7.0", None, &known),
            UpdateObservation::Stopped
        );
        assert_eq!(
            observe_update(JournalState::None, "1.8.0", None, &known),
            UpdateObservation::Installed
        );
        assert_eq!(
            observe_update(JournalState::Confirmed, "1.8.0", None, &known),
            UpdateObservation::Restart
        );
        assert_eq!(
            observe_update(JournalState::Waiting, "1.8.0", None, &known),
            UpdateObservation::Waiting
        );
        // An update another client sent: any newer start is the install.
        let unknown = intent("");
        assert_eq!(
            observe_update(JournalState::None, "1.7.0", None, &unknown),
            UpdateObservation::Stopped
        );
        assert_eq!(
            observe_update(JournalState::None, "1.8.0", None, &unknown),
            UpdateObservation::Installed
        );
        // A confirmed update is never judged on a version the card does not tell.
        let confirmed = UpdateIntent {
            confirmed: true,
            ..intent("1.8.0")
        };
        assert_eq!(
            observe_update(JournalState::None, "", None, &confirmed),
            UpdateObservation::Unread
        );
    }
    #[test]
    fn a_rejected_package_is_refused_and_a_full_card_names_its_bytes() {
        let problem = |status, body: serde_json::Value| {
            ServiceError::Problem(crate::domain::service::read_problem(
                status,
                body.to_string().as_bytes(),
            ))
        };
        assert_eq!(
            stage_error(problem(
                422,
                serde_json::json!({"code": "software_request_rejected", "detail": "Firmware"})
            )),
            UpdateError::Refused
        );
        assert_eq!(
            stage_error(problem(
                507,
                serde_json::json!({"code": "card_full", "detail": "x", "bytesNeeded": 1024})
            )),
            UpdateError::CardFull { bytes_needed: 1024 }
        );
    }

    #[test]
    fn a_card_that_another_request_holds_can_be_asked_again() {
        assert_eq!(
            stage_error(ServiceError::Problem(crate::domain::service::read_problem(
                503,
                br#"{"code":"card_busy","detail":"Another request is using the card. Try again."}"#,
            ))),
            UpdateError::CardBusy
        );
    }

    /// The body of a busy camera, which needs the app's text.
    #[nsh_core::prelude::component]
    fn BusyBody() -> impl nsh_core::prelude::IntoElement {
        let error = stage_error(ServiceError::Problem(crate::domain::service::read_problem(
            503,
            br#"{"code":"camera_unavailable","detail":"Busy"}"#,
        )));
        let body = match error {
            UpdateError::Service(body) => body,
            other => format!("{other:?}"),
        };
        nsh_core::prelude::text(body)
    }

    #[test]
    fn a_busy_camera_shows_the_localized_body_not_the_detail() {
        use nsh_core::platform::{Locale, Os};
        use nsh_engine::{EngineConfig, Root};
        let mut config =
            EngineConfig::new(Root::of::<BusyBody>().translations(crate::strings::translations()));
        config.environment.os = Os::Web;
        config.environment.locale = Locale::parse("en-US").unwrap();
        let mut headless = nsh_testing::Headless::start(config).unwrap();
        headless.first_render().unwrap();
        assert!(headless.shows("The card or the camera is busy. Try again in a moment."));
    }
    #[test]
    fn an_intent_saved_with_a_request_id_still_loads() {
        let intent: UpdateIntent = serde_json::from_str(
            r#"{"camera_id":"c","kind":"Install","baseline":"1.7.0","target":"1.8.0","request_id":"r"}"#,
        )
        .unwrap();
        assert_eq!(intent.target, "1.8.0");
    }
}
