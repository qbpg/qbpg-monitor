use std::{
    collections::BTreeMap,
    fs,
    path::Path,
    time::{Instant, SystemTime, UNIX_EPOCH},
};

use serde::Serialize;

#[derive(Default, Serialize)]
pub struct Snapshot {
    pub timestamp: u64,
    pub cpu: BTreeMap<String, f64>,
    pub cpu_model: Option<String>,
    pub load: Option<String>,
    pub memory_kib: BTreeMap<String, u64>,
    pub memory_counts: BTreeMap<String, u64>,
    pub memory_percent: Option<f64>,
    pub memory_pressure: Option<String>,
    pub processes: Vec<Process>,
    pub network: Vec<Network>,
    pub storage: Vec<Disk>,
    pub mounts: Vec<Mount>,
    pub sensors: Vec<Sensor>,
    pub graphics: Vec<String>,
    pub facts: BTreeMap<String, String>,
}

#[derive(Clone, Serialize)]
pub struct Process {
    pub pid: u32,
    pub started: u64,
    pub parent: u32,
    pub name: String,
    pub state: String,
    pub threads: u64,
    pub nice: i64,
    pub cpu_percent: Option<f64>,
    pub memory_kib: Option<u64>,
}

#[derive(Serialize)]
pub struct Network {
    pub name: String,
    pub received: u64,
    pub sent: u64,
    pub received_packets: u64,
    pub sent_packets: u64,
    pub receive_bytes_per_second: Option<f64>,
    pub send_bytes_per_second: Option<f64>,
    pub errors: u64,
    pub dropped: u64,
}

#[derive(Serialize)]
pub struct Disk {
    pub name: String,
    pub read_bytes_per_second: Option<f64>,
    pub write_bytes_per_second: Option<f64>,
    pub operations_per_second: Option<f64>,
    pub busy_percent: Option<f64>,
}

#[derive(Serialize)]
pub struct Mount {
    pub path: String,
    pub filesystem: String,
    pub total_bytes: u64,
    pub available_bytes: u64,
    pub total_inodes: u64,
    pub available_inodes: u64,
    pub used_percent: f64,
}

#[derive(Serialize)]
pub struct Sensor {
    pub name: String,
    pub celsius: f64,
}

type Counters<const N: usize> = BTreeMap<String, [u64; N]>;

#[derive(Default)]
pub struct Sampler {
    time: Option<Instant>,
    cpu: Counters<2>,
    tasks: BTreeMap<u32, (u64, u64)>,
    network: Counters<2>,
    disks: Counters<5>,
}

pub fn clean(value: &str) -> String {
    value
        .chars()
        .filter(|ch| {
            !ch.is_control() && !matches!(ch, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        })
        .collect()
}

pub fn read(path: impl AsRef<Path>) -> Option<String> {
    fs::read_to_string(path).ok()
}

fn entries(path: impl AsRef<Path>) -> impl Iterator<Item = std::path::PathBuf> {
    fs::read_dir(path)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
}

fn cpu_counters(raw: &str) -> Counters<2> {
    raw.lines()
        .filter_map(|line| {
            let mut fields = line.split_whitespace();
            let name = fields.next()?;
            if !name.starts_with("cpu") {
                return None;
            }
            let values = fields
                .take(8)
                .map(str::parse::<u64>)
                .collect::<Result<Vec<_>, _>>()
                .ok()?;
            let idle = values.get(3)?.checked_add(*values.get(4).unwrap_or(&0))?;
            let total = values
                .iter()
                .try_fold(0_u64, |sum, value| sum.checked_add(*value))?;
            Some((name.into(), [total, idle]))
        })
        .collect()
}

fn rate(current: u64, previous: u64, seconds: Option<f64>) -> Option<f64> {
    let seconds = seconds.filter(|seconds| *seconds > 0.0)?;
    Some(current.checked_sub(previous)? as f64 / seconds)
}

pub fn process(raw: &str) -> Option<(Process, u64, u64)> {
    let (pid, rest) = raw.split_once('(')?;
    let (name, rest) = rest.rsplit_once(')')?;
    let fields = rest.split_whitespace().collect::<Vec<_>>();
    let ticks = fields
        .get(11)?
        .parse::<u64>()
        .ok()?
        .checked_add(fields.get(12)?.parse().ok()?)?;
    Some((
        Process {
            pid: pid.trim().parse().ok()?,
            started: fields.get(19)?.parse().ok()?,
            parent: fields.get(1)?.parse().ok()?,
            name: clean(name),
            state: fields.first()?.to_string(),
            threads: fields.get(17)?.parse().ok()?,
            nice: fields.get(16)?.parse().ok()?,
            cpu_percent: None,
            memory_kib: fields.get(21)?.parse::<u64>().ok().and_then(|pages| {
                let size = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
                u64::try_from(size)
                    .ok()?
                    .checked_mul(pages)
                    .map(|bytes| bytes / 1024)
            }),
        },
        ticks,
        fields.get(19)?.parse().ok()?,
    ))
}

fn mounts() -> Vec<Mount> {
    read("/proc/self/mounts")
        .unwrap_or_default()
        .lines()
        .filter_map(|line| {
            use std::{ffi::CString, mem::MaybeUninit};

            let mut fields = line.split_whitespace();
            let device = fields.next()?;
            let path = fields.next()?;
            let filesystem = fields.next()?;
            if !device.starts_with('/') && !matches!(filesystem, "btrfs" | "overlay" | "zfs") {
                return None;
            }
            let path = path
                .replace("\\040", " ")
                .replace("\\011", "\t")
                .replace("\\012", "\n")
                .replace("\\134", "\\");
            let target = CString::new(path.as_str()).ok()?;
            let mut stats = MaybeUninit::uninit();
            if unsafe { libc::statvfs(target.as_ptr(), stats.as_mut_ptr()) } != 0 {
                return None;
            }
            let stats = unsafe { stats.assume_init() };
            let total_bytes = stats.f_blocks.saturating_mul(stats.f_frsize);
            let available_bytes = stats.f_bavail.saturating_mul(stats.f_frsize);
            let used = stats.f_blocks.saturating_sub(stats.f_bfree);
            let user_blocks = used.saturating_add(stats.f_bavail);
            (user_blocks > 0).then(|| Mount {
                path: clean(&path),
                filesystem: clean(filesystem),
                total_bytes,
                available_bytes,
                total_inodes: stats.f_files,
                available_inodes: stats.f_favail,
                used_percent: 100.0 * used as f64 / user_blocks as f64,
            })
        })
        .collect()
}

impl Sampler {
    pub fn sample(&mut self) -> Snapshot {
        let now = Instant::now();
        let seconds = self
            .time
            .replace(now)
            .map(|previous| (now - previous).as_secs_f64());
        let mut result = Snapshot {
            timestamp: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
            load: read("/proc/loadavg").map(|raw| {
                raw.split_whitespace()
                    .take(3)
                    .collect::<Vec<_>>()
                    .join(" / ")
            }),
            cpu_model: read("/proc/cpuinfo").and_then(|raw| {
                raw.lines().find_map(|line| {
                    let (key, value) = line.split_once(':')?;
                    matches!(key.trim(), "model name" | "Hardware").then(|| clean(value.trim()))
                })
            }),
            memory_pressure: read("/proc/pressure/memory")
                .map(|raw| clean(&raw.replace('\n', " | "))),
            ..Snapshot::default()
        };

        let cpu = cpu_counters(&read("/proc/stat").unwrap_or_default());
        for (name, [total, idle]) in &cpu {
            if let Some([old_total, old_idle]) = self.cpu.get(name) {
                if let (Some(delta), Some(idle_delta)) =
                    (total.checked_sub(*old_total), idle.checked_sub(*old_idle))
                {
                    if delta > 0 && idle_delta <= delta {
                        result.cpu.insert(
                            name.clone(),
                            100.0 * (delta - idle_delta) as f64 / delta as f64,
                        );
                    }
                }
            }
        }
        self.cpu = cpu;

        for line in read("/proc/meminfo").unwrap_or_default().lines() {
            if let Some((name, value)) = line.split_once(':') {
                let mut fields = value.split_whitespace();
                if let Some(value) = fields.next().and_then(|value| value.parse().ok()) {
                    if fields.next() == Some("kB") {
                        result.memory_kib.insert(name.into(), value);
                    } else {
                        result.memory_counts.insert(name.into(), value);
                    }
                }
            }
        }
        if let (Some(total), Some(available)) = (
            result.memory_kib.get("MemTotal"),
            result.memory_kib.get("MemAvailable"),
        ) {
            if *total > 0 && available <= total {
                result.memory_percent = Some(100.0 * (total - available) as f64 / *total as f64);
            }
        }

        let ticks_per_second = unsafe { libc::sysconf(libc::_SC_CLK_TCK) };
        let mut tasks = BTreeMap::new();
        for entry in entries("/proc").filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.parse::<u32>().is_ok())
        }) {
            if let Some((mut task, ticks, started)) =
                read(entry.join("stat")).as_deref().and_then(process)
            {
                if let Some((old_start, old_ticks)) = self.tasks.get(&task.pid) {
                    if *old_start == started && ticks_per_second > 0 {
                        task.cpu_percent = rate(ticks, *old_ticks, seconds)
                            .map(|value| 100.0 * value / ticks_per_second as f64);
                    }
                }
                tasks.insert(task.pid, (started, ticks));
                result.processes.push(task);
            }
        }
        self.tasks = tasks;
        result.processes.sort_unstable_by_key(|task| task.pid);

        let mut interfaces = BTreeMap::new();
        for line in read("/proc/net/dev").unwrap_or_default().lines().skip(2) {
            let Some((name, values)) = line.rsplit_once(':') else {
                continue;
            };
            let Ok(values) = values
                .split_whitespace()
                .map(str::parse::<u64>)
                .collect::<Result<Vec<_>, _>>()
            else {
                continue;
            };
            if values.len() < 16 {
                continue;
            }
            let name = clean(name.trim());
            let previous = self.network.get(&name);
            result.network.push(Network {
                name: name.clone(),
                received: values[0],
                sent: values[8],
                received_packets: values[1],
                sent_packets: values[9],
                receive_bytes_per_second: previous
                    .and_then(|previous| rate(values[0], previous[0], seconds)),
                send_bytes_per_second: previous
                    .and_then(|previous| rate(values[8], previous[1], seconds)),
                errors: values[2].saturating_add(values[10]),
                dropped: values[3].saturating_add(values[11]),
            });
            interfaces.insert(name, [values[0], values[8]]);
        }
        self.network = interfaces;

        let mut disks = BTreeMap::new();
        for line in read("/proc/diskstats").unwrap_or_default().lines() {
            let fields = line.split_whitespace().collect::<Vec<_>>();
            if fields.len() < 14 {
                continue;
            }
            let name = fields[2];
            if name.starts_with("loop")
                || name.starts_with("ram")
                || !Path::new("/sys/block").join(name).exists()
            {
                continue;
            }
            let Ok(values) = [5, 9, 3, 7, 12]
                .into_iter()
                .map(|index| fields[index].parse::<u64>())
                .collect::<Result<Vec<_>, _>>()
            else {
                continue;
            };
            let current = [values[0], values[1], values[2], values[3], values[4]];
            let previous = self.disks.get(name);
            let per_second =
                |index: usize| previous.and_then(|old| rate(current[index], old[index], seconds));
            result.storage.push(Disk {
                name: clean(name),
                read_bytes_per_second: per_second(0).map(|value| value * 512.0),
                write_bytes_per_second: per_second(1).map(|value| value * 512.0),
                operations_per_second: per_second(2)
                    .zip(per_second(3))
                    .map(|(read, write)| read + write),
                busy_percent: per_second(4).map(|value| value / 10.0),
            });
            disks.insert(name.to_owned(), current);
        }
        self.disks = disks;
        result.mounts = mounts();

        for zone in entries("/sys/class/thermal").filter(|path| {
            path.file_name()
                .is_some_and(|name| name.to_string_lossy().starts_with("thermal_zone"))
        }) {
            if let Some(value) =
                read(zone.join("temp")).and_then(|value| value.trim().parse::<i64>().ok())
            {
                let name = read(zone.join("type")).unwrap_or_else(|| zone.display().to_string());
                result.sensors.push(Sensor {
                    name: clean(name.trim()),
                    celsius: value as f64 / 1000.0,
                });
            }
        }
        for card in entries("/sys/class/drm").filter(|path| {
            path.file_name().is_some_and(|name| {
                name.to_str()
                    .and_then(|name| name.strip_prefix("card"))
                    .is_some_and(|name| name.parse::<u32>().is_ok())
            })
        }) {
            if let Some(vendor) = read(card.join("device/vendor")) {
                let device = read(card.join("device/device")).unwrap_or_default();
                let driver = fs::read_link(card.join("device/driver")).ok();
                let driver = driver
                    .as_deref()
                    .and_then(Path::file_name)
                    .and_then(|name| name.to_str())
                    .unwrap_or("—");
                result.graphics.push(clean(&format!(
                    "{}  {}:{}  {}",
                    card.file_name().unwrap_or_default().to_string_lossy(),
                    vendor.trim(),
                    device.trim(),
                    driver
                )));
            }
        }
        result
            .facts
            .insert("architecture".into(), std::env::consts::ARCH.into());
        for (key, path) in [
            ("kernel", "/proc/sys/kernel/osrelease"),
            ("host_uptime", "/proc/uptime"),
            ("os", "/etc/os-release"),
            ("board", "/sys/class/dmi/id/board_name"),
            ("bios", "/sys/class/dmi/id/bios_version"),
            ("apparmor", "/sys/module/apparmor/parameters/enabled"),
            ("selinux", "/sys/fs/selinux/enforce"),
            ("cgroup", "/proc/self/cgroup"),
        ] {
            if let Some(value) = read(path) {
                let value = if key == "os" {
                    value
                        .lines()
                        .find_map(|line| line.strip_prefix("PRETTY_NAME="))
                        .unwrap_or("")
                        .trim_matches('"')
                } else {
                    value.trim()
                };
                result.facts.insert(key.into(), clean(value));
            }
        }
        result
    }
}

pub fn doctor() -> BTreeMap<&'static str, bool> {
    [
        ("procfs", Path::new("/proc/stat").is_file()),
        ("sysfs", Path::new("/sys/class").is_dir()),
        ("systemd", Path::new("/run/systemd/system").is_dir()),
        (
            "cgroup_v2",
            Path::new("/sys/fs/cgroup/cgroup.controllers").is_file(),
        ),
        ("memory_psi", Path::new("/proc/pressure/memory").is_file()),
        (
            "wsl",
            read("/proc/sys/kernel/osrelease")
                .is_some_and(|release| release.to_lowercase().contains("microsoft")),
        ),
    ]
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_bad_cpu_rows_without_discarding_valid_rows() {
        let data = cpu_counters("cpu 10 0 2 50 3 0 1 4 9 10\ncpu1 malformed\nintr 4");
        assert_eq!(data["cpu"], [70, 53]);
        assert_eq!(data.len(), 1);
    }

    #[test]
    fn does_not_calculate_rate_after_counter_reset() {
        assert_eq!(rate(9, 10, Some(1.0)), None);
        assert_eq!(rate(20, 10, Some(2.0)), Some(5.0));
    }

    #[test]
    fn strips_control_characters_and_bidi_overrides() {
        assert_eq!(clean("a\u{001b}[2J\u{202e}b\n"), "a[2Jb");
    }
}
