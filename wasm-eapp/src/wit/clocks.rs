use super::*;

use super::io::Pollable;
use crate::log_warn;
use crate::wasi::clocks::monotonic_clock::Duration;
use crate::wasi::clocks::monotonic_clock::Instant;

use crate::wasi::clocks::*;

impl wasi::clocks::monotonic_clock::Host for Host {
    #[doc = " Read the current value of the clock."]
    #[doc = " "]
    #[doc = " The clock is monotonic, therefore calling this function repeatedly will"]
    #[doc = " produce a sequence of non-decreasing values."]
    fn now(&mut self) -> Instant {
        log_debug("monotonic_clock::now");
        self.ctx.get_instant()
    }

    #[doc = " Query the resolution of the clock. Returns the duration of time"]
    #[doc = " corresponding to a clock tick."]
    fn resolution(&mut self) -> Duration {
        log_debug("monotonic_clock::resolution");
        1
    }

    #[doc = " Create a `pollable` which will resolve once the specified instant"]
    #[doc = " has occurred."]
    fn subscribe_instant(&mut self, when: Instant) -> wasmtime::component::Resource<Pollable> {
        log_debug("monotonic_clock::subscribe_instant");
        wasmtime::component::Resource::new_own(self.ctx.add_duration(when))
    }

    #[doc = " Create a `pollable` that will resolve after the specified duration has"]
    #[doc = " elapsed from the time this function is invoked."]
    fn subscribe_duration(&mut self, when: Duration) -> wasmtime::component::Resource<Pollable> {
        log_debug("monotonic_clock::subscribe_duration");
        let now: u64 = self.now();
        wasmtime::component::Resource::new_own(self.ctx.add_duration(now + when))
    }
}

impl wasi::clocks::wall_clock::Host for Host {
    #[doc = " Read the current value of the clock."]
    #[doc = " "]
    #[doc = " This clock is not monotonic, therefore calling this function repeatedly"]
    #[doc = " will not necessarily produce a sequence of non-decreasing values."]
    #[doc = " "]
    #[doc = " The returned timestamps represent the number of seconds since"]
    #[doc = " 1970-01-01T00:00:00Z, also known as [POSIX\'s Seconds Since the Epoch],"]
    #[doc = " also known as [Unix Time]."]
    #[doc = " "]
    #[doc = " The nanoseconds field of the output is always less than 1000000000."]
    #[doc = " "]
    #[doc = " [POSIX\'s Seconds Since the Epoch]: https://pubs.opengroup.org/onlinepubs/9699919799/xrat/V4_xbd_chap04.html#tag_21_04_16"]
    #[doc = " [Unix Time]: https://en.wikipedia.org/wiki/Unix_time"]
    fn now(&mut self) -> wall_clock::Datetime {
        log_debug("wall_clock::now (returning invented time)");
        wall_clock::Datetime {
            seconds: self.ctx.get_instant(),
            nanoseconds: 0,
        }
    }

    #[doc = " Query the resolution of the clock."]
    #[doc = " "]
    #[doc = " The nanoseconds field of the output is always less than 1000000000."]
    fn resolution(&mut self) -> wall_clock::Datetime {
        log_warn("wall_clock::resolution");
        todo!()
    }
}
