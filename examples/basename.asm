%include "common.inc"
section .text
main:
    cmp r12, 2
    jne usage
    mov rsi, [r13 + 8]
    call strlen
    mov r14, rdx
.trim:
    cmp r14, 1
    jbe .find
    cmp byte [rsi + r14 - 1], '/'
    jne .find
    dec r14
    jmp .trim
.find:
    mov r15, r14
    cmp r14, 1
    jne .back
    cmp byte [rsi], '/'
    je .root
.back:
    test r15, r15
    jz .print
    cmp byte [rsi + r15 - 1], '/'
    je .print
    dec r15
    jmp .back
.root:
    xor r15d, r15d
.print:
    mov rdx, r14
    sub rdx, r15
    add rsi, r15
    mov edi, 1
    call write_all
    lea rsi, [newline]
    mov edx, 1
    call write_all
    xor eax, eax
    ret
