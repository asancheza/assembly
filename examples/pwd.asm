%include "common.inc"
section .bss
buffer: resb 4096
section .text
main:
    cmp r12, 1
    jne usage
    lea rdi, [buffer]
    mov esi, 4096
    mov eax, SYS_getcwd
    syscall
    test rax, rax
    js fail
    lea rsi, [buffer]
    lea rdx, [rax - 1]           ; getcwd counts the trailing NUL
    mov edi, 1
    call write_all
    lea rsi, [newline]
    mov edx, 1
    call write_all
    xor eax, eax
    ret
