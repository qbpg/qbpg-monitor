"""Check the public qbpg launch flow using a real Linux pseudo-terminal."""
import fcntl
import os
import pty
import signal
import struct
import subprocess
import sys
import tempfile
import termios
import time
from pathlib import Path
from pty_smoke import wait_for


def launch(binary, env, keys, label, automatic=False):
    master, slave = pty.openpty()
    process = None
    try:
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", 30, 120, 0, 0))
        initial = termios.tcgetattr(slave)
        started = time.monotonic()
        process = subprocess.Popen([binary, "--no-color", "--no-mouse"], stdin=slave, stdout=slave, stderr=slave, env=env)
        wait_for(master, process, b"Language:")
        if keys:
            os.write(master, keys)
        wait_for(master, process, label, timeout=9)
        if automatic:
            assert 4.5 <= time.monotonic() - started <= 9
        os.write(master, b"\x1bOS")  # F4: configure dashboard panels.
        wait_for(master, process, b"[x]")
        os.write(master, b" \x1b[Bs")
        deadline = time.monotonic() + 3
        config = Path(env["XDG_CONFIG_HOME"]) / "qbpg-monitor/config.toml"
        while not config.exists() and time.monotonic() < deadline:
            time.sleep(0.05)
        assert config.exists()
        assert 'dashboard_panels' in config.read_text()
        process.send_signal(signal.SIGTERM)
        assert process.wait(timeout=5) == 0
        assert termios.tcgetattr(slave) == initial
    finally:
        if process and process.poll() is None:
            process.kill()
            process.wait()
        os.close(slave)
        os.close(master)


binary = str(Path(sys.argv[1]).resolve())
with tempfile.TemporaryDirectory() as directory:
    env = dict(os.environ, XDG_CONFIG_HOME=directory, XDG_DATA_HOME=directory, TERM="xterm-256color")
    launch(binary, env, b"", b"Overview", automatic=True)
    launch(binary, env, b"\x1b[B\r", "Vue".encode())
    launch(binary, env, b"\x1b[B", "Vue".encode(), automatic=True)
    launch(binary, env, b"\r", b"Overview")
print("Language selection, five-second countdown, panel selection and terminal restoration passed")
