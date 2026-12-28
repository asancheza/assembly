%include "common.inc"
section .bss
uts: resb 390
section .text
main:
    cmp r12, 1
    jne usage
    lea rdi, [uts]
    mov eax, SYS_uname
    syscall
    test rax, rax
    js fail
.machine:
    lea rsi, [uts + 260]        ; fifth 65-byte field: machine
    call strlen
    mov edi, 1
    call write_all
.finish:
    lea rsi, [newline]
    mov edx, 1
    call write_all
    xor eax, eax
    ret
