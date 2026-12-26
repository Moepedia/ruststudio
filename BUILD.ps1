# RustStudio Build Script — 100% Parity Push
# After MinGW ready, run this

Write-Host "🔥 RustStudio 100% Build — GNU Toolchain"
Write-Host "Time: $(Get-Date)"

# Setup paths
$env:Path = "D:\mingw64\bin;$env:USERPROFILE\.cargo\bin;$env:Path"
$env:CARGO = "$env:USERPROFILE\.cargo\bin\cargo.exe"

# Verify toolchain
Write-Host "`n✅ Toolchain check:"
& gcc --version
& "$env:CARGO" --version

# Build
Write-Host "`n🏗️  Building all crates..."
cd D:\RustStudio
& "$env:CARGO" build --release --all 2>&1 | Select-Object -Last 50

Write-Host "`n✅ Build complete!"
Write-Host "Binaries:"
Get-ChildItem D:\RustStudio\target\release\*.exe | Select-Object Name, @{N='SizeMB';E={[math]::Round($_.Length/1MB,2)}}

Write-Host "`n🚀 Ready to run:"
Write-Host "  CLI:  D:\RustStudio\target\release\ruststudio.exe"
Write-Host "  GUI:  D:\RustStudio\target\release\rbx-editor.exe"
Write-Host "  TUI:  D:\RustStudio\target\release\rbx-tui.exe"
