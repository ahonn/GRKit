//! What the store tells the person, and the pages word and show
//! (`pages::alerts`): an alert for a change the camera refused, a question,
//! or a restart the person must do; a notice, a short line that leaves by
//! itself; and the modal of a task that holds the app (`HudGuard`).

use std::rc::Rc;

use crate::domain::{LookError, ServiceError, recipes::RecipeError};

use super::{AppState, Tab};

/// What an alert is about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Alert {
    /// A change to the Looks failed.
    Look(LookError),
    /// A change to the modules failed.
    Module(ServiceError),
    /// A change to the recipes failed.
    Recipe(RecipeError),
    /// A change to the GRKit settings or the Shutdown Screen picture failed.
    Setting(ServiceError),
    /// The camera has no standby to wake from: the person restarts it.
    ManualRestart,
    /// A share link could not be made or read.
    Share(crate::domain::share::ShareError),
    /// Whether the person has the right to share an imported Look: its
    /// action confirms.
    ShareRights,
    /// Export Diagnostic Logs could not write or share the file.
    LogsExportFailed,
    /// A photo could not be read from the camera: its original to share,
    /// or its preview to keep as a Look's sample photo.
    PhotoUnreadable,
}

impl Alert {
    /// A change failed because the link to the camera went away.
    fn cut_off(&self) -> bool {
        match self {
            Alert::Look(error) => *error == LookError::ConnectionLost,
            Alert::Recipe(error) => error.is_transport(),
            Alert::Module(error) | Alert::Setting(error) => error.is_transport(),
            Alert::ManualRestart
            | Alert::Share(_)
            | Alert::ShareRights
            | Alert::LogsExportFailed
            | Alert::PhotoUnreadable => false,
        }
    }
}

/// An alert to show. `closed` hears whether the person chose its action,
/// for a store task that waits for that.
pub struct AlertRequest {
    pub alert: Alert,
    pub closed: Option<futures_channel::oneshot::Sender<bool>>,
}

/// A short notice at the bottom of the screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Notice {
    /// The link went down during a change, which was not saved.
    ChangeLost,
    LookApplied {
        name: String,
    },
    /// A recipe applied; the camera skipped the settings of the modules
    /// `skipped`, by their names. It offers Undo.
    RecipeApplied {
        name: String,
        skipped: Vec<String>,
    },
    RecipeUndoing,
    RecipeUndone,
    /// A preset was added; `restart`: the Film Look that it put on the
    /// camera works after the camera starts again.
    RecipeAdded {
        name: String,
        restart: bool,
    },
    /// A share was added; `restart`: its Film Look works after the camera
    /// starts again.
    ShareAdded {
        name: String,
        restart: bool,
    },
    /// The share sheet did not open: the link is on the clipboard.
    LinkCopied,
    /// No app opened the mail to support: the address is on the clipboard.
    EmailCopied,
    /// Saved to the phone; `new`: the phone did not have it.
    PhoneSaved {
        name: String,
        new: bool,
    },
    PhoneSaveFailed,
    PhoneDeleteFailed,
    PhoneNameInvalid,
    /// A feature stopped on the camera, and its tab closed.
    FeatureOff(Tab),
    /// The firmware file is not one of `firmware`.
    FirmwareWrong(super::native_looks::Firmware),
    /// The camera refused the looks of the firmware named `names`.
    UnlockFailed {
        names: Vec<String>,
    },
    /// The photo could not be read or made into a picture.
    PictureFailed,
    /// The photo is in a format the phone cannot read.
    PictureFormat,
    /// The phone restarts the camera for changed Looks.
    Restarting,
    /// GRKit on the camera is now `version`.
    Updated {
        version: String,
    },
}

/// The task that a modal holds the app for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HudTask {
    PreparingShare,
    OpeningShare,
    /// The original of a photo, on its way to the phone to share.
    ReadingPhoto,
    /// The Import of the Look `name`.
    Importing {
        name: String,
    },
}

/// The modal of a task that holds the app.
#[derive(Clone)]
pub struct HudState {
    id: u64,
    pub task: HudTask,
    /// The share of the work done, from 0 to 1, when the task reports it.
    pub progress: Option<f32>,
    /// What stops the task, when it can stop.
    pub cancel: Option<Rc<dyn Fn()>>,
}

impl PartialEq for HudState {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && self.task == other.task && self.progress == other.progress
    }
}

/// The modal of one task: it shows while the guard lives, and its end hides
/// only its own modal, not one that a later task showed.
pub struct HudGuard {
    app: AppState,
    id: u64,
}

impl HudGuard {
    /// The progress of the task, from 0 to 1.
    pub fn progress(&self, progress: f32) {
        self.app.hud.update(|hud| {
            if let Some(hud) = hud.as_mut().filter(|hud| hud.id == self.id) {
                hud.progress = Some(progress);
            }
        });
    }
}

impl Drop for HudGuard {
    fn drop(&mut self) {
        let id = self.id;
        let ours = self
            .app
            .hud
            .try_get()
            .is_some_and(|hud| hud.is_some_and(|hud| hud.id == id));
        if ours {
            self.app.hud.try_set(None);
        }
    }
}

/// The alerts and notices that wait for the pages, in order.
pub(super) struct Queues {
    alerts: (
        async_channel::Sender<AlertRequest>,
        async_channel::Receiver<AlertRequest>,
    ),
    notices: (
        async_channel::Sender<Notice>,
        async_channel::Receiver<Notice>,
    ),
    next_hud: u64,
}

impl Queues {
    pub(super) fn new() -> Self {
        Self {
            alerts: async_channel::unbounded(),
            notices: async_channel::unbounded(),
            next_hud: 0,
        }
    }
}

impl AppState {
    /// Ask the pages to show `alert`.
    pub(crate) fn alert(self, alert: Alert) {
        self.push_alert(AlertRequest {
            alert,
            closed: None,
        });
    }

    /// Show `alert` and wait until the person closes it: whether they chose
    /// its action.
    pub(super) async fn ask(self, alert: Alert) -> bool {
        let (tx, rx) = futures_channel::oneshot::channel();
        self.push_alert(AlertRequest {
            alert,
            closed: Some(tx),
        });
        rx.await.unwrap_or(false)
    }

    fn push_alert(self, request: AlertRequest) {
        // The queues live as long as the app state, so they are open.
        let _ = self.queues.with(|queues| queues.alerts.0.try_send(request));
    }

    /// The next alert to show.
    pub async fn next_alert(self) -> Option<AlertRequest> {
        let rx = self.queues.with(|queues| queues.alerts.1.clone());
        rx.recv().await.ok()
    }

    /// A change failed: an alert, or for a change that a lost link cut off,
    /// the one notice of the loss (`tell_loss`), and its pages close.
    pub(crate) fn change_failed(self, alert: Alert) {
        if !alert.cut_off() {
            self.alert(alert);
            return;
        }
        self.clear_name_draft();
        self.tell_loss(true);
        match alert {
            Alert::Look(_) => self.pop_to(Tab::Looks, 0),
            Alert::Recipe(_) => self.pop_to(Tab::Recipes, 0),
            Alert::Module(_) => self.close_module_subpages(),
            _ => {}
        }
    }

    /// Show `notice` at the bottom of the screen.
    pub(crate) fn notify(self, notice: Notice) {
        let _ = self.queues.with(|queues| queues.notices.0.try_send(notice));
    }

    /// The next notice to show.
    pub async fn next_notice(self) -> Option<Notice> {
        let rx = self.queues.with(|queues| queues.notices.1.clone());
        rx.recv().await.ok()
    }

    /// The modal of the task that holds the app, if one runs.
    pub fn hud(self) -> Option<HudState> {
        self.hud.get()
    }

    /// Hold the app with a modal for `task` while the guard lives.
    pub(super) fn show_hud(self, task: HudTask) -> HudGuard {
        self.show_hud_with(task, None)
    }

    /// As `show_hud`, with a button that runs `cancel`.
    pub(super) fn show_hud_cancellable(
        self,
        task: HudTask,
        cancel: impl Fn() + 'static,
    ) -> HudGuard {
        self.show_hud_with(task, Some(Rc::new(cancel)))
    }

    fn show_hud_with(self, task: HudTask, cancel: Option<Rc<dyn Fn()>>) -> HudGuard {
        let id = self.queues.with(|queues| {
            queues.next_hud += 1;
            queues.next_hud
        });
        self.hud.set(Some(HudState {
            id,
            task,
            progress: None,
            cancel,
        }));
        HudGuard { app: self, id }
    }
}
