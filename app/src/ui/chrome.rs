//! Inset grouped lists and shared controls.

use std::time::Duration;

use nsh_base::{progress, theme};
use nsh_core::prelude::*;

use crate::ui::ty::text;

use grkit_core::cover::Cover;

use crate::domain::CameraModel;

const ART_GR3: ImageAsset = asset!("art-gr3.png");
const ART_GR3X: ImageAsset = asset!("art-gr3x.png");
const ART_GR4: ImageAsset = asset!("art-gr4.png");
const GR_SNAP: ImageAsset = asset!("gr-snap.png");
/// The line art redrawn for row thumbnails, about 44 points wide: a heavier
/// line than the large art scaled down, in a 132 x 84 box.
const ROW_ART_GR3: &str = include_str!("art/gr3-row.svg");
const ROW_ART_GR3X: &str = include_str!("art/gr3x-row.svg");
const ROW_ART_GR4: &str = include_str!("art/gr4-row.svg");
/// The widest that [`camera_art`] draws with the row art.
const ROW_ART_MAX: f32 = 80.0;

/// The platform's own loader, which each platform registers as a native
/// view: Material 3's circular progress indicator on Android
/// (`MaterialComponents.kt`), iOS's `UIActivityIndicatorView`
/// (`platform::ios::activity`).
pub const ACTIVITY_COMPONENT: &str = "grkit/activity";

/// The platform's loader in the tint color, `size` points square. Where no
/// platform view exists (desktop runs, headless tests) a turning arc stands
/// in for it.
pub fn activity_indicator(size: f32) -> AnyElement {
    tinted_indicator(size, token("tint"))
}

/// The platform's loader in `tint`, for a surface the tint color does not
/// read on.
pub fn tinted_indicator(size: f32, tint: AdaptiveColor) -> AnyElement {
    if cfg!(any(target_os = "ios", target_os = "android")) {
        native(ACTIVITY_COMPONENT)
            .size(px(size))
            .prop("light", serde_json::json!(tint.light.to_hex()))
            .prop("dark", serde_json::json!(tint.dark.to_hex()))
            .into_element()
    } else {
        view()
            .size(px(size))
            .text_color(move || tint)
            .child(
                svg(nsh_core::element::ImageSrc::svg_markup(
                    r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.6" stroke-linecap="round"><path d="M12 3a9 9 0 1 1-9 9"/></svg>"#,
                ))
                .size(px(size))
                .animate_spin(),
            )
            .into_element()
    }
}

/// How long a wait lasts before its spinner shows, so that a fast change
/// does not flash one.
const SPINNER_DELAY: Duration = Duration::from_millis(180);

/// A signal that turns true once the wait has lasted [`SPINNER_DELAY`].
fn after_spinner_delay() -> Signal<bool> {
    let shown = signal(false);
    spawn(async move {
        timer(SPINNER_DELAY).await;
        shown.set(true);
    });
    shown
}

/// A loader that holds its place and shows after [`SPINNER_DELAY`].
pub fn quiet_spinner(size: f32) -> AnyElement {
    let shown = after_spinner_delay();
    view()
        .size(px(size))
        .child(dynamic(move || {
            shown.get().then(|| activity_indicator(size))
        }))
        .into_element()
}

/// `content` in its place, with a spinner over it while `loading`. The
/// content keeps the size of the control and stays until the spinner shows.
pub fn loading_content(
    loading: bool,
    size: f32,
    tint: AdaptiveColor,
    content: impl IntoElement,
) -> AnyElement {
    if !loading {
        return content.into_element();
    }
    let shown = after_spinner_delay();
    view()
        .relative()
        .items_center()
        .justify_center()
        .child(
            view()
                .opacity(move || if shown.get() { 0.0_f32 } else { 1.0_f32 })
                .child(content),
        )
        .child(dynamic(move || {
            shown.get().then(|| {
                view()
                    .absolute()
                    .inset_0()
                    .items_center()
                    .justify_center()
                    .child(tinted_indicator(size, tint))
            })
        }))
        .into_element()
}

/// The boundary of a control that shows no fill of its own, such as an
/// empty circle or a text field: 3:1 or better on every surface of both
/// themes. Decorative separators keep `theme().border`.
pub fn control_border() -> AdaptiveColor {
    theme().muted_foreground
}

/// The press area that brings a control drawn `height` points tall to the
/// platform's touch target.
pub fn vertical_hit_slop(height: f32) -> EdgeInsets {
    let extra = Points(((touch_target() - height) / 2.0).max(0.0));
    EdgeInsets {
        top: extra,
        right: Points(0.0),
        bottom: extra,
        left: Points(0.0),
    }
}

/// The accessibility state of a control that is working.
pub fn busy_state(loading: bool) -> impl Fn() -> AccessibilityState + 'static {
    move || AccessibilityState {
        busy: loading,
        disabled: loading,
        ..AccessibilityState::default()
    }
}

/// Minimum touch target for the current platform.
pub fn touch_target() -> f32 {
    if cfg!(target_os = "android") {
        48.0
    } else {
        44.0
    }
}

pub fn gr_snap_icon() -> ImageAsset {
    GR_SNAP
}

pub fn token(name: &'static str) -> AdaptiveColor {
    theme().color(name).unwrap_or_else(|| theme().background)
}

/// The menu of a held row. On iOS it is a centered alert, since an action
/// sheet there opens at the edge of the screen; Android lists its actions in
/// a centered dialog, which an alert with more than three actions cannot do.
pub fn held_menu(title: impl Into<SharedString>) -> nsh_base::AlertDialogOptions {
    let menu = nsh_base::alert_dialog().title(title);
    if cfg!(target_os = "ios") {
        menu
    } else {
        menu.action_sheet()
    }
}

/// A page of the navigation stacks. Android's bar otherwise takes its colors
/// from the activity's light theme, whatever the appearance.
pub fn app_page() -> nsh_core::element::NavPage {
    nsh_base::nav_page().header_style_with(bar_style)
}

/// The title of a page in its bar. iOS keeps the system title. Android's
/// toolbar draws its title at 20 sp, smaller than Material 3: the page draws
/// its own instead, at 22 sp on every page, the root of a tab as a page
/// pushed above it. `root` names the root page of a tab.
pub trait PageTitle: Sized {
    fn page_title<T>(self, title: T, root: bool) -> Self
    where
        T: IntoReactive<SharedString> + Clone + 'static;
}

impl PageTitle for nsh_core::element::NavPage {
    fn page_title<T>(self, title: T, _root: bool) -> Self
    where
        T: IntoReactive<SharedString> + Clone + 'static,
    {
        let screen = self.title(title.clone());
        if !cfg!(target_os = "android") {
            return screen;
        }
        screen.header_title(
            crate::ui::ty::text(title)
                .text_size(px(22.0))
                .number_of_lines(1)
                .text_color(move || theme().foreground)
                .role(AccessibilityRole::Header),
        )
    }
}

/// The bar in the fill of the page under it, so the two read as one.
/// Android's bar otherwise takes its colors from the activity's light
/// theme, whatever the appearance.
fn bar_style(s: nsh_core::element::StyleRefinement) -> nsh_core::element::StyleRefinement {
    let s = s.bg(token("list-background"));
    if cfg!(target_os = "android") {
        s.text_color(theme().foreground)
            .tint_color(theme().foreground)
    } else {
        s
    }
}

/// A page whose top can be a photo ([`crate::ui::detail_header`]): while
/// `over_photo`, the bar is see-through over the photo and its buttons are
/// white. The bar has no title: the page shows it.
pub fn photo_page(over_photo: impl Fn() -> bool + Clone + 'static) -> nsh_core::element::NavPage {
    nsh_base::nav_page()
        .header_title(view())
        .header_transparent(over_photo.clone())
        .header_style_with(move |s| {
            if over_photo() {
                s.tint_color(rgb(0xFFFFFF))
            } else {
                bar_style(s)
            }
        })
}

/// Floating sheet surface, with an opaque fill in light mode.
pub fn sheet_surface() -> Rgba {
    if dark() {
        rgba(0x242424FF)
    } else {
        rgba(0xFFFFFFFF)
    }
}

/// Line art for a model, tinted with the text color: the row art up to
/// [`ROW_ART_MAX`] wide, the large art above it.
pub fn camera_art(model: CameraModel, width: f32, faded: bool) -> AnyElement {
    let opacity = if faded {
        move || if dark() { 0.22_f32 } else { 0.32_f32 }
    } else {
        move || if dark() { 0.85_f32 } else { 1.0_f32 }
    };
    if width <= ROW_ART_MAX {
        let markup = match model {
            CameraModel::Gr3 => ROW_ART_GR3,
            CameraModel::Gr3x => ROW_ART_GR3X,
            CameraModel::Gr4 => ROW_ART_GR4,
        };
        return svg(nsh_core::element::ImageSrc::svg_markup(markup))
            .w(px(width))
            .h(px(width * 84.0 / 132.0))
            .flex_shrink(0.0)
            .text_color(move || theme().foreground)
            .opacity(opacity)
            .into_element();
    }
    let asset = match model {
        CameraModel::Gr3 => ART_GR3,
        CameraModel::Gr3x => ART_GR3X,
        CameraModel::Gr4 => ART_GR4,
    };
    image(asset)
        .w(px(width))
        .object_fit(ResizeMode::Contain)
        .tint_color(move || theme().foreground)
        .opacity(opacity)
        .into_element()
}

/// Full-width primary action inside a sheet.
pub fn sheet_primary_button(
    title: impl Into<String>,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    sheet_primary_button_loading(title, false, on_press)
}

/// [`sheet_primary_button`] with a spinner in place of its title while
/// `loading`.
pub fn sheet_primary_button_loading(
    title: impl Into<String>,
    loading: bool,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    let title = title.into();
    view()
        .w_full()
        .min_h(px(50.0))
        .py_3()
        .rounded_full()
        .items_center()
        .justify_center()
        // The brand tint, as the main buttons of the pages.
        .bg(move || token("tint-fill"))
        .role(AccessibilityRole::Button)
        .label(title.clone())
        .accessibility_state(busy_state(loading))
        .when(!loading, |v| {
            v.on_press(on_press).active(|s| s.opacity(0.72))
        })
        .child(loading_content(
            loading,
            20.0,
            rgb(0xFFFFFF).into(),
            text(title)
                .text_size(px(crate::ui::ty::BUTTON))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(0xFFFFFF)),
        ))
}

/// The touch target of a [`secondary_button`], and the part of it below its
/// one line of title (a 20-point line).
const SECONDARY_HEIGHT: f32 = 44.0;
const SECONDARY_SLACK: f32 = (SECONDARY_HEIGHT - 20.0) / 2.0;

pub fn secondary_button(
    title: impl Into<String>,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    secondary_button_loading(title, false, on_press)
}

/// [`secondary_button`] with a spinner in place of its title while
/// `loading`.
pub fn secondary_button_loading(
    title: impl Into<String>,
    loading: bool,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    let title = title.into();
    // The other ways out under the main button: links in the tint, as the
    // links below a page's content (`text_link`). The touch target reaches
    // below the title; on the native sheet that part overlaps the sheet's
    // bottom padding instead of adding to it, so a sheet that ends with a
    // link keeps the same space under it as above its title.
    view()
        .w_full()
        .min_h(px(SECONDARY_HEIGHT))
        .when(NATIVE_SHEET, |v| v.mb(px(-SECONDARY_SLACK)))
        .items_center()
        .justify_center()
        .role(AccessibilityRole::Button)
        .label(title.clone())
        .accessibility_state(busy_state(loading))
        .when(!loading, |v| {
            v.on_press(on_press).active(|s| s.opacity(0.72))
        })
        .child(loading_content(
            loading,
            18.0,
            token("tint"),
            text(title)
                .text_size(px(crate::ui::ty::SUBHEADLINE))
                .font_weight(FontWeight::MEDIUM)
                .text_color(move || token("tint")),
        ))
}

#[derive(Clone, Copy)]
pub enum StepState {
    Done,
    Current,
    Waiting,
    /// The step an error stopped at.
    Failed,
}

/// iOS presents the sheets natively: the system draws the grabber, the
/// bar buttons and the bottom safe area.
pub const NATIVE_SHEET: bool = cfg!(target_os = "ios");

/// The mark of a step an error stopped at: a white cross on amber.
pub fn failed_icon(size: f32) -> impl IntoElement {
    view()
        .size(px(size))
        .rounded_full()
        .items_center()
        .justify_center()
        .bg(rgb(0xB45309))
        .child(
            svg(nsh_core::element::ImageSrc::svg_markup(
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="12" height="12" viewBox="0 0 12 12" fill="none" stroke="#FFFFFF" stroke-width="2.4" stroke-linecap="round"><path d="M2 2l8 8M10 2l-8 8"/></svg>"##,
            ))
            .size(px(size * 0.45)),
        )
}

/// Controls scoped to the connection flow.
pub fn connection_button(title: String, on_press: impl Fn() + 'static) -> AnyElement {
    if crate::ui::material::ANDROID {
        let spec = crate::ui::material::ButtonSpec {
            title,
            label: None,
            variant: crate::ui::material::Variant::Filled,
            height: 50.0,
            padding: 20.0,
            wide: true,
            container: token("tint-fill"),
            content: rgb(0xFFFFFF).into(),
            enabled: true,
            loading: false,
            trailing: None,
        };
        return crate::ui::material::button(spec, on_press);
    }
    view()
        .w_full()
        .min_h(px(50.0))
        .py_3()
        .rounded_full()
        .items_center()
        .justify_center()
        .bg(move || token("tint-fill"))
        .role(AccessibilityRole::Button)
        .label(title.clone())
        .on_press(on_press)
        .active(|s| s.opacity(0.72))
        .child(
            text(title)
                .text_size(px(crate::ui::ty::BUTTON))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(0xFFFFFF)),
        )
        .into_element()
}

pub fn connection_icon(path: &'static str) -> impl IntoElement {
    svg(nsh_core::element::ImageSrc::svg_markup(&format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="{path}"/></svg>"#
    ))).size(px(20.0))
}

/// The buttons at the end of a page header (Android), as a toolbar's
/// actions: Material 3's icon and text buttons. iOS shows its native bar
/// buttons instead.
pub fn header_buttons(buttons: impl IntoIterator<Item = AnyElement>) -> impl IntoElement {
    let mut row = view().flex_row().items_center();
    for button in buttons {
        row = row.child(button);
    }
    row
}

/// The press ripple of a header button: a 40-point circle for an icon,
/// which stays in its touch target and so in the header; the button's
/// bounds for a title.
fn header_ripple(borderless: bool) -> nsh_core::Ripple {
    nsh_core::Ripple {
        borderless,
        radius: borderless.then_some(nsh_core::Points(20.0)),
        ..nsh_core::Ripple::default()
    }
}

/// A 24-point stroked icon in a header, in a touch target of its own:
/// Material 3's icon button on Android.
pub fn header_icon(
    path: &'static str,
    label: String,
    enabled: bool,
    on_press: impl Fn() + 'static,
) -> AnyElement {
    if crate::ui::material::ANDROID {
        return crate::ui::material::icon_button(path, label, enabled, false, on_press);
    }
    view()
        .size(px(touch_target()))
        .items_center()
        .justify_center()
        .role(AccessibilityRole::Button)
        .label(label)
        .opacity(if enabled { 1.0 } else { 0.38 })
        .when(enabled, |v| {
            v.on_press(on_press).ripple(header_ripple(true))
        })
        .text_color(move || theme().foreground)
        .child(svg(nsh_core::element::ImageSrc::svg_markup(&format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="{path}"/></svg>"#
        )))
        .size(px(24.0)))
        .into_element()
}

/// A [`header_icon`] in a container of its own, for a header over a photo:
/// Material 3's filled tonal icon button on Android, white in both
/// appearances as the photo's own buttons. Elsewhere the plain header icon
/// stands in for it.
pub fn header_photo_icon(
    path: &'static str,
    label: String,
    on_press: impl Fn() + 'static,
) -> AnyElement {
    if crate::ui::material::ANDROID {
        return crate::ui::material::icon_button(path, label, true, true, on_press);
    }
    header_icon(path, label, true, on_press)
}

/// A title in a header, such as Edit.
pub fn header_text(title: String, on_press: impl Fn() + 'static) -> AnyElement {
    header_text_enabled(title, true, on_press)
}

/// A [`header_text`] that is dimmed and takes no press unless `enabled`,
/// such as Save before the form is ready. Material 3's text button on
/// Android.
pub fn header_text_enabled(
    title: String,
    enabled: bool,
    on_press: impl Fn() + 'static,
) -> AnyElement {
    if crate::ui::material::ANDROID {
        return crate::ui::material::text_button(title, enabled, false, on_press);
    }
    view()
        .min_h(px(touch_target()))
        .px_3()
        .rounded_full()
        .items_center()
        .justify_center()
        .role(AccessibilityRole::Button)
        .label(title.clone())
        .accessibility_state(move || AccessibilityState {
            disabled: !enabled,
            ..AccessibilityState::default()
        })
        .opacity(if enabled { 1.0 } else { 0.38 })
        .when(enabled, |v| {
            v.on_press(on_press).ripple(header_ripple(false))
        })
        .child(
            text(title)
                .text_size(px(crate::ui::ty::SUBHEADLINE))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(move || theme().foreground),
        )
        .into_element()
}

/// A text header button whose action runs: a spinner before its dimmed
/// title, which takes no press until the action ends.
pub fn header_text_busy(title: String) -> AnyElement {
    if crate::ui::material::ANDROID {
        return crate::ui::material::text_button(title, false, true, || {});
    }
    view()
        .flex_row()
        .min_h(px(touch_target()))
        .px_3()
        .gap_2()
        .items_center()
        .justify_center()
        .label(title.clone())
        .accessibility_state(busy_state(true))
        .child(quiet_spinner(16.0))
        .child(
            view().opacity(0.4).child(
                text(title)
                    .text_size(px(crate::ui::ty::SUBHEADLINE))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(move || theme().foreground),
            ),
        )
        .into_element()
}

/// A header button that works: a spinner in its place.
pub fn header_busy(label: String) -> AnyElement {
    view()
        .size(px(touch_target()))
        .items_center()
        .justify_center()
        .label(label)
        .accessibility_state(busy_state(true))
        .child(quiet_spinner(20.0))
        .into_element()
}

/// One segment: its title, whether it is selected, and its action.
pub type Segment = (String, bool, Box<dyn Fn()>);

/// Segmented control, drawn as Material 3's segmented button: an outlined
/// pill of equal segments, the selected one filled and checked.
pub fn segmented(items: Vec<Segment>) -> impl IntoElement {
    const HEIGHT: f32 = 40.0;
    const CHECK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12.5l4.5 4.5L19 7.5"/></svg>"#;
    let mut row = view()
        .flex_row()
        .h(px(HEIGHT))
        .rounded_full()
        .overflow_hidden()
        .border_1()
        .border_color(move || theme().border);
    for (index, (title, selected, on_press)) in items.into_iter().enumerate() {
        row =
            row.child(
                view()
                    .flex_1()
                    .flex_row()
                    .gap(px(6.0))
                    .px_2()
                    .items_center()
                    .justify_center()
                    .hit_slop(vertical_hit_slop(HEIGHT))
                    .role(AccessibilityRole::Tab)
                    .label(title.clone())
                    .accessibility_state(move || AccessibilityState {
                        selected,
                        ..AccessibilityState::default()
                    })
                    .when(index > 0, |v| {
                        v.border_l_1().border_l_color(move || theme().border)
                    })
                    .when(selected, |v| v.bg(move || theme().accent))
                    .on_press(on_press)
                    .ripple(nsh_core::Ripple::default())
                    .text_color(move || theme().foreground)
                    .child(selected.then(|| {
                        svg(nsh_core::element::ImageSrc::svg_markup(CHECK)).size(px(18.0))
                    }))
                    .child(
                        text(title)
                            .text_size(px(crate::ui::ty::SUBHEADLINE))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(move || theme().foreground)
                            .number_of_lines(1),
                    ),
            );
    }
    row
}

/// On/off switch in the brand tint.
///
/// A spinner shows in its thumb while `loading`.
pub fn toggle_loading(
    on: bool,
    label: String,
    enabled: bool,
    loading: bool,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    let enabled = enabled && !loading;
    let spinner_tint: AdaptiveColor = if on {
        token("button")
    } else {
        theme().background
    };
    view()
        .w(px(51.0))
        .h(px(31.0))
        .p(px(0.5))
        .rounded_full()
        .border(px(1.5))
        .border_color(move || {
            if on {
                token("button")
            } else {
                control_border()
            }
        })
        .hit_slop(vertical_hit_slop(31.0))
        .flex_row()
        .justify_start()
        .when(on, |v| v.justify_end())
        .bg(move || if on { token("button") } else { theme().card })
        .opacity(if enabled || loading { 1.0 } else { 0.4 })
        .role(AccessibilityRole::Switch)
        .label(label)
        .accessibility_state(move || AccessibilityState {
            checked: Some(if on {
                nsh_core::Checked::True
            } else {
                nsh_core::Checked::False
            }),
            disabled: !enabled,
            busy: loading,
            ..AccessibilityState::default()
        })
        .when(enabled, |v| v.on_press(on_press))
        .child(
            view()
                .size(px(27.0))
                .rounded_full()
                .items_center()
                .justify_center()
                // Off: the color of the outline, which reads on the empty
                // track in both themes.
                .bg(move || {
                    if on {
                        token("button-foreground")
                    } else {
                        control_border()
                    }
                })
                .shadow([BoxShadow {
                    offset_x: Points(0.0),
                    offset_y: Points(2.0),
                    blur: Points(4.0),
                    spread: Points(0.0),
                    color: rgba(0x00000026).into(),
                    inset: false,
                }])
                .child(
                    loading
                        .then(|| loading_content(true, 16.0, spinner_tint, view().size(px(16.0)))),
                ),
        )
}

/// A Look cover, `size` points wide ([`crate::ui::cover_thumb`]).
pub fn cover_view(cover: &Cover, size: f32, faded: bool) -> AnyElement {
    crate::ui::cover_thumb(cover, size, faded)
}

/// The chevron at the end of a row that opens a page.
pub fn chevron() -> impl IntoElement {
    image(nsh_core::element::ImageSrc::svg_markup(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="14" viewBox="0 0 8 14" fill="none" stroke="#000000" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M1 1l6 6-6 6"/></svg>"##,
    ))
    .w(px(8.0))
    .h(px(14.0))
    .tint_color(move || theme().muted_foreground)
}

/// A black bar with its percentage: an update or an import under way.
pub fn progress_bar(value: f32, label: String) -> impl IntoElement {
    let percent = (value * 100.0).clamp(0.0, 100.0);
    view()
        .w_full()
        .flex_row()
        .items_center()
        .gap(px(10.0))
        .child(
            progress()
                .flex_1()
                .value(percent)
                .accessibility_label(label)
                .track_style(|s| {
                    s.h(px(4.0))
                        .rounded(px(2.0))
                        .overflow_hidden()
                        .bg(move || if dark() { rgb(0x3A3A3C) } else { rgb(0xE3E3E8) })
                })
                .indicator_style(|s| s.h(px(4.0)).bg(move || theme().foreground)),
        )
        .child(
            text(format!("{percent:.0}%"))
                .text_size(px(crate::ui::ty::FOOTNOTE))
                .text_color(move || theme().muted_foreground),
        )
}
