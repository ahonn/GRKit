//! How a request to the camera's GRKit service can fail, whatever it asks
//! for: it gets no answer, the service refuses it with a problem document
//! (`grkit_protocol::problem`), or its answer does not read. A feature
//! whose failures mean more to the person (`LookError`, `RecipeError`,
//! `UpdateError`) maps these into its own errors; the others show them as
//! they are, with the shared copy of [`ServiceError::keys`].
//!
//! Kept free of NSH so unit tests run without an engine.

use std::fmt;

pub use grkit_protocol::problem::{Problem, ProblemCode};

/// A request that got no answer from the camera.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TransportError {
    /// No answer within the time of the request.
    TimedOut,
    /// The request failed before an answer: no route to the camera, or a
    /// refused or dropped connection.
    Failed(String),
}

impl fmt::Display for TransportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TransportError::TimedOut => f.write_str("The camera did not answer in time"),
            TransportError::Failed(reason) => write!(f, "The request failed: {reason}"),
        }
    }
}

/// Why a request to the camera service failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ServiceError {
    /// The link to the camera dropped, or the camera did not answer.
    Transport(TransportError),
    /// The service refused the request.
    Problem(Problem),
    /// The answer is not what the contract says.
    Decode(String),
}

impl From<TransportError> for ServiceError {
    fn from(error: TransportError) -> Self {
        ServiceError::Transport(error)
    }
}

/// What a failed write of one setting means for the value on the camera.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum WriteDisposition {
    /// The camera did not make the change.
    Rejected,
    /// The camera can have made the change: read the setting again.
    Uncertain,
    ContextChanged,
    Disconnected,
}

impl ServiceError {
    pub(crate) fn write_disposition(&self) -> WriteDisposition {
        use ProblemCode::*;
        match self {
            Self::Transport(TransportError::Failed(_)) => WriteDisposition::Disconnected,
            Self::Problem(p) => match p.code {
                ContextChanged | LayoutChanged | RuntimeChanged => WriteDisposition::ContextChanged,
                // The service refuses these before the handler sends a
                // command: the request itself, the admission of a change,
                // or the check of the setting.
                InvalidRequest
                | InvalidJson
                | InvalidQuery
                | InvalidContentLength
                | UnsupportedMediaType
                | UnsupportedExpectation
                | BodyTooLarge
                | AccessDenied
                | MethodNotAllowed
                | NotFound
                | Conflict
                | SoftwarePending
                | CardBusy
                | CardNotReady
                | CardUnavailable
                | CardIdentityUnavailable
                | RecoveryRequired
                | CameraBusy
                | InvalidSetting
                | SettingUnavailable => WriteDisposition::Rejected,
                // The final READ of a successful SET can itself return runtime_busy.
                // The response alone does not identify which exchange failed.
                _ => WriteDisposition::Uncertain,
            },
            Self::Transport(TransportError::TimedOut) | Self::Decode(_) => {
                WriteDisposition::Uncertain
            }
        }
    }

    /// The error to show for an uncertain write that a later read found not
    /// made. That read got an answer, so a timeout no longer means a lost link.
    pub(crate) fn unconfirmed(self) -> ServiceError {
        match self {
            Self::Transport(TransportError::TimedOut) => Self::Problem(Problem::new(
                500,
                ProblemCode::RequestFailed,
                "The camera did not answer in time and did not make the change.",
            )),
            error => error,
        }
    }

    /// The request did not reach the camera: the store treats the link as
    /// lost, and does not read again.
    pub fn is_transport(&self) -> bool {
        matches!(self, ServiceError::Transport(_))
    }

    /// The code of the problem that the service answered.
    pub fn code(&self) -> Option<ProblemCode> {
        match self {
            ServiceError::Problem(problem) => Some(problem.code),
            _ => None,
        }
    }

    /// The HTTP status of the problem that the service answered.
    pub fn status(&self) -> Option<u16> {
        match self {
            ServiceError::Problem(problem) => Some(problem.status),
            _ => None,
        }
    }

    /// String keys of the title and body (`strings.rs`).
    pub fn keys(&self) -> (&'static str, &'static str) {
        let ServiceError::Problem(problem) = self else {
            return match self {
                ServiceError::Transport(_) => {
                    ("service.error.lost_title", "service.error.lost_body")
                }
                _ => ("service.error.failed_title", "service.error.failed_body"),
            };
        };
        match problem.code {
            ProblemCode::CameraBusy => ("service.error.camera_title", "service.error.camera_body"),
            ProblemCode::RuntimeBusy => ("service.error.camera_title", "service.error.busy_body"),
            ProblemCode::RuntimeLate => ("service.error.late_title", "service.error.late_body"),
            ProblemCode::ContextChanged
            | ProblemCode::RuntimeChanged
            | ProblemCode::LayoutChanged => {
                ("service.error.changed_title", "service.error.changed_body")
            }
            ProblemCode::SoftwarePending => {
                ("service.error.pending_title", "service.error.pending_body")
            }
            // The route itself is missing.
            ProblemCode::NotFound => (
                "service.error.grkit_old_title",
                "service.error.grkit_old_body",
            ),
            _ if problem.status == 503 => (
                "service.error.not_ready_title",
                "service.error.not_ready_body",
            ),
            _ => ("service.error.failed_title", "service.error.failed_body"),
        }
    }

    /// What the body of [`Self::keys`] adds for a failure that it does not
    /// explain: the detail of the problem, or what did not read.
    pub fn detail(&self) -> Option<String> {
        if self.keys().1 != "service.error.failed_body" {
            return None;
        }
        match self {
            ServiceError::Problem(problem) => Some(problem_detail(problem)),
            ServiceError::Decode(detail) => Some(detail.clone()),
            ServiceError::Transport(_) => None,
        }
    }
}

impl fmt::Display for ServiceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ServiceError::Transport(error) => error.fmt(f),
            ServiceError::Problem(problem) => write!(
                f,
                "HTTP {} {:?}: {}",
                problem.status, problem.code, problem.detail
            ),
            ServiceError::Decode(detail) => write!(f, "The answer does not read: {detail}"),
        }
    }
}

/// The detail of `problem`, or its status when it has none.
pub fn problem_detail(problem: &Problem) -> String {
    if problem.detail.is_empty() {
        format!("Camera returned HTTP {}.", problem.status)
    } else {
        problem.detail.clone()
    }
}

/// The problem of an answer with `status` 400 or more. A body that is no
/// problem document, such as one from another server, has the code
/// `Unknown`. The status of the answer is the status of the problem.
pub fn read_problem(status: u16, body: &[u8]) -> Problem {
    let mut problem = serde_json::from_slice::<Problem>(body)
        .unwrap_or_else(|_| Problem::new(status, ProblemCode::Unknown, ""));
    problem.status = status;
    problem
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_refusal_before_the_command_is_a_rejected_write() {
        let problem = |code| ServiceError::Problem(Problem::new(503, code, ""));
        for code in [
            ProblemCode::CameraBusy,
            ProblemCode::InvalidJson,
            ProblemCode::CardNotReady,
        ] {
            assert_eq!(
                problem(code).write_disposition(),
                WriteDisposition::Rejected
            );
        }
        for code in [
            ProblemCode::RuntimeBusy,
            ProblemCode::RuntimeLate,
            ProblemCode::Unknown,
        ] {
            assert_eq!(
                problem(code).write_disposition(),
                WriteDisposition::Uncertain
            );
        }
        let timeout = ServiceError::Transport(TransportError::TimedOut);
        assert_eq!(timeout.write_disposition(), WriteDisposition::Uncertain);
        assert!(!timeout.unconfirmed().is_transport());
        let late = problem(ProblemCode::RuntimeLate);
        assert_eq!(late.clone().unconfirmed(), late);
    }

    #[test]
    fn a_refused_answer_reads_as_its_problem() {
        let full = read_problem(
            507,
            br#"{"type":"about:blank","title":"Insufficient Storage","status":507,
                "code":"card_full","detail":"No room","bytesNeeded":1024}"#,
        );
        assert_eq!(
            (full.code, full.bytes_needed),
            (ProblemCode::CardFull, Some(1024))
        );
        let other = ServiceError::Problem(read_problem(502, b"<html>Bad Gateway</html>"));
        assert_eq!(other.code(), Some(ProblemCode::Unknown));
        assert_eq!(other.detail().as_deref(), Some("Camera returned HTTP 502."));
        let busy = ServiceError::Problem(read_problem(503, br#"{"code":"camera_busy"}"#));
        assert_eq!(busy.keys().0, "service.error.camera_title");
        assert_eq!(busy.detail(), None);
    }
}
