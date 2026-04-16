use core::arch::asm;

pub fn sbi_call(eid: usize, fid: usize, arg0: usize, arg1: usize, arg2: usize) -> (usize, usize) {
    let mut err;
    let mut val;
    unsafe {
        asm!(
        "ecall",
        inlateout("x10") arg0 => err, // a0: 传入 arg0，返回错误码
        inlateout("x11") arg1 => val, // a1: 传入 arg1，返回结果值
        in("x12") arg2,               // a2: 参数 2
        in("x16") fid,                // a6: 函数 ID (FID)
        in("x17") eid,                // a7: 扩展 ID (EID)
        );
    }
    (err, val)
}

