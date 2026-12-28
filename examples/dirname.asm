%include "common.inc"
section .rodata
dot: db '.'
slash: db '/'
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
    test r14, r14
    jz .dot
    dec r14
    cmp byte [rsi + r14], '/'
    jne .find
.parent:
    test r14, r14
    jz .root
    cmp byte [rsi + r14 - 1], '/'
    jne .print
    dec r14
    jmp .parent
.dot:
    lea rsi, [dot]
    mov r14d, 1
    jmp .print
.root:
    lea rsi, [slash]
    mov r14d, 1
.print:
    mov rdx, r14
    mov edi, 1
    call write_all
    lea rsi, [newline]
    mov edx, 1
    call write_all
    xor eax, eax
    ret
