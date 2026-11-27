use std::{
    fs,
    io::Read,
    path::Path,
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
        1 => {
            let mut rows = kernel_rows("/proc/stat", &["intr ", "ctxt ", "procs_running ", "procs_blocked "]);
            rows.extend(kernel_rows("/sys/devices/system/node/online", &[""]));
            if let Ok(policies) = fs::read_dir("/sys/devices/system/cpu/cpufreq") {
                for policy in policies.flatten().take(128) {
                    if !policy.file_name().to_string_lossy().starts_with("policy") {
                        continue;
                    }
                    for metric in ["scaling_cur_freq", "scaling_min_freq", "scaling_max_freq", "scaling_governor"] {
                        if let Some(value) = read(policy.path().join(metric)) {
                            let unit = if metric.ends_with("_freq") { " kHz" } else { "" };
                            rows.push(clean(&format!("{}  {metric}  {}{unit}", policy.file_name().to_string_lossy(), value.trim())));
                        }
                    }
                }
            }
            rows
        }
        2 => {
            let mut rows = kernel_rows("/proc/vmstat", &["pgpgin ", "pgpgout ", "pswpin ", "pswpout ", "oom_kill "]);
            if let Ok(devices) = fs::read_dir("/sys/block") {
                for device in devices.flatten().filter(|device| device.file_name().to_string_lossy().starts_with("zram")).take(32) {
                    let name = device.file_name();
                    if let Some(raw) = read(device.path().join("mm_stat")) {
                        rows.push(clean(&format!("{}  mm_stat  {}", name.to_string_lossy(), raw.trim())));
                    }
                }
            }
            rows
        }
        3 => command("nvidia-smi", &[
            "--query-gpu=name,driver_version,utilization.gpu,memory.used,memory.total,temperature.gpu,clocks.gr,power.draw,fan.speed",
            "--format=csv",
        ]),
        5 => {
            let mut rows = command("ip", &["-brief", "address"]);
            rows.extend(command("ip", &["route"]));
            rows.extend(command("ip", &["-6", "route"]));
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

fn kernel_rows(path: impl AsRef<Path>, prefixes: &[&str]) -> Vec<String> {
    let path = path.as_ref();
    read(path)
        .unwrap_or_default()
        .lines()
        .filter(|line| prefixes.iter().any(|prefix| line.starts_with(prefix)))
        .map(|line| {
            if line.starts_with("intr ") {
                return clean(
                    &line
                        .split_whitespace()
                        .take(2)
                        .collect::<Vec<_>>()
                        .join(" "),
                );
            }
            if prefixes.contains(&"") {
                return clean(&format!("{}  {line}", path.display()));
            }
            clean(line)
        })
        .collect()
}
