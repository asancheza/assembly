%include "common.inc"
section .text
main:
    cmp r12, 3
    jne usage
.paths:
    mov rdi, [r13 + 8]
    mov rsi, [r13 + 16]
    mov eax, SYS_link
    syscall
.result:
    test rax, rax
    js fail
    xor eax, eax
    ret
