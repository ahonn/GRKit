//! App state: tabs, camera session, update sheets. The camera, the release
//! site and the phone's records come through `camera_api::CameraApi`; the
//! link to the camera through `link::CameraLink`.
//!
//! Reactive fields use NSH `Signal`s so the UI updates when they change.

mod alerts;
mod camera_settings;
mod changes;
mod connect;
#[cfg(demo)]
mod demo_hooks;
mod liveness;
mod looks;
mod module_draft;
mod modules;
pub mod native_looks;
mod nearby;
mod new_recipe;
mod phone;
mod recipes;
mod release;
mod rename;
mod resource;
mod review;
mod saved_release;
mod session;
mod share;
mod support;
mod update;

pub use alerts::{Alert, AlertRequest, HudState, HudTask, Notice};
pub use camera_settings::{PictureRead, SettingsRead};
pub use looks::{
    Availability, CatalogItem, ImportDraft, LookAction, LookKey, LookPhotos, LookRef, LooksStore,
};
pub use module_draft::InstallableModule;
pub use modules::{ModulePart, ModulesBlock, ModulesStore};
pub use new_recipe::Pasted;
pub use phone::{Part, SaveTarget};
pub use recipes::{RecipeAction, RecipeKey, RecipesStore, native_type_name};
pub use release::ReleaseState;
pub use saved_release::{SavedCheck, SavedDownload, SavedRelease};
pub use session::Surface;
#[cfg(demo)]
pub(crate) use session::off_thread;
pub use share::{ShareTarget, TextImport};
pub use update::{ReleaseLine, UpdateSummary};

use std::{
    future::Future,
    rc::Rc,
    task::{Context, Waker},
};

use nsh_core::prelude::*;

use crate::camera_api::CameraApi;
use crate::domain::auto_connect::AutoTrigger;
use crate::domain::{
    CameraModel, CameraStatus, ConnectStep, LinkError, PackageInfo, PeripheralId, RememberedCamera,
    UpdateError,
};
use crate::link::CameraLink;
use crate::records::PhoneRecords;

/// The app's Apple ID in App Store Connect.
pub const APP_STORE_ID: &str = "6839017720";
pub const PRIVACY_URL: &str = "https://grkit.app/app/privacy/";
/// The site, which installs GRKit on a memory card.
pub const INSTALL_URL: &str = "https://grkit.app/";
/// The site's page `docs/<page>` in the app's language.
pub fn docs_url(page: &str) -> String {
    let language = match crate::strings::app_language() {
        "zh-Hans" => "zh-hans/",
        "zh-Hant" => "zh-hant/",
        "ja" => "ja/",
        "ko" => "ko/",
        _ => "",
    };
    format!("https://grkit.app/{language}docs/{page}/")
}
/// Where a person writes for help.
pub const SUPPORT_EMAIL: &str = "support@grkit.app";
/// GR Snap: its App Store page on iOS, its site elsewhere.
pub const GR_SNAP_URL: &str = if cfg!(target_os = "android") {
    "https://grsnap.app"
} else {
    "https://apps.apple.com/app/gr-snap-ricoh-gr-wireless/id6768040383"
};
/// Every GRKit release.
pub const RELEASES_URL: &str = "https://github.com/ahonn/GRKit/releases";
/// The version of `nsh.json` (build.rs).
pub const APP_VERSION: &str = env!("GRKIT_APP_VERSION");

pub(crate) const MAX_DEPTH: usize = 4;

/// Which tab is selected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Camera,
    Looks,
    Recipes,
    Settings,
}

/// Pages pushed on a tab's navigation stack.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Route {
    SoftwareUpdate,
    /// The notes of earlier GRKit versions, from Updates.
    ReleaseHistory,
    /// One Look on the camera, by ID.
    LookDetail(String),
    /// A photo of the card taken with the Look `look`, by its path
    /// (`folder/file`), from the Look's page.
    LookPhoto {
        look: String,
        path: String,
    },
    /// Edit the cover of a Look.
    LookCover(String),
    /// Official Looks that the camera does not have, and the import.
    LookAdd,
    /// A Look made from a file on the phone.
    LookImport,
    /// The saved cameras, from Settings.
    SavedCameras,
    /// One recipe on the camera, by ID.
    RecipeDetail(u32),
    /// The presets of the site.
    RecipePresets,
    /// One preset, by ID.
    RecipePreset(String),
    /// New Recipe: a recipe of settings that the person chooses.
    RecipeNew,
    /// The modules of the camera, from the camera tab.
    Modules,
    /// One module of the camera, by ID.
    ModuleDetail(String),
    /// Which values of a module ADJ shows, and their order.
    ModuleOptions(String),
    /// GRKit Settings pages of the Settings tab, as the camera's MENU has them.
    ShootingSettings,
    DisplaySettings,
    ShutdownScreen,
    FocusSettings,
    /// The picture made from a picked photo, before it goes to the camera.
    ShutdownCrop,
    /// The film looks of another GR camera, made from its firmware file.
    LookUnlock(native_looks::Firmware),
    /// A share that the person opened (`share::incoming_share`).
    SharedLink,
    /// The recipes of copied text, to choose one (`share::text_found`).
    RecipeText,
    /// The cover of the Look being imported.
    LookImportCover,
    /// An item of the collection, by ID (`domain::library`).
    PhoneItem(String),
    /// The cover of a Look item of the phone.
    PhoneCover(String),
}

impl Route {
    /// The page shows or changes what is on the camera: it closes when the
    /// camera goes. Updates closes on its own terms (`close_software_pages`).
    pub fn needs_camera(&self) -> bool {
        match self {
            Route::LookDetail(_)
            | Route::LookPhoto { .. }
            | Route::LookCover(_)
            | Route::LookAdd
            | Route::LookUnlock(_)
            | Route::RecipeDetail(_)
            | Route::RecipePresets
            | Route::RecipePreset(_)
            | Route::RecipeNew
            | Route::Modules
            | Route::ModuleDetail(_)
            | Route::ModuleOptions(_)
            | Route::ShootingSettings
            | Route::DisplaySettings
            | Route::ShutdownScreen
            | Route::FocusSettings
            | Route::ShutdownCrop => true,
            Route::SoftwareUpdate
            | Route::ReleaseHistory
            | Route::SavedCameras
            | Route::LookImport
            | Route::LookImportCover
            | Route::SharedLink
            | Route::RecipeText
            | Route::PhoneItem(_)
            | Route::PhoneCover(_) => false,
        }
    }
}

/// Modal sheets over the camera tab.
#[derive(Clone, Debug, PartialEq)]
pub enum Sheet {
    Nearby,
    Scan,
    Connecting {
        step: ConnectStep,
    },
    ConnectError(LinkError),
    Sending,
    Confirm,
    Restart,
    Installed {
        version: String,
        previous: String,
    },
    Error(UpdateError),
    /// A confirmed update did not install: GRKit does not answer after the
    /// restart.
    InstallFailed,
}

/// Shared app state provided at the root (`Copy` handle on signals).
#[derive(Clone, Copy)]
pub struct AppState {
    /// The camera, the release site and the phone's records.
    api: Stored<Rc<dyn CameraApi>>,
    /// Finding, reaching and letting go of the camera.
    link: Stored<Rc<dyn CameraLink>>,
    /// What the phone keeps.
    records: Stored<Rc<PhoneRecords>>,
    /// Alerts and notices for the pages to show (`pages::present_alerts`).
    queues: Stored<alerts::Queues>,
    /// The modal of a task that holds the app (`alerts::HudGuard`).
    hud: Signal<Option<HudState>>,
    tab: Signal<Tab>,
    /// The last request to scroll a tab's root page to its top, with a
    /// count that makes each request new.
    scroll_top: Signal<Option<(Tab, u64)>>,
    stacks: Signal<[Vec<Route>; 4]>,
    pub(crate) looks: LooksStore,
    pub(crate) recipes: RecipesStore,
    pub(crate) modules: ModulesStore,
    share: share::ShareStore,
    phone: phone::PhoneStore,
    camera_settings: camera_settings::CameraSettingsStore,
    native_looks: native_looks::NativeLooksStore,
    sheet: Signal<Option<Sheet>>,
    /// A name that was typed and not saved yet.
    name_draft: Signal<Option<(rename::NameTarget, String)>>,
    pub(crate) status: Signal<Option<CameraStatus>>,
    pub(crate) package: Signal<Option<PackageInfo>>,
    release: release::ReleaseStore,
    /// The release for the saved camera while none is connected.
    saved_update: saved_release::SavedReleaseStore,
    update: update::UpdateStore,
    /// Moves on at each start and end of a camera session (`session`).
    session_epoch: Stored<u64>,
    /// The loss of the link was told (`AppState::tell_loss`).
    loss_told: Stored<bool>,
    /// The peripheral ID of the camera of this session.
    session_camera: Stored<Option<PeripheralId>>,
    /// A demo screen holds still: the ticker leaves its sheet as it is.
    frozen: Signal<bool>,
    /// The saved cameras, the most recent first; the first is the one a
    /// saved connect reaches.
    saved: Signal<Vec<RememberedCamera>>,
    /// The app root's owner. Tasks that must outlive the sheet or page that
    /// starts them (a connect, an update) run under it: a task made with
    /// `spawn` ends with the owner it was made under, and a sheet's owner is
    /// disposed as soon as the sheet changes.
    root: Owner,
    /// The phone is turning the camera off for the person.
    powering_off: Signal<bool>,
    /// The phone restarts the camera so it reads changed Look files.
    camera_restarting: Signal<bool>,
    /// The connect and the link (`connect`).
    connect: connect::ConnectStore,
    /// An export of the log waits for its share sheet (`support`).
    exporting_logs: Signal<bool>,
}

impl AppState {
    /// The app state on `api`, `link` and `records`. A link with a fixed
    /// camera connects to it at launch; one that may connect silently looks
    /// for the camera on the phone's network.
    pub fn new(
        api: Rc<dyn CameraApi>,
        link: Rc<dyn CameraLink>,
        records: Rc<PhoneRecords>,
    ) -> Self {
        if let Some(dir) = data_dir() {
            crate::diag::open(&dir);
        }
        let fixed_camera = link.fixed_camera().is_some();
        let saved = records.saved_cameras();
        let app = Self {
            api: stored(api),
            link: stored(link),
            records: stored(records),
            queues: stored(alerts::Queues::new()),
            hud: signal(None),
            release: release::ReleaseStore::new(),
            saved_update: saved_release::SavedReleaseStore::new(),
            update: update::UpdateStore::new(),
            session_epoch: stored(0),
            loss_told: stored(false),
            session_camera: stored(None),
            powering_off: signal(false),
            camera_restarting: signal(false),
            tab: signal(Tab::Camera),
            scroll_top: signal(None),
            stacks: signal([Vec::new(), Vec::new(), Vec::new(), Vec::new()]),
            looks: LooksStore::new(),
            recipes: RecipesStore::new(),
            modules: ModulesStore::new(),
            share: share::ShareStore::new(),
            phone: phone::PhoneStore::new(),
            camera_settings: camera_settings::CameraSettingsStore::new(),
            native_looks: native_looks::NativeLooksStore::default(),
            sheet: signal(None),
            status: signal(None),
            package: signal(None),
            frozen: signal(false),
            saved: signal(saved),
            root: Owner::current(),
            name_draft: signal(None),

            connect: connect::ConnectStore::new(fixed_camera),
            exporting_logs: signal(false),
        };
        app.watch_share_links();
        app.load_phone();
        app.watch_link();
        app.watch_changes();
        app.start_ble_scan();
        app.watch_saved_release();
        spawn(async move {
            next_frame().await;
            if fixed_camera {
                // A fixed camera connects at launch, so a simulator run
                // needs no tap to reach the HTTP part.
                app.open_scan();
            } else {
                // The phone may already be on the camera network.
                app.auto_connect(AutoTrigger::Launch);
            }
        });
        app
    }

    /// The camera, the release site and the phone's records.
    pub(crate) fn api(self) -> Rc<dyn CameraApi> {
        self.api.with(|api| api.clone())
    }

    /// Finding, reaching and letting go of the camera.
    pub(crate) fn link(self) -> Rc<dyn CameraLink> {
        self.link.with(|link| link.clone())
    }

    /// What the phone keeps.
    pub(crate) fn records(self) -> Rc<PhoneRecords> {
        self.records.with(|records| records.clone())
    }

    /// Run `task` under the app root, so that it outlives the page that
    /// starts it. A task that needs no wait (the demo camera answers at
    /// once) ends before this returns, as a change on a camera in hand does.
    pub(crate) fn run(self, task: impl Future<Output = ()> + 'static) {
        self.root.run(|| {
            let mut task = Box::pin(task);
            let mut cx = Context::from_waker(Waker::noop());
            if task.as_mut().poll(&mut cx).is_pending() {
                spawn(task);
            }
        });
    }

    /// Spawn `task` under the app root, without running any of it here: a
    /// connect, an update, a picker (`session`'s notes on tasks).
    pub(crate) fn spawn_task(self, task: impl Future<Output = ()> + 'static) {
        self.root.run(|| {
            spawn(task);
        });
    }

    /// The camera tab's root is the Connect page: no camera is connected
    /// and no first connect runs.
    fn connect_page_shown(self) -> bool {
        !self.initial_connect() && !self.camera_online()
    }

    pub(crate) fn set_connect_foot(self, height: f32) {
        self.connect.connect_foot.set(height);
    }

    /// How far up from the bottom of the content notices must stay clear
    /// of the page in front: the Connect page's buttons, else nothing.
    pub fn toast_floor(self) -> f32 {
        let connect_in_front = self.tab() == Tab::Camera
            && self.route_at(Tab::Camera, 0).is_none()
            && self.connect_page_shown();
        if connect_in_front {
            self.connect.connect_foot.get()
        } else {
            0.0
        }
    }

    pub fn set_frozen(self, frozen: bool) {
        self.frozen.set(frozen);
    }

    pub fn frozen(self) -> bool {
        self.frozen.get()
    }

    /// The tab on screen. Without a connected camera, only the camera tab
    /// exists.
    /// The chosen tab, or Camera while that tab is not available.
    pub fn tab(self) -> Tab {
        let tab = self.tab.get();
        if self.tab_available(tab) {
            tab
        } else {
            Tab::Camera
        }
    }

    pub fn set_tab(self, tab: Tab) {
        let tab = if self.tab_available(tab) {
            tab
        } else {
            Tab::Camera
        };
        self.tab.set(tab);
        match tab {
            Tab::Camera => self.shown(Surface::Camera),
            Tab::Looks => self.shown(Surface::Looks),
            Tab::Recipes => self.shown(Surface::Recipes),
            Tab::Settings => {}
        }
    }

    /// The person chose the tab that shows, as the system's tab bars do:
    /// back to its root page, or at the root, to the top of it.
    pub fn reselect_tab(self, tab: Tab) {
        if self.route_at(tab, 0).is_some() {
            self.pop_to(tab, 0);
        } else {
            let count = self.scroll_top.get().map_or(0, |(_, count)| count + 1);
            self.scroll_top.set(Some((tab, count)));
        }
    }

    /// The last request to scroll a root page to its top.
    pub fn scroll_top_request(self) -> Option<(Tab, u64)> {
        self.scroll_top.get()
    }

    pub fn route_at(self, tab: Tab, depth: usize) -> Option<Route> {
        self.stacks
            .get()
            .get(tab_index(tab))
            .and_then(|stack| stack.get(depth).cloned())
    }

    pub fn push(self, route: Route) {
        // A Look's page shows its photos, which the camera may have added to.
        if matches!(route, Route::LookDetail(_)) {
            self.refresh_look_photos();
        }
        let tab = self.tab();
        self.stacks.update(|stacks| {
            let stack = &mut stacks[tab_index(tab)];
            if stack.len() < MAX_DEPTH {
                stack.push(route);
            }
        });
    }

    pub fn pop_to(self, tab: Tab, depth: usize) {
        self.stacks.update(|stacks| {
            stacks[tab_index(tab)].truncate(depth);
        });
    }

    /// Close the pages above `route` on each stack that shows it: a page
    /// such as a Look's opens on more than one tab.
    pub fn close_above(self, route: &Route) {
        self.stacks.update(|stacks| {
            for stack in stacks.iter_mut() {
                if let Some(at) = stack.iter().position(|r| r == route) {
                    stack.truncate(at + 1);
                }
            }
        });
    }

    pub fn sheet(self) -> Option<Sheet> {
        self.sheet.get()
    }

    pub fn set_sheet(self, sheet: Option<Sheet>) {
        self.sheet.set(sheet);
    }

    pub fn status(self) -> Option<CameraStatus> {
        self.status.get()
    }

    pub fn package(self) -> Option<PackageInfo> {
        self.package.get()
    }

    pub fn open_software_update(self) {
        self.push(Route::SoftwareUpdate);
    }
}

/// The lists that Edit orders and Done sends as one change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditList {
    Looks,
    Recipes,
    Modules,
}

impl AppState {
    fn edit_state(self, list: EditList) -> Signal<bool> {
        match list {
            EditList::Looks => self.looks.editing,
            EditList::Recipes => self.recipes.editing,
            EditList::Modules => self.modules.editing,
        }
    }

    /// Edit is open on `list`: its checks and handles show. The end of a
    /// session closes it, and the moves it made are not sent.
    pub fn editing(self, list: EditList) -> bool {
        self.edit_state(list).get()
    }

    /// Edit: open `list` for its checks and handles.
    pub fn start_edit(self, list: EditList) {
        self.edit_state(list).set(true);
    }

    /// Done sent the order of `list`, and the camera has not answered yet.
    pub fn order_saving(self, list: EditList) -> bool {
        match list {
            EditList::Looks => self.look_order_saving(),
            EditList::Recipes => self.recipe_order_saving(),
            EditList::Modules => self.module_order_saving(),
        }
    }

    /// Done in Edit: the moves of `list` go to the camera as one change,
    /// after a change under way. Done waits while the camera takes it; then
    /// Edit closes, and a list that changed is read again.
    pub fn finish_edit(self, list: EditList) {
        self.send_edit(list, move || self.edit_state(list).set(false));
    }

    /// The page of `list` closes in Edit: Edit closes at once, and the moves
    /// go to the camera as Done sends them.
    pub fn leave_edit(self, list: EditList) {
        self.edit_state(list).set(false);
        self.send_edit(list, || {});
    }

    /// Send the moves of `list`; `done` runs once the camera took them.
    fn send_edit(self, list: EditList, done: impl FnOnce() + 'static) {
        if self.order_saving(list) {
            return;
        }
        self.run(async move {
            let sent = match list {
                EditList::Looks => self.commit_look_order().await,
                EditList::Recipes => self.commit_recipe_order().await,
                EditList::Modules => self.commit_module_order().await,
            };
            done();
            if sent {
                match list {
                    EditList::Looks => self.refresh_looks(),
                    EditList::Recipes => self.refresh_recipes(),
                    EditList::Modules => self.refresh_modules(),
                }
            }
        });
    }
}

impl Tab {
    /// A stable name of the tab, as a page names its tab
    /// (`pages::page_scroll`'s `top_of`).
    pub fn key(self) -> &'static str {
        match self {
            Tab::Camera => "camera",
            Tab::Looks => "looks",
            Tab::Recipes => "recipes",
            Tab::Settings => "settings",
        }
    }
}

fn tab_index(tab: Tab) -> usize {
    match tab {
        Tab::Camera => 0,
        Tab::Looks => 1,
        Tab::Recipes => 2,
        Tab::Settings => 3,
    }
}

/// Where the person updates the app: the store that installed it, or
/// the site for the Android APK, which no store updates.
pub fn app_store_url() -> String {
    crate::platform::host_config("GRKIT_STORE_URL")
        .unwrap_or_else(|| format!("https://apps.apple.com/app/id{APP_STORE_ID}"))
}

/// Where the person rates the app: the App Store's review page, else the
/// app's page in the platform's store, which has no review link of its own.
pub fn rate_url() -> String {
    if cfg!(target_os = "android") {
        app_store_url()
    } else {
        format!("https://apps.apple.com/app/id{APP_STORE_ID}?action=write-review")
    }
}

/// User-facing copy for a connect-time link error.
pub fn link_error_title(error: &LinkError) -> String {
    crate::strings::tr(error.copy().0, &[])
}

/// The pairing bodies name the menu path of `model`, or the path that all
/// models share when the model is not known.
pub fn link_error_body(error: &LinkError, model: Option<CameraModel>) -> String {
    use crate::strings::tr;
    let body = error.copy().1;
    match error {
        // The diagnostic is for the log, not the person.
        LinkError::Http(msg) => {
            app_warn!("Camera HTTP failed: {msg}");
            tr(body, &[])
        }
        LinkError::BleAuthentication
        | LinkError::PairingFailed
        | LinkError::NotPaired
        | LinkError::BleDisconnected => {
            let path = model.map_or("cam.path_common", CameraModel::pairing_path_key);
            tr(body, &[("path", &tr(path, &[]))])
        }
        _ => tr(body, &[]),
    }
}
