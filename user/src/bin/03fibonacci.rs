#![no_std]
#![no_main]
#[macro_use]
extern crate user_lib;

#[no_mangle]
fn main() -> i32 {
    println!("[App] Fibonacci Sequence");
    let n: usize = 20;
    let mut a: u64 = 0;
    let mut b: u64 = 1;
    for i in 0..n {
        println!("F({}) = {}", i, a);
        let tmp = a + b;
        a = b;
        b = tmp;
    }
    println!("Fibonacci computation complete!");
    0
}
