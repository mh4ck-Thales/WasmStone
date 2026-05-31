use bytemuck::{Pod, Zeroable};
use num_enum::TryFromPrimitive;

pub mod fs;
pub mod general;
pub mod io;
pub mod net;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
#[repr(u32)]
pub enum CID {
    Print,
    File,
    IO,
    Net,
    General,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, TryFromPrimitive)]
#[repr(u8)]
pub enum PrintCmd {
    Stdout,
    Stderr,
    Error,
    Warn,
    Info,
    Debug,
    I32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Pod, Zeroable, Default)]
#[repr(C)]
pub struct Boolean {
    is_true: u8,
}

impl From<bool> for Boolean {
    fn from(value: bool) -> Self {
        Self {
            is_true: if value { 1 } else { 0 },
        }
    }
}

impl From<Boolean> for bool {
    fn from(value: Boolean) -> Self {
        value.is_true != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bool() {
        let mut b = Boolean::default();
        let tmp: bool = b.into();
        assert!(!tmp);
        b = true.into();
        let tmp: bool = b.into();
        assert!(tmp);
    }
}
