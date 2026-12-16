use super::{not_found, unavailable, Reply, Service};
use crate::{
    protocol::{Problem, ProblemCode},
    route::Route,
    update::{JournalState, SoftwareStatus},
    Env, Request,
};

impl Service {
    pub(super) fn admitted_route(&self, request: &Request, env: &Env<'_>) -> Result<Route, Reply> {
        let method = request.method.as_str();
        let route = Route::parse(&request.path).ok_or_else(not_found)?;
        if !route.methods().contains(&method) {
            return Err(Reply::problem(Problem::new(
                405,
                ProblemCode::MethodNotAllowed,
                "This method is not supported for the resource.",
            )));
        }
        if method != "GET" {
            self.admit(&route, request, env)?;
        }
        Ok(route)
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
