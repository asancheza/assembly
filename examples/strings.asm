%include "common.inc"
section .bss
input: resb 4096
prefix: resb 4
section .text
main:
    cmp r12, 1
    jne usage
    lea r12, [input]
    lea r13, [prefix]
    xor ebx, ebx
.read:
    xor edi, edi
    mov rsi, r12
    mov edx, 4096
    call read_retry
    test rax, rax
    js fail
    jz .eof
    mov r14, rax
    xor r15d, r15d
.classify:
    mov al, [r12 + r15]
    cmp al, 32
    jb .boundary
    cmp al, 126
    ja .boundary
    cmp ebx, 4
    je .character
.prefix:
    mov [r13 + rbx], al
    inc ebx
    cmp ebx, 4
    jne .advance
    mov rsi, r13
    mov edx, 4
    jmp .write
.character:
    lea rsi, [r12 + r15]
    mov edx, 1
.write:
    mov edi, 1
    call write_all
    jmp .advance
.boundary:
    call finish_run
    xor ebx, ebx
.advance:
    inc r15
    cmp r15, r14
    jb .classify
    jmp .read
.eof:
    call finish_run
    xor eax, eax
    ret

finish_run:
    cmp ebx, 4
    jne .done
    lea rsi, [newline]
    mov edx, 1
    mov edi, 1
    call write_all
.done:
    ret
