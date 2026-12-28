%include "common.inc"
section .text
main:
    cmp r12, 2
    jne usage
    mov rdi, [r13 + 8]
    mov esi, 65                 ; O_WRONLY | O_CREAT; never O_TRUNC
    mov edx, 420                ; 0644, filtered by umask
    mov eax, SYS_open
    syscall
    test rax, rax
    js fail
    mov rdi, rax
    mov eax, SYS_close
    syscall
    test rax, rax
    js fail
    xor eax, eax
    ret
