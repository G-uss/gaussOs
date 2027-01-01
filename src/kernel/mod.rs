use crate::{arch, boot::MemoryMap};

pub fn run(memory: MemoryMap<'_>) -> ! {
    let pages = memory.conventional_pages();
    arch::log(format_args!(
        "gaussOs {}: kernel activo, {pages} paginas de memoria convencional\n",
        env!("CARGO_PKG_VERSION")
    ));
    arch::halt()
}
