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
mod modules;
pub mod native_looks;
mod phone;
mod recipes;
mod rename;
mod resource;
mod session;
mod share;
mod update;

pub use alerts::{Alert, AlertRequest, HudState, HudTask, Notice};
pub use camera_settings::{PictureRead, SettingsRead};
pub use looks::{Availability, CatalogItem, ImportDraft, LookAction, LookKey, LookRef, LooksStore};
pub use modules::{ModulePart, ModulesBlock, ModulesStore};
pub use phone::{Part, SaveTarget};
pub use recipes::{RecipeAction, RecipeKey, RecipesStore, native_type_name};
pub use session::Surface;
#[cfg(demo)]
pub(crate) use session::off_thread;
pub use share::ShareTarget;
pub use update::{ReleaseLine, ReleaseState, UpdateSummary};

use std::{
    cell::{Cell, RefCell},
    future::Future,
    rc::Rc,
    task::{Context, Waker},
    time::{Duration, Instant},
};

use connect::ConnectAttempt;

use session::now_ms;

use nsh_core::prelude::*;

use crate::camera_api::CameraApi;
use crate::domain::auto_connect::{AutoTrigger, LeaseWatch};
use crate::domain::link_health::{LinkHealth, LinkState};
use crate::domain::nearby_watch::{AdvertisedPower, NearbyWatch, PRUNE_INTERVAL_MS};
use crate::domain::{
    CameraModel, CameraStatus, ConnectStep, LinkError, NearbyCamera, PackageInfo, PeripheralId,
    RememberedCamera, UpdateError,
};
use crate::link::CameraLink;
use crate::records::PhoneRecords;

/// The app's Apple ID in App Store Connect.
pub const APP_STORE_ID: &str = "6839017720";
pub const PRIVACY_URL: &str = "https://grkit.app/app/privacy/";
/// The site, which installs GRKit on a memory card.
pub const INSTALL_URL: &str = "https://grkit.app/";
/// The public feedback board.
pub const HELP_URL: &str = "https://grkit.userjot.com";
/// GR Snap: its App Store page on iOS, its site elsewhere.
pub const GR_SNAP_URL: &str = if cfg!(target_os = "android") {
    "https://grsnap.app"
} else {
    "https://apps.apple.com/app/gr-snap-ricoh-gr-wireless/id6768040383"
};
/// Every GRKit release.
pub const RELEASES_URL: &str = "https://github.com/ahonn/GRKit/releases";
pub const APP_VERSION: &str = "1.0.0";
pub const APP_BUILD: &str = "1";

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
    /// The notes of earlier GRKit versions, from Software Update.
    ReleaseHistory,
    /// One Look on the camera, by ID.
    LookDetail(String),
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
    /// The picture made from a picked photo, before it goes to the camera.
    ShutdownCrop,
    /// The film looks of another GR camera, made from its firmware file.
    LookUnlock(native_looks::Firmware),
    /// A share that the person opened (`share::incoming_share`).
    SharedLink,
    /// The cover of the Look being imported.
    LookImportCover,
    /// An item of the collection, by ID (`domain::library`).
    PhoneItem(String),
    /// The cover of a Look item of the phone.
    PhoneCover(String),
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
    update: update::UpdateStore,
    /// Moves on at each start and end of a camera session (`session`).
    session_epoch: Stored<u64>,
    /// The loss of the link was told (`AppState::tell_loss`).
    loss_told: Stored<bool>,
    /// The peripheral ID of the camera of this session.
    session_camera: Stored<Option<PeripheralId>>,
    /// The connect under way, shown or silent.
    attempt: Signal<ConnectAttempt>,
    /// The first connect of a link with a fixed camera runs without a
    /// sheet: the camera tab waits for it instead of showing Connect.
    initial_connect: Signal<bool>,
    /// A demo screen holds still: the ticker leaves its sheet as it is.
    frozen: Signal<bool>,
    nearby: Signal<Vec<NearbyCamera>>,
    /// The saved cameras, the most recent first; the first is the one a
    /// saved connect reaches.
    saved: Signal<Vec<RememberedCamera>>,
    selected_id: Signal<Option<PeripheralId>>,
    connect_generation: Signal<u64>,
    /// Aborts the connect task while it runs; it is cleared when the task
    /// has unwound, so a new task waits for the previous one.
    connect_abort: Stored<RefCell<Option<futures_util::future::AbortHandle>>>,
    /// Suppresses the automatic nearby sheet until the camera powers off.
    nearby_watch: Stored<RefCell<NearbyWatch>>,
    /// A saved-camera connect waiting for this camera's advertisement.
    peek_waiter: Stored<RefCell<Option<connect::PeekWaiter>>>,
    /// The flow of the person's last attempt: a retry repeats it, and the
    /// connect sheets name its first step.
    attempt_kind: Signal<connect::AttemptKind>,
    /// The user disconnected: no silent connect until the user connects again.
    auto_suppressed: Signal<bool>,
    /// The user went back from the one camera found to the camera list.
    scan_list_pinned: Signal<bool>,
    /// Camera leases seen while disconnected.
    lease: Stored<RefCell<LeaseWatch>>,
    /// The probe policy of the current camera session.
    health: Stored<RefCell<LinkHealth>>,
    link_state: Signal<LinkState>,
    /// How far up from the bottom of the content the Connect page's buttons
    /// reach, so notices show above them.
    connect_foot: Signal<f32>,
    /// The tab a lost link moved the user from, restored after a reconnect.
    return_tab: Signal<Option<Tab>>,
    /// When the change stream last got a frame; `None` while it is closed.
    stream_heard: Stored<Cell<Option<Instant>>>,
    /// The app root's owner. Tasks that must outlive the sheet or page that
    /// starts them (a connect, an update) run under it: a task made with
    /// `spawn` ends with the owner it was made under, and a sheet's owner is
    /// disposed as soon as the sheet changes.
    root: Owner,
    /// The phone is turning the camera off for the person.
    powering_off: Signal<bool>,
    /// The phone restarts the camera so it reads changed Look files.
    camera_restarting: Signal<bool>,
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
        let fixed_camera = link.fixed_camera().is_some();
        let saved = records.saved_cameras();
        let app = Self {
            api: stored(api),
            link: stored(link),
            records: stored(records),
            queues: stored(alerts::Queues::new()),
            hud: signal(None),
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
            attempt: signal(ConnectAttempt::Idle),
            initial_connect: signal(fixed_camera),
            frozen: signal(false),
            nearby: signal(Vec::new()),
            saved: signal(saved),
            selected_id: signal(None),
            connect_generation: signal(0),
            connect_abort: stored(RefCell::new(None)),
            root: Owner::current(),
            nearby_watch: stored(RefCell::new(NearbyWatch::new())),
            peek_waiter: stored(RefCell::new(None)),
            attempt_kind: signal(connect::AttemptKind::Device),
            auto_suppressed: signal(false),
            scan_list_pinned: signal(false),
            lease: stored(RefCell::new(LeaseWatch::new())),
            health: stored(RefCell::new(LinkHealth::default())),
            link_state: signal(LinkState::Idle),
            connect_foot: signal(0.0),
            name_draft: signal(None),
            return_tab: signal(None),
            stream_heard: stored(Cell::new(None)),
        };
        app.watch_share_links();
        app.load_phone();
        app.watch_link();
        app.watch_changes();
        app.start_ble_scan();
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

    pub fn initial_connect(self) -> bool {
        self.initial_connect.get()
    }

    /// The camera tab's root is the Connect page: no camera is connected
    /// and no first connect runs.
    fn connect_page_shown(self) -> bool {
        !self.initial_connect() && !self.camera_online()
    }

    pub(crate) fn set_connect_foot(self, height: f32) {
        self.connect_foot.set(height);
    }

    /// How far up from the bottom of the content notices must stay clear
    /// of the page in front: the Connect page's buttons, else nothing.
    pub fn toast_floor(self) -> f32 {
        let connect_in_front = self.tab() == Tab::Camera
            && self.route_at(Tab::Camera, 0).is_none()
            && self.connect_page_shown();
        if connect_in_front {
            self.connect_foot.get()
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
            Tab::Looks => self.shown(Surface::Looks),
            Tab::Recipes => self.shown(Surface::Recipes),
            Tab::Camera | Tab::Settings => {}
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

    /// The cameras nearby: those the link lists, else the scan's.
    pub fn nearby_cameras(self) -> Vec<NearbyCamera> {
        self.link().listed().unwrap_or_else(|| self.nearby.get())
    }

    /// The camera a saved connect reaches: the most recent one.
    pub fn remembered(self) -> Option<RememberedCamera> {
        self.saved.with(|cams| cams.first().cloned())
    }

    /// The saved cameras, the most recent first.
    pub fn saved_cameras(self) -> Vec<RememberedCamera> {
        self.saved.get()
    }

    /// Save `camera` as the most recent one.
    pub(crate) fn remember_camera(self, camera: RememberedCamera) {
        let mut cams = self.saved.get();
        crate::domain::upsert_saved(&mut cams, camera);
        self.store_saved(cams);
    }

    /// Remove a saved camera and what the phone keeps about it
    /// (`PhoneRecords::forget`). The connected camera stays.
    pub fn forget_camera(self, peripheral_id: &PeripheralId) {
        let connected = self.camera_online()
            && self
                .remembered()
                .is_some_and(|c| c.peripheral_id == *peripheral_id);
        if connected {
            return;
        }
        let mut cams = self.saved.get();
        crate::domain::remove_saved(&mut cams, peripheral_id);
        if let Err(error) = self.records().forget(peripheral_id) {
            log::warn!("Could not save the cameras: {error}");
        }
        self.saved.set(cams);
    }

    fn store_saved(self, cams: Vec<RememberedCamera>) {
        if let Err(error) = self.records().save_cameras(&cams) {
            log::warn!("Could not save the cameras: {error}");
        }
        self.saved.set(cams);
    }

    pub fn link_state(self) -> LinkState {
        self.link_state.get()
    }

    /// A camera is connected and its link has not gone down: the one test
    /// of a camera in hand. The status stays after the link goes down, for
    /// the pages without a camera.
    pub fn camera_online(self) -> bool {
        self.link_state.get().connected() && self.status.with(|s| s.is_some())
    }

    pub fn model_name(self) -> String {
        self.status
            .get()
            .map(|s| s.camera.model.display_name().to_owned())
            .or_else(|| self.selected_model().map(|m| m.display_name().to_owned()))
            .unwrap_or_else(|| CameraModel::Gr3.display_name().to_owned())
    }

    pub fn selected_model(self) -> Option<CameraModel> {
        if let Some(id) = self.selected_id.get() {
            if let Some(cam) = self
                .nearby_cameras()
                .into_iter()
                .find(|c| c.peripheral_id == id)
            {
                return Some(cam.model);
            }
            if let Some(rem) = self.remembered()
                && rem.peripheral_id == id
            {
                return Some(rem.model);
            }
        }
        self.nearby_model()
    }

    pub fn nearby_model(self) -> Option<CameraModel> {
        self.nearby_cameras()
            .first()
            .map(|c| c.model)
            .or_else(|| self.remembered().map(|r| r.model))
    }

    /// Watch for cameras nearby while the app is in the foreground: a
    /// background scan keeps the radio busy for a prompt nobody can see.
    fn start_ble_scan(self) {
        spawn(async move {
            let mut scanning = false;
            loop {
                let active = lifecycle() == nsh_core::platform::Lifecycle::Active;
                if active && !scanning {
                    self.resume_nearby_watch(false);
                    scanning = true;
                } else if !active && scanning {
                    self.link().stop_scanning();
                    self.nearby_watch.with(|w| w.borrow_mut().clear());
                    self.nearby.set(Vec::new());
                    scanning = false;
                }
                if scanning {
                    let changed = self.nearby_watch.with(|w| w.borrow_mut().prune(now_ms()));
                    if changed {
                        self.publish_nearby();
                    }
                }
                timer(Duration::from_millis(PRUNE_INTERVAL_MS)).await;
            }
        });
    }

    /// Watch advertisements. Only `ask`, from a user action, may show the
    /// Bluetooth permission request.
    fn resume_nearby_watch(self, ask: bool) {
        let (tx, rx) = async_channel::unbounded();
        let remembered_id = self.remembered().map(|r| r.peripheral_id.clone());
        self.link()
            .start_scanning(tx, remembered_id.as_deref(), ask);
        // The native side keeps only the newest sender, so this task is the
        // only listener: it runs under the root, not under the page or sheet
        // that asked for the scan.
        self.spawn_task(async move {
            while let Ok(frame) = rx.recv().await {
                if frame.power == AdvertisedPower::Standby {
                    self.camera_powered_off(&frame.peripheral_id);
                }
                self.answer_peek(&frame.peripheral_id, frame.power);
                let changed = self
                    .nearby_watch
                    .with(|w| w.borrow_mut().frame(&frame, now_ms()));
                if changed {
                    self.publish_nearby();
                }
            }
        });
    }

    /// Show the sightings and offer the nearby prompt once per power-on.
    fn publish_nearby(self) {
        let list = self.nearby_watch.with(|w| w.borrow().sightings().to_vec());
        self.nearby.set(list);
        // Only an idle, disconnected app offers a camera.
        if self.sheet().is_some() || self.camera_online() || self.connect_in_flight() {
            return;
        }
        // The camera restarted for an update: the update joins it again
        // without a prompt.
        if self.update_restart_pending() {
            let back = self
                .remembered()
                .is_some_and(|r| self.advertised_powered_on(&r.peripheral_id));
            if back {
                self.reconnect_for_update();
            }
            return;
        }
        let remembered = self.remembered().map(|r| r.peripheral_id);
        let candidate = self
            .nearby_watch
            .with(|w| w.borrow().candidate(remembered.as_ref()));
        if let Some(camera) = candidate {
            self.suppress_nearby(&camera.peripheral_id);
            self.selected_id.set(Some(camera.peripheral_id));
            self.set_sheet(Some(Sheet::Nearby));
        }
    }

    /// Keep a camera out of the nearby prompt for its current power-on.
    pub(super) fn suppress_nearby(self, peripheral_id: &PeripheralId) {
        self.nearby_watch
            .with(|w| w.borrow_mut().suppress(peripheral_id, now_ms()));
    }

    /// Whether a fresh advertisement says this camera is on.
    fn advertised_powered_on(self, peripheral_id: &PeripheralId) -> bool {
        self.nearby_watch.with(|w| {
            w.borrow()
                .sightings()
                .iter()
                .any(|c| c.powered_on && c.peripheral_id == *peripheral_id)
        })
    }

    pub fn dismiss_nearby(self) {
        if let Some(id) = self.selected_id.get().or_else(|| {
            self.nearby_cameras()
                .first()
                .map(|c| c.peripheral_id.clone())
        }) {
            self.suppress_nearby(&id);
        }
        self.set_sheet(None);
    }

    pub fn open_scan(self) {
        let link = self.link();
        if let Some(camera) = link.fixed_camera() {
            self.selected_id.set(Some(camera));
            self.start_connect();
            return;
        }
        if link.bluetooth_unavailable() {
            self.set_sheet(Some(Sheet::ConnectError(LinkError::BluetoothUnavailable)));
            return;
        }
        // The first scan the user asks for may show the permission request.
        self.resume_nearby_watch(true);
        self.scan_list_pinned.set(false);
        self.set_sheet(Some(Sheet::Scan));
    }

    /// Add Camera shows the camera list even when it has one camera.
    pub fn pin_scan_list(self) {
        self.scan_list_pinned.set(true);
    }

    pub fn scan_list_pinned(self) -> bool {
        self.scan_list_pinned.get()
    }

    /// Whether this camera is a saved one.
    pub fn is_saved(self, peripheral_id: &PeripheralId) -> bool {
        self.saved
            .with(|cams| cams.iter().any(|c| c.peripheral_id == *peripheral_id))
    }

    /// Whether the selected camera is a saved one.
    pub fn selected_is_saved(self) -> bool {
        self.selected_id.get().is_some_and(|id| self.is_saved(&id))
    }

    /// The connect under way reaches a saved camera (its first step wakes
    /// it) rather than pairing a new one.
    pub fn connecting_saved(self) -> bool {
        self.attempt_kind.get() == connect::AttemptKind::Saved
    }

    pub fn open_software_update(self) {
        self.push(Route::SoftwareUpdate);
    }

    /// Spawn a light poll loop: a scan notices that Bluetooth went away.
    pub fn ensure_ticker(self) {
        spawn(async move {
            loop {
                timer(Duration::from_millis(150)).await;
                if self.frozen() {
                    continue;
                }
                if self.sheet() == Some(Sheet::Scan) && self.link().bluetooth_unavailable() {
                    self.set_sheet(Some(Sheet::ConnectError(LinkError::BluetoothUnavailable)));
                }
            }
        });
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
    /// `done` closes Edit, and a list that changed is read again.
    pub fn finish_edit(self, list: EditList, done: impl FnOnce() + 'static) {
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

/// The app's page in the platform's store.
pub fn app_store_url() -> String {
    if cfg!(target_os = "android") {
        "https://play.google.com/store/apps/details?id=studio.techflow.grkit".into()
    } else {
        format!("https://apps.apple.com/app/id{APP_STORE_ID}")
    }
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

pub fn link_error_body(error: &LinkError) -> String {
    use crate::strings::tr;
    match error {
        LinkError::Http(msg) => format!("{} {msg}", tr(error.copy().1, &[])),
        _ => tr(error.copy().1, &[]),
    }
}
