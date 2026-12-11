//! Photos that carry a Look: the large card of what the camera uses, the
//! header of a Look or recipe page, and the capsule button over a photo.

use grkit_core::cover::Cover;
use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;

use crate::ui::ty::text;
use crate::ui::{cover_thumb, token};

/// The height of a [`photo_hero`] on a phone.
pub const HERO_HEIGHT: f32 = 232.0;

/// The photo of a [`detail_header`], and how far the page's sheet and the
/// cover reach over it.
pub const HEADER_PHOTO_HEIGHT: f32 = 330.0;
pub const HEADER_SHEET_OVERLAP: f32 = 30.0;
pub const HEADER_COVER_SIZE: f32 = 88.0;
/// The cover's top: it sits across the sheet's edge.
const HEADER_COVER_TOP: f32 = HEADER_PHOTO_HEIGHT - 68.0;

/// The fill under a photo that has not come yet, and under a card without
/// one.
const DARK_FILL: u32 = 0x2C2C2E;

/// What a [`photo_hero`] shows at its start, beside its title.
enum HeroMark {
    None,
    Cover(Cover),
    /// Neither a recipe nor a Look is in use.
    Empty,
    /// The camera's own Image Control of this type is in use.
    ImageControl(usize),
}

/// The large card of what the camera uses: a photo with the Look, its
/// cover, and a title over the photo's foot. Build it with [`photo_hero`].
/// A photo that may change while it shows (`photo_with`).
pub(crate) type PhotoSource = std::rc::Rc<dyn Fn() -> Option<ImageSrc>>;

/// How long a new photo takes to fade in over the one before it.
const PHOTO_FADE_MS: f32 = 250.0;

/// The photo of a source over the whole of its frame ([`fading_photo`]).
pub(crate) struct FadingPhoto {
    pub element: AnyElement,
    /// 1 while a photo shows, else 0; it fades with the first photo, for
    /// what shows only over a photo.
    pub presence: AnimatedValue,
}

/// The photo of `source` over the whole of its frame, cropped to fill it.
/// A new photo fades in over the one before, which stays until the fade
/// ends, so the frame does not flash empty between them; without a photo
/// the frame's own fill shows.
pub(crate) fn fading_photo(source: PhotoSource) -> FadingPhoto {
    // Only a different photo starts a fade: the source also reads what
    // changes while the photo stays.
    let current = computed(move || source());
    let first = untracked(|| current.get());
    let presence = animated_value(if first.is_some() { 1.0 } else { 0.0 });
    let under = signal(first.clone());
    let over = signal(first);
    let fade = animated_value(1.0);
    effect(move || {
        let now = current.get();
        if untracked(|| over.get()) == now {
            return;
        }
        let Some(photo) = now else {
            presence.set(0.0);
            under.set(None);
            over.set(None);
            return;
        };
        if untracked(|| over.with(Option::is_none)) {
            presence.timing(1.0, PHOTO_FADE_MS, Easing::EaseOut);
        }
        // Clear first: the new photo comes in clear over the one before.
        fade.set(0.0);
        over.set(Some(photo.clone()));
        let end = fade.timing(1.0, PHOTO_FADE_MS, Easing::EaseOut);
        // A newer photo ends this run and this task with it.
        spawn(async move {
            if end.await {
                under.set(Some(photo));
            }
        });
    });
    let layer = |photo: ImageSrc| {
        image(photo)
            .absolute()
            .inset_0()
            .object_fit(ResizeMode::Cover)
    };
    let element = view()
        .absolute()
        .inset_0()
        .child(dynamic(move || under.get().map(layer)))
        .child(dynamic(move || {
            over.get().map(|photo| {
                view()
                    .absolute()
                    .inset_0()
                    .bind_opacity(&fade)
                    .child(layer(photo))
            })
        }))
        .into_element();
    FadingPhoto { element, presence }
}

/// The photo of `source` over the whole of its frame ([`fading_photo`]).
fn cover_photo(source: PhotoSource) -> AnyElement {
    fading_photo(source).element
}

pub struct PhotoHero {
    kicker: String,
    title: String,
    photo: Option<PhotoSource>,
    center: Option<AnyElement>,
    mark: HeroMark,
    open: Option<Box<dyn Fn()>>,
    /// The key the page it opens zooms from, on iOS
    /// ([`crate::ui::look_zoom`]).
    zoom: Option<std::sync::Arc<str>>,
    test_id: Option<String>,
}

/// A card titled `title`, with `kicker` above the title (Film Look · In Use).
pub fn photo_hero(kicker: impl Into<String>, title: impl Into<String>) -> PhotoHero {
    PhotoHero {
        kicker: kicker.into(),
        title: title.into(),
        photo: None,
        center: None,
        mark: HeroMark::None,
        open: None,
        zoom: None,
        test_id: None,
    }
}

impl PhotoHero {
    /// The photo with the Look, across the card.
    pub fn photo(self, photo: ImageSrc) -> Self {
        self.photo_with(move || Some(photo.clone()))
    }

    /// The photo that `photo` gives, across the card: it changes alone,
    /// without the card made again.
    pub fn photo_with(mut self, photo: impl Fn() -> Option<ImageSrc> + 'static) -> Self {
        self.photo = Some(std::rc::Rc::new(photo));
        self
    }

    /// Something large in the middle of a card without a photo, such as the
    /// Image Control icon of a recipe.
    pub fn center(mut self, center: impl IntoElement) -> Self {
        self.center = Some(center.into_element());
        self
    }

    /// The icon of the camera's own Image Control `image_type` beside the
    /// title.
    pub fn image_control(mut self, image_type: usize) -> Self {
        self.mark = HeroMark::ImageControl(image_type);
        self
    }

    /// The Look's cover beside the title.
    pub fn cover(mut self, cover: Cover) -> Self {
        self.mark = HeroMark::Cover(cover);
        self
    }

    /// The mark of nothing in use beside the title.
    pub fn empty_mark(mut self) -> Self {
        self.mark = HeroMark::Empty;
        self
    }

    /// Open the Look or recipe when the card is pressed: a chevron shows.
    pub fn open(mut self, open: impl Fn() + 'static) -> Self {
        self.open = Some(Box::new(open));
        self
    }

    /// The page it opens zooms from the card, keyed `key`.
    pub fn zoom(mut self, key: std::sync::Arc<str>) -> Self {
        self.zoom = Some(key);
        self
    }

    pub fn test_id(mut self, id: impl Into<String>) -> Self {
        self.test_id = Some(id.into());
        self
    }
}

impl IntoElement for PhotoHero {
    fn into_element(self) -> AnyElement {
        let label = if self.kicker.is_empty() {
            self.title.clone()
        } else {
            format!("{}, {}", self.kicker, self.title)
        };
        let mark: Option<AnyElement> = match self.mark {
            HeroMark::None => None,
            HeroMark::Cover(cover) => Some(
                view()
                    .rounded(px(3.0))
                    .shadow([soft_shadow(2.0, 8.0, 0x0000004D)])
                    .child(cover_thumb(&cover, 56.0, false))
                    .into_element(),
            ),
            HeroMark::Empty => Some(empty_mark()),
            HeroMark::ImageControl(image_type) => {
                Some(crate::ui::image_control_tile(image_type, 48.0, false))
            }
        };
        let mut card = view()
            .shared_element(self.zoom)
            .h(px(HERO_HEIGHT))
            .overflow_hidden()
            .bg(rgb(DARK_FILL))
            .label(label)
            .when_some(self.test_id.as_deref(), |v, id| v.test_id(id))
            .child(self.photo.map(cover_photo))
            .child(self.center.map(|center| {
                view()
                    .absolute()
                    .inset_0()
                    .items_center()
                    .justify_center()
                    .child(center)
            }))
            .child(foot_shade(120.0))
            .child(
                view()
                    .absolute()
                    .left(px(14.0))
                    .right(px(14.0))
                    .bottom(px(14.0))
                    .flex_row()
                    .items_end()
                    .gap_3()
                    .child(mark)
                    .child(
                        view()
                            .flex_1()
                            .gap(px(1.0))
                            .child((!self.kicker.is_empty()).then(|| {
                                text(self.kicker)
                                    .text_size(px(crate::ui::ty::CAPTION))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgba(0xFFFFFFC7))
                            }))
                            .child(
                                text(self.title)
                                    .number_of_lines(2)
                                    .text_size(px(crate::ui::ty::TITLE2))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(0xFFFFFF)),
                            ),
                    )
                    .child(self.open.is_some().then(|| {
                        svg(ImageSrc::svg_markup(
                            r#"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="14" viewBox="0 0 8 14" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M1.5 1.5l5 5.5-5 5.5"/></svg>"#,
                        ))
                        .w(px(9.0))
                        .h(px(15.0))
                        .mb(px(6.0))
                        .text_color(rgba(0xFFFFFFCC))
                    })),
            );
        if let Some(open) = self.open {
            card = card
                .role(AccessibilityRole::Button)
                .on_press(open)
                .active(|s| s.opacity(0.85));
        }
        card.into_element()
    }
}

/// A shadow under a raised thing on a photo.
fn soft_shadow(y: f32, blur: f32, color: u32) -> BoxShadow {
    BoxShadow {
        offset_x: Points(0.0),
        offset_y: Points(y),
        blur: Points(blur),
        spread: Points(0.0),
        color: rgba(color).into(),
        inset: false,
    }
}

/// A dark shade up from the foot of a photo, so white words on it read.
fn foot_shade(height: f32) -> impl IntoElement {
    view()
        .absolute()
        .left(px(0.0))
        .right(px(0.0))
        .bottom(px(0.0))
        .h(px(height))
        .bg_linear_to_b()
        .gradient_from(rgba(0x00000000))
        .gradient_to(rgba(0x0000009E))
}

/// The mark of nothing in use: a crossed circle on a clear tile the size of
/// a cover.
fn empty_mark() -> AnyElement {
    view()
        .w(px(56.0))
        .h(px(56.0 * 34.0 / 40.0))
        .rounded(px(3.0))
        .border(px(1.5))
        .border_dashed()
        .border_color(rgba(0xFFFFFFB3))
        .items_center()
        .justify_center()
        .child(
            svg(ImageSrc::svg_markup(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><circle cx="12" cy="12" r="8"/><path d="M6.5 17.5l11-11"/></svg>"#,
            ))
            .size(px(22.0))
            .text_color(rgba(0xFFFFFFD9)),
        )
        .into_element()
}

/// A button in a light capsule over a photo, with a glyph (a 24-unit
/// stroked SVG body) before its title, such as Change Photo.
pub fn overlay_button(
    glyph: &str,
    title: impl Into<String>,
    on_press: impl Fn() + 'static,
) -> AnyElement {
    let title = title.into();
    let markup = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">{glyph}</svg>"#
    );
    view()
        .h(px(40.0))
        .pl(px(12.0))
        .pr(px(14.0))
        .rounded_full()
        .flex_row()
        .items_center()
        .gap(px(6.0))
        .bg(rgba(0xFFFFFFC7))
        .shadow([soft_shadow(4.0, 14.0, 0x0000002E)])
        .text_color(rgb(0x1C1C1E))
        .role(AccessibilityRole::Button)
        .label(title.clone())
        .on_press(on_press)
        .active(|s| s.opacity(0.72))
        .child(svg(ImageSrc::svg_markup(&markup)).size(px(18.0)))
        .child(
            text(title)
                .text_size(px(crate::ui::ty::SUBHEADLINE))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(0x1C1C1E)),
        )
        .into_element()
}

/// `photo`, [`HEADER_PHOTO_HEIGHT`] tall at the top of a page scrolled by
/// `scroll`: down by half of the page's offset, so that it moves up at half
/// the page's speed; and, pulled past the top by `p`, scaled to
/// `(H + p) / H` about its center and moved up by `p / 2`, so that it fills
/// the page from its top.
fn parallax(photo: View, scroll: AnimatedValue) -> View {
    let h = HEADER_PHOTO_HEIGHT;
    let shift = scroll.interpolate_with(
        &[-h, 0.0, h],
        AnimationOutput::Numbers(vec![-h / 2.0, 0.0, h / 2.0]),
        Interpolation::extrapolate(Extrapolate::Extend),
    );
    let stretch = scroll.interpolate_with(
        &[-h, 0.0],
        AnimationOutput::Numbers(vec![2.0, 1.0]),
        Interpolation {
            extrapolate_left: Extrapolate::Extend,
            ..Interpolation::default()
        },
    );
    photo
        .bind_transform(nsh_core::TransformKind::TranslateY, &shift)
        .bind_transform(nsh_core::TransformKind::Scale, &stretch)
}

/// The top of a Look or recipe page: the photo with the Look across the
/// page, the page's sheet over its foot with the cover across the sheet's
/// edge, and the title. Build it with [`detail_header`].
pub struct DetailHeader {
    title: String,
    subtitle: Option<String>,
    photo: Option<PhotoSource>,
    cover: Option<Cover>,
    chip: Option<AnyElement>,
    photo_button: Option<AnyElement>,
    /// The scroll offset of the page it tops ([`Self::parallax`]).
    scroll: Option<AnimatedValue>,
}

pub fn detail_header(title: impl Into<String>) -> DetailHeader {
    DetailHeader {
        title: title.into(),
        subtitle: None,
        photo: None,
        cover: None,
        chip: None,
        photo_button: None,
        scroll: None,
    }
}

impl DetailHeader {
    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into()).filter(|s: &String| !s.is_empty());
        self
    }

    pub fn photo(self, photo: ImageSrc) -> Self {
        self.photo_with(move || Some(photo.clone()))
    }

    /// The photo that `photo` gives: it changes alone, without the page
    /// under the header made again.
    pub fn photo_with(mut self, photo: impl Fn() -> Option<ImageSrc> + 'static) -> Self {
        self.photo = Some(std::rc::Rc::new(photo));
        self
    }

    pub fn cover(mut self, cover: Cover) -> Self {
        self.cover = Some(cover);
        self
    }

    /// A state at the end of the title row, such as In Use.
    pub fn chip(mut self, chip: impl IntoElement) -> Self {
        self.chip = Some(chip.into_element());
        self
    }

    /// A button at the photo's lower end, such as [`overlay_button`].
    pub fn photo_button(mut self, button: impl IntoElement) -> Self {
        self.photo_button = Some(button.into_element());
        self
    }

    /// The photo follows `scroll`, the scroll offset of the page it tops
    /// (`Scrollable::scroll_value`): it moves up at half the page's speed,
    /// under the sheet, and a pull past the top stretches it from the top
    /// of the page. On the UI thread, with no engine work per frame. What
    /// follows the header on the page needs a fill, as the photo moves
    /// down behind it.
    pub fn parallax(mut self, scroll: AnimatedValue) -> Self {
        self.scroll = Some(scroll);
        self
    }
}

impl IntoElement for DetailHeader {
    fn into_element(self) -> AnyElement {
        let has_cover = self.cover.is_some();
        view()
            .child(
                view()
                    .h(px(HEADER_PHOTO_HEIGHT))
                    .overflow_hidden()
                    .bg(rgb(DARK_FILL))
                    .test_id("detail-photo")
                    .when_some(self.scroll, parallax)
                    .child(self.photo.map(cover_photo)),
            )
            .child(self.photo_button.map(|button| {
                view()
                    .absolute()
                    .right(px(16.0))
                    .top(px(HEADER_PHOTO_HEIGHT - HEADER_SHEET_OVERLAP - 54.0))
                    .child(button)
            }))
            .child(
                view()
                    .mt(px(-HEADER_SHEET_OVERLAP))
                    .rounded_t(px(HEADER_SHEET_OVERLAP))
                    .bg(move || token("list-background"))
                    .pt(px(if has_cover { 52.0 } else { 24.0 }))
                    .px(px(20.0))
                    .flex_row()
                    .items_end()
                    .justify_between()
                    .gap_3()
                    .child(
                        view()
                            .flex_1()
                            .gap(px(2.0))
                            .child(
                                text(self.title)
                                    .text_size(px(28.0))
                                    .font_weight(FontWeight::BOLD)
                                    .role(AccessibilityRole::Header),
                            )
                            .child(self.subtitle.map(|subtitle| {
                                text(subtitle)
                                    .text_size(px(crate::ui::ty::SUBHEADLINE))
                                    .text_color(move || token("list-secondary"))
                            })),
                    )
                    .child(self.chip),
            )
            .child(self.cover.map(|cover| {
                view()
                    .absolute()
                    .left(px(20.0))
                    .top(px(HEADER_COVER_TOP))
                    .rounded(px(4.0))
                    .shadow([soft_shadow(3.0, 12.0, 0x0000004D)])
                    .test_id("detail-cover")
                    .child(cover_thumb(&cover, HEADER_COVER_SIZE, false))
            }))
            .into_element()
    }
}
