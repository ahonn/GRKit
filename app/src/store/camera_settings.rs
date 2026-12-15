//! The GRKit settings of the camera's MENU, which the Settings tab shows
//! while a camera is connected. A change applies on the camera at once. A new
//! picture of Shutdown Screen shows at the camera's next power-off.

use std::rc::Rc;
use std::time::Duration;

use nsh_core::prelude::*;

use super::resource::{ChangeSlot, ReadState};
use super::session::{Sent, SessionEvent, Surface, off_thread};
use super::{Alert, AppState, Notice};
use crate::domain::camera_settings::{
    CameraSettings, PendingSettings, SettingChange, SettingSwitch,
};
use crate::domain::images::jpeg_data_uri;
use crate::domain::service::{ProblemCode, ServiceError, WriteDisposition};
use crate::domain::shutdown_picture::{Crop, MAX_SIDE, Photo, PhotoError};

/// What the phone knows of the camera's GRKit settings.
#[derive(Clone, Debug, PartialEq)]
pub enum SettingsRead {
    /// Not read in this connection.
    Unknown,
    /// The camera's GRKit is from before the phone could change them.
    Unsupported,
    Ready(CameraSettings),
}

/// The picture of Shutdown Screen on the card.
#[derive(Clone, Debug, PartialEq)]
pub enum PictureRead {
    Unknown,
    /// The camera's GRKit does not take a picture from the phone.
    Unsupported,
    /// The camera shows its own picture.
    None,
    /// A `data:` URI of the card's picture.
    Picture(String),
    /// The read failed.
    Failed,
}

/// A picked photo for the picture of Shutdown Screen, before it goes to the
/// camera.
#[derive(Clone)]
pub struct PictureDraft {
    pub photo: Rc<Photo>,
    /// A `data:` URI of the photo, for the crop page.
    pub uri: String,
}

impl PartialEq for PictureDraft {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.photo, &other.photo)
    }
}

#[derive(Clone, Copy)]
pub struct CameraSettingsStore {
    // Only answers from the camera. The UI overlays the active and queued changes.
    settings: Signal<SettingsRead>,
    pending: Signal<PendingSettings>,
    /// A change whose save ended without a known result, and its error. It
    /// shows as saving until the next read tells whether the camera made it.
    uncertain: Signal<Option<(SettingChange, ServiceError)>>,
    refresh_due: Stored<bool>,
    read: ReadState,
    /// The change being saved.
    slot: ChangeSlot<SettingChange>,
    picture: Signal<PictureRead>,
    draft: Signal<Option<PictureDraft>>,
    /// The part of the draft that the crop page shows; `None`: its middle.
    crop: Signal<Option<Crop>>,
    /// The phone reads a picked photo.
    picture_reading: Signal<bool>,
    picture_busy: Signal<bool>,
    /// The picture went to the camera in this visit of the page.
    picture_sent: Signal<bool>,
    /// The picture is being read from the camera.
    picture_read: ReadState,
}

impl CameraSettingsStore {
    pub fn new() -> Self {
        Self {
            settings: signal(SettingsRead::Unknown),
            pending: signal(PendingSettings::default()),
            uncertain: signal(None),
            refresh_due: stored(false),
            read: ReadState::new(),
            slot: ChangeSlot::new(),
            picture: signal(PictureRead::Unknown),
            draft: signal(None),
            crop: signal(None),
            picture_reading: signal(false),
            picture_busy: signal(false),
            picture_sent: signal(false),
            picture_read: ReadState::new(),
        }
    }
}

impl AppState {
    pub fn camera_settings(self) -> SettingsRead {
        let store = self.camera_settings;
        match store.settings.get() {
            SettingsRead::Ready(value) => {
                let unsure = store
                    .uncertain
                    .with(|u| u.as_ref().map(|(change, _)| *change));
                let active = unsure.into_iter().chain(store.slot.busy());
                SettingsRead::Ready(store.pending.get().visible(value, active))
            }
            state => state,
        }
    }

    pub fn camera_settings_loading(self) -> bool {
        self.camera_settings.read.loading()
    }

    /// A change of a setting like `change` is being saved.
    pub fn camera_setting_busy(self, same: impl Fn(SettingChange) -> bool) -> bool {
        let store = self.camera_settings;
        store.slot.busy().is_some_and(&same)
            || store
                .uncertain
                .with(|u| u.as_ref().is_some_and(|(change, _)| same(*change)))
            || self
                .camera_settings
                .pending
                .with(|pending| pending.any(same))
    }

    /// The session's part in the GRKit settings, which come and go with the
    /// modules: a connect, a change on the camera, and a pull read them.
    pub(super) fn camera_settings_on(self, event: SessionEvent) {
        match event {
            SessionEvent::Started => {
                self.reset_camera_settings();
                self.refresh_camera_settings();
            }
            SessionEvent::Ended => self.reset_camera_settings(),
            // A read under way reads again.
            SessionEvent::Changed(_) => {
                if !self.camera_settings.read.changed() {
                    self.refresh_camera_settings()
                }
            }
            SessionEvent::Shown(Surface::Modules)
            | SessionEvent::Pulled(Surface::Camera | Surface::Modules | Surface::Settings) => {
                self.refresh_camera_settings()
            }
            _ => {}
        }
    }

    /// Read the settings of the connected camera. A failed read leaves them
    /// unknown, which the page shows with another try.
    pub fn refresh_camera_settings(self) {
        if !self.camera_online() {
            return;
        }
        let store = self.camera_settings;
        if store.slot.is_busy() {
            store.refresh_due.with(|due| *due = true);
            return;
        }
        let session = self.session();
        let fetch = async move {
            // A late command can still own the mailbox. Retry reads only.
            let mut result = self.api().camera_settings().await;
            for ms in [150, 450] {
                if !matches!(&result, Err(e) if matches!(e.code(), Some(ProblemCode::RuntimeBusy | ProblemCode::RuntimeLate)))
                {
                    break;
                }
                timer(Duration::from_millis(ms)).await;
                if !self.in_session(session) || store.slot.is_busy() {
                    break;
                }
                result = self.api().camera_settings().await;
            }
            result
        };
        self.read_in_session(store.read, store.slot, fetch, move |result, fresh| {
            if !fresh {
                self.refresh_camera_settings();
                return;
            }
            let unsure = store.uncertain.get();
            store.uncertain.set(None);
            match result {
                Ok(Some(settings)) => batch(|| {
                    if let Some((change, error)) = unsure
                        && settings.with(change) != settings
                    {
                        self.change_failed(Alert::Setting(error.unconfirmed()));
                    }
                    store.settings.set(SettingsRead::Ready(settings));
                    self.send_next_setting();
                }),
                Ok(None) => batch(|| {
                    store.pending.set(PendingSettings::default());
                    store.settings.set(SettingsRead::Unsupported);
                }),
                Err(error) => {
                    app_warn!("Could not read the GRKit settings: {error:?}");
                    if let Some((_, error)) = unsure {
                        // Neither answer tells what the camera holds. Edits
                        // wait for a fresh read.
                        store.settings.set(SettingsRead::Unknown);
                        self.change_failed(Alert::Setting(error));
                        return;
                    }
                    // Don't strand pending edits on a failed optional refresh.
                    self.send_next_setting();
                }
            }
        });
    }

    pub fn set_camera_setting(self, change: SettingChange) {
        let store = self.camera_settings;
        if !matches!(store.settings.get(), SettingsRead::Ready(_)) {
            return;
        }
        batch(|| {
            store.pending.update(|pending| pending.push(change));
            self.send_next_setting();
        });
    }

    fn send_next_setting(self) {
        let store = self.camera_settings;
        if store.slot.is_busy() || store.uncertain.with(|u| u.is_some()) {
            return;
        }
        let SettingsRead::Ready(confirmed) = store.settings.get() else {
            return;
        };
        let mut next = None;
        store
            .pending
            .update(|pending| next = pending.take_next(&confirmed));
        let Some(change) = next else {
            return;
        };
        // No suspension between checking the slot and taking it.
        assert!(store.slot.claim(change));
        let session = self.session();
        let boot_id = self.session_boot_id();
        let api = self.api();
        let answer = async move {
            let id = boot_id.await?;
            if !self.in_session(session) {
                return Ok(confirmed);
            }
            api.change_camera_setting(&id, change).await
        };
        self.run(async move {
            let sent = self
                .send_in_session(store.slot, change, answer, |answer| {
                    let mut refresh = store.refresh_due.with(std::mem::take);
                    let mut context_changed = false;
                    let error = match answer {
                        Ok(settings) => {
                            store.settings.set(SettingsRead::Ready(settings));
                            None
                        }
                        Err(error) => {
                            let disposition = error.write_disposition();
                            match disposition {
                                WriteDisposition::Rejected => {}
                                WriteDisposition::Uncertain => {
                                    // The next read decides whether to tell.
                                    store.uncertain.set(Some((change, error)));
                                    self.refresh_camera_settings();
                                    return None;
                                }
                                WriteDisposition::ContextChanged
                                | WriteDisposition::Disconnected => {
                                    store.pending.set(PendingSettings::default());
                                    store.settings.set(SettingsRead::Unknown);
                                    context_changed =
                                        disposition == WriteDisposition::ContextChanged;
                                    refresh = context_changed;
                                }
                            }
                            Some(error)
                        }
                    };
                    if context_changed {
                        self.refresh_modules();
                    }
                    if refresh {
                        self.refresh_camera_settings();
                    } else {
                        self.send_next_setting();
                    }
                    error
                })
                .await;
            match sent {
                Sent::Answered(Some(error)) => self.change_failed(Alert::Setting(error)),
                Sent::Cut if self.session().same_epoch(session) => {
                    store.pending.set(PendingSettings::default());
                    store.settings.set(SettingsRead::Unknown);
                    self.refresh_camera_settings();
                }
                _ => {}
            }
        });
    }

    /// A session started or ended: the next connection reads the settings
    /// and the picture again, and a picked photo is not sent to it.
    fn reset_camera_settings(self) {
        let store = self.camera_settings;
        store.settings.set(SettingsRead::Unknown);
        store.read.reset();
        store.slot.reset();
        store.pending.set(PendingSettings::default());
        store.uncertain.set(None);
        store.refresh_due.with(|due| *due = false);
        store.picture.set(PictureRead::Unknown);
        store.picture_read.reset();
        store.picture_busy.set(false);
        store.draft.set(None);
        store.crop.set(None);
    }

    /// The picture is being read from the camera, which sends the card's
    /// JPEG.
    pub fn shutdown_picture_loading(self) -> bool {
        self.camera_settings.picture_read.loading()
    }

    pub fn shutdown_picture(self) -> PictureRead {
        self.camera_settings.picture.get()
    }

    /// The picked photo, for the crop page.
    pub fn shutdown_draft(self) -> Option<PictureDraft> {
        self.camera_settings.draft.get()
    }

    /// The crop page shows `crop` of the draft.
    pub fn set_shutdown_crop(self, crop: Crop) {
        self.camera_settings.crop.set(Some(crop));
    }

    pub fn shutdown_photo_reading(self) -> bool {
        self.camera_settings.picture_reading.get()
    }

    pub fn shutdown_picture_busy(self) -> bool {
        self.camera_settings.picture_busy.get()
    }

    pub fn shutdown_picture_sent(self) -> bool {
        self.camera_settings.picture_sent.get()
    }

    /// Read the card's picture, as the Shutdown Screen page opens. A failed
    /// read says so in the picture's place, with another try.
    pub fn refresh_shutdown_picture(self) {
        self.camera_settings.picture_sent.set(false);
        if !self.camera_online() {
            return;
        }
        let api = self.api();
        let read = async move {
            match api.shutdown_picture_writable().await {
                Ok(false) => Ok(PictureRead::Unsupported),
                Ok(true) => api.shutdown_picture().await.map(|bytes| {
                    match bytes.as_deref().and_then(jpeg_data_uri) {
                        Some(uri) => PictureRead::Picture(uri),
                        None => PictureRead::None,
                    }
                }),
                Err(error) => Err(error),
            }
        };
        let store = self.camera_settings;
        self.read_in_session(store.picture_read, store.slot, read, move |read, _| {
            store.picture.set(read.unwrap_or_else(|error| {
                app_warn!("Could not read the shutdown picture: {error:?}");
                PictureRead::Failed
            }));
        });
    }

    /// Pick a photo and read it off the engine thread; the crop page then
    /// shows it.
    pub fn choose_shutdown_picture(self) {
        if self.camera_settings.picture_reading.get() {
            return;
        }
        self.spawn_task(async move {
            // The picker scales a large photo down, with its orientation
            // applied, and turns HEIC into JPEG.
            let mut request = nsh_core::picker::PickRequest::new(false, 1);
            request.max_dimension = Some(DevicePixels(MAX_SIDE as i32));
            let picked = pick_images(request).await;
            let Some(file) = picked.into_iter().next() else {
                return;
            };
            self.camera_settings.picture_reading.set(true);
            let bytes = file.data.bytes().to_vec();
            let read = off_thread(move || {
                Photo::decode(&bytes).map(|photo| {
                    let preview = photo.preview();
                    (photo, preview)
                })
            })
            .await
            .unwrap_or(Err(PhotoError::Unreadable));
            self.camera_settings.picture_reading.set(false);
            match read {
                Ok((photo, preview)) => {
                    let Some(uri) = jpeg_data_uri(&preview) else {
                        self.notify(Notice::PictureFailed);
                        return;
                    };
                    self.camera_settings.draft.set(Some(PictureDraft {
                        photo: Rc::new(photo),
                        uri,
                    }));
                    self.camera_settings.crop.set(None);
                    self.push(super::Route::ShutdownCrop);
                }
                Err(PhotoError::Format) => self.notify(Notice::PictureFormat),
                Err(PhotoError::Unreadable) => self.notify(Notice::PictureFailed),
            }
        });
    }

    /// Send the shown part of the picked photo to the camera, or remove the
    /// card's picture (`send: false`). `done` runs once the camera has the
    /// change. A sent picture turns Custom Picture on, so that the camera
    /// shows it.
    pub fn save_shutdown_picture(self, send: bool, done: impl Fn() + 'static) {
        if self.camera_settings.picture_busy.get() {
            return;
        }
        let jpeg = if send {
            let Some(draft) = self.camera_settings.draft.get() else {
                return;
            };
            let photo = &draft.photo;
            let crop = self
                .camera_settings
                .crop
                .get()
                .unwrap_or_else(|| Crop::middle(photo.width, photo.height));
            match photo.picture(crop) {
                Ok(jpeg) => Some(jpeg),
                Err(error) => {
                    app_warn!("Could not make the picture: {error}");
                    self.notify(Notice::PictureFailed);
                    return;
                }
            }
        } else {
            None
        };
        let shown = match jpeg.as_deref().and_then(jpeg_data_uri) {
            Some(uri) => PictureRead::Picture(uri),
            None => PictureRead::None,
        };
        self.camera_settings.picture_busy.set(true);
        let boot_id = self.session_boot_id();
        let api = self.api();
        let answer = async move { api.put_shutdown_picture(&boot_id.await?, jpeg).await };
        self.run_in_session(answer, move |answer| {
            self.camera_settings.picture_busy.set(false);
            match answer {
                Ok(()) => {
                    self.camera_settings.picture.set(shown);
                    self.camera_settings.picture_sent.set(send);
                    self.camera_settings.draft.set(None);
                    if send {
                        let enable = SettingChange::Switch(SettingSwitch::CustomPicture, true);
                        match self.camera_settings() {
                            SettingsRead::Ready(settings)
                                if settings.switch(SettingSwitch::CustomPicture) == Some(false) =>
                            {
                                self.set_camera_setting(enable)
                            }
                            SettingsRead::Unknown => {
                                self.camera_settings
                                    .pending
                                    .update(|pending| pending.push(enable));
                                self.refresh_camera_settings();
                            }
                            _ => {}
                        }
                    }
                    done();
                }
                Err(error) => self.change_failed(Alert::Setting(error)),
            }
        });
    }
}

/// Demo screens (`dev::screens`).
#[cfg(demo)]
impl AppState {
    /// A read of the settings that failed.
    pub(crate) fn seed_camera_settings_failed(self) {
        self.camera_settings.settings.set(SettingsRead::Unknown);
        self.camera_settings.read.reset();
    }

    /// `photo` is picked, and the crop page shows its middle.
    pub(crate) fn seed_shutdown_draft(self, photo: Photo, uri: String) {
        self.camera_settings.draft.set(Some(PictureDraft {
            photo: Rc::new(photo),
            uri,
        }));
        self.camera_settings.crop.set(None);
    }

    /// The card has the picture `uri`, which went to the camera in this
    /// visit of the page.
    pub(crate) fn seed_shutdown_sent(self, uri: String) {
        self.camera_settings.picture.set(PictureRead::Picture(uri));
        self.camera_settings.picture_sent.set(true);
    }
}
