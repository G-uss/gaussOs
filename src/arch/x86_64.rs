use core::arch::asm;
use core::fmt::{self, Write};

struct DebugPort;

impl Write for DebugPort {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        for byte in text.bytes() {
            // El dispositivo debugcon de QEMU recibe un byte por escritura.
            unsafe {
                asm!("out 0xe9, al", in("al") byte, options(nomem, nostack, preserves_flags))
            };
        }
        Ok(())
    }
}

pub fn log(args: fmt::Arguments<'_>) {
    let _ = DebugPort.write_fmt(args);
}

pub fn disable_interrupts() {
    // Todavía no hay una tabla de interrupciones propia.
    unsafe { asm!("cli", options(nostack)) }
}

pub fn halt() -> ! {
    disable_interrupts();
    unsafe { asm!("2:", "hlt", "jmp 2b", options(noreturn, nostack)) }
}
