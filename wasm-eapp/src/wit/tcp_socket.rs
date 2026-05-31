use alloc::format;
use shared::ocall::CID as oCID;
use shared::ocall::net::*;
use wasi::sockets::network::Ipv4SocketAddress;

use super::*;
use crate::log_error;
use crate::log_info;
use crate::log_warn;
use crate::ocall_bytemuck;
use crate::print_error;
use crate::wasi::sockets::tcp::Duration;
use crate::wasi::sockets::tcp::ErrorCode;
use crate::wasi::sockets::tcp::InputStream;
use crate::wasi::sockets::tcp::IpAddressFamily;
use crate::wasi::sockets::tcp::IpSocketAddress as WasiIpSocketAddress;
use crate::wasi::sockets::tcp::Network;
use crate::wasi::sockets::tcp::OutputStream;
use crate::wasi::sockets::tcp::Pollable;
use crate::wasi::sockets::tcp::ShutdownType as WasiShutdownType;

#[derive(Clone, Debug)]
pub struct TcpSocket {
    address_family: IpAddressFamily,
    remote_addr: Option<WasiIpSocketAddress>,
    stream_handle: Option<u32>,
}

impl TcpSocket {
    pub fn new(address_family: IpAddressFamily) -> Self {
        Self {
            address_family,
            remote_addr: None,
            stream_handle: None,
        }
    }

    pub fn set_remote_addr(&mut self, remote_addr: WasiIpSocketAddress) {
        self.remote_addr = Some(remote_addr);
    }
}

impl wasi::sockets::tcp::Host for Host {}
impl wasi::sockets::tcp::HostTcpSocket for Host {
    #[doc = " Bind the socket to a specific network on the provided IP address and port."]
    #[doc = " "]
    #[doc = " If the IP address is zero (`0.0.0.0` in IPv4, `::` in IPv6), it is left to the implementation to decide which"]
    #[doc = " network interface(s) to bind to."]
    #[doc = " If the TCP/UDP port is zero, the socket will be bound to a random free port."]
    #[doc = " "]
    #[doc = " Bind can be attempted multiple times on the same socket, even with"]
    #[doc = " different arguments on each iteration. But never concurrently and"]
    #[doc = " only as long as the previous bind failed. Once a bind succeeds, the"]
    #[doc = " binding can\'t be changed anymore."]
    #[doc = " "]
    #[doc = " # Typical errors"]
    #[doc = " - `invalid-argument`:          The `local-address` has the wrong address family. (EAFNOSUPPORT, EFAULT on Windows)"]
    #[doc = " - `invalid-argument`:          `local-address` is not a unicast address. (EINVAL)"]
    #[doc = " - `invalid-argument`:          `local-address` is an IPv4-mapped IPv6 address. (EINVAL)"]
    #[doc = " - `invalid-state`:             The socket is already bound. (EINVAL)"]
    #[doc = " - `address-in-use`:            No ephemeral ports available. (EADDRINUSE, ENOBUFS on Windows)"]
    #[doc = " - `address-in-use`:            Address is already in use. (EADDRINUSE)"]
    #[doc = " - `address-not-bindable`:      `local-address` is not an address that the `network` can bind to. (EADDRNOTAVAIL)"]
    #[doc = " - `not-in-progress`:           A `bind` operation is not in progress."]
    #[doc = " - `would-block`:               Can\'t finish the operation, it is still in progress. (EWOULDBLOCK, EAGAIN)"]
    #[doc = " "]
    #[doc = " # Implementors note"]
    #[doc = " When binding to a non-zero port, this bind operation shouldn\'t be affected by the TIME_WAIT"]
    #[doc = " state of a recently closed socket on the same local address. In practice this means that the SO_REUSEADDR"]
    #[doc = " socket option should be set implicitly on all platforms, except on Windows where this is the default behavior"]
    #[doc = " and SO_REUSEADDR performs something different entirely."]
    #[doc = " "]
    #[doc = " Unlike in POSIX, in WASI the bind operation is async. This enables"]
    #[doc = " interactive WASI hosts to inject permission prompts. Runtimes that"]
    #[doc = " don\'t want to make use of this ability can simply call the native"]
    #[doc = " `bind` as part of either `start-bind` or `finish-bind`."]
    #[doc = " "]
    #[doc = " # References"]
    #[doc = " - <https://pubs.opengroup.org/onlinepubs/9699919799/functions/bind.html>"]
    #[doc = " - <https://man7.org/linux/man-pages/man2/bind.2.html>"]
    #[doc = " - <https://learn.microsoft.com/en-us/windows/win32/api/winsock/nf-winsock-bind>"]
    #[doc = " - <https://man.freebsd.org/cgi/man.cgi?query=bind&sektion=2&format=html>"]
    fn start_bind(
        &mut self,
        self_: wasmtime::component::Resource<TcpSocket>,
        network: wasmtime::component::Resource<Network>,
        local_address: WasiIpSocketAddress,
    ) -> Result<(), ErrorCode> {
        log_debug("start_bind");

        if network.rep() != 4 {
            log_warn("ignoring special network, using default one");
        };

        match self.ctx.resources.get(self_.rep() as usize) {
            Some(Resource::TcpSocket(socket)) => {
                if socket.address_family != IpAddressFamily::Ipv4 {
                    log_error("only supporting IPv4");
                    return Err(ErrorCode::NotSupported);
                }
            }
            _ => return Err(ErrorCode::InvalidState),
        }

        let ip_socket_addr = match local_address {
            wasi::sockets::network::IpSocketAddress::Ipv4(ipv4_socket_address) => IpSocketAddress {
                port: ipv4_socket_address.port,
                ipv4: ipv4_socket_address.address,
            },
            wasi::sockets::network::IpSocketAddress::Ipv6(ipv6_socket_address) => {
                log_error("IPv6 is not supported");
                return Err(ErrorCode::NotSupported);
            }
        };

        let response: ListenerBindResponse =
            ocall_bytemuck(oCID::Net, &ListenerBindRequest::new(ip_socket_addr))
                .expect("ocall failed");

        match response.get() {
            NetError::Success => log_info(&format!("listening on {local_address:?}")),
            NetError::AddrInUse => {
                log_warn(&format!("address {local_address:?} is already in use"));
                return Err(ErrorCode::AddressInUse);
            }
            _ => {
                log_error("unexpected error while binding");
                panic!()
            }
        };

        Ok(())
    }

    fn finish_bind(
        &mut self,
        self_: wasmtime::component::Resource<TcpSocket>,
    ) -> Result<(), ErrorCode> {
        log_debug("finish_bind");
        // start_bind already did binding, don't do anything here
        Ok(())
    }

    #[doc = " Connect to a remote endpoint."]
    #[doc = " "]
    #[doc = " On success:"]
    #[doc = " - the socket is transitioned into the `connected` state."]
    #[doc = " - a pair of streams is returned that can be used to read & write to the connection"]
    #[doc = " "]
    #[doc = " After a failed connection attempt, the socket will be in the `closed`"]
    #[doc = " state and the only valid action left is to `drop` the socket. A single"]
    #[doc = " socket can not be used to connect more than once."]
    #[doc = " "]
    #[doc = " # Typical errors"]
    #[doc = " - `invalid-argument`:          The `remote-address` has the wrong address family. (EAFNOSUPPORT)"]
    #[doc = " - `invalid-argument`:          `remote-address` is not a unicast address. (EINVAL, ENETUNREACH on Linux, EAFNOSUPPORT on MacOS)"]
    #[doc = " - `invalid-argument`:          `remote-address` is an IPv4-mapped IPv6 address. (EINVAL, EADDRNOTAVAIL on Illumos)"]
    #[doc = " - `invalid-argument`:          The IP address in `remote-address` is set to INADDR_ANY (`0.0.0.0` / `::`). (EADDRNOTAVAIL on Windows)"]
    #[doc = " - `invalid-argument`:          The port in `remote-address` is set to 0. (EADDRNOTAVAIL on Windows)"]
    #[doc = " - `invalid-argument`:          The socket is already attached to a different network. The `network` passed to `connect` must be identical to the one passed to `bind`."]
    #[doc = " - `invalid-state`:             The socket is already in the `connected` state. (EISCONN)"]
    #[doc = " - `invalid-state`:             The socket is already in the `listening` state. (EOPNOTSUPP, EINVAL on Windows)"]
    #[doc = " - `timeout`:                   Connection timed out. (ETIMEDOUT)"]
    #[doc = " - `connection-refused`:        The connection was forcefully rejected. (ECONNREFUSED)"]
    #[doc = " - `connection-reset`:          The connection was reset. (ECONNRESET)"]
    #[doc = " - `connection-aborted`:        The connection was aborted. (ECONNABORTED)"]
    #[doc = " - `remote-unreachable`:        The remote address is not reachable. (EHOSTUNREACH, EHOSTDOWN, ENETUNREACH, ENETDOWN, ENONET)"]
    #[doc = " - `address-in-use`:            Tried to perform an implicit bind, but there were no ephemeral ports available. (EADDRINUSE, EADDRNOTAVAIL on Linux, EAGAIN on BSD)"]
    #[doc = " - `not-in-progress`:           A connect operation is not in progress."]
    #[doc = " - `would-block`:               Can\'t finish the operation, it is still in progress. (EWOULDBLOCK, EAGAIN)"]
    #[doc = " "]
    #[doc = " # Implementors note"]
    #[doc = " The POSIX equivalent of `start-connect` is the regular `connect` syscall."]
    #[doc = " Because all WASI sockets are non-blocking this is expected to return"]
    #[doc = " EINPROGRESS, which should be translated to `ok()` in WASI."]
    #[doc = " "]
    #[doc = " The POSIX equivalent of `finish-connect` is a `poll` for event `POLLOUT`"]
    #[doc = " with a timeout of 0 on the socket descriptor. Followed by a check for"]
    #[doc = " the `SO_ERROR` socket option, in case the poll signaled readiness."]
    #[doc = " "]
    #[doc = " # References"]
    #[doc = " - <https://pubs.opengroup.org/onlinepubs/9699919799/functions/connect.html>"]
    #[doc = " - <https://man7.org/linux/man-pages/man2/connect.2.html>"]
    #[doc = " - <https://learn.microsoft.com/en-us/windows/win32/api/winsock2/nf-winsock2-connect>"]
    #[doc = " - <https://man.freebsd.org/cgi/man.cgi?connect>"]
    fn start_connect(
        &mut self,
        self_: wasmtime::component::Resource<TcpSocket>,
        network: wasmtime::component::Resource<Network>,
        remote_address: WasiIpSocketAddress,
    ) -> Result<(), ErrorCode> {
        log_warn("start_connect");
        todo!()
    }

    fn finish_connect(
        &mut self,
        self_: wasmtime::component::Resource<TcpSocket>,
    ) -> Result<
        (
            wasmtime::component::Resource<InputStream>,
            wasmtime::component::Resource<OutputStream>,
        ),
        ErrorCode,
    > {
        log_warn("finish_connect");
        todo!()
    }

    #[doc = " Start listening for new connections."]
    #[doc = " "]
    #[doc = " Transitions the socket into the `listening` state."]
    #[doc = " "]
    #[doc = " Unlike POSIX, the socket must already be explicitly bound."]
    #[doc = " "]
    #[doc = " # Typical errors"]
    #[doc = " - `invalid-state`:             The socket is not bound to any local address. (EDESTADDRREQ)"]
    #[doc = " - `invalid-state`:             The socket is already in the `connected` state. (EISCONN, EINVAL on BSD)"]
    #[doc = " - `invalid-state`:             The socket is already in the `listening` state."]
    #[doc = " - `address-in-use`:            Tried to perform an implicit bind, but there were no ephemeral ports available. (EADDRINUSE)"]
    #[doc = " - `not-in-progress`:           A listen operation is not in progress."]
    #[doc = " - `would-block`:               Can\'t finish the operation, it is still in progress. (EWOULDBLOCK, EAGAIN)"]
    #[doc = " "]
    #[doc = " # Implementors note"]
    #[doc = " Unlike in POSIX, in WASI the listen operation is async. This enables"]
    #[doc = " interactive WASI hosts to inject permission prompts. Runtimes that"]
    #[doc = " don\'t want to make use of this ability can simply call the native"]
    #[doc = " `listen` as part of either `start-listen` or `finish-listen`."]
    #[doc = " "]
    #[doc = " # References"]
    #[doc = " - <https://pubs.opengroup.org/onlinepubs/9699919799/functions/listen.html>"]
    #[doc = " - <https://man7.org/linux/man-pages/man2/listen.2.html>"]
    #[doc = " - <https://learn.microsoft.com/en-us/windows/win32/api/winsock2/nf-winsock2-listen>"]
    #[doc = " - <https://man.freebsd.org/cgi/man.cgi?query=listen&sektion=2>"]
    fn start_listen(
        &mut self,
        self_: wasmtime::component::Resource<TcpSocket>,
    ) -> Result<(), ErrorCode> {
        log_warn("start_listen");
        Ok(())
    }

    fn finish_listen(
        &mut self,
        self_: wasmtime::component::Resource<TcpSocket>,
    ) -> Result<(), ErrorCode> {
        log_debug("finish_listen");
        // Did everyting in start_listen already
        Ok(())
    }

    #[doc = " Accept a new client socket."]
    #[doc = " "]
    #[doc = " The returned socket is bound and in the `connected` state. The following properties are inherited from the listener socket:"]
    #[doc = " - `address-family`"]
    #[doc = " - `keep-alive-enabled`"]
    #[doc = " - `keep-alive-idle-time`"]
    #[doc = " - `keep-alive-interval`"]
    #[doc = " - `keep-alive-count`"]
    #[doc = " - `hop-limit`"]
    #[doc = " - `receive-buffer-size`"]
    #[doc = " - `send-buffer-size`"]
    #[doc = " "]
    #[doc = " On success, this function returns the newly accepted client socket along with"]
    #[doc = " a pair of streams that can be used to read & write to the connection."]
    #[doc = " "]
    #[doc = " # Typical errors"]
    #[doc = " - `invalid-state`:      Socket is not in the `listening` state. (EINVAL)"]
    #[doc = " - `would-block`:        No pending connections at the moment. (EWOULDBLOCK, EAGAIN)"]
    #[doc = " - `connection-aborted`: An incoming connection was pending, but was terminated by the client before this listener could accept it. (ECONNABORTED)"]
    #[doc = " - `new-socket-limit`:   The new socket resource could not be created because of a system limit. (EMFILE, ENFILE)"]
    #[doc = " "]
    #[doc = " # References"]
    #[doc = " - <https://pubs.opengroup.org/onlinepubs/9699919799/functions/accept.html>"]
    #[doc = " - <https://man7.org/linux/man-pages/man2/accept.2.html>"]
    #[doc = " - <https://learn.microsoft.com/en-us/windows/win32/api/winsock2/nf-winsock2-accept>"]
    #[doc = " - <https://man.freebsd.org/cgi/man.cgi?query=accept&sektion=2>"]
    fn accept(
        &mut self,
        self_: wasmtime::component::Resource<TcpSocket>,
    ) -> Result<
        (
            wasmtime::component::Resource<TcpSocket>,
            wasmtime::component::Resource<InputStream>,
            wasmtime::component::Resource<OutputStream>,
        ),
        ErrorCode,
    > {
        log_debug("accepting new connection");

        let response: ListenerAcceptResponse =
            ocall_bytemuck(oCID::Net, &ListenerAcceptRequest::new()).expect("ocall failed");

        match response.error() {
            shared::ocall::net::NetError::Success => (),
            shared::ocall::net::NetError::WouldBlock => return Err(ErrorCode::WouldBlock),
            _ => {
                print_error(&format!(
                    "unexpected error {:?} while trying to accept connection",
                    response.error()
                ));
                panic!()
            }
        }

        let new_socket = self.ctx.add_tcp_socket(IpAddressFamily::Ipv4);
        if let Some(Resource::TcpSocket(tcp_socket)) =
            self.ctx.resources.get_mut(new_socket as usize)
        {
            tcp_socket.set_remote_addr(WasiIpSocketAddress::Ipv4(
                wasi::sockets::network::Ipv4SocketAddress {
                    port: response.ip_socket_addr.port,
                    address: response.ip_socket_addr.ipv4,
                },
            ));
            tcp_socket.stream_handle = Some(response.handle);
        }
        Ok((
            wasmtime::component::Resource::new_own(new_socket),
            wasmtime::component::Resource::new_own(self.ctx.add_in_stream(response.handle)),
            wasmtime::component::Resource::new_own(self.ctx.add_out_stream(response.handle)),
        ))
    }

    #[doc = " Get the bound local address."]
    #[doc = " "]
    #[doc = " POSIX mentions:"]
    #[doc = " > If the socket has not been bound to a local name, the value"]
    #[doc = " > stored in the object pointed to by `address` is unspecified."]
    #[doc = " "]
    #[doc = " WASI is stricter and requires `local-address` to return `invalid-state` when the socket hasn\'t been bound yet."]
    #[doc = " "]
    #[doc = " # Typical errors"]
    #[doc = " - `invalid-state`: The socket is not bound to any local address."]
    #[doc = " "]
    #[doc = " # References"]
    #[doc = " - <https://pubs.opengroup.org/onlinepubs/9699919799/functions/getsockname.html>"]
    #[doc = " - <https://man7.org/linux/man-pages/man2/getsockname.2.html>"]
    #[doc = " - <https://learn.microsoft.com/en-us/windows/win32/api/winsock/nf-winsock-getsockname>"]
    #[doc = " - <https://man.freebsd.org/cgi/man.cgi?getsockname>"]
    fn local_address(
        &mut self,
        self_: wasmtime::component::Resource<TcpSocket>,
    ) -> Result<WasiIpSocketAddress, ErrorCode> {
        log_debug("local_address");

        match self.ctx.resources.get(self_.rep() as usize) {
            Some(Resource::TcpSocket(_)) => {}
            _ => {
                log_warn("trying to get local address of non-tcp-socket resource");
                panic!()
            }
        };

        let response: LocalAddrResponse =
            ocall_bytemuck(oCID::Net, &LocalAddrRequest::new()).expect("ocall failed");

        match response.error() {
            NetError::Success => (),
            _ => {
                log_warn(&format!(
                    "TODO handle error {:?} while getting local address",
                    response.error()
                ));
            }
        };

        Ok(WasiIpSocketAddress::Ipv4(Ipv4SocketAddress {
            port: response.ip_socket_addr.port,
            address: response.ip_socket_addr.ipv4,
        }))
    }

    #[doc = " Get the remote address."]
    #[doc = " "]
    #[doc = " # Typical errors"]
    #[doc = " - `invalid-state`: The socket is not connected to a remote address. (ENOTCONN)"]
    #[doc = " "]
    #[doc = " # References"]
    #[doc = " - <https://pubs.opengroup.org/onlinepubs/9699919799/functions/getpeername.html>"]
    #[doc = " - <https://man7.org/linux/man-pages/man2/getpeername.2.html>"]
    #[doc = " - <https://learn.microsoft.com/en-us/windows/win32/api/winsock/nf-winsock-getpeername>"]
    #[doc = " - <https://man.freebsd.org/cgi/man.cgi?query=getpeername&sektion=2&n=1>"]
    fn remote_address(
        &mut self,
        self_: wasmtime::component::Resource<TcpSocket>,
    ) -> Result<WasiIpSocketAddress, ErrorCode> {
        log_debug("remote_address");
        match self.ctx.resources.get(self_.rep() as usize) {
            Some(Resource::TcpSocket(socket)) => {
                if let Some(remote_addr) = socket.remote_addr {
                    Ok(remote_addr)
                } else {
                    Err(ErrorCode::InvalidState)
                }
            }
            _ => {
                log_warn("trying to get remote address of non-tcp-socket resource");
                panic!()
            }
        }
    }

    #[doc = " Whether the socket is in the `listening` state."]
    #[doc = " "]
    #[doc = " Equivalent to the SO_ACCEPTCONN socket option."]
    fn is_listening(&mut self, self_: wasmtime::component::Resource<TcpSocket>) -> bool {
        log_warn("is_listening");
        todo!()
    }

    #[doc = " Whether this is a IPv4 or IPv6 socket."]
    #[doc = " "]
    #[doc = " Equivalent to the SO_DOMAIN socket option."]
    fn address_family(
        &mut self,
        self_: wasmtime::component::Resource<TcpSocket>,
    ) -> IpAddressFamily {
        log_warn("address_family");
        todo!()
    }

    #[doc = " Hints the desired listen queue size. Implementations are free to ignore this."]
    #[doc = " "]
    #[doc = " If the provided value is 0, an `invalid-argument` error is returned."]
    #[doc = " Any other value will never cause an error, but it might be silently clamped and/or rounded."]
    #[doc = " "]
    #[doc = " # Typical errors"]
    #[doc = " - `not-supported`:        (set) The platform does not support changing the backlog size after the initial listen."]
    #[doc = " - `invalid-argument`:     (set) The provided value was 0."]
    #[doc = " - `invalid-state`:        (set) The socket is in the `connect-in-progress` or `connected` state."]
    fn set_listen_backlog_size(
        &mut self,
        self_: wasmtime::component::Resource<TcpSocket>,
        value: u64,
    ) -> Result<(), ErrorCode> {
        log_debug("set_listen_backlog_size");
        // I'm free to ignore this, so let's ignore this
        // If I return Err(ErrorCode::NotSupported), the application crashes though
        Ok(())
    }

    #[doc = " Enables or disables keepalive."]
    #[doc = " "]
    #[doc = " The keepalive behavior can be adjusted using:"]
    #[doc = " - `keep-alive-idle-time`"]
    #[doc = " - `keep-alive-interval`"]
    #[doc = " - `keep-alive-count`"]
    #[doc = " These properties can be configured while `keep-alive-enabled` is false, but only come into effect when `keep-alive-enabled` is true."]
    #[doc = " "]
    #[doc = " Equivalent to the SO_KEEPALIVE socket option."]
    fn keep_alive_enabled(
        &mut self,
        self_: wasmtime::component::Resource<TcpSocket>,
    ) -> Result<bool, ErrorCode> {
        log_warn("keep_alive_enabled");
        todo!()
    }

    fn set_keep_alive_enabled(
        &mut self,
        self_: wasmtime::component::Resource<TcpSocket>,
        value: bool,
    ) -> Result<(), ErrorCode> {
        log_warn("set_keep_alive_enabled");
        todo!()
    }

    #[doc = " Amount of time the connection has to be idle before TCP starts sending keepalive packets."]
    #[doc = " "]
    #[doc = " If the provided value is 0, an `invalid-argument` error is returned."]
    #[doc = " Any other value will never cause an error, but it might be silently clamped and/or rounded."]
    #[doc = " I.e. after setting a value, reading the same setting back may return a different value."]
    #[doc = " "]
    #[doc = " Equivalent to the TCP_KEEPIDLE socket option. (TCP_KEEPALIVE on MacOS)"]
    #[doc = " "]
    #[doc = " # Typical errors"]
    #[doc = " - `invalid-argument`:     (set) The provided value was 0."]
    fn keep_alive_idle_time(
        &mut self,
        self_: wasmtime::component::Resource<TcpSocket>,
    ) -> Result<Duration, ErrorCode> {
        log_warn("keep_alive_idle_time");
        todo!()
    }

    fn set_keep_alive_idle_time(
        &mut self,
        self_: wasmtime::component::Resource<TcpSocket>,
        value: Duration,
    ) -> Result<(), ErrorCode> {
        log_warn("set_keep_alive_idle_time");
        todo!()
    }

    #[doc = " The time between keepalive packets."]
    #[doc = " "]
    #[doc = " If the provided value is 0, an `invalid-argument` error is returned."]
    #[doc = " Any other value will never cause an error, but it might be silently clamped and/or rounded."]
    #[doc = " I.e. after setting a value, reading the same setting back may return a different value."]
    #[doc = " "]
    #[doc = " Equivalent to the TCP_KEEPINTVL socket option."]
    #[doc = " "]
    #[doc = " # Typical errors"]
    #[doc = " - `invalid-argument`:     (set) The provided value was 0."]
    fn keep_alive_interval(
        &mut self,
        self_: wasmtime::component::Resource<TcpSocket>,
    ) -> Result<Duration, ErrorCode> {
        log_warn("keep_alive_interval");
        todo!()
    }

    fn set_keep_alive_interval(
        &mut self,
        self_: wasmtime::component::Resource<TcpSocket>,
        value: Duration,
    ) -> Result<(), ErrorCode> {
        log_warn("set_keep_alive_interval");
        todo!()
    }

    #[doc = " The maximum amount of keepalive packets TCP should send before aborting the connection."]
    #[doc = " "]
    #[doc = " If the provided value is 0, an `invalid-argument` error is returned."]
    #[doc = " Any other value will never cause an error, but it might be silently clamped and/or rounded."]
    #[doc = " I.e. after setting a value, reading the same setting back may return a different value."]
    #[doc = " "]
    #[doc = " Equivalent to the TCP_KEEPCNT socket option."]
    #[doc = " "]
    #[doc = " # Typical errors"]
    #[doc = " - `invalid-argument`:     (set) The provided value was 0."]
    fn keep_alive_count(
        &mut self,
        self_: wasmtime::component::Resource<TcpSocket>,
    ) -> Result<u32, ErrorCode> {
        log_warn("keep_alive_count");
        todo!()
    }

    fn set_keep_alive_count(
        &mut self,
        self_: wasmtime::component::Resource<TcpSocket>,
        value: u32,
    ) -> Result<(), ErrorCode> {
        log_warn("set_keep_alive_count");
        todo!()
    }

    #[doc = " Equivalent to the IP_TTL & IPV6_UNICAST_HOPS socket options."]
    #[doc = " "]
    #[doc = " If the provided value is 0, an `invalid-argument` error is returned."]
    #[doc = " "]
    #[doc = " # Typical errors"]
    #[doc = " - `invalid-argument`:     (set) The TTL value must be 1 or higher."]
    fn hop_limit(
        &mut self,
        self_: wasmtime::component::Resource<TcpSocket>,
    ) -> Result<u8, ErrorCode> {
        log_warn("hop_limit");
        todo!()
    }

    fn set_hop_limit(
        &mut self,
        self_: wasmtime::component::Resource<TcpSocket>,
        value: u8,
    ) -> Result<(), ErrorCode> {
        log_warn("set_hop_limit");
        todo!()
    }

    #[doc = " The kernel buffer space reserved for sends/receives on this socket."]
    #[doc = " "]
    #[doc = " If the provided value is 0, an `invalid-argument` error is returned."]
    #[doc = " Any other value will never cause an error, but it might be silently clamped and/or rounded."]
    #[doc = " I.e. after setting a value, reading the same setting back may return a different value."]
    #[doc = " "]
    #[doc = " Equivalent to the SO_RCVBUF and SO_SNDBUF socket options."]
    #[doc = " "]
    #[doc = " # Typical errors"]
    #[doc = " - `invalid-argument`:     (set) The provided value was 0."]
    fn receive_buffer_size(
        &mut self,
        self_: wasmtime::component::Resource<TcpSocket>,
    ) -> Result<u64, ErrorCode> {
        log_warn("receive_buffer_size");
        todo!()
    }

    fn set_receive_buffer_size(
        &mut self,
        self_: wasmtime::component::Resource<TcpSocket>,
        value: u64,
    ) -> Result<(), ErrorCode> {
        log_warn("set_receive_buffer_size");
        todo!()
    }

    fn send_buffer_size(
        &mut self,
        self_: wasmtime::component::Resource<TcpSocket>,
    ) -> Result<u64, ErrorCode> {
        log_warn("send_buffer_size");
        todo!()
    }

    fn set_send_buffer_size(
        &mut self,
        self_: wasmtime::component::Resource<TcpSocket>,
        value: u64,
    ) -> Result<(), ErrorCode> {
        log_warn("set_send_buffer_size");
        todo!()
    }

    #[doc = " Create a `pollable` which can be used to poll for, or block on,"]
    #[doc = " completion of any of the asynchronous operations of this socket."]
    #[doc = " "]
    #[doc = " When `finish-bind`, `finish-listen`, `finish-connect` or `accept`"]
    #[doc = " return `error(would-block)`, this pollable can be used to wait for"]
    #[doc = " their success or failure, after which the method can be retried."]
    #[doc = " "]
    #[doc = " The pollable is not limited to the async operation that happens to be"]
    #[doc = " in progress at the time of calling `subscribe` (if any). Theoretically,"]
    #[doc = " `subscribe` only has to be called once per socket and can then be"]
    #[doc = " (re)used for the remainder of the socket\'s lifetime."]
    #[doc = " "]
    #[doc = " See <https://github.com/WebAssembly/wasi-sockets/blob/main/TcpSocketOperationalSemantics.md#pollable-readiness>"]
    #[doc = " for more information."]
    #[doc = " "]
    #[doc = " Note: this function is here for WASI 0.2 only."]
    #[doc = " It\'s planned to be removed when `future` is natively supported in Preview3."]
    fn subscribe(
        &mut self,
        self_: wasmtime::component::Resource<TcpSocket>,
    ) -> wasmtime::component::Resource<Pollable> {
        log_debug("subscribe TCP socket");
        // Not sure if I can completely avoid asynchronous functions.
        // Just return a handle to the TCP socket itself atm
        wasmtime::component::Resource::new_own(self_.rep())
    }

    #[doc = " Initiate a graceful shutdown."]
    #[doc = " "]
    #[doc = " - `receive`: The socket is not expecting to receive any data from"]
    #[doc = "   the peer. The `input-stream` associated with this socket will be"]
    #[doc = "   closed. Any data still in the receive queue at time of calling"]
    #[doc = "   this method will be discarded."]
    #[doc = " - `send`: The socket has no more data to send to the peer. The `output-stream`"]
    #[doc = "   associated with this socket will be closed and a FIN packet will be sent."]
    #[doc = " - `both`: Same effect as `receive` & `send` combined."]
    #[doc = " "]
    #[doc = " This function is idempotent; shutting down a direction more than once"]
    #[doc = " has no effect and returns `ok`."]
    #[doc = " "]
    #[doc = " The shutdown function does not close (drop) the socket."]
    #[doc = " "]
    #[doc = " # Typical errors"]
    #[doc = " - `invalid-state`: The socket is not in the `connected` state. (ENOTCONN)"]
    #[doc = " "]
    #[doc = " # References"]
    #[doc = " - <https://pubs.opengroup.org/onlinepubs/9699919799/functions/shutdown.html>"]
    #[doc = " - <https://man7.org/linux/man-pages/man2/shutdown.2.html>"]
    #[doc = " - <https://learn.microsoft.com/en-us/windows/win32/api/winsock/nf-winsock-shutdown>"]
    #[doc = " - <https://man.freebsd.org/cgi/man.cgi?query=shutdown&sektion=2>"]
    fn shutdown(
        &mut self,
        self_: wasmtime::component::Resource<TcpSocket>,
        shutdown_type: WasiShutdownType,
    ) -> Result<(), ErrorCode> {
        log_debug("shutdown");
        let handle = match self.ctx.resources.get(self_.rep() as usize) {
            Some(Resource::TcpSocket(socket)) => match socket.stream_handle {
                Some(h) => h,
                None => {
                    log_debug("trying to shutdown unbound socket");
                    return Err(ErrorCode::InvalidState);
                }
            },
            _ => {
                log_warn("trying to shutdown non-tcp-socket resource");
                panic!()
            }
        };

        log_debug(&format!(
            "shutting down {shutdown_type:?} channel of stream {handle}"
        ));

        let _: () = ocall_bytemuck(
            oCID::Net,
            &ShutdownRequest::new(handle, shutdown_type.into()),
        )
        .expect("ocall failed");

        // TODO send errors and also handle them
        Ok(())
    }

    fn drop(&mut self, rep: wasmtime::component::Resource<TcpSocket>) -> wasmtime::Result<()> {
        log_warn("dropping socket (not doing anyting)");
        Ok(())
    }
}

impl wasi::sockets::tcp_create_socket::Host for Host {
    #[doc = " Create a new TCP socket."]
    #[doc = " "]
    #[doc = " Similar to `socket(AF_INET or AF_INET6, SOCK_STREAM, IPPROTO_TCP)` in POSIX."]
    #[doc = " On IPv6 sockets, IPV6_V6ONLY is enabled by default and can\'t be configured otherwise."]
    #[doc = " "]
    #[doc = " This function does not require a network capability handle. This is considered to be safe because"]
    #[doc = " at time of creation, the socket is not bound to any `network` yet. Up to the moment `bind`/`connect`"]
    #[doc = " is called, the socket is effectively an in-memory configuration object, unable to communicate with the outside world."]
    #[doc = " "]
    #[doc = " All sockets are non-blocking. Use the wasi-poll interface to block on asynchronous operations."]
    #[doc = " "]
    #[doc = " # Typical errors"]
    #[doc = " - `not-supported`:     The specified `address-family` is not supported. (EAFNOSUPPORT)"]
    #[doc = " - `new-socket-limit`:  The new socket resource could not be created because of a system limit. (EMFILE, ENFILE)"]
    #[doc = " "]
    #[doc = " # References"]
    #[doc = " - <https://pubs.opengroup.org/onlinepubs/9699919799/functions/socket.html>"]
    #[doc = " - <https://man7.org/linux/man-pages/man2/socket.2.html>"]
    #[doc = " - <https://learn.microsoft.com/en-us/windows/win32/api/winsock2/nf-winsock2-wsasocketw>"]
    #[doc = " - <https://man.freebsd.org/cgi/man.cgi?query=socket&sektion=2>"]
    fn create_tcp_socket(
        &mut self,
        address_family: IpAddressFamily,
    ) -> Result<wasmtime::component::Resource<TcpSocket>, ErrorCode> {
        log_debug("create_tcp_socket");
        Ok(wasmtime::component::Resource::new_own(
            self.ctx.add_tcp_socket(address_family),
        ))
    }
}

impl From<WasiShutdownType> for ShutdownType {
    fn from(value: WasiShutdownType) -> Self {
        match value {
            WasiShutdownType::Receive => ShutdownType::Receive,
            WasiShutdownType::Send => ShutdownType::Send,
            WasiShutdownType::Both => ShutdownType::Both,
        }
    }
}
