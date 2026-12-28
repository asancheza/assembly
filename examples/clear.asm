%include "common.inc"
section .rodata
sequence: db 27, '[2J', 27, '[H'
sequence_len equ $ - sequence
section .text
main:
    cmp r12, 1
    jne usage
    lea rsi, [sequence]
    mov edx, sequence_len
    mov edi, 1
    call write_all
    xor eax, eax
    ret
