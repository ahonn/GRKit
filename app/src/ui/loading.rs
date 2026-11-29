//! Static placeholders that hold the geometry of what loads, with no shimmer
//! and no artificial delay: a page keeps its layout from the connect to the
//! read lists, and only the words change.
use nsh_core::prelude::*;

use crate::strings::tr;
use crate::ui::ty::text;
use crate::ui::{busy_state, token};

/// A gray bar in place of words that are not read yet.
pub fn skeleton_bar(width: f32, height: f32) -> AnyElement {
    view()
        .w(px(width))
        .h(px(height))
        .rounded(px(height / 2.0))
        .bg(move || token("skeleton"))
        .into_element()
}

/// The place of a large button whose action is not known yet: its area,
/// still.
pub fn button_skeleton() -> AnyElement {
    view()
        .w_full()
        .h(px(50.0))
        .rounded(px(20.0))
        .bg(move || token("skeleton-area"))
        .label(tr("loading.reading", &[]))
        .accessibility_state(busy_state(true))
        .into_element()
}

/// The photo card of the Look in use before it is read: its area, the cover
/// and the two lines at its foot, at the places of the photo card's own.
pub fn hero_skeleton() -> AnyElement {
    view()
        .w_full()
        .h(px(super::media::HERO_HEIGHT))
        .bg(move || token("skeleton-area"))
        .child(
            view()
                .absolute()
                .left(px(14.0))
                .bottom(px(14.0))
                .flex_row()
                .items_end()
                .gap(px(12.0))
                .child(
                    view()
                        .w(px(56.0))
                        .h(px(56.0 * 34.0 / 40.0))
                        .rounded(px(3.0))
                        .bg(move || token("skeleton")),
                )
                .child(
                    view()
                        .gap(px(8.0))
                        .pb(px(3.0))
                        .child(skeleton_bar(72.0, 10.0))
                        .child(skeleton_bar(132.0, 18.0)),
                ),
        )
        .label(tr("loading.reading", &[]))
        .accessibility_state(busy_state(true))
        .into_element()
}

/// A row with a cover before it is read: the cover, the name and the line
/// under it, in the geometry of a list row with a subtitle.
pub fn cover_row_skeleton() -> AnyElement {
    view()
        .flex_row()
        .items_center()
        .gap_3()
        .pl_4()
        .min_h(px(super::list::ROW_TWO_LINES))
        .child(
            view()
                .w(px(40.0))
                .h(px(40.0 * 34.0 / 40.0))
                .rounded(px(3.0))
                .bg(move || token("skeleton")),
        )
        .child(
            view()
                .flex_1()
                .pr_4()
                .py(px(10.0))
                .gap(px(6.0))
                .child(skeleton_bar(96.0, 14.0))
                .child(skeleton_bar(56.0, 10.0)),
        )
        .label(tr("loading.reading", &[]))
        .accessibility_state(busy_state(true))
        .into_element()
}

/// The leading tile of a row not read yet: a cover's, or a square icon's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RowTile {
    /// No tile and one line: a plain row, such as a setting.
    None,
    /// A cover, this wide.
    Cover(f32),
    /// A square tile, such as a module's icon.
    Square(f32),
}

/// One row of a list not read yet: its tile, and bars for the title and the
/// line under it, in the geometry of a list row with a subtitle; a plain
/// row has the title's bar only.
fn row_shape(tile: RowTile, last: bool) -> View {
    let plain = tile == RowTile::None;
    let tile = match tile {
        RowTile::None => None,
        RowTile::Cover(width) => Some((width, width * 34.0 / 40.0, 3.0)),
        RowTile::Square(side) => Some((side, side, side / 4.0)),
    };
    view()
        .flex_row()
        .items_center()
        .gap_3()
        .pl_4()
        .min_h(px(if plain {
            super::list::ROW_PLAIN
        } else {
            super::list::ROW_TWO_LINES
        }))
        .child(tile.map(|(width, height, radius)| {
            view()
                .w(px(width))
                .h(px(height))
                .rounded(px(radius))
                .bg(move || token("skeleton"))
        }))
        .child(
            view()
                .flex_1()
                .self_stretch()
                .justify_center()
                .pr_4()
                .py(px(10.0))
                .gap(px(6.0))
                .child(skeleton_bar(112.0, 14.0))
                .child((!plain).then(|| skeleton_bar(64.0, 10.0)))
                .child((!last).then(|| {
                    view()
                        .absolute()
                        .left(px(0.0))
                        .right(px(0.0))
                        .bottom(px(0.0))
                        .h(px(0.5))
                        .bg(move || token("list-separator"))
                })),
        )
}

/// A list not read yet: a card of `count` rows that hold the place of its
/// rows, without words.
pub fn rows_skeleton(count: usize, tile: RowTile) -> AnyElement {
    view()
        .rounded(px(super::list::SECTION_RADIUS))
        .overflow_hidden()
        .bg(move || token("list-card"))
        .children((0..count).map(|index| row_shape(tile, index + 1 == count)))
        .label(tr("loading.reading", &[]))
        .accessibility_state(busy_state(true))
        .into_element()
}

/// A grid of Looks not read yet: `count` cells of the cover grid, each the
/// frame of a sample photo and a bar for the name.
pub fn grid_skeleton(count: usize) -> AnyElement {
    use super::cover_grid::{GRID_COLUMNS, GRID_GAP, GRID_ROW_GAP};
    let mut grid = view().grid().grid_cols(GRID_COLUMNS).gap(px(GRID_GAP));
    for _ in 0..count {
        grid = grid.child(
            view()
                .pb(px(GRID_ROW_GAP - GRID_GAP))
                .gap(px(8.0))
                .child(
                    view()
                        .w_full()
                        .aspect_ratio(3.0 / 2.0)
                        .rounded(px(8.0))
                        .bg(move || token("skeleton-area")),
                )
                .child(view().px(px(2.0)).child(skeleton_bar(64.0, 10.0))),
        );
    }
    grid.label(tr("loading.reading", &[]))
        .accessibility_state(busy_state(true))
        .into_element()
}

/// A first read that failed, in the place and the height of `placeholder`
/// (one of the skeletons above): why, and another try. No spinner stays.
pub fn load_failed(
    placeholder: AnyElement,
    message: String,
    retry: impl Fn() + 'static,
) -> AnyElement {
    view()
        .child(
            view()
                .opacity(0.0)
                .accessibility_elements_hidden(true)
                .child(placeholder),
        )
        .child(
            view()
                .absolute()
                .inset_0()
                .rounded(px(super::list::SECTION_RADIUS))
                .bg(move || token("skeleton-area"))
                .items_center()
                .justify_center()
                .gap_3()
                .px(px(24.0))
                .child(
                    text(message)
                        .text_size(px(crate::ui::ty::SUBHEADLINE))
                        .line_height(px(20.0))
                        .text_center()
                        .text_color(move || token("list-secondary")),
                )
                .child(super::button(
                    tr("looks.retry", &[]),
                    super::ButtonKind::Tinted,
                    super::ButtonSize::Small,
                    retry,
                )),
        )
        .into_element()
}
