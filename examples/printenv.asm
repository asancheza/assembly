%include "common.inc"
section .text
main:
    cmp r12, 2
    jne usage
    mov rsi, [r13 + 8]
    call strlen
    test rdx, rdx
    jz usage
    mov rbp, rdx
    lea r14, [r13 + r12*8 + 8]
.entry:
    mov r15, [r14]
    test r15, r15
    jz .absent
    mov rsi, [r13 + 8]
    xor r8d, r8d
.compare:
    cmp r8, rbp
    je .separator
    mov al, [r15 + r8]
    cmp al, [rsi + r8]
    jne .next
    inc r8
    jmp .compare
.separator:
    cmp byte [r15 + rbp], '='
    jne .next
    lea rsi, [r15 + rbp + 1]
    call strlen
    mov edi, 1
    call write_all
    lea rsi, [newline]
    mov edx, 1
    call write_all
    xor eax, eax
    ret
.next:
    add r14, 8
    jmp .entry
.absent:
    mov eax, 1
    ret
