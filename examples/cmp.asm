%include "common.inc"
section .bss
metadata: resb 144
section .text
main:
    cmp r12, 3
    jne usage
    mov rdi, [r13 + 8]
    mov rbx, [r13 + 16]
    call map_file
    mov r12, rax
    mov r14, rdx
    mov rdi, rbx
    call map_file
    mov r13, rax
    mov r15, rdx
.bounds:
    mov r8, r14
    cmp r8, r15
    cmova r8, r15
    xor r9d, r9d
.compare:
    cmp r9, r8
    jae .lengths
    mov al, [r12 + r9]
    cmp al, [r13 + r9]
    jne .different
    inc r9
    jmp .compare
.lengths:
    cmp r14, r15
    jne .different
    xor ebx, ebx
    jmp .cleanup
.different:
    mov ebx, 1
.cleanup:
    mov rdi, r12
    mov rsi, r14
    call unmap_file
    mov rdi, r13
    mov rsi, r15
    call unmap_file
    mov eax, ebx
    ret

map_file:
    mov esi, 2048              ; O_RDONLY | O_NONBLOCK: do not wait on FIFOs
    xor edx, edx
    mov eax, SYS_open
    syscall
    test rax, rax
    js cmp_error
    mov r8, rax
.stat:
    mov rdi, r8
    lea rsi, [metadata]
    mov eax, SYS_fstat
    syscall
    test rax, rax
    js cmp_error
    mov eax, [metadata + 24]
    and eax, 0xf000
    cmp eax, 0x8000
    jne cmp_error
    mov rsi, [metadata + 48]
    cmp rsi, 67108864
    ja cmp_error
    test rsi, rsi
    jz .empty
.map:
    xor edi, edi
    mov edx, 1                 ; PROT_READ
    mov r10d, 2                ; MAP_PRIVATE
    xor r9d, r9d
    mov eax, SYS_mmap
    syscall
    test rax, rax
    js cmp_error
    mov rdx, rsi
    jmp .close
.empty:
    xor eax, eax
    xor edx, edx
.close:
    push rax
    push rdx
    mov rdi, r8
    mov eax, SYS_close
    syscall
    test rax, rax
    js cmp_error
    pop rdx
    pop rax
    ret

unmap_file:
    test rsi, rsi
    jz .done
    mov eax, SYS_munmap
    syscall
    test rax, rax
    js cmp_error
.done:
    ret

cmp_error:
    lea rsi, [error_text]
    mov edx, error_len
    mov r8d, 2
    jmp report
