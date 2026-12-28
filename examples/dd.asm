%include "common.inc"
section .bss
buffer: resb 4096
section .text
main:
    cmp r12, 2
    jne usage
    mov rsi, [r13 + 8]
    mov r8d, 1024
    call parse_uint
    mov r14, rax
.block:
    test r14, r14
    jz .done
    xor r15d, r15d
.fill:
    xor edi, edi
    lea rsi, [buffer]
    add rsi, r15
    mov edx, 4096
    sub rdx, r15
    call read_retry
    test rax, rax
    js fail
    jz .eof
    add r15, rax
    cmp r15, 4096
    jb .fill
.write:
    lea rsi, [buffer]
    mov rdx, r15
    mov edi, 1
    call write_all
    dec r14
    jmp .block
.eof:
    test r15, r15
    jnz .write
.done:
    xor eax, eax
    ret
