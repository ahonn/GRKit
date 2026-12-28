//! The Wi-Fi chip of the camera, which carries the frames of AWDL.

mod broadcom;
mod nxp;

use super::tune::Rate;
use crate::chip::Chip;
use anyhow::Result;
use owly_awdl::{Frame, MacAddr};
use std::{io, os::fd::RawFd};

pub trait Radio: Send {
    fn own(&self) -> MacAddr;
    /// The channel of AWDL that the camera stays on.
    fn channel(&self) -> u8;
    /// The sockets that tell of a frame.
    fn sockets(&self) -> [RawFd; 2];
    /// The next action frame of a device, from its 802.11 header on. A chip
    /// that gives all frames in one place gives the data frames here too.
    fn action(&mut self) -> io::Result<Option<Vec<u8>>>;
    /// The next data frame of a device, with an 802.11 header.
    fn frame(&mut self) -> io::Result<Option<Vec<u8>>>;
    /// Send a frame. An error of a data frame that says that the queue of the
    /// interface is full means that the frame can go later.
    fn send(&mut self, frame: &Frame) -> io::Result<()>;
    /// Set the rate of the data frames. This does not wait for the chip.
    fn set_rate(&mut self, rate: Rate);
    /// The action frames, and the rates, that the chip refused until now.
    fn refused(&mut self) -> [u32; 2];
}

pub fn open() -> Result<Box<dyn Radio>> {
    Ok(match Chip::of_camera() {
        Chip::Broadcom => Box::new(broadcom::Radio::open()?),
        Chip::Nxp => Box::new(nxp::Radio::open()?),
    })
}

fn address(interface: &str) -> Result<MacAddr> {
    use anyhow::Context;
    let address = std::fs::read_to_string(format!("/sys/class/net/{interface}/address"))?;
    address.trim().parse().ok().context("no address")
}
