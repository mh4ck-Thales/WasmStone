use core::ops::{Deref, DerefMut};

use alloc::string::String;
use bytemuck::{Pod, Zeroable};
use num_enum::TryFromPrimitive;

use crate::MAX_INPUT_LENGTH;

use super::Boolean;

#[derive(Debug, Clone, PartialEq, Eq, TryFromPrimitive, Copy)]
#[repr(u8)]
pub enum FileCmd {
    Open,
    Close,
}

pub const MAX_PATH_LENGTH: usize = MAX_INPUT_LENGTH - 7;

#[repr(transparent)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct PathBuf(pub [u8; MAX_PATH_LENGTH]);

// SAFETY: [u8; ...] is plain data
unsafe impl Pod for PathBuf {}
unsafe impl Zeroable for PathBuf {}

impl Deref for PathBuf {
    type Target = [u8];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for PathBuf {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

#[derive(Copy, Debug, Clone, PartialEq, Eq, Pod, Zeroable)]
#[repr(C)]
pub struct OpenRequest {
    id: u8,
    pub read: Boolean,
    pub len: u16,
    path: PathBuf,
    pub write: Boolean,
    pub append: Boolean,
    pub create: Boolean,
}

impl OpenRequest {
    pub fn new(read: bool, write: bool, append: bool, create: bool) -> Self {
        Self {
            id: FileCmd::Open as u8,
            read: read.into(),
            len: 0,
            path: PathBuf([0; MAX_PATH_LENGTH]),
            write: write.into(),
            append: append.into(),
            create: create.into(),
        }
    }

    pub fn set_path(&mut self, path: String) -> Result<(), ()> {
        let string_bytes = path.into_bytes();
        if string_bytes.len() > MAX_PATH_LENGTH {
            return Err(());
        }
        self.len = string_bytes.len() as u16;
        self.path[..self.len as usize].copy_from_slice(&string_bytes);
        Ok(())
    }

    pub fn get_path(&self) -> Result<String, alloc::string::FromUtf8Error> {
        let vec = self.path[..self.len as usize].to_vec();
        String::from_utf8(vec)
    }
}

#[derive(Copy, Debug, Clone, PartialEq, Eq, Pod, Zeroable)]
#[repr(C)]
pub struct OpenResponse {
    pub fd: u32,
}

impl OpenResponse {
    pub fn new(fd: u32) -> Self {
        Self { fd }
    }
}


#[derive(Copy, Debug, Clone, PartialEq, Eq, Pod, Zeroable)]
#[repr(C)]
pub struct CloseRequest {
    id: u8,
    _pad: [u8; 3],
    pub fd: u32,
}

impl CloseRequest {
    pub fn new(fd: u32) -> Self {
        Self {
            id: FileCmd::Close as u8,
            _pad: [0; 3],
            fd,
        }
    }
}
