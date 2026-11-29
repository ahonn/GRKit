//! Rename in the platform's own text alert. It closes on Save, so a name the
//! camera refused comes back the next time the alert opens.

use nsh_core::prelude::*;

use super::AppState;
use crate::domain::looks::NAME_MAX;
use crate::platform::{self, NamePrompt};
use crate::strings::tr;

/// What a name was typed for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum NameTarget {
    Look(String),
    Recipe(u32),
    /// An item of the collection (`domain::library`).
    Phone(String),
}

impl AppState {
    pub fn ask_rename_look(self, id: String) {
        let current = self.look(&id).map(|l| l.name).unwrap_or_default();
        self.ask_name(
            NameTarget::Look(id),
            tr("looks.rename_title", &[]),
            tr("looks.name_note", &[]),
            current,
        );
    }

    pub fn ask_rename_recipe(self, id: u32) {
        let current = self.recipe(id).and_then(|r| r.name).unwrap_or_default();
        self.ask_name(
            NameTarget::Recipe(id),
            tr("recipes.rename", &[]),
            tr("recipes.name_note", &[]),
            current,
        );
    }

    pub fn ask_rename_phone_item(self, id: String) {
        let Some(item) = self.phone_item(&id) else {
            return;
        };
        let note = match item.file.kind {
            crate::domain::library::Kind::Look => "looks.name_note",
            crate::domain::library::Kind::Recipe => "phone.recipe_name_note",
        };
        self.ask_name(
            NameTarget::Phone(id),
            tr("recipes.rename", &[]),
            tr(note, &[]),
            item.file.name,
        );
    }

    fn ask_name(self, target: NameTarget, title: String, message: String, current: String) {
        let allow_empty = matches!(target, NameTarget::Recipe(_));
        let value = self
            .name_draft
            .get()
            .filter(|(of, _)| *of == target)
            .map_or(current, |(_, name)| name);
        let prompt = NamePrompt {
            title,
            message,
            value,
            max: NAME_MAX,
            allow_empty,
            save: tr("looks.save", &[]),
            cancel: tr("looks.cancel", &[]),
        };
        self.root.run(|| {
            spawn(async move {
                let Some(name) = platform::ask_name(prompt).await else {
                    self.name_draft.set(None);
                    return;
                };
                // The alert keeps Save off for an invalid name; spaces at
                // either end are not part of it.
                let name = name.trim().to_owned();
                self.name_draft.set(Some((target.clone(), name.clone())));
                match target {
                    NameTarget::Look(id) => self.rename_look(id, name),
                    NameTarget::Recipe(id) => self.rename_recipe(id, name),
                    NameTarget::Phone(id) => {
                        if self.rename_phone_item(&id, &name) {
                            self.clear_name_draft();
                        } else {
                            self.show_toast(tr("phone.name_invalid", &[]));
                        }
                    }
                }
            });
        });
    }

    /// The typed name is saved, or its camera is gone.
    pub(super) fn clear_name_draft(self) {
        self.name_draft.set(None);
    }
}
