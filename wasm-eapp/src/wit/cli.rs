use alloc::{format, string::String};

use super::*;
use crate::{log_debug, ocall_bytemuck, wasi::cli::stdin::InputStream};
use shared::ocall::CID as oCID;
use shared::ocall::general::*;
impl wasi::cli::environment::Host for Host {
    #[doc = " Get the POSIX-style environment variables."]
    #[doc = " "]
    #[doc = " Each environment variable is provided as a pair of string variable names"]
    #[doc = " and string value."]
    #[doc = " "]
    #[doc = " Morally, these are a value import, but until value imports are available"]
    #[doc = " in the component model, this import function should return the same"]
    #[doc = " values each time it is called."]
    fn get_environment(
        &mut self,
    ) -> wasmtime::component::__internal::Vec<(
        wasmtime::component::__internal::String,
        wasmtime::component::__internal::String,
    )> {
        log_debug("get_environment");
        vec![]
    }

    #[doc = " Get the POSIX-style arguments to the program."]
    fn get_arguments(
        &mut self,
    ) -> wasmtime::component::__internal::Vec<wasmtime::component::__internal::String> {
        log_debug("get_arguments");

        let argc: ArgumentsCountResponse =
            ocall_bytemuck(oCID::General, &ArgumentsCountRequest::new()).expect("ocall failed");

        log_debug(&format!("expecting {} arguments", argc.num));

        let mut res = vec![];

        for i in 0..argc.num {
            let argument: ArgumentResponse =
                ocall_bytemuck(oCID::General, &ArgumentRequest::new(i)).expect("ocall failed");

            let arg = String::from_utf8_lossy(argument.data()).into_owned();
            log_debug(&format!("received arg {arg}"));
            res.push(arg);
        }

        res
    }

    #[doc = " Return a path that programs should use as their initial current working"]
    #[doc = " directory, interpreting `.` as shorthand for this."]
    fn initial_cwd(&mut self) -> Option<wasmtime::component::__internal::String> {
        log_debug("initial_cwd");
        todo!()
    }
}

impl wasi::cli::exit::Host for Host {
    #[doc = " Exit the current instance and any linked instances."]
    fn exit(&mut self, status: Result<(), ()>) {
        log_debug("exit");
    }

    #[doc = " Exit the current instance and any linked instances, reporting the"]
    #[doc = " specified status code to the host."]
    #[doc = " "]
    #[doc = " The meaning of the code depends on the context, with 0 usually meaning"]
    #[doc = " \"success\", and other values indicating various types of failure."]
    #[doc = " "]
    #[doc = " This function does not return; the effect is analogous to a trap, but"]
    #[doc = " without the connotation that something bad has happened."]
    fn exit_with_code(&mut self, status_code: u8) {
        log_debug("exit_with_code");
        todo!()
    }
}

impl wasi::cli::stdin::Host for Host {
    fn get_stdin(&mut self) -> wasmtime::component::Resource<InputStream> {
        log_debug("get_stdin");
        wasmtime::component::Resource::new_own(0)
    }
}
impl wasi::cli::stdout::Host for Host {
    fn get_stdout(&mut self) -> wasmtime::component::Resource<wasi::cli::stdout::OutputStream> {
        log_debug("get_stdout");
        wasmtime::component::Resource::new_own(1)
    }
}
impl wasi::cli::stderr::Host for Host {
    fn get_stderr(&mut self) -> wasmtime::component::Resource<wasi::cli::stderr::OutputStream> {
        log_debug("get_stderr");
        wasmtime::component::Resource::new_own(2)
    }
}

impl wasi::cli::terminal_input::Host for Host {}

impl wasi::cli::terminal_input::HostTerminalInput for Host {
    fn drop(&mut self, rep: wasmtime::component::Resource<TerminalInput>) -> wasmtime::Result<()> {
        log_debug("terminal_input::drop");
        todo!()
    }
}

impl wasi::cli::terminal_output::Host for Host {}

impl wasi::cli::terminal_output::HostTerminalOutput for Host {
    fn drop(&mut self, rep: wasmtime::component::Resource<TerminalOutput>) -> wasmtime::Result<()> {
        log_debug("terminal_output::drop");
        todo!()
    }
}

impl wasi::cli::terminal_stdin::Host for Host {
    #[doc = " If stdin is connected to a terminal, return a `terminal-input` handle"]
    #[doc = " allowing further interaction with it."]
    fn get_terminal_stdin(&mut self) -> Option<wasmtime::component::Resource<TerminalInput>> {
        log_debug("get_terminal_stdin");
        None
    }
}
impl wasi::cli::terminal_stdout::Host for Host {
    #[doc = " If stdout is connected to a terminal, return a `terminal-output` handle"]
    #[doc = " allowing further interaction with it."]
    fn get_terminal_stdout(&mut self) -> Option<wasmtime::component::Resource<TerminalOutput>> {
        log_debug("get_terminal_stdout");
        None
    }
}
impl wasi::cli::terminal_stderr::Host for Host {
    #[doc = " If stderr is connected to a terminal, return a `terminal-output` handle"]
    #[doc = " allowing further interaction with it."]
    fn get_terminal_stderr(&mut self) -> Option<wasmtime::component::Resource<TerminalOutput>> {
        log_debug("get_terminal_stderr");
        None
    }
}
