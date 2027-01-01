use super::*;
use core::ptr::{null_mut, write_unaligned};
use core::sync::atomic::{AtomicUsize, Ordering};

static READS: AtomicUsize = AtomicUsize::new(0);

unsafe extern "efiapi" fn get_map(
    size: *mut usize,
    map: *mut u8,
    key: *mut usize,
    stride: *mut usize,
    version: *mut u32,
) -> Status {
    let attempt = READS.fetch_add(1, Ordering::Relaxed) + 1;
    // Ocho bytes adicionales por descriptor, para detectar un paso incorrecto.
    unsafe {
        *size = 3 * 48;
        *stride = 48;
        *version = 1;
        *key = attempt;
        for (index, (kind, pages)) in [(7, 10), (0, 100), (7, attempt as u64)]
            .into_iter()
            .enumerate()
        {
            let entry = Descriptor {
                kind,
                physical: 0,
                virtual_address: 0,
                pages,
                attributes: 0,
            };
            write_unaligned(map.add(index * 48).cast(), entry);
        }
    }
    0
}

unsafe extern "efiapi" fn exit(_: Handle, key: usize) -> Status {
    if key == 2 { 0 } else { INVALID_PARAMETER }
}

#[test]
fn retries_with_new_key_and_counts_only_conventional_pages() {
    let services = BootServices {
        header: [0; 3],
        before_map: [0; 4],
        get_map,
        before_exit: [0; 21],
        exit,
    };
    // La tabla solo contiene enteros y punteros sin referencias.
    let mut table: SystemTable = unsafe { core::mem::zeroed() };
    table.boot = &services;
    let memory = unsafe { start(null_mut(), &mut table) }.unwrap();
    assert_eq!(READS.load(Ordering::Relaxed), 2);
    assert_eq!(memory.conventional_pages(), 12);
}
