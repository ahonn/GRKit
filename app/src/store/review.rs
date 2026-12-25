//! Asking for a store rating right after GRKit did what the person wanted:
//! an update of the camera, or a recipe they applied for the third time.
//! The store decides whether its dialog shows, and how often.

use std::time::Duration;

use nsh_core::prelude::*;

use super::AppState;
use crate::domain::version_at_least;

/// The sheet has closed, or the notice was read, before the dialog comes.
const REVIEW_DELAY: Duration = Duration::from_secs(2);

/// GRKit moved up from `previous` to `version`: a change of modules alone
/// and a return to an older release are no moment to ask.
fn is_upgrade(previous: &str, version: &str) -> bool {
    !previous.is_empty() && !version_at_least(previous, version)
}

impl AppState {
    /// The camera runs `version` now, and the person has seen it.
    pub(super) fn review_after_update(self, previous: &str, version: &str) {
        if is_upgrade(previous, version) {
            self.request_review();
        }
    }

    /// A recipe applied without a skipped setting.
    pub(super) fn review_after_recipe(self) {
        if self.records().count_recipe_for_review() {
            self.request_review();
        }
    }

    fn request_review(self) {
        self.spawn_task(async move {
            timer(REVIEW_DELAY).await;
            // The person went on to something else.
            if self.sheet.get().is_none() {
                app_info!("review: asked the store");
                crate::platform::request_review().await;
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::is_upgrade;

    #[test]
    fn only_a_newer_grkit_asks_for_a_review() {
        assert!(is_upgrade("1.8.1", "1.8.2"));
        assert!(!is_upgrade("1.8.2", "1.8.2"));
        assert!(!is_upgrade("1.8.2", "1.8.1"));
        assert!(!is_upgrade("", "1.8.2"));
    }
}
