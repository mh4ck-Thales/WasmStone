use rand::Rng;
use std::{
    collections::HashMap,
    fmt::Display,
    fs::{File, OpenOptions},
    io::{ErrorKind, Read, Write},
    marker::PhantomData,
    net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream},
    str::from_utf8,
    sync::{Arc, Mutex},
};

use happ::{
    Status,
    ocall::{Listener, OCall},
};
use shared::{
    MAX_INPUT_LENGTH,
    ocall::{
        PrintCmd,
        fs::*,
        general::*,
        io::*,
        net::{
            IpSocketAddress, ListenerAcceptResponse, ListenerBindRequest, ListenerBindResponse,
            LocalAddrResponse, NetCmd, NetError, ShutdownRequest, ShutdownType,
        },
    },
};

#[derive(Debug, Clone)]
pub struct Printer {}

impl Listener for Printer {
    fn on_ocall(&self, ctx: &mut OCall) -> Status {
        let req = ctx.request();

        let Ok(kind) = PrintCmd::try_from(req[0]) else {
            log::warn!("invalid print cmd {}", req[0]);
            return Status::InternalError;
        };

        if matches!(kind, PrintCmd::I32) {
            print!("[I32] ");
            let printer = IntPrinter::<i32>::default();
            return printer.print(&req[1..]);
        }

        let result = from_utf8(&req[1..]);
        match result {
            Ok(s) => match kind {
                PrintCmd::Stdout => print!("{s}"),
                PrintCmd::Stderr => eprint!("{s}"),
                PrintCmd::Debug => log::debug!("[ENCLAVE] {s}"),
                PrintCmd::Info => log::info!("[ENCLAVE] {s}"),
                PrintCmd::Warn => log::warn!("[ENCLAVE] {s}"),
                PrintCmd::Error => log::error!("[ENCLAVE] {s}"),
                _ => log::error!("non utf-8 cases should have been handled"),
            },
            Err(e) => {
                println!("Enclave error: {}", e);
                println!("Data: {:02X?}", req);
            }
        }

        Status::Success
    }
}

pub trait EndianRead: Sized {
    fn from_le_bytes(bytes: &[u8]) -> Option<Self>;
}

macro_rules! impl_EndianRead_for_ints (( $($int:ident),* ) => {
    $(
        impl EndianRead for $int {
            fn from_le_bytes(bytes: &[u8]) -> Option<Self> {
                if bytes.len() == std::mem::size_of::<$int>() {
                    let array: [u8; std::mem::size_of::<$int>()] = bytes.try_into().ok()?;
                    Some(<$int>::from_le_bytes(array))
                } else {
                    None
                }

            }
        }
    )*
});

impl_EndianRead_for_ints!(u8, u16, u32, u64);
impl_EndianRead_for_ints!(i8, i16, i32, i64);

#[derive(Default)]
pub struct IntPrinter<T: EndianRead + Display> {
    _marker: PhantomData<T>,
}

impl<T: EndianRead + Display> IntPrinter<T> {
    fn print(&self, buf: &[u8]) -> Status {
        match T::from_le_bytes(buf) {
            Some(val) => println!("Enclave: {}", val),
            None => {
                println!("Failed to read enclave data: {:02X?}", buf);
            }
        }

        Status::Success
    }
}

#[derive(Debug)]
pub struct State {
    pub last_command: Vec<String>,
    open_files: HashMap<u32, File>,
    sockets: HashMap<u32, (TcpStream, SocketAddr)>,
    max_fd: u32,
    listener: Option<TcpListener>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            last_command: vec![],
            open_files: Default::default(),
            sockets: Default::default(),
            // 0: stdin, 1: stdout, 2: stderr, 3: preopened /
            max_fd: 4,
            listener: None,
        }
    }
}

pub struct FileHandler {
    state: Arc<Mutex<State>>,
}

impl FileHandler {
    pub fn new(state: Arc<Mutex<State>>) -> Self {
        Self { state }
    }

    /// On success, opens a new file and sets the response to a u32 fd,
    /// which can be used in later reads & writes
    fn handle_open(&self, ctx: &mut OCall) -> Status {
        log::debug!("handling open");

        let or: OpenRequest = *bytemuck::from_bytes(ctx.request());

        let path = match or.get_path() {
            Ok(p) => p,
            Err(e) => {
                log::warn!("could not parse file path in open: {e:?}");
                return Status::InternalError;
            }
        };

        log::debug!("Trying to open {}", &path);
        let file = match OpenOptions::new()
            .read(or.read.into())
            .append(or.append.into())
            .write(or.write.into())
            .create(or.create.into())
            .open(path.clone())
        {
            Ok(file) => file,
            Err(e) => {
                log::warn!("FileOpener could not open file {}: {e}", &path);
                return Status::InternalError;
            }
        };

        let fd = self.state.lock().unwrap().max_fd;

        self.state.lock().unwrap().open_files.insert(fd, file);
        self.state.lock().unwrap().max_fd = fd + 1;

        let open_response = OpenResponse::new(fd);
        let data = bytemuck::bytes_of(&open_response);
        ctx.response()[..data.len()].copy_from_slice(data);
        ctx.response_length(data.len());
        Status::Success
    }

    fn handle_close(&self, ctx: &mut OCall) -> Status {
        log::debug!("handling close file ocall");

        let CloseRequest { fd, .. } = *bytemuck::from_bytes(ctx.request());

        let mut binding = self.state.lock().unwrap();
        match binding.open_files.remove(&fd) {
            Some(_) => {
                log::info!("closed file with fd {fd}");
            }
            None => {
                // Maybe send an error here? But I guess if we don't track the file
                // anymore, it's probably closed already and we don't need to crash
                log::warn!("Unknown file descriptor {fd} while trying to close file");
            }
        };

        Status::Success
    }
}

impl Listener for FileHandler {
    fn on_ocall(&self, ctx: &mut OCall) -> Status {
        log::debug!("handling file ocall");
        let req = ctx.request();

        let Ok(kind) = FileCmd::try_from(req[0]) else {
            log::warn!("invalid File cmd {}", req[0]);
            return Status::InternalError;
        };

        match kind {
            FileCmd::Open => self.handle_open(ctx),
            FileCmd::Close => self.handle_close(ctx),
        }
    }
}

pub struct IoHandler {
    state: Arc<Mutex<State>>,
}

impl IoHandler {
    pub fn new(state: Arc<Mutex<State>>) -> Self {
        Self { state }
    }

    fn handle_read_blocking(&self, ctx: &mut OCall) -> Status {
        log::debug!("handling blocking read ocall");

        let rr: ReadRequest = *bytemuck::from_bytes(ctx.request());

        let binding = self.state.lock().unwrap();

        let mut file = match binding.open_files.get(&rr.fd) {
            Some(f) => f,
            None => {
                log::warn!(
                    "Unknown file descriptor {} while trying to read file",
                    rr.fd
                );
                return Status::InternalError;
            }
        };

        log::trace!(
            "found file for fd {}, trying to read {} bytes",
            rr.fd,
            rr.len
        );

        let mut read_response = ReadResponse::new(rr.len);
        match file.read(read_response.data_mut()) {
            Ok(n) => {
                log::trace!("read {n} bytes from file");
                read_response.len = n as u64;
            }
            Err(e) => {
                log::warn!("Failed to read file {}: {e}", rr.fd);
                return Status::InternalError;
            }
        };

        let data = bytemuck::bytes_of(&read_response);
        ctx.response()[..data.len()].copy_from_slice(data);
        ctx.response_length(data.len());
        Status::Success
    }

    fn handle_write_blocking(&self, ctx: &mut OCall) -> Status {
        log::debug!("handling blocking write ocall");

        let mut wr: WriteBlockingRequest = *bytemuck::from_bytes(ctx.request());

        let mut binding = self.state.lock().unwrap();

        let Ok(n) = (if let Some(mut file) = binding.open_files.get(&wr.fd) {
            log::debug!("found file for fd {}", wr.fd);

            file.write(wr.data_mut())
                .map_err(|e| log::warn!("could not write to file: {e}"))
        } else if let Some((stream, _)) = binding.sockets.get_mut(&wr.fd) {
            log::debug!("found socket for fd {}", wr.fd);

            stream
                .write(wr.data_mut())
                .map_err(|e| log::warn!("could not write to stream: {e}"))
        } else {
            log::warn!("Unknown file descriptor {} while trying to write", wr.fd);
            Err(())
        }) else {
            return Status::InternalError;
        };

        let write_response = WriteBlockingResponse::new(n);
        let data = bytemuck::bytes_of(&write_response);
        ctx.response()[..data.len()].copy_from_slice(data);
        ctx.response_length(data.len());
        Status::Success
    }

    fn handle_read(&self, ctx: &mut OCall) -> Status {
        log::debug!("handling read ocall");

        let rr: ReadRequest = *bytemuck::from_bytes(ctx.request());

        let mut binding = self.state.lock().unwrap();
        let (stream, _) = match binding.sockets.get_mut(&rr.fd) {
            Some(f) => f,
            None => {
                log::warn!(
                    "Unknown file descriptor {} while trying to read from socket",
                    rr.fd
                );
                return Status::InternalError;
            }
        };

        log::debug!("found socket for fd {}", rr.fd);

        let mut read_response = ReadResponse::new(rr.len);
        match stream.read(read_response.data_mut()) {
            Ok(n) => {
                read_response.len = n as u64;
            }
            Err(ref e) => {
                // We should never block here, as we only call if we are ready.
                // Still, we might end up in this situation, when we read multiple times
                // because we can read more then the ocall buffer can fit, and at some
                // point there will be no more data to read. Then we just signal that
                // we read everything so far, and no more data is available (yet).
                if e.kind() == std::io::ErrorKind::WouldBlock {
                    read_response.len = 0;
                } else {
                    log::warn!("could not read from stream {}: {e}", rr.fd);
                    return Status::InternalError;
                }
            }
        };

        let data = bytemuck::bytes_of(&read_response);
        ctx.response()[..data.len()].copy_from_slice(data);
        ctx.response_length(data.len());
        Status::Success
    }

    fn handle_write(&self, _ctx: &mut OCall) -> Status {
        log::warn!("handling write ocall (not implemented)");
        // Not yet implemented, should be using blocking_write
        Status::InternalError
    }

    /// Expects buffer with 4-byte fd pointing to a socket.
    ///
    /// # Returns
    /// - Buffer with 1 byte, 1 if readable without blocking, 0 otherwise
    fn is_readable(&self, ctx: &mut OCall) -> Status {
        log::debug!("handling ready-to-read ocall");

        let rr: ReadyToReadRequest = *bytemuck::from_bytes(ctx.request());

        let mut binding = self.state.lock().unwrap();
        let (stream, _) = match binding.sockets.get_mut(&rr.fd) {
            Some(f) => f,
            None => {
                log::warn!(
                    "Unknown file descriptor {} while trying to check readiness of socket",
                    rr.fd
                );
                return Status::InternalError;
            }
        };

        if let Err(e) = stream.set_nonblocking(true) {
            log::warn!("could not set stream to non-blocking: {:?}", e);
        }

        let mut buf = [0u8; 1];
        let readable = match stream.peek(&mut buf) {
            Ok(0) => false, // Connection closed
            Ok(_) => true,  // At least one byte available
            Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => false,
            Err(e) => {
                log::warn!("failure while peeking: {e}");
                return Status::InternalError;
            }
        };

        let ready_response = ReadyToReadResponse::new(readable);
        let data = bytemuck::bytes_of(&ready_response);
        ctx.response()[..data.len()].copy_from_slice(data);
        ctx.response_length(data.len());
        Status::Success
    }
}

impl Listener for IoHandler {
    fn on_ocall(&self, ctx: &mut OCall) -> Status {
        log::debug!("handling IO ocall");
        let req = ctx.request();

        let Ok(kind) = IOCmd::try_from(req[0]) else {
            log::warn!("invalid IO cmd {}", req[0]);
            return Status::InternalError;
        };

        match kind {
            IOCmd::ReadBlocking => self.handle_read_blocking(ctx),
            IOCmd::WriteBlocking => self.handle_write_blocking(ctx),
            IOCmd::Read => self.handle_read(ctx),
            IOCmd::Write => self.handle_write(ctx),
            IOCmd::ReadyToRead => self.is_readable(ctx),
        }
    }
}

pub struct NetHandler {
    state: Arc<Mutex<State>>,
}

impl NetHandler {
    pub fn new(state: Arc<Mutex<State>>) -> Self {
        Self { state }
    }

    fn handle_bind(&self, ctx: &mut OCall) -> Status {
        log::debug!("handling bind");

        let lr: ListenerBindRequest = *bytemuck::from_bytes(ctx.request());

        let mut binding = self.state.lock().unwrap();

        if binding.listener.is_some() {
            log::warn!("overwriting listener");
        }

        let (a, b, c, d) = lr.ip_socket_addr.ipv4;

        let mut resposne = ListenerBindResponse::new(NetError::Success);

        let listener = match TcpListener::bind((Ipv4Addr::new(a, b, c, d), lr.ip_socket_addr.port))
        {
            Ok(l) => l,
            Err(e) => {
                if e.kind() == ErrorKind::AddrInUse {
                    log::debug!("address is already in use");
                    resposne.set(NetError::AddrInUse);
                    return Status::Success;
                } else {
                    log::warn!("failed to bind TCP listener: {e}");
                    return Status::InternalError;
                }
            }
        };

        log::debug!("Listening with {listener:?}");

        binding.listener = Some(listener);
        let data = bytemuck::bytes_of(&resposne);
        ctx.response()[..data.len()].copy_from_slice(data);
        ctx.response_length(data.len());
        Status::Success
    }

    fn handle_accept(&self, ctx: &mut OCall) -> Status {
        log::debug!("handling accept");

        let mut binding = self.state.lock().unwrap();
        let Some(ref listener) = binding.listener else {
            log::warn!("trying to accept without listening first");
            return Status::InternalError;
        };

        if let Err(e) = listener.set_nonblocking(true) {
            log::warn!("could not set listener to non-blocking: {:?}", e);
        };

        let response = match listener.accept() {
            Ok((socket, address)) => {
                log::debug!("accepted connection from {address}");

                let ipv4 = match address {
                    SocketAddr::V4(ip) => ip.ip().octets(),
                    _ => {
                        log::warn!("only IPv4 supported");
                        return Status::InternalError;
                    }
                };

                let handle = binding.max_fd;
                binding.max_fd += 1;
                binding.sockets.insert(handle, (socket, address));

                let address = IpSocketAddress {
                    port: address.port(),
                    ipv4: ipv4.into(),
                };

                ListenerAcceptResponse::new(handle, address)
            }
            Err(ref e) => {
                if e.kind() == std::io::ErrorKind::WouldBlock {
                    let mut response = ListenerAcceptResponse::default();
                    response.set_error(NetError::WouldBlock);
                    response
                } else {
                    log::warn!("failed to accept connection: {e}");
                    return Status::InternalError;
                }
            }
        };

        let data = bytemuck::bytes_of(&response);
        ctx.response()[..data.len()].copy_from_slice(data);
        ctx.response_length(data.len());
        Status::Success
    }

    fn socket_read(&self, ctx: &mut OCall) -> Status {
        log::debug!("handling socket read");

        let socket_handle_bytes = match ctx.request()[1..5].try_into() {
            Ok(r) => r,
            Err(e) => {
                log::warn!("could not read socket handle: {e}");
                return Status::InternalError;
            }
        };
        let socket_handle = u32::from_le_bytes(socket_handle_bytes);

        let len = match ctx.request()[5..9].try_into() {
            Ok(r) => r,
            Err(e) => {
                log::warn!("could not read buffer length: {e}");
                return Status::InternalError;
            }
        };
        let buf_len = i32::from_le_bytes(len) as usize;

        let mut binding = self.state.lock().unwrap();

        let Some((stream, _)) = binding.sockets.get_mut(&socket_handle) else {
            log::warn!("no socket for handle {socket_handle} found");
            return Status::InternalError;
        };

        match stream.read(&mut ctx.response()[..buf_len]) {
            Ok(n) => ctx.response_length(n),
            Err(e) => {
                log::warn!("reading from socket failed: {e}");
                return Status::InternalError;
            }
        };

        Status::Success
    }

    fn socket_write(&self, ctx: &mut OCall) -> Status {
        log::debug!("handlign socket write");

        let socket_handle_bytes = match ctx.request()[1..5].try_into() {
            Ok(r) => r,
            Err(e) => {
                log::warn!("could not read socket handle: {e}");
                return Status::InternalError;
            }
        };
        let socket_handle = u32::from_le_bytes(socket_handle_bytes);

        let mut binding = self.state.lock().unwrap();

        let Some((stream, _)) = binding.sockets.get_mut(&socket_handle) else {
            log::warn!("no socket for handle {socket_handle} found");
            return Status::InternalError;
        };

        match stream.write(&ctx.request()[5..]) {
            Ok(n) => {
                let n = n as i32;
                ctx.response()[0..4].copy_from_slice(&n.to_le_bytes());
                ctx.response_length(4);
            }
            Err(e) => {
                log::warn!("could not write to socket: {e}");
                return Status::InternalError;
            }
        };

        Status::Success
    }

    // TODO this is not correct, closing != shutdown
    // (atm it is not used though)
    fn socket_close(&self, ctx: &mut OCall) -> Status {
        log::debug!("closing socket");

        let socket_handle_bytes = match ctx.request()[1..5].try_into() {
            Ok(r) => r,
            Err(e) => {
                log::warn!("could not read socket handle: {e}");
                return Status::InternalError;
            }
        };
        let socket_handle = u32::from_le_bytes(socket_handle_bytes);

        let mut binding = self.state.lock().unwrap();
        match binding.sockets.remove(&socket_handle) {
            Some((stream, _)) => {
                let _ = stream.shutdown(std::net::Shutdown::Both);
            }
            None => {
                log::warn!("socket not found");
            }
        }

        Status::Success
    }

    fn local_address(&self, ctx: &mut OCall) -> Status {
        log::debug!("local address");
        let binding = self.state.lock().unwrap();
        let la = match &binding.listener {
            Some(l) => {
                match l.local_addr() {
                    Ok(SocketAddr::V4(a)) => IpSocketAddress {
                        port: a.port(),
                        ipv4: a.ip().octets().into(),
                    },
                    Ok(SocketAddr::V6(_)) => {
                        log::warn!("IPv6 is not supported");
                        return Status::InternalError;
                    }
                    Err(e) => {
                        // TODO figure out what error is thrown when the listener is not bound
                        // and set the first byte of the response to NetError::NotBound and Status::Success
                        log::warn!("failed to get local address: {e}");
                        return Status::InternalError;
                    }
                }
            }
            None => todo!(),
        };

        let response = LocalAddrResponse::new(la);
        let data = bytemuck::bytes_of(&response);
        ctx.response()[..data.len()].copy_from_slice(data);
        ctx.response_length(data.len());
        Status::Success
    }

    fn shutdown(&self, ctx: &mut OCall) -> Status {
        log::debug!("shutdown");

        let sr: ShutdownRequest = *bytemuck::from_bytes(ctx.request());

        let binding = self.state.lock().unwrap();

        // not very nice, but I can't implement into in the shared library
        let shutdown_type: std::net::Shutdown = match sr.get_type() {
            ShutdownType::Receive => std::net::Shutdown::Read,
            ShutdownType::Send => std::net::Shutdown::Write,
            ShutdownType::Both => std::net::Shutdown::Both,
        };

        match binding.sockets.get(&sr.handle) {
            Some((stream, _)) => {
                let _ = stream.shutdown(shutdown_type);
            }
            None => {
                log::warn!("socket not found");
            }
        };

        Status::Success
    }
}

impl Listener for NetHandler {
    fn on_ocall(&self, ctx: &mut OCall) -> Status {
        log::debug!("handling net ocall");
        let req = ctx.request();

        let Ok(kind) = NetCmd::try_from(req[0]) else {
            log::warn!("invalid Net cmd {}", req[0]);
            return Status::InternalError;
        };

        match kind {
            NetCmd::ListenerBind => self.handle_bind(ctx),
            NetCmd::ListenerAccept => self.handle_accept(ctx),
            NetCmd::ListenerClose => todo!(),
            NetCmd::SocketRead => self.socket_read(ctx),
            NetCmd::SocketWrite => self.socket_write(ctx),
            NetCmd::SocketClose => self.socket_close(ctx),
            NetCmd::LocalAddr => self.local_address(ctx),
            NetCmd::Shutdown => self.shutdown(ctx),
        }
    }
}

pub struct GeneralHandler {
    state: Arc<Mutex<State>>,
}

impl GeneralHandler {
    pub fn new(state: Arc<Mutex<State>>) -> Self {
        Self { state }
    }
    fn random_bytes(&self, ctx: &mut OCall) -> Status {
        log::debug!("random bytes");

        let rr: RandomBytesRequest = *bytemuck::from_bytes(ctx.request());

        let mut rng = rand::rng();
        let bytes: Vec<u8> = (0..rr.len).map(|_| rng.random::<u8>()).collect();
        let mut random_bytes_response = RandomBytesResponse::new(bytes.len() as u64);
        random_bytes_response.data_mut().copy_from_slice(&bytes);

        let data = bytemuck::bytes_of(&random_bytes_response);
        ctx.response()[..data.len()].copy_from_slice(data);
        ctx.response_length(data.len());

        Status::Success
    }

    /// Returns the number of arguments passed to the last command.
    fn arguments_count(&self, ctx: &mut OCall) -> Status {
        log::debug!("arguments_count");
        let state = self.state.lock().unwrap();

        if state.last_command.is_empty() {
            log::warn!("no last command available");
            return Status::InternalError;
        }

        let args_count: u32 = (state.last_command.len() - 1) as u32;

        let arguments_count_response = ArgumentsCountResponse::new(args_count);
        let data = bytemuck::bytes_of(&arguments_count_response);
        ctx.response()[..data.len()].copy_from_slice(data);
        ctx.response_length(data.len());
        Status::Success
    }

    /// Expects a u32 argument index
    fn argument(&self, ctx: &mut OCall) -> Status {
        log::debug!("argument");

        let ar: ArgumentRequest = *bytemuck::from_bytes(ctx.request());

        let state = self.state.lock().unwrap();

        let arg = match state.last_command.get((ar.index + 1) as usize) {
            Some(arg) => {
                log::debug!("sending arg {arg}");
                arg
            }
            None => {
                log::warn!("no argument found at index {}", ar.index);
                ""
            }
        };
        let arg_bytes = arg.as_bytes();
        if arg_bytes.len() > MAX_INPUT_LENGTH {
            log::warn!("argument is too long, shortening to {MAX_INPUT_LENGTH} bytes");
        }
        let len = arg_bytes.len().min(MAX_INPUT_LENGTH);

        let mut argument_response = ArgumentResponse::new(len as u64);
        argument_response.data_mut().copy_from_slice(arg_bytes);

        let data = bytemuck::bytes_of(&argument_response);
        ctx.response()[..data.len()].copy_from_slice(data);
        ctx.response_length(data.len());
        Status::Success
    }
}

impl Listener for GeneralHandler {
    fn on_ocall(&self, ctx: &mut OCall) -> Status {
        log::debug!("handling general ocall");
        let req = ctx.request();

        let Ok(kind) = GeneralCmd::try_from(req[0]) else {
            log::warn!("invalid general cmd {}", req[0]);
            return Status::InternalError;
        };

        match kind {
            GeneralCmd::RandomBytes => self.random_bytes(ctx),
            GeneralCmd::ArgumentsCount => self.arguments_count(ctx),
            GeneralCmd::Argument => self.argument(ctx),
        }
    }
}
