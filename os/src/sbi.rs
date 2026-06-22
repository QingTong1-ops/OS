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

pub fn console_getchar() -> usize {
    let mut c: usize;
    unsafe {
        asm!(
            "ecall",
            in("a7") 2,
            lateout("a0") c,
        );
    }
    c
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

pub fn set_timer(timer: usize) {
    unsafe {
        asm!(
            "ecall",
            in("a0") timer,
            in("a6") 0,
            in("a7") 0x54494D45,  // SBI TIME extension
        );
    }
}
