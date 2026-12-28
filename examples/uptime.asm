%include "common.inc"
section .bss
info: resb 112
section .text
main:
    cmp r12, 1
    jne usage
.query:
    lea rdi, [info]
    mov eax, SYS_sysinfo
    syscall
    test rax, rax
    js fail
.display:
    mov rax, [info]            ; first signed long: seconds since boot
    call print_uint
    xor eax, eax
    ret
