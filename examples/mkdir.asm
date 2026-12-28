%include "common.inc"
section .text
main:
    cmp r12, 2
    jne usage
    mov rdi, [r13 + 8]
    mov esi, 493                ; 0755, filtered by umask
    mov eax, SYS_mkdir
    syscall
    test rax, rax
    js fail
    xor eax, eax
    ret
