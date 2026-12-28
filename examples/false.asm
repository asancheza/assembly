%include "common.inc"
section .text
main:
    mov eax, 1                  ; shell failure, not a printed boolean
    ret
