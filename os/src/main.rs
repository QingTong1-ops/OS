#![no_std]
#![no_main]

#[macro_use]
mod console;
mod lang_items;
mod sbi;

use core::arch::global_asm;
global_asm!(include_str!("entry.asm"));

fn clear_bss() {
    extern "C" {
        static mut sbss: u8;
        static mut ebss: u8;
    }
    let len = unsafe { &ebss as *const u8 as usize - &sbss as *const u8 as usize };
    unsafe {
        core::ptr::write_bytes(&mut sbss, 0, len);
    }
}

#[no_mangle]
pub fn rust_main() -> ! {
    extern "C" {
        fn stext(); fn etext();
        fn srodata(); fn erodata();
        fn sdata(); fn edata();
        fn sbss(); fn ebss();
        fn boot_stack(); fn boot_stack_top();
    }

    clear_bss();

    println!("==================================");
    println!("  操作系统实验：最小RISC-V内核启动");
    println!("==================================");
    println!(".text      [{:#x}, {:#x})", stext as usize, etext as usize);
    println!(".rodata    [{:#x}, {:#x})", srodata as usize, erodata as usize);
    println!(".data      [{:#x}, {:#x})", sdata as usize, edata as usize);
    println!("boot_stack [{:#x}, {:#x})", boot_stack as usize, boot_stack_top as usize);
    println!(".bss       [{:#x}, {:#x})", sbss as usize, ebss as usize);
    println!("==================================");

    panic!("实验完成，正常关机！");
}
