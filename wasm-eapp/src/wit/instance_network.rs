use super::*;

use crate::wasi::sockets::instance_network::Network;

impl wasi::sockets::instance_network::Host for Host {
    #[doc = " Get a handle to the default network."]
    fn instance_network(&mut self) -> wasmtime::component::Resource<Network> {
        log_debug("instance_network");
        // currently hard-coded to resource 4
        wasmtime::component::Resource::new_own(4)
    }
}
