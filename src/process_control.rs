use std::{
    io,
    os::fd::{AsRawFd, FromRawFd, OwnedFd},
};

use crate::collectors::{self, Process};

pub fn send(task: &Process, signal: i32) -> io::Result<()> {
    if task.pid <= 1 || task.pid == std::process::id() {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "protected PID",
        ));
    }
    let raw = unsafe { libc::syscall(libc::SYS_pidfd_open, task.pid, 0) };
    if raw < 0 {
        return Err(io::Error::last_os_error());
    }
    let descriptor = unsafe { OwnedFd::from_raw_fd(raw as i32) };
    let current = collectors::read(format!("/proc/{}/stat", task.pid))
        .as_deref()
        .and_then(collectors::process)
        .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))?;
    if current.2 != task.started {
        return Err(io::Error::from(io::ErrorKind::NotFound));
    }
    let result = unsafe {
        libc::syscall(
            libc::SYS_pidfd_send_signal,
            descriptor.as_raw_fd(),
            signal,
            std::ptr::null::<libc::siginfo_t>(),
            0,
        )
    };
    if result < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}
