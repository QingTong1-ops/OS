use crate::sbi::shutdown;
use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    println!("Panic: 实验结束，系统关机");
    shutdown()
}
