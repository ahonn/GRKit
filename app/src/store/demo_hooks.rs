//! What the demo screens (`dev::screens`) set directly, to show a state that
//! the demo camera alone does not reach, or holds still for a screenshot.
//! Debug builds and the `demo` feature only. The seeds of the Looks, recipes,
//! modules and the update are next to their stores.

use super::AppState;
use crate::domain::{CameraStatus, PackageInfo};

impl AppState {
    /// Choose `tab`, which shows once it is available.
    pub(crate) fn seed_tab(self, tab: super::Tab) {
        self.tab.set(tab);
    }

    /// The camera of the session; a status starts a link that answers.
    pub(crate) fn seed_status(self, status: Option<CameraStatus>) {
        let online = status.is_some();
        self.status.set(status);
        if online {
            self.start_link_session();
        }
    }

    /// The link went down; the status stays for the pages without a camera.
    pub(crate) fn seed_link_down(self) {
        self.connect
            .link_state
            .set(crate::domain::link_health::LinkState::Down);
    }

    pub(crate) fn seed_package(self, package: Option<PackageInfo>) {
        self.package.set(package);
    }

    /// The camera that the app connected to, as a connect picks it.
    pub(crate) fn seed_selected(self, peripheral_id: &str) {
        self.connect.selected_id.set(Some(peripheral_id.into()));
    }

    /// A restart for changed Looks, or the connect that ends it.
    pub(crate) fn seed_look_restart(self, restarting: bool, connect: bool) {
        self.camera_restarting.set(restarting);
        if connect {
            self.connect
                .attempt
                .set(super::connect::ConnectAttempt::Manual);
        }
    }

    /// A silent connect under way, as when the camera is found on the
    /// phone's network.
    pub(crate) fn seed_auto_connecting(self) {
        self.connect
            .attempt
            .set(super::connect::ConnectAttempt::Silent);
    }

    pub(crate) fn seed_modules_editing(self) {
        self.modules.editing.set(true);
    }
}
