use bytemuck::{Pod, Zeroable};
use num_enum::TryFromPrimitive;

#[derive(Debug, PartialEq, Eq, Clone, Copy, TryFromPrimitive)]
#[repr(u8)]
pub enum NetCmd {
    ListenerBind,
    ListenerAccept,
    ListenerClose,
    SocketRead,
    SocketWrite,
    SocketClose,
    LocalAddr,
    Shutdown,
}

#[derive(Copy, Clone, Debug, PartialEq, Pod, Zeroable)]
#[repr(C)]
pub struct ListenerBindRequest {
    id: u8,
    _pad: [u8; 3],
    pub ip_socket_addr: IpSocketAddress,
}

impl ListenerBindRequest {
    pub fn new(ip_socket_addr: IpSocketAddress) -> Self {
        Self {
            id: NetCmd::ListenerBind as u8,
            _pad: [0; 3],
            ip_socket_addr,
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Pod, Zeroable)]
#[repr(C)]
pub struct ListenerBindResponse {
    error: u8,
}

impl ListenerBindResponse {
    pub fn new(error: NetError) -> Self {
        Self { error: error as u8 }
    }

    pub fn get(&self) -> NetError {
        self.error.try_into().expect("illegal error value")
    }

    pub fn set(&mut self, error: NetError) {
        self.error = error as u8;
    }
}

#[derive(Default, Copy, Clone, Debug, PartialEq, Zeroable)]
#[repr(C)]
pub struct IpSocketAddress {
    pub port: u16,
    pub ipv4: (u8, u8, u8, u8),
}

unsafe impl Pod for IpSocketAddress {}

#[derive(Copy, Clone, Debug, PartialEq, Pod, Zeroable)]
#[repr(C)]
pub struct ListenerAcceptRequest {
    id: u8,
}

impl ListenerAcceptRequest {
    pub fn new() -> Self {
        Self {
            id: NetCmd::ListenerAccept as u8,
        }
    }
}

#[derive(Default, Copy, Clone, Debug, PartialEq, Pod, Zeroable)]
#[repr(C)]
pub struct ListenerAcceptResponse {
    pub handle: u32,
    /// the remote address
    pub ip_socket_addr: IpSocketAddress,
    // Whether we actually accepted the connection or got
    // WouldBlock
    error: u8,
    _pad: u8,
}

impl ListenerAcceptResponse {
    pub fn new(handle: u32, ip_socket_addr: IpSocketAddress) -> Self {
        Self {
            handle,
            ip_socket_addr,
            error: NetError::Success as u8,
            _pad: 0,
        }
    }

    pub fn error(&self) -> NetError {
        self.error.try_into().expect("illegal error value")
    }

    pub fn set_error(&mut self, error: NetError) {
        self.error = error as u8;
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Pod, Zeroable)]
#[repr(C)]
pub struct LocalAddrRequest {
    id: u8,
}

impl LocalAddrRequest {
    pub fn new() -> Self {
        Self {
            id: NetCmd::LocalAddr as u8,
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Pod, Zeroable)]
#[repr(C)]
pub struct LocalAddrResponse {
    pub ip_socket_addr: IpSocketAddress,
    error: u8,
    _pad: u8,
}

impl LocalAddrResponse {
    pub fn new(ip_socket_addr: IpSocketAddress) -> Self {
        Self { ip_socket_addr, error: NetError::Success as u8, _pad: 0 }
    }

    pub fn error(&self) -> NetError {
        self.error.try_into().expect("illegal error value")
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Pod, Zeroable)]
#[repr(C)]
pub struct ShutdownRequest {
    id: u8,
    ty: u8, // ShutdownType
    _pad: u16,
    pub handle: u32,
}

impl ShutdownRequest {
    pub fn new(handle: u32, ty: ShutdownType) -> Self {
        Self {
            id: NetCmd::Shutdown as u8,
            ty: ty as u8,
            _pad: 0,
            handle,
        }
    }

    pub fn get_type(&self) -> ShutdownType {
        self.ty.try_into().expect("illegal shutdown type")
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, TryFromPrimitive)]
#[repr(u8)]
pub enum ShutdownType {
    Receive,
    Send,
    Both,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, TryFromPrimitive)]
#[repr(u8)]
pub enum NetError {
    Success,
    AddrInUse,
    NotBound,
    WouldBlock,
}
