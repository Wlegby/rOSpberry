#![allow(unused)]
#![no_std]
#![no_main]

mod arch;
mod drivers;
mod bsp;
mod dbg;

use heapless::format;
use heapless::String;
use heapless::string::StringInner;

use core::ptr::addr_of_mut;
use core::panic::PanicInfo;

use drivers::gpio;
use drivers::time;
use drivers::console::Console;
use drivers::framebuffer::FrameBuffer;

use crate::dbg::fail;
use crate::dbg::success;
use crate::drivers::time::wait_sec;
use crate::drivers::uart::Uart;

static LOGO: &[u8] = include_bytes!("logo.raw");

#[unsafe(no_mangle)]
pub extern "C" fn kmain() -> ! {

    let mut f = FrameBuffer::new(1024, 768, 32);
    if f.init().is_err() {
        panic!("Fahhhh, framebuffer failed initting");
    }

    f.draw_image(512, 512, LOGO);

    loop {
        wait_sec(1);
    }
}


use core::fmt::Write;

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {

    let _ = writeln!(Uart, "\nKERNEL PANIC:\n{}", info);

    gpio::setup(21, gpio::Modes::Output);
    gpio::output(21, true);

    let mut fb = FrameBuffer::new(1024, 768, 32);
    if fb.init().is_ok() {
        fb.clear();
        if let Some(mut console) = Console::init(fb) {
            let _ = writeln!(console, "KERNEL PANIC:\n{}", info);
            loop {}
        }
    }

    dbg::fail();
    loop {}
}

