<img src="docs/logo.svg" width="72" alt="qbpg-monitor logo">

# qbpg-monitor

[Lire en français](README.fr.md) · [Download](https://github.com/qbpg/qbpg-monitor/releases) · [Changelog](CHANGELOG.md)

[![Linux CI](https://github.com/qbpg/qbpg-monitor/actions/workflows/linux.yml/badge.svg)](https://github.com/qbpg/qbpg-monitor/actions/workflows/linux.yml)
[![Version](https://img.shields.io/badge/version-0.1.0--alpha.4-A855F7)](https://github.com/qbpg/qbpg-monitor/releases/tag/v0.1.0-alpha.4)
[![License](https://img.shields.io/badge/license-GPL--3.0-blue)](LICENSE)

qbpg-monitor is a Linux system monitor that runs in your terminal. Track resource usage live, inspect individual processes, and search the local systemd journal.

- **System metrics** cover CPU, memory, disks, network, GPU and hardware. Systemd and container integrations are optional.
- **Diagnostics** explain sustained threshold crossings. Run `qbpg-monitor --doctor` to check the local setup.
- **Interface** includes English and French, configurable refresh intervals and a compact overview with the Purple theme by default.

Available metrics depend on the Linux interfaces, permissions and utilities on your system.

![qbpg-monitor overview running in Alpine Linux](screenshots/overview.png)

[Terminal demo](screenshots/demo.gif) · [Theme settings screenshot](screenshots/settings.png)

## Install on Linux

**On Linux x86_64 or ARM64**, choose the matching archive or Debian package on the [Releases page](https://github.com/qbpg/qbpg-monitor/releases). Download `SHA256SUMS` alongside it and run `sha256sum --ignore-missing -c SHA256SUMS` in the download directory.

For an archive, this example uses the x86_64 build. On ARM64, use the archive ending in `aarch64-unknown-linux-gnu.tar.gz`.

```sh
tar -xzf qbpg-monitor-0.1.0-alpha.4-x86_64-unknown-linux-gnu.tar.gz
install -Dm755 qbpg-monitor "$HOME/.local/bin/qbpg-monitor"
"$HOME/.local/bin/qbpg-monitor"
```

For a Debian package, run `sudo apt install ./qbpg-monitor_0.1.0-alpha.4_amd64.deb` (use `arm64` on ARM64).

To build from source, install stable Rust, Cargo and a C linker, then run these commands from a checkout.

```sh
cargo install --locked --path .
qbpg-monitor
```

Uninstall with `cargo uninstall qbpg-monitor`, `sudo apt remove qbpg-monitor`, or remove `~/.local/bin/qbpg-monitor`, depending on the installation method.

## Keyboard shortcuts

| Keys | Action |
| --- | --- |
| Tab / Shift+Tab | Switch views |
| ↑ / ↓, Enter | Select a row and inspect it |
| /, Esc | Filter rows and clear the filter |
| F1, F2, F3 | Help, Settings, Logs |
| Q | Quit |

## Themes and settings

Open Settings with **F2**. Use **← / →** on Theme or Panel style to preview changes. Choose from Patrol, Purple, AMOLED, Midnight, Ocean, Ember, Graphite, Monochrome, High Contrast and Custom. Panel styles are Rounded, Square and Minimal.

To set any RGB palette, select Custom background, Custom accent or Custom text, press **Enter**, type a value such as `#31D6B0` and press **Enter** again. Editing a color activates Custom. Press **S** to save. You can also adjust the split, refresh interval, language, mouse use and thresholds.

## Command-line options

```sh
qbpg-monitor --config
qbpg-monitor --theme purple --lang en
qbpg-monitor --json --refresh 1000
qbpg-monitor --doctor
```

The TOML configuration is stored in `$XDG_CONFIG_HOME/qbpg-monitor/config.toml`, or `~/.config/qbpg-monitor/config.toml` by default.

## Systemd journal

Open Logs with **F3**. Press **L** to cycle between all levels, warnings and errors, and errors only. Use **/** to search by text, time, or unit name, **P** to pause or resume the feed, and **E** to export the filtered entries to a local text file. Logs require access to the systemd journal. Exports are created in `$XDG_DATA_HOME/qbpg-monitor` or `~/.local/share/qbpg-monitor`.

[Validation report for alpha.1 (French)](docs/validation.fr.md) · [Roadmap](ROADMAP.md) · [Security](SECURITY.md) · [Contributing](CONTRIBUTING.md)
