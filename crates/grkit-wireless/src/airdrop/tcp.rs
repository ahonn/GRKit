//! The parts of a TCP packet that `relay` reads and changes.

use owly_awdl::Ipv6Packet;

const IP: usize = 40;
const TCP: u8 = 6;
const HEADER: usize = 20;

pub const FIN: u8 = 1;
pub const SYN: u8 = 2;
pub const RST: u8 = 4;
pub const ACK: u8 = 16;

const END: u8 = 0;
const PADDING: u8 = 1;
const SCALE: u8 = 3;
const HELD: u8 = 5;
const TIME: u8 = 8;

/// Whether `a` comes after `b` in the numbers of TCP, which start again at 0.
pub fn after(a: u32, b: u32) -> bool {
    a.wrapping_sub(b) as i32 > 0
}

pub struct Header {
    /// The port of the sender, then the one of the receiver.
    pub ports: [u16; 2],
    /// The number of the first byte, and the one after the last.
    pub start: u32,
    pub end: u32,
    pub answer: u32,
    pub flags: u8,
    pub window: u16,
    /// Of a SYN: the window counts in units of 2 to the power of this.
    pub scale: Option<u8>,
    /// What the sender has after a gap.
    pub held: Vec<(u32, u32)>,
}
impl Header {
    /// None for a packet of another protocol, or a broken one.
    pub fn read(packet: &Ipv6Packet) -> Option<Self> {
        let tcp = packet.data.get(IP..).filter(|_| packet.data[6] == TCP)?;
        if tcp.len() < HEADER {
            return None;
        }
        let short = |at: usize| u16::from_be_bytes([tcp[at], tcp[at + 1]]);
        let size = usize::from(tcp[12] >> 4) * 4;
        let body = tcp.len().checked_sub(size.max(HEADER))? as u32;
        let flags = tcp[13];
        let marks = u32::from(flags & SYN != 0) + u32::from(flags & FIN != 0);
        let mut header = Self {
            ports: [short(0), short(2)],
            start: long(tcp, 4),
            end: long(tcp, 4).wrapping_add(body + marks),
            answer: long(tcp, 8),
            flags,
            window: short(14),
            scale: None,
            held: Vec::new(),
        };
        for (at, length) in options(&tcp[..size.max(HEADER)]) {
            match (tcp[at], length) {
                (SCALE, 3) => header.scale = Some(tcp[at + 2].min(14)),
                (HELD, _) => {
                    let blocks = tcp[at + 2..at + length].as_chunks::<8>().0.iter();
                    header.held = blocks.map(|b| (long(b, 0), long(b, 4))).collect();
                }
                _ => {}
            }
        }
        Some(header)
    }
}
fn long(bytes: &[u8], at: usize) -> u32 {
    u32::from_be_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}
/// The place and the length of each option.
fn options(header: &[u8]) -> Vec<(usize, usize)> {
    let (mut at, mut found) = (HEADER, Vec::new());
    while at < header.len() && header[at] != END {
        if header[at] == PADDING {
            at += 1;
            continue;
        }
        let length = header.get(at + 1).map_or(0, |length| usize::from(*length));
        if length < 2 || at + length > header.len() {
            break;
        }
        found.push((at, length));
        at += length;
    }
    found
}

/// Change the numbers of a TCP packet. `seal` completes it.
pub fn set_start(packet: &mut Ipv6Packet, start: u32) {
    packet.data[IP + 4..IP + 8].copy_from_slice(&start.to_be_bytes());
}
pub fn set_answer(packet: &mut Ipv6Packet, answer: u32, window: Option<u16>) {
    packet.data[IP + 8..IP + 12].copy_from_slice(&answer.to_be_bytes());
    if let Some(window) = window {
        packet.data[IP + 14..IP + 16].copy_from_slice(&window.to_be_bytes());
    }
}
/// Take out what only the two ends of one connection can use: the times, and
/// what the other end has after a gap.
pub fn drop_options(packet: &mut Ipv6Packet) {
    let tcp = &mut packet.data[IP..];
    let size = (usize::from(tcp[12] >> 4) * 4).clamp(HEADER, tcp.len());
    for (at, length) in options(&tcp[..size]) {
        if matches!(tcp[at], TIME | HELD) {
            tcp[at..at + length].fill(PADDING);
        }
    }
}
/// An answer without data to `packet`, from the device that `packet` is for.
pub fn answer_to(packet: &Ipv6Packet, start: u32, answer: u32, window: u16) -> Ipv6Packet {
    let mut data = packet.data[..IP + HEADER].to_vec();
    data[4..6].copy_from_slice(&(HEADER as u16).to_be_bytes());
    data[8..24].copy_from_slice(&packet.data[24..40]);
    data[24..40].copy_from_slice(&packet.data[8..24]);
    data[IP..IP + 2].copy_from_slice(&packet.data[IP + 2..IP + 4]);
    data[IP + 2..IP + 4].copy_from_slice(&packet.data[IP..IP + 2]);
    data[IP + 12..].copy_from_slice(&[5 << 4, ACK, 0, 0, 0, 0, 0, 0]);
    let mut reply = Ipv6Packet {
        src: packet.dst,
        dst: packet.src,
        data,
    };
    set_start(&mut reply, start);
    set_answer(&mut reply, answer, Some(window));
    seal(&mut reply);
    reply
}
/// Write the checksum.
pub fn seal(packet: &mut Ipv6Packet) {
    packet.data[IP + 16..IP + 18].fill(0);
    let sum = !sum(packet);
    packet.data[IP + 16..IP + 18].copy_from_slice(&sum.to_be_bytes());
}
/// The sum over the addresses, the length, the protocol, and the TCP packet.
fn sum(packet: &Ipv6Packet) -> u16 {
    let length = (packet.data.len() - IP) as u32;
    let mut sum = u64::from(length) + u64::from(TCP);
    for pair in packet.data[8..].chunks(2) {
        let low = pair.get(1).copied().unwrap_or(0);
        sum += u64::from(u16::from_be_bytes([pair[0], low]));
    }
    while sum >> 16 != 0 {
        sum = (sum & 0xffff) + (sum >> 16);
    }
    sum as u16
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use owly_awdl::MacAddr;

    /// A TCP packet with a good checksum.
    pub fn packet(
        [from, to]: [MacAddr; 2],
        ports: [u16; 2],
        [start, answer]: [u32; 2],
        flags: u8,
        options: &[u8],
        body: &[u8],
    ) -> Ipv6Packet {
        let size = HEADER + options.len();
        let filler = vec![0; size - 8 + body.len()];
        let mut packet = Ipv6Packet::echo_request(from, to, 0, 0, &filler);
        packet.data[6] = TCP;
        let tcp = &mut packet.data[IP..];
        tcp[..2].copy_from_slice(&ports[0].to_be_bytes());
        tcp[2..4].copy_from_slice(&ports[1].to_be_bytes());
        tcp[12..16].copy_from_slice(&[(size as u8 / 4) << 4, flags, 0xff, 0xff]);
        tcp[HEADER..size].copy_from_slice(options);
        tcp[size..].copy_from_slice(body);
        set_start(&mut packet, start);
        set_answer(&mut packet, answer, None);
        seal(&mut packet);
        packet
    }
    pub fn body(packet: &Ipv6Packet) -> &[u8] {
        let tcp = &packet.data[IP..];
        &tcp[usize::from(tcp[12] >> 4) * 4..]
    }
    pub fn is_whole(packet: &Ipv6Packet) -> bool {
        sum(packet) == 0xffff
    }

    #[test]
    fn options_that_one_connection_uses_go_out() {
        let ends = [MacAddr([2, 0, 0, 0, 0, 1]), MacAddr([2, 0, 0, 0, 0, 2])];
        let options = [
            &[2, 4, 5, 0, 1, 1, TIME, 10, 1, 2, 3, 4, 5, 6, 7, 8][..],
            &[1, SCALE, 3, 7],
            &[1, 1, HELD, 10, 0, 0, 0, 5, 0, 0, 0, 9],
        ]
        .concat();
        let mut packet = packet(ends, [1, 2], [3, 4], SYN, &options, &[]);
        let header = Header::read(&packet).unwrap();
        assert_eq!((header.scale, &header.held[..]), (Some(7), &[(5, 9)][..]));
        assert_eq!((header.start, header.end, header.answer), (3, 4, 4));

        drop_options(&mut packet);
        seal(&mut packet);
        let header = Header::read(&packet).unwrap();
        assert_eq!((header.scale, header.held.len()), (Some(7), 0));
        assert!(is_whole(&packet));
        // An option without an end must not lead out of the packet.
        packet.data[IP + HEADER + 1] = 0;
        assert!(Header::read(&packet).unwrap().scale.is_none());
    }
}
