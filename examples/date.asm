%include "common.inc"
section .text
main:
    cmp r12, 1
    jne usage
.clock:
    xor edi, edi               ; NULL: return seconds without writing through a pointer
    mov eax, SYS_time
    syscall
    test rax, rax
    js fail
.display:
    call print_uint
    xor eax, eax
    ret
