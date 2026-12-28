%include "common.inc"
section .rodata
type_label: db 'Type: '
type_len equ $ - type_label
entry_label: db 'Entry: '
entry_len equ $ - entry_label
headers_label: db 'Program headers: '
headers_len equ $ - headers_label
section .bss
header: resb 64
section .text
main:
    cmp r12, 2
    jne usage
    mov rdi, [r13 + 8]
    xor esi, esi
    xor edx, edx
    mov eax, SYS_open
    syscall
    test rax, rax
    js fail
    mov r14, rax
    xor r15d, r15d
.read:
    mov rdi, r14
    lea rsi, [header]
    add rsi, r15
    mov edx, 64
    sub rdx, r15
    call read_retry
    test rax, rax
    js fail
    jz usage
    add r15, rax
    cmp r15, 64
    jb .read
.validate:
    cmp dword [header], 0x464c457f
    jne usage
    cmp byte [header + 4], 2
    jne usage
    cmp byte [header + 5], 1
    jne usage
    cmp byte [header + 6], 1
    jne usage
    cmp word [header + 18], 62
    jne usage
    cmp dword [header + 20], 1
    jne usage
    cmp word [header + 52], 64
    jne usage
.close:
    mov rdi, r14
    mov eax, SYS_close
    syscall
    test rax, rax
    js fail
.type:
    mov edi, 1
    lea rsi, [type_label]
    mov edx, type_len
    call write_all
    movzx eax, word [header + 16]
    call print_uint
.entry:
    mov edi, 1
    lea rsi, [entry_label]
    mov edx, entry_len
    call write_all
    mov rax, [header + 24]
    call print_uint
.headers:
    mov edi, 1
    lea rsi, [headers_label]
    mov edx, headers_len
    call write_all
    movzx eax, word [header + 56]
    call print_uint
    xor eax, eax
    ret
