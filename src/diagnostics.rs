use std::{
    collections::BTreeMap,
    time::{Duration, Instant},
};

use crate::{collectors::Snapshot, config::Config};

pub struct Finding {
    pub kind: &'static str,
    pub target: String,
    pub value: f64,
}

#[derive(Default)]
pub struct Diagnostics {
    since: BTreeMap<(&'static str, String), Instant>,
}

impl Diagnostics {
    pub fn update(&mut self, snapshot: &Snapshot, config: &Config) -> Vec<Finding> {
        let now = Instant::now();
        let mut active = Vec::new();
        if let Some(value) = snapshot.cpu.get("cpu") {
            active.push(("cpu_alert", String::new(), *value, config.cpu_alert));
        }
        if let Some(value) = snapshot.memory_percent {
            active.push(("memory_alert", String::new(), value, config.memory_alert));
        }
        active.extend(snapshot.sensors.iter().map(|sensor| {
            (
                "temperature_alert",
                sensor.name.clone(),
                sensor.celsius,
                config.temperature_alert,
            )
        }));
        active.extend(snapshot.mounts.iter().map(|mount| {
            (
                "disk_alert",
                mount.path.clone(),
                mount.used_percent,
                config.disk_alert,
            )
        }));
        let mut since = BTreeMap::new();
        let mut findings = Vec::new();
        for (kind, target, value, limit) in active {
            if value < limit {
                continue;
            }
            let key = (kind, target.clone());
            let started = self.since.remove(&key).unwrap_or(now);
            since.insert(key, started);
            if now.duration_since(started) >= Duration::from_secs(config.alert_seconds) {
                findings.push(Finding {
                    kind,
                    target,
                    value,
                });
            }
        }
        self.since = since;
        findings
    }
}
