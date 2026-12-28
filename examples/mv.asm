%include "common.inc"
section .text
main:
    cmp r12, 3
    jne usage
    mov rdi, [r13 + 8]
    mov rsi, [r13 + 16]
    mov eax, SYS_rename
    syscall                     ; same filesystem only; CAN replace a destination
    test rax, rax
    js fail
    xor eax, eax
    ret
