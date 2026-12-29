use crate::catalog::Lesson;
use serde::Serialize;

pub const C_RUNTIME: &str = include_str!("../examples/c/common.h");
pub const C_NOTES: &str = "These are compilable C equivalents of the teaching commands, not GNU implementations or instruction-for-instruction translations. They preserve the documented input limits and side effects. common.h contains checked I/O, decimal conversion and bounded parsing; strlen, memcpy and memcmp operate in user space, not through syscalls. syscall(SYS_name, ...) is libc's generic syscall wrapper: it returns -1 and sets errno instead of exposing the assembly ABI's negative errno. The wrapper rearranges C function arguments into kernel argument registers: the C calling convention is not the syscall ABI. C startup and returning from main involve libc and can add loader calls and exit_group. Generated ELF layouts and addresses differ too. The map describes the assembly command's calls, not the C process's complete trace. Run only on Linux x86-64, in the same disposable lab.";
pub const ABI_NOTES: &str = "Linux x86-64 only. rax selects the syscall number; arguments use rdi, rsi, rdx, r10, r8, r9. The syscall instruction clobbers rcx and r11. Raw failures return a negative errno in rax. The entries below describe the calls used by this lesson, including shared I/O and exit helpers; they are not an execution order or a complete strace. Loops repeat calls and branches may skip them. Error examples are not exhaustive.";

#[derive(Debug, Serialize)]
pub struct Syscall {
    pub name: &'static str,
    pub number: u32,
    pub purpose: &'static str,
    pub arguments: &'static [&'static str],
    pub result: &'static str,
    pub errors: &'static str,
}

macro_rules! call {
    ($name:literal, $number:literal, $purpose:literal, [$($arg:literal),*], $result:literal, $errors:literal) => {
        Syscall { name: $name, number: $number, purpose: $purpose,
            arguments: &[$($arg),*], result: $result, errors: $errors }
    };
}

pub static SYSCALLS: &[Syscall] = &[
    call!(
        "read",
        0,
        "Move bytes from a descriptor into user memory.",
        [
            "rdi: input fd (often 0 / stdin)",
            "rsi: writable buffer address",
            "rdx: maximum byte count"
        ],
        "rax: bytes read; 0 means EOF. A short read is valid.",
        "EINTR: retry in read_retry. Other errors exit 1; cmp has its own status-2 errors."
    ),
    call!(
        "write",
        1,
        "Move user-space bytes to stdout, stderr or an opened file.",
        [
            "rdi: output fd (1 / stdout, 2 / stderr, or file)",
            "rsi: byte buffer address",
            "rdx: byte count"
        ],
        "rax: bytes written, possibly fewer than requested.",
        "write_all retries EINTR and advances after partial writes; zero progress or other errors exit 1. Fatal diagnostics use a best-effort direct write. SIGPIPE can terminate the process."
    ),
    call!(
        "open",
        2,
        "Resolve a pathname and obtain a file descriptor.",
        [
            "rdi: NUL-terminated pathname",
            "rsi: flags; inspect the C/assembly source for this lesson's exact combination",
            "rdx: creation mode when O_CREAT is set, filtered by umask"
        ],
        "rax: nonnegative fd, including possibly 0.",
        "Examples: ENOENT, EACCES, EEXIST with O_EXCL. Operational errors exit 1, or 2 in cmp. Some paths, especially FIFOs, can block unless O_NONBLOCK applies."
    ),
    call!(
        "close",
        3,
        "Release an opened descriptor.",
        ["rdi: fd"],
        "rax: 0 on success.",
        "Examples: EBADF, EIO, EINTR. These lessons report an error rather than blindly retrying close, which could target a reused descriptor."
    ),
    call!(
        "stat",
        4,
        "Read metadata for a pathname, following symlinks.",
        [
            "rdi: NUL-terminated pathname",
            "rsi: writable 144-byte Linux x86-64 stat structure"
        ],
        "rax: 0; st_size is at byte offset 48 in the output structure.",
        "Examples: ENOENT, EACCES. stat reports failure for a negative file size too."
    ),
    call!(
        "fstat",
        5,
        "Inspect an already opened file before mapping it.",
        [
            "rdi: fd",
            "rsi: writable 144-byte Linux x86-64 stat structure"
        ],
        "rax: 0; cmp reads st_mode at +24 and st_size at +48.",
        "cmp exits 2 on syscall failure, a non-regular file or a size above 64 MiB."
    ),
    call!(
        "mmap",
        9,
        "Map regular-file bytes into the process address space.",
        [
            "rdi: NULL / let the kernel choose an address",
            "rsi: nonzero file length",
            "rdx: PROT_READ (1)",
            "r10: MAP_PRIVATE (2)",
            "r8: file descriptor",
            "r9: file offset (0)"
        ],
        "rax: mapping address. cmp skips mmap for empty files.",
        "Examples: ENOMEM, EACCES, EINVAL cause cmp status 2. MAP_PRIVATE is not a snapshot: concurrent truncation can cause SIGBUS while reading."
    ),
    call!(
        "munmap",
        11,
        "Release a file mapping after comparison.",
        ["rdi: mapping address", "rsi: mapped length"],
        "rax: 0 on success.",
        "EINVAL or another failure gives cmp status 2; empty files have no mapping to release."
    ),
    call!(
        "dup2",
        33,
        "Replace the child's stdin with /dev/null.",
        ["rdi: fd opened for /dev/null", "rsi: target fd (0)"],
        "rax: target fd (0). The previous target is closed atomically if necessary.",
        "Examples: EBADF, EINTR. xargs reports failure; the child never continues to execve after a failed redirect."
    ),
    call!(
        "nanosleep",
        35,
        "Suspend execution for the requested interval.",
        [
            "rdi: timespec { seconds, nanoseconds } address",
            "rsi: remaining timespec address"
        ],
        "rax: 0 when the interval has elapsed.",
        "EINTR: copy the remaining interval into the request and retry. Other errors exit 1."
    ),
    call!(
        "fork",
        57,
        "Create a child with copied memory and inherited descriptors.",
        [],
        "rax: child PID in parent, 0 in child. Both continue after the same call.",
        "Examples: EAGAIN, ENOMEM. xargs exits 1 if no child can be created."
    ),
    call!(
        "execve",
        59,
        "Replace the child image with an absolute executable.",
        [
            "rdi: absolute executable pathname",
            "rsi: NULL-terminated argv pointer array",
            "rdx: inherited NULL-terminated envp array"
        ],
        "Does not return on success. A return means failure.",
        "Examples: ENOENT, EACCES, ENOEXEC. xargs's child reports failure; its parent reaps it and stops. No shell or PATH search is used."
    ),
    call!(
        "exit",
        60,
        "Finish this single-threaded assembly process.",
        ["rdi: status; the shell observes the low 8 bits"],
        "Never returns. _start passes main's result here.",
        "No returned error. Status conventions belong to the utility: false=1, grep/printenv=1 for absence, cmp=1 different/2 error, usage=2."
    ),
    call!(
        "wait4",
        61,
        "Reap the particular child before reusing its argument buffer.",
        [
            "rdi: child PID",
            "rsi: writable int status address",
            "rdx: options (0 / blocking)",
            "r10: NULL / no resource-usage output"
        ],
        "rax: reaped PID. The status memory contains encoded exit/signal information, not just an exit code.",
        "EINTR: retry. Other errors or any nonzero raw child status stop xargs with status 1."
    ),
    call!(
        "uname",
        63,
        "Read kernel and machine identity, not a configuration file.",
        ["rdi: writable 390-byte Linux utsname structure"],
        "rax: 0; sysname at +0, nodename at +65, machine at +260, each a 65-byte field.",
        "A negative errno exits 1. The chosen field depends on uname, hostname or arch."
    ),
    call!(
        "ftruncate",
        77,
        "Change a file's logical length without resetting it on open.",
        [
            "rdi: writable fd",
            "rsi: requested byte length (0..1 GiB in this lesson)"
        ],
        "rax: 0. Shrinking destroys tail data; extension reads as zero bytes.",
        "Examples: EINVAL, EFBIG, EACCES. The lesson exits 1. Sparse allocation is filesystem-dependent; this does not guarantee physical disk allocation."
    ),
    call!(
        "getcwd",
        79,
        "Ask the kernel for the working directory.",
        ["rdi: writable path buffer", "rsi: buffer size (4096)"],
        "rax: byte count INCLUDING the NUL terminator; pwd writes count minus one, then LF.",
        "Examples: ERANGE, ENOENT. A raw syscall differs from libc getcwd, whose return type is a pointer."
    ),
    call!(
        "rename",
        82,
        "Move a directory entry on the same filesystem.",
        ["rdi: old pathname", "rsi: new pathname"],
        "rax: 0 on success.",
        "Examples: EXDEV, ENOENT, EACCES. Can replace an existing destination; no cross-filesystem copy fallback."
    ),
    call!(
        "mkdir",
        83,
        "Create one directory.",
        ["rdi: pathname", "rsi: mode 0755, filtered by umask"],
        "rax: 0 on success.",
        "Examples: EEXIST, ENOENT for a missing parent, EACCES. No recursive parent creation."
    ),
    call!(
        "rmdir",
        84,
        "Remove one empty directory.",
        ["rdi: pathname"],
        "rax: 0 on success.",
        "Examples: ENOTEMPTY, ENOTDIR, ENOENT. No recursive deletion."
    ),
    call!(
        "link",
        86,
        "Create a second hard-link name for the same inode.",
        ["rdi: existing pathname", "rsi: new pathname"],
        "rax: 0 on success.",
        "Examples: EEXIST, EXDEV, EPERM. Not a symlink and not a byte copy."
    ),
    call!(
        "unlink",
        87,
        "Remove one filesystem name.",
        ["rdi: pathname"],
        "rax: 0 on success; open descriptors and other hard links can keep data alive.",
        "Examples: ENOENT, EISDIR, EACCES. This rm never recurses."
    ),
    call!(
        "readlink",
        89,
        "Copy a symlink's target bytes without following it.",
        [
            "rdi: symlink pathname",
            "rsi: writable target buffer",
            "rdx: capacity (4096)"
        ],
        "rax: bytes copied, with NO NUL terminator. The lesson adds LF.",
        "Examples: EINVAL, ENOENT. A result equal to capacity may be truncated and is reported as an error."
    ),
    call!(
        "chmod",
        90,
        "Change permission bits for a pathname.",
        [
            "rdi: pathname",
            "rsi: three validated octal digits decoded to a mode"
        ],
        "rax: 0 on success.",
        "Examples: EPERM, ENOENT, EACCES. The path is followed; no recursive operation or symbolic modes."
    ),
    call!(
        "sysinfo",
        99,
        "Obtain kernel statistics in a binary structure.",
        ["rdi: writable 112-byte Linux x86-64 sysinfo structure"],
        "rax: 0. uptime reads the first signed long: seconds since boot.",
        "A negative errno exits 1; only uptime is displayed, not load averages or memory statistics."
    ),
    call!(
        "getuid",
        102,
        "Read the real numeric user ID.",
        [],
        "rax: real UID; no username lookup and no group list.",
        "This Linux syscall is always successful; decimal formatting and output can still fail."
    ),
    call!(
        "mknod",
        133,
        "Create a named FIFO, not a device, in this lesson.",
        [
            "rdi: new pathname",
            "rsi: S_IFIFO | 0600, filtered by umask",
            "rdx: device number (0 / unused for FIFO)"
        ],
        "rax: 0. Data transfer happens later through separately opened descriptors.",
        "Examples: EEXIST, EACCES, ENOENT. The pathname persists until removed; FIFO readers/writers may block waiting for the other end."
    ),
    call!(
        "time",
        201,
        "Read Unix epoch seconds.",
        ["rdi: NULL / no additional memory output"],
        "rax: seconds since 1970-01-01 UTC, not formatted local time.",
        "A negative result exits 1. Calendar/timezone conversion is not part of this lesson."
    ),
    call!(
        "getdents64",
        217,
        "Read variable-length directory entries into a byte buffer.",
        [
            "rdi: opened directory fd",
            "rsi: writable entry buffer",
            "rdx: capacity (8192)"
        ],
        "rax: bytes returned; 0 means end of directory. d_reclen is at +16 and d_name at +19 in each record.",
        "EINTR: retry. Other errors or invalid record bounds exit 1. ls skips names starting with '.' and does not sort."
    ),
];

pub fn for_lesson(lesson: &Lesson) -> Vec<&'static Syscall> {
    lesson
        .syscalls
        .iter()
        .map(|label| {
            SYSCALLS
                .iter()
                .find(|call| *label == format!("{}({})", call.name, call.number))
                .expect("every lesson syscall must have an authored contract")
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_lesson_has_c_source_and_matching_syscall_contracts() {
        for lesson in crate::catalog::LESSONS {
            assert!(lesson.c_source.starts_with("#include \"common.h\""));
            assert!(lesson.c_source.contains("int main("));
            let calls = for_lesson(lesson);
            assert_eq!(calls.len(), lesson.syscalls.len());
            for call in calls {
                assert!(
                    crate::catalog::RUNTIME.lines().any(|line| {
                        let mut tokens = line.split_whitespace();
                        tokens.next() == Some(format!("SYS_{}", call.name).as_str())
                            && tokens.next() == Some("equ")
                            && tokens.next() == Some(call.number.to_string().as_str())
                    }),
                    "wrong Linux x86-64 number for {}",
                    call.name
                );
            }
        }
    }
}
