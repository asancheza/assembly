"""Functional checks of the real Linux ELF binaries, never mock outputs."""
import os
from pathlib import Path
import signal
import subprocess
import tempfile
import time
import unittest

ROOT = Path(__file__).resolve().parents[1]
BUILD = ROOT / "build"


class Commands(unittest.TestCase):
    def setUp(self):
        self.lab = tempfile.TemporaryDirectory(prefix="assembly-tests-")
        self.addCleanup(self.lab.cleanup)
        self.cwd = Path(self.lab.name)

    def run_command(self, command, *args, data=b"", status=0, **kwargs):
        result = subprocess.run(
            [str(BUILD / command), *map(str, args)],
            input=data, capture_output=True, cwd=self.cwd, timeout=5, **kwargs
        )
        self.assertEqual(result.returncode, status, (command, result.stderr))
        if status:
            if command not in ("false", "grep", "printenv") or result.stderr:
                self.assertIn(b"assembly:", result.stderr)
        else:
            self.assertEqual(result.stderr, b"")
        return result.stdout

    def test_echo_arguments_are_bytes_not_shell_syntax(self):
        self.assertEqual(self.run_command("echo"), b"\n")
        self.assertEqual(self.run_command("echo", "hello", "low level", "", "-n"), b"hello low level  -n\n")
        self.assertEqual(self.run_command("echo", "caf\u00e9"), "caf\u00e9\n".encode())

    def test_exit_and_ansi(self):
        self.assertEqual(self.run_command("true", "ignored"), b"")
        self.assertEqual(self.run_command("false", status=1), b"")
        self.assertEqual(self.run_command("clear"), b"\x1b[2J\x1b[H")

    def test_cat_streams_large_binary_input_and_one_file(self):
        data = bytes(range(256)) * 300
        self.assertEqual(self.run_command("cat", data=data), data)
        (self.cwd / "bytes").write_bytes(data)
        self.assertEqual(self.run_command("cat", "bytes"), data)
        self.assertEqual(self.run_command("cat"), b"")
        self.run_command("cat", "absent", status=1)
        self.run_command("cat", "one", "two", status=2)
        with open("/dev/full", "wb") as full:
            result = subprocess.run([str(BUILD / "cat")], input=b"x", stdout=full, stderr=subprocess.PIPE, timeout=5)
        self.assertEqual(result.returncode, 1)
        self.assertIn(b"assembly:", result.stderr)

    def test_pwd_and_directory_batches(self):
        self.assertEqual(self.run_command("pwd"), os.fsencode(self.cwd.resolve()) + b"\n")
        names = {f"entry-{i:04d}" for i in range(600)}
        for name in names | {".hidden"}:
            (self.cwd / name).touch()
        self.assertEqual(set(self.run_command("ls").decode().splitlines()), names)
        self.assertEqual(set(self.run_command("ls", self.cwd).decode().splitlines()), names)
        self.run_command("ls", "absent", status=1)
        self.run_command("ls", "entry-0000", status=1)

    def test_head_tail_line_boundaries_and_limits(self):
        for data in [b"", b"\n", b"a", b"a\n", b"\n" * 25,
                     b"".join(f"{i}\n".encode() for i in range(30)),
                     b"".join(f"{i}\n".encode() for i in range(30)) + b"last"]:
            lines = data.splitlines(keepends=True)
            self.assertEqual(self.run_command("head", data=data), b"".join(lines[:10]))
            self.assertEqual(self.run_command("tail", data=data), b"".join(lines[-10:]))
        self.assertEqual(self.run_command("tail", data=b"x" * 65536), b"x" * 65536)
        self.run_command("tail", data=b"x" * 65537, status=2)

    def test_wc_counts_bytes_and_uses_multi_digit_decimal(self):
        for data in [b"", b"\0", "h\u00e9llo\n".encode(), b"x" * 90001]:
            self.assertEqual(self.run_command("wc", data=data), f"{len(data)}\n".encode())

    def test_grep_literal_empty_pattern_final_line_and_boundary(self):
        data = b"hello\nother\nsay hello again\nlast hello"
        self.assertEqual(self.run_command("grep", "hello", data=data), b"hello\nsay hello again\nlast hello")
        self.assertEqual(self.run_command("grep", "", data=data), data)
        self.assertEqual(self.run_command("grep", "", data=b"", status=1), b"")
        self.assertEqual(self.run_command("grep", "absent", data=data, status=1), b"")
        self.assertEqual(self.run_command("grep", ".", data=b"a.b\nabc\n"), b"a.b\n")
        self.assertEqual(self.run_command("grep", "end", data=b"x" * 8188 + b"end\n"), b"x" * 8188 + b"end\n")
        self.assertEqual(self.run_command("grep", "x", data=b"x" * 8192), b"x" * 8192)
        self.run_command("grep", "x", data=b"x" * 8192 + b"\n", status=2)
        self.assertEqual(self.run_command("grep", "\n", data=b"\n", status=1), b"")
        self.assertEqual(self.run_command("grep", "b", data=b"a\0b\n"), b"a\0b\n")

    def test_yes_stops_when_pipe_reader_exits(self):
        for args, expected in [([], b"y\n" * 10), (["hello"], b"hello\n" * 10), ([""], b"\n" * 10)]:
            producer = subprocess.Popen([str(BUILD / "yes"), *args], stdout=subprocess.PIPE, stderr=subprocess.PIPE)
            try:
                output = subprocess.run([str(BUILD / "head")], stdin=producer.stdout, capture_output=True, timeout=5, check=True).stdout
                producer.stdout.close()
                self.assertEqual(output, expected)
                self.assertIn(producer.wait(timeout=5), (-signal.SIGPIPE, 1))
            finally:
                if producer.poll() is None:
                    producer.kill()
                    producer.wait()
                producer.stdout.close()
                producer.stderr.close()

    def test_environment_and_system_metadata(self):
        self.assertEqual(self.run_command("env", env={"LESSON": "assembly"}), b"LESSON=assembly\n")
        self.assertEqual(self.run_command("env", env={}), b"")
        self.assertEqual(self.run_command("uname"), b"Linux\n")
        self.assertEqual(self.run_command("hostname"), os.uname().nodename.encode() + b"\n")
        self.assertEqual(self.run_command("id"), f"{os.getuid()}\n".encode())

    def test_sleep_parsing_and_wait(self):
        self.run_command("sleep", "0")
        start = time.monotonic()
        self.run_command("sleep", "1")
        self.assertGreaterEqual(time.monotonic() - start, 0.9)
        for argument in ["", "-1", "1.5", "1s", "86401", "999999999999999999999999999999"]:
            self.run_command("sleep", argument, status=2)

    def test_filesystem_operations_stay_in_disposable_lab(self):
        self.run_command("touch", "note")
        note = self.cwd / "note"
        self.assertEqual(note.read_bytes(), b"")
        note.write_bytes(b"preserve me")
        self.run_command("touch", "note")
        self.assertEqual(note.read_bytes(), b"preserve me")
        self.run_command("mkdir", "directory")
        self.run_command("mkdir", "directory", status=1)
        self.run_command("rmdir", "directory")
        self.assertFalse((self.cwd / "directory").exists())
        self.run_command("rm", "note")
        self.assertFalse(note.exists())
        self.run_command("rm", "note", status=1)
        self.run_command("mkdir", "nonempty")
        (self.cwd / "nonempty/child").touch()
        self.run_command("rmdir", "nonempty", status=1)
        self.run_command("rm", "nonempty", status=1)
        note.write_text("target")
        (self.cwd / "link").symlink_to(note)
        self.run_command("rm", "link")
        self.assertEqual(note.read_text(), "target")

    def test_copy_rename_and_tee_preserve_their_contracts(self):
        source = self.cwd / "source"
        data = bytes(range(256)) * 100
        source.write_bytes(data)
        self.run_command("cp", "source", "copy")
        self.assertEqual((self.cwd / "copy").read_bytes(), data)
        self.run_command("cp", "source", "copy", status=1)
        self.run_command("cp", "source", "source", status=1)
        self.assertEqual(source.read_bytes(), data)
        self.run_command("mv", "copy", "moved")
        self.assertFalse((self.cwd / "copy").exists())
        self.assertEqual((self.cwd / "moved").read_bytes(), data)
        self.run_command("mv", "source", "moved")
        self.assertFalse(source.exists())
        self.assertEqual((self.cwd / "moved").read_bytes(), data)
        self.assertEqual(self.run_command("tee", "new", data=data), data)
        self.assertEqual((self.cwd / "new").read_bytes(), data)
        self.run_command("tee", "new", data=b"overwrite?", status=1)
        self.assertEqual((self.cwd / "new").read_bytes(), data)
        self.run_command("cp", "missing", "copy", status=1)
        self.run_command("mv", "missing", "copy", status=1)

    def test_invalid_arity_is_explicit(self):
        for command in ["pwd", "head", "tail", "wc", "clear", "env", "uname", "hostname", "id"]:
            self.run_command(command, "unexpected", status=2)
        for command in ["grep", "sleep", "touch", "mkdir", "rmdir", "rm", "cp", "mv", "tee"]:
            self.run_command(command, status=2)

    def test_environment_lookup_and_kernel_fields(self):
        env = {"LESSON_EXTRA": "not-a-match", "LESSON": "assembly", "EMPTY": ""}
        self.assertEqual(self.run_command("printenv", "LESSON", env=env), b"assembly\n")
        self.assertEqual(self.run_command("printenv", "EMPTY", env=env), b"\n")
        self.assertEqual(self.run_command("printenv", "MISSING", env=env, status=1), b"")
        self.run_command("printenv", "", status=2)
        self.assertEqual(self.run_command("arch"), os.uname().machine.encode() + b"\n")
        before = int(time.time())
        timestamp = int(self.run_command("date"))
        self.assertTrue(before <= timestamp <= int(time.time()))
        uptime = int(self.run_command("uptime"))
        kernel_uptime = float(Path("/proc/uptime").read_text().split()[0])
        self.assertLessEqual(abs(uptime - kernel_uptime), 2)

    def test_metadata_hardlinks_and_permissions(self):
        note = self.cwd / "note"
        note.write_bytes(b"hello")
        self.assertEqual(self.run_command("stat", "note"), b"5\n")
        self.run_command("link", "note", "hard")
        self.assertEqual(note.stat().st_ino, (self.cwd / "hard").stat().st_ino)
        self.run_command("link", "note", "hard", status=1)
        (self.cwd / "soft").symlink_to("note")
        self.assertEqual(self.run_command("readlink", "soft"), b"note\n")
        self.assertEqual(self.run_command("stat", "soft"), b"5\n")
        self.run_command("readlink", "note", status=1)
        self.run_command("chmod", "640", "note")
        self.assertEqual(note.stat().st_mode & 0o777, 0o640)
        self.assertEqual((self.cwd / "hard").stat().st_mode & 0o777, 0o640)
        for mode in ["", "7777", "888", "-1", "u+x", "60"]:
            self.run_command("chmod", mode, "note", status=2)
        self.run_command("stat", "missing", status=1)
        self.run_command("chmod", "600", "missing", status=1)

    def test_stream_transformers_preserve_boundaries(self):
        for data in [b"", b"\n", b"a\nlast", b"one\n\nthree\n", b"x" * 8192]:
            expected = b"".join(line[:-1][::-1] + b"\n" if line.endswith(b"\n") else line[::-1]
                                for line in data.splitlines(keepends=True))
            self.assertEqual(self.run_command("rev", data=data), expected)
        self.run_command("rev", data=b"x" * 8193, status=2)
        data = (b"aZ\x00z!\xff\n" * 1000)
        self.assertEqual(self.run_command("tr", data=data), data.upper())
        self.assertEqual(self.run_command("cut", data=b"a\tb\tc\nplain\n\tblank\nlast\ttail"), b"a\nplain\n\nlast")
        for data in [b"", b"a\tb\n", b"\t\t", b"12345678\tx\nz\t", b"x" * 9000 + b"\t"]:
            self.assertEqual(self.run_command("expand", data=data), data.expandtabs(8))
        for length in [0, 1, 39, 40, 41, 80, 81]:
            data = b"x" * length
            expected = b"\n".join(data[i:i + 40] for i in range(0, length, 40))
            self.assertEqual(self.run_command("fold", data=data), expected)
            self.assertEqual(self.run_command("fold", data=data + b"\n"), expected + b"\n")

    def test_path_slices_and_sequence_limits(self):
        for value, base, parent in [
                ("", "", "."), ("/", "/", "/"), ("////", "/", "/"),
                ("note", "note", "."), ("a/b", "b", "a"), ("a//b///", "b", "a"),
                ("/usr/local/bin/", "bin", "/usr/local"), ("//a", "a", "/")]:
            self.assertEqual(self.run_command("basename", value), base.encode() + b"\n")
            self.assertEqual(self.run_command("dirname", value), parent.encode() + b"\n")
        for n in [0, 1, 3, 1000]:
            self.assertEqual(self.run_command("seq", str(n)), b"".join(f"{i}\n".encode() for i in range(1, n + 1)))
        for value in ["", "1001", "-1", "1.5", "999999999999999999999"]:
            self.run_command("seq", value, status=2)
        for command in ["printenv", "readlink", "link", "chmod", "stat", "basename", "dirname", "seq"]:
            self.run_command(command, status=2)
        for command in ["arch", "date", "uptime", "rev", "tr", "cut", "expand", "fold"]:
            self.run_command(command, "unexpected", status=2)


if __name__ == "__main__":
    unittest.main(verbosity=2)
