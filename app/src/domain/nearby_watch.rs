//! Cameras nearby, built frame by frame from advertisements, and which one
//! may be offered in the nearby prompt. A camera that is off but keeps
//! Bluetooth on stays listed as off, so the user can wake it; only
//! powered-on cameras are offered in the prompt. Sightings expire, and a
//! camera prompted for or just used is not offered again during its current
//! power-on.

use std::collections::{HashMap, HashSet};

use super::{CameraModel, NearbyCamera, PeripheralId};

/// A sighting with no frame for this long is gone.
pub const STALE_SIGHTING_MS: u64 = 6_000;
/// How often sightings are pruned.
pub const PRUNE_INTERVAL_MS: u64 = 2_000;
/// A camera unseen this long starts a new power-on as far as the prompt goes.
pub const REARM_AFTER_UNSEEN_MS: u64 = 10 * 60_000;
/// Proximity enters at this signal strength and leaves below the next.
const NEAR_RSSI_DBM: i32 = -60;
const FAR_RSSI_DBM: i32 = -70;

/// What one advertisement says about camera power.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdvertisedPower {
    On,
    Standby,
    /// The frame does not say; it is ignored.
    Unknown,
}

/// "On" needs both signals: boot and shutdown each advertise one of them
/// about a second ahead of the other.
pub fn advertised_power(powered_on: Option<bool>, camera_information: bool) -> AdvertisedPower {
    match powered_on {
        Some(false) => AdvertisedPower::Standby,
        Some(true) if camera_information => AdvertisedPower::On,
        _ => AdvertisedPower::Unknown,
    }
}

/// One advertisement frame from a camera.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    pub peripheral_id: PeripheralId,
    pub model: CameraModel,
    pub power: AdvertisedPower,
    /// The Bluetooth name, when this frame carried it.
    pub name: Option<String>,
    pub rssi: Option<i32>,
}

#[derive(Clone, Debug, Default)]
pub struct NearbyWatch {
    sightings: Vec<NearbyCamera>,
    last_seen: HashMap<PeripheralId, u64>,
    suppressed: HashSet<PeripheralId>,
    near: HashMap<PeripheralId, bool>,
    /// The last frame of any power from each camera, for a saved-camera peek.
    heard: HashMap<PeripheralId, (u64, AdvertisedPower)>,
    /// The last standby frame from each camera, for a restart by the phone.
    standby: HashMap<PeripheralId, u64>,
}

impl NearbyWatch {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn sightings(&self) -> &[NearbyCamera] {
        &self.sightings
    }

    /// Apply one frame. Returns whether the sightings changed.
    pub fn frame(&mut self, frame: &Frame, now_ms: u64) -> bool {
        let id = frame.peripheral_id.clone();
        self.heard.insert(id.clone(), (now_ms, frame.power));
        let powered_on = match frame.power {
            // A frame without the power field keeps a known camera listed.
            AdvertisedPower::Unknown => {
                if self.sightings.iter().any(|c| c.peripheral_id == id) {
                    self.last_seen.insert(id, now_ms);
                }
                return false;
            }
            // Standby ends the power-on for the prompt.
            AdvertisedPower::Standby => {
                self.standby.insert(id.clone(), now_ms);
                self.suppressed.remove(&id);
                false
            }
            AdvertisedPower::On => true,
        };
        if self.suppressed.contains(&id)
            && self
                .last_seen
                .get(&id)
                .is_some_and(|seen| now_ms.saturating_sub(*seen) > REARM_AFTER_UNSEEN_MS)
        {
            self.suppressed.remove(&id);
        }
        self.last_seen.insert(id.clone(), now_ms);
        let near = self.near.entry(id.clone()).or_default();
        if let Some(rssi) = frame.rssi {
            if rssi >= NEAR_RSSI_DBM {
                *near = true;
            } else if rssi < FAR_RSSI_DBM {
                *near = false;
            }
        }
        let existing = self.sightings.iter_mut().find(|c| c.peripheral_id == id);
        // Not every frame carries the name; keep the one heard.
        let name = frame
            .name
            .clone()
            .or_else(|| existing.as_ref().and_then(|c| c.name.clone()));
        let next = NearbyCamera {
            peripheral_id: frame.peripheral_id.clone(),
            model: frame.model,
            powered_on,
            name,
            rssi: frame.rssi,
        };
        match existing {
            Some(existing) if *existing == next => return false,
            Some(existing) => *existing = next,
            None => self.sightings.push(next),
        }
        // Powered-on cameras first; otherwise in the order first heard.
        self.sightings.sort_by_key(|c| !c.powered_on);
        true
    }

    /// Drop sightings with no recent frame. Returns whether any left.
    pub fn prune(&mut self, now_ms: u64) -> bool {
        let before = self.sightings.len();
        let last_seen = &self.last_seen;
        self.sightings.retain(|c| {
            last_seen
                .get(&c.peripheral_id)
                .is_some_and(|seen| now_ms.saturating_sub(*seen) < STALE_SIGHTING_MS)
        });
        self.sightings.len() != before
    }

    /// The scan paused: nothing is known to be nearby.
    pub fn clear(&mut self) {
        self.sightings.clear();
    }

    /// Keep these cameras out of the prompt for their current power-on. The
    /// unseen allowance starts now.
    pub fn suppress(&mut self, peripheral_id: &PeripheralId, now_ms: u64) {
        self.last_seen.insert(peripheral_id.clone(), now_ms);
        self.suppressed.insert(peripheral_id.clone());
    }

    /// The camera advertised within `window_ms` before `now_ms`, in any
    /// power state: what it advertised about its power, if anything.
    pub fn heard_since(
        &self,
        peripheral_id: &PeripheralId,
        window_ms: u64,
        now_ms: u64,
    ) -> Option<AdvertisedPower> {
        self.heard
            .get(peripheral_id)
            .filter(|(at, _)| now_ms.saturating_sub(*at) <= window_ms)
            .map(|(_, power)| *power)
    }

    /// The camera advertised standby within `window_ms` before `now_ms`,
    /// whatever its frames said after.
    pub fn standby_since(&self, peripheral_id: &PeripheralId, window_ms: u64, now_ms: u64) -> bool {
        self.standby
            .get(peripheral_id)
            .is_some_and(|at| now_ms.saturating_sub(*at) <= window_ms)
    }

    pub fn may_prompt(&self, peripheral_id: &PeripheralId) -> bool {
        !self.suppressed.contains(peripheral_id)
    }

    /// The powered-on camera to offer: a saved one first; an unknown one
    /// must be near and the only candidate.
    pub fn candidate(&self, remembered_id: Option<&PeripheralId>) -> Option<NearbyCamera> {
        let eligible: Vec<&NearbyCamera> = self
            .sightings
            .iter()
            .filter(|c| c.powered_on && self.may_prompt(&c.peripheral_id))
            .collect();
        if let Some(saved) = remembered_id
            && let Some(camera) = eligible.iter().find(|c| c.peripheral_id == *saved)
        {
            return Some((*camera).clone());
        }
        let mut near = eligible
            .into_iter()
            .filter(|c| self.near.get(&c.peripheral_id).copied().unwrap_or(false));
        let first = near.next()?;
        near.next().is_none().then(|| first.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(id: &str) -> PeripheralId {
        PeripheralId::new(id)
    }

    fn frame(peripheral: &str, power: AdvertisedPower, rssi: i32) -> Frame {
        Frame {
            peripheral_id: id(peripheral),
            model: CameraModel::Gr3,
            power,
            name: None,
            rssi: Some(rssi),
        }
    }

    #[test]
    fn power_needs_both_signals() {
        assert_eq!(advertised_power(Some(true), true), AdvertisedPower::On);
        assert_eq!(
            advertised_power(Some(true), false),
            AdvertisedPower::Unknown
        );
        assert_eq!(advertised_power(None, true), AdvertisedPower::Unknown);
        assert_eq!(
            advertised_power(Some(false), true),
            AdvertisedPower::Standby
        );
    }

    #[test]
    fn sightings_expire_and_standby_cameras_stay_listed_as_off() {
        let mut watch = NearbyWatch::new();
        assert!(watch.frame(&frame("a", AdvertisedPower::On, -40), 0));
        assert!(!watch.frame(&frame("a", AdvertisedPower::Unknown, -40), 1_000));
        assert!(!watch.prune(6_000));
        assert!(watch.prune(7_000));
        assert!(watch.sightings().is_empty());
        // Off with Bluetooth on: listed as off, after the powered-on ones.
        assert!(watch.frame(&frame("b", AdvertisedPower::Standby, -40), 8_000));
        assert!(watch.frame(&frame("a", AdvertisedPower::On, -40), 8_000));
        let listed: Vec<_> = watch
            .sightings()
            .iter()
            .map(|c| (c.peripheral_id.as_str(), c.powered_on))
            .collect();
        assert_eq!(listed, [("A", true), ("B", false)]);
        assert!(watch.frame(&frame("a", AdvertisedPower::Standby, -40), 8_100));
        assert!(!watch.sightings()[0].powered_on);
        assert!(watch.candidate(None).is_none());
    }

    #[test]
    fn a_peek_hears_every_power_state() {
        let mut watch = NearbyWatch::new();
        watch.frame(&frame("a", AdvertisedPower::Standby, -80), 1_000);
        assert_eq!(
            watch.heard_since(&id("A"), 3_000, 3_000),
            Some(AdvertisedPower::Standby)
        );
        assert_eq!(watch.heard_since(&id("a"), 3_000, 4_001), None);
        watch.frame(&frame("a", AdvertisedPower::Unknown, -80), 5_000);
        assert_eq!(
            watch.heard_since(&id("a"), 3_000, 5_000),
            Some(AdvertisedPower::Unknown)
        );
        assert_eq!(watch.heard_since(&id("b"), 3_000, 5_000), None);
    }

    #[test]
    fn only_a_standby_frame_is_standby() {
        let mut watch = NearbyWatch::new();
        // A camera that stayed on after a power-off request.
        watch.frame(&frame("a", AdvertisedPower::On, -40), 1_000);
        assert!(!watch.standby_since(&id("a"), 3_000, 2_000));
        // A frame without the power field after the standby one keeps it.
        watch.frame(&frame("a", AdvertisedPower::Standby, -40), 2_000);
        watch.frame(&frame("a", AdvertisedPower::Unknown, -40), 2_500);
        assert!(watch.standby_since(&id("a"), 3_000, 3_000));
        assert!(!watch.standby_since(&id("a"), 3_000, 5_001));
    }

    #[test]
    fn suppression_lasts_for_the_power_on() {
        let mut watch = NearbyWatch::new();
        watch.frame(&frame("a", AdvertisedPower::On, -40), 0);
        watch.suppress(&id("A"), 0);
        assert!(watch.candidate(None).is_none());
        // Still on, seen within ten minutes: still suppressed.
        watch.frame(&frame("a", AdvertisedPower::On, -40), 60_000);
        assert!(watch.candidate(None).is_none());
        // Unseen for more than ten minutes: a new power-on.
        watch.frame(
            &frame("a", AdvertisedPower::On, -40),
            60_000 + REARM_AFTER_UNSEEN_MS + 1,
        );
        assert!(watch.candidate(None).is_some());
        // A standby frame ends the power-on at once.
        watch.suppress(&id("a"), 0);
        watch.frame(&frame("a", AdvertisedPower::Standby, -40), 1);
        watch.frame(&frame("a", AdvertisedPower::On, -40), 2);
        assert!(watch.candidate(None).is_some());
    }

    #[test]
    fn saved_cameras_win_and_unknown_ones_must_be_near_and_unique() {
        let mut watch = NearbyWatch::new();
        watch.frame(&frame("one", AdvertisedPower::On, -40), 0);
        watch.frame(&frame("two", AdvertisedPower::On, -50), 0);
        assert!(watch.candidate(None).is_none());
        assert_eq!(
            watch.candidate(Some(&id("TWO"))).unwrap().peripheral_id,
            id("two")
        );
        let mut watch = NearbyWatch::new();
        for (rssi, expected) in [(-65, false), (-60, true), (-65, true), (-71, false)] {
            watch.frame(&frame("one", AdvertisedPower::On, rssi), 0);
            assert_eq!(watch.candidate(None).is_some(), expected);
        }
    }
}
