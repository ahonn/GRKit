//! The link to the Apple devices near the camera: AWDL. A thread runs its
//! node between the radio and the IPv6 interface of the camera.

use super::{
    radio::{self, Radio},
    relay::Relay,
    sys::check,
    tune::Tuner,
    tunnel::Tunnel,
};
use anyhow::{ensure, Result};
use owly_awdl::{
    Action, Channel, Config, Frame, Input, Ipv6Packet, MacAddr, Node, Presence, RadioConstraints,
    Time, UNICAST_QUEUE,
};
use std::{
    collections::{HashMap, VecDeque},
    io,
    os::fd::AsRawFd,
    sync::{
        atomic::{AtomicBool, Ordering::SeqCst},
        Arc, Mutex, PoisonError,
    },
    thread::JoinHandle,
    time::Instant,
};

/// How long a data frame can wait while the queue of the interface is full, and
/// when the next try is.
const HOLD: u64 = 2_000_000;
const RETRY: u64 = 200;
/// The longest wait of the thread: it then looks for its end.
const LOOK: u64 = 200_000;
/// How often the relay looks for lost packets while a device is there, and how
/// long before the device leaves it stops.
const PACE: u64 = 1_000;
const LEAVES: u64 = 3_000;
/// How often a device that has to stay awake gets an echo request while it is
/// on the channel, and the identifier of these. An iPhone without data for 1.5 s
/// is there less, and then nearly none of its frames reach the camera.
const ECHO: u64 = 20_000;
/// The relay has its own.
const ECHO_ID: u16 = 0x4753;
/// How often the log takes what the devices say about themselves.
const NOTE: u64 = 1_000_000;
/// The most frames of one socket before the thread looks at the others.
const BURST: usize = 64;

#[derive(Default)]
struct Shared {
    end: AtomicBool,
    peers: Mutex<Vec<MacAddr>>,
    awake: Mutex<Option<MacAddr>>,
    report: Mutex<String>,
}
pub struct Link {
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
    index: u32,
}
impl Link {
    pub fn open(camera: &str) -> Result<Self> {
        let radio = radio::open()?;
        let channel = radio.channel();
        let tunnel = Tunnel::open(radio.own())?;
        let index = tunnel.index;
        let constraints = RadioConstraints {
            channel: Channel(channel),
            presence: Presence::Fixed,
        };
        let config = Config::new(radio.own(), camera, constraints);
        let shared = Arc::new(Shared::default());
        let mut work = Work {
            node: Node::new(config, Time(1)),
            start: Instant::now(),
            timer: Time(1),
            radio,
            tunnel,
            waiting: VecDeque::new(),
            relay: Relay::default(),
            tuner: Tuner::default(),
            lost: 0,
            heard: HashMap::new(),
            noted: Time(1),
            echoed: Time(1),
            echoes: [0; 2],
            shared: Arc::clone(&shared),
        };
        let thread = std::thread::spawn(move || {
            let result = work.run();
            let stats = work.node.stats();
            let [refused, refused_rates] = work.radio.refused();
            let slots: Vec<String> = work
                .node
                .peers()
                .filter_map(|peer| {
                    peer.sequence
                        .map(|seq| format!("{}/16", seq.count(channel)))
                })
                .collect();
            *lock(&work.shared.report) = format!(
                "channel {channel}, link: {} and {} frames out, {} and {} in, {} refused, {} lost, {} rates refused, slots [{}], {}, {}, {result:?}",
                stats.tx_action,
                stats.tx_unicast,
                stats.rx_action,
                stats.rx_data,
                refused,
                work.lost,
                refused_rates,
                slots.join(", "),
                work.relay.report(),
                work.tuner.report(),
            );
            let [echoes, answers] = work.echoes;
            *lock(&work.shared.report) += &format!(", {echoes} echoes, {answers} answers");
            for (device, heard) in &work.heard {
                *lock(&work.shared.report) += &format!("\n  {device} {}", heard.report(channel));
            }
        });
        Ok(Self {
            shared,
            thread: Some(thread),
            index,
        })
    }
    /// The number of the IPv6 interface.
    pub fn index(&self) -> u32 {
        self.index
    }
    /// The devices that the camera hears.
    pub fn peers(&self) -> Result<Vec<MacAddr>> {
        let runs = self
            .thread
            .as_ref()
            .is_some_and(|thread| !thread.is_finished());
        ensure!(runs, "the link ended");
        Ok(lock(&self.shared.peers).clone())
    }
    /// Keep `device` awake until the link ends.
    pub fn keep_awake(&self, device: MacAddr) {
        *lock(&self.shared.awake) = Some(device);
    }
    /// End the link: what it did, for the log.
    pub fn close(mut self) -> String {
        self.end();
        let report = lock(&self.shared.report).clone();
        report
    }
    fn end(&mut self) {
        self.shared.end.store(true, SeqCst);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
impl Drop for Link {
    fn drop(&mut self) {
        self.end();
    }
}
fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What the log tells about a device.
struct Heard {
    first: Time,
    last: Time,
    name: String,
    /// 1 is a Mac, 2 an iPhone or another device with its system.
    class: u8,
    /// Whether the camera can talk to it.
    valid: bool,
    /// The fewest and the most slots on the channel of the camera.
    slots: Option<(usize, usize)>,
    channels: Vec<u8>,
}
impl Heard {
    fn report(&self, channel: u8) -> String {
        let seconds = |time: Time| time.0 as f32 / 1e6;
        format!(
            "\"{}\" class {}{}, {:.0} to {:.0} s, slots on {channel}: {:?}, last {:?}",
            self.name,
            self.class,
            if self.valid { "" } else { " not valid" },
            seconds(self.first),
            seconds(self.last),
            self.slots,
            self.channels,
        )
    }
}

/// Whether a frame for `device` can go now. What goes last has to arrive before
/// the device leaves.
fn there(node: &Node, device: MacAddr, now: Time) -> bool {
    let stays = |time| node.send_wait(device, time) == Some(0);
    stays(now) && stays(now.plus(LEAVES))
}

struct Work {
    node: Node,
    start: Instant,
    /// When the node wants to run again.
    timer: Time,
    radio: Box<dyn Radio>,
    tunnel: Tunnel,
    /// The data frames that the interface had no room for.
    waiting: VecDeque<(Time, Frame)>,
    relay: Relay,
    tuner: Tuner,
    lost: u32,
    heard: HashMap<MacAddr, Heard>,
    noted: Time,
    echoed: Time,
    /// The echo requests, and the answers.
    echoes: [u32; 2],
    shared: Arc<Shared>,
}
impl Work {
    fn now(&self) -> Time {
        Time(self.start.elapsed().as_micros() as u64 + 1)
    }
    fn run(&mut self) -> io::Result<()> {
        self.node_input(Input::Timer(self.now()));
        while !self.shared.end.load(SeqCst) {
            self.wait()?;
            for _ in 0..BURST {
                let Some(frame) = self.radio.action()? else {
                    break;
                };
                self.received(&frame);
            }
            for _ in 0..BURST {
                let Some(frame) = self.radio.frame()? else {
                    break;
                };
                self.received(&frame);
            }
            for _ in 0..BURST {
                if !self.takes_packets() {
                    break;
                }
                let Some(packet) = self.tunnel.receive()? else {
                    break;
                };
                let now = self.now();
                if let Some(packet) = self.relay.host_sent(now, packet) {
                    self.node_input(Input::Outbound { now, packet });
                }
            }
            let now = self.now();
            if now >= self.timer {
                self.node_input(Input::Timer(now));
            }
            self.send_waiting();
            self.relay_data();
            self.echo();
            if now.since(self.noted) >= NOTE {
                self.noted = now;
                self.note();
            }
        }
        Ok(())
    }
    fn note(&mut self) {
        let channel = self.radio.channel();
        for peer in self.node.peers() {
            let heard = self.heard.entry(peer.mac).or_insert_with(|| Heard {
                first: peer.last_seen,
                last: peer.last_seen,
                name: String::new(),
                class: 0,
                valid: false,
                slots: None,
                channels: Vec::new(),
            });
            heard.last = peer.last_seen;
            heard.name.clone_from(&peer.name);
            heard.class = peer.devclass;
            heard.valid |= peer.valid;
            if let Some(sequence) = &peer.sequence {
                let count = sequence.count(channel);
                let (least, most) = heard.slots.unwrap_or((count, count));
                heard.slots = Some((least.min(count), most.max(count)));
                heard.channels = sequence.channels().to_vec();
            }
        }
    }
    /// The photos keep a device awake too, and need the time on the channel.
    fn echo(&mut self) {
        let (device, now) = (*lock(&self.shared.awake), self.now());
        let Some(device) = device.filter(|device| there(&self.node, *device, now)) else {
            return;
        };
        let busy = !self.waiting.is_empty() || self.relay.busy_with().is_some();
        if busy || now.since(self.echoed) < ECHO {
            return;
        }
        self.echoed = now;
        self.echoes[0] += 1;
        let number = self.echoes[0] as u16;
        let packet = Ipv6Packet::echo_request(self.radio.own(), device, ECHO_ID, number, b"GRKit");
        self.node_input(Input::Outbound { now, packet });
    }
    fn relay_data(&mut self) {
        for packet in self.relay.for_host() {
            self.tunnel.deliver(&packet);
        }
        if !self.waiting.is_empty() {
            return;
        }
        let now = self.now();
        let there = |device| there(&self.node, device, now);
        let busy = self.relay.busy_with();
        let here = busy.is_some_and(there);
        let packets = self.relay.for_devices(now, self.radio.own(), there);
        for packet in packets {
            self.node_input(Input::Outbound { now, packet });
        }
        let bytes = self.relay.arrived();
        if let Some(rate) = self.tuner.look(now, bytes, here, busy.is_some()) {
            self.radio.set_rate(rate);
        }
    }
    /// Until a socket has something, or the node or a waiting frame needs to run.
    fn wait(&self) -> io::Result<()> {
        let now = self.now();
        let mut time = self.timer.since(now).min(LOOK);
        for (_, frame) in &self.waiting {
            let wait = self.node.send_wait(frame.to, now).unwrap_or(0);
            time = time.min(wait.max(RETRY));
        }
        for device in self.relay.waits_for() {
            let wait = self.node.send_wait(device, now).unwrap_or(LOOK);
            time = time.min(wait.max(PACE));
        }
        if let Some(device) = *lock(&self.shared.awake) {
            let wait = self.node.send_wait(device, now).unwrap_or(LOOK);
            time = time.min(wait.max(ECHO));
        }
        let poll = |fd| libc::pollfd {
            fd,
            events: libc::POLLIN,
            revents: 0,
        };
        let [first, second] = self.radio.sockets();
        let mut sockets = [
            poll(first),
            poll(second),
            poll(self.tunnel.packets.as_raw_fd()),
        ];
        // The host keeps its packets while the node has enough.
        let count = 2 + usize::from(self.takes_packets());
        // SAFETY: zero is a value of each field.
        let mut limit: libc::timespec = unsafe { std::mem::zeroed() };
        limit.tv_nsec = (time * 1000) as _;
        // SAFETY: the array has `count` entries, and there is no signal mask.
        let result =
            unsafe { libc::ppoll(sockets.as_mut_ptr(), count as _, &limit, std::ptr::null()) };
        match check(result.into()) {
            Err(error) if error.kind() != io::ErrorKind::Interrupted => Err(error),
            _ => Ok(()),
        }
    }
    fn takes_packets(&self) -> bool {
        self.node.backlog() + self.waiting.len() < UNICAST_QUEUE
    }
    fn received(&mut self, bytes: &[u8]) {
        let rx_time = self.now();
        self.node_input(Input::Frame {
            rx_time,
            rssi: None,
            bytes,
        });
    }
    fn node_input(&mut self, input: Input) {
        let actions: Vec<Action> = self.node.handle(input).collect();
        for action in actions {
            match action {
                Action::Transmit { at, frame } => self.transmit(at, frame),
                Action::ArmTimer(at) => self.timer = at,
                Action::Deliver(packet) if packet.is_echo_reply(ECHO_ID) => self.echoes[1] += 1,
                Action::Deliver(packet) => {
                    if let Some(packet) = self.relay.device_sent(self.now(), packet) {
                        self.tunnel.deliver(&packet);
                    }
                }
                Action::PeerUp(_) | Action::PeerDown(_) => {
                    let valid = self.node.peers().filter(|peer| peer.valid);
                    *lock(&self.shared.peers) = valid.map(|peer| peer.mac).collect();
                }
            }
        }
    }
    fn transmit(&mut self, at: Time, frame: Frame) {
        // A data frame stays behind those that wait.
        if (!self.waiting.is_empty() && !frame.is_action()) || !self.sent(&frame) {
            self.waiting.push_back((at, frame));
        }
    }
    /// False when the queue of the interface is full.
    fn sent(&mut self, frame: &Frame) -> bool {
        match self.radio.send(frame) {
            Err(error) if matches!(error.raw_os_error(), Some(libc::EAGAIN | libc::ENOBUFS)) => {
                false
            }
            Err(_) => {
                self.lost += 1;
                true
            }
            Ok(()) => true,
        }
    }
    /// Send the frames that waited, each while its device is on the channel.
    fn send_waiting(&mut self) {
        let (now, mut full) = (self.now(), false);
        for (at, frame) in std::mem::take(&mut self.waiting) {
            match self.node.send_wait(frame.to, now) {
                Some(wait) if now.since(at) <= HOLD => {
                    if wait != 0 || full || !self.sent(&frame) {
                        full |= wait == 0;
                        self.waiting.push_back((at, frame));
                    }
                }
                _ => self.lost += 1,
            }
        }
    }
}
