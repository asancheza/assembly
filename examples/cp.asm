%include "common.inc"
section .bss
buffer: resb 4096
section .text
main:
    cmp r12, 3
    jne usage
    mov rdi, [r13 + 8]
    xor esi, esi
    mov eax, SYS_open
    syscall
    test rax, rax
    js fail
    mov r14, rax
    mov rdi, [r13 + 16]
    mov esi, 193                ; O_WRONLY | O_CREAT | O_EXCL: no overwrite
    mov edx, 420
    mov eax, SYS_open
    syscall
    test rax, rax
    js fail
    mov r15, rax
.read:
    mov rdi, r14
    lea rsi, [buffer]
    mov edx, 4096
    call read_retry
    test rax, rax
    js fail
    jz .close
    mov rdi, r15
    mov rdx, rax
    call write_all
    jmp .read
.close:
    mov rdi, r14
    mov eax, SYS_close
    syscall
    test rax, rax
    js fail
    mov rdi, r15
    mov eax, SYS_close
    syscall
    test rax, rax
    js fail
    xor eax, eax
    ret
