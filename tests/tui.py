"""Exercise the actual Rust TUI and Resh PTY through an owned native terminal."""
import errno
import fcntl
import os
from pathlib import Path
import re
import select
import signal
import struct
import subprocess
import termios
import time
import unittest

ROOT = Path(__file__).resolve().parents[1]


class Tui(unittest.TestCase):
    def start(self, terminal=False):
        self.master, slave = os.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", 45, 160, 0, 0))

        def controlling_terminal():
            os.setsid()
            fcntl.ioctl(slave, termios.TIOCSCTTY, 0)

        self.process = subprocess.Popen(
            [str(ROOT / "target/debug/assembly"), "tui", *(["--terminal"] if terminal else [])],
            cwd=ROOT, stdin=slave, stdout=slave, stderr=slave,
            preexec_fn=controlling_terminal,
            env={**os.environ, "TERM": "xterm-256color"},
        )
        os.close(slave)
        self.output = b""
        self.answered_queries = 0
        self.addCleanup(self.cleanup)
        self.until(b"ASSEMBLY")

    def cleanup(self):
        os.close(self.master)
        if self.process.poll() is None:
            self.process.send_signal(signal.SIGTERM)
            try:
                self.process.wait(timeout=5)
            except subprocess.TimeoutExpired:
                self.process.kill()
                self.process.wait(timeout=5)

    def finish(self):
        deadline = time.monotonic() + 8
        while self.process.poll() is None and time.monotonic() < deadline:
            if select.select([self.master], [], [], 0.1)[0]:
                try:
                    self.record(os.read(self.master, 65536))
                except OSError as error:
                    if error.errno != errno.EIO:
                        raise
        self.assertEqual(self.process.poll(), 0)

    def record(self, chunk):
        self.output += chunk
        queries = self.output.count(b"\x1b[6n")
        if queries > self.answered_queries:
            os.write(self.master, b"\x1b[1;1R" * (queries - self.answered_queries))
            self.answered_queries = queries

    def until(self, text):
        deadline = time.monotonic() + 8
        def compact(data):
            return re.sub(rb"\s+", b"", re.sub(rb"\x1b\[[0-?]*[ -/]*[@-~]", b"", data))
        while compact(text) not in compact(self.output):
            if time.monotonic() > deadline:
                self.fail(f"Missing terminal output {text!r}: {self.output[-2000:]!r}")
            if select.select([self.master], [], [], 0.1)[0]:
                try:
                    chunk = os.read(self.master, 65536)
                except OSError as error:
                    if error.errno == errno.EIO:
                        chunk = b""
                    else:
                        raise
                if not chunk:
                    self.fail(f"Terminal exited before {text!r}: {self.output[-2000:]!r}")
                self.record(chunk)

    def send(self, data):
        self.output = b""
        self.answered_queries = 0
        os.write(self.master, data)

    def test_browse_search_and_terminal_opt_in(self):
        self.start()
        self.send(b"/getdents\r")
        self.until(b"variable-length")
        self.send(b"\t")
        self.until(b"examples/ls.asm")
        self.send(b"t")
        self.until(b"Execution is off")
        self.send(b"q")
        self.finish()

    def test_advanced_process_lesson_is_searchable_and_guided(self):
        self.start()
        self.send(b"/fork\r")
        self.until(b"execve(59)")
        self.send(b"\t")
        # A resize requests a full frame instead of matching cursor-delta bytes.
        fcntl.ioctl(self.master, termios.TIOCSWINSZ, struct.pack("HHHH", 46, 161, 0, 0))
        self.until(b"examples/xargs.asm")
        self.send(b"\t" * 5)
        fcntl.ioctl(self.master, termios.TIOCSWINSZ, struct.pack("HHHH", 47, 162, 0, 0))
        self.until(b"examples/c/xargs.c")
        self.send(b"\t")
        fcntl.ioctl(self.master, termios.TIOCSWINSZ, struct.pack("HHHH", 48, 163, 0, 0))
        self.until(b"SYSCALL MAP")
        self.send(b"q")
        self.finish()

    def test_resh_local_shell_and_return(self):
        self.start(terminal=True)
        self.send(b"t")
        self.until(b"No command is preloaded")
        self.send(b"printf 'assembly-tui-ok\\n'\r")
        self.until(b"\r\nassembly-tui-ok\r\n")
        self.send(b"\x1d")
        self.until(b"Local Resh terminal closed")
        self.send(b"q")
        self.finish()


if __name__ == "__main__":
    unittest.main(verbosity=2)
