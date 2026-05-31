use super::*;
pub struct IncomingDatagramStream;
pub struct OutgoingDatagramStream;
pub struct UdpSocket;
use crate::log_warn;
use crate::wasi::sockets::ip_name_lookup::Pollable;
use crate::wasi::sockets::network::ErrorCode;
use crate::wasi::sockets::network::Network;
use crate::wasi::sockets::udp::IncomingDatagram;
use crate::wasi::sockets::udp::IpAddressFamily;
use crate::wasi::sockets::udp::IpSocketAddress;
use crate::wasi::sockets::udp::OutgoingDatagram;

impl wasi::sockets::udp::Host for Host {}
impl wasi::sockets::udp::HostUdpSocket for Host {
    #[doc = " Bind the socket to a specific network on the provided IP address and port."]
    #[doc = " "]
    #[doc = " If the IP address is zero (`0.0.0.0` in IPv4, `::` in IPv6), it is left to the implementation to decide which"]
    #[doc = " network interface(s) to bind to."]
    #[doc = " If the port is zero, the socket will be bound to a random free port."]
    #[doc = " "]
    #[doc = " # Typical errors"]
    #[doc = " - `invalid-argument`:          The `local-address` has the wrong address family. (EAFNOSUPPORT, EFAULT on Windows)"]
    #[doc = " - `invalid-state`:             The socket is already bound. (EINVAL)"]
    #[doc = " - `address-in-use`:            No ephemeral ports available. (EADDRINUSE, ENOBUFS on Windows)"]
    #[doc = " - `address-in-use`:            Address is already in use. (EADDRINUSE)"]
    #[doc = " - `address-not-bindable`:      `local-address` is not an address that the `network` can bind to. (EADDRNOTAVAIL)"]
    #[doc = " - `not-in-progress`:           A `bind` operation is not in progress."]
    #[doc = " - `would-block`:               Can\'t finish the operation, it is still in progress. (EWOULDBLOCK, EAGAIN)"]
    #[doc = " "]
    #[doc = " # Implementors note"]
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
        self_: wasmtime::component::Resource<UdpSocket>,
        network: wasmtime::component::Resource<Network>,
        local_address: IpSocketAddress,
    ) -> Result<(), ErrorCode> {
        log_warn("udp start_bind");
        todo!()
    }

    fn finish_bind(
        &mut self,
        self_: wasmtime::component::Resource<UdpSocket>,
    ) -> Result<(), ErrorCode> {
        log_warn("udp finish_bind");
        todo!()
    }

    #[doc = " Set up inbound & outbound communication channels, optionally to a specific peer."]
    #[doc = " "]
    #[doc = " This function only changes the local socket configuration and does not generate any network traffic."]
    #[doc = " On success, the `remote-address` of the socket is updated. The `local-address` may be updated as well,"]
    #[doc = " based on the best network path to `remote-address`."]
    #[doc = " "]
    #[doc = " When a `remote-address` is provided, the returned streams are limited to communicating with that specific peer:"]
    #[doc = " - `send` can only be used to send to this destination."]
    #[doc = " - `receive` will only return datagrams sent from the provided `remote-address`."]
    #[doc = " "]
    #[doc = " This method may be called multiple times on the same socket to change its association, but"]
    #[doc = " only the most recently returned pair of streams will be operational. Implementations may trap if"]
    #[doc = " the streams returned by a previous invocation haven\'t been dropped yet before calling `stream` again."]
    #[doc = " "]
    #[doc = " The POSIX equivalent in pseudo-code is:"]
    #[doc = " `text`"]
    #[doc = " "]
    #[doc = " Unlike in POSIX, the socket must already be explicitly bound."]
    #[doc = " "]
    #[doc = " # Typical errors"]
    #[doc = " - `invalid-argument`:          The `remote-address` has the wrong address family. (EAFNOSUPPORT)"]
    #[doc = " - `invalid-argument`:          The IP address in `remote-address` is set to INADDR_ANY (`0.0.0.0` / `::`). (EDESTADDRREQ, EADDRNOTAVAIL)"]
    #[doc = " - `invalid-argument`:          The port in `remote-address` is set to 0. (EDESTADDRREQ, EADDRNOTAVAIL)"]
    #[doc = " - `invalid-state`:             The socket is not bound."]
    #[doc = " - `address-in-use`:            Tried to perform an implicit bind, but there were no ephemeral ports available. (EADDRINUSE, EADDRNOTAVAIL on Linux, EAGAIN on BSD)"]
    #[doc = " - `remote-unreachable`:        The remote address is not reachable. (ECONNRESET, ENETRESET, EHOSTUNREACH, EHOSTDOWN, ENETUNREACH, ENETDOWN, ENONET)"]
    #[doc = " - `connection-refused`:        The connection was refused. (ECONNREFUSED)"]
    #[doc = " "]
    #[doc = " # References"]
    #[doc = " - <https://pubs.opengroup.org/onlinepubs/9699919799/functions/connect.html>"]
    #[doc = " - <https://man7.org/linux/man-pages/man2/connect.2.html>"]
    #[doc = " - <https://learn.microsoft.com/en-us/windows/win32/api/winsock2/nf-winsock2-connect>"]
    #[doc = " - <https://man.freebsd.org/cgi/man.cgi?connect>"]
    fn stream(
        &mut self,
        self_: wasmtime::component::Resource<UdpSocket>,
        remote_address: Option<IpSocketAddress>,
    ) -> Result<
        (
            wasmtime::component::Resource<IncomingDatagramStream>,
            wasmtime::component::Resource<OutgoingDatagramStream>,
        ),
        ErrorCode,
    > {
        log_warn("udp stream");
        todo!()
    }

    #[doc = " Get the current bound address."]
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
        self_: wasmtime::component::Resource<UdpSocket>,
    ) -> Result<IpSocketAddress, ErrorCode> {
        log_warn("udp local_address");
        todo!()
    }

    #[doc = " Get the address the socket is currently streaming to."]
    #[doc = " "]
    #[doc = " # Typical errors"]
    #[doc = " - `invalid-state`: The socket is not streaming to a specific remote address. (ENOTCONN)"]
    #[doc = " "]
    #[doc = " # References"]
    #[doc = " - <https://pubs.opengroup.org/onlinepubs/9699919799/functions/getpeername.html>"]
    #[doc = " - <https://man7.org/linux/man-pages/man2/getpeername.2.html>"]
    #[doc = " - <https://learn.microsoft.com/en-us/windows/win32/api/winsock/nf-winsock-getpeername>"]
    #[doc = " - <https://man.freebsd.org/cgi/man.cgi?query=getpeername&sektion=2&n=1>"]
    fn remote_address(
        &mut self,
        self_: wasmtime::component::Resource<UdpSocket>,
    ) -> Result<IpSocketAddress, ErrorCode> {
        log_warn("udp remote_address");
        todo!()
    }

    #[doc = " Whether this is a IPv4 or IPv6 socket."]
    #[doc = " "]
    #[doc = " Equivalent to the SO_DOMAIN socket option."]
    fn address_family(
        &mut self,
        self_: wasmtime::component::Resource<UdpSocket>,
    ) -> IpAddressFamily {
        log_warn("udp address_family");
        todo!()
    }

    #[doc = " Equivalent to the IP_TTL & IPV6_UNICAST_HOPS socket options."]
    #[doc = " "]
    #[doc = " If the provided value is 0, an `invalid-argument` error is returned."]
    #[doc = " "]
    #[doc = " # Typical errors"]
    #[doc = " - `invalid-argument`:     (set) The TTL value must be 1 or higher."]
    fn unicast_hop_limit(
        &mut self,
        self_: wasmtime::component::Resource<UdpSocket>,
    ) -> Result<u8, ErrorCode> {
        log_warn("udp unicast_hop_limit");
        todo!()
    }

    fn set_unicast_hop_limit(
        &mut self,
        self_: wasmtime::component::Resource<UdpSocket>,
        value: u8,
    ) -> Result<(), ErrorCode> {
        log_warn("udp set_unicast_hop_limit");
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
        self_: wasmtime::component::Resource<UdpSocket>,
    ) -> Result<u64, ErrorCode> {
        log_warn("udp receive_buffer_size");
        todo!()
    }

    fn set_receive_buffer_size(
        &mut self,
        self_: wasmtime::component::Resource<UdpSocket>,
        value: u64,
    ) -> Result<(), ErrorCode> {
        log_warn("udp set_receive_buffer_size");
        todo!()
    }

    fn send_buffer_size(
        &mut self,
        self_: wasmtime::component::Resource<UdpSocket>,
    ) -> Result<u64, ErrorCode> {
        log_warn("udp send_buffer_size");
        todo!()
    }

    fn set_send_buffer_size(
        &mut self,
        self_: wasmtime::component::Resource<UdpSocket>,
        value: u64,
    ) -> Result<(), ErrorCode> {
        log_warn("udp set_send_buffer_size");
        todo!()
    }

    #[doc = " Create a `pollable` which will resolve once the socket is ready for I/O."]
    #[doc = " "]
    #[doc = " Note: this function is here for WASI 0.2 only."]
    #[doc = " It\'s planned to be removed when `future` is natively supported in Preview3."]
    fn subscribe(
        &mut self,
        self_: wasmtime::component::Resource<UdpSocket>,
    ) -> wasmtime::component::Resource<Pollable> {
        log_warn("udp subscribe");
        todo!()
    }

    fn drop(&mut self, rep: wasmtime::component::Resource<UdpSocket>) -> wasmtime::Result<()> {
        log_warn("udp drop");
        todo!()
    }
}
impl wasi::sockets::udp::HostOutgoingDatagramStream for Host {
    #[doc = " Check readiness for sending. This function never blocks."]
    #[doc = " "]
    #[doc = " Returns the number of datagrams permitted for the next call to `send`,"]
    #[doc = " or an error. Calling `send` with more datagrams than this function has"]
    #[doc = " permitted will trap."]
    #[doc = " "]
    #[doc = " When this function returns ok(0), the `subscribe` pollable will"]
    #[doc = " become ready when this function will report at least ok(1), or an"]
    #[doc = " error."]
    #[doc = " "]
    #[doc = " Never returns `would-block`."]
    fn check_send(
        &mut self,
        self_: wasmtime::component::Resource<OutgoingDatagramStream>,
    ) -> Result<u64, ErrorCode> {
        log_warn("udp check_send");
        todo!()
    }

    #[doc = " Send messages on the socket."]
    #[doc = " "]
    #[doc = " This function attempts to send all provided `datagrams` on the socket without blocking and"]
    #[doc = " returns how many messages were actually sent (or queued for sending). This function never"]
    #[doc = " returns `error(would-block)`. If none of the datagrams were able to be sent, `ok(0)` is returned."]
    #[doc = " "]
    #[doc = " This function semantically behaves the same as iterating the `datagrams` list and sequentially"]
    #[doc = " sending each individual datagram until either the end of the list has been reached or the first error occurred."]
    #[doc = " If at least one datagram has been sent successfully, this function never returns an error."]
    #[doc = " "]
    #[doc = " If the input list is empty, the function returns `ok(0)`."]
    #[doc = " "]
    #[doc = " Each call to `send` must be permitted by a preceding `check-send`. Implementations must trap if"]
    #[doc = " either `check-send` was not called or `datagrams` contains more items than `check-send` permitted."]
    #[doc = " "]
    #[doc = " # Typical errors"]
    #[doc = " - `invalid-argument`:        The `remote-address` has the wrong address family. (EAFNOSUPPORT)"]
    #[doc = " - `invalid-argument`:        The IP address in `remote-address` is set to INADDR_ANY (`0.0.0.0` / `::`). (EDESTADDRREQ, EADDRNOTAVAIL)"]
    #[doc = " - `invalid-argument`:        The port in `remote-address` is set to 0. (EDESTADDRREQ, EADDRNOTAVAIL)"]
    #[doc = " - `invalid-argument`:        The socket is in \"connected\" mode and `remote-address` is `some` value that does not match the address passed to `stream`. (EISCONN)"]
    #[doc = " - `invalid-argument`:        The socket is not \"connected\" and no value for `remote-address` was provided. (EDESTADDRREQ)"]
    #[doc = " - `remote-unreachable`:      The remote address is not reachable. (ECONNRESET, ENETRESET on Windows, EHOSTUNREACH, EHOSTDOWN, ENETUNREACH, ENETDOWN, ENONET)"]
    #[doc = " - `connection-refused`:      The connection was refused. (ECONNREFUSED)"]
    #[doc = " - `datagram-too-large`:      The datagram is too large. (EMSGSIZE)"]
    #[doc = " "]
    #[doc = " # References"]
    #[doc = " - <https://pubs.opengroup.org/onlinepubs/9699919799/functions/sendto.html>"]
    #[doc = " - <https://pubs.opengroup.org/onlinepubs/9699919799/functions/sendmsg.html>"]
    #[doc = " - <https://man7.org/linux/man-pages/man2/send.2.html>"]
    #[doc = " - <https://man7.org/linux/man-pages/man2/sendmmsg.2.html>"]
    #[doc = " - <https://learn.microsoft.com/en-us/windows/win32/api/winsock2/nf-winsock2-send>"]
    #[doc = " - <https://learn.microsoft.com/en-us/windows/win32/api/winsock2/nf-winsock2-sendto>"]
    #[doc = " - <https://learn.microsoft.com/en-us/windows/win32/api/winsock2/nf-winsock2-wsasendmsg>"]
    #[doc = " - <https://man.freebsd.org/cgi/man.cgi?query=send&sektion=2>"]
    fn send(
        &mut self,
        self_: wasmtime::component::Resource<OutgoingDatagramStream>,
        datagrams: wasmtime::component::__internal::Vec<OutgoingDatagram>,
    ) -> Result<u64, ErrorCode> {
        log_warn("udp send");
        todo!()
    }

    #[doc = " Create a `pollable` which will resolve once the stream is ready to send again."]
    #[doc = " "]
    #[doc = " Note: this function is here for WASI 0.2 only."]
    #[doc = " It\'s planned to be removed when `future` is natively supported in Preview3."]
    fn subscribe(
        &mut self,
        self_: wasmtime::component::Resource<OutgoingDatagramStream>,
    ) -> wasmtime::component::Resource<Pollable> {
        log_warn("udp subscribe");
        todo!()
    }

    fn drop(
        &mut self,
        rep: wasmtime::component::Resource<OutgoingDatagramStream>,
    ) -> wasmtime::Result<()> {
        log_warn("udp drop");
        todo!()
    }
}
impl wasi::sockets::udp::HostIncomingDatagramStream for Host {
    #[doc = " Receive messages on the socket."]
    #[doc = " "]
    #[doc = " This function attempts to receive up to `max-results` datagrams on the socket without blocking."]
    #[doc = " The returned list may contain fewer elements than requested, but never more."]
    #[doc = " "]
    #[doc = " This function returns successfully with an empty list when either:"]
    #[doc = " - `max-results` is 0, or:"]
    #[doc = " - `max-results` is greater than 0, but no results are immediately available."]
    #[doc = " This function never returns `error(would-block)`."]
    #[doc = " "]
    #[doc = " # Typical errors"]
    #[doc = " - `remote-unreachable`: The remote address is not reachable. (ECONNRESET, ENETRESET on Windows, EHOSTUNREACH, EHOSTDOWN, ENETUNREACH, ENETDOWN, ENONET)"]
    #[doc = " - `connection-refused`: The connection was refused. (ECONNREFUSED)"]
    #[doc = " "]
    #[doc = " # References"]
    #[doc = " - <https://pubs.opengroup.org/onlinepubs/9699919799/functions/recvfrom.html>"]
    #[doc = " - <https://pubs.opengroup.org/onlinepubs/9699919799/functions/recvmsg.html>"]
    #[doc = " - <https://man7.org/linux/man-pages/man2/recv.2.html>"]
    #[doc = " - <https://man7.org/linux/man-pages/man2/recvmmsg.2.html>"]
    #[doc = " - <https://learn.microsoft.com/en-us/windows/win32/api/winsock/nf-winsock-recv>"]
    #[doc = " - <https://learn.microsoft.com/en-us/windows/win32/api/winsock/nf-winsock-recvfrom>"]
    #[doc = " - <https://learn.microsoft.com/en-us/previous-versions/windows/desktop/legacy/ms741687(v=vs.85)>"]
    #[doc = " - <https://man.freebsd.org/cgi/man.cgi?query=recv&sektion=2>"]
    fn receive(
        &mut self,
        self_: wasmtime::component::Resource<IncomingDatagramStream>,
        max_results: u64,
    ) -> Result<wasmtime::component::__internal::Vec<IncomingDatagram>, ErrorCode> {
        log_warn("udp receive");
        todo!()
    }

    #[doc = " Create a `pollable` which will resolve once the stream is ready to receive again."]
    #[doc = " "]
    #[doc = " Note: this function is here for WASI 0.2 only."]
    #[doc = " It\'s planned to be removed when `future` is natively supported in Preview3."]
    fn subscribe(
        &mut self,
        self_: wasmtime::component::Resource<IncomingDatagramStream>,
    ) -> wasmtime::component::Resource<Pollable> {
        log_warn("udp subscribe");
        todo!()
    }

    fn drop(
        &mut self,
        rep: wasmtime::component::Resource<IncomingDatagramStream>,
    ) -> wasmtime::Result<()> {
        log_warn("udp drop");
        todo!()
    }
}

impl wasi::sockets::udp_create_socket::Host for Host {
    #[doc = " Create a new UDP socket."]
    #[doc = " "]
    #[doc = " Similar to `socket(AF_INET or AF_INET6, SOCK_DGRAM, IPPROTO_UDP)` in POSIX."]
    #[doc = " On IPv6 sockets, IPV6_V6ONLY is enabled by default and can\'t be configured otherwise."]
    #[doc = " "]
    #[doc = " This function does not require a network capability handle. This is considered to be safe because"]
    #[doc = " at time of creation, the socket is not bound to any `network` yet. Up to the moment `bind` is called,"]
    #[doc = " the socket is effectively an in-memory configuration object, unable to communicate with the outside world."]
    #[doc = " "]
    #[doc = " All sockets are non-blocking. Use the wasi-poll interface to block on asynchronous operations."]
    #[doc = " "]
    #[doc = " # Typical errors"]
    #[doc = " - `not-supported`:     The specified `address-family` is not supported. (EAFNOSUPPORT)"]
    #[doc = " - `new-socket-limit`:  The new socket resource could not be created because of a system limit. (EMFILE, ENFILE)"]
    #[doc = " "]
    #[doc = " # References:"]
    #[doc = " - <https://pubs.opengroup.org/onlinepubs/9699919799/functions/socket.html>"]
    #[doc = " - <https://man7.org/linux/man-pages/man2/socket.2.html>"]
    #[doc = " - <https://learn.microsoft.com/en-us/windows/win32/api/winsock2/nf-winsock2-wsasocketw>"]
    #[doc = " - <https://man.freebsd.org/cgi/man.cgi?query=socket&sektion=2>"]
    fn create_udp_socket(
        &mut self,
        address_family: IpAddressFamily,
    ) -> Result<wasmtime::component::Resource<UdpSocket>, ErrorCode> {
        log_warn("udp create_udp_socket");
        todo!()
    }
}
