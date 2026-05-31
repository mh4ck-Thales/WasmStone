use shared::ocall::{
    CID as oCID,
    general::{RandomBytesRequest, RandomBytesResponse},
};

use crate::{log_warn, ocall_bytemuck};

use super::*;

impl wasi::random::random::Host for Host {
    #[doc = " Return `len` cryptographically-secure random or pseudo-random bytes."]
    #[doc = " "]
    #[doc = " This function must produce data at least as cryptographically secure and"]
    #[doc = " fast as an adequately seeded cryptographically-secure pseudo-random"]
    #[doc = " number generator (CSPRNG). It must not block, from the perspective of"]
    #[doc = " the calling program, under any circumstances, including on the first"]
    #[doc = " request and on requests for numbers of bytes. The returned data must"]
    #[doc = " always be unpredictable."]
    #[doc = " "]
    #[doc = " This function must always return fresh data. Deterministic environments"]
    #[doc = " must omit this function, rather than implementing it with deterministic"]
    #[doc = " data."]
    fn get_random_bytes(&mut self, len: u64) -> wasmtime::component::__internal::Vec<u8> {
        log_debug("random::get_random_bytes");
        log_warn("using randomness from untrusted host");

        let mut rr = RandomBytesRequest::default();
        let mut res = vec![];

        while res.len() < len as usize {
            let cur_len: u64 = len - res.len() as u64;
            rr.set_length(cur_len);

            let random_response: RandomBytesResponse =
                ocall_bytemuck(oCID::General, &rr).expect("ocall failed");

            res.extend_from_slice(random_response.data());
        }

        res
    }

    #[doc = " Return a cryptographically-secure random or pseudo-random `u64` value."]
    #[doc = " "]
    #[doc = " This function returns the same type of data as `get-random-bytes`,"]
    #[doc = " represented as a `u64`."]
    fn get_random_u64(&mut self) -> u64 {
        log_debug("random::get_random_u64");
        let mut rr = RandomBytesRequest::default();
        rr.set_length(8);

        let random_response: RandomBytesResponse =
            ocall_bytemuck(oCID::General, &rr).expect("ocall failed");

        u64::from_le_bytes(
            random_response
                .data()
                .try_into()
                .expect("response does not have a length of 8 bytes"),
        )
    }
}
