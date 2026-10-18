// Compatibility wrapper for old AArch64 glibc sysroots used by aarch64 board cross builds.
// Linux AArch64 __NR_memfd_create is 279; libc syscall() preserves errno behavior.
.text
.global memfd_create
.type memfd_create, %function
memfd_create:
    mov x2, x1
    mov x1, x0
    mov x0, #279
    b syscall
.size memfd_create, .-memfd_create
