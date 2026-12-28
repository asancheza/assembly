%include "common.inc"
section .bss
buffer: resb 4096
section .text
main:
    cmp r12, 2
    jne usage
    mov rdi, [r13 + 8]
    lea rsi, [buffer]
    mov edx, 4096
    mov eax, SYS_readlink
    syscall
.length:
    test rax, rax
    js fail
    cmp rax, 4096              ; full buffer could mean truncation
    jae fail
    mov rdx, rax
    mov edi, 1
    call write_all
.finish:
    lea rsi, [newline]
    mov edx, 1
    call write_all
    xor eax, eax
    ret
