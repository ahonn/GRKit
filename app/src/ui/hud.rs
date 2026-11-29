//! A modal that holds the app while a task runs, as GR Snap's "Preparing
//! to share": the screen dims, nothing under it takes touches, and a card
//! in the middle says what runs, with its progress when the task tells it,
//! and a way to stop it when it can stop.
//!
//! Only for a wait that the person cannot go on without, that can take a
//! while (the network, a conversion), and whose page has no place of its
//! own to show it: preparing a share link, opening one, importing a LUT. A
//! change with a button or a row to spin on shows it there instead.

use std::rc::Rc;

use nsh_base::theme;
use nsh_core::prelude::*;

use crate::ui::ty::text;
use crate::ui::{ButtonKind, ButtonSize, button, quiet_spinner, token};

/// What the modal shows.
#[derive(Clone)]
pub struct Hud {
    pub title: String,
    /// The share of the work done, from 0 to 1, when the task reports it.
    pub progress: Option<f32>,
    /// The title and action of the button that stops the task.
    pub cancel: Option<(String, Rc<dyn Fn()>)>,
}

impl PartialEq for Hud {
    fn eq(&self, other: &Self) -> bool {
        self.title == other.title
            && self.progress == other.progress
            && match (&self.cancel, &other.cancel) {
                (Some((a, f)), Some((b, g))) => a == b && Rc::ptr_eq(f, g),
                (None, None) => true,
                _ => false,
            }
    }
}

impl std::fmt::Debug for Hud {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Hud")
            .field("title", &self.title)
            .field("progress", &self.progress)
            .finish_non_exhaustive()
    }
}

/// The modal over the whole surface while `hud` gives one.
pub fn hud_layer(hud: impl Fn() -> Option<Hud> + 'static) -> impl IntoElement {
    dynamic(move || {
        let hud = hud()?;
        // The overlay covers the root view, bars and all, when it fills it.
        Some(
            overlay()
                .absolute()
                .inset_0()
                .items_center()
                .justify_center()
                .px(px(40.0))
                .bg(rgba(0x00000052))
                // The modal keeps the touches from what is under it.
                .on_press(|| {})
                .child(card(hud)),
        )
    })
}

fn card(hud: Hud) -> impl IntoElement {
    let Hud {
        title,
        progress,
        cancel,
    } = hud;
    view()
        .w_full()
        .max_w(px(300.0))
        .items_center()
        .gap(px(14.0))
        .px(px(22.0))
        .py(px(22.0))
        .rounded(px(18.0))
        .bg(move || token("list-card"))
        .shadow_lg()
        .role(AccessibilityRole::Alert)
        .label(title.clone())
        .accessibility_state(|| AccessibilityState {
            busy: true,
            ..AccessibilityState::default()
        })
        .child(match progress {
            // A task that reports its progress shows it; another one spins.
            Some(value) => crate::ui::progress_bar(value, title.clone()).into_element(),
            None => quiet_spinner(28.0),
        })
        .child(
            text(title)
                .w_full()
                .text_size(px(crate::ui::ty::HEADLINE))
                .font_weight(FontWeight::SEMIBOLD)
                .text_center()
                .text_color(move || theme().foreground),
        )
        .child(cancel.map(|(label, action)| {
            button(label, ButtonKind::Tinted, ButtonSize::Small, move || {
                action()
            })
        }))
}
