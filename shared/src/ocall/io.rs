use core::ops::{Deref, DerefMut};

use bytemuck::{Pod, Zeroable};
use num_enum::TryFromPrimitive;

use crate::MAX_INPUT_LENGTH;

#[derive(Debug, Clone, PartialEq, Eq, TryFromPrimitive, Copy)]
#[repr(u8)]
pub enum IOCmd {
    ReadBlocking,
    WriteBlocking,
    Read,
    Write,
    ReadyToRead,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[repr(u8)]
pub enum IOError {
    Success,
}

#[derive(Copy, Debug, Clone, PartialEq, Eq, Pod, Zeroable)]
#[repr(C)]
pub struct ReadRequest {
    id: u8,
    _pad: [u8; 3],
    pub fd: u32,
    pub len: u64,
}

impl ReadRequest {
    pub fn new(fd: u32) -> Self {
        Self {
            id: IOCmd::Read as u8,
            _pad: [0u8; 3],
            len: MAX_READ_LENGTH as u64,
            fd,
        }
    }

    pub fn new_blocking(fd: u32) -> Self {
        let mut new = Self::new(fd);
        new.id = IOCmd::ReadBlocking as u8;
        new
    }

    // Clips the length, if larger than MAX_READ_LENGTH
    pub fn set_length(&mut self, len: u64) -> u64 {
        self.len = len.min(MAX_READ_LENGTH as u64);
        self.len
    }
}

pub const MAX_READ_LENGTH: usize = MAX_INPUT_LENGTH - 16;

#[repr(transparent)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct ReadBuf(pub [u8; MAX_READ_LENGTH]);

// SAFETY: [u8; ...] is plain data
unsafe impl Pod for ReadBuf {}
unsafe impl Zeroable for ReadBuf {}

impl Deref for ReadBuf {
    type Target = [u8];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for ReadBuf {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

#[derive(Copy, Debug, Clone, PartialEq, Eq, Pod, Zeroable)]
#[repr(C)]
pub struct ReadResponse {
    pub len: u64,
    error: u8,
    _pad: [u8; 7],
    data: ReadBuf,
}

impl ReadResponse {
    pub fn new(len: u64) -> Self {
        Self {
            len,
            error: IOError::Success as u8,
            _pad: [0; 7],
            data: ReadBuf([0; MAX_READ_LENGTH]),
        }
    }

    pub fn data(&self) -> &[u8] {
        &self.data[..self.len as usize]
    }

    pub fn data_mut(&mut self) -> &mut [u8] {
        &mut self.data[..self.len as usize]
    }
}

pub const MAX_WRITE_LENGTH: usize = MAX_INPUT_LENGTH - 16;
#[repr(transparent)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct WriteBuf(pub [u8; MAX_WRITE_LENGTH]);

// SAFETY: [u8; ...] is plain data
unsafe impl Pod for WriteBuf {}
unsafe impl Zeroable for WriteBuf {}

impl Deref for WriteBuf {
    type Target = [u8];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for WriteBuf {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Pod, Zeroable)]
#[repr(C)]
pub struct WriteBlockingRequest {
    id: u8,
    _pad: [u8; 3],
    pub fd: u32,
    len: u64,
    data: WriteBuf,
}

impl WriteBlockingRequest {
    pub fn new(fd: u32) -> Self {
        Self {
            id: IOCmd::WriteBlocking as u8,
            _pad: [0; 3],
            fd,
            len: MAX_WRITE_LENGTH as u64,
            data: WriteBuf([0u8; MAX_WRITE_LENGTH]),
        }
    }

    // Clips the length, if larger than MAX_WRITE_LENGTH
    pub fn set_length(&mut self, len: u64) -> u64 {
        self.len = len.min(MAX_WRITE_LENGTH as u64);
        self.len
    }

    pub fn data_mut(&mut self) -> &mut [u8] {
        &mut self.data[..self.len as usize]
    }
}

#[derive(Copy, Debug, Clone, PartialEq, Eq, Pod, Zeroable)]
#[repr(C)]
pub struct WriteBlockingResponse {
    bytes_written: usize,
    error: u8,
    _pad: [u8; 7],
}

impl WriteBlockingResponse {
    pub fn new(bytes_written: usize) -> Self {
        Self {
            error: IOError::Success as u8,
            bytes_written,
            _pad: [0; 7],
        }
    }
}

#[derive(Copy, Debug, Clone, PartialEq, Eq, Pod, Zeroable)]
#[repr(C)]
pub struct ReadyToReadRequest {
    id: u8,
    _pad: [u8; 3],
    pub fd: u32,
}

impl ReadyToReadRequest {
    pub fn new(fd: u32) -> Self {
        Self {
            id: IOCmd::ReadyToRead as u8,
            _pad: [0; 3],
            fd,
        }
    }
}

#[derive(Copy, Debug, Clone, PartialEq, Eq, Pod, Zeroable)]
#[repr(C)]
pub struct ReadyToReadResponse {
    ready: u8,
}

impl ReadyToReadResponse {
    pub fn new(ready: bool) -> Self {
        let mut res = Self { ready: 0 };
        res.set(ready);
        res
    }

    pub fn set(&mut self, ready: bool) {
        self.ready = if ready { 1 } else { 0 };
    }
    pub fn get(&self) -> bool {
        self.ready == 1
    }
}
