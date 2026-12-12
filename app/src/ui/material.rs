//! Android's system controls: Material 3, drawn by Compose
//! (`app/android/src/studio/techflow/grkit/MaterialComponents.kt`) and
//! shown as native components. The pages keep their own layout; each
//! control takes its colors from the app's theme, not the wallpaper's.

use nsh_base::theme;
use nsh_core::{JsonValue, prelude::*};

use crate::ui::{Segment, control_border, token, touch_target};

pub const ANDROID: bool = cfg!(target_os = "android");

/// A color of the theme in both appearances, as a prop: the control picks
/// the one shown.
fn adaptive(color: AdaptiveColor) -> JsonValue {
    serde_json::json!({ "light": color.light.to_hex(), "dark": color.dark.to_hex() })
}

/// Material 3's minimum width of a button with a title.
const BUTTON_MIN_WIDTH: f32 = 58.0;

/// Room for the difference between this copy of the title and Compose's.
const TITLE_SLACK: f32 = 4.0;

/// A box for a Compose button with a title, as wide as the button: an
/// unseen copy of the title in Material's label size sets its width, so
/// NSH lays the row out at the right width from the first frame (the
/// Compose view reports no size until it has composed). `extra` is the
/// room for what stands beside the title, such as an icon.
fn titled_box(
    title: &str,
    text_size: f32,
    padding: f32,
    extra: f32,
    control: AnyElement,
) -> AnyElement {
    view()
        .relative()
        .h_full()
        .flex_shrink(0.0)
        .min_w(px(BUTTON_MIN_WIDTH))
        .items_center()
        .justify_center()
        .child(
            view()
                .flex_row()
                .px(px(padding))
                .opacity(0.0)
                .accessibility_elements_hidden(true)
                .child(
                    crate::ui::ty::text(title.to_owned())
                        .text_size(px(text_size))
                        .font_weight(FontWeight::MEDIUM)
                        .number_of_lines(1),
                )
                // Compose spaces Material's letters a little wider.
                .child(view().w(px(extra + TITLE_SLACK))),
        )
        .child(view().absolute().inset_0().child(control))
        .into_element()
}

/// The look of a [`button`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant {
    /// The filled button: the main action.
    Filled,
    /// The filled tonal button: an action in a row or a card.
    Tonal,
    /// The text button: a link.
    Text,
}

/// A [`button`]: its title and its size and colors, in the app's terms.
pub struct ButtonSpec {
    pub title: String,
    /// What screen readers say, when the title alone is not enough.
    pub label: Option<String>,
    pub variant: Variant,
    /// The button's height; its view reaches the touch target around it.
    pub height: f32,
    /// The margin on each side of the title.
    pub padding: f32,
    /// Across its container; otherwise as wide as its title.
    pub wide: bool,
    pub container: AdaptiveColor,
    pub content: AdaptiveColor,
    pub enabled: bool,
    /// The action runs: a spinner takes the title's place.
    pub loading: bool,
    /// A stroked icon after the title: its path, the side of its viewport,
    /// and its size.
    pub trailing: Option<(&'static str, f32, f32)>,
}

/// Material 3's button (filled, filled tonal or text) in the app's sizes and
/// colors. A button lower than the touch target takes the target's height
/// and gives the difference back in its margins, so the layout keeps the
/// button's own height.
pub fn button(spec: ButtonSpec, on_press: impl Fn() + 'static) -> AnyElement {
    let target = spec.height.max(touch_target());
    let overhang = (target - spec.height) / 2.0;
    let (trailing, viewport, size) = spec.trailing.unwrap_or(("", 24.0, 18.0));
    let (title, wide, padding) = (spec.title.clone(), spec.wide, spec.padding);
    // Material's label sizes: title medium on a large button, label large.
    let text_size = if spec.height >= 44.0 { 16.0 } else { 14.0 };
    let extra = if trailing.is_empty() { 0.0 } else { 6.0 + size };
    let control = native("grkit/button")
        .size_full()
        .prop("title", JsonValue::from(spec.title))
        .prop("label", JsonValue::from(spec.label.unwrap_or_default()))
        .prop(
            "variant",
            JsonValue::from(match spec.variant {
                Variant::Filled => "filled",
                Variant::Tonal => "tonal",
                Variant::Text => "text",
            }),
        )
        .prop("height", JsonValue::from(spec.height))
        .prop("padding", JsonValue::from(spec.padding))
        .prop("wide", JsonValue::Bool(spec.wide))
        .prop("container", adaptive(spec.container))
        .prop("content", adaptive(spec.content))
        .prop("enabled", JsonValue::Bool(spec.enabled))
        .prop("loading", JsonValue::Bool(spec.loading))
        .prop("trailing", JsonValue::from(trailing))
        .prop("trailingViewport", JsonValue::from(viewport))
        .prop("trailingSize", JsonValue::from(size))
        .on_native_event(move |event: &NativeEvent| {
            if &*event.name == "press" {
                on_press();
            }
        })
        .into_element();
    if wide {
        return view()
            .w_full()
            .h(px(target))
            .my(px(-overhang))
            .child(control)
            .into_element();
    }
    view()
        .h(px(target))
        .my(px(-overhang))
        .child(titled_box(&title, text_size, padding, extra, control))
        .into_element()
}

/// Material 3's icon button in a 48-point touch target: the standard one in
/// a header, or with `photo` the filled tonal one that reads over a photo.
pub fn icon_button(
    path: &'static str,
    label: String,
    enabled: bool,
    photo: bool,
    on_press: impl Fn() + 'static,
) -> AnyElement {
    native("grkit/icon-button")
        .size(px(touch_target()))
        .prop("path", JsonValue::from(path))
        .prop("label", JsonValue::from(label))
        .prop("enabled", JsonValue::Bool(enabled))
        .prop("photo", JsonValue::Bool(photo))
        .prop("color", adaptive(theme().foreground))
        .on_native_event(move |event: &NativeEvent| {
            if &*event.name == "press" {
                on_press();
            }
        })
        .into_element()
}

/// Material 3's text button, such as Edit, as wide as its title. While `busy` a
/// spinner shows before its dimmed title, and it takes no press.
pub fn text_button(
    title: String,
    enabled: bool,
    busy: bool,
    on_press: impl Fn() + 'static,
) -> AnyElement {
    // Material's text button: 12 beside the title; a spinner and its gap
    // before it while busy.
    let control = native("grkit/text-button")
        .size_full()
        .prop("title", JsonValue::from(title.clone()))
        .prop("enabled", JsonValue::Bool(enabled))
        .prop("busy", JsonValue::Bool(busy))
        .prop("color", adaptive(theme().foreground))
        .on_native_event(move |event: &NativeEvent| {
            if &*event.name == "press" {
                on_press();
            }
        })
        .into_element();
    view()
        .h(px(touch_target()))
        .child(titled_box(
            &title,
            14.0,
            12.0,
            if busy { 24.0 } else { 0.0 },
            control,
        ))
        .into_element()
}

/// Material 3's switch, 52 by 32 points, on in `switch-on` and off in the
/// outline of the app's drawn controls. The app owns
/// the value, as NSH's switch: each flip bumps `revision` after the app
/// has heard it, so the switch shows `on` again and a flip the app turned
/// down moves back.
pub fn switch(
    on: impl Fn() -> bool + 'static,
    label: String,
    enabled: impl Fn() -> bool + 'static,
    flip: impl Fn(bool) + 'static,
) -> AnyElement {
    let flips = signal(0u32);
    native("grkit/switch")
        .w(px(52.0))
        .h(px(32.0))
        .flex_shrink(0.0)
        .prop("checked", move || JsonValue::Bool(on()))
        .prop("revision", move || JsonValue::from(flips.get()))
        .prop("disabled", move || JsonValue::Bool(!enabled()))
        .prop("accessibilityLabel", JsonValue::from(label))
        .prop("color", adaptive(token("switch-on")))
        .prop("offColor", adaptive(control_border()))
        .prop("offTrack", adaptive(token("skeleton-area")))
        .on_native_event(move |event: &NativeEvent| {
            if &*event.name == "change"
                && let Some(checked) = event.data.as_bool()
            {
                flip(checked);
                // The flip can make the list again, which disposes this
                // switch: the new one shows the value that the app keeps.
                if let Some(n) = flips.try_get() {
                    flips.try_set(n.wrapping_add(1));
                }
            }
        })
        .into_element()
}

/// Material 3's single-choice segmented button, as wide as its parent and
/// 40 points tall; the selected segment is filled in a neutral gray
/// (`segment_fill`).
pub fn segmented(items: Vec<Segment>) -> AnyElement {
    let selected = items
        .iter()
        .position(|(_, selected, _)| *selected)
        .map_or(-1, |index| index as i64);
    let titles = items
        .iter()
        .map(|(title, _, _)| JsonValue::from(title.as_str()))
        .collect::<Vec<_>>();
    let actions = items
        .into_iter()
        .map(|(_, _, on_press)| on_press)
        .collect::<Vec<_>>();
    native("grkit/segmented")
        .w_full()
        .h(px(40.0))
        .prop("items", JsonValue::Array(titles))
        .prop("selected", JsonValue::from(selected))
        .prop("selectedColor", adaptive(crate::ui::chrome::segment_fill()))
        .prop("color", adaptive(theme().foreground))
        .prop("border", adaptive(theme().border))
        .on_native_event(move |event: &NativeEvent| {
            if &*event.name == "change"
                && let Some(action) = event
                    .data
                    .as_u64()
                    .and_then(|index| actions.get(index as usize))
            {
                action();
            }
        })
        .into_element()
}
