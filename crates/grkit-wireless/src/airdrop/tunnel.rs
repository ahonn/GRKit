//! The IPv6 interface of the link. The camera's Linux has no TUN device. It
//! has tunnels that carry IPv6 in IPv4: one leads to an address that `JOIN.SH`
//! routes to the loopback interface. The packets of the host show up there,
//! and a raw socket gives it the packets of the devices, as from that address.

use super::sys::{self, check, ioctl, Request};
use owly_awdl::{Ipv6Packet, MacAddr};
use std::{
    ffi::CStr,
    io,
    mem::size_of,
    net::Ipv6Addr,
    os::fd::{AsRawFd, OwnedFd},
};

const NAME: &CStr = c"awdl0";
const HERE: [u8; 4] = [127, 0, 0, 1];
/// The address that `JOIN.SH` routes.
const THERE: [u8; 4] = [10, 77, 0, 2];
const MTU: i32 = 1450;
const HEADER: usize = 20;
const IPV6_IN_IPV4: u8 = 41;

const SIOCSIFFLAGS: u32 = 0x8914;
const SIOCSIFADDR: u32 = 0x8916;
const SIOCSIFMTU: u32 = 0x8922;
const SIOCDIFADDR: u32 = 0x8936;
const SIOCETHTOOL: u32 = 0x8946;
const SIOCADDTUNNEL: u32 = 0x89f1;
const SIOCDELTUNNEL: u32 = 0x89f2;
/// `ETHTOOL_STXCSUM`, `ETHTOOL_STSO`, `ETHTOOL_SGSO`, `ETHTOOL_SSG`: a
/// checksum and a segment have to be complete when they reach the radio.
const OFFLOADS: [u32; 4] = [0x17, 0x1f, 0x24, 0x19];

/// `struct ip_tunnel_parm`.
#[repr(C)]
struct Parameters {
    name: [u8; 16],
    link: i32,
    flags_and_keys: [u32; 3],
    header: [u8; HEADER],
}
/// `struct in6_ifreq`.
#[repr(C)]
struct Address {
    address: [u8; 16],
    prefix: u32,
    index: u32,
}

pub struct Tunnel {
    control: OwnedFd,
    pub packets: OwnedFd,
    raw: OwnedFd,
    pub index: u32,
    block: Vec<u8>,
}
impl Tunnel {
    pub fn open(own: MacAddr) -> io::Result<Self> {
        let control = sys::socket(libc::AF_INET, libc::SOCK_DGRAM, 0)?;
        // A program that was killed leaves its tunnel.
        remove(&control);
        let mut parameters = Parameters {
            name: [0; 16],
            link: 0,
            flags_and_keys: [0; 3],
            header: ipv4(HERE, THERE),
        };
        parameters.name[..NAME.count_bytes()].copy_from_slice(NAME.to_bytes());
        // Without a limit of its own the tunnel looks for the MTU of the path.
        parameters.header[6] = 0x40;
        let mut request = Request::new(c"sit0", &raw mut parameters);
        // SAFETY: the request points to the parameters of a tunnel.
        unsafe { ioctl(&control, SIOCADDTUNNEL, &mut request)? };
        let index = sys::index(NAME)?;
        // From here an error removes the tunnel.
        let tunnel = Self {
            packets: sys::packets(libc::SOCK_DGRAM, libc::ETH_P_IP, sys::index(c"lo")?)?,
            raw: sys::socket(libc::AF_INET, libc::SOCK_RAW, libc::IPPROTO_RAW)?,
            control,
            index,
            block: vec![0; 70_000],
        };
        // The host sends as much at once as the relay takes. This only makes it
        // rarer that a packet gets lost here.
        let room: libc::c_int = 2 * 1024 * 1024;
        // SAFETY: the option is a number.
        let _ = unsafe {
            libc::setsockopt(
                tunnel.packets.as_raw_fd(),
                libc::SOL_SOCKET,
                libc::SO_RCVBUFFORCE,
                (&raw const room).cast(),
                size_of::<libc::c_int>() as u32,
            )
        };
        for offload in OFFLOADS {
            let mut value = [offload, 0];
            let mut request = Request::new(NAME, &raw mut value);
            // SAFETY: the request points to `struct ethtool_value`. A kernel
            // without the offload refuses it.
            let _ = unsafe { ioctl(&tunnel.control, SIOCETHTOOL, &mut request) };
        }
        // SAFETY: both requests hold a number.
        unsafe {
            ioctl(&tunnel.control, SIOCSIFMTU, &mut Request::new(NAME, MTU))?;
            let up = (libc::IFF_UP | libc::IFF_RUNNING) as i16;
            ioctl(&tunnel.control, SIOCSIFFLAGS, &mut Request::new(NAME, up))?;
        }
        tunnel.address(SIOCSIFADDR, own.link_local())?;
        // The kernel made one from the IPv4 address. No device knows it.
        let _ = tunnel.address(SIOCDIFADDR, Ipv6Addr::new(0xfe80, 0, 0, 0, 0, 0, 0x7f00, 1));
        Ok(tunnel)
    }
    fn address(&self, request: u32, address: Ipv6Addr) -> io::Result<()> {
        let socket = sys::socket(libc::AF_INET6, libc::SOCK_DGRAM, 0)?;
        let mut address = Address {
            address: address.octets(),
            prefix: 64,
            index: self.index,
        };
        // SAFETY: the request holds an address.
        unsafe { ioctl(&socket, request, &mut address) }
    }
    /// The next packet of the host for a device, or None when there is none now.
    pub fn receive(&mut self) -> io::Result<Option<Ipv6Packet>> {
        while let Some(bytes) = sys::receive(&self.packets, &mut self.block)? {
            if bytes.len() > HEADER && bytes[9] == IPV6_IN_IPV4 && bytes[16..HEADER] == THERE {
                if let Some(packet) = Ipv6Packet::from_ip(bytes[HEADER..].to_vec()) {
                    return Ok(Some(packet));
                }
            }
        }
        Ok(None)
    }
    /// Give the host a packet of a device. A packet that it cannot take is lost,
    /// as on any network.
    pub fn deliver(&self, packet: &Ipv6Packet) {
        let len = HEADER + packet.data.len();
        let mut stack = [0u8; 2048];
        let mut heap = Vec::new();
        let bytes: &mut [u8] = if len <= stack.len() {
            &mut stack[..len]
        } else {
            heap.resize(len, 0);
            &mut heap
        };
        bytes[..HEADER].copy_from_slice(&ipv4(THERE, HERE));
        bytes[HEADER..].copy_from_slice(&packet.data);
        // SAFETY: zero is a value of each field.
        let mut to: libc::sockaddr_in = unsafe { std::mem::zeroed() };
        to.sin_family = libc::AF_INET as u16;
        to.sin_addr.s_addr = u32::from_ne_bytes(HERE);
        // SAFETY: the bytes and the address have their sizes.
        let _ = check(unsafe {
            libc::sendto(
                self.raw.as_raw_fd(),
                bytes.as_ptr().cast(),
                bytes.len(),
                0,
                (&raw const to).cast(),
                size_of::<libc::sockaddr_in>() as u32,
            )
        } as i64);
    }
}
impl Drop for Tunnel {
    fn drop(&mut self) {
        remove(&self.control);
    }
}
fn remove(control: &OwnedFd) {
    let mut unused = [0u8; size_of::<Parameters>()];
    let mut request = Request::new(NAME, &raw mut unused);
    // SAFETY: the interface is a tunnel, which needs no parameters for this.
    let _ = unsafe { ioctl(control, SIOCDELTUNNEL, &mut request) };
}
/// The header of a packet with IPv6 in it. The kernel fills in the length and
/// the checksum.
fn ipv4(from: [u8; 4], to: [u8; 4]) -> [u8; HEADER] {
    let mut header = [0; HEADER];
    header[0] = 0x45;
    header[8] = 64;
    header[9] = IPV6_IN_IPV4;
    header[12..16].copy_from_slice(&from);
    header[16..].copy_from_slice(&to);
    header
}
