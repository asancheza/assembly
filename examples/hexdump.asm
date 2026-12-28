%include "common.inc"
section .rodata
digits: db '0123456789abcdef'
section .bss
input: resb 4096
row: resb 48
section .text
main:
    cmp r12, 1
    jne usage
    lea r12, [input]
    lea r13, [row]
    lea rbx, [digits]
    xor r14d, r14d
.read:
    xor edi, edi
    mov rsi, r12
    mov edx, 4096
    call read_retry
    test rax, rax
    js fail
    jz .eof
    mov rbp, rax
    xor r15d, r15d
.encode:
    movzx eax, byte [r12 + r15]
    mov edx, eax
    shr eax, 4
    and edx, 15
    mov al, [rbx + rax]
    mov dl, [rbx + rdx]
    lea r10, [r14 + r14*2]
    mov [r13 + r10], al
    mov [r13 + r10 + 1], dl
    mov byte [r13 + r10 + 2], ' '
    inc r14
    cmp r14, 16
    jne .advance
.flush:
    mov byte [r13 + 47], 10
    mov rsi, r13
    mov edx, 48
    mov edi, 1
    call write_all
    xor r14d, r14d
.advance:
    inc r15
    cmp r15, rbp
    jb .encode
    jmp .read
.eof:
    test r14, r14
    jz .done
    lea rdx, [r14 + r14*2]
    mov byte [r13 + rdx - 1], 10
    mov rsi, r13
    mov edi, 1
    call write_all
.done:
    xor eax, eax
    ret
