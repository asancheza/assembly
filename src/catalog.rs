use serde::Serialize;

pub const RUNTIME: &str = include_str!("../examples/common.inc");
pub const FOUNDATIONS: &str = "\
FROM SHELL TO KERNEL

A shell splits your command into arguments, expands quotes and pipes, then starts an executable.
The kernel loads this ELF executable and enters _start. There is no C runtime and no main(argc, argv).
Our shared _start reads argc from [rsp] and argv from rsp+8, then calls the lesson's main label.
r12 stores argc; r13 points to argv. Each pointer is eight bytes. A NULL pointer ends argv.
The environment pointer array follows that NULL.

REGISTERS AND MEMORY

rax selects the syscall. Arguments go in rdi, rsi, rdx, r10, r8, r9, in that order.
The syscall instruction destroys rcx and r11. Linux returns a result in rax or a negative errno.
These are Linux x86-64 numbers, NOT macOS numbers or the 32-bit int 0x80 interface.
Writing eax zeroes the upper half of rax. lea computes an address; mov can read the bytes there.
.rodata holds constants, .bss reserves zero-filled storage, and .text contains instructions.
default rel enables position-relative addressing for ordinary labels.

OUR CALLING CONVENTION

These tiny programs share a private convention, not a callable System V C ABI:
main returns its exit status in rax. _start passes it to exit(60).
write_all retries EINTR and short writes, advancing rsi and reducing rdx.
It preserves rdi and the other general registers except rax, rcx and r11.
read_retry returns a count or negative errno; every caller checks it.
strlen scans a NUL-terminated string in rsi and returns its byte length in rdx.
print_uint converts an unsigned integer by repeated division by ten.
parse_uint accepts a nonempty unsigned decimal string in rsi and a bound in r8 (at most 2^63-1).
It returns rax, advances rsi, destroys rdx and flags, and rejects invalid digits, overflow and excess.
fail writes a diagnostic to stderr and exits 1; usage exits 2.
grep uses 1 for no match; its read/write errors also use 1 in this simplified version.
If you call C libraries later, learn the System V register-preservation and stack-alignment rules first.

BYTES, STREAMS AND ERRORS

File descriptors 0, 1 and 2 mean stdin, stdout and stderr. read returning 0 means EOF, not failure.
One read is not necessarily a whole file or line; one write may write fewer bytes than requested.
Text here is bytes: no Unicode character counting, locale, regex engine or GNU option parser.
Paths are literal arguments; a leading '-' is not treated as an option.
The examples use bounded buffers and report unsupported input instead of silently truncating.
SIGPIPE normally terminates a writer when the reader of a pipe exits.

PROCESSES, MAPPINGS AND BINARY STRUCTURES

fork returns twice: zero in the child, the child PID in the parent, or a negative errno.
execve replaces the child process image; it returns only if execution failed.
wait4 reaps that specific child. Its raw status is not simply the child's numeric exit code.
xargs redirects child stdin to /dev/null so children cannot consume the parent's input records.
It passes literal arguments, not shell code. Children still inherit your environment and permissions.
mmap exposes file bytes as readable memory; MAP_PRIVATE does not make an immutable snapshot.
Never truncate or modify files being compared: accessing a truncated mapping can raise SIGBUS.
ELF headers and stat structures here use exact Linux x86-64 offsets; validate formats before decoding.
Named pipes transfer streams between processes and may block until both sides open the FIFO.
truncate changes logical file length and can destroy data; extending a file does not guarantee allocated blocks.

ASSEMBLE, LINK, OBSERVE

nasm -f elf64 converts Intel-syntax source into an ELF object. ld produces a Linux executable.
make build/echo supplies the include path for common.inc and marks the stack non-executable.
readelf -h build/echo shows the ELF header. objdump -d -Mintel build/echo shows machine instructions.
strace ./build/echo hello reveals actual kernel calls. gdb ./build/echo lets you break at _start,
single-step with si, inspect registers with info registers, and examine argv with x/s.
Do not install these learning binaries as replacements for your system commands.

LOCAL LAB BOUNDARY

Read source first. Build on Linux x86-64 with NASM, GNU binutils and make.
macOS uses a different binary format and syscall ABI, even on Intel hardware.
On Apple Silicon, use an x86-64 Linux VM/container with emulation; see README for Docker instructions.
Resh runs the configured local shell as your current OS user. It is NOT a sandbox, VM or Linux emulator.
The browser only prepares commands for review. Starting a terminal and sending a command are separate actions.
Filesystem lessons really create, rename or delete files. Use the build directory or a disposable lab.
";

#[derive(Debug, Serialize)]
pub struct Lesson {
    pub id: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    pub category: &'static str,
    pub level: &'static str,
    pub syscalls: &'static [&'static str],
    pub concepts: &'static [&'static str],
    pub explanation: &'static str,
    pub steps: &'static [&'static str],
    pub build: &'static str,
    pub run: &'static str,
    pub expected: &'static str,
    pub limits: &'static str,
    pub exercise: &'static str,
    pub source: &'static str,
    pub c_source: &'static str,
}

#[derive(Serialize)]
pub struct Entry {
    #[serde(flatten)]
    pub lesson: &'static Lesson,
    pub parts: Vec<crate::parts::Part>,
    pub syscall_map: Vec<&'static crate::syscalls::Syscall>,
}

pub fn entries() -> Vec<Entry> {
    LESSONS
        .iter()
        .map(|lesson| Entry {
            lesson,
            parts: crate::parts::for_lesson(lesson),
            syscall_map: crate::syscalls::for_lesson(lesson),
        })
        .collect()
}

impl Lesson {
    pub fn matches(&self, query: &str) -> bool {
        format!(
            "{} {} {} {} {} {}",
            self.id,
            self.title,
            self.summary,
            self.category,
            self.concepts.join(" "),
            self.syscalls.join(" ")
        )
        .to_lowercase()
        .contains(&query.to_lowercase())
    }
}

macro_rules! lesson {
    ($id:literal, $title:literal, $summary:literal, $category:literal, $level:literal,
     [$($sys:literal),*], [$($concept:literal),*], $explanation:literal,
     [$($step:literal),*], $run:literal, $expected:literal, $limits:literal, $exercise:literal) => {
        Lesson {
            id: $id, title: $title, summary: $summary, category: $category, level: $level,
            syscalls: &[$($sys),*], concepts: &[$($concept),*],
            explanation: $explanation, steps: &[$($step),*], build: "make", run: $run,
            expected: $expected, limits: $limits, exercise: $exercise,
            source: include_str!(concat!("../examples/", $id, ".asm")),
            c_source: include_str!(concat!("../examples/c/", $id, ".c")),
        }
    };
}

pub static LESSONS: &[Lesson] = &[
    lesson!(
        "echo",
        "Your first syscall",
        "Turn argument pointers into bytes on stdout.",
        "Output",
        "Beginner",
        ["write(1)", "exit(60)"],
        ["argv", "pointers", "strings"],
        "echo is a small tour of the process entry stack. Each argv element is a pointer, not the string itself. We measure the NUL-terminated argument, send only its bytes to descriptor 1, and explicitly write separators and a final line feed.",
        [
            "Start at argv[1]; argv[0] is the executable name.",
            "Use strlen to compute the byte count; write_all handles interrupted and partial writes.",
            "Increment the argument index, emit spaces between arguments, then write byte 10."
        ],
        "./build/echo hello 'low level'",
        "hello low level\n",
        "No flags, escape interpretation or -n. All arguments, including -n, print literally.",
        "Add a single leading -n option. How do you keep an argument containing spaces intact?"
    ),
    lesson!(
        "true",
        "Success is a number",
        "Return status zero without printing anything.",
        "Processes",
        "Beginner",
        ["exit(60)"],
        ["exit status", "shell conditionals"],
        "A shell tests the process exit status, not its printed output. main clears eax, which also clears rax. The shared entry point transfers that zero into rdi before the exit syscall.",
        [
            "Read the _start wrapper in common.inc.",
            "Follow the value zero from eax to rdi.",
            "Use the shell's $? immediately after execution."
        ],
        "./build/true; printf 'status=%s\\n' \"$?\"",
        "status=0\n",
        "Arguments are ignored. No help or version options.",
        "Use this executable on the left side of && and ||. Which branch runs?"
    ),
    lesson!(
        "false",
        "Failure without an error message",
        "Explore a nonzero process exit status.",
        "Processes",
        "Beginner",
        ["exit(60)"],
        ["exit status", "control flow"],
        "false deliberately returns 1. Nothing failed inside the kernel: the nonzero status is the utility's useful result. Distinguish application-level outcomes from a syscall returning a negative errno.",
        [
            "Set eax to one.",
            "Return to _start, which calls exit.",
            "Observe that stdout and stderr remain empty."
        ],
        "./build/false; printf 'status=%s\\n' \"$?\"",
        "status=1\n",
        "Arguments are ignored. No diagnostics because this is an intentional negative result.",
        "Change the return value to 42 and inspect $?. What happens to values above 255?"
    ),
    lesson!(
        "pwd",
        "Ask the kernel where you are",
        "Fill a buffer with the current working directory.",
        "Filesystem",
        "Beginner",
        ["getcwd(79)", "write(1)", "exit(60)"],
        ["buffers", "NUL terminator", "addresses"],
        "getcwd writes an absolute path into our 4096-byte buffer. The raw Linux syscall returns the number of bytes including the trailing NUL. Subtract one before writing, otherwise a hidden NUL enters stdout.",
        [
            "Pass the buffer address in rdi and its capacity in rsi.",
            "Check the signed result before using it as a length.",
            "Print the path without its NUL and add a newline."
        ],
        "./build/pwd",
        "<absolute working directory>\n",
        "Physical kernel path, no logical $PWD handling. Paths that exceed 4096 bytes fail explicitly.",
        "Run through a symlink and compare this output with the shell's pwd -L and pwd -P."
    ),
    lesson!(
        "cat",
        "A file is a stream",
        "Copy stdin or one file to stdout in chunks.",
        "Streams",
        "Beginner",
        ["open(2)", "read(0)", "write(1)", "close(3)", "exit(60)"],
        ["file descriptors", "EOF", "streaming"],
        "cat needs no notion of lines. It reads up to 4096 bytes, writes exactly the returned count, and repeats until EOF. Keeping the input descriptor in r14 prevents helper calls from losing it.",
        [
            "Use descriptor 0 with no argument; otherwise open the named path read-only.",
            "Treat a negative read as failure, zero as EOF and a positive result as the valid buffer length.",
            "Close a file we opened; leave inherited stdin to the process owner."
        ],
        "./build/cat samples/message.txt",
        "hello from assembly\nlearn the syscall boundary\nhello again\n",
        "Zero or one file; no flags, '-' stdin alias or directory handling. Binary bytes are preserved.",
        "Add support for multiple files without allocating a buffer for the entire input."
    ),
    lesson!(
        "head",
        "Stop a stream early",
        "Print the first ten lines from stdin.",
        "Streams",
        "Beginner",
        ["read(0)", "write(1)", "exit(60)"],
        ["line feed", "counters", "pipes"],
        "A line ends with byte 10, not with a C string terminator. This deliberately simple version reads one byte at a time so the line counter is easy to follow. It exits after ten line feeds or EOF.",
        [
            "Initialize a ten-line countdown.",
            "Copy each byte before testing whether it is a line feed.",
            "Stop at the tenth LF; preserve a final unterminated line on short input."
        ],
        "./build/head < samples/message.txt",
        "hello from assembly\nlearn the syscall boundary\nhello again\n",
        "stdin only, fixed ten-line limit, no flags. One syscall pair per byte is intentionally inefficient.",
        "Buffer 4096 bytes and find the tenth LF inside a chunk without printing bytes after it."
    ),
    lesson!(
        "tail",
        "Walk a buffer backwards",
        "Find the last ten lines without splitting strings.",
        "Streams",
        "Intermediate",
        ["read(0)", "write(1)", "exit(60)"],
        ["reverse scan", "bounds", "buffer capacity"],
        "This bounded version reads stdin into memory, then scans backward. A final LF terminates the last line; it must not count as an extra empty line. Finding the tenth earlier separator gives the first byte to print.",
        [
            "Accumulate at most 65536 bytes, with one extra byte reserved to detect overflow.",
            "Skip one terminal LF while counting backward; allow the index to become negative.",
            "Write the suffix in one logical operation using write_all."
        ],
        "./build/tail < samples/message.txt",
        "hello from assembly\nlearn the syscall boundary\nhello again\n",
        "stdin only, last ten lines, at most 64 KiB total input. Larger input exits 2 with a diagnostic.",
        "Replace whole-input storage with a ring buffer. How would you bound very long individual lines?"
    ),
    lesson!(
        "wc",
        "Count bytes, not characters",
        "Implement the core idea of wc -c.",
        "Streams",
        "Beginner",
        ["read(0)", "write(1)", "exit(60)"],
        ["integer conversion", "UTF-8", "overflow"],
        "Add each successful read count to a 64-bit total. Do not scan for NUL: files can contain any byte. To print the integer, divide by ten repeatedly and build digits from right to left.",
        [
            "Read chunks until EOF and add their lengths.",
            "Check the carry flag to detect unsigned overflow.",
            "Call print_uint; inspect its quotient/remainder loop in common.inc."
        ],
        "printf 'abc\\n' | ./build/wc",
        "4\n",
        "stdin byte count only; no word/line counts, labels or flags. UTF-8 characters may occupy multiple bytes.",
        "Add a line-feed counter without assuming that each read ends on a line boundary."
    ),
    lesson!(
        "grep",
        "Build a literal matcher",
        "Select lines containing a fixed byte substring.",
        "Streams",
        "Intermediate",
        ["read(0)", "write(1)", "exit(60)"],
        ["nested loops", "substring search", "line buffering"],
        "grep separates collecting a line from testing it. For each candidate start position, compare pattern bytes until all match or one differs. An empty pattern matches every existing line. The final unterminated line is tested too.",
        [
            "Collect a line, including its LF, into an 8192-byte buffer.",
            "Exclude the terminal LF from searching; test every position where the full pattern can fit.",
            "Write matching lines unchanged, and remember whether any matched for the exit status."
        ],
        "./build/grep hello < samples/message.txt",
        "hello from assembly\nhello again\n",
        "Literal, case-sensitive bytes; stdin only; one pattern; no regex or options. Maximum line length is 8192 bytes including LF. Status 1 means no match OR an I/O failure; 2 means invalid arguments/oversized line.",
        "Add -i for ASCII only, then explain why Unicode case folding requires a different design."
    ),
    lesson!(
        "yes",
        "Meet pipe backpressure",
        "Produce repeated lines until interrupted.",
        "Output",
        "Beginner",
        ["write(1)", "exit(60)"],
        ["infinite loop", "SIGPIPE", "backpressure"],
        "yes repeats y or one supplied argument plus LF forever. It allocates no growing output buffer: a slow reader makes writes wait. When the pipe reader exits, the default SIGPIPE disposition normally terminates the producer.",
        [
            "Choose the default byte or argv[1].",
            "Write the value and LF in a loop.",
            "Use head as a bounded consumer; never run unbounded output just to inspect it."
        ],
        "./build/yes | ./build/head",
        "y\ny\ny\ny\ny\ny\ny\ny\ny\ny\n",
        "Zero or one argument, no flags. Direct invocation floods the terminal until Ctrl-C.",
        "Batch many lines into one buffer and compare syscall counts with strace -c."
    ),
    lesson!(
        "tee",
        "One input, two outputs",
        "Duplicate stdin into stdout and a new file.",
        "Streams",
        "Intermediate",
        ["open(2)", "read(0)", "write(1)", "close(3)", "exit(60)"],
        ["fan-out", "partial writes", "exclusive creation"],
        "tee must send the same bytes to two file descriptors. write_all advances its source pointer, so reload the buffer and byte count before the second destination. Exclusive creation protects existing files in this learning version.",
        [
            "Create the destination with O_WRONLY | O_CREAT | O_EXCL and mode 0644.",
            "Read a chunk and save its length in r15; write it to the file, then stdout.",
            "Close the file and report any failure. A failed operation may leave a partial new file."
        ],
        "printf 'saved\\n' | ./build/tee build/tee-note.txt",
        "saved\n",
        "Exactly one new file, no append flag, refuses existing files. Not transactional; partial files can remain on I/O failure.",
        "Add append mode as an explicit option and document how it changes open flags."
    ),
    lesson!(
        "ls",
        "Decode kernel records",
        "Walk variable-length directory entries.",
        "Filesystem",
        "Intermediate",
        [
            "open(2)",
            "getdents64(217)",
            "write(1)",
            "close(3)",
            "exit(60)"
        ],
        ["binary layouts", "offsets", "record iteration"],
        "The kernel returns packed linux_dirent64 records, not an array of names. d_reclen at byte 16 tells you where the next record begins. d_name starts at byte 19. Advance by the record size, never by strlen(name).",
        [
            "Open '.' or one directory with O_DIRECTORY.",
            "Fetch batches of entries; validate record length and its end before advancing.",
            "Skip names beginning with '.', print other names and continue until getdents64 returns zero."
        ],
        "./build/ls samples",
        "message.txt\n",
        "Unsorted, nonrecursive, one directory, no flags or metadata. Hidden names omitted. Newlines/control bytes in filenames are emitted literally; use trusted lab directories.",
        "Show hidden entries except '.' and '..'. Why would sorting require more memory?"
    ),
    lesson!(
        "touch",
        "Create without truncating",
        "Learn open flags and the process umask.",
        "Filesystem",
        "Beginner",
        ["open(2)", "close(3)", "exit(60)"],
        ["creation modes", "umask", "open flags"],
        "O_CREAT creates a missing file; O_WRONLY permits writing. Omitting O_TRUNC preserves existing content. The mode 0644 is filtered through the process umask; it is not an unconditional chmod.",
        [
            "Pass one path and flags value 65 to open.",
            "Provide creation mode in rdx, even though no content is written.",
            "Close the returned descriptor and check close errors."
        ],
        "./build/touch build/empty-note.txt",
        "(no output; creates an empty file if absent)",
        "Create-if-missing only. Unlike real touch, it does not update timestamps on existing files. Follows symlinks, no flags.",
        "Investigate utimensat and add a separate timestamp-updating lesson."
    ),
    lesson!(
        "mkdir",
        "Create a directory",
        "Make permissions concrete with a direct syscall.",
        "Filesystem",
        "Beginner",
        ["mkdir(83)", "exit(60)"],
        ["pathnames", "permissions", "umask"],
        "mkdir takes a NUL-terminated pathname and permission bits. NASM's decimal 493 equals octal 0755. Parent directories must already exist, and the kernel rejects an existing path.",
        [
            "Validate exactly one pathname.",
            "Pass the pathname address and mode 0755 to mkdir.",
            "Check for negative errno before returning success."
        ],
        "./build/mkdir build/lesson-directory",
        "(no output; creates build/lesson-directory)",
        "One directory, no -p, no recursive creation or custom mode. Existing directories are errors.",
        "Compare resulting modes under umask 022 and 077 in a disposable directory."
    ),
    lesson!(
        "rmdir",
        "Remove only an empty directory",
        "Let the filesystem enforce emptiness.",
        "Filesystem",
        "Beginner",
        ["rmdir(84)", "exit(60)"],
        ["filesystem constraints", "errors"],
        "rmdir removes a directory entry only when the target is an empty directory. The kernel performs that check; there is no need to list and then race with a separate delete operation.",
        [
            "Accept one literal path.",
            "Invoke rmdir and inspect the signed return value.",
            "Use a fresh empty directory for the exercise, not a real project path."
        ],
        "./build/mkdir build/remove-me && ./build/rmdir build/remove-me",
        "(no output; the temporary directory is removed)",
        "Destructive: one empty directory only. No recursion, flags or confirmation.",
        "Try a nonempty directory and inspect the errno with strace. Do not add recursive deletion yet."
    ),
    lesson!(
        "rm",
        "Unlink a name",
        "Separate a pathname from an open file.",
        "Filesystem",
        "Beginner",
        ["unlink(87)", "exit(60)"],
        ["directory entries", "file lifetime", "symlinks"],
        "unlink removes a name, not necessarily the file's storage immediately. Open descriptors can keep the inode alive. Unlinking a symlink removes the link itself, not its target.",
        [
            "Accept exactly one literal pathname.",
            "Call unlink; directories are not supported.",
            "Return failure when the path is absent instead of pretending it was removed."
        ],
        "./build/touch build/delete-me.txt && ./build/rm build/delete-me.txt",
        "(no output; the temporary file is unlinked)",
        "Destructive, no confirmation or trash. One path, no -f or recursion. Never use important files.",
        "Hold a file descriptor open in another process, unlink the file, and observe that it remains readable."
    ),
    lesson!(
        "cp",
        "Own two descriptors",
        "Copy chunks into a newly created destination.",
        "Filesystem",
        "Intermediate",
        ["open(2)", "read(0)", "write(1)", "close(3)", "exit(60)"],
        ["descriptor lifetime", "exclusive creation", "streaming"],
        "Keep the source and destination descriptors in r14 and r15. O_EXCL together with O_CREAT atomically refuses an existing destination, including the source itself. This avoids destructive truncation in the educational version.",
        [
            "Open the source read-only, then create the destination exclusively.",
            "Loop over reads and write_all until EOF; memory use stays constant.",
            "Close both descriptors. On failure the process exits, closing remaining descriptors automatically."
        ],
        "./build/cp samples/message.txt build/message-copy.txt",
        "(no output; a new byte-for-byte copy is created)",
        "One source, one new destination; no overwrite, directories, metadata preservation, sparse-file optimization or rollback. Partial new files may remain after failure.",
        "Explain why checking destination existence before opening it would introduce a race."
    ),
    lesson!(
        "mv",
        "Rename is not copy-and-delete",
        "Move a name within a filesystem.",
        "Filesystem",
        "Intermediate",
        ["rename(82)", "exit(60)"],
        ["atomic rename", "filesystems", "replacement"],
        "rename changes directory entries without copying file contents. Within a filesystem it provides atomic name replacement. Across filesystems it fails with EXDEV; a complete mv would need an explicitly designed copy-and-remove fallback.",
        [
            "Read oldpath and newpath from argv.",
            "Pass both pointers to rename.",
            "Treat all negative returns as failures; never silently copy or delete."
        ],
        "./build/cp samples/message.txt build/move-source.txt && ./build/mv build/move-source.txt build/moved-note.txt",
        "(no output; the copied file now has its new name)",
        "Destructive: rename CAN replace an existing destination. Same filesystem only, two literal paths, no flags or GNU move-into-directory behavior.",
        "Study renameat2 with RENAME_NOREPLACE to implement an explicit no-overwrite variant."
    ),
    lesson!(
        "env",
        "Read the inherited environment",
        "Discover data passed before your first instruction.",
        "System",
        "Beginner",
        ["write(1)", "exit(60)"],
        ["initial stack", "envp", "pointer arrays"],
        "The environment is already on the entry stack. Starting from argv, skip argc pointers plus its NULL terminator to reach envp. Each element points to a NUL-terminated NAME=value string; a NULL pointer ends the array.",
        [
            "Compute envp as argv + argc*8 + 8.",
            "Measure and print each environment string.",
            "Advance one pointer at a time until NULL; no getenv or libc is involved."
        ],
        "env -i LESSON=assembly ./build/env",
        "LESSON=assembly\n",
        "Print-only; no variable assignment or command execution. Your real environment may contain secrets: do not share its output.",
        "Implement printenv NAME by matching the bytes before '='."
    ),
    lesson!(
        "uname",
        "Read a kernel structure",
        "Inspect fixed-width fields in struct utsname.",
        "System",
        "Beginner",
        ["uname(63)", "write(1)", "exit(60)"],
        ["struct layout", "kernel metadata"],
        "Linux's utsname has six 65-byte fields. Reserve all 390 bytes even when you only print the first field. Allocating merely enough for 'Linux' would let the kernel overwrite adjacent memory.",
        [
            "Reserve the complete syscall output structure.",
            "Call uname with its address.",
            "Print sysname, the first NUL-terminated field."
        ],
        "./build/uname",
        "Linux\n",
        "System name only, no flags or -a. These offsets are for the Linux ABI used here.",
        "Print machine at offset 260. Compare it in an emulated x86-64 container and on its host."
    ),
    lesson!(
        "hostname",
        "Reuse a structure, change an offset",
        "Print the nodename from uname.",
        "System",
        "Beginner",
        ["uname(63)", "write(1)", "exit(60)"],
        ["field offsets", "namespaces"],
        "The same uname syscall can answer a different question. nodename starts 65 bytes after sysname. A container or UTS namespace can expose a different hostname from the physical host.",
        [
            "Allocate the full utsname buffer.",
            "Fill it with uname.",
            "Add 65 to the base address and print that string."
        ],
        "./build/hostname",
        "<current UTS nodename>\n",
        "Read-only hostname display, no DNS lookup or hostname changes.",
        "Explain why hostname and a machine's public DNS name do not have to match."
    ),
    lesson!(
        "id",
        "Identity without a name database",
        "Convert the real numeric user ID into decimal.",
        "System",
        "Beginner",
        ["getuid(102)", "write(1)", "exit(60)"],
        ["UID", "decimal conversion", "identity"],
        "getuid returns the calling process's real UID. Turning that number into a username would require a separate user-database mechanism; the kernel syscall itself does not return a name.",
        [
            "Call getuid without arguments.",
            "Pass its unsigned result to print_uint.",
            "Trace division remainders into ASCII digits."
        ],
        "./build/id",
        "<real numeric UID, for example 1000>\n",
        "Equivalent to the numeric real UID only, not full GNU id output. No groups, names, flags or effective UID.",
        "Add geteuid and explain when real and effective IDs can differ without changing privileges."
    ),
    lesson!(
        "sleep",
        "Wait without busy-spinning",
        "Parse seconds and handle an interrupted syscall.",
        "Processes",
        "Intermediate",
        ["nanosleep(35)", "exit(60)"],
        ["timespec", "EINTR", "decimal parsing"],
        "A timespec holds signed 64-bit seconds and nanoseconds. nanosleep blocks rather than burning CPU. If interrupted by a handled signal, the kernel supplies remaining time; copy it back and retry.",
        [
            "Reject empty, negative, fractional or nondecimal arguments; cap seconds at 86400.",
            "Accumulate decimal digits into rax and store seconds in a zero-initialized timespec.",
            "On -EINTR copy both remaining fields before retrying; other negative results fail."
        ],
        "./build/sleep 1",
        "(no output; waits approximately one second)",
        "One integer from 0 to 86400; no suffixes, fractions or multiple durations. Default terminating signals still terminate the process.",
        "Add millisecond input while keeping tv_nsec below one billion."
    ),
    lesson!(
        "clear",
        "A terminal interprets bytes",
        "Emit ANSI screen-control sequences.",
        "Output",
        "Beginner",
        ["write(1)", "exit(60)"],
        ["escape sequences", "terminal vs shell"],
        "clear does not ask the kernel to erase a screen. It writes ESC[2J and ESC[H. A compatible terminal interprets them as erase-display and cursor-home; redirecting stdout instead records those literal bytes.",
        [
            "Store ESC as byte 27 in read-only memory.",
            "Compute the sequence length at assembly time with $ - sequence.",
            "Write the sequence to stdout with no additional newline."
        ],
        "./build/clear",
        "(the ANSI-compatible terminal display clears and the cursor moves home)",
        "ANSI terminals only; no terminfo lookup, scrollback clearing or terminal capability negotiation.",
        "Redirect output to a lab file and inspect the bytes with od -An -tx1."
    ),
    lesson!(
        "printenv",
        "Find one inherited value",
        "Match an environment name without libc.",
        "System",
        "Intermediate",
        ["write(1)", "exit(60)"],
        ["envp", "prefix matching", "separators"],
        "Environment strings have the form NAME=value. Comparing only a prefix is not enough: PATH must not match PATH_EXTRA. Require an equals sign immediately after the requested name, then print the suffix.",
        [
            "Locate envp after argv and its NULL terminator.",
            "Compare the requested bytes and check the '=' separator.",
            "Print the value, including an empty value; return 1 if no entry exists."
        ],
        "env -i LESSON=assembly ./build/printenv LESSON",
        "assembly\n",
        "One nonempty literal name, no flags or command execution. Missing names return 1 without a diagnostic. Environment values may contain secrets.",
        "Add support for multiple names and decide how to combine their exit statuses."
    ),
    lesson!(
        "arch",
        "Choose another kernel field",
        "Read the machine field from struct utsname.",
        "System",
        "Beginner",
        ["uname(63)", "write(1)", "exit(60)"],
        ["field offsets", "architecture", "emulation"],
        "arch reuses uname, but prints machine at byte offset 260. The value describes the architecture exposed to the process, which can differ from the physical CPU when using emulation.",
        [
            "Reserve the complete 390-byte utsname structure.",
            "Add four 65-byte fields to reach machine.",
            "Print the NUL-terminated field and a line feed."
        ],
        "./build/arch",
        "x86_64\n",
        "No arguments or flags. The result is the process-visible Linux machine field, not hardware detection.",
        "Compare arch, uname -m and the host's architecture outside an amd64 container."
    ),
    lesson!(
        "date",
        "Time as an integer",
        "Print Unix epoch seconds before formatting calendars.",
        "System",
        "Beginner",
        ["time(201)", "write(1)", "exit(60)"],
        ["epoch", "NULL pointers", "wall clock"],
        "Linux time(NULL) returns seconds since the Unix epoch directly in rax. Human calendar formatting would require timezone and calendar rules; this lesson keeps the raw representation visible.",
        [
            "Validate that no arguments were supplied.",
            "Pass a NULL destination pointer and invoke time.",
            "Convert the nonnegative seconds count to decimal with print_uint."
        ],
        "./build/date",
        "<current Unix epoch seconds>\n",
        "Equivalent in intent to date +%s only. No flags, timezone conversion, nanoseconds or clock setting. Assumes a nonnegative epoch time.",
        "Use clock_gettime to inspect nanoseconds and compare realtime with a monotonic clock."
    ),
    lesson!(
        "uptime",
        "Read time since boot",
        "Extract the first field of Linux sysinfo.",
        "System",
        "Beginner",
        ["sysinfo(99)", "write(1)", "exit(60)"],
        ["struct layout", "uptime", "kernel data"],
        "sysinfo fills a complete Linux x86-64 structure. Its first signed long is uptime in seconds. Reserve all 112 bytes even though only the first eight are printed.",
        [
            "Reserve the full ABI-defined structure.",
            "Give its address to sysinfo and check the result.",
            "Load the uptime field and print its decimal value."
        ],
        "./build/uptime",
        "<seconds since boot>\n",
        "Uptime seconds only, not load averages, users or a formatted duration. Uses the kernel's process-visible uptime.",
        "Convert seconds into days, hours and minutes using integer quotient and remainder."
    ),
    lesson!(
        "readlink",
        "A string without a terminator",
        "Read the literal target of a symbolic link.",
        "Filesystem",
        "Intermediate",
        ["readlink(89)", "write(1)", "exit(60)"],
        ["symlinks", "length-delimited strings", "truncation"],
        "Unlike many string APIs, readlink does not append NUL. The returned count is the only valid length. A full buffer can mean truncation, so this version refuses it instead of printing a misleading target.",
        [
            "Pass the link path, output buffer and capacity to readlink.",
            "Reject errors and a result equal to the full 4096-byte capacity.",
            "Write exactly the returned bytes, then add a newline."
        ],
        "ln -s message.txt build/example-link && ./build/readlink build/example-link",
        "message.txt\n",
        "One symlink, no flags or canonicalization. Prints a relative target literally, even if dangling. Refuses a full buffer; the example recipe creates a new symlink.",
        "Compare reading a link's text with resolving it through each parent directory."
    ),
    lesson!(
        "link",
        "Two names, one inode",
        "Create a hard link with one kernel call.",
        "Filesystem",
        "Beginner",
        ["link(86)", "exit(60)"],
        ["hard links", "inodes", "filesystems"],
        "A hard link creates another name for the same underlying file. It is not a copy and does not store a target pathname like a symlink. Both names share content until one is unlinked.",
        [
            "Accept an existing source and a new destination name.",
            "Pass both pointers to link.",
            "Report errors such as an existing destination or a cross-filesystem target."
        ],
        "./build/cp samples/message.txt build/link-source.txt && ./build/link build/link-source.txt build/hard-note.txt",
        "(no output; two names now refer to the copied file)",
        "One source and one new hard-link name, same filesystem. No directory links or flags. Later content changes through either name affect the same file.",
        "Compare inode numbers with system stat, then unlink one name and read the other."
    ),
    lesson!(
        "chmod",
        "Parse permission bits",
        "Translate three octal digits into a mode.",
        "Filesystem",
        "Intermediate",
        ["chmod(90)", "exit(60)"],
        ["octal parsing", "bit shifts", "permissions"],
        "Each octal digit holds three permission bits. Shift the accumulated mode left by three, then add the next digit. Reject 8 and 9 before calling chmod so malformed input never becomes a different permission value.",
        [
            "Require exactly three mode digits and one path.",
            "Validate and accumulate digits in base eight.",
            "Apply the mode to the path and check the signed result."
        ],
        "./build/touch build/permission-note.txt && ./build/chmod 600 build/permission-note.txt",
        "(no output; the lab file becomes readable/writable by its owner)",
        "Modifies permissions. Exactly three octal digits 000..777; no symbolic modes, special bits, recursion or flags. Follows symlinks.",
        "Explain why mode 640 means owner read/write, group read, and no permissions for others."
    ),
    lesson!(
        "stat",
        "Inspect file size by offset",
        "Read st_size from the Linux x86-64 stat structure.",
        "Filesystem",
        "Intermediate",
        ["stat(4)", "write(1)", "exit(60)"],
        ["ABI layouts", "metadata", "file size"],
        "The raw stat syscall writes a binary structure, not formatted text. In the Linux x86-64 ABI, st_size is a signed 64-bit field at byte 48. This offset is not portable to other architectures.",
        [
            "Reserve all 144 bytes of the Linux x86-64 stat structure.",
            "Call stat for one path and validate the syscall result.",
            "Read st_size, reject negative sizes and print decimal bytes."
        ],
        "./build/stat samples/message.txt",
        "59\n",
        "Prints st_size only, follows symlinks, no flags. For directories/devices this field need not mean readable content length. Architecture-specific offsets.",
        "Inspect st_mode without assuming the in-memory structure matches a C layout on every platform."
    ),
    lesson!(
        "rev",
        "Reverse one line at a time",
        "Use a bounded buffer as a backward iterator.",
        "Streams",
        "Intermediate",
        ["read(0)", "write(1)", "exit(60)"],
        ["reverse iteration", "line buffering", "bytes vs characters"],
        "Collect bytes up to LF, then emit the buffer backward. Keep LF outside the reversed payload so line boundaries stay in place. At EOF, reverse any remaining bytes without inventing a final newline.",
        [
            "Read one byte at a time and accumulate at most 8192 payload bytes.",
            "On LF, call reverse and write the separator unchanged.",
            "Walk the stored payload backward; the count also becomes the next empty-buffer length."
        ],
        "printf 'abc\\nlast' | ./build/rev",
        "cba\ntsal",
        "stdin only, byte reversal rather than Unicode character reversal. Up to 8192 bytes per line excluding LF; longer lines exit 2. One write per byte is intentionally simple.",
        "Reverse the payload in memory and write it once. What extra work would UTF-8 reversal require?"
    ),
    lesson!(
        "tr",
        "Transform bytes in place",
        "Uppercase ASCII letters in a streaming buffer.",
        "Streams",
        "Beginner",
        ["read(0)", "write(1)", "exit(60)"],
        ["ASCII ranges", "in-place updates", "chunk boundaries"],
        "ASCII lowercase and uppercase letters differ by 32. Check that a byte is between 'a' and 'z' before subtracting; punctuation, NUL and non-ASCII bytes must remain unchanged.",
        [
            "Read a chunk and preserve its actual length.",
            "Visit each byte and change only ASCII lowercase letters.",
            "Write the transformed chunk and repeat until EOF."
        ],
        "printf 'hello, low level!\\n' | ./build/tr",
        "HELLO, LOW LEVEL!\n",
        "Fixed ASCII lowercase-to-uppercase mapping, stdin only, no sets, deletion, squeezing, flags or locale/Unicode case folding.",
        "Add a separate ROT13 transformation without changing digits or punctuation."
    ),
    lesson!(
        "cut",
        "A tiny streaming state machine",
        "Keep only the first tab-separated field.",
        "Streams",
        "Beginner",
        ["read(0)", "write(1)", "exit(60)"],
        ["state machines", "delimiters", "streaming"],
        "One bit of state is enough: before the first tab, copy bytes; after it, discard bytes until LF. The newline resets the state and is always printed. Lines with no tab pass through unchanged.",
        [
            "Read a byte while preserving whether the current line is being skipped.",
            "Classify LF, tab and ordinary payload before writing.",
            "Reset on LF; at EOF preserve the original absence of a terminal newline."
        ],
        "printf 'name\\tvalue\\nplain\\n' | ./build/cut",
        "name\nplain\n",
        "Fixed first field with a tab delimiter, stdin only, no -f/-d options. Operates on bytes; does not parse quoted CSV.",
        "Accept a field number and explain how consecutive tabs represent empty fields."
    ),
    lesson!(
        "expand",
        "Count columns, not just tabs",
        "Expand tabs to the next eight-column stop.",
        "Streams",
        "Intermediate",
        ["read(0)", "write(1)", "exit(60)"],
        ["modular arithmetic", "tab stops", "column state"],
        "A tab does not always mean eight spaces. Track the column modulo eight; the next tab needs 8 - column spaces. LF resets the column, so the state stays bounded even for long lines.",
        [
            "Track the current byte column modulo eight.",
            "Copy ordinary bytes; reset on LF.",
            "Replace a tab with enough spaces to reach the next multiple of eight."
        ],
        "printf 'a\\tb\\n' | ./build/expand",
        "a       b\n",
        "stdin only, eight-column tab stops, bytes counted as columns. No flags, backspace/carriage-return interpretation or Unicode display-width handling.",
        "Add backspace handling and explain why terminal display width differs from UTF-8 byte length."
    ),
    lesson!(
        "fold",
        "Wrap before crossing a boundary",
        "Insert LF after forty payload bytes.",
        "Streams",
        "Beginner",
        ["read(0)", "write(1)", "exit(60)"],
        ["column counters", "boundary conditions", "streaming"],
        "A wrap is needed only when another non-LF byte would exceed the width. If LF arrives exactly at column forty, preserve it rather than adding an extra blank line. No whole-line buffer is needed.",
        [
            "Read a byte while remembering the current width.",
            "Reset on existing LF; otherwise insert LF before byte forty-one.",
            "Copy the pending byte and continue without inventing a final newline."
        ],
        "printf 'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRST\\n' | ./build/fold",
        "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMN\nOPQRST\n",
        "Fixed width 40 bytes, stdin only, no flags or word wrapping. May split UTF-8 encodings; tabs and control bytes each count as one.",
        "Make the width configurable, then add a word-aware mode with an explicit buffer bound."
    ),
    lesson!(
        "basename",
        "Slice a pathname",
        "Find the last component without filesystem access.",
        "Filesystem",
        "Beginner",
        ["write(1)", "exit(60)"],
        ["reverse scanning", "string slices", "path syntax"],
        "basename is a lexical operation: no file needs to exist. Trim trailing slashes while preserving root, then scan backward to the previous separator. The component is a pointer plus a byte length.",
        [
            "Measure one pathname and trim redundant trailing slashes.",
            "Find the first byte after the last remaining slash.",
            "Write that slice and a newline; handle root and the empty argument explicitly."
        ],
        "./build/basename /usr/local/bin/",
        "bin\n",
        "One literal path, no suffix stripping or flags. All-slash paths normalize to '/'; empty input produces an empty line.",
        "Add optional suffix removal without modifying the original argv string."
    ),
    lesson!(
        "dirname",
        "Find a lexical parent",
        "Separate pathname syntax from file lookup.",
        "Filesystem",
        "Intermediate",
        ["write(1)", "exit(60)"],
        ["path parsing", "edge cases", "slices"],
        "dirname removes a final component, not a filesystem object. A path with no slash has parent '.', and a root-level path has parent '/'. Trailing slashes and repeated separators need explicit handling.",
        [
            "Trim trailing slashes, keeping root meaningful.",
            "Find the previous separator and trim redundant slashes from the parent.",
            "Print the parent slice or one of the explicit '.' and '/' cases."
        ],
        "./build/dirname /usr/local/bin/",
        "/usr/local\n",
        "One literal path, no flags or filesystem resolution. Empty input returns '.'; leading all-slash parents normalize to '/'.",
        "Compare 'a/../b' with a resolved absolute path. Why should this function not follow '..'?"
    ),
    lesson!(
        "seq",
        "Parse, iterate, print",
        "Generate a bounded sequence of decimal integers.",
        "Output",
        "Beginner",
        ["write(1)", "exit(60)"],
        ["decimal parsing", "loop bounds", "integer formatting"],
        "seq combines two directions of numeric conversion: parse the argument from ASCII into an integer, then format each integer back to ASCII. A bound of 1000 makes mistakes less likely to flood a terminal.",
        [
            "Reject empty, nondecimal and out-of-range arguments.",
            "Accumulate base-ten digits and begin at one.",
            "Print through the inclusive upper bound; zero produces no output."
        ],
        "./build/seq 3",
        "1\n2\n3\n",
        "One integer 0..1000, no start/step arguments, fractions, formatting or flags.",
        "Support an explicit start and positive step while checking addition overflow."
    ),
    lesson!(
        "sort",
        "Order records without copying their payloads",
        "Sort bounded lines through pointer-and-length tables.",
        "Streams",
        "Advanced",
        ["read(0)", "write(1)", "exit(60)"],
        [
            "pointer tables",
            "unsigned comparison",
            "stable sorting",
            "algorithmic complexity"
        ],
        "Keep input bytes in one arena and build parallel tables of line addresses and lengths. Compare bytes as unsigned values; when prefixes match, the shorter line comes first. Bubble sort swaps only table entries, leaving the payload untouched. Equal lines keep their order.",
        [
            "Read at most 64 KiB, using one extra byte to detect oversized input.",
            "Split LF-delimited records into at most 256 pointer/length pairs.",
            "Compare adjacent records and swap the two pairs when out of order.",
            "Write each sorted payload followed by LF."
        ],
        "printf 'pear\\napple\\npear\\n' | ./build/sort",
        "apple\npear\npear\n",
        "stdin only, at most 65536 input bytes including LF and 256 lines. Unsigned byte order, not locale or numeric order. A final unterminated line gains LF. Quadratic bubble sort is intentional for small inputs; no flags.",
        "Replace bubble sort with insertion sort or merge sort and measure comparisons on already sorted and reverse-sorted input."
    ),
    lesson!(
        "uniq",
        "Remember exactly one previous record",
        "Suppress adjacent duplicate lines with bounded byte comparisons.",
        "Streams",
        "Intermediate",
        ["read(0)", "write(1)", "exit(60)"],
        [
            "record equality",
            "state machines",
            "rep movsb",
            "direction flag"
        ],
        "uniq is not a global set: a repeated line is removed only when it immediately follows the same payload. Compare lengths before bytes, then retain the emitted payload in a second buffer. A separate presence flag distinguishes an empty previous line from having no previous line.",
        [
            "Collect one LF-delimited payload of at most 8192 bytes.",
            "Compare its length and bytes with the previous emitted line.",
            "Emit a changed line and copy it using cld followed by rep movsb.",
            "Process a final unterminated payload and normalize output records with LF."
        ],
        "printf 'a\\na\\nb\\na\\n' | ./build/uniq",
        "a\nb\na\n",
        "Adjacent exact byte matches only; stdin, no flags or counts. At most 8192 payload bytes per line; NUL bytes are supported. Output lines always end in LF, including an unterminated final input line.",
        "Add a bounded duplicate counter and a count-prefix mode without accidentally merging nonadjacent lines."
    ),
    lesson!(
        "hexdump",
        "Render bytes as hexadecimal nibbles",
        "Inspect binary stdin in sixteen-byte rows.",
        "Binary",
        "Intermediate",
        ["read(0)", "write(1)", "exit(60)"],
        [
            "nibbles",
            "lookup tables",
            "buffered output",
            "binary representation"
        ],
        "A byte contains two four-bit nibbles. Shift right by four for the high nibble and mask with fifteen for the low nibble; each indexes a hexadecimal digit table. Keep row state across read boundaries and replace the final separator with LF.",
        [
            "Read binary chunks while retaining a partially filled output row.",
            "Convert each byte to two lowercase digits and a separator.",
            "Flush sixteen-byte rows and terminate a final partial row without padding."
        ],
        "printf 'ABC\\n' | ./build/hexdump",
        "41 42 43 0a\n",
        "stdin only; sixteen input bytes per row, lowercase two-digit hex separated by spaces. No offsets, ASCII column, duplicate-row suppression, format strings or flags.",
        "Add an offset column and printable-ASCII gutter while handling partial final rows."
    ),
    lesson!(
        "strings",
        "Recognize runs inside binary data",
        "Extract printable ASCII sequences without buffering whole strings.",
        "Binary",
        "Intermediate",
        ["read(0)", "write(1)", "exit(60)"],
        [
            "finite-state machines",
            "stream boundaries",
            "saturating counters"
        ],
        "Delay output until four consecutive bytes fall in ASCII 32 through 126. Buffer only that four-byte prefix; once the threshold is reached, stream later bytes immediately. Saturate the counter at four so arbitrarily long runs cannot overflow it.",
        [
            "Classify each byte while preserving run state across reads.",
            "Hold the first four printable bytes, then release the prefix together.",
            "Stream the remainder and emit LF when the run ends or EOF arrives."
        ],
        "printf 'abc\\000hello world\\000done' | ./build/strings",
        "hello world\ndone\n",
        "stdin only, minimum length four, printable ASCII bytes 32..126. Scans all bytes rather than executable sections; no Unicode, offsets, configurable minimum or flags.",
        "Record each run's starting byte offset without losing runs that cross a read boundary."
    ),
    lesson!(
        "readelf",
        "Decode an executable header",
        "Validate and inspect fixed fields of a Linux x86-64 ELF64 header.",
        "Binary",
        "Advanced",
        ["open(2)", "read(0)", "close(3)", "write(1)", "exit(60)"],
        [
            "ELF64",
            "endianness",
            "structure offsets",
            "format validation"
        ],
        "Read exactly the first 64 bytes, retrying short reads. Validate magic, class, byte order, versions, machine and header size before interpreting offsets. Load the raw type, entry address and program-header count with widths matching their ELF64 fields.",
        [
            "Open one path and accumulate a complete 64-byte header.",
            "Reject unsupported or truncated headers before decoding fields.",
            "Read e_type at 16, e_entry at 24 and e_phnum at 56.",
            "Print labeled unsigned decimal values, not disassembly."
        ],
        "./build/readelf ./build/echo",
        "Type: 2\nEntry: <decimal _start address>\nProgram headers: <raw header count>\n",
        "ELF64 little-endian EM_X86_64 only. Decodes the header, not the full file's validity, segments, sections or instructions. Entry address and count vary by build; angle-bracket fields above are explanatory placeholders. Does not resolve extended program-header numbering. Unsupported/truncated headers exit 2.",
        "Validate each program-header offset against file size before adding segment inspection."
    ),
    lesson!(
        "cmp",
        "Compare files through virtual memory",
        "Use read-only private mappings for a quiet byte comparison.",
        "Binary",
        "Advanced",
        [
            "open(2)",
            "fstat(5)",
            "mmap(9)",
            "close(3)",
            "munmap(11)",
            "exit(60)"
        ],
        [
            "virtual memory",
            "six-argument syscalls",
            "mapping lifetime",
            "file metadata"
        ],
        "Open and fstat each file, reject unsupported types and sizes, then map nonempty files with PROT_READ and MAP_PRIVATE. Compare only through the smaller length before comparing total sizes. A descriptor can be closed while its mapping remains valid; unmap both regions before returning the result.",
        [
            "Require two regular files, each no larger than 64 MiB.",
            "Map nonempty files and represent an empty file without a mapping.",
            "Compare bytes within bounds, then detect unequal lengths.",
            "Unmap both regions; return 0 for equal, 1 for different and 2 for errors."
        ],
        "./build/cmp samples/message.txt samples/message.txt\nprintf 'status=%s\\n' \"$?\"",
        "status=0\n",
        "Quiet, like cmp -s: no byte offsets or text output. Two stable regular files, at most 64 MiB each; follows symlinks. Do not modify or truncate either file during comparison: MAP_PRIVATE is not a snapshot and concurrent truncation can cause SIGBUS. Setup/mapping/cleanup errors diagnose and exit 2.",
        "Report the first differing byte offset, preserving distinct comparison and output-error statuses."
    ),
    lesson!(
        "xargs",
        "Create, replace and reap a child",
        "Run one absolute executable per literal stdin line.",
        "Processes",
        "Advanced",
        [
            "read(0)",
            "fork(57)",
            "open(2)",
            "dup2(33)",
            "close(3)",
            "execve(59)",
            "wait4(61)",
            "exit(60)"
        ],
        [
            "process lifecycle",
            "argv and envp",
            "descriptor inheritance",
            "wait status"
        ],
        "fork creates a child with copied memory and inherited descriptors. The child redirects stdin to /dev/null, then execve replaces its image with the requested executable. The parent waits for that exact PID before reusing its line buffer. No shell interprets the argument.",
        [
            "Build a NULL-terminated argv and preserve the inherited envp pointer.",
            "Collect one literal argument per LF-delimited input record.",
            "Fork; let the child redirect stdin and execute the absolute path.",
            "Retry an interrupted wait4, reap the child and stop on any nonzero raw status."
        ],
        "printf 'one two\\nthree\\n' | ./build/xargs /bin/echo",
        "one two\nthree\n",
        "One absolute executable path; no PATH search, shell, quoting, option parser, batching or parallelism. Each line is one argument; an empty line is an empty argument, empty input runs nothing. Maximum 4096 payload bytes; embedded NUL is rejected. Final unterminated lines run too. Child stdin is /dev/null; stdout, stderr, environment and permissions are inherited. Any child failure stops with status 1. Children may run indefinitely or modify files; this is not a sandbox.",
        "Decode normal exits versus signals from wait status, then add a small explicit maximum for concurrent children."
    ),
    lesson!(
        "dd",
        "Distinguish blocks from read calls",
        "Copy a bounded number of full input blocks with a partial final block.",
        "Streams",
        "Intermediate",
        ["read(0)", "write(1)", "exit(60)"],
        [
            "short reads",
            "block accumulation",
            "bounded parsing",
            "EOF"
        ],
        "A pipe may return fewer bytes than requested without reaching EOF. Fill a 4096-byte block across as many reads as needed before writing it. A final EOF may leave a shorter block, which is still copied exactly. Stop after the requested number of blocks without reading ahead.",
        [
            "Parse a decimal block limit in 0..1024 with the shared bounded parser.",
            "Accumulate short reads until the buffer is full or EOF arrives.",
            "Write only the accumulated bytes, decrement the block budget and repeat."
        ],
        "printf 'hello\\n' | ./build/dd 1",
        "hello\n",
        "Syntax: dd BLOCKS. stdin to stdout only, fixed 4096-byte blocks, maximum 1024 blocks (4 MiB). No if=/of= arguments, seek, conversions or statistics. Redirections are performed by your shell and may overwrite files before this program starts.",
        "Add a configurable block size with checked allocation and explain the difference between short read records and full-block input semantics."
    ),
    lesson!(
        "truncate",
        "Change a file's logical extent",
        "Shrink or extend a real file using ftruncate.",
        "Filesystem",
        "Intermediate",
        ["open(2)", "ftruncate(77)", "close(3)", "exit(60)"],
        [
            "logical size",
            "sparse files",
            "descriptors",
            "destructive side effects"
        ],
        "Parse the new length before opening anything. Open without O_TRUNC so a bad size cannot accidentally empty an existing file, then apply ftruncate to the descriptor. Extending exposes zero-filled bytes; shrinking permanently discards bytes beyond the new end.",
        [
            "Validate a decimal byte length in 0..1073741824.",
            "Open or create the path with owner read/write permissions for new files.",
            "Resize through the descriptor, check the result and close it."
        ],
        "./build/truncate 16 build/extent-demo.bin\n./build/stat build/extent-demo.bin",
        "16\n",
        "Syntax: truncate BYTES PATH, up to 1 GiB logical size. Creates missing files, follows symlinks, preserves existing permission bits and REALLY discards data when shrinking. Use disposable regular files only. New mode 0600 is subject to umask; physical allocation and durability are not guaranteed. No GNU flags or suffixes.",
        "Compare st_size with st_blocks before and after extension; explain why a larger logical file need not occupy that much storage."
    ),
    lesson!(
        "mkfifo",
        "Create a filesystem rendezvous",
        "Create a named pipe for communication between processes.",
        "Filesystem",
        "Intermediate",
        ["mknod(133)", "exit(60)"],
        ["FIFOs", "file type bits", "IPC", "blocking opens"],
        "A FIFO is a named pipe, not an ordinary file containing saved bytes. mknod combines the FIFO file-type bits with owner read/write permission bits. Creation itself does not start a reader or writer; opening the FIFO later may block until its counterpart appears.",
        [
            "Pass one new path and combine S_IFIFO with mode 0600.",
            "Use device number zero, check the creation result and return.",
            "Let two ordinary programs open opposite ends and exchange a byte stream."
        ],
        "./build/mkfifo build/channel-demo\n./build/cat build/channel-demo &\nreader=$!\nprintf 'hello fifo\\n' > build/channel-demo\nwait \"$reader\"\n./build/rm build/channel-demo",
        "hello fifo\n",
        "Creates exactly one new FIFO with mode 0600 subject to umask; existing paths fail. No recursive parents, mode flags or actual I/O in mkfifo itself. Run the recipe in a disposable Linux shell: a missing reader or writer can leave the other blocked, and the FIFO path persists until removed.",
        "Use a nonblocking reader and inspect EAGAIN versus EOF when writers connect and disconnect."
    ),
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catalog_has_unique_complete_buildable_entries() {
        let makefile = include_str!("../Makefile");
        let mut ids = std::collections::HashSet::new();
        assert_eq!(LESSONS.len(), 50);
        for lesson in LESSONS {
            assert!(ids.insert(lesson.id), "duplicate {}", lesson.id);
            assert!(lesson.id.bytes().all(|b| b.is_ascii_lowercase()));
            assert!(
                makefile
                    .lines()
                    .next()
                    .unwrap()
                    .split_whitespace()
                    .any(|s| s == lesson.id)
            );
            assert!(lesson.source.contains("%include \"common.inc\""));
            assert!(!lesson.steps.is_empty());
            assert!(!lesson.limits.is_empty());
        }
    }
    #[test]
    fn search_includes_concepts_and_syscalls() {
        assert!(LESSONS[0].matches("ARGV"));
        assert!(
            LESSONS
                .iter()
                .find(|l| l.id == "ls")
                .unwrap()
                .matches("getdents")
        );
        assert!(!LESSONS[0].matches("nonexistent"));
    }
}
