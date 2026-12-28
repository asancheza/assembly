%include "common.inc"
section .bss
buffer: resb 4096
section .text
main:
    cmp r12, 2
    jne usage
    mov rdi, [r13 + 8]
    mov esi, 193                ; exclusive creation, unlike GNU tee truncation
    mov edx, 420
    mov eax, SYS_open
    syscall
    test rax, rax
    js fail
    mov r14, rax
.read:
    xor edi, edi
    lea rsi, [buffer]
    mov edx, 4096
    call read_retry
    test rax, rax
    js fail
    jz .close
    mov r15, rax
    mov rdi, r14
    mov rdx, r15
    call write_all
    mov edi, 1
    lea rsi, [buffer]
    mov rdx, r15
    call write_all
    jmp .read
.close:
    mov rdi, r14
    mov eax, SYS_close
    syscall
    test rax, rax
    js fail
    xor eax, eax
    ret
