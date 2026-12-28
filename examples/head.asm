%include "common.inc"
section .bss
input: resb 1
section .text
main:
    cmp r12, 1
    jne usage
    mov r14d, 10
.read:
    xor edi, edi
    lea rsi, [input]
    mov edx, 1
    call read_retry
    test rax, rax
    js fail
    jz .done
    mov edi, 1
    mov edx, 1
    call write_all
    cmp byte [input], 10
    jne .read
    dec r14
    jnz .read
.done:
    xor eax, eax
    ret
