.section .text._start
.global _start

_start:
    mrs     x0, mpidr_el1
    and     x0, x0, #3
    cbz     x0, 2f
1:
    wfe
    b       1b
2:
    adrp    x0, __bss_start
    add     x0, x0, :lo12:__bss_start
    adrp    x1, __bss_end
    add     x1, x1, :lo12:__bss_end
3:
    cmp     x0, x1
    b.hs    4f
    str     xzr, [x0], #8
    b       3b
4:
    mov     sp, #0x80000
    b       kmain
