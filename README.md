# assembly

**From command to kernel.** A web workspace and Rust TUI for learning Linux
x86-64 assembly by implementing 50 familiar commands. All lesson content,
walkthroughs, limitations and exercises are in English.

Real NASM source. Direct Linux syscalls. No libc. These are deliberately small
teaching programs, **not replacements for GNU utilities**.

## Browse the catalog

Requires Rust 1.88+ on Linux or macOS; the lockfile may impose a newer compiler
through dependencies (use a current stable Rust). Windows is not supported.

```sh
cargo run --locked -- web
# Open http://127.0.0.1:3818

cargo run --locked -- tui
```

**[Open the home](https://asancheza.github.io/assembly/)**
or **[browse the hosted catalog](https://asancheza.github.io/assembly/catalog/)**.
GitHub Pages is read-only: it does not run assembly or expose a terminal.

The web UI includes search by command, concept or syscall; category filters;
small source fragments with individual explanations and original line numbers;
the complete source in a separate tab; syntax-highlighted, compilable C
equivalents and their shared helpers; a syscall map with register arguments,
results and error paths;
the shared assembly runtime; build/run recipes;
foundations; and locally saved exploration marks. Expected output is **authored
teaching material**, not fabricated live execution.

The home and web catalog share the Linear dark/light palette used by
Kube Commander, with neutral surfaces, violet accents and locally served Inter.
The theme switcher remembers your choice across the home and hosted catalog.
Inter is bundled under the SIL Open Font License in `web/Inter-LICENSE.txt`.

The TUI reads the exact same embedded lessons and source:

| Key | Action |
|---|---|
| `j` / `k`, arrows | Select a command |
| `/` | Search; Enter or Escape leaves search editing |
| Tab / Shift-Tab, left / right | Lesson, Steps, Source, Runtime, Run, Foundations, C equivalent, Syscalls |
| Page Up / Page Down, Home | Scroll content / return to top |
| `t` | Open local Resh PTY, only if launched with `--terminal` |
| `q`, Escape, Ctrl-C | Quit catalog |
| Ctrl-`]` in the local PTY | Close PTY and return to catalog |

Source is not wrapped in the TUI; use a wide terminal. The TUI terminal is a
local passthrough to your existing terminal emulator, with common text, control,
navigation and Alt keys. It is not a full keyboard-protocol emulator.

Run from the checkout root, or pass `--workspace /absolute/path/to/assembly`.
The workspace fixes the terminal's starting directory and Resh asset location.
Web assets and lesson data are embedded in the binary; the server does not
expose arbitrary checkout files. It binds **only to 127.0.0.1**.

## Execute examples on Linux x86-64

Browser/TUI availability is separate from the examples' execution platform.
macOS cannot execute these Linux ELF binaries or use their syscall ABI directly.

On Debian/Ubuntu **Linux x86-64**:

```sh
sudo apt-get update
sudo apt-get install nasm binutils make python3 strace gdb
make
./build/echo hello 'low level'
./build/cat samples/message.txt
./build/grep hello < samples/message.txt
make test
```

To see every build step for one program:

```sh
mkdir -p build
nasm -f elf64 -I examples/ examples/echo.asm -o build/echo.o
ld -z noexecstack -o build/echo build/echo.o
./build/echo hello
```

`common.inc` is required: lesson files are not independent of the shared entry
point and I/O helpers. No C compiler or Rust is needed for the assembly examples.
`make` builds all commands; some run recipes also invoke a second learning binary.

### macOS / Apple Silicon / ARM hosts

Use an x86-64 Linux VM, or Docker with amd64 emulation enabled:

```sh
docker build --platform linux/amd64 -t assembly-lab:local .
docker run --rm -it --platform linux/amd64 \
  --network none --cap-drop ALL --security-opt no-new-privileges \
  assembly-lab:local
# In the Linux shell:
./build/echo hello
./build/ls samples
make test
exit
```

The image builds and tests all 50 examples as a non-root learner. No host
directory, credentials or Docker socket is mounted. Each run has a disposable
writable filesystem. Building requires network access to Debian package mirrors;
running the lab does not. This is a learning environment, not a guarantee of
containment for hostile code. Debugger/strace behavior may be restricted by
container policy or emulation; a native Linux VM is best for instruction stepping.
Rebuild the image after changing assembly source.

### Compare the same command in C

Every lesson has a **C equivalent** tab and a **Syscall map** tab in the web
catalog, with the same content available in the TUI. Read the English logic
walkthrough, compare the code, then inspect each syscall's number, argument
registers, result and error handling. The map is a set of relevant calls,
not an execution order or a complete `strace`.

The 50 compilable references live in `examples/c/`, with shared checked I/O and
conversion helpers in `common.h`. In the Linux x86-64 Docker lab above, or on
Debian/Ubuntu with `gcc` and `libc6-dev` installed:

```sh
make c
./build/c/echo hello 'low level'
./build/c/grep hello < samples/message.txt
make test-c
```

`make` still builds only assembly and does not require C. `make c` builds C into
`build/c/`; `make test-c` exercises the C commands with the same functional suite
used for assembly. Both suites run when building the Docker image.

The C versions use libc's `syscall(SYS_name, ...)` wrapper, not `printf`, `fopen`
or a system utility. The wrapper converts negative kernel errors into `-1` plus
`errno`; assembly checks negative `rax` directly. `strlen`, `memcpy` and `memcmp`
are user-space operations, not syscalls. C has libc startup and return-from-main
handling (typically `exit_group`), so full traces and generated ELF layouts are
not identical to the no-libc assembly versions. Input limits, exit conventions
and filesystem side effects remain the same. Read the same warnings before
running either version; neither is a sandbox.

## Optional Resh integration

The Rust host uses `resh-core` and `resh-web` pinned to the same immutable Resh
commit in `Cargo.toml`. The browser assets are built from **that exact revision**,
not copied from an unrelated checkout or downloaded from a CDN. Resh itself is
not modified. Requires Git, Node.js 22+ and npm for this one-time asset build.

```sh
node scripts/build-resh.mjs
export RESH_BEARER_TOKEN="$(cargo run --quiet --locked -- token)"
cargo run --locked -- web --terminal
```

Use the **same credential** from `RESH_BEARER_TOKEN` in the browser's masked input.
Transfer it through a private local channel, never a URL, screenshot, chat or
tracked file. For example, on macOS, `printf '%s' "$RESH_BEARER_TOKEN" | pbcopy`
copies it to the clipboard; clear the clipboard after pasting. On Linux use your
trusted clipboard manager or inspect it only in your private native terminal.
The host never prints or serves the credential, and the browser holds it only in
memory. It is not stored with exploration progress. Unset the environment
variable when finished.

1. Open **Local terminal** and load Resh with your credential. This loads only
   the local renderer/WASM, not a shell.
2. Click **Start local terminal** inside Resh to create a PTY.
3. **Prepare in Resh** only fills a review input. It never sends keystrokes.
4. Review the current terminal state and command, then explicitly choose
   **Send + Enter (executes)**. Typing in the terminal is also real shell input.
5. Close the terminal via Resh when finished. Hiding the panel does not close it.
   Ctrl-C in the server terminal shuts down the PTYs and server.

If authentication fails, close/dispose the widget by reloading the page and load
it with the correct credential. Reloading closes that page's terminal connection.

The shell is fixed at startup to `/bin/sh -i` in the selected workspace. There
is no endpoint to override the shell, cwd or identity. Resh enforces exact
Host/Origin checks, authenticated one-use tickets, owner limits, bounded queues,
idle timeouts, lifetime limits and shutdown cleanup. Use the printed numeric
`http://127.0.0.1:PORT` origin, not `localhost` or a proxy alias.

For TUI integration, no web assets or bearer credential are needed: local
interactive access plus explicit startup opt-in is the boundary.

```sh
cargo run --locked -- tui --terminal
# Press t to open a Resh-owned local PTY; Ctrl-] returns to the catalog.
```

**A PTY is not a sandbox, Linux emulator or privilege boundary.** Both interfaces
run the local shell with your current permissions and inherited environment.
On macOS, manually enter the Docker command above inside Resh for a Linux lab.
Prepared host commands do not automatically enter a container. Do not expose
this server over a network, run it as root, or give it untrusted workloads.
No transcripts, keystrokes or credentials are recorded by this application.

## The collection

Every lesson has a syscall map, conceptual explanation, guided code fragments, actual
source, compilation/run instructions, expected behavior, explicit limits and
an extension exercise.

| Command | Teaching focus | Deliberate scope |
|---|---|---|
| `echo` | argv, NUL strings, write | Literal arguments, no flags/escapes |
| `true`, `false` | Process exit statuses | Return 0 / 1, no output |
| `pwd` | getcwd, lengths | Physical path, 4096-byte buffer |
| `cat` | Descriptors, EOF, streaming | stdin or one file |
| `head` | LF counter, pipe termination | First 10 lines from stdin |
| `tail` | Reverse scan, bounds | Last 10 lines; stdin at most 64 KiB |
| `wc` | Byte totals, decimal conversion | stdin bytes only, like `wc -c` |
| `grep` | Literal substring loops | Case-sensitive stdin lines, at most 8192 bytes per line including LF |
| `yes` | Backpressure, SIGPIPE | Default y or one argument |
| `tee` | Two outputs, pointer preservation | stdin + one **new** file; no overwrite |
| `ls` | getdents64 record layout | Unsorted nonhidden names in one directory |
| `touch` | open flags, umask | Create if missing; **does not update existing timestamps** |
| `mkdir`, `rmdir` | Modes, filesystem constraints | One directory; rmdir only if empty |
| `rm` | unlink, names vs open files | One path, no recursion or confirmation |
| `cp` | Two descriptors, short writes | One **new** destination, no overwrite/metadata copying |
| `mv` | Atomic name changes | rename within one filesystem; **can overwrite destination** |
| `env` | Initial stack, envp | Print inherited variables only; may expose secrets |
| `uname`, `hostname` | Fixed kernel structure offsets | sysname / nodename only |
| `id` | Numeric UID, base-ten output | Real numeric UID only |
| `sleep` | Parsing, timespec, EINTR | One integer 0..86400 seconds |
| `clear` | Terminal escape sequences | ANSI clear-display + cursor-home |
| `printenv` | Exact key matching in envp | One nonempty name; missing name returns 1 |
| `arch` | utsname field offset | Process-visible machine architecture |
| `date` | Raw wall-clock value | Nonnegative Unix epoch seconds only, like `date +%s` |
| `uptime` | sysinfo layout | Seconds since boot only |
| `readlink` | Non-NUL string results | One literal symlink target, no canonicalization |
| `link` | Inodes and hard links | One new hard link, same filesystem |
| `chmod` | Octal parsing and bits | Changes one path's permissions; three digits 000..777 |
| `stat` | Metadata layout | st_size only, follows symlinks |
| `rev` | Backward line iteration | Byte reversal; at most 8192 payload bytes per line |
| `tr` | In-place byte transformations | Fixed ASCII lowercase-to-uppercase mapping |
| `cut` | Streaming state machine | First tab-separated field only |
| `expand` | Modular column arithmetic | Eight-column tab stops, bytes as columns |
| `fold` | Boundary checks | Fixed 40-byte width, no word wrapping |
| `basename`, `dirname` | Lexical path slices | One literal path, no filesystem resolution |
| `seq` | Parsing and iteration | Integers from 1 through one bound in 0..1000 |
| `sort` | Pointer tables, unsigned comparison, stable sorting | stdin at most 64 KiB and 256 lines; byte order, quadratic bubble sort |
| `uniq` | Adjacent-record equality, rep movsb | 8192 payload bytes per line; normalizes output LF |
| `hexdump` | Nibbles, lookup tables, buffered formatting | stdin as sixteen-byte hex rows; no offsets/ASCII gutter |
| `strings` | Cross-chunk state, saturating counters | Printable ASCII runs of at least four bytes, stdin only |
| `readelf` | ELF64 layout, validation, field widths | Little-endian x86-64 header only; decimal type, entry and raw program-header count |
| `cmp` | fstat, six-argument mmap, munmap | Quiet comparison of two stable regular files, at most 64 MiB each; statuses 0/1/2 |
| `xargs` | fork, dup2, execve, wait4 | One absolute executable per literal line; 4096 payload bytes; sequential, no shell/PATH search |
| `dd` | Short-read accumulation and block budgets | `dd BLOCKS`, stdin to stdout, 0..1024 blocks of 4096 bytes |
| `truncate` | Descriptor-based resizing, logical vs allocated size | `truncate BYTES PATH`, 0..1 GiB; creates files, **shrinking destroys data** |
| `mkfifo` | File-type bits, named pipes, IPC | One new FIFO, mode 0600 subject to umask; opening it later may block |

No option parser: paths beginning with `-` are literal paths, not flags.
Ordinary operational failures emit a diagnostic on stderr and exit 1; invalid
arity/unsupported bounds exit 2. `false` returns 1 intentionally; `printenv`
returns 1 without a diagnostic for a missing name. `grep` returns
0 for a match, 1 for no match **or an I/O failure**, and 2 for invalid input.
`cmp` is quiet: 0 means equal, 1 means different, and 2 diagnoses input,
mapping or cleanup errors. `readelf` uses 2 for unsupported/truncated headers.
`xargs` stops with 1 after any failed child; it reaps that child first.
Diagnostics are generic, not errno-to-string decoding. `cp`/`tee` can leave a
partial newly created file after an I/O error. Writes are not durable-storage
guarantees; there is no fsync. Filesystem lessons really modify files.

### A more advanced learning path

After `grep`, `tail` and `ls`, try `sort` for bounded arenas and pointer-table
algorithms; `strings` and `hexdump` for binary stream state; `readelf` for validated
structure decoding; `cmp` for file-backed virtual memory; and `xargs` for the
fork/exec/wait lifecycle. Each lesson still starts with small explained fragments,
not the complete program.

For `xargs`, each line is one literal argument, even if it contains spaces.
There is no shell interpretation, but an argument beginning with `-` can still
be an option to the child program. Child stdin is `/dev/null`; the environment,
stdout, stderr and permissions are inherited. Empty input runs nothing;
empty lines pass an empty argument. Children have no timeout or sandbox.

`cmp` mappings are not snapshots: do not modify or truncate either input while
comparing it. A concurrent truncation can cause SIGBUS. Use disposable regular
files with `truncate`, which follows symlinks and can irreversibly discard data.
`mkfifo` only creates the endpoint: reader/writer opens may block, so its recipe
starts a reader before writing and removes the FIFO afterward.

## Study the machine

```sh
readelf -h build/echo
objdump -d -Mintel build/echo
strace ./build/echo hello
gdb ./build/echo
# In gdb: break _start, run hello, si, info registers, x/s ...
```

Start with echo, true/false and pwd; continue with cat, head and wc; then tackle
grep, tail and ls. Read **Foundations** and `examples/common.inc` to understand
the shared register convention before extending a program.

The helpers use a private assembly convention, not the C/System V callable
ABI. Do not call libc without first applying its stack alignment, argument and
callee-preserved register rules. Syscall constants are Linux x86-64 only.

## Development

```sh
cargo fmt --check
cargo test --locked
cargo clippy --all-targets --locked -- -D warnings
cargo build --locked
python3 tests/tui.py
cargo run --locked -- export
# On Linux x86-64, or via the Docker image:
make test
# Browser checks: install declared dev dependencies and Chromium first.
npm ci --prefix tests/browser
npx --prefix tests/browser playwright install chromium
node tests/browser/check.mjs
```

Browser checks start and stop their own loopback Rust and static test servers. They cover
navigation, filters, every guided fragment, source/runtime views, recipes, progress, responsive layout,
the home and a Pages-style `/assembly/` deployment prefix,
and loading the opt-in Resh widget without implicitly starting a shell.
The optional live Resh path requires `node scripts/build-resh.mjs` beforehand.

`src/catalog.rs` is the single lesson manifest consumed by both interfaces;
`src/parts.rs` maps explained fragments to semantic markers in the real source.
Changing an assembly label requires updating its fragment anchors. Tests require
every fragment to exist and contain at most 35 source lines.
source is embedded directly from `examples/*.asm`, not duplicated prose copies.
The build Makefile, catalog IDs and real-binary tests must stay consistent.
`web/` has no framework, build step, CDN, telemetry or external font request.
Only the optional Resh renderer has a Node build, in the ignored `.cache/`
producer checkout. Keep its bundled licenses with the generated assets.

## GitHub Pages

The home lives in `docs/index.html`, styled independently from the local app.
It links to `docs/catalog/`, a static export of the same learning workspace.
All site links and assets are relative so the project site works under
`https://asancheza.github.io/assembly/` without a custom domain.

```sh
cargo run --locked -- export
# Preview locally:
python3 -m http.server 8080 --bind 127.0.0.1 --directory docs
# Open http://127.0.0.1:8080/
```

Commit regenerated `docs/catalog/` whenever lessons, fragments or web assets
change. Pages publishes `main:/docs`; `.nojekyll` keeps static files untouched.
The exporter emits only HTML, CSS, JavaScript and a read-only JSON catalog:
no credentials, Resh renderer, WASM, terminal endpoints or executable backend.
Hosted pages never call a localhost terminal or ask for terminal credentials.
Real shells remain available only in the explicitly enabled local Rust app.

## License

MIT. Resh is MIT; its Ghostty browser dependency carries its own bundled license.
