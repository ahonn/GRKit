//! The few calls of Linux that the link needs.

use std::{
    io,
    mem::size_of,
    os::fd::{AsRawFd, FromRawFd, OwnedFd},
};

pub fn check(result: i64) -> io::Result<usize> {
    if result < 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(result as usize)
    }
}
pub fn socket(family: i32, kind: i32, protocol: i32) -> io::Result<OwnedFd> {
    let kind = kind | libc::SOCK_NONBLOCK | libc::SOCK_CLOEXEC;
    // SAFETY: the call takes no memory, and nothing else owns the new socket.
    unsafe {
        let socket = check(libc::socket(family, kind, protocol).into())?;
        Ok(OwnedFd::from_raw_fd(socket as i32))
    }
}
/// A packet socket of the interface `index`. `kind` is `SOCK_RAW` or
/// `SOCK_DGRAM`.
pub fn packets(kind: i32, protocol: i32, index: u32) -> io::Result<OwnedFd> {
    let protocol = (protocol as u16).to_be();
    let socket = socket(libc::AF_PACKET, kind, protocol.into())?;
    // SAFETY: zero is a value of each field.
    let mut address: libc::sockaddr_ll = unsafe { std::mem::zeroed() };
    address.sll_family = libc::AF_PACKET as u16;
    address.sll_protocol = protocol;
    address.sll_ifindex = index as i32;
    let size = size_of::<libc::sockaddr_ll>() as u32;
    // SAFETY: the address has `size` bytes.
    check(unsafe { libc::bind(socket.as_raw_fd(), (&raw const address).cast(), size) }.into())?;
    Ok(socket)
}
pub fn index(interface: &std::ffi::CStr) -> io::Result<u32> {
    // SAFETY: the name ends with a NUL.
    match unsafe { libc::if_nametoindex(interface.as_ptr()) } {
        0 => Err(io::Error::last_os_error()),
        index => Ok(index),
    }
}
/// The next message, or None when there is none now.
pub fn receive<'a>(socket: &OwnedFd, block: &'a mut [u8]) -> io::Result<Option<&'a [u8]>> {
    let to = block.as_mut_ptr().cast();
    // SAFETY: the block has its length.
    match check(unsafe { libc::recv(socket.as_raw_fd(), to, block.len(), 0) } as i64) {
        Ok(count) => Ok(Some(&block[..count])),
        // ENOBUFS: messages were lost. The next ones come.
        Err(error)
            if error.kind() == io::ErrorKind::WouldBlock
                || error.raw_os_error() == Some(libc::ENOBUFS) =>
        {
            Ok(None)
        }
        Err(error) => Err(error),
    }
}
pub fn send(socket: &OwnedFd, bytes: &[u8]) -> io::Result<()> {
    // SAFETY: the bytes have their length.
    let sent = unsafe { libc::send(socket.as_raw_fd(), bytes.as_ptr().cast(), bytes.len(), 0) };
    check(sent as i64).map(drop)
}
/// Grow the kernel send buffer so the TCP stack can fill the relay window while
/// the peer is off-channel. Tries `SO_SNDBUFFORCE` first (camera runs as root),
/// falling back to `SO_SNDBUF`.
pub fn set_send_buffer(fd: std::os::fd::RawFd, size: libc::c_int) {
    for opt in [libc::SO_SNDBUFFORCE, libc::SO_SNDBUF] {
        // SAFETY: `size` is a valid c_int for SO_SNDBUF/SO_SNDBUFFORCE.
        let res = unsafe {
            libc::setsockopt(
                fd,
                libc::SOL_SOCKET,
                opt,
                (&raw const size).cast(),
                size_of::<libc::c_int>() as u32,
            )
        };
        if res == 0 {
            return;
        }
    }
}
/// A request for an interface with data of its own, as `struct ifreq` holds it.
#[repr(C)]
pub struct Request<T> {
    name: [u8; 16],
    pub data: T,
    /// The union of the kernel is larger than most data.
    rest: [u64; 3],
}
impl<T> Request<T> {
    pub fn new(interface: &std::ffi::CStr, data: T) -> Self {
        let mut name = [0; 16];
        let bytes = interface.to_bytes();
        name[..bytes.len()].copy_from_slice(bytes);
        Self {
            name,
            data,
            rest: [0; 3],
        }
    }
}
/// # Safety
/// `data` has to be what the kernel reads and writes for `request`.
pub unsafe fn ioctl<T>(socket: &OwnedFd, request: u32, data: &mut T) -> io::Result<()> {
    // The number has another type in each C library.
    let result = unsafe { libc::ioctl(socket.as_raw_fd(), request as _, data as *mut T) };
    check(result.into()).map(drop)
}
