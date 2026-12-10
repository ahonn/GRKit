//! Export Diagnostic Logs: the file a person attaches to a report when the
//! app does not work with the camera. It names the app, the phone and the
//! camera, and then gives the log (`diag`), the steps the connects took.

use nsh_core::prelude::*;
use nsh_extra::share::{ShareRequest, show as share};

use crate::domain::LinkError;

use super::{APP_VERSION, Alert, AppState};

impl AppState {
    /// The head of the export: the app, the phone, the saved camera and
    /// `error`.
    fn diagnostics_header(self, error: Option<&LinkError>) -> String {
        let (major, minor) = os_version();
        let mut lines = vec![format!(
            "GRKit app {APP_VERSION} · {} {major}.{minor} · {}",
            platform_name(),
            crate::strings::app_language()
        )];
        lines.push(self.camera_details());
        if let Some(error) = error {
            let step = error
                .failed_step()
                .map_or(String::new(), |step| format!(" at {step:?}"));
            lines.push(format!("Error: {}{step}", error.code()));
        }
        lines.push("Log (UTC):".to_owned());
        lines.join("\n")
    }

    /// Whether an export waits for its share sheet.
    pub fn exporting_logs(self) -> bool {
        self.exporting_logs.get()
    }

    /// Write the log with the details of `error` to a file and open the
    /// share sheet with it. An alert says when that fails: it shows over a
    /// sheet, which a notice does not.
    pub fn export_logs(self, error: Option<LinkError>) {
        if self.exporting_logs.get_untracked() {
            return;
        }
        self.exporting_logs.set(true);
        self.spawn_task(async move {
            let header = self.diagnostics_header(error.as_ref());
            let shared = match crate::diag::export(&header) {
                Ok(path) => share(ShareRequest::new().title("GRKit diagnostics").file(path))
                    .await
                    .map_err(|error| error.to_string()),
                Err(error) => Err(error.to_string()),
            };
            self.exporting_logs.set(false);
            if let Err(error) = shared {
                app_warn!("Export Diagnostic Logs failed: {error}");
                self.alert(Alert::LogsExportFailed);
            }
        });
    }

    /// The camera of this session, else the saved one as this phone last
    /// saw it.
    fn camera_details(self) -> String {
        if let Some(status) = self.status() {
            let camera = status.camera;
            return format!(
                "Camera: {} · firmware {} · GRKit {}",
                camera.model.display_name(),
                camera.firmware.as_deref().unwrap_or("?"),
                camera.installed_version
            );
        }
        let Some(saved) = self.remembered() else {
            return "Camera: none saved".to_owned();
        };
        let records = self.records();
        let id = &saved.peripheral_id;
        format!(
            "Camera: {} · firmware {} · GRKit {} (last seen, not connected)",
            saved.model.display_name(),
            records.seen_firmware(id).as_deref().unwrap_or("?"),
            records.seen_version(id).as_deref().unwrap_or("?"),
        )
    }
}
