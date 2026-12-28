%include "common.inc"
section .bss
request: resq 2
remaining: resq 2
section .text
main:
    cmp r12, 2
    jne usage
    mov rsi, [r13 + 8]
    cmp byte [rsi], 0
    je usage
    xor eax, eax
.digit:
    movzx edx, byte [rsi]
    test dl, dl
    jz .wait
    sub edx, '0'
    cmp edx, 9
    ja usage
    imul rax, 10
    add rax, rdx
    cmp rax, 86400              ; bound arithmetic and accidental long sleeps
    ja usage
    inc rsi
    jmp .digit
.wait:
    mov [request], rax
.retry:
    lea rdi, [request]
    lea rsi, [remaining]
    mov eax, SYS_nanosleep
    syscall
    cmp rax, -4
    je .interrupted
    test rax, rax
    js fail
    xor eax, eax
    ret
.interrupted:
    mov rax, [remaining]
    mov [request], rax
    mov rax, [remaining + 8]
    mov [request + 8], rax
    jmp .retry
