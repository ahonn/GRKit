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

impl ServiceError {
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
