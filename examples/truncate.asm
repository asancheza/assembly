%include "common.inc"
section .text
main:
    cmp r12, 3
    jne usage
    mov rsi, [r13 + 8]
    mov r8d, 1073741824         ; cap the logical length at one GiB
    call parse_uint
    mov r15, rax
.open:
    mov rdi, [r13 + 16]
    mov esi, 2113              ; O_WRONLY | O_CREAT | O_NONBLOCK, not O_TRUNC
    mov edx, 0o600
    mov eax, SYS_open
    syscall
    test rax, rax
    js fail
    mov r14, rax
.resize:
    mov rdi, r14
    mov rsi, r15
    mov eax, SYS_ftruncate
    syscall
    test rax, rax
    js fail
.close:
    mov rdi, r14
    mov eax, SYS_close
    syscall
    test rax, rax
    js fail
    xor eax, eax
    ret
