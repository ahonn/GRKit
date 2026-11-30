//! Short states beside a title or on a card: In Use, Current, an update to
//! install, a change that waits for a restart; and the connection line of
//! a camera.

use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;

use crate::ui::token;
use crate::ui::ty::text;

/// The colors of a [`chip`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChipTone {
    /// A check before the title, in the text color on a gray fill: the
    /// thing in use or current. A state, so not the tint, which marks what
    /// to act on.
    Current,
    /// White on the tint: something to act on, such as an update.
    Strong,
    /// Orange on its soft fill: a change that waits for a restart.
    Pending,
    /// Gray: a plain fact, such as B&W.
    Neutral,
}

impl ChipTone {
    /// The token names of its fill and ink; `None` for the fixed white ink
    /// of [`ChipTone::Strong`].
    pub fn tokens(self) -> (&'static str, Option<&'static str>) {
        match self {
            ChipTone::Current => ("list-separator", Some("foreground")),
            ChipTone::Strong => ("tint", None),
            ChipTone::Pending => ("pending-soft", Some("pending")),
            ChipTone::Neutral => ("list-separator", Some("list-secondary")),
        }
    }
}

/// A capsule of `title` in the colors of `tone`.
pub fn chip(title: impl Into<String>, tone: ChipTone) -> AnyElement {
    let (fill, ink) = tone.tokens();
    let ink = move || match ink {
        Some(name) => token(name),
        None => rgb(0xFFFFFF).into(),
    };
    view()
        .h(px(24.0))
        .px(px(9.0))
        .flex_row()
        .flex_shrink(0.0)
        .rounded_full()
        .items_center()
        .justify_center()
        .gap(px(3.0))
        .bg(move || token(fill))
        .child((tone == ChipTone::Current).then(|| check(11.0, ink)))
        .child(
            text(title.into())
                .text_size(px(crate::ui::ty::CAPTION))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(ink),
        )
        .into_element()
}

/// A state at the end of a list row, in place of a Small button in the same
/// column (Current, On camera): the button's height and title size, so the
/// column keeps one height and one right edge.
pub fn row_chip(title: impl Into<String>, tone: ChipTone) -> AnyElement {
    let (fill, ink) = tone.tokens();
    let ink = move || match ink {
        Some(name) => token(name),
        None => rgb(0xFFFFFF).into(),
    };
    let size = crate::ui::ButtonSize::Small;
    view()
        .h(px(size.height()))
        .px(px(10.0))
        .flex_row()
        .flex_shrink(0.0)
        .rounded_full()
        .items_center()
        .justify_center()
        .gap(px(4.0))
        .bg(move || token(fill))
        .child((tone == ChipTone::Current).then(|| check(13.0, ink)))
        .child(
            text(title.into())
                .text_size(px(crate::ui::ty::SUBHEADLINE))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(ink),
        )
        .into_element()
}

/// The check of a [`ChipTone::Current`] chip, `size` points, in `ink`.
fn check(size: f32, ink: impl Fn() -> AdaptiveColor + Copy + 'static) -> AnyElement {
    svg(ImageSrc::svg_markup(CHECK))
        .size(px(size))
        .text_color(ink)
        .into_element()
}

const CHECK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12.5l4.5 4.5L19 7.5"/></svg>"#;

/// A camera's connection: a green dot and `title` while `online`, else
/// `title` alone in the secondary color.
pub fn status_line(title: impl Into<String>, online: bool) -> AnyElement {
    view()
        .flex_row()
        .items_center()
        .gap(px(6.0))
        .child(online.then(|| {
            view()
                .size(px(8.0))
                .rounded_full()
                .bg(move || token("online-dot"))
        }))
        .child(
            text(title.into())
                .text_size(px(crate::ui::ty::SUBHEADLINE))
                .text_color(move || {
                    if online {
                        token("online")
                    } else {
                        token("list-secondary")
                    }
                }),
        )
        .into_element()
}
