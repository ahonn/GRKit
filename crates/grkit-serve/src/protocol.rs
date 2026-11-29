//! The error body that each v1 resource answers (`grkit_protocol::problem`).

use serde::Serialize;

pub use grkit_protocol::problem::{Problem, ProblemCode};

/// A problem as the service sends it: an RFC 9457 body, with the members
/// `type` and `title` that the app does not read. The HTTP response uses
/// `application/problem+json`.
#[derive(Serialize)]
pub(crate) struct Document<'a> {
    #[serde(rename = "type")]
    kind: &'static str,
    title: &'static str,
    #[serde(flatten)]
    problem: &'a Problem,
}

impl<'a> Document<'a> {
    pub(crate) fn of(problem: &'a Problem) -> Self {
        Self {
            kind: "about:blank",
            title: crate::reason(problem.status),
            problem,
        }
    }
}

/// The form of the ID of a software request on the card.
pub fn valid_request_id(value: &str) -> bool {
    value.len() == 36
        && value.bytes().enumerate().all(|(index, byte)| {
            if matches!(index, 8 | 13 | 18 | 23) {
                byte == b'-'
            } else {
                byte.is_ascii_hexdigit()
            }
        })
}
