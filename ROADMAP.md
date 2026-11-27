# Roadmap

The current development version is 0.1.0-alpha.1. Stable 1.0 requires verified releases and broader feature coverage.

- CPU and memory: add physical topology, power, scheduler breakdown, per-interval paging and OOM correlation.
- GPU and hardware: add AMD/Intel telemetry, per-GPU history, richer identity, batteries, fans and detailed sensors.
- Processes: add user and I/O columns, process tree, file descriptors, namespaces, socket attribution and richer filters.
- Network: add per-process rates, IPv6 routes, link counters and opt-in latency checks.
- Storage: add SMART, wear, filesystem inodes, latency, RAID and LVM detail.
- Services and containers: add service details, timers with filtering, confirmed service actions and container resource metrics.
- Security and logs: add structured journal querying, auth failures, firewall/Secure Boot checks, log export and risk explanations.
- History: add time-bucketed disk/network charts, optional bounded persistent storage and alert events.
- SSH: design profiles, host-key verification through OpenSSH and reconnect handling.
- UI: finish user-defined colors, keys, units and visibility. Extend translations to generated help and host-derived labels.
- Distribution: validate on physical x86_64 and ARM64, representative distributions and WSL2. Evaluate DEB/RPM after archive verification.
- Baselines: capture sustained and loaded performance, responsiveness, startup and peak RSS under comparable settings.
- Dependencies: resolve the RustSec advisories in the Ratatui dependency tree before stable release.

A missing or inaccessible host source should remain visibly unavailable.
