
    .align 3
    .section .data
    .global _num_app
_num_app:
    .quad 6
    .quad app_0_start
    .quad app_1_start
    .quad app_2_start
    .quad app_3_start
    .quad app_4_start
    .quad app_5_start
    .quad app_5_end

    .global _app_names
_app_names:
    .string "initproc"
    .string "power_3"
    .string "power_5"
    .string "power_7"
    .string "sleep"
    .string "user_shell"

    .section .data
    .align 3
    .global app_0_start
app_0_start:
    .incbin "../user/target/riscv64gc-unknown-none-elf/release/initproc"
    .global app_0_end
app_0_end:

    .section .data
    .align 3
    .global app_1_start
app_1_start:
    .incbin "../user/target/riscv64gc-unknown-none-elf/release/power_3"
    .global app_1_end
app_1_end:

    .section .data
    .align 3
    .global app_2_start
app_2_start:
    .incbin "../user/target/riscv64gc-unknown-none-elf/release/power_5"
    .global app_2_end
app_2_end:

    .section .data
    .align 3
    .global app_3_start
app_3_start:
    .incbin "../user/target/riscv64gc-unknown-none-elf/release/power_7"
    .global app_3_end
app_3_end:

    .section .data
    .align 3
    .global app_4_start
app_4_start:
    .incbin "../user/target/riscv64gc-unknown-none-elf/release/sleep"
    .global app_4_end
app_4_end:

    .section .data
    .align 3
    .global app_5_start
app_5_start:
    .incbin "../user/target/riscv64gc-unknown-none-elf/release/user_shell"
    .global app_5_end
app_5_end:
