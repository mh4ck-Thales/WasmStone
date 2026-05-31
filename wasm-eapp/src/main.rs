#![no_std]
#![no_main]

extern crate alloc;

use core::sync::atomic::{AtomicU8, Ordering};

use crate::wit::wasi;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use alloc::{format, vec};
use eapp::{Status, attestation, eapp_entry, ecall, ocall};
use shared::ecall::LogLevel;
use shared::ocall::fs::{MAX_PATH_LENGTH, OpenRequest, OpenResponse};
use shared::ocall::io::{ReadRequest, ReadResponse};
use shared::ocall::{CID as oCID, PrintCmd};
use shared::{MAX_INPUT_LENGTH, ecall::CID as eCID};
use thiserror::Error;
use wasmtime::component::{Component, Linker};
use wasmtime::{Config, Engine, Store};
use wit::WasiCtx;

mod platform;
mod wit;

/// Representing the current enclave [`LogLevel`].
///
/// By default set to [`LogLevel::Info`].
static LOG_LEVEL: AtomicU8 = AtomicU8::new(LogLevel::Info as u8);

pub(crate) struct Host {
    ctx: WasiCtx,
}

/// Returns a buffer containing "pong".
///
/// This can be usd to check whether the enclave is still up and running.
struct PingListener {}

impl ecall::Listener for PingListener {
    /// A callback that responds each ecall with the
    /// payload data of included in the request
    fn on_ecall(&self, ctx: &mut ecall::ECall, _req: &[u8]) -> Status {
        log_debug("handling ping ecall");
        let response = "pong".as_bytes();
        let res = ctx.response();
        if response.len() > res.len() {
            return Status::ShortBuffer;
        }

        /* Copy data into response */
        res[0..response.len()].copy_from_slice(response);
        ctx.response_length(response.len());

        Status::Success
    }
}

/// Sets the log level for the entire enclave.
///
/// All log messages below the [`LogLevel`] are not send to the host.
struct LogLevelListener {}

impl ecall::Listener for LogLevelListener {
    /// Expects a buffer with a single u8 representing the [`LogLevel`].
    fn on_ecall(&self, ctx: &mut ecall::ECall, req: &[u8]) -> Status {
        log_debug("handling log level ecall");

        if ctx.request_length() != 1 {
            log_error("expected on byte for setting the log level");
            return Status::InternalError;
        }

        LOG_LEVEL.store(req[0], Ordering::Relaxed);
        Status::Success
    }
}

/// Loads and runs a Wasm component.
struct WasmRunner {}

impl ecall::Listener for WasmRunner {
    /// Runs a Wasm component targeting WASIp2.
    ///
    /// # Parameters
    /// - `ctx`: The context of the edge call
    /// - `req`: The request's buffer. Should be a UTF-8 encoded path to a Wasm
    ///   binary compiled for Pulley64.
    fn on_ecall(&self, ctx: &mut ecall::ECall, req: &[u8]) -> Status {
        log_debug("handling wasm ecall");

        if ctx.request_length() > MAX_PATH_LENGTH {
            log_error("path too long");
            return Status::InternalError;
        }

        let mut file_buffer: Vec<u8> = Vec::new();

        let mut path_bytes = vec![];
        path_bytes.extend_from_slice(req);
        let path = match String::from_utf8(path_bytes) {
            Ok(p) => p,
            Err(e) => {
                log_error("could not parse path as UTF8 string");
                log_error(&e.to_string());
                return Status::InternalError;
            }
        };

        log_debug("trying to open file:");
        log_debug(&path);

        let mut or = OpenRequest::new(true, false, false, false);
        if or.set_path(path).is_err() {
            log_warn("binary-path too long");
            return Status::ShortBuffer;
        };

        let OpenResponse { fd } = ocall_bytemuck(oCID::File, &or).expect("ocall failed");

        log_debug(&format!("opened file with the following fd: {fd}"));

        loop {
            let request = ReadRequest::new_blocking(fd);
            let data: ReadResponse = ocall_bytemuck(oCID::IO, &request).expect("ocall failed");
            if data.len == 0 {
                log_debug("finished reading file");
                break;
            }

            file_buffer.extend_from_slice(data.data());
        }

        let mut config = Config::new();
        config.memory_reservation(0x10000000);
        config.memory_guard_size(0);
        config.signals_based_traps(false);
        config.memory_init_cow(true);
        if let Err(e) = config.target("pulley64") {
            log_error("could not target pulley:");
            log_error(&e.to_string());

            return Status::InternalError;
        }

        // First step is to create the Wasm execution engine with some config.
        let engine = match Engine::new(&config) {
            Ok(e) => e,
            Err(e) => {
                log_error("failed to build engine:");
                log_error(&e.to_string());

                return Status::InternalError;
            }
        };
        log_debug("engine created");
        // Now we can compile the above Wasm module with the given Wasm source.
        let component = unsafe {
            match Component::deserialize(&engine, file_buffer) {
                Ok(m) => m,
                Err(e) => {
                    log_error("failed to build component:");
                    log_error(&e.to_string());

                    return Status::InternalError;
                }
            }
        };
        log_debug("component created");

        let ctx = WasiCtx::new();

        let mut store = Store::new(&engine, Host { ctx });

        // A linker can be used to instantiate Wasm modules.
        // The job of a linker is to satisfy the Wasm module's imports.
        let mut linker = <Linker<Host>>::new(&engine);

        wasi::cli::environment::add_to_linker(&mut linker, |state| state).unwrap();
        wasi::cli::exit::add_to_linker(
            &mut linker,
            &wasi::cli::exit::LinkOptions::default(),
            |state| state,
        )
        .unwrap();

        wasi::cli::stdin::add_to_linker(&mut linker, |state| state).unwrap();
        wasi::cli::stdout::add_to_linker(&mut linker, |state| state).unwrap();
        wasi::cli::stderr::add_to_linker(&mut linker, |state| state).unwrap();
        wasi::cli::terminal_input::add_to_linker(&mut linker, |state| state).unwrap();
        wasi::cli::terminal_output::add_to_linker(&mut linker, |state| state).unwrap();
        wasi::cli::terminal_stdin::add_to_linker(&mut linker, |state| state).unwrap();
        wasi::cli::terminal_stdout::add_to_linker(&mut linker, |state| state).unwrap();
        wasi::cli::terminal_stderr::add_to_linker(&mut linker, |state| state).unwrap();

        wasi::io::error::add_to_linker(&mut linker, |state| state).unwrap();
        wasi::io::poll::add_to_linker(&mut linker, |state| state).unwrap();
        wasi::io::streams::add_to_linker(&mut linker, |state| state).unwrap();

        wasi::filesystem::types::add_to_linker(&mut linker, |state| state).unwrap();
        wasi::filesystem::preopens::add_to_linker(&mut linker, |state| state).unwrap();

        wasi::sockets::udp::add_to_linker(&mut linker, |state| state).unwrap();
        wasi::sockets::tcp::add_to_linker(&mut linker, |state| state).unwrap();
        wasi::sockets::network::add_to_linker(
            &mut linker,
            &wasi::sockets::network::LinkOptions::default(),
            |state| state,
        )
        .unwrap();
        wasi::sockets::instance_network::add_to_linker(&mut linker, |state| state).unwrap();
        wasi::sockets::udp_create_socket::add_to_linker(&mut linker, |state| state).unwrap();
        wasi::sockets::tcp_create_socket::add_to_linker(&mut linker, |state| state).unwrap();
        wasi::sockets::ip_name_lookup::add_to_linker(&mut linker, |state| state).unwrap();

        wasi::clocks::monotonic_clock::add_to_linker(&mut linker, |state| state).unwrap();
        wasi::clocks::wall_clock::add_to_linker(&mut linker, |state| state).unwrap();

        wasi::random::random::add_to_linker(&mut linker, |state| state).unwrap();

        let instance = match linker.instantiate(&mut store, &component) {
            Ok(i) => i,
            Err(e) => {
                log_error("failed to instantiate linker:");
                log_error(&e.to_string());
                return Status::InternalError;
            }
        };

        let interface_idx = match instance.get_export_index(&mut store, None, "wasi:cli/run@0.2.3")
        {
            Some(i) => i,
            None => {
                log_error("cannot get `wasi:cli/run@0.2.3` interface");
                return Status::InternalError;
            }
        };

        // Get the index for the exported function in the exported interface
        let parent_export_idx = Some(&interface_idx);
        let func_idx = match instance.get_export_index(&mut store, parent_export_idx, "run") {
            Some(idx) => idx,
            None => {
                log_error("cannot get `run` function in `wasi:cli/run@0.2.3` interface");
                return Status::InternalError;
            }
        };
        let func = match instance.get_func(&mut store, func_idx) {
            Some(f) => f,
            None => {
                log_error("unreachable since we've got func_idx");
                return Status::InternalError;
            }
        };

        let func = match func.typed::<(), (Result<(), ()>,)>(&store) {
            Ok(f) => f,
            Err(e) => {
                log_error("wasi:cli/run is of unexpected type: ");
                log_error(&e.to_string());
                return Status::InternalError;
            }
        };

        log_info("running binary...");

        let (_result,) = match func.call(&mut store, ()) {
            Ok(r) => r,
            Err(_) => {
                log_error("error during execution of wasi:cli/run");
                return Status::InternalError;
            }
        };

        if let Err(e) = func.post_return(&mut store) {
            log_error("post return failed:");
            log_error(&e.to_string());
            return Status::InternalError;
        }

        Status::Success
    }
}

/// Print to stdout on the host.
fn print(msg: &str) -> Status {
    ocall_buf(oCID::Print, msg.as_bytes(), Some(PrintCmd::Stdout as u8))
}

/// Print to stderr on the host.
fn print_error(msg: &str) -> Status {
    ocall_buf(oCID::Print, msg.as_bytes(), Some(PrintCmd::Stderr as u8))
}

/// Log an error message on the host.
///
/// This function requires the log level to be [`Error`](LogLevel::Error) or lower.
fn log_error(msg: &str) -> Status {
    if LOG_LEVEL.load(Ordering::Relaxed) <= LogLevel::Error as u8 {
        ocall_buf(oCID::Print, msg.as_bytes(), Some(PrintCmd::Error as u8))
    } else {
        Status::Success
    }
}

/// Log an warn message on the host.
///
/// This function requires the log level to be [`Warn`](LogLevel::Warn) or lower.
fn log_warn(msg: &str) -> Status {
    if LOG_LEVEL.load(Ordering::Relaxed) <= LogLevel::Warn as u8 {
        ocall_buf(oCID::Print, msg.as_bytes(), Some(PrintCmd::Warn as u8))
    } else {
        Status::Success
    }
}

/// Log an info message on the host.
///
/// This function requires the log level to be [`Info`](LogLevel::Info) or lower.
fn log_info(msg: &str) -> Status {
    if LOG_LEVEL.load(Ordering::Relaxed) <= LogLevel::Info as u8 {
        ocall_buf(oCID::Print, msg.as_bytes(), Some(PrintCmd::Info as u8))
    } else {
        Status::Success
    }
}

/// Log an debug message on the host.
///
/// This function requires the log level to be [`Debug`](LogLevel::Debug) or lower.
fn log_debug(msg: &str) -> Status {
    if LOG_LEVEL.load(Ordering::Relaxed) <= LogLevel::Debug as u8 {
        ocall_buf(oCID::Print, msg.as_bytes(), Some(PrintCmd::Debug as u8))
    } else {
        Status::Success
    }
}

/// Represents possible errors that can occur during an ocall operation.
///
/// The `OcallError` enum covers typical failures that may happen when performing
/// an ocall (outbound call), such as buffer size mismatches or underlying call failures.
#[derive(Debug, Error)]
pub enum OcallError {
    /// The provided input data was too large to fit into the allocated ocall buffer.
    #[error("input data does not fit into the ocall buffer")]
    InputTooLarge,
    /// The expected output data would not fit into the allocated ocall buffer.
    #[error("output data does not fit into the ocall buffer")]
    OutputTooLarge,
    /// The ocall itself failed, returning the given status code.
    #[error("ocall call failed with status: {0:?}")]
    CallFailure(Status),
    /// Preparation for the ocall failed, returning the given status code.
    #[error("ocall preparation failed with status: {0:?}")]
    PreparationFailure(Status),
}

/// Performs a generic ocall (outbound call) with input data of type `T`, returning a result of type `R`.
///
/// This function serializes the input data `T` using [`bytemuck::Pod`] so it can be safely
/// written to a context buffer. The same applies to the received output of type `R`.
///
/// # Type Parameters
///
/// - `T`: The type of the input data. Must implement [`bytemuck::Pod`].
/// - `R`: The type of the expected output data. Must implement [`bytemuck::Pod`].
///
/// # Parameters
///
/// - `cid`: The call identifier specifying the ocall to make.
/// - `data`: A reference to the input data of type `T`.
///
/// # Returns
///
/// Returns `Ok(R)` with the deserialized output data if the ocall was successful,
/// or an [`OcallError`] if any error occurred during serialization, buffer allocation,
/// or ocall execution.
///
/// # Safety
///
/// Both `T` and `R` must have a size known at compile time and must not contain any padding or uninitialized data,
/// as required by [`bytemuck::Pod`]. This ensures safe conversion to and from raw bytes.
///
/// # Example
///
/// ```no_run
/// # let fd = 0;
/// let request = ReadRequest::new(fd);
/// let response: Result<ReadResponse, OcallError> = ocall_bytemuck(oCID::IO, &request);
/// ```
pub fn ocall_bytemuck<T, R>(cid: oCID, data: &T) -> Result<R, OcallError>
where
    T: bytemuck::Pod,
    R: bytemuck::Pod,
{
    let data = bytemuck::bytes_of(data);
    if data.len() > MAX_INPUT_LENGTH {
        print_error(&format!(
            "input data is too large: {} > {MAX_INPUT_LENGTH}",
            data.len()
        ));
        return Err(OcallError::InputTooLarge);
    }

    let output_size = core::mem::size_of::<R>();

    if output_size > MAX_INPUT_LENGTH {
        print_error(&format!(
            "input data is too large: {output_size} > {MAX_INPUT_LENGTH}",
        ));
        return Err(OcallError::OutputTooLarge);
    }

    let result: Vec<u8> = ocall_dynamic(cid, data.len().max(output_size), data, true)?;
    Ok(*bytemuck::from_bytes(&result))
}

/// Creates an ocall with full control over the input and output data.
///
/// # Parameters
///
/// - `cid`: the ocall ID
/// - `size`: the maximal size of the input and the output
/// - `data`: the data that should be send as argument to the ocall
/// - `expect_data`: used to optimize calls which don't return any data
fn ocall_dynamic(
    cid: oCID,
    size: usize,
    data: &[u8],
    expect_data: bool,
) -> Result<Vec<u8>, OcallError> {
    let mut buf: Vec<u8> = alloc::vec![0u8; ocall::OCall::HEADER_SIZE + size];
    let mut ctx = ocall::OCall::prepare(&mut buf).map_err(|e| {
        // Printing will likely fail too, but as it uses `ocall_buf`, we are
        // not risking to end up in a recursive call.
        print_error(&format!("failed to prepare ocall: {e:?}"));
        OcallError::PreparationFailure(e)
    })?;
    ctx.request()[..data.len()].copy_from_slice(data);
    ctx.request_length(data.len());
    ctx.call(cid as u64, expect_data).map_err(|e| {
        print_error(&format!("call {cid:?} failed: {e:?}"));
        OcallError::CallFailure(e)
    })?;

    if expect_data {
        log_debug("got response");
        log_debug(&format!("received {:?}", ctx.response_length()));
        Ok(ctx.response().to_vec())
    } else {
        Ok(vec![])
    }
}

/// Performs an ocall using the specified `cid` and payload.
///
/// Unlike [`ocall_dynamic`], this function suppresses error reporting if the ocall fails with a [`Status`] code.
/// This design avoids attempting to log messages in the event of such failures, which could otherwise
/// trigger recursive errors and result in unbounded recursion.
///
/// If `subcommand` is `Some`, the byte will be copied to the beginning of the buffer, followed by the
/// payload in `buffer`, otherwise the ocall will consist only of the contents in the `buffer`.
///
/// # Parameters
///
/// - `cid`: The call identifier specifying the ocall to make.
/// - `buffer`: The data of the command.
/// - `subcommand`: An optional byte, allowing ocall overloading.
pub fn ocall_buf(cid: oCID, buffer: &[u8], subcommand: Option<u8>) -> Status {
    if buffer.len() > MAX_INPUT_LENGTH {
        log_warn(&format!(
            "could not do ocall_buf: input data is too long: {:?}...",
            &String::from_utf8_lossy(buffer)[..20]
        ));
        return Status::ShortBuffer;
    }
    // Reserve buffer for ocall content
    let mut out: [u8; ocall::OCall::HEADER_SIZE + MAX_INPUT_LENGTH] =
        [0; ocall::OCall::HEADER_SIZE + MAX_INPUT_LENGTH];

    // Prepara the OCall
    let mut ctx = match ocall::OCall::prepare(&mut out) {
        Ok(ctx) => ctx,
        Err(_) => return Status::InternalError,
    };

    // Copy payload data into the OCall request
    let req = ctx.request();
    match subcommand {
        Some(sub) => {
            req[0] = sub;
            req[1..buffer.len() + 1].copy_from_slice(buffer);
            ctx.request_length(buffer.len() + 1);
        }
        None => {
            req[0..buffer.len()].copy_from_slice(buffer);
            ctx.request_length(buffer.len());
        }
    }
    // Make the call
    if ctx.call(cid as u64, true).is_err() {
        return Status::InternalError;
    }

    Status::Success
}

/// Entry into the enclave application, exectuion starts form here.
///
/// Registers ecalls (edge calls), which are conceptually just ocalls waiting for
/// a response. After registering all ecalls, starts busy waiting on them.
#[eapp_entry]
pub fn entry() -> u64 {
    /* Start a server for ecalls: */
    let mut server = ecall::Server::new();

    /* Maximum expected input size: */
    if !server.max_input_size(ecall::ECall::HEADER_SIZE + MAX_INPUT_LENGTH) {
        return Status::InternalError as u64;
    }

    /* Assure that attestation report can fit to ecall output buffer*/
    if !server.max_output_size(attestation::REPORT_MAX_LENGTH) {
        return Status::InternalError as u64;
    }

    /* Register listener */
    let listener = PingListener {};
    server.register(eCID::Ping as u32, &listener);
    let runner = WasmRunner {};
    server.register(eCID::RunWasm as u32, &runner);
    let log_listener = LogLevelListener {};
    server.register(eCID::LogLevel as u32, &log_listener);

    // Start listening to ecalls, until non-success
    return server.serve() as u64;
}
