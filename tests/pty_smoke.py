"""Exercise the release binary on a Linux pseudo-terminal."""
import errno
import fcntl
import json
import os
import pty
import select
import shlex
import signal
import struct
import subprocess
import sys
import tempfile
import termios
import time
from pathlib import Path


def wait_for(master, proc, expected, timeout=8):
    data = b""
    deadline = time.monotonic() + timeout
    while expected not in data and time.monotonic() < deadline:
        if select.select([master], [], [], 0.1)[0]:
            try:
                data += os.read(master, 16384)
            except OSError as error:
                if error.errno != errno.EIO:
                    raise
                break
        if proc.poll() is not None and not data:
            break
    assert expected in data, (expected, data[-400:])


def run_terminal(binary, env, action):
    master, slave = pty.openpty()
    proc = None
    try:
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", 28, 110, 0, 0))
        initial = termios.tcgetattr(slave)
        proc = subprocess.Popen(
            [binary, "--lang", "fr", "--no-mouse", "--no-color"],
            stdin=slave, stdout=slave, stderr=slave, env=env,
        )
        wait_for(master, proc, b"qbpg-monitor")
        os.write(master, b"\t")
        # A TUI may update individual cells rather than redraw the whole label.
        wait_for(master, proc, "Processeur".encode())
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", 12, 45, 0, 0))
        proc.send_signal(signal.SIGWINCH)
        wait_for(master, proc, b"qbpg-monitor")
        if action == "signal":
            proc.send_signal(signal.SIGTERM)
        else:
            os.write(master, b"q")
        assert proc.wait(timeout=8) == 0
        assert termios.tcgetattr(slave) == initial, "terminal attributes were not restored"
    finally:
        if proc and proc.poll() is None:
            proc.kill()
            proc.wait()
        os.close(slave)
        os.close(master)


def main(binary):
    binary = str(Path(binary).resolve())
    with tempfile.TemporaryDirectory() as temporary:
        env = dict(os.environ, XDG_CONFIG_HOME=temporary, XDG_DATA_HOME=temporary, TERM="xterm-256color")
        sample = json.loads(subprocess.check_output([binary, "--json", "--refresh", "250"], env=env))
        assert sample["timestamp"] > 0
        assert 0 <= sample["cpu"]["cpu"] <= 100
        assert sample["memory_kib"]["MemTotal"] > 0
        assert json.loads(subprocess.check_output([binary, "--doctor"], env=env))["procfs"]
        config = Path(subprocess.check_output([binary, "--config"], env=env, text=True).strip())
        config.parent.mkdir()
        config.write_text("refresh = -1\n")
        invalid = subprocess.run([binary, "--doctor"], env=env, capture_output=True)
        assert invalid.returncode != 0
        subprocess.run([binary, "--reset-config"], env=env, check=True)
        assert not config.exists()
        for action in ("quit", "signal"):
            run_terminal(binary, env, action)
        exercise_settings_and_logs(binary, env, Path(temporary), config)
    print("JSON, configuration, navigation, resize, quit, SIGTERM, theme editor and journal export checks passed")


def exercise_settings_and_logs(binary, env, temporary, config):
    journal = temporary / "journalctl"
    records = [
        json.dumps({"PRIORITY": "3", "SYSLOG_IDENTIFIER": "pty", "MESSAGE": "fixture-error"}),
        json.dumps({"PRIORITY": "6", "SYSLOG_IDENTIFIER": "pty", "MESSAGE": "fixture-info"}),
    ]
    arguments = " ".join(shlex.quote(record) for record in records)
    journal.write_text(f"#!/bin/sh\nprintf '%s\\n' {arguments}\n")
    journal.chmod(0o700)
    env = dict(env, PATH=f"{temporary}:{env['PATH']}")
    master, slave = pty.openpty()
    proc = None
    try:
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", 30, 110, 0, 0))
        proc = subprocess.Popen(
            [binary, "--no-mouse", "--no-color"],
            stdin=slave, stdout=slave, stderr=slave, env=env,
        )
        wait_for(master, proc, b"qbpg-monitor")
        os.write(master, b"\x1bOQ" + b"\x1b[B" * 14 + b"\r#31D6B0\rs")
        deadline = time.monotonic() + 8
        while not config.exists() and time.monotonic() < deadline:
            if select.select([master], [], [], 0.1)[0]:
                os.read(master, 16384)
        assert '#31D6B0' in config.read_text()
        os.write(master, b"\x1bOR")
        wait_for(master, proc, b"fixture-error")
        os.write(master, b"le\rq")
        assert proc.wait(timeout=8) == 0
        export, = config.parent.glob("journal-*.txt")
        contents = export.read_text()
        assert "fixture-error" in contents
        assert "fixture-info" not in contents
        assert export.stat().st_mode & 0o777 == 0o600
    finally:
        if proc and proc.poll() is None:
            proc.kill()
            proc.wait()
        os.close(slave)
        os.close(master)


if __name__ == "__main__":
    main(sys.argv[1])
