"""Measure the monitor processes on Linux under a shared terminal profile."""
import argparse
import codecs
import errno
import fcntl
import json
import os
import platform
import pty
import select
import signal
import statistics
import struct
import subprocess
import tempfile
import termios
import time
from pathlib import Path


WIDTH, HEIGHT = 120, 35
TICKS = os.sysconf("SC_CLK_TCK")
PAGE_SIZE = os.sysconf("SC_PAGE_SIZE")


def usage(pid):
    tail = Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()
    rss = int(Path(f"/proc/{pid}/statm").read_text().split()[1]) * PAGE_SIZE
    return (int(tail[11]) + int(tail[12])) / TICKS, rss / 1024**2


def acquire_terminal():
    os.setsid()
    fcntl.ioctl(0, termios.TIOCSCTTY, 0)


def save_frames(screen, directory, font_path="/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf"):
    from PIL import Image, ImageDraw, ImageFont

    font = ImageFont.truetype(font_path, 14)
    width, height = 9, 18
    colors = {"black": "#000000", "white": "#eeeeee", "default": "#130d18"}
    image = Image.new("RGB", (screen.columns * width, screen.lines * height), "#130d18")
    draw = ImageDraw.Draw(image)

    def color(value, fallback):
        if len(value) == 6 and all(char in "0123456789abcdef" for char in value):
            return "#" + value
        return colors.get(value, fallback)

    for y in range(screen.lines):
        for x in range(screen.columns):
            cell = screen.buffer[y][x]
            fg, bg = cell.fg, cell.bg
            if cell.reverse:
                fg, bg = bg, fg
            draw.rectangle((x * width, y * height, (x + 1) * width - 1, (y + 1) * height - 1), fill=color(bg, "#130d18"))
            foreground = color(fg, "#eeeeee")
            if len(cell.data) == 1 and "\u2800" <= cell.data <= "\u28ff":
                bits = ord(cell.data) - 0x2800
                dots = [(2, 3), (2, 7), (2, 11), (6, 3), (6, 7), (6, 11), (2, 15), (6, 15)]
                for bit, (offset_x, offset_y) in enumerate(dots):
                    if bits & (1 << bit):
                        left, top = x * width + offset_x, y * height + offset_y
                        draw.rectangle((left, top, left + 1, top + 1), fill=foreground)
            else:
                draw.text((x * width, y * height), cell.data, font=font, fill=foreground)
    if directory is not None:
        image.save(directory / "overview.png")
    return image


def measure(command, seconds, capture=None):
    if capture is not None:
        import pyte

        screen = pyte.Screen(WIDTH, HEIGHT)
        stream = pyte.Stream(screen)
        decoder = codecs.getincrementaldecoder("utf-8")(errors="replace")
    master, slave = pty.openpty()
    proc = None
    samples = []
    frames = []
    interval = 0.25
    next_frame = 3.5
    output = None
    terminal_tail = b""
    with tempfile.TemporaryDirectory() as directory:
        try:
            fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", HEIGHT, WIDTH, 0, 0))
            env = dict(os.environ, XDG_CONFIG_HOME=directory, XDG_DATA_HOME=directory, XDG_STATE_HOME=directory, TERM="xterm-256color", LC_ALL="C.UTF-8")
            start = time.monotonic()
            proc = subprocess.Popen(command, stdin=slave, stdout=slave, stderr=slave, env=env, preexec_fn=acquire_terminal)
            next_sample = start
            while time.monotonic() - start < seconds:
                if select.select([master], [], [], 0.05)[0]:
                    try:
                        data = os.read(master, 16384)
                    except OSError as error:
                        if error.errno != errno.EIO:
                            raise
                        data = b""
                    if data and output is None:
                        output = (time.monotonic() - start) * 1000
                    terminal_tail = (terminal_tail + data)[-500:]
                    if data and capture is not None:
                        stream.feed(decoder.decode(data))
                now = time.monotonic()
                if proc.poll() is not None:
                    raise RuntimeError(f"{command[0]} exited during benchmark ({proc.returncode}): {terminal_tail!r}")
                if now >= next_sample:
                    samples.append((now, *usage(proc.pid)))
                    next_sample = now + interval
                if capture is not None and now - start >= next_frame and len(frames) < 14:
                    frames.append(save_frames(screen, capture if not frames else None))
                    settings = capture / "settings.png"
                    if "Settings" in screen.display[0] and not settings.exists():
                        frames[-1].save(settings)
                    next_frame += 0.5
                    if len(frames) == 4:
                        os.write(master, b"\x1bOQ")
                    if len(frames) == 8:
                        os.write(master, b"\x1b[B" + b"\x1b[C" * 3)
                    if len(frames) == 11:
                        os.write(master, b"\x1bOR")
        finally:
            if proc and proc.poll() is None:
                proc.send_signal(signal.SIGTERM)
                try:
                    proc.wait(timeout=3)
                except subprocess.TimeoutExpired:
                    proc.kill()
                    proc.wait()
            os.close(slave)
            os.close(master)
    if capture is not None and frames:
        frames[0].save(capture / "demo.gif", save_all=True, append_images=frames[1:], duration=500, loop=0)
    cpu = [100 * (curr[1] - prev[1]) / (curr[0] - prev[0]) for prev, curr in zip(samples, samples[1:])]
    rss = [sample[2] for sample in samples]
    return {
        "first_terminal_output_ms": output,
        "duration_seconds": round(samples[-1][0] - samples[0][0], 3),
        "sample_interval_seconds": interval,
        "samples": len(samples),
        "mean_cpu_percent_one_core": 100 * (samples[-1][1] - samples[0][1]) / (samples[-1][0] - samples[0][0]),
        "max_sample_cpu_percent_one_core": max(cpu),
        "mean_rss_mib": statistics.mean(rss),
        "peak_sample_rss_mib": max(rss),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("--seconds", type=float, default=60)
    parser.add_argument("--capture", type=Path)
    args = parser.parse_args()
    if args.seconds < 3:
        parser.error("--seconds must be at least 3")
    qbpg = [str(args.binary.resolve()), "--no-mouse", "--refresh", "1000"]
    if args.capture:
        args.capture.mkdir(parents=True, exist_ok=True)
        measure(qbpg, 11, args.capture)
    results = {
        "platform": platform.platform(),
        "distribution": platform.freedesktop_os_release().get("PRETTY_NAME"),
        "terminal": f"{WIDTH}x{HEIGHT}",
        "requested_refresh_ms": 1000,
        "programs": {
            "qbpg-monitor": measure(qbpg, args.seconds),
            "btop": measure(["btop", "--update", "1000"], args.seconds),
            "htop": measure(["htop", "--delay=10"], args.seconds),
        },
    }
    print(json.dumps(results, indent=2))


if __name__ == "__main__":
    main()
