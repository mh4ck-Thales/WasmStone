//! Contains structs for smaller worlds, such as
//! - random
//! - env
//!
//! The purpose of this is to not clutter the CID space and
//! merge similar calls to a single CID

use core::ops::{Deref, DerefMut};

use bytemuck::{Pod, Zeroable};
use num_enum::TryFromPrimitive;

use crate::MAX_INPUT_LENGTH;

#[derive(Debug, PartialEq, Eq, Clone, Copy, TryFromPrimitive)]
#[repr(u8)]
pub enum GeneralCmd {
    RandomBytes,
    ArgumentsCount,
    Argument,
}

#[derive(Copy, Debug, Clone, PartialEq, Eq, Pod, Zeroable, Default)]
#[repr(C)]
pub struct RandomBytesRequest {
    id: u8,
    _pad: [u8; 7],
    pub len: u64,
}

impl RandomBytesRequest {
    // Clips the length, if larger than MAX_READ_LENGTH
    pub fn set_length(&mut self, len: u64) -> u64 {
        self.len = len.min(MAX_RANDOM_BYTES_LENGTH as u64);
        self.len
    }
}

pub const MAX_RANDOM_BYTES_LENGTH: usize = MAX_INPUT_LENGTH - 8;

#[repr(transparent)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct RandomBytesBuf(pub [u8; MAX_RANDOM_BYTES_LENGTH]);

unsafe impl Pod for RandomBytesBuf {}
unsafe impl Zeroable for RandomBytesBuf {}

impl Deref for RandomBytesBuf {
    type Target = [u8];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for RandomBytesBuf {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

#[derive(Copy, Debug, Clone, PartialEq, Eq, Pod, Zeroable)]
#[repr(C)]
pub struct RandomBytesResponse {
    pub len: u64,
    data: RandomBytesBuf,
}

impl RandomBytesResponse {
    pub fn new(len: u64) -> Self {
        Self {
            len,
            data: RandomBytesBuf([0; MAX_RANDOM_BYTES_LENGTH]),
        }
    }

    pub fn data(&self) -> &[u8] {
        &self.data[..self.len as usize]
    }

    pub fn data_mut(&mut self) -> &mut [u8] {
        &mut self.data[..self.len as usize]
    }
}

#[derive(Copy, Debug, Clone, PartialEq, Eq, Pod, Zeroable)]
#[repr(C)]
pub struct ArgumentsCountRequest {
    id: u8,
}

impl ArgumentsCountRequest {
    pub fn new() -> Self {
        Self {
            id: GeneralCmd::ArgumentsCount as u8,
        }
    }
}

#[derive(Copy, Debug, Clone, PartialEq, Eq, Pod, Zeroable)]
#[repr(C)]
pub struct ArgumentsCountResponse {
    pub num: u32,
}

impl ArgumentsCountResponse {
    pub fn new(num: u32) -> Self {
        Self { num }
    }
}

#[derive(Copy, Debug, Clone, PartialEq, Eq, Pod, Zeroable)]
#[repr(C)]
pub struct ArgumentRequest {
    id: u8,
    _pad: [u8; 3],
    pub index: u32,
}

impl ArgumentRequest {
    pub fn new(index: u32) -> Self {
        Self {
            id: GeneralCmd::Argument as u8,
            _pad: [0; 3],
            index,
        }
    }
}

pub const MAX_ARGUMENT_LENGTH: usize = MAX_INPUT_LENGTH - 8;

#[repr(transparent)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct ArgumentBuf(pub [u8; MAX_ARGUMENT_LENGTH]);

unsafe impl Pod for ArgumentBuf {}
unsafe impl Zeroable for ArgumentBuf {}

impl Deref for ArgumentBuf {
    type Target = [u8];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for ArgumentBuf {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

#[derive(Copy, Debug, Clone, PartialEq, Eq, Pod, Zeroable)]
#[repr(C)]
pub struct ArgumentResponse {
    len: u64,
    data: ArgumentBuf,
}

impl ArgumentResponse {
    pub fn new(len: u64) -> Self {
        Self {
            len,
            data: ArgumentBuf([0; MAX_ARGUMENT_LENGTH]),
        }
    }

    pub fn data(&self) -> &[u8] {
        &self.data[..self.len as usize]
    }

    pub fn data_mut(&mut self) -> &mut [u8] {
        &mut self.data[..self.len as usize]
    }
}
