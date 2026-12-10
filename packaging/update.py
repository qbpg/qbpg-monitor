"""Verified in-place updates for qbpg OS; embedded in both Rust launchers."""
import hashlib
import json
import os
import platform
import re
import shutil
import stat
import subprocess
import sys
import tarfile
import tempfile
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

REPOSITORY = "qbpg/qbpg-monitor"
API = f"https://api.github.com/repos/{REPOSITORY}/releases?per_page=100"
MAX_DOWNLOAD = 64 * 1024 * 1024


def version_key(tag):
    match = re.fullmatch(r"v?(\d+)\.(\d+)\.(\d+)(?:-(alpha|beta|rc)\.(\d+))?", tag)
    if not match:
        return None
    major, minor, patch, stage, number = match.groups()
    return (int(major), int(minor), int(patch), {"alpha": 0, "beta": 1, "rc": 2, None: 3}[stage], int(number or 0))


def request(url, limit):
    parsed = urllib.parse.urlparse(url)
    if parsed.scheme != "https" or parsed.hostname not in {"api.github.com", "github.com"}:
        raise ValueError("Unexpected download URL")
    req = urllib.request.Request(url, headers={"User-Agent": "qbpg-os-updater", "Accept": "application/vnd.github+json" if parsed.hostname == "api.github.com" else "application/octet-stream"})
    with urllib.request.urlopen(req, timeout=30) as response:
        if urllib.parse.urlparse(response.url).scheme != "https":
            raise ValueError("Insecure download redirect")
        data = response.read(limit + 1)
    if len(data) > limit:
        raise ValueError("Download exceeds size limit")
    return data


def verify(name, data, manifest):
    entries = {}
    for line in manifest.splitlines():
        fields = line.split()
        if len(fields) == 2 and re.fullmatch(r"[0-9a-fA-F]{64}", fields[0]):
            entries[fields[1].removeprefix("*").removeprefix("./")] = fields[0].lower()
    if entries.get(name) != hashlib.sha256(data).hexdigest():
        raise ValueError(f"SHA-256 verification failed: {name}")


def main(current, executable, language):
    french = language == "fr"
    def say(en, fr):
        print(fr if french else en, flush=True)

    architecture = {"x86_64": ("x86_64-unknown-linux-gnu", "amd64"), "aarch64": ("aarch64-unknown-linux-gnu", "arm64")}.get(platform.machine())
    if platform.system() != "Linux" or architecture is None:
        raise ValueError("Supported systems: GNU/Linux x86_64 and ARM64")
    target, deb_arch = architecture
    installed = Path(executable).resolve(strict=True)
    if not installed.is_file():
        raise ValueError("Installed executable is not a regular file")
    say("Checking GitHub releases...", "Recherche des versions sur GitHub...")
    releases = json.loads(request(API, 4 * 1024 * 1024))
    # Alpha users follow prereleases; stable users stay on stable releases.
    candidates = [release for release in releases if not release.get("draft") and version_key(release.get("tag_name", "")) is not None and ("-" in current or not release.get("prerelease"))]
    if not candidates:
        raise ValueError("No published release is available")
    latest = max(candidates, key=lambda release: version_key(release["tag_name"]))
    if version_key(latest["tag_name"]) <= version_key(current):
        say(f"qbpg OS {current} is up to date.", f"qbpg OS {current} est à jour.")
        return
    version = latest["tag_name"].removeprefix("v")
    assets = {asset["name"]: asset for asset in latest["assets"] if asset.get("state") == "uploaded"}
    managed = False
    if installed == Path("/usr/bin/qbpg") or installed == Path("/usr/bin/qbpg-monitor"):
        if shutil.which("dpkg-query"):
            owner = subprocess.run(["dpkg-query", "-S", str(installed)], capture_output=True, text=True, check=False)
            managed = owner.returncode == 0 and any(line.startswith(("qbpg-monitor:", f"qbpg-monitor:{deb_arch}:")) for line in owner.stdout.splitlines())
    filename = f"qbpg-monitor_{version}_{deb_arch}.deb" if managed else f"qbpg-monitor-{version}-{target}.tar.gz"
    if filename not in assets or "SHA256SUMS" not in assets:
        raise ValueError(f"Release {version} is missing {filename} or SHA256SUMS")
    expected_prefix = f"https://github.com/{REPOSITORY}/releases/download/{latest['tag_name']}/"
    for name in (filename, "SHA256SUMS"):
        if not assets[name]["browser_download_url"].startswith(expected_prefix):
            raise ValueError("Release asset belongs to an unexpected repository")
    if not managed and not os.access(installed.parent, os.W_OK):
        if os.geteuid() != 0 and sys.stdin.isatty() and shutil.which("sudo"):
            say("Administrator permission is needed to update this installation.", "Des droits administrateur sont nécessaires pour cette installation.")
            subprocess.run(["sudo", str(installed), "--update", "--lang", language], check=True)
            return
        raise PermissionError("Installation directory is not writable; run sudo qbpg update")
    manifest = request(assets["SHA256SUMS"]["browser_download_url"], 1024 * 1024).decode("utf-8")
    data = request(assets[filename]["browser_download_url"], MAX_DOWNLOAD)
    verify(filename, data, manifest)
    say(f"Verified {version} for {target}.", f"Version {version} vérifiée pour {target}.")
    with tempfile.TemporaryDirectory(prefix="qbpg-update-") as temporary:
        archive = Path(temporary) / filename
        archive.write_bytes(data)
        if managed:
            command = ["apt-get", "install", "--", str(archive)]
            if os.geteuid() != 0:
                if not sys.stdin.isatty() or not shutil.which("sudo"):
                    raise PermissionError("Run sudo qbpg update to update this Debian package")
                command.insert(0, "sudo")
            subprocess.run(command, check=True)
        else:
            # Never extract paths, links or other archive entries.
            with tarfile.open(archive, "r:gz") as packed:
                members = [member for member in packed.getmembers() if member.name in {"qbpg", "./qbpg"} and member.isfile()]
                if len(members) != 1 or members[0].size > MAX_DOWNLOAD:
                    raise ValueError("Archive must contain one regular qbpg executable")
                source = packed.extractfile(members[0])
                if source is None:
                    raise ValueError("Missing executable")
                binary = source.read(MAX_DOWNLOAD + 1)
            if not os.access(installed.parent, os.W_OK):
                raise PermissionError("Installation directory is not writable; use your package manager or sudo qbpg update")
            descriptor, staged_name = tempfile.mkstemp(prefix=".qbpg-update-", dir=installed.parent)
            staged = Path(staged_name)
            try:
                with os.fdopen(descriptor, "wb") as output:
                    output.write(binary)
                    output.flush()
                    os.fsync(output.fileno())
                staged.chmod(stat.S_IMODE(installed.stat().st_mode) & 0o777)
                checked = subprocess.run([str(staged), "--version"], capture_output=True, text=True, timeout=10, check=True)
                if checked.stdout.strip() != f"qbpg {version}":
                    raise ValueError("Downloaded executable has an unexpected version")
                os.replace(staged, installed)
            finally:
                staged.unlink(missing_ok=True)
    say(f"Updated to qbpg OS {version}. Run qbpg to open it.", f"Mise à jour vers qbpg OS {version} terminée. Lancez qbpg pour l’ouvrir.")


if __name__ == "__main__":
    try:
        main(*sys.argv[1:])
    except (OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError, tarfile.TarError) as error:
        print(f"qbpg update: {error}", file=sys.stderr)
        sys.exit(1)
