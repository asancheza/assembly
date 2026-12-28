; Linux x86-64, NASM Intel syntax. Shared by every standalone executable.
; syscall: rax = number; rdi,rsi,rdx,r10,r8,r9 = arguments.
; Result: rax, negative on failure. syscall destroys rcx and r11.
default rel
global _start

SYS_read       equ 0
SYS_write      equ 1
SYS_open       equ 2
SYS_close      equ 3
SYS_stat       equ 4
SYS_fstat      equ 5
SYS_mmap       equ 9
SYS_munmap     equ 11
SYS_dup2       equ 33
SYS_nanosleep  equ 35
SYS_fork       equ 57
SYS_execve     equ 59
SYS_exit       equ 60
SYS_wait4      equ 61
SYS_uname      equ 63
SYS_ftruncate  equ 77
SYS_getcwd     equ 79
SYS_rename     equ 82
SYS_mkdir      equ 83
SYS_rmdir      equ 84
SYS_link       equ 86
SYS_unlink     equ 87
SYS_readlink   equ 89
SYS_chmod      equ 90
SYS_sysinfo    equ 99
SYS_getuid     equ 102
SYS_mknod      equ 133
SYS_time       equ 201
SYS_getdents64 equ 217

section .rodata
newline: db 10
space: db ' '
error_text: db 'assembly: operation failed', 10
error_len equ $ - error_text
usage_text: db 'assembly: invalid arguments', 10
usage_len equ $ - usage_text

; Page-align the zero-fill segment for Linux loaders and amd64 emulators.
section .bss align=4096
number_buffer: resb 32

section .text
_start:
    mov r12, [rsp]               ; argc
    lea r13, [rsp + 8]           ; argv; envp follows its NULL terminator
    call main
    mov rdi, rax
    mov eax, SYS_exit
    syscall

; rdi=fd, rsi=bytes, rdx=length. Handles short writes and EINTR.
; Destroys rax,rcx,r11,rsi,rdx. Returns only on success.
write_all:
    test rdx, rdx
    jz .done
.again:
    mov eax, SYS_write
    syscall
    cmp rax, -4
    je .again
    test rax, rax
    jle fail
    add rsi, rax
    sub rdx, rax
    jnz .again
.done:
    ret

; Same registers as read(2); retries interrupted reads, returns count or errno.
read_retry:
    mov eax, SYS_read
    syscall
    cmp rax, -4
    je read_retry
    ret

; rsi=NUL-terminated string -> rdx=length. Preserves rsi.
strlen:
    xor edx, edx
.next:
    cmp byte [rsi + rdx], 0
    je .done
    inc rdx
    jmp .next
.done:
    ret

; rax=unsigned integer -> write decimal + newline to stdout.
print_uint:
    lea rsi, [number_buffer + 31]
    mov byte [rsi], 10
    mov r8d, 10
    mov edx, 1
.digit:
    xor edx, edx
    div r8
    add dl, '0'
    dec rsi
    mov [rsi], dl
    test rax, rax
    jnz .digit
    lea rdx, [number_buffer + 32]
    sub rdx, rsi
    mov edi, 1
    jmp write_all

; rsi=nonempty decimal string, r8=bound (0..2^63-1) -> rax=value.
; Destroys rdx,rsi and flags. Invalid/overflowing input exits through usage.
parse_uint:
    cmp byte [rsi], 0
    je usage
    xor eax, eax
.digit:
    movzx edx, byte [rsi]
    sub edx, '0'
    cmp edx, 9
    ja usage
    imul rax, rax, 10
    jo usage
    add rax, rdx
    jc usage
    cmp rax, r8
    ja usage
    inc rsi
    cmp byte [rsi], 0
    jne .digit
    ret

; Fatal helpers use a direct write to avoid recursively failing write_all.
fail:
    lea rsi, [error_text]
    mov edx, error_len
    mov r8d, 1
    jmp report
usage:
    lea rsi, [usage_text]
    mov edx, usage_len
    mov r8d, 2
report:
    mov edi, 2
    mov eax, SYS_write
    syscall
    mov rdi, r8
    mov eax, SYS_exit
    syscall
