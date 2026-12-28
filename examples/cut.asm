%include "common.inc"
section .bss
input: resb 1
section .text
main:
    cmp r12, 1
    jne usage
    xor r14d, r14d
.read:
    xor edi, edi
    lea rsi, [input]
    mov edx, 1
    call read_retry
    test rax, rax
    js fail
    jz .done
.classify:
    cmp byte [input], 10
    je .newline
    cmp byte [input], 9
    je .skip
    test r14, r14
    jnz .read
.write:
    mov edi, 1
    mov edx, 1
    call write_all
    jmp .read
.skip:
    mov r14d, 1
    jmp .read
.newline:
    xor r14d, r14d
    jmp .write
.done:
    xor eax, eax
    ret
