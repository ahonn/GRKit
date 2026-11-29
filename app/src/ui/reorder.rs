//! Lists whose rows a handle moves (the Edit mode of Film Looks, Recipes
//! and Modules), the handle itself, and the check that shows or hides an
//! item in the camera menu.

use nsh_core::AccessibilityActionDef;
use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;

use crate::strings::tr;
use crate::ui::{busy_state, quiet_spinner, token};

/// A row's height until it measures itself: rows grow with their text.
const ROW_ESTIMATE: f32 = 64.0;
/// How near the top or the bottom of the visible page a dragged row's finger
/// starts to scroll it, in points.
const EDGE: f32 = 72.0;
/// The fastest that a drag scrolls the page, at the very edge (points per
/// second): about UIKit's reorder speed.
const EDGE_SPEED: f32 = 900.0;
/// How long a let-go row takes to land in its gap before the order commits.
const SETTLE: std::time::Duration = std::time::Duration::from_millis(180);

/// The scroll view of the page around a reorder list, which a dragged row
/// scrolls when its finger nears the top or the bottom of the screen, as
/// UIKit's reorder does. The page makes one and provides it before its
/// lists, and gives it to its scroll view (`pages::PageScroll`), which
/// keeps it up to date; a list without one does not scroll.
#[derive(Clone, Copy, PartialEq)]
pub struct ScrollFollow {
    pub scroller: ElementRef,
    /// The offset that `on_scroll` reports: 0 at the top of the content.
    pub offset: Signal<f32>,
    /// The height of the scroll view, and of its content.
    pub viewport: Signal<f32>,
    pub content: Signal<f32>,
    /// The page's insets at its top and bottom (the bars over it).
    pub insets: Signal<(f32, f32)>,
}

impl std::fmt::Debug for ScrollFollow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ScrollFollow").finish_non_exhaustive()
    }
}

impl Default for ScrollFollow {
    fn default() -> Self {
        Self::new()
    }
}

impl ScrollFollow {
    pub fn new() -> Self {
        Self {
            scroller: element_ref(),
            offset: signal(0.0),
            viewport: signal(0.0),
            content: signal(0.0),
            insets: signal((0.0, 0.0)),
        }
    }

    /// Scroll by `dy` points within the content, and answer how far it
    /// went.
    fn scroll_by(self, dy: f32) -> f32 {
        let (top, bottom) = self.insets.get();
        let max = (self.content.get() + top + bottom - self.viewport.get()).max(0.0);
        let current = self.offset.get();
        let next = (current + dy).clamp(0.0, max);
        if (next - current).abs() < 0.01 {
            return 0.0;
        }
        // iOS takes UIKit's content offset, which counts the inset above
        // the content; the offset `on_scroll` reports does not. Android's
        // scroll offset is the reported one.
        let raw = if cfg!(target_os = "ios") {
            next - top
        } else {
            next
        };
        self.scroller.scroll_to(point(px(0.0), px(raw)), false);
        self.offset.set(next);
        next - current
    }

    /// The part of the screen (page coordinates, top and bottom) that shows
    /// the page between its bars.
    async fn visible(self) -> Option<(f32, f32)> {
        let measured = self.scroller.measure().await?;
        let (top, bottom) = self.insets.get();
        let start = measured.page.y.0;
        Some((start + top, start + measured.frame.size.height.0 - bottom))
    }
}

/// A page whose reorder lists scroll its scroll view: `page` makes the
/// scroll view (`PageScroll` with `follows`) and what is in it, under an
/// owner of their own that provides the `ScrollFollow` they share, so that
/// no other page's lists find it. `page` gets whether the page is in Edit
/// and is made again only when that changes: a page in Edit takes no pull
/// to refresh, because Android's scroll view takes a drag down at the top
/// for a pull even while a handle holds it.
pub fn following<E: IntoElement + 'static>(
    editing: impl Fn() -> bool + 'static,
    page: impl Fn(bool) -> E + 'static,
) -> AnyElement {
    dynamic(move || {
        let editing = editing();
        untracked(|| {
            provide_context(ScrollFollow::new());
            page(editing).into_element()
        })
    })
}

/// How fast (points per second, negative upward) a drag whose finger is
/// at `y` scrolls a page that shows `top` to `bottom`: nothing away from
/// the edges; within `EDGE` of one, faster the deeper, as the square of the
/// depth, so that a finger near the edge creeps and one at it runs.
pub(crate) fn edge_speed(y: f32, top: f32, bottom: f32) -> f32 {
    let zone = EDGE.min((bottom - top) / 4.0).max(1.0);
    let depth = if y < top + zone {
        -(top + zone - y) / zone
    } else if y > bottom - zone {
        (y - (bottom - zone)) / zone
    } else {
        0.0
    };
    let depth = depth.clamp(-1.0, 1.0);
    depth * depth.abs() * EDGE_SPEED
}

/// Where row `from` lands when it moves to `to`, from where it is: past
/// the rows between, each by its own height.
pub(crate) fn slot_offset(heights: &[f32], from: usize, to: usize) -> f32 {
    if to > from {
        heights[from + 1..=to].iter().sum()
    } else {
        -heights[to..from].iter().sum::<f32>()
    }
}

/// Rows on a card. Its background shows where a dragged row will land.
pub fn list(rows: Vec<AnyElement>) -> impl IntoElement {
    let mut card = view()
        .rounded(px(crate::ui::list::SECTION_RADIUS))
        .overflow_hidden()
        .bg(move || token("list-separator"));
    for row in rows {
        card = card.child(row);
    }
    card
}

/// Rows that a handle moves in Edit, as UIKit's reorder moves them: the
/// dragged row stays under the finger, the rows it passes move aside so
/// the gap shows where it lands, the page scrolls while the finger is near
/// its top or bottom, and a let-go row slides into the gap before
/// `on_move` gets the place. `row` makes each row, with the handle's drag
/// when the list is movable.
pub fn reorder_list(
    count: usize,
    movable: bool,
    on_move: impl Fn(usize, usize) + Copy + 'static,
    row: impl Fn(usize, Option<RowGestures>) -> AnyElement,
) -> impl IntoElement {
    let follow = use_context::<ScrollFollow>();
    // The row being dragged; where its finger started and is (page
    // coordinates), and the page's offset when it started.
    let dragging = signal(None::<usize>);
    let start = signal(0.0f32);
    let finger = signal(0.0f32);
    let start_scroll = signal(0.0f32);
    // The visible part of the page, measured when a drag starts.
    let visible = signal(None::<(f32, f32)>);
    // The place a let-go row slides to before the order commits.
    let settling = signal(None::<usize>);
    // Rows grow with the text size, each by its own text.
    let heights = signal(vec![ROW_ESTIMATE; count]);
    let scroll = move || follow.map_or(0.0, |f| f.offset.get());
    // The finger's move plus the page's scroll: the row stays under it.
    let offset = move || finger.get() - start.get() + scroll() - start_scroll.get();
    let target = move || {
        dragging.get().map(|from| {
            settling
                .get()
                .unwrap_or_else(|| heights.with(|heights| reorder_target(heights, from, offset())))
        })
    };
    // A tick each time the gap moves to another place.
    let last_target = signal(None::<usize>);
    let tick = move || {
        let now = target();
        if now != last_target.get() {
            if last_target.get().is_some() && now.is_some() {
                haptic(Haptic::Selection);
            }
            last_target.set(now);
        }
    };
    let dragged_height = move |from: usize| heights.with(|heights| heights[from]);
    let end = move || {
        dragging.set(None);
        settling.set(None);
        last_target.set(None);
        visible.set(None);
    };
    // While a row is held, each frame scrolls the page by the finger's
    // depth into an edge.
    let follow_edges = move || {
        let Some(follow) = follow else { return };
        spawn(async move {
            visible.set(follow.visible().await);
            let mut last = std::time::Instant::now();
            while dragging.get().is_some() && settling.get().is_none() {
                next_frame().await;
                let now = std::time::Instant::now();
                let seconds = now.duration_since(last).as_secs_f32().min(1.0 / 30.0);
                last = now;
                let Some((top, bottom)) = visible.get() else {
                    continue;
                };
                let speed = edge_speed(finger.get(), top, bottom);
                if speed != 0.0 && follow.scroll_by(speed * seconds) != 0.0 {
                    tick();
                }
            }
        });
    };
    let rows = (0..count)
        .map(|index| {
            let lifted = move || dragging.get() == Some(index);
            // A row between the dragged row and its target moves one row
            // toward the place the dragged row left.
            let shift = move || match (dragging.get(), target()) {
                (Some(from), Some(to)) if from < index && index <= to => -dragged_height(from),
                (Some(from), Some(to)) if to <= index && index < from => dragged_height(from),
                _ => 0.0,
            };
            // The lifted row follows the finger, then slides into its gap.
            let lifted_y = move || match settling.get() {
                Some(to) => heights.with(|heights| slot_offset(heights, index, to)),
                None => offset(),
            };
            let gestures = movable.then(|| RowGestures {
                handle: Some(HandleDrag {
                    grant: Box::new(move |y| {
                        start.set(y);
                        finger.set(y);
                        start_scroll.set(scroll());
                        settling.set(None);
                        dragging.set(Some(index));
                        last_target.set(Some(index));
                        haptic(Haptic::Impact(HapticImpact::Light));
                        follow_edges();
                    }),
                    moved: Box::new(move |y| {
                        finger.set(y);
                        tick();
                    }),
                    release: Box::new(move || {
                        let to = target().unwrap_or(index);
                        settling.set(Some(to));
                        spawn(async move {
                            timer(SETTLE).await;
                            end();
                            on_move(index, to);
                        });
                    }),
                    terminate: Box::new(end),
                }),
            });
            view()
                .relative()
                .on_layout(move |bounds: &Bounds<Points>| {
                    let height = bounds.size.height.0;
                    if height > 0.0 && heights.with(|h| h[index] != height) {
                        heights.update(|h| h[index] = height);
                    }
                })
                .translate_y(move || px(if lifted() { lifted_y() } else { shift() }))
                .transition_transform()
                // A held row moves with the finger at once; it eases into
                // its gap, as the rows that make room do. Without a drag
                // nothing eases: the list made again in the new order
                // reuses these views, which must not slide back from the
                // places that the drag gave them.
                .duration(move || {
                    if dragging.get().is_none() || (lifted() && settling.get().is_none()) {
                        0.0_f32
                    } else {
                        SETTLE.as_millis() as f32
                    }
                })
                .z_index(move || if lifted() { 10 } else { 0 })
                .when(movable, |v| {
                    v.accessibility_actions(vec![
                        AccessibilityActionDef {
                            name: "move_earlier".into(),
                            label: Some(tr("looks.move_up", &[]).into()),
                        },
                        AccessibilityActionDef {
                            name: "move_later".into(),
                            label: Some(tr("looks.move_down", &[]).into()),
                        },
                    ])
                    .on_accessibility_action(move |action: &str| match action {
                        "move_earlier" => on_move(index, index.saturating_sub(1)),
                        "move_later" => on_move(index, (index + 1).min(count - 1)),
                        _ => {}
                    })
                })
                // The shadow of a lifted row.
                .child(
                    view()
                        .absolute()
                        .inset_0()
                        .bg(move || token("list-card"))
                        .shadow([BoxShadow {
                            offset_x: Points(0.0),
                            offset_y: Points(4.0),
                            blur: Points(14.0),
                            spread: Points(0.0),
                            color: rgba(0x00000033).into(),
                            inset: false,
                        }])
                        .opacity(move || if lifted() { 1.0_f32 } else { 0.0_f32 }),
                )
                .child(row(index, gestures))
                .into_element()
        })
        .collect();
    list(rows)
}

/// What a held row does in Edit: its handle's drag moves the row.
pub struct RowGestures {
    pub handle: Option<HandleDrag>,
}

/// What a handle's touch does to its row: it is lifted where the finger
/// went down, follows the finger by `moved`, and lands where it is let go.
/// Both take the finger's place on the screen (page coordinates).
pub struct HandleDrag {
    pub grant: Box<dyn Fn(f32)>,
    pub moved: Box<dyn Fn(f32)>,
    pub release: Box<dyn Fn()>,
    pub terminate: Box<dyn Fn()>,
}

/// Three lines: hold and drag to move the row.
const HANDLE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="14" viewBox="0 0 20 14" fill="none" stroke="#000000" stroke-width="2" stroke-linecap="round"><path d="M2 2h16M2 7h16M2 12h16"/></svg>"##;

/// The handle at the end of a row in Edit. It takes the touch as the
/// finger goes down, before a scroll view can, so a drag that starts on
/// it moves the row at once.
pub fn drag_handle(name: String, gestures: Option<RowGestures>) -> impl IntoElement {
    let drag = gestures.and_then(|g| g.handle);
    view()
        .size(px(crate::ui::touch_target()))
        .items_center()
        .justify_center()
        .role(AccessibilityRole::Button)
        .label(tr("looks.drag_named", &[("name", &name)]))
        .when_some(drag, |v, drag| {
            let HandleDrag {
                grant,
                moved,
                release,
                terminate,
            } = drag;
            v.claim_touches(TouchClaim::on_start())
                .keep_touches(true)
                .on_responder_grant(move |event: &ResponderEvent| grant(event.page.y.0))
                .on_responder_move(move |event: &ResponderEvent| moved(event.page.y.0))
                .on_responder_release(move |_: &ResponderEvent| release())
                .on_responder_terminate(move |_: &ResponderEvent| terminate())
        })
        .child(
            image(ImageSrc::svg_markup(HANDLE))
                .w(px(20.0))
                .h(px(14.0))
                .tint_color(move || token("list-secondary")),
        )
}

/// Whether an item shows in the camera menu, in Edit: a filled check in the
/// tint, or an empty ring. A spinner takes its place while it changes.
pub fn check_circle(
    on: bool,
    label: String,
    enabled: bool,
    loading: bool,
    on_press: impl Fn() + 'static,
) -> AnyElement {
    let mark: AnyElement = if loading {
        quiet_spinner(18.0)
    } else if on {
        view()
            .size(px(24.0))
            .rounded_full()
            .items_center()
            .justify_center()
            .bg(move || token("tint-fill"))
            .child(
                svg(ImageSrc::svg_markup(
                    r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#FFFFFF" stroke-width="3.4" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12.5l4.5 4.5L19 7"/></svg>"##,
                ))
                .size(px(13.0)),
            )
            .into_element()
    } else {
        view()
            .size(px(24.0))
            .rounded_full()
            .border(px(1.5))
            .border_color(move || token("list-chevron"))
            .into_element()
    };
    let pressable = enabled && !loading;
    view()
        .size(px(crate::ui::touch_target()))
        .flex_shrink(0.0)
        .items_center()
        .justify_center()
        .role(AccessibilityRole::Checkbox)
        .label(label)
        .accessibility_state(move || AccessibilityState {
            checked: Some(if on {
                nsh_core::Checked::True
            } else {
                nsh_core::Checked::False
            }),
            ..busy_state(loading)()
        })
        .disabled(!pressable)
        .opacity(if enabled || loading { 1.0 } else { 0.4 })
        .when(pressable, |v| v.on_press(on_press))
        .child(mark)
        .into_element()
}

/// Where a dragged row lands: `offset` points from row `from`, past each
/// row whose middle it reached. Rows differ in height at large text sizes.
fn reorder_target(heights: &[f32], from: usize, offset: f32) -> usize {
    let mut to = from;
    let mut passed = 0.0;
    let reach = offset.abs();
    let mut pass = |index: usize| {
        if reach < passed + heights[index] / 2.0 {
            return false;
        }
        passed += heights[index];
        to = index;
        true
    };
    if offset > 0.0 {
        for index in from + 1..heights.len() {
            if !pass(index) {
                break;
            }
        }
    } else {
        for index in (0..from).rev() {
            if !pass(index) {
                break;
            }
        }
    }
    to
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drag_lands_by_the_real_row_heights() {
        let heights = [64.0, 120.0, 64.0];
        assert_eq!(super::reorder_target(&heights, 0, 59.0), 0);
        assert_eq!(super::reorder_target(&heights, 0, 60.0), 1);
        assert_eq!(super::reorder_target(&heights, 0, 151.0), 1);
        assert_eq!(super::reorder_target(&heights, 0, 152.0), 2);
        assert_eq!(super::reorder_target(&heights, 2, -59.0), 2);
        assert_eq!(super::reorder_target(&heights, 2, -60.0), 1);
        assert_eq!(super::reorder_target(&heights, 2, -900.0), 0);
    }

    #[test]
    fn a_drag_scrolls_faster_the_deeper_it_is_in_an_edge() {
        // A page that shows 100 to 900: the edges are 72 deep.
        assert_eq!(edge_speed(500.0, 100.0, 900.0), 0.0);
        assert_eq!(edge_speed(172.0, 100.0, 900.0), 0.0);
        let near = edge_speed(150.0, 100.0, 900.0);
        let deep = edge_speed(110.0, 100.0, 900.0);
        assert!(near < 0.0 && deep < near);
        assert_eq!(edge_speed(40.0, 100.0, 900.0), -EDGE_SPEED);
        assert_eq!(edge_speed(900.0, 100.0, 900.0), EDGE_SPEED);
        assert!(edge_speed(850.0, 100.0, 900.0) > 0.0);
    }

    #[test]
    fn a_row_lands_past_the_rows_between() {
        let heights = [60.0, 80.0, 60.0, 100.0];
        assert_eq!(slot_offset(&heights, 0, 2), 140.0);
        assert_eq!(slot_offset(&heights, 3, 1), -140.0);
        assert_eq!(slot_offset(&heights, 2, 2), 0.0);
    }
}
