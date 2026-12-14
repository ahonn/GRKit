//! Decisions between staging and completion. No timers, network, storage or UI.
use super::{UpdateIntent, UpdateObservation, UpdatePhase};

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Transition {
    WaitForConfirmation,
    Restart {
        persist_confirmation: bool,
        prompt: bool,
    },
    Installed,
    Cancelled,
    NotInstalled,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Recovery {
    Retry,
    WaitForReconnect,
    ConnectionLost,
}

#[derive(Default)]
pub(crate) struct UpdateMonitor {
    failures: u8,
}

impl UpdateMonitor {
    /// The step after an answer of the camera. `None`: the answer does not
    /// tell, so it counts as a failed read (`read_failed`).
    pub fn observed(
        &mut self,
        observation: UpdateObservation,
        intent: &mut UpdateIntent,
        phase: &UpdatePhase,
    ) -> Option<Transition> {
        if observation == UpdateObservation::Unread {
            return None;
        }
        self.failures = 0;
        Some(match observation {
            UpdateObservation::Waiting => Transition::WaitForConfirmation,
            UpdateObservation::Restart => {
                let persist_confirmation = !intent.confirmed;
                intent.confirmed = true;
                Transition::Restart {
                    persist_confirmation,
                    prompt: !matches!(
                        phase,
                        UpdatePhase::Restarting { .. } | UpdatePhase::ManualRestart { .. }
                    ),
                }
            }
            UpdateObservation::Installed => Transition::Installed,
            UpdateObservation::Stopped if intent.confirmed => Transition::NotInstalled,
            UpdateObservation::Stopped | UpdateObservation::Unread => Transition::Cancelled,
        })
    }

    /// The card can still be busy after a reboot. Probe the running version
    /// only if it can distinguish this update from the previous package.
    pub fn read_failed(&mut self, intent: &UpdateIntent) -> bool {
        self.failures = self.failures.saturating_add(1);
        self.failures >= 3
            && intent.confirmed
            && !intent.target.is_empty()
            && intent.target != intent.baseline
    }

    /// Re-evaluate the phase after the asynchronous version probe.
    pub fn recovery(&mut self, phase: &UpdatePhase, online: bool) -> Recovery {
        if self.failures < 3 {
            return Recovery::Retry;
        }
        if !phase.restarting() {
            return Recovery::ConnectionLost;
        }
        if phase.waits_for_person() && online {
            self.failures = 0;
            return Recovery::WaitForReconnect;
        }
        Recovery::Retry
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::UpdateKind;

    fn intent() -> UpdateIntent {
        UpdateIntent {
            camera_id: "camera".into(),
            kind: UpdateKind::Install,
            baseline: "1.7.0".into(),
            target: "1.8.0".into(),
            confirmed: false,
            modules: vec![],
        }
    }

    #[test]
    fn confirmation_is_saved_once_and_manual_restart_is_not_overridden() {
        let mut monitor = UpdateMonitor::default();
        let mut intent = intent();
        let manual = UpdatePhase::ManualRestart { kind: intent.kind };
        assert_eq!(
            monitor.observed(UpdateObservation::Stopped, &mut intent, &UpdatePhase::Idle),
            Some(Transition::Cancelled)
        );
        assert_eq!(
            monitor.observed(UpdateObservation::Restart, &mut intent, &UpdatePhase::Idle),
            Some(Transition::Restart {
                persist_confirmation: true,
                prompt: true
            })
        );
        assert_eq!(
            monitor.observed(UpdateObservation::Restart, &mut intent, &manual),
            Some(Transition::Restart {
                persist_confirmation: false,
                prompt: false
            })
        );
        assert_eq!(
            monitor.observed(UpdateObservation::Stopped, &mut intent, &manual),
            Some(Transition::NotInstalled)
        );
    }

    #[test]
    fn only_consecutive_failures_of_a_confirmed_version_change_allow_a_probe() {
        let mut monitor = UpdateMonitor::default();
        let mut intent = intent();
        for _ in 0..3 {
            assert!(!monitor.read_failed(&intent));
        }
        assert_eq!(
            monitor.recovery(&UpdatePhase::Idle, true),
            Recovery::ConnectionLost
        );
        monitor.observed(UpdateObservation::Restart, &mut intent, &UpdatePhase::Idle);
        assert!(!monitor.read_failed(&intent));
        // An unread version neither decides nor ends the run of failures.
        assert_eq!(
            monitor.observed(UpdateObservation::Unread, &mut intent, &UpdatePhase::Idle),
            None
        );
        assert!(!monitor.read_failed(&intent));
        assert!(monitor.read_failed(&intent));
        intent.target = intent.baseline.clone();
        assert!(!monitor.read_failed(&intent));
        intent.target.clear();
        assert!(!monitor.read_failed(&intent));
    }

    #[test]
    fn manual_restart_drops_the_old_link_once_then_retries() {
        let mut monitor = UpdateMonitor::default();
        let intent = intent();
        let phase = UpdatePhase::ManualRestart { kind: intent.kind };
        for _ in 0..3 {
            monitor.read_failed(&intent);
        }
        assert_eq!(monitor.recovery(&phase, false), Recovery::Retry);
        assert_eq!(monitor.recovery(&phase, true), Recovery::WaitForReconnect);
        assert_eq!(monitor.recovery(&phase, true), Recovery::Retry);
    }
}
