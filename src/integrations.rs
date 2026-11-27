use std::{
    io::Read,
    process::{Command, Stdio},
};

use crate::collectors::{clean, read};

pub fn command(program: &str, args: &[&str]) -> Vec<String> {
    let Ok(mut child) = Command::new("timeout")
        .args(["-k", "1", "3", program])
        .args(args)
        .env("SYSTEMD_COLORS", "0")
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
    else {
        return Vec::new();
    };
    let mut buffer = Vec::new();
    if let Some(stdout) = child.stdout.take() {
        let _ = stdout.take(512 * 1024).read_to_end(&mut buffer);
    }
    if !child.wait().is_ok_and(|status| status.success()) {
        return Vec::new();
    }
    String::from_utf8_lossy(&buffer)
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(clean)
        .collect()
}

pub fn collect(section: usize) -> Vec<String> {
    match section {
        3 => command("nvidia-smi", &[
            "--query-gpu=name,driver_version,utilization.gpu,memory.used,memory.total,temperature.gpu,clocks.gr,power.draw,fan.speed",
            "--format=csv",
        ]),
        5 => {
            let mut rows = command("ip", &["-brief", "address"]);
            rows.extend(command("ip", &["route"]));
            rows.extend(command("ss", &["-tunap"]));
            if let Some(dns) = read("/etc/resolv.conf") {
                rows.extend(dns.lines().filter(|line| line.starts_with("nameserver")).map(clean));
            }
            rows
        }
        7 => {
            let mut rows = command("systemctl", &["list-units", "--type=service", "--all", "--no-legend", "--no-pager"]);
            rows.extend(command("systemctl", &["list-timers", "--all", "--no-pager"]));
            rows
        }
        8 => {
            let mut rows = command("docker", &["--host", "unix:///var/run/docker.sock", "ps", "-a"]);
            rows.extend(command("podman", &["--remote=false", "ps", "-a"]));
            rows.extend(command("lxc-ls", &["--fancy"]));
            rows.extend(command("systemd-detect-virt", &[]));
            rows
        }
        9 => {
            let mut rows = command("who", &[]);
            rows.extend(command("ss", &["-lntup"]));
            rows.extend(command("journalctl", &["--no-pager", "-q", "-n", "75", "_COMM=sshd"]));
            rows
        }
        10 => command("journalctl", &["--no-pager", "-q", "-n", "250", "--reverse", "-o", "short-iso"]),
        11 => {
            let mut rows = command("lspci", &[]);
            rows.extend(command("lsusb", &[]));
            rows
        }
        _ => Vec::new(),
    }
}
