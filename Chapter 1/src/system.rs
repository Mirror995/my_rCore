use core::panic::PanicInfo;
use crate::println;
use crate::sbi_interact::sbi_call;

const EID_SRST : usize = 0x53525354;
enum ResetType {
    Shutdown = 0,// ColdReboot = 1, WarmReboot = 2, ...
}
pub fn shut_down(failure: bool) {
    let reason = if failure { 1 } else { 0 };
    sbi_call(EID_SRST, 0, ResetType::Shutdown as usize, reason, 0);
}


#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    if let Some(location) = info.location() {
        println!(
            "*PANICKED* at {}:{}, reason: {}",
            location.file(),
            location.line(),
            info.message()
        );
    } else {
        println!("Panicked: {}", info.message());
    }
    shut_down(true);
    unreachable!()
}