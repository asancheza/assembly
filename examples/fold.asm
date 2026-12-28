%include "common.inc"
section .bss
input: resb 1
section .text
main:
    cmp r12, 1
    jne usage
    xor r14d, r14d
.read:
    xor edi, edi
    lea rsi, [input]
    mov edx, 1
    call read_retry
    test rax, rax
    js fail
    jz .done
.column:
    cmp byte [input], 10
    je .reset
    cmp r14, 40
    jb .character
    mov edi, 1
    lea rsi, [newline]
    mov edx, 1
    call write_all
    xor r14d, r14d
.character:
    inc r14
    jmp .write
.reset:
    xor r14d, r14d
.write:
    lea rsi, [input]
    mov edx, 1
    mov edi, 1
    call write_all
    jmp .read
.done:
    xor eax, eax
    ret
