%include "common.inc"
section .bss
line: resb 8192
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
    jz .eof
    cmp byte [input], 10
    je .line
    cmp r14, 8192
    jae usage
    lea rsi, [line]
    mov al, [input]
    mov [rsi + r14], al
    inc r14
    jmp .read
.line:
    call reverse
    lea rsi, [newline]
    mov edx, 1
    mov edi, 1
    call write_all
    jmp .read
.eof:
    call reverse
    xor eax, eax
    ret

reverse:
    test r14, r14
    jz .done
    dec r14
    lea rsi, [line]
    add rsi, r14
    mov edx, 1
    mov edi, 1
    call write_all
    jmp reverse
.done:
    ret
