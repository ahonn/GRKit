use super::*;

impl AppState {
    pub fn set_module_enabled(self, id: &str, enabled: bool) {
        self.send_module_change(
            ModuleWork::Part(id.to_owned(), ModulePart::Enabled),
            Change::Patch(id.to_owned(), ModulePatch::enabled(enabled)),
            None,
        );
    }

    pub fn set_module_value(self, id: &str, key: &str, value: i64) {
        self.send_module_change(
            ModuleWork::Part(id.to_owned(), ModulePart::Setting(key.to_owned())),
            Change::Patch(id.to_owned(), ModulePatch::value(key, value)),
            None,
        );
    }

    /// Show or hide one value in ADJ. The last shown value stays.
    pub fn toggle_module_option(self, id: &str, value: i64) {
        let Some(row) = self.module_row(id) else {
            return;
        };
        let Some(options) = row.choices() else { return };
        let Some(next) = options.choices.toggled(value) else {
            return;
        };
        self.save_module_options(id, next, options.ordered, ModulePart::Option(value), false);
    }

    /// Move a shown value, both places counted among the shown values.
    pub fn move_module_option(self, id: &str, from: usize, to: usize) {
        let Some(options) = self.module_row(id).and_then(|row| row.choices()) else {
            return;
        };
        if from == to || !options.ordered {
            return;
        }
        self.save_module_options(
            id,
            options.choices.moved(from, to),
            true,
            ModulePart::Options,
            true,
        );
    }

    fn save_module_options(
        self,
        id: &str,
        choices: crate::domain::modules::OptionChoices,
        ordered: bool,
        part: ModulePart,
        show_at_once: bool,
    ) {
        let Some(state) = self.module_state() else {
            return;
        };
        let order = ordered.then(|| choices.order());
        let shown = show_at_once.then(|| state.with_choices(id, &choices, ordered));
        self.send_module_change(
            ModuleWork::Part(id.to_owned(), part),
            Change::Patch(
                id.to_owned(),
                ModulePatch::options(choices.hidden.clone(), order),
            ),
            shown,
        );
    }

    /// Move an orderable module, both places counted among the orderable
    /// modules.
    pub fn move_module(self, from: usize, to: usize) {
        let Some(state) = self.module_state() else {
            return;
        };
        if from == to {
            return;
        }
        let ids = state.moved_ids(from, to);
        let shown = state.with_order(&ids);
        self.hold_order(state, shown, Change::Order(ids));
    }

    /// Show the order that Edit made at once, and keep it for Done: one
    /// request for all the moves of a visit to Edit.
    fn hold_order(self, state: ModulesState, shown: ModulesState, change: Change) {
        let before = self.modules.order.get().map_or(state, |(before, _)| before);
        self.modules.order.set((before, change));
        self.keep_module_state(shown);
    }

    /// Done in Edit: send the order or layout that Edit made, after a change
    /// under way. Whether a change went to the camera.
    pub(in crate::store) async fn commit_module_order(self) -> bool {
        self.modules
            .order
            .commit(self.modules.slot, move |(before, change)| async move {
                let Some(shown) = self.module_state() else {
                    return false;
                };
                // The change goes from the state before Edit, so that a
                // refused one goes back to it; the list keeps showing the
                // new order.
                self.keep_module_state(before);
                self.module_change(ModuleWork::Order, change, Some(shown))
                    .await
            })
            .await
    }

    /// Done sent the order or layout, and the camera has not answered yet.
    pub(in crate::store) fn module_order_saving(self) -> bool {
        self.modules.order.saving()
    }

    /// The layout of ADJ, from a GRKit that takes a whole layout.
    pub fn module_layout(self) -> Option<ModuleLayout> {
        self.with_module_state(ModulesState::layout).flatten()
    }

    pub fn toolbar_max(self) -> usize {
        self.with_module_state(|s| s.toolbar_max)
            .flatten()
            .unwrap_or(0)
    }

    /// Move a module within its place of ADJ.
    pub fn move_in_place(self, place: ModulePlace, from: usize, to: usize) {
        if let Some(layout) = self.module_layout().filter(|_| from != to) {
            self.save_layout(layout.moved(place, from, to));
        }
    }

    /// Move a module to the end of another place of ADJ.
    pub fn move_to_place(self, id: &str, place: ModulePlace) {
        if let Some(layout) = self.module_layout() {
            self.save_layout(layout.placed(id, place));
        }
    }

    fn save_layout(self, layout: ModuleLayout) {
        let Some(state) = self.module_state() else {
            return;
        };
        let shown = state.with_layout(&layout);
        self.hold_order(state, shown, Change::Layout(layout));
    }
}
