%include "common.inc"
section .bss
input: resb 65537
starts: resq 256
lengths: resq 256
section .text
main:
    cmp r12, 1
    jne usage
    xor r14d, r14d
    lea r13, [input]
.read:
    xor edi, edi
    lea rsi, [r13 + r14]
    mov edx, 65537
    sub rdx, r14
    call read_retry
    test rax, rax
    js fail
    jz .split
    add r14, rax
    cmp r14, 65536
    ja usage
    jmp .read
.split:
    lea rbx, [starts]
    lea r12, [lengths]
    xor ebp, ebp
    xor r15d, r15d
    xor r8d, r8d
.scan:
    cmp r15, r14
    jae .last
    cmp byte [r13 + r15], 10
    je .record
    inc r15
    jmp .scan
.record:
    call save_line
    inc r15
    mov r8, r15
    jmp .scan
.last:
    cmp r8, r14
    je .sort
    call save_line
.sort:
    mov r14, rbp
    dec r14
    jle .output
.pass:
    xor r15d, r15d
.pair:
    mov rsi, [rbx + r15*8]
    mov rdx, [r12 + r15*8]
    mov rdi, [rbx + r15*8 + 8]
    mov rcx, [r12 + r15*8 + 8]
    call compare_lines
    test eax, eax
    jle .next
.swap:
    mov r8, [rbx + r15*8]
    mov r9, [rbx + r15*8 + 8]
    mov [rbx + r15*8], r9
    mov [rbx + r15*8 + 8], r8
    mov r8, [r12 + r15*8]
    mov r9, [r12 + r15*8 + 8]
    mov [r12 + r15*8], r9
    mov [r12 + r15*8 + 8], r8
.next:
    inc r15
    cmp r15, r14
    jb .pair
    dec r14
    jnz .pass
.output:
    xor r15d, r15d
.write:
    cmp r15, rbp
    jae .done
    mov rsi, [rbx + r15*8]
    mov rdx, [r12 + r15*8]
    mov edi, 1
    call write_all
    lea rsi, [newline]
    mov edx, 1
    call write_all
    inc r15
    jmp .write
.done:
    xor eax, eax
    ret

save_line:
    cmp rbp, 256
    jae usage
    lea rax, [r13 + r8]
    mov [rbx + rbp*8], rax
    mov rax, r15
    sub rax, r8
    mov [r12 + rbp*8], rax
    inc rbp
    ret

compare_lines:
    xor r8d, r8d
.byte:
    cmp r8, rdx
    jae .length
    cmp r8, rcx
    jae .length
    mov al, [rsi + r8]
    cmp al, [rdi + r8]
    jb .less
    ja .greater
    inc r8
    jmp .byte
.length:
    cmp rdx, rcx
    jb .less
    ja .greater
    xor eax, eax
    ret
.less:
    mov eax, -1
    ret
.greater:
    mov eax, 1
    ret
