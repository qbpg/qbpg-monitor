<img src="docs/logo.svg" width="72" alt="qbpg-monitor">

# qbpg-monitor

[Français](README.fr.md) · [Roadmap](ROADMAP.md) · [Releases](https://github.com/qbpg/qbpg-monitor/releases)

[![Linux CI](https://github.com/qbpg/qbpg-monitor/actions/workflows/linux.yml/badge.svg)](https://github.com/qbpg/qbpg-monitor/actions/workflows/linux.yml)
[![Version](https://img.shields.io/badge/version-0.1.0--alpha.1-A855F7)](https://github.com/qbpg/qbpg-monitor/releases/tag/v0.1.0-alpha.1)
[![License](https://img.shields.io/badge/license-GPL--3.0-blue)](LICENSE)

qbpg-monitor is a terminal dashboard for Linux with live resource metrics, local system diagnostics, and views for services, containers, and logs. The alpha reads Linux kernel interfaces directly and invokes optional local utilities when their views are open. Standard monitoring runs as an ordinary user.

![Overview recorded from qbpg-monitor running in Alpine Linux](screenshots/overview.png)

[Terminal demo](screenshots/demo.gif) · [Test and benchmark report (French)](docs/validation.fr.md)

## Install

Build from a checkout on Linux with stable Rust, Cargo, and a C linker.

```sh
cargo install --locked --path .
qbpg-monitor
```

For a release archive, download the file for your architecture and its published `SHA256SUMS`. Verify the archive before installation.

```sh
sha256sum --ignore-missing -c SHA256SUMS
tar -xzf qbpg-monitor-VERSION-x86_64-unknown-linux-gnu.tar.gz
install -Dm755 qbpg-monitor "$HOME/.local/bin/qbpg-monitor"
```

To uninstall a Cargo installation, run `cargo uninstall qbpg-monitor`. For an archive installation, remove `~/.local/bin/qbpg-monitor`. Review the XDG directories if you also want to remove settings or manually exported history.

On Debian-based systems that satisfy the package dependencies, verify the matching `.deb` with `SHA256SUMS`, then install it with `sudo apt install ./qbpg-monitor_VERSION_ARCH.deb`. Remove it with `sudo apt remove qbpg-monitor`.

## Use

```sh
qbpg-monitor --lang fr --theme amoled
qbpg-monitor --no-mouse --no-color
qbpg-monitor --json --refresh 1000
qbpg-monitor --doctor
qbpg-monitor --config
```

Tab and Shift+Tab move between views. Use arrows to navigate, `/` to filter, Enter to inspect a row, F1 for help, and Q to exit. In Settings, use left/right to edit and S to save. Settings live under `$XDG_CONFIG_HOME/qbpg-monitor` or `~/.config/qbpg-monitor`.

The `custom` theme reads `custom_background`, `custom_accent`, and `custom_text` as `#RRGGBB` values from `config.toml`.

| View | Alpha coverage |
| --- | --- |
| Overview, CPU, Memory | Live CPU and per-core utilization, load averages, RAM and swap counters, memory PSI, CPU/RAM trends |
| Processes | PID/PPID, RSS, CPU, state, filtering, sorting, command details, confirmed Linux pidfd signals |
| Network, Storage | Per-interface traffic rates and counters, disk throughput and IOPS, filesystem usage, optional local addresses/routes/socket summaries |
| GPU, Hardware | DRM device identifiers and drivers, optional NVIDIA metrics, kernel and system identifiers, thermal zones, optional PCI/USB lists |
| Services, Containers, Security, Logs | Optional systemd, local Docker/Podman/LXC, session, listener, SSH and journal observations, subject to local access |
| History, Diagnostics | Bounded in-memory CPU/RAM history, manual CSV/JSON export, sustained threshold explanations |
| Settings | Language, theme, refresh, panel split, mouse, color and threshold settings |

History exports go to `$XDG_DATA_HOME/qbpg-monitor` or `~/.local/share/qbpg-monitor`. Logs stay on the host. A missing value may reflect driver support, permissions or an absent utility. The alpha has no automatic telemetry or remote collection.

## Comparison

qbpg-monitor emphasizes threshold explanations and views for local services and logs. btop offers a mature resource dashboard and extensive customization. The Linux benchmark harness samples each monitor in the same pseudo-terminal and records CPU/RSS and startup timing. Coverage gaps and pending verification are tracked in the roadmap.

GPL-3.0-only · qbpg
