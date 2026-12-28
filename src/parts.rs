use crate::catalog::{Lesson, RUNTIME};
use serde::Serialize;

#[derive(Serialize)]
pub struct Part {
    pub title: &'static str,
    pub explanation: &'static str,
    pub file: String,
    pub start_line: usize,
    pub end_line: usize,
    pub code: String,
}

struct Block {
    title: &'static str,
    from: &'static str,
    until: Option<&'static str>,
    explanation: &'static str,
    runtime: bool,
}

macro_rules! block {
    ($title:literal, $from:literal, $until:expr, $explanation:literal) => {
        Block {
            title: $title,
            from: $from,
            until: $until,
            explanation: $explanation,
            runtime: false,
        }
    };
    (runtime $title:literal, $from:literal, $until:expr, $explanation:literal) => {
        Block {
            title: $title,
            from: $from,
            until: $until,
            explanation: $explanation,
            runtime: true,
        }
    };
}

pub fn for_lesson(lesson: &Lesson) -> Vec<Part> {
    let blocks: &[Block] = match lesson.id {
        "echo" => &[
            block!(
                "Walk the argument pointers",
                "main:",
                Some(".print:"),
                "r14 starts at 1 to skip the executable name. Compare it with argc in r12. Before each argument except the first, write one space. The argv address is in r13; multiplying the index by eight selects a pointer, not a character."
            ),
            block!(
                "Measure and write one argument",
                ".print:",
                Some(".newline:"),
                "Load the string pointer from argv into rsi. strlen returns its byte length in rdx without consuming the pointer. Set rdi to stdout, then call write_all. Increment the argument index and jump back to the loop."
            ),
            block!(
                "Terminate the line and return success",
                ".newline:",
                None,
                "A line feed is byte 10 stored at newline. Write exactly one byte, clear eax to return status zero, then ret to the shared _start wrapper. The complete file is available in Full source."
            ),
        ],
        "true" | "false" => &[
            block!(runtime "Enter without a C runtime", "_start:", Some("mov rdi, rax"), "The kernel enters _start with argc on the stack. We keep argc in r12 and argv in r13, then call the lesson's main label. call saves a return address so main can return with ret."),
            block!(
                "Choose an exit status",
                "main:",
                None,
                "This is the entire command-specific body. true clears eax for status zero; false puts one in eax. Neither prints a word: the shell consumes the numeric status, not stdout."
            ),
            block!(runtime "Hand the status to Linux", "mov rdi, rax", Some("; rdi=fd"), "Back in _start, move the returned value into the first syscall argument, rdi. Put exit's Linux x86-64 number 60 in eax and execute syscall. This ends the process rather than returning to a caller."),
        ],
        "pwd" => &[
            block!(
                "Ask for a bounded pathname",
                "main:",
                Some("lea rsi, [buffer]"),
                "Require no arguments. getcwd receives a destination pointer in rdi and capacity 4096 in rsi. A negative signed result means the kernel could not supply a path; never use it as a length."
            ),
            block!(
                "Remove the string terminator from the length",
                "lea rsi, [buffer]",
                Some("lea rsi, [newline]"),
                "The raw getcwd syscall includes the terminal NUL in its return count. Compute rax - 1 for stdout and pass the buffer address to write_all. Printing the NUL would add an invisible byte to a pipe."
            ),
            block!(
                "Finish the text record",
                "lea rsi, [newline]",
                None,
                "write_all preserves rdi, so it is still stdout. Point rsi at a single LF, set length to one, write it, and return zero."
            ),
        ],
        "cat" => &[
            block!(
                "Choose stdin or open one file",
                "main:",
                Some(".read:"),
                "r14 initially holds descriptor zero, stdin. With one path, open it O_RDONLY and replace r14 with the returned descriptor. Reject extra arguments and negative open results."
            ),
            block!(
                "Copy the bytes actually read",
                ".read:",
                Some(".close:"),
                "read_retry fills at most 4096 bytes. Negative means failure, zero means EOF, and a positive rax is the exact length to write. Do not write the whole capacity: the last chunk may be shorter."
            ),
            block!(
                "Close only the descriptor we own",
                ".close:",
                None,
                "A file opened by this command must be closed and its result checked. Inherited stdin does not belong to this cleanup branch. Return zero only after the operation succeeds."
            ),
        ],
        "head" => &[
            block!(
                "Set the line budget",
                "main:",
                Some(".read:"),
                "Require stdin-only usage and put ten in r14. This is a count of remaining line-feed bytes, not a count of reads."
            ),
            block!(
                "Read and copy a byte",
                ".read:",
                Some("cmp byte [input], 10"),
                "Read one byte. Stop cleanly at EOF and report read failures. Write the byte before classifying it so the tenth line's LF is retained."
            ),
            block!(
                "Stop at the tenth LF",
                "cmp byte [input], 10",
                None,
                "Ordinary bytes jump back without changing the budget. A line feed decrements r14. Reaching zero exits immediately; EOF can also end a short or unterminated input."
            ),
        ],
        "tail" => &[
            block!(
                "Fill a bounded buffer",
                "main:",
                Some(".scan:"),
                "r14 tracks used bytes. Read into buffer + used, reducing the remaining capacity each time. The 65537th byte exists only to detect input above 64 KiB; unsupported input is rejected, not truncated."
            ),
            block!(
                "Position the backward scan",
                ".scan:",
                Some(".back:"),
                "Start at the last stored byte. If it is LF, step past it: a final separator ends a line but does not create an extra empty line. r9 holds the ten-line budget."
            ),
            block!(
                "Find the earlier separator",
                ".back:",
                Some(".found:"),
                "Move the signed index backward. Count LFs until ten earlier separators are found, or the index becomes negative. Test the sign before indexing memory."
            ),
            block!(
                "Write the suffix",
                ".found:",
                None,
                "The byte after the found separator starts the output. If no such separator exists, use offset zero. Write used - offset bytes, preserving the original final newline state."
            ),
        ],
        "wc" => &[
            block!(
                "Initialize a wide counter",
                "main:",
                Some(".read:"),
                "Reject arguments and zero the 64-bit total in r14. A byte count does not need to understand strings, words or UTF-8 characters."
            ),
            block!(
                "Accumulate read lengths",
                ".read:",
                Some(".print:"),
                "Read chunks until EOF. Add only the returned count to r14. The carry flag detects unsigned addition overflow; a negative read is checked before addition."
            ),
            block!(
                "Convert binary to decimal",
                ".print:",
                None,
                "Move the total into rax and call print_uint. That shared helper divides repeatedly by ten to build ASCII digits from right to left, then writes them with LF."
            ),
        ],
        "grep" => &[
            block!(
                "Keep the pattern and result state",
                "main:",
                Some(".read:"),
                "One argv string is the literal pattern. strlen gives its length, saved in rbp. r14 is the current line length. ebx starts at one, meaning no matching line has been found yet."
            ),
            block!(
                "Collect exactly one line",
                ".read:",
                Some(".eof:"),
                "Read a byte, enforce the 8192-byte line bound, and append it. When LF arrives, call match_line and reset the length. The syscall return and capacity are checked before storing."
            ),
            block!(
                "Handle a final line without LF",
                ".eof:",
                Some("match_line:"),
                "EOF can leave a nonempty buffered line that has never been tested. Match it once, then return the remembered status. Empty input contains no lines to match."
            ),
            block!(
                "Compute the searchable payload",
                "match_line:",
                Some(".position:"),
                "r8 starts as the stored length. Exclude one trailing LF, then ensure the pattern fits. Subtract pattern length to obtain the last legal candidate position; an empty pattern is allowed."
            ),
            block!(
                "Compare bytes at each candidate",
                ".position:",
                Some(".matched:"),
                "For each start position, rdx walks the pattern. Equal bytes advance the inner loop; a difference advances the candidate. A full comparison branches to matched, never past the line's bounds."
            ),
            block!(
                "Emit and remember a match",
                ".matched:",
                None,
                "Clear ebx so the process will report success. Write the original line length, including LF if present. Jumping to write_all acts as a tail call: its ret returns to the caller of match_line."
            ),
        ],
        "yes" => &[
            block!(
                "Validate the interface",
                "main:",
                Some(".loop:"),
                "Allow zero or one argument. This command deliberately has no termination counter; use a bounded consumer such as head."
            ),
            block!(
                "Choose the repeated bytes",
                ".loop:",
                Some(".write:"),
                "With an argument, load its address and measure its length. Otherwise point at the single stored 'y'. An empty argument still produces empty lines."
            ),
            block!(
                "Write and repeat",
                ".write:",
                Some("section .rodata"),
                "Write the payload, then LF, then jump back. A slow pipe reader provides backpressure. When its reader closes, default SIGPIPE normally ends the process."
            ),
        ],
        "tee" => &[
            block!(
                "Create a new output file",
                "main:",
                Some(".read:"),
                "Open with O_WRONLY | O_CREAT | O_EXCL and mode 0644. The exclusive flag refuses existing paths. Save the new descriptor in r14."
            ),
            block!(
                "Read the next shared chunk",
                ".read:",
                Some("mov r15, rax"),
                "Read stdin into a fixed buffer. Negative counts fail and zero reaches cleanup. A positive count is how many bytes both destinations must receive."
            ),
            block!(
                "Reload pointers for the second output",
                "mov r15, rax",
                Some(".close:"),
                "Keep the original count in r15. write_all advances rsi and consumes rdx, so reset both before writing the same chunk to stdout. Otherwise the second write could be empty or address the wrong bytes."
            ),
            block!(
                "Check file cleanup",
                ".close:",
                None,
                "Close the created descriptor and report failures. Existing files are protected, but a newly created partial file can remain after an earlier I/O error."
            ),
        ],
        "ls" => &[
            block!(
                "Open a directory descriptor",
                "main:",
                Some(".read:"),
                "Choose '.' or one supplied pathname. O_DIRECTORY asks Linux to reject a nondirectory target. Keep the returned descriptor in r14 for every getdents64 call."
            ),
            block!(
                "Fetch a batch of binary records",
                ".read:",
                Some(".entry:"),
                "getdents64 fills up to 8192 bytes and returns the used count. Retry EINTR, stop at EOF, and compute the batch end pointer. Entries are not fixed-size array elements."
            ),
            block!(
                "Decode one directory entry",
                ".entry:",
                Some(".skip:"),
                "Read the unsigned record length at offset 16 and validate its minimum size and end. The name begins at byte 19. Skip dot-prefixed names; print other NUL-terminated names and LF."
            ),
            block!(
                "Advance by record length",
                ".skip:",
                Some(".close:"),
                "Add d_reclen, not strlen(name), to the record pointer. Continue within this batch, then ask for another batch. Directory enumeration order is not sorted."
            ),
            block!(
                "Release the directory",
                ".close:",
                None,
                "Close the descriptor, check for a negative result, then return zero. The full implementation contains no recursion or metadata lookup."
            ),
        ],
        "touch" => &[
            block!(
                "Select nontruncating creation flags",
                "main:",
                Some("mov eax, SYS_open"),
                "Accept one path. Flags 65 mean O_WRONLY | O_CREAT, deliberately excluding O_TRUNC. Creation mode 420 decimal is octal 0644 and is filtered by umask."
            ),
            block!(
                "Open and validate",
                "mov eax, SYS_open",
                Some("mov rdi, rax"),
                "Ask Linux to create the file if missing or open it without erasing existing content. A negative result is an error, not a descriptor."
            ),
            block!(
                "Close without writing",
                "mov rdi, rax",
                None,
                "Pass the descriptor to close and check the result. No data is written. This intentionally does not implement timestamp updates for existing files."
            ),
        ],
        "mkdir" => &[
            block!(
                "Pass a pathname and a mode",
                "main:",
                Some("mov eax, SYS_mkdir"),
                "Require one path. rdi points to it; rsi contains 493 decimal, octal 0755. umask can remove permission bits from a newly created directory."
            ),
            block!(
                "Create or report failure",
                "mov eax, SYS_mkdir",
                None,
                "Invoke mkdir, test the signed return value, and return success only for a nonnegative result. Missing parents and existing paths are errors; there is no -p behavior."
            ),
        ],
        "rmdir" => &[
            block!(
                "Select one directory name",
                "main:",
                Some("mov eax, SYS_rmdir"),
                "Require exactly one literal pathname. Do not enumerate or delete its children: the emptiness check belongs to the kernel operation."
            ),
            block!(
                "Ask Linux to remove an empty directory",
                "mov eax, SYS_rmdir",
                None,
                "rmdir succeeds only for an empty directory the process is allowed to remove. A negative return is routed to the shared diagnostic. This is destructive, not a trash operation."
            ),
        ],
        "rm" => &[
            block!(
                "Select one name to unlink",
                "main:",
                Some("mov eax, SYS_unlink"),
                "Put the single supplied pathname in rdi. No flags, recursion or confirmation are implemented, so use only a disposable lab file."
            ),
            block!(
                "Remove the directory entry",
                "mov eax, SYS_unlink",
                None,
                "unlink removes a name. An open descriptor or another hard link can keep the file alive. A symlink itself is removed rather than following its target; directories fail."
            ),
        ],
        "cp" => &[
            block!(
                "Open the source",
                "main:",
                Some("mov rdi, [r13 + 16]"),
                "Require two paths, open the source read-only and keep its descriptor in r14. It remains valid while the destination is opened."
            ),
            block!(
                "Create without overwriting",
                "mov rdi, [r13 + 16]",
                Some(".read:"),
                "O_CREAT | O_EXCL atomically refuses an existing destination, even if it is the source. Save the new descriptor in r15. Checking existence in a separate syscall would create a race."
            ),
            block!(
                "Copy with constant memory",
                ".read:",
                Some(".close:"),
                "Repeatedly read source chunks and write exactly their positive lengths to the destination. write_all handles short writes. EOF leads to cleanup rather than an extra empty write."
            ),
            block!(
                "Close both owned descriptors",
                ".close:",
                None,
                "Check each close operation before reporting success. On earlier failure, process exit releases descriptors, but a partially created destination can remain."
            ),
        ],
        "mv" => &[
            block!(
                "Pass the old and new names",
                "main:",
                Some("mov eax, SYS_rename"),
                "Require two paths and load their pointers into the first two syscall argument registers. Unlike cp, the command does not open or read file contents."
            ),
            block!(
                "Rename within one filesystem",
                "mov eax, SYS_rename",
                None,
                "rename changes directory entries atomically within one filesystem and CAN replace an existing destination. EXDEV is reported as failure; there is no copy-and-delete fallback."
            ),
        ],
        "env" => &[
            block!(
                "Find envp on the entry stack",
                "main:",
                Some(".next:"),
                "argv contains argc eight-byte pointers followed by a NULL pointer. Advance by argc*8 + 8 from r13 to reach the environment pointer array."
            ),
            block!(
                "Print the pointed-to string",
                ".next:",
                Some("add r14, 8"),
                "A NULL pointer ends envp. Otherwise strlen measures the NAME=value string, and two writes print it plus LF. Environment output may contain secrets."
            ),
            block!(
                "Advance one pointer",
                "add r14, 8",
                None,
                "Add eight, not the string's length, because r14 points into an array of addresses. Repeat until NULL, then return zero."
            ),
        ],
        "uname" | "hostname" => &[
            block!(
                "Allocate and fill a kernel structure",
                "main:",
                Some("lea rsi, [uts"),
                "The file reserves the full 390-byte Linux utsname structure before main. Pass its address to uname, then reject negative syscall results before reading fields."
            ),
            block!(
                "Select a fixed field offset",
                "lea rsi, [uts",
                Some("lea rsi, [newline]"),
                "uname points to the first field, sysname; hostname adds 65 to select nodename. strlen measures the chosen field's NUL-terminated bytes. These offsets are ABI-specific."
            ),
            block!(
                "Write a line terminator",
                "lea rsi, [newline]",
                None,
                "After writing the field, add LF and return zero. No DNS lookup, hostname mutation or user-space name database is involved."
            ),
        ],
        "id" => &[
            block!(
                "Validate the simplified interface",
                "main:",
                Some("mov eax, SYS_getuid"),
                "This version accepts no arguments and prints only a numeric real UID. It does not attempt username, group or effective-UID lookup."
            ),
            block!(
                "Read the real UID",
                "mov eax, SYS_getuid",
                Some("call print_uint"),
                "getuid needs no arguments and returns a numeric identifier directly in rax. The kernel does not return a username string."
            ),
            block!(
                "Format the identifier",
                "call print_uint",
                None,
                "print_uint converts the unsigned integer into ASCII decimal and writes LF. Return zero after successful output; inspect that helper in Shared runtime for its division loop."
            ),
        ],
        "sleep" => &[
            block!(
                "Require a nonempty duration",
                "main:",
                Some(".digit:"),
                "Require one argument and reject an empty string. Start the numeric accumulator at zero. The timespec buffers in .bss begin fully zeroed."
            ),
            block!(
                "Parse bounded decimal seconds",
                ".digit:",
                Some(".wait:"),
                "Subtract ASCII '0', reject values above nine, multiply the accumulator by ten and add the digit. Check the 86400-second cap after each digit so arithmetic stays bounded."
            ),
            block!(
                "Block in nanosleep",
                ".wait:",
                Some(".interrupted:"),
                "Store seconds in the request's first eight bytes; nanoseconds stay zero initially. Pass a remaining-time buffer. Retry only EINTR; reject other negative results."
            ),
            block!(
                "Resume only the remaining time",
                ".interrupted:",
                None,
                "Copy both seconds and nanoseconds from remaining into request, then retry. Restarting the original full duration after every handled signal would oversleep."
            ),
        ],
        "clear" => &[
            block!(
                "Encode terminal instructions as bytes",
                "sequence:",
                Some("section .text"),
                "ESC is byte 27. The two literal sequences erase the display and move the cursor home. NASM computes their byte count with $ - sequence during assembly."
            ),
            block!(
                "Prepare a normal write",
                "main:",
                Some("mov edi, 1"),
                "Require no arguments, load the sequence address into rsi and its compile-time length into rdx. There is no special kernel screen-erasing syscall here."
            ),
            block!(
                "Let the terminal interpret stdout",
                "mov edi, 1",
                None,
                "Write to descriptor one and return zero. A compatible terminal interprets the bytes; redirecting stdout records them literally instead of clearing a screen."
            ),
        ],
        "printenv" => &[
            block!(
                "Locate the environment array",
                "main:",
                Some(".entry:"),
                "Measure the nonempty requested name into rbp. Compute envp after argv and its NULL terminator, just as in env."
            ),
            block!(
                "Compare a candidate name",
                ".entry:",
                Some(".separator:"),
                "Fetch an environment pointer or stop on NULL. Compare each requested byte; a mismatch advances to the next pointer. Matching a prefix alone is not sufficient."
            ),
            block!(
                "Require '=' and print the value",
                ".separator:",
                Some(".next:"),
                "Check the byte immediately after the name. Only '=' establishes an exact key match. Skip that separator, measure the value and print it; empty values still produce LF."
            ),
            block!(
                "Continue or report absence",
                ".next:",
                None,
                "Advance envp by eight bytes and retry. Exhausting the array returns one without a diagnostic because absence is a normal lookup result."
            ),
        ],
        "arch" => &[
            block!(
                "Fill the complete uname structure",
                "main:",
                Some(".machine:"),
                "Reserve all six 65-byte fields, not just space for the expected machine string. Invoke uname and inspect the signed result."
            ),
            block!(
                "Address the machine field",
                ".machine:",
                Some(".finish:"),
                "Four fields precede machine, so its address is base + 4*65, or 260. Measure and write that NUL-terminated field."
            ),
            block!(
                "Complete the output line",
                ".finish:",
                None,
                "Append LF and return success. Under emulation the process-visible machine field can differ from the physical host architecture."
            ),
        ],
        "date" => &[
            block!(
                "Keep the interface explicit",
                "main:",
                Some(".clock:"),
                "Accept no formatting strings or flags. This date lesson intentionally prints epoch seconds, not a human calendar."
            ),
            block!(
                "Read wall-clock seconds",
                ".clock:",
                Some(".display:"),
                "Set rdi to NULL so time returns its value only in rax. Invoke syscall 201 and reject a negative result in this nonnegative-epoch teaching version."
            ),
            block!(
                "Print the raw representation",
                ".display:",
                None,
                "Send the integer to print_uint. Calendar, locale and timezone formatting would be separate user-space logic, not something write or time adds automatically."
            ),
        ],
        "uptime" => &[
            block!(
                "Choose a read-only query",
                "main:",
                Some(".query:"),
                "Require no arguments. The sysinfo buffer is the full 112-byte Linux x86-64 layout, even though only its first field is used."
            ),
            block!(
                "Let Linux fill the structure",
                ".query:",
                Some(".display:"),
                "Pass the buffer address to sysinfo and check rax for failure before accessing it. The syscall writes several fields at once."
            ),
            block!(
                "Load the first field",
                ".display:",
                None,
                "The first eight bytes hold uptime seconds. Load them into rax and print the number, without pretending to provide load averages or a formatted duration."
            ),
        ],
        "readlink" => &[
            block!(
                "Supply pointer and capacity",
                "main:",
                Some(".length:"),
                "Pass the path in rdi, destination in rsi and capacity in rdx. Unlike open, readlink does not return a file descriptor."
            ),
            block!(
                "Trust the count, not a terminator",
                ".length:",
                Some(".finish:"),
                "A negative return is failure. A full buffer is rejected because it might be truncated. Write only the returned count; readlink does not add NUL."
            ),
            block!(
                "Leave resolution to another operation",
                ".finish:",
                None,
                "Append LF and return zero. A relative or dangling target remains literal link text; this command does not walk the filesystem to canonicalize it."
            ),
        ],
        "link" => &[
            block!(
                "Require two pathnames",
                "main:",
                Some(".paths:"),
                "The source must exist and the destination must be a new name. This is a hard-link lesson, not a symbolic-link or copy operation."
            ),
            block!(
                "Create the second name",
                ".paths:",
                Some(".result:"),
                "Place the two path pointers in rdi and rsi and invoke link. The kernel checks filesystem and permission constraints."
            ),
            block!(
                "Preserve failure semantics",
                ".result:",
                None,
                "Check the signed result. On success both names refer to the same inode, so later content or permission changes affect the same underlying file."
            ),
        ],
        "chmod" => &[
            block!(
                "Validate a three-digit mode",
                "main:",
                Some(".digit:"),
                "Require a mode and path. Measure the mode before indexing it; only exactly three bytes are accepted. Initialize the bit accumulator and digit index."
            ),
            block!(
                "Accumulate base-eight permission bits",
                ".digit:",
                Some(".apply:"),
                "Convert each ASCII digit, reject values above seven, shift the accumulator left three bits and add the digit. Three octal digits supply nine ordinary permission bits."
            ),
            block!(
                "Apply the parsed value",
                ".apply:",
                None,
                "Put the path in rdi and the parsed mode in rsi, then call chmod. This changes real filesystem permissions, so use a disposable file and check errors."
            ),
        ],
        "stat" => &[
            block!(
                "Require one pathname",
                "main:",
                Some(".query:"),
                "The lesson reserves 144 bytes for Linux x86-64 struct stat. This allocation and its field offsets are not portable to another syscall ABI."
            ),
            block!(
                "Fill the metadata buffer",
                ".query:",
                Some(".display:"),
                "Pass the path and buffer pointers to stat. A failed syscall leaves no valid metadata to print, so branch to fail immediately."
            ),
            block!(
                "Read st_size at offset 48",
                ".display:",
                None,
                "Load the signed 64-bit size, reject negative values and format decimal bytes. stat follows symlinks; directory/device sizes need not represent stream content lengths."
            ),
        ],
        "rev" => &[
            block!(
                "Start an empty line buffer",
                "main:",
                Some(".read:"),
                "Require stdin-only usage and clear r14, the number of buffered payload bytes. LF will not be stored in this payload."
            ),
            block!(
                "Collect until a separator or EOF",
                ".read:",
                Some(".line:"),
                "Check read errors and EOF, recognize LF before appending, and enforce the 8192-byte payload bound. The capacity check happens before storing a byte."
            ),
            block!(
                "Keep line boundaries unchanged",
                ".line:",
                Some("reverse:"),
                "At LF, reverse the stored payload and then print LF. At EOF, reverse only the remaining bytes and do not invent a separator. reverse consumes r14 back to zero."
            ),
            block!(
                "Walk the payload backwards",
                "reverse:",
                None,
                "If the count is nonzero, decrement before indexing, print that byte, and repeat. This reverses bytes, so it is not safe as a Unicode character-reversal algorithm."
            ),
        ],
        "tr" => &[
            block!(
                "Read a bounded chunk",
                "main:",
                Some(".convert:"),
                "Check the interface, read up to 4096 bytes and preserve the returned length in r14. Begin the in-place index at zero."
            ),
            block!(
                "Change only ASCII lowercase",
                ".convert:",
                Some(".write:"),
                "Compare each byte with 'a' and 'z' before subtracting 32. Bytes outside the range, including NUL and non-ASCII bytes, remain untouched."
            ),
            block!(
                "Write the transformed payload",
                ".write:",
                None,
                "Write exactly r14 bytes and fetch the next chunk. The transformation has no cross-chunk state, so read boundaries cannot split a logical match."
            ),
        ],
        "cut" => &[
            block!(
                "Keep one bit of line state",
                "main:",
                Some(".classify:"),
                "r14 says whether the first tab has already been encountered. Read bytes until EOF; no whole-line buffer or input-size limit is needed."
            ),
            block!(
                "Distinguish delimiters from payload",
                ".classify:",
                Some(".skip:"),
                "LF resets the state and is printed. Tab enters skip mode. Ordinary bytes print only while skip mode is clear."
            ),
            block!(
                "Reset for the next line",
                ".skip:",
                None,
                "A tab turns skipping on; LF turns it off and uses the ordinary output branch. EOF returns without manufacturing an extra final newline."
            ),
        ],
        "expand" => &[
            block!(
                "Track a bounded column remainder",
                "main:",
                Some(".classify:"),
                "r14 holds the current column modulo eight. Read one byte and check EOF/errors before using it."
            ),
            block!(
                "Copy and update ordinary bytes",
                ".classify:",
                Some(".tab:"),
                "Ordinary bytes increment the remainder, masked with seven. LF resets it to zero. A tab branches before the normal one-byte write."
            ),
            block!(
                "Pad to the next tab stop",
                ".tab:",
                None,
                "Compute 8 - remainder spaces, reset the remainder to zero, and write that many bytes from the eight-space constant. This is byte-column logic, not Unicode display-width handling."
            ),
        ],
        "fold" => &[
            block!(
                "Read without buffering the line",
                "main:",
                Some(".column:"),
                "Keep the current width in r14 and read one byte at a time. EOF does not add any output."
            ),
            block!(
                "Decide whether a wrap is necessary",
                ".column:",
                Some(".character:"),
                "An existing LF takes the reset path. Otherwise, when the width is already forty, write an inserted LF before the new byte. This avoids doubling LF at exactly the width boundary."
            ),
            block!(
                "Update the width",
                ".character:",
                Some(".write:"),
                "A payload byte increments the width; an original LF clears it. These separate paths join at the same byte-output block."
            ),
            block!(
                "Write the pending input byte",
                ".write:",
                None,
                "Reload the input address because writing an inserted LF changed rsi. Emit the original byte and loop. Width counts bytes, so UTF-8 and terminal control effects are deliberately unsupported."
            ),
        ],
        "basename" => &[
            block!(
                "Measure and trim the path",
                "main:",
                Some(".find:"),
                "Measure the literal argument, then remove trailing slashes while retaining a one-byte root. No filesystem call is needed."
            ),
            block!(
                "Locate the component start",
                ".find:",
                Some(".print:"),
                "Scan backward until the preceding byte is a slash or the start is reached. Handle '/' specially so root does not become an empty component."
            ),
            block!(
                "Print a slice without modifying argv",
                ".print:",
                None,
                "The length is trimmed end minus component start. Advance rsi to that start and write the slice, then LF. Empty input produces an empty line."
            ),
        ],
        "dirname" => &[
            block!(
                "Trim trailing separators",
                "main:",
                Some(".find:"),
                "Measure the path and remove trailing slashes without losing root. The operation is lexical; the path does not need to exist."
            ),
            block!(
                "Find the final component boundary",
                ".find:",
                Some(".parent:"),
                "Scan backward for a slash. If none exists, the parent is '.'. Otherwise the slash position supplies the initial parent length."
            ),
            block!(
                "Normalize the parent edge cases",
                ".parent:",
                Some(".print:"),
                "Trim redundant trailing parent slashes. If no parent bytes remain, choose '/'. Paths with no separator use the stored '.' constant instead."
            ),
            block!(
                "Emit the parent slice",
                ".print:",
                None,
                "Write the chosen pointer and length, add LF, and return zero. The implementation does not resolve '..' or follow symlinks."
            ),
        ],
        "seq" => &[
            block!(
                "Require a nonempty bound",
                "main:",
                Some(".digit:"),
                "Accept one decimal argument and initialize the upper bound in r15. The limit of 1000 keeps output deliberately bounded."
            ),
            block!(
                "Parse and validate digits",
                ".digit:",
                Some(".begin:"),
                "Convert ASCII digits, multiply the previous value by ten and add the next digit. Reject invalid bytes and values over 1000 immediately."
            ),
            block!(
                "Iterate through the inclusive bound",
                ".begin:",
                None,
                "Start r14 at one, compare it with r15 before each write, and call print_uint. A zero upper bound produces no output; each generated number gets its own LF."
            ),
        ],
        "sort" => &[
            block!(
                "Fill one bounded arena",
                "main:",
                Some(".split:"),
                "Read into the unused end of a 65537-byte arena. The extra byte detects input over the 65536-byte contract, even when the previous read filled the allowed space exactly. Short reads do not mean EOF."
            ),
            block!(
                "Scan without changing the payload",
                ".split:",
                Some(".record:"),
                "rbx and r12 point to parallel address and length tables. rbp counts records, r15 scans the arena, and r8 marks the current line start. Look for LF, not NUL, so binary payload bytes remain meaningful."
            ),
            block!(
                "Record terminated and final lines",
                ".record:",
                Some(".sort:"),
                "Each LF saves the preceding slice, including empty lines. Move the start past that LF. At EOF save a remaining unterminated payload, but do not invent an empty record after a final LF."
            ),
            block!(
                "Compare adjacent table entries",
                ".sort:",
                Some(".swap:"),
                "Bubble sort shrinks the unsorted suffix after each pass. Load two addresses and two lengths into the comparator. A nonpositive result keeps their order, including equal payloads."
            ),
            block!(
                "Swap metadata, not whole lines",
                ".swap:",
                Some(".output:"),
                "Swap both addresses and both lengths together; otherwise a pointer could acquire another line's size. Increment the pair index and reduce the pass boundary until all records are ordered."
            ),
            block!(
                "Emit normalized records",
                ".output:",
                Some("save_line:"),
                "Walk the reordered tables, writing each exact payload and one LF. An empty input table exits without output. The original arena was never rearranged."
            ),
            block!(
                "Bound the pointer table",
                "save_line:",
                Some("compare_lines:"),
                "Reject record 257 before storing anything past the tables. Save an address computed from arena base plus start offset and a length computed as end minus start. Increment only the record count."
            ),
            block!(
                "Compare bytes as unsigned values",
                "compare_lines:",
                Some(".length:"),
                "Check both lengths before either memory access. jb and ja compare bytes without treating values above 127 as negative. Continue only while bytes are equal."
            ),
            block!(
                "Break prefix ties by length",
                ".length:",
                None,
                "If the common prefix matched, the shorter record sorts first. Return -1, zero or one in eax; the caller interprets that signed result rather than relying on flags surviving the call."
            ),
        ],
        "uniq" => &[
            block!(
                "Distinguish empty history from an empty line",
                "main:",
                Some(".read:"),
                "r14 counts current payload bytes, r15 is the previous length, and ebp records whether a previous line exists. A zero previous length alone cannot distinguish the first line from an earlier empty line."
            ),
            block!(
                "Collect a bounded payload",
                ".read:",
                Some(".line:"),
                "Read bytes until LF or EOF, checking failures first. Test LF before the capacity check so a payload of exactly 8192 bytes can still be terminated. NUL is ordinary payload data."
            ),
            block!(
                "Handle record boundaries",
                ".line:",
                Some("compare_and_emit:"),
                "Every LF triggers a comparison, including for empty lines. EOF triggers one only when payload bytes remain. The helper resets r14 after each record, so a final LF never creates an extra blank line."
            ),
            block!(
                "Compare length before bytes",
                "compare_and_emit:",
                Some(".emit:"),
                "A first line or changed length must be emitted. Otherwise compare exactly r14 bytes; matching lengths make an empty comparison a valid duplicate. Equal adjacent records skip output."
            ),
            block!(
                "Write one changed record",
                ".emit:",
                Some(".remember:"),
                "Emit the current payload and one LF. This intentionally normalizes an unterminated final record; the comparison itself excludes the input newline."
            ),
            block!(
                "Remember the emitted bytes",
                ".remember:",
                None,
                "cld selects forward string operations. rep movsb copies rcx bytes from rsi to rdi while advancing both pointers. Save the length, set the presence flag and reset the next line's counter."
            ),
        ],
        "hexdump" => &[
            block!(
                "Keep separate input and output buffers",
                "main:",
                Some(".read:"),
                "r12 points to binary input, r13 to a 48-byte output row, and rbx to the hexadecimal lookup table. r14 counts input bytes currently represented in that row."
            ),
            block!(
                "Preserve a partial row across reads",
                ".read:",
                Some(".encode:"),
                "Read up to 4096 bytes, saving the actual count in rbp and resetting only the chunk index r15. Do not clear r14 here: a short previous chunk may have left an incomplete output row."
            ),
            block!(
                "Convert a byte into two nibbles",
                ".encode:",
                Some(".flush:"),
                "Shift by four to select the high nibble and mask with fifteen for the low nibble. Index the digit table twice. Three output positions belong to each input byte: two digits and a separator."
            ),
            block!(
                "Flush exactly sixteen bytes",
                ".flush:",
                Some(".eof:"),
                "A complete row occupies 48 output bytes. Replace its last space with LF, write the row and clear its byte count. Resume the current input chunk before requesting another."
            ),
            block!(
                "Finish a partial final row",
                ".eof:",
                None,
                "If a partial row exists, its output length is three times the byte count. Replace the final separator with LF and write only that slice. Empty input and exact full rows need no extra newline."
            ),
        ],
        "strings" => &[
            block!(
                "Reserve only the minimum prefix",
                "main:",
                Some(".read:"),
                "The four-byte prefix is the only run-specific storage. ebx is a saturating state: zero through three buffered bytes, or four meaning this run is already being emitted."
            ),
            block!(
                "Carry run state through chunks",
                ".read:",
                Some(".classify:"),
                "Read up to 4096 bytes and track the actual count separately from the index. Keep ebx and the prefix intact so a printable run can span any number of reads."
            ),
            block!(
                "Classify printable ASCII",
                ".classify:",
                Some(".prefix:"),
                "Accept inclusive byte values 32 through 126. Everything else ends the run. Once ebx reaches four, branch directly to streaming instead of growing an unbounded counter."
            ),
            block!(
                "Delay output until the fourth byte",
                ".prefix:",
                Some(".boundary:"),
                "Before the threshold, store bytes in the small prefix. When the fourth arrives, emit all four together. Later printable bytes are written directly from the input buffer."
            ),
            block!(
                "Advance or finish at EOF",
                ".boundary:",
                Some("finish_run:"),
                "A separator finishes any emitted run and clears its state. Advance the chunk index, then continue reading. EOF also calls the same finish helper so a final printable run gets LF."
            ),
            block!(
                "Discard short runs without output",
                "finish_run:",
                None,
                "Only state four means any bytes reached stdout. Add LF for that state; states zero through three return silently, discarding a prefix shorter than the minimum."
            ),
        ],
        "readelf" => &[
            block!(
                "Open one executable candidate",
                "main:",
                Some(".read:"),
                "Require a single path, open it read-only and preserve the returned descriptor in r14. r15 starts at zero as the count of header bytes already collected."
            ),
            block!(
                "Accumulate a complete header",
                ".read:",
                Some(".validate:"),
                "Read into header plus the collected count, requesting only the remaining space. A short positive read continues; EOF before 64 bytes rejects the unsupported input instead of decoding uninitialized storage."
            ),
            block!(
                "Validate before interpreting offsets",
                ".validate:",
                Some(".close:"),
                "Check ELF magic, 64-bit class, little-endian data, both version fields, machine 62 and header size 64. These checks justify the field widths and byte interpretation used below, not the validity of the entire executable."
            ),
            block!(
                "Close the descriptor after reading",
                ".close:",
                Some(".type:"),
                "The header is now in private memory, so no file descriptor is needed for decoding. Check close's result rather than silently reporting success after an operational error."
            ),
            block!(
                "Decode a sixteen-bit type",
                ".type:",
                Some(".entry:"),
                "Write the label, then load the unsigned two-byte e_type field at offset 16 using movzx. print_uint expects a value in rax and supplies its own newline."
            ),
            block!(
                "Decode a sixty-four-bit address",
                ".entry:",
                Some(".headers:"),
                "e_entry is eight bytes at offset 24. A full rax load preserves the address width. The output is decimal metadata, not machine-code disassembly or a promise the entry is executable."
            ),
            block!(
                "Read the raw program-header count",
                ".headers:",
                None,
                "Load the two-byte e_phnum field at offset 56. This deliberately reports the raw header value without following section zero for ELF extended numbering, then returns success."
            ),
        ],
        "cmp" => &[
            block!(
                "Map and retain both file slices",
                "main:",
                Some(".bounds:"),
                "Save the second path before replacing the initial argument registers. map_file returns an address in rax and length in rdx; keep both pairs in r12/r14 and r13/r15 for comparison and cleanup."
            ),
            block!(
                "Never read beyond the shorter mapping",
                ".bounds:",
                Some(".lengths:"),
                "Use an unsigned conditional move to compute the smaller length. Check the index against that bound before touching either address. A zero length avoids dereferencing the unmapped empty-file representation."
            ),
            block!(
                "Distinguish a prefix from equality",
                ".lengths:",
                Some(".cleanup:"),
                "Matching common bytes do not imply equal files: their complete lengths must match too. Save zero for equality or one for a difference. This quiet implementation does not write comparison output."
            ),
            block!(
                "Release both mappings",
                ".cleanup:",
                Some("map_file:"),
                "Pass each mapping's original address and length to unmap_file, then return the saved comparison status in eax. Length, not address zero, indicates whether an empty file needs cleanup."
            ),
            block!(
                "Open without waiting on a FIFO",
                "map_file:",
                Some(".stat:"),
                "O_RDONLY plus O_NONBLOCK permits regular-file access but avoids waiting for a writer if the supplied path is a FIFO. Preserve the descriptor in r8; fstat will decide whether this file type is supported."
            ),
            block!(
                "Validate type and logical size",
                ".stat:",
                Some(".map:"),
                "fstat fills the Linux x86-64 metadata layout. Mask st_mode at offset 24 to require a regular file, then bound st_size at offset 48 to 64 MiB. A zero length takes the no-mapping branch."
            ),
            block!(
                "Pass all six mmap arguments",
                ".map:",
                Some(".empty:"),
                "Request any address in rdi, length in rsi, PROT_READ in rdx, MAP_PRIVATE in r10, the descriptor in r8 and offset zero in r9. The fourth syscall argument is r10, not the C ABI's rcx."
            ),
            block!(
                "Keep the mapping after closing its descriptor",
                ".empty:",
                Some("unmap_file:"),
                "An empty file returns a zero address/length pair. Save that pair or the mapping result across close using the stack. Closing a descriptor does not invalidate an existing mmap region."
            ),
            block!(
                "Skip empty mappings during cleanup",
                "unmap_file:",
                Some("cmp_error:"),
                "munmap requires a nonzero length. Skip it for empty files and check it for every real region. This helper preserves the saved comparison status and both address/length pairs."
            ),
            block!(
                "Separate differences from operational errors",
                "cmp_error:",
                None,
                "Reuse the shared direct diagnostic writer but choose status two. A quiet difference returns one without a diagnostic; malformed input, unsupported files and mapping or cleanup failures must not look like a comparison result."
            ),
        ],
        "xargs" => &[
            block!(
                "Construct argv and preserve envp",
                "main:",
                Some(".read:"),
                "Require an absolute executable path. The child's argv contains that path, the line buffer and a zero-filled NULL slot. envp begins after argc argv pointers plus their NULL terminator on the original stack."
            ),
            block!(
                "Read one literal argument",
                ".read:",
                Some(".launch:"),
                "Treat every LF-delimited line as one argument, including spaces and shell metacharacters. Reject embedded NUL because execve strings are NUL-terminated. Reserve a separate terminator byte beyond the 4096-byte payload limit."
            ),
            block!(
                "Handle empty records and final EOF",
                ".launch:",
                Some("run_child:"),
                "Each LF launches even an empty payload, then resets the line counter. At EOF launch only a remaining unterminated payload. No input means no child process."
            ),
            block!(
                "Branch on fork's two returns",
                "run_child:",
                Some(".wait:"),
                "Terminate the argument string before forking. A negative result is an error, zero identifies the child, and a positive result is the child's PID in the parent. Keep that PID in r15 for an exact wait."
            ),
            block!(
                "Reap the specific child before continuing",
                ".wait:",
                Some(".child:"),
                "wait4 receives the saved PID, a status pointer, zero options and no rusage destination. Retry EINTR. Raw status zero means normal exit zero; every other status stops this simplified runner after the child has been reaped."
            ),
            block!(
                "Redirect only the child's stdin",
                ".child:",
                Some(".exec:"),
                "Open /dev/null, duplicate its descriptor onto stdin and close the extra descriptor when needed. The child cannot consume the parent's remaining input records. stdout and stderr stay inherited."
            ),
            block!(
                "Replace the child process image",
                ".exec:",
                None,
                "Pass the executable path, constructed argv and inherited environment to execve. Success never returns to these instructions. A return means failure and must terminate the child rather than accidentally entering the parent's loop."
            ),
        ],
        "dd" => &[
            block!(
                "Parse a bounded block budget",
                "main:",
                Some(".block:"),
                "Require one decimal count, pass a maximum of 1024 in r8 to parse_uint, and retain the result in r14. Zero is meaningful: it must exit without consuming input."
            ),
            block!(runtime "Reuse overflow-checked decimal parsing", "parse_uint:", Some("; Fatal helpers"), "The shared helper rejects empty strings and nondecimal bytes, multiplies the accumulated value by ten with an overflow check, adds the next digit and checks the caller's bound after every step. It returns the value in rax."),
            block!(
                "Begin a fresh block",
                ".block:",
                Some(".fill:"),
                "Check the remaining budget before reading anything. Reset r15 to zero only when beginning another block; short reads will accumulate into this same counter."
            ),
            block!(
                "Fill the unused buffer suffix",
                ".fill:",
                Some(".write:"),
                "Read into buffer plus r15 and request 4096 minus r15 bytes. A positive short read advances the count and loops. EOF is distinct: it may leave a partial block that still needs output."
            ),
            block!(
                "Write full or final partial blocks",
                ".write:",
                None,
                "Write exactly r15 bytes, spend one block of the budget and start again. EOF with zero accumulated bytes exits without writing. Stopping at the budget never reads ahead into another block."
            ),
        ],
        "truncate" => &[
            block!(
                "Validate before opening the destination",
                "main:",
                Some(".open:"),
                "Accept length and path, cap the logical length at one GiB, and parse before any filesystem change. Keep the validated length in r15 while open returns the descriptor."
            ),
            block!(runtime "Reject invalid and excessive lengths", "parse_uint:", Some("; Fatal helpers"), "The shared parser requires at least one decimal digit, checks multiplication and addition, and compares each accumulated value with the bound in r8. A malformed length exits before a file can be created or resized."),
            block!(
                "Avoid truncating as a side effect of open",
                ".open:",
                Some(".resize:"),
                "Use O_WRONLY and O_CREAT but not O_TRUNC. O_NONBLOCK avoids waiting for a reader on an unsupported FIFO path. New files request owner read/write permissions, further restricted by umask."
            ),
            block!(
                "Resize through the descriptor",
                ".resize:",
                Some(".close:"),
                "Pass the open descriptor and validated byte length to ftruncate. Shrinking destroys data beyond EOF; extending creates zero-readable bytes without promising physical allocation."
            ),
            block!(
                "Check close before returning",
                ".close:",
                None,
                "Close the descriptor and check its result. Only then return zero. The command prints nothing on success, so inspect the result with the separate stat lesson."
            ),
        ],
        "mkfifo" => &[
            block!(
                "Combine file-type and permission bits",
                "main:",
                Some(".create:"),
                "Require one path. Octal 010000 selects a FIFO and 0600 requests owner read/write permissions. Device number zero is unused for this file type; no ordinary file contents are created."
            ),
            block!(
                "Create a named communication endpoint",
                ".create:",
                None,
                "mknod creates the FIFO or returns a negative errno, such as an existing path. Creation does not wait for a peer; later blocking opens by readers and writers are the rendezvous."
            ),
        ],
        id => panic!("missing guided walkthrough for {id}"),
    };
    blocks
        .iter()
        .map(|block| {
            let source = if block.runtime {
                RUNTIME
            } else {
                lesson.source
            };
            let lines: Vec<_> = source.lines().collect();
            let start = lines
                .iter()
                .position(|line| line.trim_start().starts_with(block.from))
                .unwrap_or_else(|| panic!("{}: missing start marker {}", lesson.id, block.from));
            let end = match block.until {
                Some(marker) => {
                    start
                        + 1
                        + lines[start + 1..]
                            .iter()
                            .position(|line| line.trim_start().starts_with(marker))
                            .unwrap_or_else(|| panic!("{}: missing end marker {marker}", lesson.id))
                }
                None => lines.len(),
            };
            Part {
                title: block.title,
                explanation: block.explanation,
                file: if block.runtime {
                    "examples/common.inc".into()
                } else {
                    format!("examples/{}.asm", lesson.id)
                },
                start_line: start + 1,
                end_line: end,
                code: lines[start..end].join("\n"),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_lesson_has_small_explained_fragments_from_its_real_source() {
        for lesson in crate::catalog::LESSONS {
            let parts = for_lesson(lesson);
            assert!(parts.len() >= 2, "{}", lesson.id);
            for part in parts {
                assert!(!part.code.is_empty(), "{}: {}", lesson.id, part.title);
                assert!(
                    part.code.lines().count() <= 35,
                    "{}: {} is not a small fragment",
                    lesson.id,
                    part.title
                );
                assert!(part.explanation.len() > 60);
                let original = if part.file.ends_with("common.inc") {
                    RUNTIME
                } else {
                    lesson.source
                };
                assert_eq!(
                    original
                        .lines()
                        .skip(part.start_line - 1)
                        .take(part.end_line - part.start_line + 1)
                        .collect::<Vec<_>>()
                        .join("\n"),
                    part.code
                );
            }
        }
    }
}
