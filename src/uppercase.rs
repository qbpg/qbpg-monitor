#![allow(non_snake_case)]
use std::{
    io,
    os::unix::process::CommandExt,
    process::{Command, ExitCode},
};

fn run() -> io::Result<()> {
    let executable = std::env::current_exe()?;
    let directory = executable
        .parent()
        .ok_or_else(|| io::Error::other("executable directory unavailable"))?;
    let mut command = Command::new(directory.join("qbpg"));
    command.arg0("QBPG");
    Err(command.args(std::env::args_os().skip(1)).exec())
}

fn main() -> ExitCode {
    if let Err(error) = run() {
        eprintln!("qbpg: {error}");
    }
    ExitCode::FAILURE
}
