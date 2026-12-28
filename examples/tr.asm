%include "common.inc"
section .bss
buffer: resb 4096
section .text
main:
    cmp r12, 1
    jne usage
.read:
    xor edi, edi
    lea rsi, [buffer]
    mov edx, 4096
    call read_retry
    test rax, rax
    js fail
    jz .done
    mov r14, rax
    xor r8d, r8d
.convert:
    cmp byte [rsi + r8], 'a'
    jb .next
    cmp byte [rsi + r8], 'z'
    ja .next
    sub byte [rsi + r8], 32
.next:
    inc r8
    cmp r8, r14
    jb .convert
.write:
    mov rdx, r14
    mov edi, 1
    call write_all
    jmp .read
.done:
    xor eax, eax
    ret
