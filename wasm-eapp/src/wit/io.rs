pub struct Pollable;
#[derive(Clone, Debug)]
pub struct InputStream {
    fd: u32,
}
#[derive(Clone, Debug)]
pub struct OutputStream {
    fd: u32,
}
pub struct Error;

impl InputStream {
    pub fn new(fd: u32) -> Self {
        Self { fd }
    }
}

impl OutputStream {
    pub fn new(fd: u32) -> Self {
        Self { fd }
    }
}

use alloc::{format, string::String};
use anyhow::anyhow;
use shared::ocall::CID as oCID;
use shared::ocall::io::*;

use super::*;
use crate::{
    log_error, log_warn, ocall_bytemuck, print, print_error, wasi::io::streams::StreamError,
};
impl wasi::io::error::Host for Host {}

impl wasi::io::error::HostError for Host {
    #[doc = " Returns a string that is suitable to assist humans in debugging"]
    #[doc = " this error."]
    #[doc = " "]
    #[doc = " WARNING: The returned string should not be consumed mechanically!"]
    #[doc = " It may change across platforms, hosts, or other implementation"]
    #[doc = " details. Parsing this string is a major platform-compatibility"]
    #[doc = " hazard."]
    fn to_debug_string(
        &mut self,
        self_: wasmtime::component::Resource<Error>,
    ) -> wasmtime::component::__internal::String {
        log_warn("to_debug_string");
        todo!()
    }

    fn drop(&mut self, rep: wasmtime::component::Resource<Error>) -> wasmtime::Result<()> {
        log_warn("dropping error (not doing anyting)");
        Ok(())
    }
}

impl wasi::io::poll::Host for Host {
    #[doc = " Poll for completion on a set of pollables."]
    #[doc = " "]
    #[doc = " This function takes a list of pollables, which identify I/O sources of"]
    #[doc = " interest, and waits until one or more of the events is ready for I/O."]
    #[doc = " "]
    #[doc = " The result `list<u32>` contains one or more indices of handles in the"]
    #[doc = " argument list that is ready for I/O."]
    #[doc = " "]
    #[doc = " This function traps if either:"]
    #[doc = " - the list is empty, or:"]
    #[doc = " - the list contains more elements than can be indexed with a `u32` value."]
    #[doc = " "]
    #[doc = " A timeout can be implemented by adding a pollable from the"]
    #[doc = " wasi-clocks API to the list."]
    #[doc = " "]
    #[doc = " This function does not return a `result`; polling in itself does not"]
    #[doc = " do any I/O so it doesn\'t fail. If any of the I/O sources identified by"]
    #[doc = " the pollables has an error, it is indicated by marking the source as"]
    #[doc = " being ready for I/O."]
    fn poll(
        &mut self,
        in_: wasmtime::component::__internal::Vec<wasmtime::component::Resource<Pollable>>,
    ) -> wasmtime::component::__internal::Vec<u32> {
        log_debug("polling I/O on:");
        let mut res = vec![];
        // Drive the time forward by one tick
        let now: u64 = self.ctx.get_instant();
        for (index, resource) in in_
            .into_iter()
            .enumerate()
            .map(|(index, resource)| (index as u32, resource))
        {
            let resource = self.ctx.resources.get(resource.rep() as usize);
            log_debug(&format!("resource {resource:?}"));
            match resource {
                // TODO Gambling  that output streams will never block
                Some(Resource::OutputStream(_)) => res.push(index),
                // TODO Sockets currently return WouldBlock, so we can busy wait them
                Some(Resource::TcpSocket(_)) => res.push(index),
                // Check if readable without blocking
                Some(Resource::InputStream(InputStream { fd })) => {
                    let ready = ocall_bytemuck::<ReadyToReadRequest, ReadyToReadResponse>(
                        oCID::IO,
                        &ReadyToReadRequest::new(*fd),
                    )
                    .expect("ocall failed")
                    .get();
                    if ready {
                        log_debug("is ready");
                        res.push(index);
                    }
                }
                Some(Resource::TimePollable { tick }) => {
                    // This drives the time forward by one tick, and if we reached
                    // the tick, we are ready
                    if now >= *tick {
                        res.push(index);
                        log_debug("is ready");
                    }
                }
                // For every other case, we are never ready
                _ => {}
            }
        }
        res
    }
}

impl wasi::io::poll::HostPollable for Host {
    #[doc = " Return the readiness of a pollable. This function never blocks."]
    #[doc = " "]
    #[doc = " Returns `true` when the pollable is ready, and `false` otherwise."]
    fn ready(&mut self, self_: wasmtime::component::Resource<Pollable>) -> bool {
        log_warn("ready");
        todo!()
    }

    #[doc = " `block` returns immediately if the pollable is ready, and otherwise"]
    #[doc = " blocks until ready."]
    #[doc = " "]
    #[doc = " This function is equivalent to calling `poll.poll` on a list"]
    #[doc = " containing only this pollable."]
    fn block(&mut self, self_: wasmtime::component::Resource<Pollable>) {
        log_debug("blocking on io");
        match self.ctx.resources.get(self_.rep() as usize) {
            Some(Resource::OutputStream(_)) => {
                log_debug("ready on output stream");
            }
            Some(Resource::TcpSocket(_)) => {
                log_debug("ready on tcp socket");
            }
            Some(Resource::InputStream(InputStream { fd })) => {
                // Busy wait for the stream to get ready
                while !ocall_bytemuck::<ReadyToReadRequest, ReadyToReadResponse>(
                    oCID::IO,
                    &ReadyToReadRequest::new(*fd),
                )
                .expect("ocall failed")
                .get()
                {}
                log_debug("input stream for fd {fd:?} is ready");
            }
            Some(f) => {
                log_warn(&format!("we are ready on unexpected resource: {f:?}"));
            }
            None => {
                log_warn("trying to block on unknown resource");
            }
        }
    }

    fn drop(&mut self, rep: wasmtime::component::Resource<Pollable>) -> wasmtime::Result<()> {
        log_debug("drop pollable");
        Ok(())
    }
}

impl wasi::io::streams::Host for Host {}

impl wasi::io::streams::HostInputStream for Host {
    #[doc = " Perform a non-blocking read from the stream."]
    #[doc = " "]
    #[doc = " When the source of a `read` is binary data, the bytes from the source"]
    #[doc = " are returned verbatim. When the source of a `read` is known to the"]
    #[doc = " implementation to be text, bytes containing the UTF-8 encoding of the"]
    #[doc = " text are returned."]
    #[doc = " "]
    #[doc = " This function returns a list of bytes containing the read data,"]
    #[doc = " when successful. The returned list will contain up to `len` bytes;"]
    #[doc = " it may return fewer than requested, but not more. The list is"]
    #[doc = " empty when no bytes are available for reading at this time. The"]
    #[doc = " pollable given by `subscribe` will be ready when more bytes are"]
    #[doc = " available."]
    #[doc = " "]
    #[doc = " This function fails with a `stream-error` when the operation"]
    #[doc = " encounters an error, giving `last-operation-failed`, or when the"]
    #[doc = " stream is closed, giving `closed`."]
    #[doc = " "]
    #[doc = " When the caller gives a `len` of 0, it represents a request to"]
    #[doc = " read 0 bytes. If the stream is still open, this call should"]
    #[doc = " succeed and return an empty list, or otherwise fail with `closed`."]
    #[doc = " "]
    #[doc = " The `len` parameter is a `u64`, which could represent a list of u8 which"]
    #[doc = " is not possible to allocate in wasm32, or not desirable to allocate as"]
    #[doc = " as a return value by the callee. The callee may return a list of bytes"]
    #[doc = " less than `len` in size while more bytes are available for reading."]
    fn read(
        &mut self,
        self_: wasmtime::component::Resource<InputStream>,
        len: u64,
    ) -> Result<wasmtime::component::__internal::Vec<u8>, StreamError> {
        log_debug("read");
        log_debug(&format!("length of: {len}"));

        let fd = match self.ctx.resources.get(self_.rep() as usize) {
            Some(Resource::InputStream(InputStream { fd })) => *fd,
            _ => {
                log_error("trying to read from non-input-stream resource");
                panic!()
            }
        };

        let mut rr = ReadRequest::new(fd);
        rr.set_length(len);
        let read_response: ReadResponse = ocall_bytemuck(oCID::IO, &rr).expect("ocall failed");

        let mut res: Vec<u8> = vec![];
        res.extend_from_slice(read_response.data());
        log_debug(&format!("read {} bytes", res.len()));

        Ok(res)
    }

    #[doc = " Read bytes from a stream, after blocking until at least one byte can"]
    #[doc = " be read. Except for blocking, behavior is identical to `read`."]
    fn blocking_read(
        &mut self,
        self_: wasmtime::component::Resource<InputStream>,
        len: u64,
    ) -> Result<wasmtime::component::__internal::Vec<u8>, StreamError> {
        log_debug("blocking_read");
        log_debug(&format!("length of: {len}"));

        let fd = match self.ctx.resources.get(self_.rep() as usize) {
            Some(Resource::InputStream(InputStream { fd })) => *fd,
            _ => {
                log_error("trying to read from non-input-stream resource");
                panic!()
            }
        };

        let mut res = vec![];
        let mut rr = ReadRequest::new_blocking(fd);
        while res.len() < len as usize {
            let cur_len: u64 = len - res.len() as u64;
            rr.set_length(cur_len);

            let read_response: ReadResponse = ocall_bytemuck(oCID::IO, &rr).expect("ocall failed");

            if read_response.len == 0 {
                break;
            }

            res.extend_from_slice(read_response.data());
        }

        Ok(res)
    }

    #[doc = " Skip bytes from a stream. Returns number of bytes skipped."]
    #[doc = " "]
    #[doc = " Behaves identical to `read`, except instead of returning a list"]
    #[doc = " of bytes, returns the number of bytes consumed from the stream."]
    fn skip(
        &mut self,
        self_: wasmtime::component::Resource<InputStream>,
        len: u64,
    ) -> Result<u64, StreamError> {
        log_warn("skip");
        todo!()
    }

    #[doc = " Skip bytes from a stream, after blocking until at least one byte"]
    #[doc = " can be skipped. Except for blocking behavior, identical to `skip`."]
    fn blocking_skip(
        &mut self,
        self_: wasmtime::component::Resource<InputStream>,
        len: u64,
    ) -> Result<u64, StreamError> {
        log_warn("blocking_skip");
        todo!()
    }

    #[doc = " Create a `pollable` which will resolve once either the specified stream"]
    #[doc = " has bytes available to read or the other end of the stream has been"]
    #[doc = " closed."]
    #[doc = " The created `pollable` is a child resource of the `input-stream`."]
    #[doc = " Implementations may trap if the `input-stream` is dropped before"]
    #[doc = " all derived `pollable`s created with this function are dropped."]
    fn subscribe(
        &mut self,
        self_: wasmtime::component::Resource<InputStream>,
    ) -> wasmtime::component::Resource<Pollable> {
        log_debug("subscribe input");
        // Just subscribe to the resource itself - not sure if good idea
        wasmtime::component::Resource::new_own(self_.rep())
    }

    fn drop(&mut self, rep: wasmtime::component::Resource<InputStream>) -> wasmtime::Result<()> {
        log_debug("drop input stream");
        match self.ctx.resources.get(rep.rep() as usize) {
            Some(Resource::InputStream(InputStream { fd })) => {
                if *fd < 3 {
                    log_warn(&format!(
                        "not dropping fd {fd}, as it should always stay open"
                    ));
                    return Ok(());
                }
            }
            _ => {
                log_error("trying to drop non-input-stream");
                return Err(anyhow!("tried to close non-input-stream"));
            }
        }

        if let Some(stream_resource) = self.ctx.resources.get_mut(rep.rep() as usize) {
            *stream_resource = Resource::Closed;
        }

        Ok(())
    }
}

impl wasi::io::streams::HostOutputStream for Host {
    #[doc = " Check readiness for writing. This function never blocks."]
    #[doc = " "]
    #[doc = " Returns the number of bytes permitted for the next call to `write`,"]
    #[doc = " or an error. Calling `write` with more bytes than this function has"]
    #[doc = " permitted will trap."]
    #[doc = " "]
    #[doc = " When this function returns 0 bytes, the `subscribe` pollable will"]
    #[doc = " become ready when this function will report at least 1 byte, or an"]
    #[doc = " error."]
    fn check_write(
        &mut self,
        self_: wasmtime::component::Resource<OutputStream>,
    ) -> Result<u64, StreamError> {
        log_debug("check_write (indicating 256 bytes ready)");
        Ok(256)
    }

    #[doc = " Perform a write. This function never blocks."]
    #[doc = " "]
    #[doc = " When the destination of a `write` is binary data, the bytes from"]
    #[doc = " `contents` are written verbatim. When the destination of a `write` is"]
    #[doc = " known to the implementation to be text, the bytes of `contents` are"]
    #[doc = " transcoded from UTF-8 into the encoding of the destination and then"]
    #[doc = " written."]
    #[doc = " "]
    #[doc = " Precondition: check-write gave permit of Ok(n) and contents has a"]
    #[doc = " length of less than or equal to n. Otherwise, this function will trap."]
    #[doc = " "]
    #[doc = " returns Err(closed) without writing if the stream has closed since"]
    #[doc = " the last call to check-write provided a permit."]
    fn write(
        &mut self,
        self_: wasmtime::component::Resource<OutputStream>,
        contents: wasmtime::component::__internal::Vec<u8>,
    ) -> Result<(), StreamError> {
        log_warn("write is currently blocking");
        self.blocking_write_and_flush(self_, contents)
    }

    #[doc = " Perform a write of up to 4096 bytes, and then flush the stream. Block"]
    #[doc = " until all of these operations are complete, or an error occurs."]
    #[doc = " "]
    #[doc = " This is a convenience wrapper around the use of `check-write`,"]
    #[doc = " `subscribe`, `write`, and `flush`, and is implemented with the"]
    #[doc = " following pseudo-code:"]
    #[doc = " "]
    #[doc = " `text`"]
    fn blocking_write_and_flush(
        &mut self,
        self_: wasmtime::component::Resource<OutputStream>,
        contents: wasmtime::component::__internal::Vec<u8>,
    ) -> Result<(), StreamError> {
        log_debug("blocking_write_and_flush");

        let fd = match self.ctx.resources.get(self_.rep() as usize) {
            Some(Resource::OutputStream(OutputStream { fd })) => *fd,
            _ => {
                log_error("trying to write to non-output-stream resource");
                panic!()
            }
        };

        if fd == 1 {
            match String::from_utf8(contents) {
                Ok(s) => print(&s),
                Err(_) => {
                    log_error("failed to treat content as UTF-8");
                    panic!()
                }
            };
            return Ok(());
        }
        if fd == 2 {
            match String::from_utf8(contents) {
                Ok(s) => print_error(&s),
                Err(_) => {
                    log_error("failed to treat content as UTF-8");
                    panic!()
                }
            };
            return Ok(());
        }

        let mut start = 0;
        let mut wr = WriteBlockingRequest::new(fd);
        while start < contents.len() {
            let to_write = wr.set_length((contents.len() - start) as u64) as usize;
            wr.data_mut()
                .copy_from_slice(&contents[start..(start + to_write)]);

            let write_response: WriteBlockingResponse =
                ocall_bytemuck(oCID::IO, &wr).expect("ocall failed");

            start += to_write;
        }

        Ok(())
    }

    #[doc = " Request to flush buffered output. This function never blocks."]
    #[doc = " "]
    #[doc = " This tells the output-stream that the caller intends any buffered"]
    #[doc = " output to be flushed. the output which is expected to be flushed"]
    #[doc = " is all that has been passed to `write` prior to this call."]
    #[doc = " "]
    #[doc = " Upon calling this function, the `output-stream` will not accept any"]
    #[doc = " writes (`check-write` will return `ok(0)`) until the flush has"]
    #[doc = " completed. The `subscribe` pollable will become ready when the"]
    #[doc = " flush has completed and the stream can accept more writes."]
    fn flush(
        &mut self,
        self_: wasmtime::component::Resource<OutputStream>,
    ) -> Result<(), StreamError> {
        log_warn("flush");
        todo!()
    }

    #[doc = " Request to flush buffered output, and block until flush completes"]
    #[doc = " and stream is ready for writing again."]
    fn blocking_flush(
        &mut self,
        self_: wasmtime::component::Resource<OutputStream>,
    ) -> Result<(), StreamError> {
        log_warn("blocking_flush");
        todo!()
    }

    #[doc = " Create a `pollable` which will resolve once the output-stream"]
    #[doc = " is ready for more writing, or an error has occurred. When this"]
    #[doc = " pollable is ready, `check-write` will return `ok(n)` with n>0, or an"]
    #[doc = " error."]
    #[doc = " "]
    #[doc = " If the stream is closed, this pollable is always ready immediately."]
    #[doc = " "]
    #[doc = " The created `pollable` is a child resource of the `output-stream`."]
    #[doc = " Implementations may trap if the `output-stream` is dropped before"]
    #[doc = " all derived `pollable`s created with this function are dropped."]
    fn subscribe(
        &mut self,
        self_: wasmtime::component::Resource<OutputStream>,
    ) -> wasmtime::component::Resource<Pollable> {
        log_debug("subscribe output");
        // Just subscribe to the resource itself - not sure if good idea
        wasmtime::component::Resource::new_own(self_.rep())
    }

    #[doc = " Write zeroes to a stream."]
    #[doc = " "]
    #[doc = " This should be used precisely like `write` with the exact same"]
    #[doc = " preconditions (must use check-write first), but instead of"]
    #[doc = " passing a list of bytes, you simply pass the number of zero-bytes"]
    #[doc = " that should be written."]
    fn write_zeroes(
        &mut self,
        self_: wasmtime::component::Resource<OutputStream>,
        len: u64,
    ) -> Result<(), StreamError> {
        log_warn("write_zeroes");
        todo!()
    }

    #[doc = " Perform a write of up to 4096 zeroes, and then flush the stream."]
    #[doc = " Block until all of these operations are complete, or an error"]
    #[doc = " occurs."]
    #[doc = " "]
    #[doc = " This is a convenience wrapper around the use of `check-write`,"]
    #[doc = " `subscribe`, `write-zeroes`, and `flush`, and is implemented with"]
    #[doc = " the following pseudo-code:"]
    #[doc = " "]
    #[doc = " `text`"]
    fn blocking_write_zeroes_and_flush(
        &mut self,
        self_: wasmtime::component::Resource<OutputStream>,
        len: u64,
    ) -> Result<(), StreamError> {
        log_warn("blocking_write_zeroes_and_flush");
        todo!()
    }

    #[doc = " Read from one stream and write to another."]
    #[doc = " "]
    #[doc = " The behavior of splice is equivalent to:"]
    #[doc = " 1. calling `check-write` on the `output-stream`"]
    #[doc = " 2. calling `read` on the `input-stream` with the smaller of the"]
    #[doc = " `check-write` permitted length and the `len` provided to `splice`"]
    #[doc = " 3. calling `write` on the `output-stream` with that read data."]
    #[doc = " "]
    #[doc = " Any error reported by the call to `check-write`, `read`, or"]
    #[doc = " `write` ends the splice and reports that error."]
    #[doc = " "]
    #[doc = " This function returns the number of bytes transferred; it may be less"]
    #[doc = " than `len`."]
    fn splice(
        &mut self,
        self_: wasmtime::component::Resource<OutputStream>,
        src: wasmtime::component::Resource<InputStream>,
        len: u64,
    ) -> Result<u64, StreamError> {
        log_warn("splice");
        todo!()
    }

    #[doc = " Read from one stream and write to another, with blocking."]
    #[doc = " "]
    #[doc = " This is similar to `splice`, except that it blocks until the"]
    #[doc = " `output-stream` is ready for writing, and the `input-stream`"]
    #[doc = " is ready for reading, before performing the `splice`."]
    fn blocking_splice(
        &mut self,
        self_: wasmtime::component::Resource<OutputStream>,
        src: wasmtime::component::Resource<InputStream>,
        len: u64,
    ) -> Result<u64, StreamError> {
        log_warn("blocking_splice");
        todo!()
    }

    fn drop(&mut self, rep: wasmtime::component::Resource<OutputStream>) -> wasmtime::Result<()> {
        log_debug("drop output stream");

        match self.ctx.resources.get(rep.rep() as usize) {
            Some(Resource::OutputStream(io::OutputStream { fd })) => {
                if *fd < 3 {
                    log_warn(&format!(
                        "not dropping fd {fd}, as it should always stay open"
                    ));
                    return Ok(());
                }
            }
            _ => {
                log_error("trying to drop non-output-stream");
                return Err(anyhow!("tried to close non-output-stream"));
            }
        }

        if let Some(stream_resource) = self.ctx.resources.get_mut(rep.rep() as usize) {
            *stream_resource = Resource::Closed;
        }

        Ok(())
    }
}
