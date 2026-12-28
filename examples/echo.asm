%include "common.inc"
section .text
main:
    mov r14d, 1
.argument:
    cmp r14, r12
    jae .newline
    cmp r14, 1
    je .print
    mov edi, 1
    lea rsi, [space]
    mov edx, 1
    call write_all
.print:
    mov rsi, [r13 + r14*8]
    call strlen
    mov edi, 1
    call write_all
    inc r14
    jmp .argument
.newline:
    mov edi, 1
    lea rsi, [newline]
    mov edx, 1
    call write_all
    xor eax, eax
    ret
