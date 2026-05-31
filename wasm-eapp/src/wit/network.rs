use super::*;

use crate::log_warn;
use crate::wasi::sockets::network::Error;
use crate::wasi::sockets::network::ErrorCode;
use crate::wasi::sockets::network::Network;

impl wasi::sockets::network::Host for Host {
    #[doc = " Attempts to extract a network-related `error-code` from the stream"]
    #[doc = " `error` provided."]
    #[doc = " "]
    #[doc = " Stream operations which return `stream-error::last-operation-failed`"]
    #[doc = " have a payload with more information about the operation that failed."]
    #[doc = " This payload can be passed through to this function to see if there\'s"]
    #[doc = " network-related information about the error to return."]
    #[doc = " "]
    #[doc = " Note that this function is fallible because not all stream-related"]
    #[doc = " errors are network-related errors."]
    fn network_error_code(
        &mut self,
        err: wasmtime::component::Resource<Error>,
    ) -> Option<ErrorCode> {
        log_warn("network_error_code");
        todo!()
    }
}

impl wasi::sockets::network::HostNetwork for Host {
    fn drop(&mut self, rep: wasmtime::component::Resource<Network>) -> wasmtime::Result<()> {
        log_warn("drop host_network");
        Ok(())
    }
}
