use crate::bsp::memory::*;
use core::ptr::read_volatile;

const CS: usize = MMIO_BASE + 0x3000;
const CLO: usize = CS + 0x4;
const CHI: usize = CLO + 0x4;
const C0: usize = CHI + 0x4;
const C1: usize = C0 + 0x4;
const C2: usize = C1 + 0x4;
const C3: usize = C2 + 0x4;

pub fn get_system_timer() -> u64 {
    unsafe {
        loop {
            let hi1 = read_volatile(CHI as *const u32);
            let lo = read_volatile(CLO as *const u32);
            let hi2 = read_volatile(CHI as *const u32);

            if hi1 == hi2 {
                return ((hi1 as u64) << 32) | (lo as u64);
            }
        }
    }
}

pub fn wait_microsec(n: u64) {
    let t = get_system_timer();

    if t == 0 {
        panic!("system time not working");
    }

    while get_system_timer().wrapping_sub(t) < n {
        core::hint::spin_loop();
    }
}

pub fn wait_sec(n: u64) {
    wait_millis(n * 1000);
}

pub fn wait_millis(n: u64) {
    wait_microsec(n * 1000);
}
