.section .text
.globl _start
_start:
    la t0, boot_message

print_next:
    lbu a0, 0(t0)
    beqz a0, shutdown
    li a7, 1                 # SBI legacy console putchar
    ecall
    addi t0, t0, 1
    j print_next

shutdown:
    li a0, 0                 # Shutdown
    li a1, 0                 # No reset reason
    li a6, 0                 # SBI system_reset function
    li a7, 0x53525354        # SBI System Reset extension
    ecall

    # Shutdown only returns on failure. Let the host timeout catch that.
halt:
    j halt

.section .rodata
boot_message:
    .asciz "PROJ20 QEMU RV64 BOOT OK\n"
