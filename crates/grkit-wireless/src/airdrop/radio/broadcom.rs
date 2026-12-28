//! The chip of GR III and GR IIIx, with the driver of the camera. `JOIN.SH` made an ad-hoc
//! cell with the address that AWDL uses, and let the chip tell of action
//! frames. So the driver can receive the action frames of AWDL (nl80211) and
//! send them (`actframe`, a request of the firmware of the chip). Data frames
//! go through the interface as 802.3 frames with a length, which keep their
//! SNAP header.

use super::super::{
    sys::{self, ioctl, Request},
    tune::Rate,
};
use anyhow::{Context, Result};
use owly_awdl::{frame::fc, Frame, MacAddr, BSSID, OUI};
use std::{
    ffi::CStr,
    io,
    os::fd::{AsRawFd, OwnedFd, RawFd},
    process::{Child, Command, Stdio},
};

const INTERFACE: &CStr = c"wlan0";
/// The chip gets no other channel of AWDL in the region of the camera.
const CHANNEL: u8 = 6;
/// The 802.11 header of a frame, and the addresses and length of 802.3.
const HEADER: usize = 24;
const ADDRESSES: usize = 14;

const GENERIC_CONTROL: u16 = 16;
const GET_FAMILY: u8 = 3;
const FAMILY_ID: u16 = 1;
const FAMILY_NAME: u16 = 2;
const REGISTER_FRAME: u8 = 58;
const FRAME: u8 = 59;
const ATTRIBUTE_INTERFACE: u16 = 3;
const ATTRIBUTE_FRAME: u16 = 51;
const ATTRIBUTE_MATCH: u16 = 91;
const ATTRIBUTE_TYPE: u16 = 101;
const NETLINK_HEADER: usize = 20;

const SIOCDEVPRIVATE: u32 = 0x89f0;
/// `wl_ioctl_t`: set a variable of the firmware.
#[repr(C)]
struct Set {
    command: u32,
    data: *mut u8,
    length: u32,
    set: u32,
    used: u32,
    needed: u32,
    driver: u32,
}
const SET_VARIABLE: u32 = 263;
const DRIVER: u32 = 0x14e4_6c77;
const ACTFRAME: &[u8] = b"actframe\0";
/// `wl_af_params_t`: the channel, how long the chip stays there after the
/// frame, the BSSID, then the address, length, number, and data of the frame.
const PARAMETERS: usize = 28;
const DATA: usize = 1800;

pub struct Radio {
    own: MacAddr,
    actions: OwnedFd,
    data: OwnedFd,
    control: OwnedFd,
    block: Vec<u8>,
    tx_buf: Vec<u8>,
    number: u32,
    /// Action frames that the chip refused.
    refused: u32,
    /// Rates that the chip refused.
    refused_rates: u32,
    /// The program that sets the rate.
    setter: Option<Child>,
}
impl Radio {
    pub fn open() -> Result<Self> {
        let index = sys::index(INTERFACE)?;
        let own = super::address("wlan0")?;
        let actions = sys::socket(libc::AF_NETLINK, libc::SOCK_RAW, libc::NETLINK_GENERIC)?;
        let mut block = vec![0; 16 * 1024];
        let name = attribute(FAMILY_NAME, b"nl80211\0");
        sys::send(&actions, &message(GENERIC_CONTROL, GET_FAMILY, 0, &name))?;
        let answer = sys::receive(&actions, &mut block)?.context("no answer")?;
        let family = attributes(answer).find(|(kind, _)| *kind == FAMILY_ID);
        let (_, family) = family.context("no nl80211")?;
        let family = u16::from_ne_bytes(family.try_into()?);
        let wanted = [
            attribute(ATTRIBUTE_INTERFACE, &index.to_ne_bytes()),
            attribute(ATTRIBUTE_TYPE, &fc::ACTION.to_ne_bytes()),
            // A vendor action frame of Apple.
            attribute(ATTRIBUTE_MATCH, &[127, OUI[0], OUI[1], OUI[2]]),
        ]
        .concat();
        const ACKNOWLEDGE: u16 = 4;
        let register = message(family, REGISTER_FRAME, ACKNOWLEDGE, &wanted);
        sys::send(&actions, &register)?;
        let answer = sys::receive(&actions, &mut block)?.context("no answer")?;
        let error = i32::from_ne_bytes(answer.get(16..20).context("no answer")?.try_into()?);
        anyhow::ensure!(error == 0, "receive action frames: {error}");
        Ok(Self {
            own,
            actions,
            data: sys::packets(libc::SOCK_RAW, libc::ETH_P_802_2, index)?,
            control: sys::socket(libc::AF_INET, libc::SOCK_DGRAM, 0)?,
            block,
            tx_buf: Vec::with_capacity(2048),
            number: 0,
            refused: 0,
            refused_rates: 0,
            setter: None,
        })
    }
    fn wait_for_setter(&mut self) {
        if let Some(mut setter) = self.setter.take() {
            let set = setter.wait().is_ok_and(|status| status.success());
            self.refused_rates += u32::from(!set);
        }
    }
    fn send_action(&mut self, frame: &[u8]) -> io::Result<()> {
        self.number += 1;
        let mut data = action(frame, self.number);
        let mut set = Set {
            command: SET_VARIABLE,
            data: data.as_mut_ptr(),
            length: data.len() as u32,
            set: 1,
            used: 0,
            needed: 0,
            driver: DRIVER,
        };
        let mut request = Request::new(INTERFACE, &raw mut set);
        // SAFETY: the request points to the request of the driver, and that to
        // the variable and its length.
        unsafe { ioctl(&self.control, SIOCDEVPRIVATE, &mut request) }
    }
}
impl super::Radio for Radio {
    fn own(&self) -> MacAddr {
        self.own
    }
    fn channel(&self) -> u8 {
        CHANNEL
    }
    fn sockets(&self) -> [RawFd; 2] {
        [self.actions.as_raw_fd(), self.data.as_raw_fd()]
    }
    fn action(&mut self) -> io::Result<Option<Vec<u8>>> {
        while let Some(bytes) = sys::receive(&self.actions, &mut self.block)? {
            if bytes.get(16) == Some(&FRAME) {
                let frame = attributes(bytes).find(|(kind, _)| *kind == ATTRIBUTE_FRAME);
                if let Some((_, frame)) = frame {
                    return Ok(Some(frame.to_vec()));
                }
            }
        }
        Ok(None)
    }
    fn frame(&mut self) -> io::Result<Option<Vec<u8>>> {
        while let Some(bytes) = sys::receive(&self.data, &mut self.block)? {
            if let Some(frame) = from_802_3(bytes) {
                return Ok(Some(frame));
            }
        }
        Ok(None)
    }
    fn send(&mut self, frame: &Frame) -> io::Result<()> {
        if frame.is_action() {
            if self.send_action(&frame.bytes).is_err() {
                self.refused += 1;
            }
            return Ok(());
        }
        write_802_3(&mut self.tx_buf, self.own, frame);
        sys::send(&self.data, &self.tx_buf)
    }
    fn set_rate(&mut self, rate: Rate) {
        self.wait_for_setter();
        let mut wl = Command::new(crate::network::WL);
        wl.arg("2g_rate");
        match rate {
            Rate::Auto => wl.arg("auto"),
            Rate::Legacy(rate) => wl.args(["-r", &rate.to_string()]),
            Rate::Ht(index) => wl.args(["-h", &index.to_string()]),
        };
        wl.stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        self.setter = wl.spawn().ok();
    }
    fn refused(&mut self) -> [u32; 2] {
        self.wait_for_setter();
        [self.refused, self.refused_rates]
    }
}
impl Drop for Radio {
    fn drop(&mut self) {
        if self.setter.is_some() {
            super::Radio::set_rate(self, Rate::Auto);
            self.wait_for_setter();
        }
    }
}

/// The variable `actframe` with the action frame `frame`. The chip makes the
/// 802.11 header itself.
fn action(frame: &[u8], number: u32) -> Vec<u8> {
    let body = &frame[HEADER..];
    let mut data = ACTFRAME.to_vec();
    data.extend(u32::from(CHANNEL).to_le_bytes());
    data.extend(0u32.to_le_bytes());
    data.extend(BSSID.0);
    data.extend([0; 2]);
    data.extend(&frame[4..10]);
    data.extend((body.len() as u16).to_le_bytes());
    data.extend(number.to_le_bytes());
    data.extend(body);
    data.resize(ACTFRAME.len() + PARAMETERS + DATA, 0);
    data
}
fn write_802_3(out: &mut Vec<u8>, own: MacAddr, frame: &Frame) {
    let body = &frame.bytes[HEADER..];
    let length = (body.len() as u16).to_be_bytes();
    out.clear();
    out.reserve(ADDRESSES + body.len());
    out.extend_from_slice(&frame.to.0);
    out.extend_from_slice(&own.0);
    out.extend_from_slice(&length);
    out.extend_from_slice(body);
}
#[cfg(test)]
fn to_802_3(own: MacAddr, frame: &Frame) -> Vec<u8> {
    let mut out = Vec::new();
    write_802_3(&mut out, own, frame);
    out
}
/// None for a frame of something else than AWDL.
fn from_802_3(bytes: &[u8]) -> Option<Vec<u8>> {
    let length = u16::from_be_bytes(bytes.get(12..ADDRESSES)?.try_into().ok()?);
    let body = bytes.get(ADDRESSES..ADDRESSES + usize::from(length))?;
    if !body.starts_with(&[0xaa, 0xaa, 3, OUI[0], OUI[1], OUI[2]]) {
        return None;
    }
    let kind = fc::DATA.to_le_bytes();
    Some([&kind[..], &[0; 2], &bytes[..12], &BSSID.0, &[0; 2], body].concat())
}

fn message(family: u16, command: u8, flags: u16, attributes: &[u8]) -> Vec<u8> {
    const REQUEST: u16 = 1;
    let mut message = ((NETLINK_HEADER + attributes.len()) as u32)
        .to_ne_bytes()
        .to_vec();
    message.extend(family.to_ne_bytes());
    message.extend((REQUEST | flags).to_ne_bytes());
    message.extend([0; 8]);
    message.extend([command, 1, 0, 0]);
    message.extend(attributes);
    message
}
fn attribute(kind: u16, value: &[u8]) -> Vec<u8> {
    let mut bytes = (4 + value.len() as u16).to_ne_bytes().to_vec();
    bytes.extend(kind.to_ne_bytes());
    bytes.extend(value);
    bytes.resize(bytes.len().next_multiple_of(4), 0);
    bytes
}
fn attributes(message: &[u8]) -> impl Iterator<Item = (u16, &[u8])> {
    let mut rest = message.get(NETLINK_HEADER..).unwrap_or_default();
    std::iter::from_fn(move || {
        let length = usize::from(u16::from_ne_bytes(rest.get(..2)?.try_into().ok()?));
        let kind = u16::from_ne_bytes(rest.get(2..4)?.try_into().ok()?);
        let value = rest.get(4..length)?;
        rest = rest.get(length.next_multiple_of(4)..).unwrap_or_default();
        // The upper two bits are flags.
        Some((kind & 0x3fff, value))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_data_frame_keeps_its_addresses_and_body() {
        let (own, to) = (MacAddr([2, 0, 0, 0, 0, 1]), MacAddr([2, 0, 0, 0, 0, 2]));
        let bytes = owly_awdl::frame::data_frame(own, to, 0, 0, &[7; 40]);
        let frame = Frame {
            bytes: bytes.clone(),
            to,
            rate: owly_awdl::TxRate::BASIC,
            no_ack: true,
        };
        let mut sent = to_802_3(own, &frame);
        assert_eq!(from_802_3(&sent).unwrap()[HEADER..], bytes[HEADER..]);
        assert_eq!(from_802_3(&sent).unwrap()[4..16], bytes[4..16]);
        sent[ADDRESSES] = 0;
        assert_eq!(from_802_3(&sent), None);
        assert_eq!(from_802_3(&sent[..13]), None);
    }

    #[test]
    fn an_action_frame_goes_without_its_header() {
        let mut frame = vec![0xff; HEADER];
        frame.extend([127, 0, 23, 242]);
        let data = action(&frame, 1);
        assert_eq!(data.len(), 9 + PARAMETERS + DATA);
        assert_eq!(data[9..13], [6, 0, 0, 0]);
        assert_eq!(data[31..33], [4, 0]);
        assert_eq!(data[37..41], [127, 0, 23, 242]);
    }
}
