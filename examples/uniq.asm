%include "common.inc"
section .bss
line: resb 8192
previous: resb 8192
input: resb 1
section .text
main:
    cmp r12, 1
    jne usage
    xor r14d, r14d
    xor r15d, r15d
    xor ebp, ebp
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
    call compare_and_emit
    jmp .read
.eof:
    test r14, r14
    jz .done
    call compare_and_emit
.done:
    xor eax, eax
    ret

compare_and_emit:
    test ebp, ebp
    jz .emit
    cmp r14, r15
    jne .emit
    lea rsi, [line]
    lea rdi, [previous]
    xor ecx, ecx
.compare:
    cmp rcx, r14
    jae .reset
    mov al, [rsi + rcx]
    cmp al, [rdi + rcx]
    jne .emit
    inc rcx
    jmp .compare
.emit:
    lea rsi, [line]
    mov rdx, r14
    mov edi, 1
    call write_all
    lea rsi, [newline]
    mov edx, 1
    call write_all
.remember:
    lea rsi, [line]
    lea rdi, [previous]
    mov rcx, r14
    cld
    rep movsb
    mov r15, r14
    mov ebp, 1
.reset:
    xor r14d, r14d
    ret
