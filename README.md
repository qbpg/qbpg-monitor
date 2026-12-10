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

The current release is [**0.1.0-alpha.4**](https://github.com/qbpg/qbpg-monitor/releases/tag/v0.1.0-alpha.4), a prerelease. Choose your distribution and processor architecture below. Each download link points directly to a published release file.

| Distribution | Format | x86_64 / amd64 | ARM64 / aarch64 |
| --- | --- | --- | --- |
| <img src="https://cdn.simpleicons.org/cachyos/00BFA5" width="20" height="20" alt=""> CachyOS | `.tar.gz` | [Download](https://github.com/qbpg/qbpg-monitor/releases/download/v0.1.0-alpha.4/qbpg-monitor-0.1.0-alpha.4-x86_64-unknown-linux-gnu.tar.gz) | [Download](https://github.com/qbpg/qbpg-monitor/releases/download/v0.1.0-alpha.4/qbpg-monitor-0.1.0-alpha.4-aarch64-unknown-linux-gnu.tar.gz) |
| <img src="https://cdn.simpleicons.org/archlinux/1793D1" width="20" height="20" alt=""> Arch Linux | `.tar.gz` | [Download](https://github.com/qbpg/qbpg-monitor/releases/download/v0.1.0-alpha.4/qbpg-monitor-0.1.0-alpha.4-x86_64-unknown-linux-gnu.tar.gz) | [Download](https://github.com/qbpg/qbpg-monitor/releases/download/v0.1.0-alpha.4/qbpg-monitor-0.1.0-alpha.4-aarch64-unknown-linux-gnu.tar.gz) |
| <img src="https://cdn.simpleicons.org/ubuntu/E95420" width="20" height="20" alt=""> Ubuntu | `.deb` | [Download](https://github.com/qbpg/qbpg-monitor/releases/download/v0.1.0-alpha.4/qbpg-monitor_0.1.0-alpha.4_amd64.deb) | [Download](https://github.com/qbpg/qbpg-monitor/releases/download/v0.1.0-alpha.4/qbpg-monitor_0.1.0-alpha.4_arm64.deb) |
| <img src="https://cdn.simpleicons.org/debian/A81D33" width="20" height="20" alt=""> Debian | `.deb` | [Download](https://github.com/qbpg/qbpg-monitor/releases/download/v0.1.0-alpha.4/qbpg-monitor_0.1.0-alpha.4_amd64.deb) | [Download](https://github.com/qbpg/qbpg-monitor/releases/download/v0.1.0-alpha.4/qbpg-monitor_0.1.0-alpha.4_arm64.deb) |
| <img src="https://cdn.simpleicons.org/linuxmint/87CF3E" width="20" height="20" alt=""> Linux Mint / <img src="https://cdn.simpleicons.org/popos/48B9C7" width="20" height="20" alt=""> Pop!_OS | `.deb` | [Download](https://github.com/qbpg/qbpg-monitor/releases/download/v0.1.0-alpha.4/qbpg-monitor_0.1.0-alpha.4_amd64.deb) | [Download](https://github.com/qbpg/qbpg-monitor/releases/download/v0.1.0-alpha.4/qbpg-monitor_0.1.0-alpha.4_arm64.deb) |
| <img src="https://cdn.simpleicons.org/manjaro/35BF5C" width="20" height="20" alt=""> Manjaro / <img src="https://cdn.simpleicons.org/endeavouros/7F7FFF" width="20" height="20" alt=""> EndeavourOS | `.tar.gz` | [Download](https://github.com/qbpg/qbpg-monitor/releases/download/v0.1.0-alpha.4/qbpg-monitor-0.1.0-alpha.4-x86_64-unknown-linux-gnu.tar.gz) | [Download](https://github.com/qbpg/qbpg-monitor/releases/download/v0.1.0-alpha.4/qbpg-monitor-0.1.0-alpha.4-aarch64-unknown-linux-gnu.tar.gz) |
| <img src="https://cdn.simpleicons.org/fedora/51A2DA" width="20" height="20" alt=""> Fedora / <img src="https://cdn.simpleicons.org/opensuse/73BA25" width="20" height="20" alt=""> openSUSE | `.tar.gz` | [Download](https://github.com/qbpg/qbpg-monitor/releases/download/v0.1.0-alpha.4/qbpg-monitor-0.1.0-alpha.4-x86_64-unknown-linux-gnu.tar.gz) | [Download](https://github.com/qbpg/qbpg-monitor/releases/download/v0.1.0-alpha.4/qbpg-monitor-0.1.0-alpha.4-aarch64-unknown-linux-gnu.tar.gz) |

The ARM64 column identifies the available build; it does not mean every listed distribution offers an ARM64 edition. Check your architecture with `uname -m`: `x86_64` means an Intel/AMD 64-bit PC, and `aarch64` means ARM64.

These GNU/Linux builds use glibc and are built on Ubuntu 24.04. The table recommends a package format; it is not a list of tested distributions. Older glibc versions may be incompatible. If you see a `GLIBC_… not found` error, build from source on your system. The published archives do not target Alpine Linux (musl), Windows or macOS.

### Verify your download

Download [SHA256SUMS](https://github.com/qbpg/qbpg-monitor/releases/download/v0.1.0-alpha.4/SHA256SUMS) into the same directory as your chosen file, then run:

```sh
sha256sum --ignore-missing -c SHA256SUMS
```

Check that your downloaded file is listed with `OK` before installing it.

### CachyOS, Arch Linux and other archive installations

Download the `.tar.gz` file for your architecture. This example uses x86_64; replace the filename with the ARM64 archive name when needed.

```sh
tar -xzf qbpg-monitor-0.1.0-alpha.4-x86_64-unknown-linux-gnu.tar.gz
install -Dm755 qbpg-monitor "$HOME/.local/bin/qbpg-monitor"
"$HOME/.local/bin/qbpg-monitor"
```

If `qbpg-monitor` is not found when launched by name, add `~/.local/bin` to your shell's `PATH`, or use the full path above. This installation does not require `sudo`.

### Ubuntu, Debian and Debian-based distributions

Download the `.deb` file for your architecture, then install it from your download directory:

```sh
sudo apt install ./qbpg-monitor_0.1.0-alpha.4_amd64.deb
qbpg-monitor
```

On ARM64, use `qbpg-monitor_0.1.0-alpha.4_arm64.deb`. APT checks the package's declared dependencies before installation.

### Build from source

Install stable Rust, Cargo and a C linker. From a checkout of this repository, run:

```sh
cargo install --locked --path .
qbpg-monitor
```

### Uninstall

- Archive: remove `~/.local/bin/qbpg-monitor`.
- Debian package: run `sudo apt remove qbpg-monitor`.
- Cargo: run `cargo uninstall qbpg-monitor`.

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
