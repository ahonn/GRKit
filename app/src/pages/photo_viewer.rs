//! A photo of the card on a page of its own, from the grid on a Look's page
//! (`Route::LookPhoto`): its preview, as large as the page lets it, and the
//! Look's other photos a swipe away. Share in the header sends the original
//! of the photo shown; with My Photos, More makes it the Look's featured
//! photo.

use grkit_protocol::photos::Photo;
use nsh_base::alert_dialog;
use nsh_core::element::ImageSrc;
use nsh_core::element::desktop::MenuItem;
use nsh_core::element::header::HeaderItem;
use nsh_core::prelude::*;

use crate::records::{PictureSource, PictureStyle};
use crate::strings::tr;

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
    let listed = photos.clone();
    let shown_photo = move || listed.get(shown.get()).cloned();
    let ios_photo = shown_photo.clone();
    let (ios_look, android_look) = (look.clone(), look.clone());
    let size = signal((0.0_f32, 0.0_f32));
    crate::ui::app_page()
        .header_right_items(move || {
            let Some(photo) = ios_photo() else {
                return Vec::new();
            };
            let mut items: Vec<HeaderItem> = more_header_item(app, &ios_look, photo.clone())
                .into_iter()
                .collect();
            let path = photo.path;
            let key = ShareTarget::Photo(path.clone());
            items.extend(share_header_item(app, key, true, move || {
                app.share_photo(path.clone())
            }));
            items
        })
        .header_right(dynamic(move || {
            let photo = shown_photo()?;
            let more = more_header_button(app, &android_look, photo.clone());
            let path = photo.path;
            let key = ShareTarget::Photo(path.clone());
            let share = share_header_button(app, key, true, move || app.share_photo(path.clone()));
            let buttons: Vec<AnyElement> = share.into_iter().chain(more).collect();
            Some(crate::ui::header_buttons(buttons).into_element())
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

/// Whether `photo` shows over the Look `look` as its chosen photo.
fn is_picture(app: AppState, look: &str, photo: &Photo) -> bool {
    let picture = app.look_picture_choice(look);
    picture.shows == PictureSource::Chosen && picture.chosen.as_deref() == Some(&photo.path)
}

/// More in the header (iOS): the native menu with Use as Featured Photo,
/// checked for the photo that shows over the Look. Only with My Photos:
/// the sample photo shows over every Look otherwise.
fn more_header_item(app: AppState, look: &str, photo: Photo) -> Option<HeaderItem> {
    if app.picture_style() != PictureStyle::Mine {
        return None;
    }
    let current = is_picture(app, look, &photo);
    let busy = app.choosing_look_picture(look);
    let look = look.to_owned();
    let choose = MenuItem::new(tr("looks.use_as_picture", &[]))
        .symbol("photo")
        .checked(current)
        .on_select(move || {
            if !current {
                app.choose_look_picture(look.clone(), photo.clone());
            }
        });
    Some(
        HeaderItem::symbol("ellipsis.circle")
            .key("more")
            .label(tr("cam.more", &[]))
            .disabled(busy)
            .menu([choose]),
    )
}

/// More in the header (Android): Use as Featured Photo in an action
/// sheet, a spinner while the phone reads the photo. Only with My Photos.
fn more_header_button(app: AppState, look: &str, photo: Photo) -> Option<AnyElement> {
    if app.picture_style() != PictureStyle::Mine {
        return None;
    }
    if app.choosing_look_picture(look) {
        return Some(crate::ui::header_busy(tr("cam.more", &[])));
    }
    let current = is_picture(app, look, &photo);
    let look = look.to_owned();
    let open = move || {
        let (look, photo) = (look.clone(), photo.clone());
        spawn(async move {
            let answer = alert_dialog()
                .title(file_name(&photo.path).to_owned())
                .action_sheet()
                .action("choose", tr("looks.use_as_picture", &[]))
                .cancel("cancel", tr("looks.cancel", &[]))
                .show()
                .await;
            let chosen = answer.ok().and_then(|a| a.action).as_deref() == Some("choose");
            if chosen && !current {
                app.choose_look_picture(look, photo);
            }
        });
    };
    Some(crate::ui::header_icon(
        crate::pages::camera::MORE_PATH,
        tr("cam.more", &[]),
        true,
        open,
    ))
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
