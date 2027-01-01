# gaussOs

Sistema operativo experimental para x86_64 escrito en Rust estable, sin biblioteca
estándar (`no_std`) ni dependencias externas. El cargador y el núcleo se compilan
en un único ejecutable UEFI.

Esta primera versión muestra un mensaje en la consola del firmware, obtiene el
mapa de memoria y sale de los servicios de arranque. El núcleo cuenta las páginas
de memoria convencional, escribe el resultado en el puerto de depuración de QEMU
y detiene la CPU. Todavía no hay teclado, procesos ni consola interactiva.

## Compilar

Con Rust instalado, comprueba que tienes el destino `x86_64-unknown-uefi` mediante
`rustup target list --installed`. Si falta, se añade con `rustup target add x86_64-unknown-uefi`.
Desde la raíz del proyecto en PowerShell, ejecuta

```powershell
.\scripts\build.ps1
```

El script compila y prepara `target/esp/EFI/BOOT/BOOTX64.EFI` para la máquina
virtual. También puedes usar `cargo build --release` para generar únicamente
`target/x86_64-unknown-uefi/release/gaussos.efi`.

## Arrancar en QEMU

Usa QEMU para x86_64 y una imagen completa de firmware OVMF para x64 sin Secure
Boot. Sustituye la ruta de ejemplo por la del archivo de firmware en tu equipo.

```powershell
qemu-system-x86_64 -m 256M -bios "C:\firmware\OVMF.fd" -drive "format=raw,file=fat:target/esp,readonly=on" -debugcon stdio -net none
```

La ventana de la máquina virtual debe mostrar `gaussOs | Iniciando el kernel...`.
Para confirmar que el núcleo tomó el control, busca en la terminal de QEMU
`gaussOs 0.1.0: kernel activo` seguido del número de páginas. La CPU se queda
en espera hasta que cierres la máquina virtual.

## Estructura

| Ruta | Función |
| --- | --- |
| `src/main.rs` | Punto de entrada UEFI y gestión de pánicos. |
| `src/boot/` | Consola del firmware, mapa de memoria y salida de los servicios de arranque. |
| `src/kernel/` | Primera rutina del núcleo tras recibir el mapa. |
| `src/arch/x86_64.rs` | Salida de depuración, control de interrupciones y parada de la CPU. |

El mapa dispone de un búfer fijo de 64 KiB. Si no cabe, el arranque se detiene
con un código de error UEFI en la terminal. El siguiente paso es usar el mapa
para implementar un asignador de páginas físicas.

## Verificar en Windows x64

```powershell
cargo fmt --check
cargo clippy --locked -- -D warnings
cargo test --locked --target x86_64-pc-windows-msvc
```

La prueba usa servicios UEFI simulados. Comprueba el reintento cuando cambia la
clave del mapa, el tamaño variable de los descriptores y la exclusión de regiones
reservadas. La ejecución en QEMU se comprueba por separado.

## Referencias

- [Destino UEFI de Rust](https://doc.rust-lang.org/rustc/platform-support/unknown-uefi.html)
- [Especificación UEFI 2.11, capítulos 4 y 7](https://uefi.org/sites/default/files/resources/UEFI_Spec_Final_2.11.pdf)
- [Consola de depuración de QEMU](https://www.qemu.org/docs/master/system/invocation.html) y [discos FAT virtuales](https://www.qemu.org/docs/master/system/images.html)
