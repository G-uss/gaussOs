#![cfg_attr(not(test), no_std)]
#![cfg_attr(not(test), no_main)]

#[cfg(not(test))]
mod arch;
mod boot;
#[cfg(not(test))]
mod kernel;

#[cfg(not(test))]
#[unsafe(no_mangle)]
unsafe extern "efiapi" fn efi_main(image: boot::Handle, table: *mut boot::SystemTable) -> usize {
    // UEFI entrega el identificador de esta imagen y la tabla del sistema al entrar.
    match unsafe { boot::start(image, table) } {
        Ok(memory) => {
            arch::disable_interrupts();
            kernel::run(memory)
        }
        Err(status) => {
            // Tras intentar ExitBootServices el firmware puede estar a medio cerrar.
            arch::log(format_args!("gaussOs: error UEFI {status:#x}\n"));
            arch::halt()
        }
    }
}

#[cfg(not(test))]
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    arch::log(format_args!("gaussOs: panic: {info}\n"));
    arch::halt()
}
