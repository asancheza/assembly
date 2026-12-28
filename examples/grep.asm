%include "common.inc"
section .bss
line: resb 8192
input: resb 1
section .text
main:
    cmp r12, 2
    jne usage
    mov rsi, [r13 + 8]
    call strlen
    mov rbp, rdx                ; literal pattern length
    xor r14d, r14d              ; current line length
    mov ebx, 1                  ; grep: 1=no match, 0=match
.read:
    xor edi, edi
    lea rsi, [input]
    mov edx, 1
    call read_retry
    test rax, rax
    js fail
    jz .eof
    cmp r14, 8192
    jae usage                   ; reject oversized lines, never truncate
    mov al, [input]
    lea rdi, [line]
    mov [rdi + r14], al
    inc r14
    cmp al, 10
    jne .read
    call match_line
    xor r14d, r14d
    jmp .read
.eof:
    test r14, r14
    jz .done
    call match_line
.done:
    mov eax, ebx
    ret

match_line:
    mov r8, r14
    lea rdi, [line]
    cmp byte [rdi + r8 - 1], 10
    jne .length
    dec r8                      ; newline is not part of the match
.length:
    cmp rbp, r8
    ja .return
    sub r8, rbp
    xor r9d, r9d
    mov r10, [r13 + 8]
.position:
    xor edx, edx
.compare:
    cmp rdx, rbp
    je .matched
    lea rax, [r9 + rdx]
    mov al, [rdi + rax]
    cmp al, [r10 + rdx]
    jne .next
    inc rdx
    jmp .compare
.next:
    inc r9
    cmp r9, r8
    jbe .position
.return:
    ret
.matched:
    xor ebx, ebx
    mov edi, 1
    lea rsi, [line]
    mov rdx, r14
    jmp write_all
