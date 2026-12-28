//! The rate of the radio. The chip takes the frames that get lost while a
//! device is on another channel for a bad signal, and goes slower and slower.
//! So the link tries fixed rates too, and keeps the one that brings the most
//! data to the device.

use owly_awdl::Time;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Rate {
    /// The chip selects it.
    Auto,
    /// In Mbit/s.
    Legacy(u8),
    /// The number of a rate of 802.11n.
    Ht(u8),
}
/// The rates, what the log calls them, and whether they need 802.11n HT support
/// on the link.
const RATES: [(Rate, &str, bool); 7] = [
    (Rate::Auto, "auto", false),
    (Rate::Legacy(54), "54", false),
    (Rate::Ht(4), "ht4", true),
    (Rate::Ht(6), "ht6", true),
    (Rate::Ht(7), "ht7", true),
    (Rate::Legacy(36), "36", false),
    (Rate::Legacy(24), "24", false),
];
/// Index of `54` and `ht4`: if `ht4` delivers nothing, skip higher HT rates;
/// if `54` already runs cleanly above `FAST_54`, skip slower legacy rates (`36`
/// and `24`) during initial exploration.
const RATE_54: usize = 1;
const HT_PROBE: usize = 2;
const FAST_54: f32 = 1500.0;
/// How long a device answers in one trial, in microseconds: the shorter time is
/// enough when it leaves then.
const SHORT: u64 = 80_000;
const LONG: u64 = 180_000;
/// A device that left the channel and gave no answer for `AWAY` was away, which
/// says nothing about the rate. While it is on the channel, its answers can come
/// together after a longer time, and count up to `LATE`. `BAD` exceeds one full 16-slot AWDL period (~1.05 s) so an
/// off-channel gap never falsely drops a rate when no working rate is known yet.
const AWAY: u64 = 40_000;
const LATE: u64 = 150_000;
const BAD: u64 = 1_200_000;
/// When a working rate is already known, probe an unproven candidate right
/// after a confirmed ACK for `PROBE_FAIL` µs. One miss returns immediately to
/// the working rate (in case the peer just hopped away); `PROBE_MISSES` misses
/// confirm the rate does not work without stalling for a full AWDL period.
const PROBE_FAIL: u64 = 100_000;
const PROBE_MISSES: u8 = 2;
/// How recently the working rate must have seen an ACK before switching to a
/// speculative probe.
const FRESH_ACK: u64 = 15_000;
/// One trial of so many looks at another rate again, and one of so many of
/// these at a rate that brought nothing.
const AGAIN: u32 = 16;
const BAD_AGAIN: u32 = 6;

#[derive(Default)]
pub struct Tuner {
    rate: usize,
    /// The bytes per millisecond of each rate, and its last trial.
    found: [Option<(f32, u32)>; RATES.len()],
    /// Consecutive zero-byte short probes per rate.
    misses: [u8; RATES.len()],
    /// A candidate waiting to be probed once the current working rate confirms
    /// the peer is on-channel.
    pending_probe: Option<usize>,
    trials: u32,
    trial: Option<Trial>,
}
struct Trial {
    bytes: u64,
    /// The time in which the device answered (excluding off-channel tails).
    time: u64,
    /// When the trial started.
    started: Time,
    /// The last answer, and the bytes at that time.
    answer: Time,
    arrived: u64,
    /// The device left the channel after the last answer.
    left: bool,
    /// True when probing an unproven rate while a working fallback exists.
    speculative: bool,
}
impl Trial {
    fn new(now: Time, bytes: u64, speculative: bool) -> Self {
        Self {
            bytes,
            time: 0,
            started: now,
            answer: now,
            arrived: bytes,
            left: false,
            speculative,
        }
    }
}
impl Tuner {
    /// Look at the bytes that arrived until now. `there`: the device should be
    /// on the channel. `busy`: there is enough to send. Gives a new rate for the
    /// chip.
    pub fn look(&mut self, now: Time, bytes: u64, there: bool, busy: bool) -> Option<Rate> {
        if !busy {
            self.trial = None;
            return None;
        }
        let trial = self
            .trial
            .get_or_insert_with(|| Trial::new(now, bytes, false));
        let got_bytes = bytes != trial.arrived;
        if got_bytes {
            let gap = now.since(trial.answer);
            // The first answer after a while tells that the device is back.
            if gap > if trial.left { AWAY } else { LATE } {
                trial.bytes += bytes - trial.arrived;
            } else {
                trial.time += gap;
            }
            (trial.answer, trial.arrived, trial.left) = (now, bytes, false);
        }
        trial.left |= !there;
        // If we were waiting for a confirmed on-channel ACK on our working rate
        // before launching a speculative probe, switch immediately now.
        if let Some(candidate) = self.pending_probe {
            if there && got_bytes && now.since(trial.answer) <= FRESH_ACK {
                self.pending_probe = None;
                self.rate = candidate;
                self.trial = Some(Trial::new(now, bytes, true));
                return Some(RATES[candidate].0);
            }
        }
        // Short bail-out for a speculative probe that gets zero bytes.
        if trial.speculative && bytes == trial.bytes && now.since(trial.started) >= PROBE_FAIL {
            let failed = self.rate;
            self.misses[failed] = self.misses[failed].saturating_add(1);
            self.trial = None;
            if self.misses[failed] >= PROBE_MISSES {
                self.trials += 1;
                self.found[failed] = Some((0.0, self.trials));
                if failed == HT_PROBE {
                    for (index, (_, _, ht)) in RATES.iter().enumerate() {
                        if *ht && self.found[index].is_none() {
                            self.found[index] = Some((0.0, self.trials));
                        }
                    }
                }
            }
            let fallback = self.best_working().unwrap_or(0);
            let next_probe = self.next_untested();
            self.pending_probe = next_probe.filter(|&c| c != fallback);
            let new = fallback != self.rate;
            self.rate = fallback;
            return new.then_some(RATES[fallback].0);
        }
        let bad = now.since(trial.answer) >= BAD;
        if trial.time < if there { LONG } else { SHORT } && !bad {
            return None;
        }
        let speed = if bad || trial.time == 0 {
            0.0
        } else {
            (bytes - trial.bytes) as f32 * 1000.0 / trial.time as f32
        };
        if speed > 0.0 {
            self.misses[self.rate] = 0;
        }
        let fresh = now.since(trial.answer) <= FRESH_ACK;
        self.trial = None;
        self.trials += 1;
        let before = self.found[self.rate].map_or(speed, |(before, _)| before);
        self.found[self.rate] = Some(((before + speed) / 2.0, self.trials));
        if self.rate == HT_PROBE && speed == 0.0 {
            for (index, (_, _, ht)) in RATES.iter().enumerate() {
                if *ht && self.found[index].is_none() {
                    self.found[index] = Some((0.0, self.trials));
                }
            }
        }
        let (rate, speculative) = self.pick_next(there && fresh, bytes, now);
        let new = rate != self.rate;
        self.rate = rate;
        if speculative {
            self.trial = Some(Trial::new(now, bytes, true));
        }
        new.then_some(RATES[rate].0)
    }
    fn best_working(&self) -> Option<usize> {
        self.found
            .iter()
            .enumerate()
            .filter_map(|(i, f)| f.filter(|(s, _)| *s > 0.0).map(|(s, _)| (i, s)))
            .max_by(|(_, a), (_, b)| a.total_cmp(b))
            .map(|(i, _)| i)
    }
    fn next_untested(&self) -> Option<usize> {
        let fast_54 = self.found[RATE_54].is_some_and(|(speed, _)| speed >= FAST_54);
        self.found.iter().enumerate().find_map(|(i, f)| {
            // Skip slower legacy rates (36, 24) while 54 Mbit/s is already fast.
            (f.is_none() && !(fast_54 && i > 4)).then_some(i)
        })
    }
    fn pick_next(&mut self, confirmed_here: bool, _bytes: u64, _now: Time) -> (usize, bool) {
        if let Some(candidate) = self.next_untested() {
            if let Some(working) = self.best_working() {
                if confirmed_here {
                    self.pending_probe = None;
                    return (candidate, true);
                }
                // Wait on the best working rate until an ACK confirms the peer is back.
                self.pending_probe = Some(candidate);
                return (working, false);
            }
            return (candidate, false);
        }
        let found = || {
            self.found
                .iter()
                .enumerate()
                .filter_map(|(i, f)| f.map(|v| (i, v)))
        };
        let next = if self.trials.is_multiple_of(AGAIN) {
            let all = self.trials.is_multiple_of(AGAIN * BAD_AGAIN);
            let good = found().filter(|(_, (speed, _))| all || *speed > 0.0);
            good.min_by_key(|(_, (_, trial))| *trial)
        } else {
            found().max_by(|(_, a), (_, b)| a.0.total_cmp(&b.0))
        };
        (next.map_or(0, |(rate, _)| rate), false)
    }
    /// The bytes per millisecond of the rates that were tried.
    pub fn report(&self) -> String {
        let rates = RATES.iter().zip(&self.found);
        let tried = rates.filter_map(|((_, name, _), found)| Some((name, (*found)?.0)));
        let tried: Vec<_> = tried
            .map(|(name, speed)| format!("{name} {speed:.0}"))
            .collect();
        format!("rates [{}]", tried.join(", "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A device that is there for 300 ms of each second, and takes nothing at
    /// HT rates. The tuner probes `ht4` briefly without stalling a full AWDL
    /// period, skips `ht6`/`ht7` and `36`/`24`, and stays on `54`.
    #[test]
    fn the_rate_that_brings_the_most_stays() {
        let speeds = [300, 2500, 0, 0, 0, 1200, 900];
        let (mut tuner, mut bytes, mut used) = (Tuner::default(), 0, [0; RATES.len()]);
        for step in 0..12_000 {
            let on_air = step % 200 < 60;
            if on_air {
                bytes += speeds[tuner.rate] * 5;
                used[tuner.rate] += 1;
            }
            tuner.look(Time(1 + step * 5_000), bytes, true, true);
        }
        assert!(used[1] > 12_000 * 60 / 200 * 3 / 4, "{used:?}");
        assert!(used[3] <= used[2] && used[4] <= used[2], "{used:?}");
        // 36 and 24 were skipped while 54 stayed fast.
        assert_eq!((used[5], used[6]), (0, 0), "{used:?}");
        assert!((250.0..310.0).contains(&tuner.found[0].unwrap().0));
        assert!((2100.0..2510.0).contains(&tuner.found[1].unwrap().0));
        assert_eq!(tuner.found[2].unwrap().0, 0.0);
        assert_eq!(tuner.found[3].unwrap().0, 0.0);
        assert_eq!(tuner.found[4].unwrap().0, 0.0);
    }

    #[test]
    fn supports_ht_and_picks_fastest_mcs() {
        let speeds = [300, 2200, 2600, 3600, 3100, 1400, 900];
        let (mut tuner, mut bytes, mut used) = (Tuner::default(), 0, [0; RATES.len()]);
        for step in 0..12_000 {
            if step % 200 < 60 {
                bytes += speeds[tuner.rate] * 5;
                used[tuner.rate] += 1;
            }
            tuner.look(Time(1 + step * 5_000), bytes, true, true);
        }
        assert!(used[3] > 12_000 * 60 / 200 * 3 / 4, "{used:?}");
    }

    #[test]
    fn weak_signal_falls_back_to_slower_legacy_rates() {
        let speeds = [300, 500, 0, 0, 0, 1100, 900];
        let (mut tuner, mut bytes, mut used) = (Tuner::default(), 0, [0; RATES.len()]);
        for step in 0..12_000 {
            if step % 200 < 60 {
                bytes += speeds[tuner.rate] * 5;
                used[tuner.rate] += 1;
            }
            tuner.look(Time(1 + step * 5_000), bytes, true, true);
        }
        assert!(used[5] > 12_000 * 60 / 200 * 3 / 4, "{used:?}");
    }

    #[test]
    fn a_dead_ht_probe_bails_quickly_without_stalling_a_full_period() {
        let speeds = [300, 2500, 0, 0, 0, 1200, 900];
        let (mut tuner, mut bytes) = (Tuner::default(), 0u64);
        let mut ht_steps = 0u64;
        for step in 0..1_000 {
            if step % 200 < 60 {
                bytes += speeds[tuner.rate] * 5;
            }
            if tuner.rate == HT_PROBE {
                ht_steps += 1;
            }
            tuner.look(Time(1 + step * 5_000), bytes, true, true);
        }
        // Two 100 ms probes = 40 steps, far below one 1.2 s AWDL stall.
        assert!(ht_steps <= 46, "ht_steps={ht_steps}");
        assert_eq!(tuner.found[HT_PROBE].unwrap().0, 0.0);
        assert_eq!(tuner.rate, RATE_54);
    }

    /// The answers come together each 45 or 60 ms, in the slots that a Mac on a
    /// 5 GHz network gives.
    #[test]
    fn answers_that_come_together_still_find_the_rate() {
        let speeds = [1300, 3300, 0, 0, 0, 2400, 1800];
        for batch in [45, 60] {
            let (mut tuner, mut bytes, mut seen) = (Tuner::default(), 0, 0);
            let (mut used, mut all) = (0, 0);
            for ms in 0..60_000 {
                let there = [8, 9, 11, 12, 13].contains(&(ms / 64 % 16));
                if there {
                    bytes += speeds[tuner.rate];
                    used += u32::from(tuner.rate == RATE_54);
                    all += 1;
                    if ms % batch == 0 {
                        seen = bytes;
                    }
                }
                tuner.look(Time(1 + ms * 1_000), seen, there, true);
            }
            assert!(used > all * 3 / 4, "{batch} ms: {used} of {all}");
        }
    }

    #[test]
    fn a_link_with_nothing_to_send_keeps_its_rate() {
        let mut tuner = Tuner::default();
        for step in 0..1_000 {
            assert_eq!(tuner.look(Time(1 + step * 5_000), 0, true, false), None);
        }
        assert_eq!(tuner.report(), "rates []");
    }
}
