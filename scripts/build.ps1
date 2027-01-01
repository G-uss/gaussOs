$ErrorActionPreference = 'Stop'
Push-Location -LiteralPath (Join-Path $PSScriptRoot '..')
try {
    cargo build --locked --release --target x86_64-unknown-uefi --target-dir target
    if ($LASTEXITCODE -ne 0) { throw 'Error al compilar gaussOs' }

    $boot = 'target/esp/EFI/BOOT'
    New-Item -ItemType Directory -Path $boot -Force | Out-Null
    Copy-Item -LiteralPath 'target/x86_64-unknown-uefi/release/gaussos.efi' -Destination "$boot/BOOTX64.EFI"
    Get-Item -LiteralPath "$boot/BOOTX64.EFI"
} finally {
    Pop-Location
}
