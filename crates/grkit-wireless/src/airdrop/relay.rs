//! What makes TCP fast on this link. An Apple device is on the channel for a
//! part of each second only, and many frames get lost. The host takes each loss
//! for a crowded network and slows down until almost nothing goes.
//!
//! So the link stands between the two ends. It takes the data of the host at
//! once and answers for the device. Then it brings the data to the device
//! itself: it sends again only what the device misses, and as much at a time as
//! the device answers. The data of the device goes to the host as it comes.

use super::tcp::{self, after, Header, ACK, FIN, RST, SYN};
use owly_awdl::{Ipv6Packet, MacAddr, Time};
use std::collections::VecDeque;

/// The bytes that wait here. The host fills this while the device is away.
const ROOM: u32 = 512 * 1024;
/// The packets on their way: the fewest look whether the device is there after
/// a timeout, `RESUME` starts a new slot without wasting an RTT on two packets,
/// and more than `MOST` only wait in the chip and get lost when the device
/// leaves.
const FEWEST: usize = 2;
const RESUME: usize = 8;
const MOST: usize = 64;
/// Enough queued segments for the rate tuner to measure real throughput.
#[cfg(any(target_os = "linux", test))]
const BUSY: usize = 16;
/// A device that is there answers within this time, in microseconds.
const ANSWER: u64 = 30_000;
/// No device answers faster: an answer that does is for an earlier packet.
const FASTEST: u64 = 2_000;
/// A packet is lost when the device has one that went this much later, or
/// `REORDER` packets later in the same burst.
const ORDER: u64 = 3_000;
const REORDER: u64 = 3;
/// Apple devices spend less time on the channel after two seconds without data.
const SILENCE: u64 = 500_000;
/// The device can forget what it had after a gap.
const FORGOTTEN: u64 = 2_000_000;
/// A device that gives no answer for this long is gone.
const GONE: u64 = 60_000_000;
const CONNECTIONS: usize = 32;
/// The number of the small packets. The host ignores the answers.
const ECHO: u16 = 0x4752;

#[derive(Clone, Copy, PartialEq)]
enum State {
    Waits,
    Sent {
        at: Time,
        seq: u64,
    },
    /// The device has it, after a gap.
    Held,
}
struct Segment {
    end: u32,
    packet: Ipv6Packet,
    state: State,
    /// It went before.
    again: bool,
}

struct Connection {
    device: MacAddr,
    /// The port of the host, then the one of the device.
    ports: [u16; 2],
    segments: VecDeque<Segment>,
    /// The data of the host up to here is here or at the device.
    taken: u32,
    /// The data up to here went to the device.
    went: u32,
    /// The device takes data up to here.
    edge: u32,
    /// The answer of the device to the SYN came.
    ready: bool,
    /// The units of the windows of the host and of the device.
    scales: [u8; 2],
    /// The last packet of the host, which an answer turns around, and the
    /// number after the data that the host has.
    last: Ipv6Packet,
    has: u32,
    /// The host needs an answer, and the end of the window it knows.
    answer: bool,
    shown: u32,
    /// The packets that can be on their way.
    limit: usize,
    /// `limit` before the device was away.
    before: usize,
    /// Whether the device was on the channel on the previous poll.
    present: bool,
    /// Monotonic transmit order for fast loss detection within one burst.
    tx_seq: u64,
    /// The last time that the device answered data, and that anything went.
    moved: Time,
    active: Time,
    open: bool,
}

#[derive(Default)]
pub struct Relay {
    connections: VecDeque<Connection>,
    sent: u32,
    again: u32,
    longest: u64,
    arrived: u64,
}
impl Relay {
    /// A packet of the host: what goes to the device at once.
    pub fn host_sent(&mut self, now: Time, mut packet: Ipv6Packet) -> Option<Ipv6Packet> {
        let Some(header) = Header::read(&packet) else {
            return Some(packet);
        };
        let known = |one: &Connection| one.device == packet.dst && one.ports == header.ports;
        let index = self.connections.iter().position(known);
        if header.flags & (SYN | ACK) == SYN {
            // The host sends it again while it waits.
            if index.is_some_and(|index| self.connections[index].went == header.end) {
                return None;
            }
            index.map(|index| self.connections.remove(index));
            tcp::drop_options(&mut packet);
            tcp::seal(&mut packet);
            if self.connections.len() == CONNECTIONS {
                self.connections.pop_front();
            }
            self.connections
                .push_back(Connection::new(now, &header, packet));
            return None;
        }
        let Some(index) = index else {
            return Some(packet);
        };
        let one = &mut self.connections[index];
        if header.flags & RST != 0 {
            tcp::set_start(&mut packet, one.reached());
            tcp::seal(&mut packet);
            self.connections.remove(index);
            return Some(packet);
        }
        one.has = header.answer;
        if header.start == header.end {
            tcp::set_start(&mut packet, one.went);
            tcp::seal(&mut packet);
            one.last.clone_from(&packet);
            return Some(packet);
        }
        one.answer = true;
        // The host sends again what got lost on the way here.
        if header.start == one.taken && one.open {
            one.taken = header.end;
            one.open = header.flags & FIN == 0;
            one.last.clone_from(&packet);
            if one.segments.is_empty() {
                one.moved = now;
            }
            one.segments.push_back(Segment {
                end: header.end,
                packet,
                state: State::Waits,
                again: false,
            });
        }
        None
    }

    /// A packet of a device: what the host gets.
    pub fn device_sent(&mut self, now: Time, mut packet: Ipv6Packet) -> Option<Ipv6Packet> {
        let Some(header) = Header::read(&packet) else {
            return Some(packet);
        };
        let [from, to] = header.ports;
        let known = |one: &Connection| one.device == packet.src && one.ports == [to, from];
        let Some(index) = self.connections.iter().position(known) else {
            return Some(packet);
        };
        let one = &mut self.connections[index];
        one.active = now;
        let mut window = None;
        if header.flags & ACK != 0 && !after(header.answer, one.went) {
            if header.flags & SYN != 0 {
                one.ready = true;
                match header.scale {
                    Some(scale) => one.scales[1] = scale,
                    None => one.scales = [0; 2],
                }
                one.edge = header.answer.wrapping_add(header.window.into());
                one.has = header.end;
            } else {
                let size = u32::from(header.window) << one.scales[1];
                let edge = header.answer.wrapping_add(size);
                if after(edge, one.edge) {
                    one.edge = edge;
                }
                window = Some(one.window());
            }
            let (pause, arrived) = one.answered(now, &header);
            self.arrived += arrived;
            self.longest = self.longest.max(pause);
        }
        if header.flags & RST != 0 {
            tcp::set_answer(&mut packet, one.taken, None);
            tcp::seal(&mut packet);
            self.connections.remove(index);
            return Some(packet);
        }
        // An answer to data is for the link only.
        if header.start == header.end {
            return None;
        }
        tcp::set_answer(&mut packet, one.taken, window);
        tcp::drop_options(&mut packet);
        tcp::seal(&mut packet);
        Some(packet)
    }

    /// The answers that the host needs now.
    pub fn for_host(&mut self) -> Vec<Ipv6Packet> {
        let due = self.connections.iter_mut().filter_map(Connection::reply);
        due.collect()
    }

    /// What goes to the devices now. `there` tells whether a device is on the
    /// channel now.
    pub fn for_devices(
        &mut self,
        now: Time,
        own: MacAddr,
        there: impl Fn(MacAddr) -> bool,
    ) -> Vec<Ipv6Packet> {
        let mut due = Vec::new();
        for one in &mut self.connections {
            if !there(one.device) {
                one.present = false;
                continue;
            }
            if now.since(one.moved) > GONE && !one.segments.is_empty() {
                continue;
            }
            let count = due.len();
            self.again += one.send(now, &mut due);
            self.sent += (due.len() - count) as u32;
            if due.len() > count {
                one.active = now;
            } else if one.open && one.segments.is_empty() && now.since(one.active) >= SILENCE {
                one.active = now;
                due.push(Ipv6Packet::echo_request(own, one.device, ECHO, 0, &[]));
            }
        }
        due
    }

    /// The devices that data waits for.
    #[cfg(target_os = "linux")]
    pub fn waits_for(&self) -> impl Iterator<Item = MacAddr> + '_ {
        let waits = self
            .connections
            .iter()
            .filter(|one| !one.segments.is_empty());
        waits.map(|one| one.device)
    }

    /// The bytes of the packets that arrived at the devices.
    #[cfg(any(target_os = "linux", test))]
    pub fn arrived(&self) -> u64 {
        self.arrived
    }
    /// The device that much data waits for.
    #[cfg(any(target_os = "linux", test))]
    pub fn busy_with(&self) -> Option<MacAddr> {
        let much = |one: &&Connection| one.segments.len() >= BUSY;
        self.connections.iter().find(much).map(|one| one.device)
    }

    pub fn report(&self) -> String {
        let longest = self.longest as f32 / 1e6;
        format!(
            "{} packets, {} again, longest pause {longest:.1} s",
            self.sent, self.again
        )
    }
}

impl Connection {
    fn new(now: Time, header: &Header, packet: Ipv6Packet) -> Self {
        let first = Segment {
            end: header.end,
            packet: packet.clone(),
            state: State::Waits,
            again: false,
        };
        Self {
            device: packet.dst,
            ports: header.ports,
            segments: VecDeque::from([first]),
            taken: header.end,
            went: header.end,
            edge: header.end,
            ready: false,
            scales: [header.scale.unwrap_or(0), 0],
            last: packet,
            has: 0,
            answer: false,
            shown: header.end,
            limit: FEWEST,
            before: MOST / 2,
            present: false,
            tx_seq: 0,
            moved: now,
            active: now,
            open: true,
        }
    }
    /// The number that the device waits for.
    fn reached(&self) -> u32 {
        let first = self.segments.front();
        first.map_or(self.taken, |first| {
            Header::read(&first.packet).map_or(self.taken, |header| header.start)
        })
    }
    /// The window that the host gets, in its units.
    fn window(&self) -> u16 {
        let room = ROOM.saturating_sub(self.taken.wrapping_sub(self.reached()));
        u16::try_from(room >> self.scales[1]).unwrap_or(u16::MAX)
    }
    fn reply(&mut self) -> Option<Ipv6Packet> {
        let window = self.window();
        let end = self.taken.wrapping_add(u32::from(window) << self.scales[1]);
        let grew = after(end, self.shown.wrapping_add(ROOM / 8));
        if !self.ready || !(self.answer || grew) {
            return None;
        }
        self.answer = false;
        self.shown = end;
        Some(tcp::answer_to(&self.last, self.has, self.taken, window))
    }

    /// The device answers: the time since its last one, and the bytes that it
    /// has now and did not have before. Those after a gap count at once: they
    /// tell of the rate that brought them, not of the one that fills the gap.
    fn answered(&mut self, now: Time, header: &Header) -> (u64, u64) {
        let (mut count, mut newest_at, mut newest_seq) = (0, None, None);
        let mut arrived = 0;
        let mut has = |segment: &Segment| {
            count += 1;
            arrived += segment.packet.data.len() as u64;
            if let State::Sent { at, seq } = segment.state {
                if !segment.again || now.since(at) >= FASTEST {
                    newest_at = newest_at.max(Some(at));
                    newest_seq = newest_seq.max(Some(seq));
                }
            }
        };
        while let Some(first) = self.segments.front() {
            if after(first.end, header.answer) {
                break;
            }
            if first.state != State::Held {
                has(first);
            }
            self.segments.pop_front();
        }
        for segment in &mut self.segments {
            let inside =
                |(start, end): &(u32, u32)| after(segment.end, *start) && !after(segment.end, *end);
            if segment.state != State::Held && header.held.iter().any(inside) {
                has(segment);
                segment.state = State::Held;
            }
        }
        if count == 0 {
            return (0, 0);
        }
        // The device is back: go on as before it left.
        self.limit = (self.limit + count).max(self.before).min(MOST);
        self.before = 0;
        if newest_at.is_some() || newest_seq.is_some() {
            for segment in &mut self.segments {
                if let State::Sent { at, seq } = segment.state {
                    let late = newest_at.is_some_and(|newest| newest.since(at) > ORDER);
                    let reordered =
                        newest_seq.is_some_and(|newest| newest.saturating_sub(seq) >= REORDER);
                    if late || reordered {
                        segment.state = State::Waits;
                        segment.again = true;
                    }
                }
            }
        }
        let pause = now.since(self.moved);
        self.moved = now;
        (pause, arrived)
    }

    /// Add what can go to `due`: how many of these went before.
    fn send(&mut self, now: Time, due: &mut Vec<Ipv6Packet>) -> u32 {
        let on_way = |segment: &&Segment| matches!(segment.state, State::Sent { .. });
        let last = self.segments.iter().filter(on_way);
        let last = last.fold(None, |last, segment| match segment.state {
            State::Sent { at, .. } => last.max(Some(at)),
            _ => last,
        });
        let returned = !self.present;
        self.present = true;
        if returned {
            // A scheduled channel visit ended, not congestion: keep the full
            // window to restore on the first ACK, and start with a small burst
            // rather than spending an RTT probing with two packets.
            if last.is_some_and(|last| now.since(last.max(self.moved)) >= ANSWER) {
                self.before = self.before.max(self.limit);
                self.limit = if self.ready && now.since(self.moved) < FORGOTTEN {
                    RESUME.min(self.before.max(FEWEST))
                } else {
                    FEWEST
                };
                for segment in &mut self.segments {
                    if matches!(segment.state, State::Sent { .. }) {
                        segment.state = State::Waits;
                        segment.again = true;
                    }
                }
            }
        } else if last.is_some_and(|last| now.since(last.max(self.moved)) >= ANSWER) {
            self.before = (self.before.max(self.limit) / 2).max(FEWEST);
            self.limit = FEWEST;
            for segment in &mut self.segments {
                if matches!(segment.state, State::Sent { .. }) {
                    segment.state = State::Waits;
                    segment.again = true;
                }
            }
        }
        if now.since(self.moved) >= FORGOTTEN {
            let held = self.segments.iter_mut();
            held.filter(|segment| segment.state == State::Held)
                .for_each(|segment| segment.state = State::Waits);
        }
        let mut free = self.limit;
        free = free.saturating_sub(self.segments.iter().filter(on_way).count());
        let mut again = 0;
        for segment in &mut self.segments {
            if free == 0 || !segment.again && self.ready && after(segment.end, self.edge) {
                break;
            }
            if segment.state == State::Waits {
                self.tx_seq = self.tx_seq.wrapping_add(1);
                segment.state = State::Sent {
                    at: now,
                    seq: self.tx_seq,
                };
                again += u32::from(segment.again);
                if after(segment.end, self.went) {
                    self.went = segment.end;
                }
                due.push(segment.packet.clone());
                free -= 1;
            }
        }
        again
    }
}

#[cfg(test)]
mod tests {
    use super::{
        tcp::tests::{body, is_whole, packet},
        *,
    };

    const CAMERA: MacAddr = MacAddr([2, 0, 0, 0, 0, 1]);
    const MAC: MacAddr = MacAddr([2, 0, 0, 0, 0, 2]);
    const SCALE: [u8; 4] = [1, 3, 3, 4];

    fn host(numbers: [u32; 2], flags: u8, body: &[u8]) -> Ipv6Packet {
        let options = if flags == SYN { &SCALE[..] } else { &[] };
        packet([CAMERA, MAC], [9, 8770], numbers, flags, options, body)
    }
    fn mac(numbers: [u32; 2], flags: u8, options: &[u8], body: &[u8]) -> Ipv6Packet {
        packet([MAC, CAMERA], [8770, 9], numbers, flags, options, body)
    }
    /// A connection whose numbers start again at 0 soon.
    const START: u32 = u32::MAX - 20_000;
    fn connected() -> Relay {
        let mut relay = Relay::default();
        assert_eq!(relay.host_sent(Time(1), host([START, 0], SYN, &[])), None);
        assert!(relay.for_devices(Time(1), CAMERA, |_| false).is_empty());
        assert_eq!(relay.for_devices(Time(1), CAMERA, |_| true).len(), 1);
        let answer = mac([99, START + 1], SYN | ACK, &SCALE, &[]);
        assert!(relay.device_sent(Time(2), answer).is_some());
        assert!(relay
            .host_sent(Time(3), host([START + 1, 100], ACK, &[]))
            .is_some());
        relay
    }

    /// The device is away for two thirds of the time, and one frame in seven
    /// gets lost.
    #[test]
    fn the_data_arrives_whole_and_soon() {
        let mut relay = connected();
        let data: Vec<u8> = (0..2_000_000u32).map(|n| (n / 7) as u8).collect();
        let first = START.wrapping_add(1);
        let (mut offered, mut window) = (0, 60_000);
        let mut got: Vec<Option<Vec<u8>>> = vec![None; data.len().div_ceil(1000)];
        let (mut whole, mut frames) = (0, 0u32);
        let mut now = Time(10_000);
        while whole < got.len() && now < Time(20_000_000) {
            while offered < data.len().min(window) {
                let part = &data[offered..data.len().min(offered + 1000)];
                let number = first.wrapping_add(offered as u32);
                assert_eq!(relay.host_sent(now, host([number, 100], ACK, part)), None);
                offered += part.len();
            }
            for answer in relay.for_host() {
                assert!(is_whole(&answer));
                let header = Header::read(&answer).unwrap();
                let taken = header.answer.wrapping_sub(first) as usize;
                assert_eq!((header.start, taken), (100, offered));
                window = taken + (usize::from(header.window) << 4);
            }
            let there = now.0 % 1_000_000 < 330_000;
            let sent = relay.for_devices(now, CAMERA, |_| there);
            now = now.plus(FASTEST + 1_000);
            for packet in sent {
                frames += 1;
                let header = Header::read(&packet).unwrap();
                if frames.is_multiple_of(7) || header.start == header.end {
                    continue;
                }
                let index = header.start.wrapping_sub(first) as usize / 1000;
                got[index] = Some(body(&packet).to_vec());
                whole += got[whole..]
                    .iter()
                    .take_while(|part| part.is_some())
                    .count();
                let number = |index: usize| first.wrapping_add(index as u32 * 1000);
                let mut held = vec![1, 1, 5, 10];
                held.extend(number(index).to_be_bytes());
                held.extend(number(index + 1).to_be_bytes());
                let options = if index >= whole { &held[..] } else { &[] };
                let answer = mac([100, number(whole)], ACK, options, &[]);
                assert_eq!(relay.device_sent(now, answer), None);
            }
        }
        assert!(got.into_iter().flatten().flatten().eq(data));
        assert!(now < Time(5_000_000), "{now:?} {}", relay.report());
        assert!(frames < 2_600, "{frames}");
    }

    #[test]
    fn data_of_the_device_goes_through() {
        let mut relay = connected();
        assert_eq!(
            relay.host_sent(Time(4), host([START + 1, 100], ACK, b"ask")),
            None
        );
        // The device has not seen the question yet.
        let answer = mac([100, START + 1], ACK, &[], b"yes");
        let answer = relay.device_sent(Time(5), answer).unwrap();
        assert!(is_whole(&answer));
        assert_eq!(body(&answer), b"yes");
        assert_eq!(Header::read(&answer).unwrap().answer, START + 4);
    }

    #[test]
    fn a_quiet_connection_gets_small_packets_until_its_end() {
        let mut relay = connected();
        let later = Time(10 + SILENCE);
        let due = relay.for_devices(later, CAMERA, |_| true);
        assert_eq!(due.len(), 1);
        assert!(Header::read(&due[0]).is_none());
        assert!(relay.for_devices(later, CAMERA, |_| true).is_empty());

        let end = mac([100, START + 1], RST | ACK, &[], &[]);
        assert!(relay.device_sent(later, end).is_some());
        let later = later.plus(SILENCE);
        assert!(relay.for_devices(later, CAMERA, |_| true).is_empty());
    }

    #[test]
    fn a_loss_in_the_same_burst_retransmits_on_sack_without_waiting() {
        let mut relay = connected();
        let before = relay.arrived();
        let first = START.wrapping_add(1);
        for index in 0..8u32 {
            let number = first.wrapping_add(index * 1000);
            assert_eq!(
                relay.host_sent(Time(10), host([number, 100], ACK, &[index as u8; 1000])),
                None
            );
        }
        // Ramp the window so all packets can leave in one burst with the same timestamp.
        relay.connections[0].limit = 16;
        let sent = relay.for_devices(Time(10), CAMERA, |_| true);
        assert_eq!(sent.len(), 8);

        // Packet 0 is lost; packets 1..=3 arrive and are SACKed right away.
        let mut sack = vec![1, 1, 5, 10];
        sack.extend(first.wrapping_add(1000).to_be_bytes());
        sack.extend(first.wrapping_add(4000).to_be_bytes());
        let answer = mac([100, first], ACK, &sack, &[]);
        assert_eq!(relay.device_sent(Time(11), answer), None);

        // The three packets count now, not when packet 0 fills the gap.
        let packet = sent[1].data.len() as u64;
        assert_eq!(relay.arrived() - before, 3 * packet);

        // Packet 0 is resent immediately even though the burst shared one timestamp.
        let resent = relay.for_devices(Time(11), CAMERA, |_| true);
        assert_eq!(resent.len(), 1);
        assert_eq!(Header::read(&resent[0]).unwrap().start, first);
        let answer = mac([100, first.wrapping_add(4000)], ACK, &[], &[]);
        assert_eq!(relay.device_sent(Time(4_000), answer), None);
        assert_eq!(relay.arrived() - before, 4 * packet);
    }

    #[test]
    fn leaving_and_returning_keeps_the_window_instead_of_halving_it() {
        let mut relay = connected();
        let first = START.wrapping_add(1);
        for index in 0..40u32 {
            let number = first.wrapping_add(index * 1000);
            assert_eq!(
                relay.host_sent(Time(10), host([number, 100], ACK, &[7; 1000])),
                None
            );
        }
        relay.connections[0].limit = 40;
        let sent = relay.for_devices(Time(10), CAMERA, |_| true);
        assert_eq!(sent.len(), 40);

        // Device leaves the channel for 200 ms.
        assert!(relay
            .for_devices(Time(20_000), CAMERA, |_| false)
            .is_empty());

        // Device returns: probes with RESUME packets and restores full window on first ACK.
        let probe = relay.for_devices(Time(220_000), CAMERA, |_| true);
        assert_eq!(probe.len(), RESUME);
        let ack = mac([100, first.wrapping_add(1000)], ACK, &[], &[]);
        assert_eq!(relay.device_sent(Time(223_000), ack), None);
        assert_eq!(relay.connections[0].limit, 40);
    }

    #[test]
    fn tuner_sees_busy_before_the_full_window_fills() {
        let mut relay = connected();
        let first = START.wrapping_add(1);
        for index in 0..(BUSY as u32 - 1) {
            let number = first.wrapping_add(index * 1000);
            relay.host_sent(Time(10), host([number, 100], ACK, &[1; 1000]));
        }
        assert_eq!(relay.busy_with(), None);
        let number = first.wrapping_add((BUSY as u32 - 1) * 1000);
        relay.host_sent(Time(10), host([number, 100], ACK, &[1; 1000]));
        assert_eq!(relay.busy_with(), Some(MAC));
    }
}
