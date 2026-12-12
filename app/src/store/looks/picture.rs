//! The picture of a Look on its page, the Looks tab and the camera tab.
//! One style holds for all Looks (`records::PictureStyle`): the sample
//! photo through each, or a photo the person took with each, the newest of
//! the card or one they chose (`records::LookPicture`). The phone keeps the
//! chosen photo's preview by Look ID, so it shows without the camera.

use std::collections::BTreeMap;

use grkit_protocol::photos::Photo;
use nsh_core::prelude::*;

use crate::domain::images::jpeg_data_uri;
use crate::records::{LookPicture, PictureSource, PictureStyle};
use crate::store::{Alert, AppState};

/// The pictures, kept in the Looks state.
#[derive(Clone, Copy)]
pub(super) struct PictureState {
    /// The style, read from the phone at the first ask.
    style: Signal<Option<PictureStyle>>,
    /// The kept choices, read from the phone at the first ask.
    choices: Signal<Option<BTreeMap<String, LookPicture>>>,
    /// The kept previews of the chosen photos, as JPEG `data:` URIs, by
    /// Look ID; `None` when the phone has none.
    chosen: Signal<BTreeMap<String, Option<String>>>,
    /// The Look whose chosen photo is read from the camera.
    choosing: Signal<Option<String>>,
}

impl PictureState {
    pub(super) fn new() -> Self {
        Self {
            style: signal(None),
            choices: signal(None),
            chosen: signal(BTreeMap::new()),
            choosing: signal(None),
        }
    }
}

impl AppState {
    /// The picture over the Look `id`, as a `data:` URI, once made: in
    /// the sample style its sample photo; else the person's photo with it,
    /// `None` while it is read or when there is none (the cover shows).
    pub fn look_picture(self, id: &str) -> Option<String> {
        match self.picture_style() {
            PictureStyle::Sample => self.look_preview(id),
            PictureStyle::Mine => match self.look_picture_choice(id).shows {
                PictureSource::Latest => self.newest_photo(id),
                PictureSource::Chosen => self.chosen_picture(id),
            },
        }
    }

    /// The picture of the Look `id`'s own page: [`Self::look_picture`],
    /// and with My Photos the sample photo once it is known that the
    /// person has no photo with the Look, so the page is not left bare.
    /// `None` while the photos are read.
    pub fn look_page_picture(self, id: &str) -> Option<String> {
        if self.picture_style() == PictureStyle::Sample {
            return self.look_preview(id);
        }
        match self.look_picture_choice(id).shows {
            PictureSource::Chosen => self.chosen_picture(id).or_else(|| self.look_preview(id)),
            PictureSource::Latest => match self.look_photos(id) {
                Some(list) => match list.photos.first() {
                    Some(photo) => self.photo_preview(photo),
                    None if list.loading => None,
                    None => self.look_preview(id),
                },
                // No list to read (no camera, or the read failed).
                None => self.look_preview(id),
            },
        }
    }

    /// What shows over the Looks.
    pub fn picture_style(self) -> PictureStyle {
        let style = self.looks.picture.style;
        if untracked(|| style.with(Option::is_none)) {
            style.set(Some(self.records().picture_style()));
        }
        style.get().unwrap_or_default()
    }

    pub fn set_picture_style(self, chosen: PictureStyle) {
        if self.picture_style() != chosen {
            self.records().save_picture_style(chosen);
            self.looks.picture.style.set(Some(chosen));
        }
    }

    /// Which picture shows over the Look `id`.
    pub fn look_picture_choice(self, id: &str) -> LookPicture {
        let choices = self.looks.picture.choices;
        if untracked(|| choices.with(Option::is_none)) {
            choices.set(Some(self.records().look_pictures()));
        }
        choices
            .with(|c| c.as_ref().and_then(|c| c.get(id).cloned()))
            .unwrap_or_default()
    }

    /// Show `shows` over the Look `id`: `Chosen` only after a photo was
    /// chosen for it.
    pub fn set_look_picture(self, id: &str, shows: PictureSource) {
        let mut picture = self.look_picture_choice(id);
        if shows == PictureSource::Chosen && picture.chosen.is_none() {
            return;
        }
        picture.shows = shows;
        self.save_look_picture(id, picture);
    }

    /// Show the photo `photo` of the card over the Look `id`: the phone
    /// reads its preview again and keeps it.
    pub fn choose_look_picture(self, id: String, photo: Photo) {
        let choosing = self.looks.picture.choosing;
        if choosing.get_untracked().is_some() {
            return;
        }
        choosing.set(Some(id.clone()));
        self.spawn_task(async move {
            let orientation = photo.orientation.unwrap_or(1);
            let jpeg = self
                .read_photo_preview(photo.path.clone(), orientation)
                .await;
            let kept = match jpeg {
                Some(jpeg) => self
                    .records()
                    .save_chosen_picture(&id, &jpeg)
                    .map(|()| jpeg),
                None => Err(std::io::Error::other("the camera sent no preview")),
            };
            choosing.set(None);
            match kept {
                Ok(jpeg) => {
                    self.looks.picture.chosen.update(|c| {
                        c.insert(id.clone(), jpeg_data_uri(&jpeg));
                    });
                    let picture = LookPicture {
                        shows: PictureSource::Chosen,
                        chosen: Some(photo.path),
                    };
                    self.save_look_picture(&id, picture);
                }
                Err(error) => {
                    app_warn!("Keeping {} for the Look {id} failed: {error}", photo.path);
                    self.alert(Alert::PhotoUnreadable);
                }
            }
        });
    }

    /// The phone reads a photo to show over the Look `id`.
    pub fn choosing_look_picture(self, id: &str) -> bool {
        self.looks
            .picture
            .choosing
            .with(|c| c.as_deref() == Some(id))
    }

    fn save_look_picture(self, id: &str, picture: LookPicture) {
        self.records().save_look_picture(id, &picture);
        self.looks.picture.choices.update(|c| {
            let choices = c.get_or_insert_with(BTreeMap::new);
            if picture == LookPicture::default() {
                choices.remove(id);
            } else {
                choices.insert(id.to_owned(), picture);
            }
        });
    }

    /// The kept preview of the photo chosen for the Look `id`.
    fn chosen_picture(self, id: &str) -> Option<String> {
        let chosen = self.looks.picture.chosen;
        if let Some(made) = chosen.with(|c| c.get(id).cloned()) {
            return made;
        }
        let made = self
            .records()
            .chosen_picture(id)
            .and_then(|jpeg| jpeg_data_uri(&jpeg));
        chosen.update(|c| {
            c.insert(id.to_owned(), made.clone());
        });
        made
    }

    /// The preview of the newest photo of the card taken with the Look
    /// `id`, once read; it reads the first page of the Look's photos.
    fn newest_photo(self, id: &str) -> Option<String> {
        let list = self.look_photos(id)?;
        self.photo_preview(list.photos.first()?)
    }
}
