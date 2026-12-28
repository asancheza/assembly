%include "common.inc"
section .text
main:
    cmp r12, 2
    ja usage
.loop:
    cmp r12, 1
    je .default
    mov rsi, [r13 + 8]
    call strlen
    jmp .write
.default:
    lea rsi, [answer]
    mov edx, 1
.write:
    mov edi, 1
    call write_all
    lea rsi, [newline]
    mov edx, 1
    call write_all
    jmp .loop
section .rodata
answer: db 'y'
