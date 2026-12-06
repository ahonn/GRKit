//! The system's own controls: switches, segmented controls and menus. The
//! phones have them (Android's switch and segmented button are Material 3's,
//! [`crate::ui::material`]; the menus are iOS's only); elsewhere the app's
//! drawn controls stand in for them.

use std::rc::Rc;

use nsh_base::{MenuButtonItem, context_menu, menu_button};
use nsh_core::{
    JsonValue,
    mobile::{SegmentedControlItem, segmented_control},
    platform::SWITCH_COMPONENT,
    prelude::*,
};

use crate::strings::tr;
use crate::ui::{Segment, held_menu, quiet_spinner, segmented, toggle_loading, token};

const IOS: bool = cfg!(target_os = "ios");
const PHONE: bool = cfg!(any(target_os = "ios", target_os = "android"));

/// The system's switch: `UISwitch` on iOS, Material 3's switch on Android.
///
/// `on` is the value to show: while `saving`, the value asked for, so the
/// switch does not move back until the camera answers. A spinner shows
/// beside it while `saving`. `flip` gets the value the user asks for. It is
/// on in `switch-on`, not in the tint: the tint marks what to act on, and a
/// switch that is on is a state.
pub fn system_switch(
    on: bool,
    label: String,
    enabled: bool,
    saving: bool,
    flip: impl Fn(bool) + 'static,
) -> AnyElement {
    system_switch_live(move || on, label, move || enabled, move || saving, flip)
}

/// [`system_switch`] that follows `on`, `enabled` and `saving` as they
/// change, without being made again: a switch made again under the finger
/// shows its move once more (iOS animates a new switch that is already on
/// screen to its value), so a row whose state changes keeps its switch.
pub fn system_switch_live(
    on: impl Fn() -> bool + Clone + 'static,
    label: String,
    enabled: impl Fn() -> bool + Clone + 'static,
    saving: impl Fn() -> bool + Clone + 'static,
    flip: impl Fn(bool) + 'static,
) -> AnyElement {
    if !PHONE {
        // The drawn switch has no move of its own to show again.
        let flip = Rc::new(flip);
        return dynamic(move || {
            let (flip, next) = (flip.clone(), !on());
            toggle_loading(on(), label.clone(), enabled(), saving(), move || flip(next))
                .into_element()
        })
        .into_element();
    }
    view()
        .flex_row()
        .items_center()
        .gap_2()
        // Its own dynamic: the spinner comes and goes, the switch stays.
        .child(dynamic(move || saving().then(|| quiet_spinner(18.0))))
        .child(if crate::ui::material::ANDROID {
            crate::ui::material::switch(on, label, enabled, flip)
        } else {
            native_switch(on, label, enabled, flip)
        })
        .into_element()
}

/// NSH's switch (`mobile::switch`, iOS) with its own on color: NSH's takes
/// the theme's `primary`, which the selected tab and the alerts take too.
fn native_switch(
    on: impl Fn() -> bool + 'static,
    label: String,
    enabled: impl Fn() -> bool + 'static,
    flip: impl Fn(bool) + 'static,
) -> AnyElement {
    // As NSH's: each flip bumps `revision` after the app has heard it, so
    // the switch shows `checked` again and a value the app keeps (a flip
    // the camera turned down) moves it back.
    let flips = signal(0u32);
    let mut switch = native(SWITCH_COMPONENT);
    if IOS {
        // UISwitch's own size, given here: the platform reports it only
        // after the switch is made, and a list made again (after a save)
        // would show its switches without width for a frame, pushed to the
        // edge of the screen. Liquid Glass (iOS 26) made it wider and lower.
        let (width, height) = if os_version().0 >= 26 {
            (63.0, 28.0)
        } else {
            (51.0, 31.0)
        };
        switch = switch.w(px(width)).h(px(height)).flex_shrink(0.0);
    }
    switch
        .prop("checked", move || JsonValue::Bool(on()))
        .prop("revision", move || JsonValue::from(flips.get()))
        .prop("disabled", move || JsonValue::Bool(!enabled()))
        .prop("accessibilityLabel", move || {
            JsonValue::from(label.as_str())
        })
        // One color, for the appearance shown: sent again when it changes.
        .prop("tint", || {
            JsonValue::from(color(token("switch-on")).to_hex())
        })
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

/// The system's segmented control: `UISegmentedControl` on iOS, Material
/// 3's segmented button on Android, the drawn one elsewhere.
pub fn system_segmented(items: Vec<Segment>) -> AnyElement {
    if crate::ui::material::ANDROID {
        return crate::ui::material::segmented(items);
    }
    if !IOS {
        return segmented(items).into_element();
    }
    let selected = items
        .iter()
        .position(|(_, selected, _)| *selected)
        .unwrap_or(items.len()) as u32;
    let segments = items
        .iter()
        .map(|(title, _, _)| SegmentedControlItem::new(title.clone()))
        .collect::<Vec<_>>();
    let actions = items
        .into_iter()
        .map(|(_, _, on_press)| on_press)
        .collect::<Vec<_>>();
    segmented_control()
        .items(segments)
        .selected_index(selected)
        .w_full()
        .on_change(move |index: &u32| {
            if let Some(action) = actions.get(*index as usize) {
                action();
            }
        })
        .into_element()
}

/// One entry of a [`Choices`] menu.
#[derive(Clone)]
pub struct Choice {
    id: String,
    label: String,
    checked: Option<bool>,
    destructive: bool,
}

impl Choice {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            checked: None,
            destructive: false,
        }
    }

    /// A value of a setting, checked when it is the current one.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }
}

/// A menu as data: iOS shows it as the system's menu, the other platforms
/// as the centered menu of [`held_menu`] with a Cancel.
#[derive(Clone)]
#[must_use]
pub struct Choices {
    title: String,
    choices: Vec<Choice>,
    pick: Rc<dyn Fn(&str)>,
}

impl Choices {
    pub fn new(
        title: impl Into<String>,
        choices: Vec<Choice>,
        pick: impl Fn(&str) + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            choices,
            pick: Rc::new(pick),
        }
    }

    fn items(&self) -> Vec<MenuButtonItem> {
        self.choices
            .iter()
            .map(|choice| {
                let mut item = MenuButtonItem::new(choice.id.clone(), choice.label.clone())
                    .destructive(choice.destructive);
                if let Some(checked) = choice.checked {
                    item = item.checked(checked);
                }
                item
            })
            .collect()
    }

    /// The centered menu, which has no check marks: a mark before the
    /// label stands in for one.
    pub fn show(&self) {
        let menu = self.clone();
        spawn(async move {
            let mut alert = held_menu(menu.title.clone());
            for choice in &menu.choices {
                let label = if choice.checked == Some(true) {
                    format!("✓ {}", choice.label)
                } else {
                    choice.label.clone()
                };
                alert = if choice.destructive {
                    alert.destructive(choice.id.clone(), label)
                } else {
                    alert.action(choice.id.clone(), label)
                };
            }
            let answer = alert.cancel("cancel", tr("looks.cancel", &[])).show().await;
            if let Some(id) = answer.ok().and_then(|a| a.action) {
                (menu.pick)(&id);
            }
        });
    }
}

/// A row whose tap opens `menu` in the middle of the screen, where iOS's
/// pull-down menu is not there to open (Android and the desktops; iOS rows
/// use [`menu_value`]). A row that cannot change opens nothing. The row
/// keeps its own pressed style.
pub fn menu_row(menu: Choices, enabled: bool, row: View) -> AnyElement {
    if !enabled {
        return row.into_element();
    }
    row.on_press(move || menu.show()).into_element()
}

/// The value at a row's end that opens `menu` (iOS): the system's
/// pull-down menu comes out of it, at the row's trailing edge, as a Form's
/// Picker opens. Like the Picker's, the menu has no title. The system's
/// button covers `content`, so `label`, the row's words, is what VoiceOver
/// says for it. `pad` is the room the row keeps above and below its words:
/// the button reaches over it, so the row's whole height at the value opens
/// the menu.
pub fn menu_value(menu: Choices, label: String, content: View, pad: f32) -> AnyElement {
    let pick = menu.pick.clone();
    menu_button()
        .self_stretch()
        .my(px(-pad))
        .flex_row()
        .items_center()
        .items(menu.items())
        .accessibility_label(Some(SharedString::from(label)))
        .on_select(move |id: &SharedString| pick(id))
        .child(content)
        .into_element()
}

/// A view a held finger opens `menu` on: iOS's context menu, which lifts
/// the view over the blurred screen; the centered menu elsewhere. `menu`
/// is read again when the view's state changes.
pub fn held_view(menu: impl Fn() -> Option<Choices> + 'static, content: View) -> AnyElement {
    let menu = Rc::new(menu);
    if IOS {
        let items = menu.clone();
        let title = menu.clone();
        return context_menu()
            .items(Prop::bind(move || {
                items().map(|m| m.items()).unwrap_or_default()
            }))
            .title(Prop::bind(move || {
                title().map(|m| SharedString::from(m.title))
            }))
            .on_select(move |id: &SharedString| {
                if let Some(m) = menu() {
                    (m.pick)(id);
                }
            })
            .trigger(content)
            .into_element();
    }
    content
        .on_long_press(move || {
            if let Some(m) = menu() {
                m.show();
            }
        })
        .into_element()
}
