%include "common.inc"
section .bss
buffer: resb 4096
section .text
main:
    cmp r12, 1
    jne usage
    xor r14d, r14d
.read:
    xor edi, edi
    lea rsi, [buffer]
    mov edx, 4096
    call read_retry
    test rax, rax
    js fail
    jz .print
    add r14, rax
    jc fail
    jmp .read
.print:
    mov rax, r14
    call print_uint
    xor eax, eax
    ret
