//! The GRKit settings of the camera's MENU (`/v1/params/settings`): Enable at
//! Start, Shooting Settings, Display Settings, Shutdown Screen, Focus
//! Settings, and Follow Film of the Film Look page. A setting that the camera does not have is
//! `None`, and the app does not show it.

use serde_json::{Value, json};

/// Enable at Start: GRKit on, off, or as in the last session.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartMode {
    On,
    Off,
    Last,
}

impl StartMode {
    pub const ALL: [StartMode; 3] = [StartMode::On, StartMode::Off, StartMode::Last];

    fn key(self) -> &'static str {
        match self {
            StartMode::On => "on",
            StartMode::Off => "off",
            StartMode::Last => "last",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DistanceUnit {
    Meters,
    Feet,
}

impl DistanceUnit {
    pub const ALL: [DistanceUnit; 2] = [DistanceUnit::Meters, DistanceUnit::Feet];

    fn key(self) -> &'static str {
        match self {
            DistanceUnit::Meters => "meters",
            DistanceUnit::Feet => "feet",
        }
    }
}

/// Snap Distances: the camera's Snap distances, or the closer set of GRKit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnapDistances {
    Native,
    Close,
}

impl SnapDistances {
    pub const ALL: [SnapDistances; 2] = [SnapDistances::Native, SnapDistances::Close];

    fn key(self) -> &'static str {
        match self {
            SnapDistances::Native => "native",
            SnapDistances::Close => "close",
        }
    }
}

/// The on/off settings, by their key in the service.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingSwitch {
    UncroppedRaw,
    ExposurePreview,
    SimpleBattery,
    BatteryPercent,
    PlaybackIcons,
    CustomPicture,
    ShowText,
    FollowFilm,
    LowLightAf,
    AfcFast,
    AfToSnap,
    SnapDial,
}

impl SettingSwitch {
    const ALL: [SettingSwitch; 12] = [
        SettingSwitch::UncroppedRaw,
        SettingSwitch::ExposurePreview,
        SettingSwitch::SimpleBattery,
        SettingSwitch::BatteryPercent,
        SettingSwitch::PlaybackIcons,
        SettingSwitch::CustomPicture,
        SettingSwitch::ShowText,
        SettingSwitch::FollowFilm,
        SettingSwitch::LowLightAf,
        SettingSwitch::AfcFast,
        SettingSwitch::AfToSnap,
        SettingSwitch::SnapDial,
    ];

    fn key(self) -> &'static str {
        match self {
            SettingSwitch::UncroppedRaw => "uncroppedRaw",
            SettingSwitch::ExposurePreview => "exposurePreview",
            SettingSwitch::SimpleBattery => "simpleBattery",
            SettingSwitch::BatteryPercent => "batteryPercent",
            SettingSwitch::PlaybackIcons => "playbackIcons",
            SettingSwitch::CustomPicture => "customPicture",
            SettingSwitch::ShowText => "showText",
            SettingSwitch::FollowFilm => "followFilm",
            SettingSwitch::LowLightAf => "lowLightAf",
            SettingSwitch::AfcFast => "afcFast",
            SettingSwitch::AfToSnap => "afToSnap",
            SettingSwitch::SnapDial => "snapDial",
        }
    }

    fn index(self) -> usize {
        Self::ALL.iter().position(|s| *s == self).unwrap_or(0)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraSettings {
    pub start: Option<StartMode>,
    pub unit: Option<DistanceUnit>,
    pub snap: Option<SnapDistances>,
    switches: [Option<bool>; SettingSwitch::ALL.len()],
}

impl CameraSettings {
    pub fn switch(&self, switch: SettingSwitch) -> Option<bool> {
        self.switches[switch.index()]
    }

    /// The settings after `change`, as the camera answers once it applies it.
    pub fn with(&self, change: SettingChange) -> CameraSettings {
        let mut next = self.clone();
        match change {
            SettingChange::Start(mode) => next.start = Some(mode),
            SettingChange::Unit(unit) => next.unit = Some(unit),
            SettingChange::Snap(snap) => next.snap = Some(snap),
            SettingChange::Switch(switch, on) => next.switches[switch.index()] = Some(on),
        }
        next
    }
}

/// One change of a setting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingChange {
    Start(StartMode),
    Unit(DistanceUnit),
    Snap(SnapDistances),
    Switch(SettingSwitch, bool),
}

/// Only unsent changes coalesce. An edit to the field in flight gets a new turn.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct PendingSettings(Vec<SettingChange>);

impl PendingSettings {
    pub fn push(&mut self, change: SettingChange) {
        if let Some(previous) = self.0.iter_mut().find(|item| item.same_field(change)) {
            *previous = change;
        } else {
            self.0.push(change);
        }
    }

    pub fn take_next(&mut self, confirmed: &CameraSettings) -> Option<SettingChange> {
        while !self.0.is_empty() {
            let change = self.0.remove(0);
            if change.available(confirmed) && confirmed.with(change) != *confirmed {
                return Some(change);
            }
        }
        None
    }

    pub fn any(&self, same: impl Fn(SettingChange) -> bool) -> bool {
        self.0.iter().copied().any(same)
    }

    /// The settings as they show: `confirmed` with the changes under way
    /// (`active`, oldest first) and then the queued ones.
    pub fn visible(
        &self,
        confirmed: CameraSettings,
        active: impl IntoIterator<Item = SettingChange>,
    ) -> CameraSettings {
        active
            .into_iter()
            .chain(self.0.iter().copied())
            .fold(confirmed, |state, change| {
                if change.available(&state) {
                    state.with(change)
                } else {
                    state
                }
            })
    }
}

impl SettingChange {
    fn same_field(self, other: Self) -> bool {
        match (self, other) {
            (Self::Switch(a, _), Self::Switch(b, _)) => a == b,
            (Self::Start(_), Self::Start(_))
            | (Self::Unit(_), Self::Unit(_))
            | (Self::Snap(_), Self::Snap(_)) => true,
            _ => false,
        }
    }

    fn available(self, settings: &CameraSettings) -> bool {
        match self {
            Self::Start(_) => settings.start.is_some(),
            Self::Unit(_) => settings.unit.is_some(),
            Self::Snap(_) => settings.snap.is_some(),
            Self::Switch(key, _) => settings.switch(key).is_some(),
        }
    }

    /// The body of `PATCH /v1/params/settings`.
    pub fn body(self) -> Value {
        match self {
            SettingChange::Start(mode) => json!({ "start": mode.key() }),
            SettingChange::Unit(unit) => json!({ "distanceUnit": unit.key() }),
            SettingChange::Snap(snap) => json!({ "snapDistances": snap.key() }),
            SettingChange::Switch(switch, on) => json!({ switch.key(): on }),
        }
    }
}

/// The answer of `GET` or `PATCH /v1/params/settings`. A value that this app
/// does not know reads as a setting that the camera does not have.
pub fn parse_camera_settings(bytes: &[u8]) -> Result<CameraSettings, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    let settings = value
        .get("settings")
        .and_then(Value::as_object)
        .ok_or("The answer has no settings")?;
    let text = |key: &str| settings.get(key).and_then(Value::as_str);
    let mut out = CameraSettings {
        start: StartMode::ALL
            .into_iter()
            .find(|mode| text("start") == Some(mode.key())),
        unit: DistanceUnit::ALL
            .into_iter()
            .find(|unit| text("distanceUnit") == Some(unit.key())),
        snap: SnapDistances::ALL
            .into_iter()
            .find(|snap| text("snapDistances") == Some(snap.key())),
        ..CameraSettings::default()
    };
    for switch in SettingSwitch::ALL {
        out.switches[switch.index()] = settings.get(switch.key()).and_then(Value::as_bool);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_settings_and_leaves_out_what_the_camera_lacks() {
        let settings = parse_camera_settings(
            br#"{"settings":{"start":"last","distanceUnit":"feet","uncroppedRaw":true,"showText":false,"followFilm":true,"snapDistances":"close","snapDial":true,"afToSnap":false,"exposurePreview":false,"future":1}}"#,
        )
        .unwrap();
        assert_eq!(settings.start, Some(StartMode::Last));
        assert_eq!(settings.unit, Some(DistanceUnit::Feet));
        assert_eq!(settings.switch(SettingSwitch::UncroppedRaw), Some(true));
        assert_eq!(settings.switch(SettingSwitch::ShowText), Some(false));
        assert_eq!(settings.switch(SettingSwitch::FollowFilm), Some(true));
        assert_eq!(settings.switch(SettingSwitch::BatteryPercent), None);
        assert_eq!(settings.snap, Some(SnapDistances::Close));
        assert_eq!(settings.switch(SettingSwitch::AfToSnap), Some(false));
        assert_eq!(settings.switch(SettingSwitch::SnapDial), Some(true));
        assert_eq!(settings.switch(SettingSwitch::LowLightAf), None);
        assert_eq!(settings.switch(SettingSwitch::ExposurePreview), Some(false));
        let snap = SettingChange::Snap(SnapDistances::Native);
        assert_eq!(snap.body(), json!({"snapDistances": "native"}));
        assert_eq!(settings.with(snap).snap, Some(SnapDistances::Native));
        let change = SettingChange::Switch(SettingSwitch::BatteryPercent, true);
        assert_eq!(change.body(), json!({"batteryPercent": true}));
        assert_eq!(
            settings.with(change).switch(SettingSwitch::BatteryPercent),
            Some(true)
        );
    }
}

#[cfg(test)]
mod queue_tests {
    use super::*;
    use SettingChange::{Start, Switch};
    use SettingSwitch::{CustomPicture, ShowText};

    #[test]
    fn active_and_pending_fields_overlay_only_the_confirmed_values() {
        let state = parse_camera_settings(
            br#"{"settings":{"showText":false,"customPicture":false,"start":"off"}}"#,
        )
        .unwrap();
        let mut q = PendingSettings::default();
        let active = Switch(ShowText, true);
        q.push(Start(StartMode::Last));
        q.push(Switch(CustomPicture, true));
        q.push(Start(StartMode::On));
        q.push(Switch(ShowText, false));
        let visible = q.visible(state.clone(), Some(active));
        assert_eq!(visible.start, Some(StartMode::On));
        assert_eq!(visible.switch(ShowText), Some(false));
        assert_eq!(visible.switch(CustomPicture), Some(true));
        let mut refused = q.clone();
        let applied = state.with(active);
        for queue in [&mut q, &mut refused] {
            assert_eq!(queue.take_next(&state), Some(Start(StartMode::On)));
            assert_eq!(queue.take_next(&state), Some(Switch(CustomPicture, true)));
        }
        assert_eq!(q.take_next(&applied), Some(Switch(ShowText, false)));
        assert_eq!(refused.take_next(&state), None);
        q.push(Switch(ShowText, true));
        assert_eq!(q.take_next(&CameraSettings::default()), None);
    }
}
