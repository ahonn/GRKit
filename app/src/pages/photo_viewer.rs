//! A photo of the card on a page of its own, from the grid on a Look's page
//! (`Route::LookPhoto`): its preview, as large as the page lets it, and the
//! Look's other photos a swipe away. Share in the header sends the original
//! of the photo shown.

use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;

use crate::pages::share::{share_header_button, share_header_item};
use crate::store::{AppState, ShareTarget};
use crate::ui::{PageTitle, token};

pub fn look_photo_page(
    app: AppState,
    look: String,
    path: String,
    on_dismiss: impl Fn() + 'static,
) -> impl IntoElement {
    // The photos that the grid had when the page opened: a page that the
    // grid reads meanwhile does not move the photos under the person.
    let photos = untracked(|| app.look_photos(&look))
        .map(|list| list.photos)
        .unwrap_or_default();
    let start = photos.iter().position(|p| p.path == path).unwrap_or(0);
    let shown = signal(start);
    let names: Vec<String> = photos
        .iter()
        .map(|p| file_name(&p.path).to_owned())
        .collect();
    let paths: Vec<String> = photos.iter().map(|p| p.path.clone()).collect();
    let shown_path = move || paths.get(shown.get()).cloned();
    let ios_path = shown_path.clone();
    let size = signal((0.0_f32, 0.0_f32));
    crate::ui::app_page()
        .header_right_items(move || {
            let Some(path) = ios_path() else {
                return Vec::new();
            };
            let key = ShareTarget::Photo(path.clone());
            share_header_item(app, key, true, move || app.share_photo(path.clone()))
        })
        .header_right(dynamic(move || {
            let path = shown_path()?;
            let key = ShareTarget::Photo(path.clone());
            share_header_button(app, key, true, move || app.share_photo(path.clone()))
        }))
        .page_title(
            move || names.get(shown.get()).cloned().unwrap_or_default(),
            false,
        )
        // iOS's tab bar floats over the photo. Android's sits under the
        // page, and its place would stay empty without it.
        .hides_bottom_bar_when_pushed(cfg!(target_os = "ios"))
        .on_dismiss(on_dismiss)
        .child(
            view()
                .flex_1()
                .bg(move || token("list-background"))
                .on_layout(move |bounds: &Bounds<Points>| {
                    size.set((bounds.size.width.0, bounds.size.height.0))
                })
                .child(dynamic(move || {
                    let (width, height) = size.get();
                    (width > 0.0 && height > 0.0).then(|| {
                        // A new size keeps the photo in view.
                        let at = untracked(|| shown.get());
                        pager(app, &photos, at, width, height, shown)
                    })
                })),
        )
}

/// The photos side by side, one `width` wide each, starting at `at`.
fn pager(
    app: AppState,
    photos: &[grkit_protocol::photos::Photo],
    at: usize,
    width: f32,
    height: f32,
    shown: Signal<usize>,
) -> AnyElement {
    let pages = photos.iter().cloned().map(|photo| {
        view()
            .w(px(width))
            .h(px(height))
            .label(file_name(&photo.path).to_owned())
            .role(AccessibilityRole::Image)
            .child(dynamic(move || {
                app.photo_preview(&photo).map(|uri| {
                    image(ImageSrc::from(uri))
                        .absolute()
                        .inset_0()
                        .object_fit(ResizeMode::Contain)
                })
            }))
            .into_element()
    });
    scroll()
        .horizontal()
        .paging(true)
        .scrollbar(false)
        .size_full()
        .content_offset(Point {
            x: Points(width * at as f32),
            y: Points(0.0),
        })
        .on_scroll_end(move |offset: &Point<Points>| {
            shown.set((offset.x.0 / width).round().max(0.0) as usize)
        })
        .child(view().flex_row().children(pages))
        .into_element()
}

/// The file of a photo's path (`folder/file`).
pub(crate) fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}
