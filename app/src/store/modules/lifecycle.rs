use super::*;

impl AppState {
    /// Open the Modules page over the camera tab.
    pub fn open_modules_page(self) {
        self.set_tab(Tab::Camera);
        if !self.modules_page_open() {
            self.push(Route::Modules);
        }
        self.shown(Surface::Modules);
    }

    /// Where the Modules page is on the camera tab's stack, when it is open.
    fn modules_page_depth(self) -> Option<usize> {
        (0..MAX_DEPTH).find(|depth| self.route_at(Tab::Camera, *depth) == Some(Route::Modules))
    }

    pub(in crate::store) fn modules_page_open(self) -> bool {
        self.modules_page_depth().is_some()
    }

    /// Close the Modules page and the pages above it.
    pub(in crate::store) fn close_modules_page(self) {
        if let Some(depth) = self.modules_page_depth() {
            self.pop_to(Tab::Camera, depth);
        }
    }

    /// Close the pages above the Modules page.
    pub(in crate::store) fn close_module_subpages(self) {
        if let Some(depth) = self.modules_page_depth() {
            self.pop_to(Tab::Camera, depth + 1);
        }
    }

    /// The session's part in the modules: the tabs follow what runs from
    /// the first screen on, and the Modules page shows the rest. A loss
    /// keeps the catalog and the state, for the page without a camera.
    pub(in crate::store) fn modules_on(self, event: SessionEvent) {
        match event {
            SessionEvent::Started => {
                self.reset_module_read();
                self.refresh_modules_shown();
            }
            SessionEvent::Ended => self.reset_module_read(),
            // A module changed in MENU or ADJ. A read under way reads again.
            SessionEvent::Changed(_) => {
                if !self.modules.read.changed() && !self.module_busy() {
                    self.refresh_modules_shown();
                }
            }
            SessionEvent::Shown(Surface::Modules) => {
                if self.camera_online() {
                    self.refresh_modules();
                } else {
                    self.adopt_module_cache();
                }
            }
            SessionEvent::Pulled(Surface::Modules | Surface::Camera) => self.refresh_modules(),
            _ => {}
        }
    }

    /// A session started or ended: a read or change that it cut off never
    /// reports back. The catalog and the state stay, for the page without a
    /// camera.
    fn reset_module_read(self) {
        self.modules.read.reset();
        self.modules.error.set(None);
        self.modules.slot.reset();
        self.modules.block.set(None);
        self.modules.writable.set(false);
        self.modules.boot_id.set(None);
        self.modules.editing.set(false);
        self.modules.order.discard();
        // A change the session's end cut off: the next read says what the
        // camera kept.
        if let Some(before) = self.modules.rollback.with(Option::take) {
            self.keep_module_state(before);
        }
    }

    /// Keep a state. A feature that stopped closes its tab, and one that
    /// started is read.
    pub(super) fn set_module_state(self, state: ModulesState) {
        let before = self.with_module_state(|s| s.features).flatten();
        let after = state.features;
        self.keep_module_state(state);
        if before == after {
            return;
        }
        let looks_were_on = before.is_none_or(|features| features.looks);
        let recipes_were_on = before.is_none_or(|features| features.recipes);
        if self.looks_available() {
            if !looks_were_on {
                self.refresh_looks();
            }
        } else if self.tab() == Tab::Looks {
            self.leave_stopped_tab(Tab::Looks);
        }
        if self.recipes_available() {
            if !recipes_were_on {
                self.refresh_recipes();
            }
        } else if self.tab() == Tab::Recipes {
            self.leave_stopped_tab(Tab::Recipes);
        }
    }

    fn leave_stopped_tab(self, tab: Tab) {
        self.pop_to(tab, 0);
        self.set_tab(Tab::Camera);
        self.notify(Notice::FeatureOff(tab));
    }
}
