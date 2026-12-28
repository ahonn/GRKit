//! The chip of GR IV, with the driver of the camera (`moal`). It has no ad-hoc
//! mode. `JOIN.SH` made a hidden access point on a channel of AWDL, so that the
//! chip answers the frames for its address, and a monitor interface, which
//! gives all frames of the channel. A private request of the driver takes a
//! whole 802.11 frame, and gives it to the chip as it is.

use super::super::{
    sys::{self, ioctl, Request},
    tune::Rate,
};
use anyhow::{Context, Result};
use owly_awdl::{Frame, MacAddr, BSSID};
use std::{
    ffi::CStr,
    io,
    os::fd::{AsRawFd, OwnedFd, RawFd},
    time::{Duration, Instant},
};

const ACCESS_POINT: &CStr = c"uap0";
/// `JOIN.SH` makes it.
const MONITOR: &CStr = c"grkitmon";
/// `WOAL_MGMT_FRAME_TX_IOCTL`.
const SEND_FRAME: u32 = 0x89f0 + 12;
/// `PKT_TYPE_MGMT_FRAME`: the frame has its own 802.11 header.
const WHOLE_FRAME: u32 = 0xe5;
/// The driver takes a fourth address after the header, also when the frame has
/// none.
const HEADER: usize = 24;
const FOURTH_ADDRESS: usize = 6;
/// The most bytes after the type and the control word.
const LIMIT: usize = 1514;
/// `TXPD_TXRATE_ENABLE`, and where the number of the rate is.
const RATE_SET: u32 = 1 << 15;
const RATE_SHIFT: u32 = 16;
/// The time of the data frames that can wait in the driver. It takes each frame
/// at once and does not tell how many wait. With more, an answer comes later
/// than the relay expects (`relay::ANSWER`).
const QUEUE: Duration = Duration::from_millis(10);

pub struct Radio {
    own: MacAddr,
    channel: u8,
    frames: OwnedFd,
    control: OwnedFd,
    block: Vec<u8>,
    request: Vec<u8>,
    rate: Rate,
    /// When the chip has sent the data frames that it got.
    free: Instant,
    refused: u32,
}
impl Radio {
    pub fn open() -> Result<Self> {
        let monitor = sys::index(MONITOR)?;
        Ok(Self {
            own: super::address("uap0")?,
            channel: crate::chip::cell_channel(),
            frames: sys::packets(libc::SOCK_RAW, libc::ETH_P_ALL, monitor).context("no monitor")?,
            control: sys::socket(libc::AF_INET, libc::SOCK_DGRAM, 0)?,
            block: vec![0; 16 * 1024],
            request: Vec::with_capacity(2048),
            rate: Rate::Auto,
            free: Instant::now(),
            refused: 0,
        })
    }
}
impl super::Radio for Radio {
    fn own(&self) -> MacAddr {
        self.own
    }
    fn channel(&self) -> u8 {
        self.channel
    }
    fn sockets(&self) -> [RawFd; 2] {
        [self.frames.as_raw_fd(); 2]
    }
    fn action(&mut self) -> io::Result<Option<Vec<u8>>> {
        while let Some(bytes) = sys::receive(&self.frames, &mut self.block)? {
            // The monitor also shows the frames of the camera, and those of
            // the networks on the channel.
            let frame = captured(bytes).filter(|frame| {
                frame.len() > HEADER && frame[16..22] == BSSID.0 && frame[10..16] != self.own.0
            });
            if let Some(frame) = frame {
                return Ok(Some(frame.to_vec()));
            }
        }
        Ok(None)
    }
    fn frame(&mut self) -> io::Result<Option<Vec<u8>>> {
        Ok(None)
    }
    fn send(&mut self, frame: &Frame) -> io::Result<()> {
        let action = frame.is_action();
        let rate = if action { Rate::Auto } else { self.rate };
        let now = Instant::now();
        if !action && self.free > now + QUEUE {
            return Err(io::Error::from_raw_os_error(libc::EAGAIN));
        }
        if !write(&mut self.request, &frame.bytes, control(rate)) {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let mut request = Request::new(ACCESS_POINT, self.request.as_mut_ptr());
        // SAFETY: the request points to a frame with its length.
        let result = unsafe { ioctl(&self.control, SEND_FRAME, &mut request) };
        if action {
            self.refused += u32::from(result.is_err());
            return Ok(());
        }
        self.free = self.free.max(now) + air(rate, frame.bytes.len());
        result
    }
    fn set_rate(&mut self, rate: Rate) {
        self.rate = rate;
    }
    fn refused(&mut self) -> [u32; 2] {
        [self.refused, 0]
    }
}

/// The control word of a frame: the chip selects the rate when it has none.
/// The numbers are those of a chip with one antenna (`rate_map_table_1x1`).
fn control(rate: Rate) -> u32 {
    let number = match rate {
        Rate::Auto => return 0,
        Rate::Legacy(24) => 9,
        Rate::Legacy(36) => 10,
        Rate::Legacy(_) => 12,
        Rate::Ht(index) => 14 + u32::from(index),
    };
    RATE_SET | number << RATE_SHIFT
}
/// The time that a data frame takes on the air, with its answer. The rate that
/// the chip selects is not known: this takes the fastest.
fn air(rate: Rate, bytes: usize) -> Duration {
    const BETWEEN: u64 = 100;
    let tenths = match rate {
        Rate::Legacy(rate) => u64::from(rate) * 10,
        Rate::Ht(4) => 390,
        Rate::Ht(6) => 585,
        Rate::Auto | Rate::Ht(_) => 650,
    };
    Duration::from_micros(BETWEEN + bytes as u64 * 80 / tenths)
}
/// The request of the driver for a frame. False when the frame is too long.
fn write(out: &mut Vec<u8>, frame: &[u8], control: u32) -> bool {
    let length = frame.len() + FOURTH_ADDRESS;
    let size = length + size_of::<u16>();
    if size > LIMIT || frame.len() < HEADER {
        return false;
    }
    out.clear();
    out.extend((size as u32).to_le_bytes());
    out.extend(WHOLE_FRAME.to_le_bytes());
    out.extend(control.to_le_bytes());
    out.extend((length as u16).to_le_bytes());
    out.extend(&frame[..HEADER]);
    out.extend([0; FOURTH_ADDRESS]);
    out.extend(&frame[HEADER..]);
    true
}
/// The 802.11 frame after the radiotap header, without its checksum. None for a
/// frame that arrived damaged.
fn captured(bytes: &[u8]) -> Option<&[u8]> {
    const TIME: u32 = 1;
    const FLAGS: u32 = 1 << 1;
    const MORE: u32 = 1 << 31;
    const CHECKSUM: u8 = 0x10;
    const DAMAGED: u8 = 0x40;
    let word = |at: usize| Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
    let length = usize::from(u16::from_le_bytes(bytes.get(2..4)?.try_into().ok()?));
    let present = word(4)?;
    let mut at = 8;
    let mut more = present;
    while more & MORE != 0 {
        more = word(at)?;
        at += 4;
    }
    if present & TIME != 0 {
        at = at.next_multiple_of(8) + 8;
    }
    let flags = if present & FLAGS != 0 {
        *bytes.get(at)?
    } else {
        0
    };
    let frame = bytes.get(length..)?;
    match flags {
        flags if flags & DAMAGED != 0 => None,
        flags if flags & CHECKSUM != 0 => frame.get(..frame.len().checked_sub(4)?),
        _ => Some(frame),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_driver_gets_a_whole_frame() {
        let frame: Vec<u8> = (0..60).collect();
        let mut out = Vec::new();
        assert!(write(&mut out, &frame, control(Rate::Ht(7))));
        assert_eq!(out[..4], 68u32.to_le_bytes());
        assert_eq!(out[4..8], [0xe5, 0, 0, 0]);
        assert_eq!(out[8..12], [0, 0x80, 21, 0]);
        assert_eq!(out[12..14], 66u16.to_le_bytes());
        assert_eq!(out[14..38], frame[..24]);
        assert_eq!(out[38..44], [0; 6]);
        assert_eq!(out[44..], frame[24..]);
        // The largest packet of the tunnel, with the headers of a data frame.
        assert!(write(&mut out, &[0; 24 + 16 + 1450], 0));
        assert!(!write(&mut out, &[0; 1600], 0));
    }

    #[test]
    fn a_captured_frame_loses_its_checksum() {
        // The time, then the flags.
        let mut bytes = vec![0, 0, 20, 0, 3, 0, 0, 0];
        bytes.extend([9; 8]);
        bytes.extend([0x10, 0, 0, 0]);
        bytes.extend([7; 30]);
        assert_eq!(captured(&bytes), Some(&[7; 26][..]));
        bytes[16] = 0;
        assert_eq!(captured(&bytes), Some(&[7; 30][..]));
        bytes[16] = 0x50;
        assert_eq!(captured(&bytes), None);
        assert_eq!(captured(&bytes[..6]), None);
    }
}
