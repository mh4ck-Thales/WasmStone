use alloc::{string::ToString, vec};

use super::*;
use crate::wasi::filesystem::preopens::Descriptor;

impl wasi::filesystem::preopens::Host for Host {
    #[doc = " Return the set of preopened directories, and their paths."]
    fn get_directories(
        &mut self,
    ) -> wasmtime::component::__internal::Vec<(
        wasmtime::component::Resource<Descriptor>,
        wasmtime::component::__internal::String,
    )> {
        log_debug("get_directories");
        vec![(wasmtime::component::Resource::new_own(3), "/".to_string())]
    }
}
