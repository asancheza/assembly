%include "common.inc"
section .text
main:
    cmp r12, 2
    jne usage
    mov rdi, [r13 + 8]
    mov esi, 0o010600          ; S_IFIFO | owner read/write
    xor edx, edx               ; device number unused for a FIFO
.create:
    mov eax, SYS_mknod
    syscall
    test rax, rax
    js fail
    xor eax, eax
    ret
