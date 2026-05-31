#![allow(unused_variables)]
use crate::Host;
use crate::log_debug;
use crate::wasi::cli::terminal_input::TerminalInput;
use crate::wasi::cli::terminal_output::TerminalOutput;

use alloc::vec;
use alloc::vec::Vec;
use wasmtime::component::bindgen;
bindgen!({
    with: {
        "wasi:io/poll/pollable": io::Pollable,
        "wasi:io/streams/input-stream": io::InputStream,
        "wasi:io/streams/output-stream": io::OutputStream,
        "wasi:io/error/error": io::Error,
        "wasi:sockets/tcp/tcp-socket": tcp_socket::TcpSocket,
        "wasi:sockets/udp/incoming-datagram-stream": udp_socket::IncomingDatagramStream,
        "wasi:sockets/udp/outgoing-datagram-stream": udp_socket::OutgoingDatagramStream,
        "wasi:sockets/udp/udp-socket": udp_socket::UdpSocket,
    }
});

/// More or less [this](https://github.com/bytecodealliance/wasmtime/blob/main/crates/wasi-common/src/ctx.rs)
#[derive(Clone, Debug)]
pub(crate) struct WasiCtx {
    resources: Vec<Resource>,
    instant: u64,
}

impl WasiCtx {
    pub fn new() -> Self {
        let mut res = Self {
            resources: vec![],
            instant: 0,
        };

        res.add_in_stream(0);
        res.add_out_stream(1);
        res.add_out_stream(2);
        res.add_fd(3, wasi::filesystem::types::DescriptorType::Directory);
        res.resources.push(Resource::Network);
        res
    }

    pub fn add_fd(&mut self, fd: u32, ty: wasi::filesystem::types::DescriptorType) -> u32 {
        self.resources.push(Resource::FileDescriptor(fd, ty));
        self.resources.len() as u32 - 1
    }

    pub fn add_in_stream(&mut self, fd: u32) -> u32 {
        self.resources
            .push(Resource::InputStream(io::InputStream::new(fd)));
        self.resources.len() as u32 - 1
    }

    pub fn add_out_stream(&mut self, fd: u32) -> u32 {
        self.resources
            .push(Resource::OutputStream(io::OutputStream::new(fd)));
        self.resources.len() as u32 - 1
    }

    pub fn get_instant(&mut self) -> u64 {
        let res = self.instant;
        self.instant += 1;
        res
    }

    pub fn add_tcp_socket(
        &mut self,
        address_family: wasi::sockets::tcp_create_socket::IpAddressFamily,
    ) -> u32 {
        self.resources
            .push(Resource::TcpSocket(tcp_socket::TcpSocket::new(
                address_family,
            )));
        self.resources.len() as u32 - 1
    }

    pub fn add_duration(&mut self, tick: u64) -> u32 {
        self.resources.push(Resource::TimePollable { tick });
        self.resources.len() as u32 - 1
    }
}

#[derive(Clone, Debug)]
enum Resource {
    // This is necessary, as we do not have hashmaps and can't
    // remove resources in the middle of our vector
    Closed,
    FileDescriptor(u32, wasi::filesystem::types::DescriptorType),
    InputStream(io::InputStream),
    OutputStream(io::OutputStream),
    TcpSocket(tcp_socket::TcpSocket),
    Network,
    TimePollable { tick: u64 },
}

mod cli;
mod clocks;
mod fs;
mod instance_network;
mod io;
mod ip_name_lookup;
mod network;
mod preopens;
mod random;
mod tcp_socket;
mod udp_socket;
