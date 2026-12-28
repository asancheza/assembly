%include "common.inc"
section .rodata
spaces: times 8 db ' '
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
    cmp byte [input], 9
    je .tab
    inc r14
    and r14, 7
    cmp byte [input], 10
    jne .write
    xor r14d, r14d
.write:
    mov edi, 1
    mov edx, 1
    call write_all
    jmp .read
.tab:
    mov edx, 8
    sub rdx, r14
    xor r14d, r14d
    lea rsi, [spaces]
    mov edi, 1
    call write_all
    jmp .read
.done:
    xor eax, eax
    ret
