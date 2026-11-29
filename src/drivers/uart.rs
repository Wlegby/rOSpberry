use core::fmt;
use core::ptr::{read_volatile, write_volatile};

use crate::bsp::MMIO_BASE;
use crate::drivers::gpio;

const UART0_BASE: usize = MMIO_BASE + 0x20_1000;
const DR: usize = UART0_BASE + 0x00; // Data register
const FR: usize = UART0_BASE + 0x18; // Flag register
const IBRD: usize = UART0_BASE + 0x24; // Integer baud rate divisor
const FBRD: usize = UART0_BASE + 0x28; // Fractional baud rate divisor
const LCRH: usize = UART0_BASE + 0x2C; // Line control
const CR: usize = UART0_BASE + 0x30; // Control
const ICR: usize = UART0_BASE + 0x44; // Interrupt clear

const FR_TXFF: u32 = 1 << 5; // Transmit FIFO full
const FR_RXFE: u32 = 1 << 4; // Receive FIFO empty

pub struct Uart;

impl Uart {
    pub fn init() {
        unsafe {
            // 1. Disable UART0 while configuring
            write_volatile(CR as *mut u32, 0);

            // 2. Map GPIO 14 (TXD0) & 15 (RXD0) to ALT0
            gpio::setup(14, gpio::Modes::Alt0);
            gpio::setup(15, gpio::Modes::Alt0);

            // 3. Clear all pending interrupts
            write_volatile(ICR as *mut u32, 0x7FF);

            // 4. Set 115200 baud (assuming 48 MHz UART clock):
            //    48_000_000 / (16 * 115200) = 26.04166 -> IBRD = 26, FBRD = 3
            write_volatile(IBRD as *mut u32, 26);
            write_volatile(FBRD as *mut u32, 3);

            // 5. Enable FIFO (bit 4) and 8-bit frames (bits 6:5 = 0b11)
            write_volatile(LCRH as *mut u32, (1 << 4) | (0b11 << 5));

            // 6. Enable UART0 (bit 0), TX (bit 8), and RX (bit 9)
            write_volatile(CR as *mut u32, (1 << 0) | (1 << 8) | (1 << 9));
        }
    }

    pub fn write_byte(byte: u8) {
        unsafe {
            while read_volatile(FR as *const u32) & FR_TXFF != 0 {
                core::hint::spin_loop();
            }
            write_volatile(DR as *mut u32, byte as u32);
        }
    }

    pub fn read_byte() -> u8 {
        unsafe {
            while read_volatile(FR as *const u32) & FR_RXFE != 0 {
                core::hint::spin_loop();
            }
            (read_volatile(DR as *const u32) & 0xFF) as u8
        }
    }
}

impl fmt::Write for Uart {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for b in s.bytes() {
            if b == b'\n' {
                Self::write_byte(b'\r');
            }
            Self::write_byte(b);
        }
        Ok(())
    }
}
