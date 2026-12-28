%include "common.inc"
section .text
main:
    cmp r12, 1
    jne usage
    mov eax, SYS_getuid
    syscall
    call print_uint
    xor eax, eax
    ret
