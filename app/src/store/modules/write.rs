use super::*;

impl AppState {
    /// Send one change. `shown` is the state to display until the camera
    /// answers, for a change that shows at once.
    pub(super) fn send_module_change(
        self,
        work: ModuleWork,
        change: Change,
        shown: Option<ModulesState>,
    ) {
        self.run(async move {
            self.module_change(work, change, shown).await;
        });
    }

    /// [`Self::send_module_change`], awaited: whether the change went to
    /// the camera.
    pub(super) async fn module_change(
        self,
        work: ModuleWork,
        change: Change,
        shown: Option<ModulesState>,
    ) -> bool {
        if !self.modules_writable() {
            return false;
        }
        let Some(before) = self.module_state() else {
            return false;
        };
        if !self.modules.slot.claim(work.clone()) {
            return false;
        }
        if let Some(shown) = shown {
            let saved = before.clone();
            self.modules.rollback.with(|slot| *slot = Some(saved));
            self.keep_module_state(shown);
        }
        let boot_id = self.modules.boot_id.get().unwrap_or_default();
        let api = self.api();
        let answer = async move { api.change_modules(&boot_id, change).await };
        let sent = self
            .send_in_session(self.modules.slot, work, answer, |answer| {
                self.modules.rollback.with(|slot| *slot = None);
                let answer = answer.map(|answer| answer.after(&before));
                let (state, error) = settle(before, answer);
                if error.is_none()
                    && let Some((camera, language)) = self.modules.owner.get()
                    && let Some(cache) = self.records().module_cache(&camera, &language)
                {
                    cache.save_state(&state);
                }
                // A switch shows the value asked for until the slot is free,
                // and must not show the old value between the two.
                self.set_module_state(state);
                error
            })
            .await;
        // A cut change: the session's end freed the slot and put the state
        // back.
        let Sent::Answered(error) = sent else {
            return true;
        };
        // The GRKit settings come and go with the modules.
        self.refresh_camera_settings();
        if let Some(error) = error {
            if !error.is_transport() {
                self.refresh_modules();
            }
            self.change_failed(Alert::Module(error));
        } else {
            // A change of Enable can start or stop a feature with its tab.
            self.refresh_module_state();
        }
        true
    }
}
