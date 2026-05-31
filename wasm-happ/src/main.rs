use anyhow::Result;
use clap::Parser;
use happ::Status;
use shared::ecall::{LogLevel, CID as eCID};
use shared::ocall::CID as oCID;
use std::{
    io::{self, Write},
    str::from_utf8,
    sync::{Arc, Mutex},
    thread,
};
use wasm_happ::{FileHandler, GeneralHandler, IoHandler, NetHandler, Printer, State};

use happ::{
    builder::{Builder, Loadable},
    device::KEYSTONE_DEVICE_PATH,
    enclave::Handle,
    Enclave,
};

/// Wrapper around the happ::Error, as it does not implement std::error::Error
// TODO move the implmenetation to happ
#[derive(Debug)]
pub struct HappError(pub happ::Error);

impl std::fmt::Display for HappError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        <Self as std::fmt::Debug>::fmt(self, f)
    }
}

impl std::error::Error for HappError {}

#[derive(clap::ValueEnum, Clone, Debug, Default)]
enum LevelFilter {
    Off,
    Error,
    Warn,
    #[default]
    Info,
    Debug,
    Trace,
}

impl From<LevelFilter> for log::LevelFilter {
    fn from(val: LevelFilter) -> Self {
        match val {
            LevelFilter::Off => log::LevelFilter::Off,
            LevelFilter::Error => log::LevelFilter::Error,
            LevelFilter::Warn => log::LevelFilter::Warn,
            LevelFilter::Info => log::LevelFilter::Info,
            LevelFilter::Debug => log::LevelFilter::Debug,
            LevelFilter::Trace => log::LevelFilter::Trace,
        }
    }
}

impl From<LevelFilter> for LogLevel {
    fn from(value: LevelFilter) -> Self {
        match value {
            LevelFilter::Off => LogLevel::Off,
            LevelFilter::Error => LogLevel::Error,
            LevelFilter::Warn => LogLevel::Warn,
            LevelFilter::Info => LogLevel::Info,
            LevelFilter::Debug | LevelFilter::Trace => LogLevel::Debug,
        }
    }
}

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Path to the eyrie runtime
    #[arg(short, long)]
    eyrie: String,

    /// Path to the enclave app
    #[arg(short, long)]
    app: String,

    /// Path to the loader binary
    #[arg(short, long)]
    loader: String,

    /// Set log level
    #[arg(long)]
    log_level: Option<LevelFilter>,

    /// Size (KiB) of the allocation.
    /// Default: 196 MiB (200,704 KiB), the highest stable value observed.
    #[arg(short, long, default_value_t = 196 * 1024)]
    memory: usize,
}

fn run_wasm(path: String, handle: &Handle) {
    log::info!("Sending [wasm] ecall");
    let output = handle.ecall(eCID::RunWasm as u32, Some(path.into_bytes().into()));
    match output {
        Ok((status, data)) => {
            println!("Status: {status:?}");
            match data {
                Some(buffer) => {
                    println!("Response: {:02X?}", buffer);
                }
                None => println!("No data"),
            }
        }
        Err(error) => println!("Error: {error:?}"),
    }
}

fn ping(handle: &Handle) {
    log::info!("Sending [ping] ecall");
    let output = handle.ecall(eCID::Ping as u32, None);
    match output {
        Ok((status, data)) => {
            println!("Status: {status:?}");
            match data {
                Some(buffer) => {
                    if let Ok(result) = from_utf8(&buffer[..]) {
                        println!("Response: {:02X?}", result);
                    } else {
                        println!("Response: {:02X?}", buffer);
                    }
                }
                None => println!("No data"),
            }
        }
        Err(error) => println!("Error: {error:?}"),
    }
}

fn cli(handle: &Handle, general_state: Arc<Mutex<State>>) {
    println!("Enter 'quit' to exit.");

    loop {
        print!(">> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        match io::stdin().read_line(&mut input) {
            Ok(_) => {
                let trimmed_input = input.trim();
                let parts: Vec<&str> = trimmed_input.split_whitespace().collect();
                let mut state = general_state.lock().unwrap();
                state.last_command.clear();
                for s in parts.iter() {
                    state.last_command.push(s.to_string());
                }
                drop(state);

                if parts.is_empty() {
                    continue;
                }

                match parts.as_slice() {
                    ["run", filename, ..] => {
                        run_wasm(filename.to_string(), handle);
                    }
                    ["ping"] => ping(handle),
                    ["exit"] | ["quit"] | ["q"] => break,
                    _ => {
                        println!("Error: Unknown or malformed command: '{}'", trimmed_input);
                        println!("Available commands:");
                        println!("  run <filename>");
                        println!("  ping");
                    }
                }
            }
            Err(error) => {
                println!("Error reading input: {}", error);
                break;
            }
        }
    }
}

fn main() -> Result<(), HappError> {
    let args = Args::parse();
    let level = args.log_level.unwrap_or_default();

    env_logger::Builder::new()
        .format_timestamp(None)
        .filter(None, level.clone().into())
        .init();

    log::info!("Building enclave");
    let mut builder = Builder::new();

    // Setup shared memory bounds
    builder
        .setup_shared_memory(
            Builder::DEFAULT_UNTRUSTED_PTR,
            Builder::DEFAULT_UNTRUSTED_SIZE,
        )
        .map_err(HappError)?;

    // Setup free memory
    builder
        .setup_free_memory(args.memory * 1024)
        .map_err(HappError)?;

    builder
        .add(&args.app, Loadable::Binary)
        .map_err(HappError)?;

    builder
        .add(&args.eyrie, Loadable::Runtime)
        .map_err(HappError)?;

    builder
        .add(&args.loader, Loadable::Loader)
        .map_err(HappError)?;

    let mut enclave = Enclave::new(KEYSTONE_DEVICE_PATH).map_err(HappError)?;

    enclave.build(&builder).map_err(HappError)?;

    log::info!("Created enclave");

    // This cannot be trusted and should only be used for refernece
    // value when we run on a trusted host.
    let mut hash: [u8; 64] = [0; 64];
    if let Ok(hash_len) = enclave.hash(&mut hash) {
        log::info!(
            "Enclave hash: {:02X?} ({} bytes)",
            &hash[..hash_len],
            hash_len
        );
    }

    let printer = Printer {};
    enclave
        .register_ocall(oCID::Print as u32, &printer)
        .map_err(HappError)?;

    let state = Arc::new(Mutex::new(State::default()));
    let file_handler = FileHandler::new(state.clone());
    enclave
        .register_ocall(oCID::File as u32, &file_handler)
        .map_err(HappError)?;

    let net_listener = NetHandler::new(state.clone());
    enclave
        .register_ocall(oCID::Net as u32, &net_listener)
        .map_err(HappError)?;

    let io_listener = IoHandler::new(state.clone());
    enclave
        .register_ocall(oCID::IO as u32, &io_listener)
        .map_err(HappError)?;

    let general_listener = GeneralHandler::new(state.clone());
    enclave
        .register_ocall(oCID::General as u32, &general_listener)
        .map_err(HappError)?;

    let handle = enclave.handle().map_err(HappError)?;

    let state_handle = state.clone();
    let handler = thread::spawn(move || {
        // TODO this nonce should come from the remote verifier, ensuring freshness
        let nonce: [u8; 9] = [0, 1, 2, 3, 4, 5, 6, 7, 8];
        log::debug!("Attesting enclave with nonce {nonce:02X?}");
        let rv = handle.attest(&nonce);

        match rv {
            Ok(ref evidence) => {
                log::info!("Attestation report: {:02X?}", evidence.as_bytes());
                // TODO evidence verification
            }
            Err(error) => log::warn!("Enclave attestation failed: {error:?}"),
        }

        if handle
            .ecall(
                eCID::LogLevel as u32,
                Some(Box::new([
                    <LevelFilter as Into<LogLevel>>::into(level) as u8
                ])),
            )
            .is_err()
        {
            log::warn!("setting log level in the encalve failed");
        }
        cli(&handle, state_handle);
        log::info!("Stopping enclave");
        handle.stop();
    });

    let ret_value = enclave.run().map_err(HappError)?;
    let ret_status = Status::from(ret_value as u32);

    log::info!("Enclave returned: {ret_value:x} ({ret_status:?})");

    handler.join().unwrap();
    log::info!("Enclave stopped");

    Ok(())
}
