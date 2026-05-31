#![no_std]

extern crate alloc;
pub const MAX_INPUT_LENGTH: usize = 1024;
pub mod ocall;
pub mod ecall {
    #[derive(Debug, PartialEq, Eq, Clone, Copy)]
    #[repr(u32)]
    pub enum CID {
        Ping,
        RunWasm,
        LogLevel,
    }

    #[derive(Debug, PartialEq, Eq, Clone, Copy)]
    #[repr(u8)]
    pub enum LogLevel {
        Debug = 0,
        Info = 1,
        Warn = 2,
        Error = 3,
        Off = 4,
    }
}
