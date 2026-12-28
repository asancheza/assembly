%include "common.inc"
section .text
main:
    cmp r12, 2
    jne usage
    mov rsi, [r13 + 8]
    cmp byte [rsi], 0
    je usage
    xor r15d, r15d
.digit:
    movzx eax, byte [rsi]
    test al, al
    jz .begin
    sub eax, '0'
    cmp eax, 9
    ja usage
    imul r15, 10
    add r15, rax
    cmp r15, 1000
    ja usage
    inc rsi
    jmp .digit
.begin:
    mov r14d, 1
.number:
    cmp r14, r15
    ja .done
    mov rax, r14
    call print_uint
    inc r14
    jmp .number
.done:
    xor eax, eax
    ret
