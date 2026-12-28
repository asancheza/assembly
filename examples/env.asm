%include "common.inc"
section .text
main:
    cmp r12, 1
    jne usage
    lea r14, [r13 + r12*8 + 8]  ; skip argv and its terminating NULL
.next:
    mov rsi, [r14]
    test rsi, rsi
    jz .done
    call strlen
    mov edi, 1
    call write_all
    lea rsi, [newline]
    mov edx, 1
    call write_all
    add r14, 8
    jmp .next
.done:
    xor eax, eax
    ret
