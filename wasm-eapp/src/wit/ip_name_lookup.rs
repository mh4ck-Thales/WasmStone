use crate::log_warn;

use super::*;

use crate::wasi::sockets::ip_name_lookup::ErrorCode;
use crate::wasi::sockets::ip_name_lookup::IpAddress;
use crate::wasi::sockets::ip_name_lookup::Network;
use crate::wasi::sockets::ip_name_lookup::Pollable;
use crate::wasi::sockets::ip_name_lookup::ResolveAddressStream;

impl wasi::sockets::ip_name_lookup::Host for Host {
    #[doc = " Resolve an internet host name to a list of IP addresses."]
    #[doc = " "]
    #[doc = " Unicode domain names are automatically converted to ASCII using IDNA encoding."]
    #[doc = " If the input is an IP address string, the address is parsed and returned"]
    #[doc = " as-is without making any external requests."]
    #[doc = " "]
    #[doc = " See the wasi-socket proposal README.md for a comparison with getaddrinfo."]
    #[doc = " "]
    #[doc = " This function never blocks. It either immediately fails or immediately"]
    #[doc = " returns successfully with a `resolve-address-stream` that can be used"]
    #[doc = " to (asynchronously) fetch the results."]
    #[doc = " "]
    #[doc = " # Typical errors"]
    #[doc = " - `invalid-argument`: `name` is a syntactically invalid domain name or IP address."]
    #[doc = " "]
    #[doc = " # References:"]
    #[doc = " - <https://pubs.opengroup.org/onlinepubs/9699919799/functions/getaddrinfo.html>"]
    #[doc = " - <https://man7.org/linux/man-pages/man3/getaddrinfo.3.html>"]
    #[doc = " - <https://learn.microsoft.com/en-us/windows/win32/api/ws2tcpip/nf-ws2tcpip-getaddrinfo>"]
    #[doc = " - <https://man.freebsd.org/cgi/man.cgi?query=getaddrinfo&sektion=3>"]
    fn resolve_addresses(
        &mut self,
        network: wasmtime::component::Resource<Network>,
        name: wasmtime::component::__internal::String,
    ) -> Result<wasmtime::component::Resource<ResolveAddressStream>, ErrorCode> {
        log_warn("resolve_addresses");
        todo!()
    }
}

impl wasi::sockets::ip_name_lookup::HostResolveAddressStream for Host {
    #[doc = " Returns the next address from the resolver."]
    #[doc = " "]
    #[doc = " This function should be called multiple times. On each call, it will"]
    #[doc = " return the next address in connection order preference. If all"]
    #[doc = " addresses have been exhausted, this function returns `none`."]
    #[doc = " "]
    #[doc = " This function never returns IPv4-mapped IPv6 addresses."]
    #[doc = " "]
    #[doc = " # Typical errors"]
    #[doc = " - `name-unresolvable`:          Name does not exist or has no suitable associated IP addresses. (EAI_NONAME, EAI_NODATA, EAI_ADDRFAMILY)"]
    #[doc = " - `temporary-resolver-failure`: A temporary failure in name resolution occurred. (EAI_AGAIN)"]
    #[doc = " - `permanent-resolver-failure`: A permanent failure in name resolution occurred. (EAI_FAIL)"]
    #[doc = " - `would-block`:                A result is not available yet. (EWOULDBLOCK, EAGAIN)"]
    fn resolve_next_address(
        &mut self,
        self_: wasmtime::component::Resource<ResolveAddressStream>,
    ) -> Result<Option<IpAddress>, ErrorCode> {
        log_warn("resolve_next_address");
        todo!()
    }

    #[doc = " Create a `pollable` which will resolve once the stream is ready for I/O."]
    #[doc = " "]
    #[doc = " Note: this function is here for WASI 0.2 only."]
    #[doc = " It\'s planned to be removed when `future` is natively supported in Preview3."]
    fn subscribe(
        &mut self,
        self_: wasmtime::component::Resource<ResolveAddressStream>,
    ) -> wasmtime::component::Resource<Pollable> {
        log_warn("ip name lookup subscribe");
        todo!()
    }

    fn drop(
        &mut self,
        rep: wasmtime::component::Resource<ResolveAddressStream>,
    ) -> wasmtime::Result<()> {
        log_debug("ip name lookup drop");
        Ok(())
    }
}
