%include "common.inc"
section .text
main:
    cmp r12, 2
    jne usage
    mov rdi, [r13 + 8]
    mov eax, SYS_unlink
    syscall
    test rax, rax
    js fail
    xor eax, eax
    ret
