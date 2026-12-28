%include "common.inc"
section .text
main:
    cmp r12, 3
    jne usage
    mov rsi, [r13 + 8]
    call strlen
    cmp rdx, 3
    jne usage
    xor r14d, r14d
    xor r8d, r8d
.digit:
    movzx eax, byte [rsi + r8]
    sub eax, '0'
    cmp eax, 7
    ja usage
    shl r14d, 3                ; multiply octal accumulator by eight
    add r14d, eax
    inc r8
    cmp r8, 3
    jb .digit
.apply:
    mov rdi, [r13 + 16]
    mov rsi, r14
    mov eax, SYS_chmod
    syscall
    test rax, rax
    js fail
    xor eax, eax
    ret
