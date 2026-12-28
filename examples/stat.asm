%include "common.inc"
section .bss
metadata: resb 144
section .text
main:
    cmp r12, 2
    jne usage
.query:
    mov rdi, [r13 + 8]
    lea rsi, [metadata]
    mov eax, SYS_stat
    syscall
    test rax, rax
    js fail
.display:
    mov rax, [metadata + 48]   ; Linux x86-64 struct stat: signed st_size
    test rax, rax
    js fail
    call print_uint
    xor eax, eax
    ret
