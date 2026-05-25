#![allow(unused)]
use core::arch::asm;

pub fn console_putchar(c: usize) {
    unsafe {
        asm!(
            "ecall",
            in("a0") c,
            in("a7") 1,
        );
    }
}

pub fn shutdown() -> ! {
    unsafe {
        asm!(
            "ecall",
            in("a7") 8,
        );
    }
    loop {}
}
