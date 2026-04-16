#![no_std]
#![no_main]

mod sbi_interact; mod console; mod system;

use core::arch::global_asm;
global_asm!(include_str!("entry.asm"));

#[unsafe(no_mangle)]
pub extern "C" fn main() -> ! {
    bss_init();
    println!("Hello World!");
    panic!("Fuck the World!");
}

fn bss_init() {
    unsafe extern "C" {
        fn sbss();
        fn ebss();
    }
    unsafe {
        core::slice::from_raw_parts_mut(
            sbss as *mut u8,
            ebss as *const () as usize - sbss as *const () as usize,
        )
            .fill(0);
    }
}