use super::{unavailable, Reply, Service};
use crate::update::{SoftwareContext, SoftwarePhase, SoftwareRequest, SoftwareStatus};
use crate::{
    changes::Changed,
    protocol::{Problem, ProblemCode},
    Env, Request,
};
use grkit_protocol::update::{
    RequestError, RequestPhase, RequestResult, RequestStatus, RequiredAction,
    SoftwareRequestSummary, UpdateResource,
};
impl Service {
    /// The update resource: what the card holds, and the request that waits
    /// or the last one that ended.
    pub(super) fn software(&self, env: &Env<'_>) -> Reply {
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

    /// The card identity that a software request names.
    pub(super) fn software_card_id(&self, env: &Env<'_>) -> Result<String, Reply> {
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
    pub(super) fn mutate_software(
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
/// A software request of the card, as the phone reads it.
pub(super) fn software_summary(request: &SoftwareRequest) -> SoftwareRequestSummary {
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
