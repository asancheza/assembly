%include "common.inc"
section .rodata
null_path: db '/dev/null', 0
section .bss
line: resb 4097
input: resb 1
child_argv: resq 3
environment: resq 1
child_status: resd 1
section .text
main:
    cmp r12, 2
    jne usage
    mov rsi, [r13 + 8]
    cmp byte [rsi], '/'
    jne usage
    mov [child_argv], rsi
    lea rax, [r13 + r12*8 + 8]
    mov [environment], rax
    lea rax, [line]
    mov [child_argv + 8], rax
    xor r14d, r14d
.read:
    xor edi, edi
    lea rsi, [input]
    mov edx, 1
    call read_retry
    test rax, rax
    js fail
    jz .eof
    mov al, [input]
    test al, al
    jz usage
    cmp al, 10
    je .launch
    cmp r14, 4096
    jae usage
    lea rsi, [line]
    mov [rsi + r14], al
    inc r14
    jmp .read
.launch:
    call run_child
    xor r14d, r14d
    jmp .read
.eof:
    test r14, r14
    jz .done
    call run_child
.done:
    xor eax, eax
    ret

run_child:
    lea rsi, [line]
    mov byte [rsi + r14], 0
    mov eax, SYS_fork
    syscall
    test rax, rax
    js fail
    jz .child
    mov r15, rax
.wait:
    mov rdi, r15
    lea rsi, [child_status]
    xor edx, edx
    xor r10d, r10d
    mov eax, SYS_wait4
    syscall
    cmp rax, -4
    je .wait
    test rax, rax
    js fail
    cmp dword [child_status], 0
    jne fail
    ret
.child:
    lea rdi, [null_path]
    xor esi, esi
    xor edx, edx
    mov eax, SYS_open
    syscall
    test rax, rax
    js fail
    mov rdi, rax
    xor esi, esi
    mov eax, SYS_dup2
    syscall
    test rax, rax
    js fail
    test rdi, rdi
    jz .exec
    mov eax, SYS_close
    syscall
    test rax, rax
    js fail
.exec:
    mov rdi, [child_argv]
    lea rsi, [child_argv]
    mov rdx, [environment]
    mov eax, SYS_execve
    syscall
    jmp fail
