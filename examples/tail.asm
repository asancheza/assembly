%include "common.inc"
section .bss
buffer: resb 65537
section .text
main:
    cmp r12, 1
    jne usage
    xor r14d, r14d
.read:
    xor edi, edi
    lea rsi, [buffer]
    add rsi, r14
    mov edx, 65537
    sub rdx, r14
    call read_retry
    test rax, rax
    js fail
    jz .scan
    add r14, rax
    cmp r14, 65536
    ja usage
    jmp .read
.scan:
    lea rsi, [buffer]
    mov r8, r14
    test r8, r8
    jz .done
    dec r8
    mov r9d, 10
    cmp byte [rsi + r8], 10
    jne .back
    dec r8                      ; do not count a terminal LF as an empty line
.back:
    test r8, r8
    js .start
    cmp byte [rsi + r8], 10
    jne .previous
    dec r9
    jz .found
.previous:
    dec r8
    jmp .back
.found:
    inc r8
    jmp .output
.start:
    xor r8d, r8d
.output:
    add rsi, r8
    mov rdx, r14
    sub rdx, r8
    mov edi, 1
    call write_all
.done:
    xor eax, eax
    ret
