%include "common.inc"
section .bss
buffer: resb 4096
section .text
main:
    cmp r12, 2
    ja usage
    xor r14d, r14d
    cmp r12, 1
    je .read
    mov rdi, [r13 + 8]
    xor esi, esi                 ; O_RDONLY
    mov eax, SYS_open
    syscall
    test rax, rax
    js fail
    mov r14, rax
.read:
    mov rdi, r14
    lea rsi, [buffer]
    mov edx, 4096
    call read_retry
    test rax, rax
    js fail
    jz .close
    mov rdx, rax
    mov edi, 1
    call write_all
    jmp .read
.close:
    cmp r12, 1
    je .done
    mov rdi, r14
    mov eax, SYS_close
    syscall
    test rax, rax
    js fail
.done:
    xor eax, eax
    ret
