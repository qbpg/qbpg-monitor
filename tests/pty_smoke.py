"""Exercise the release binary on a Linux pseudo-terminal."""
import errno
import fcntl
import json
import os
import pty
import select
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
    print("JSON, configuration, navigation, resize, quit and SIGTERM checks passed")


if __name__ == "__main__":
    main(sys.argv[1])
