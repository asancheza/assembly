%include "common.inc"
section .rodata
dot: db '.', 0
section .bss
buffer: resb 8192
section .text
main:
    cmp r12, 2
    ja usage
    lea rdi, [dot]
    cmp r12, 1
    je .open
    mov rdi, [r13 + 8]
.open:
    mov esi, 65536              ; O_RDONLY | O_DIRECTORY
    mov eax, SYS_open
    syscall
    test rax, rax
    js fail
    mov r14, rax
.read:
    mov rdi, r14
    lea rsi, [buffer]
    mov edx, 8192
    mov eax, SYS_getdents64
    syscall
    cmp rax, -4
    je .read
    test rax, rax
    js fail
    jz .close
    lea r15, [buffer]
    lea rbx, [r15 + rax]
.entry:
    ; linux_dirent64: d_reclen at +16 (u16), d_name at +19.
    movzx ebp, word [r15 + 16]
    cmp ebp, 20
    jb fail
    lea rax, [r15 + rbp]
    cmp rax, rbx
    ja fail
    cmp byte [r15 + 19], '.'
    je .skip
    lea rsi, [r15 + 19]
    call strlen
    mov edi, 1
    call write_all
    lea rsi, [newline]
    mov edx, 1
    call write_all
.skip:
    add r15, rbp
    cmp r15, rbx
    jb .entry
    jmp .read
.close:
    mov rdi, r14
    mov eax, SYS_close
    syscall
    test rax, rax
    js fail
    xor eax, eax
    ret
