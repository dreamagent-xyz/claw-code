# Claw Code Installer for Windows
# Usage: powershell -c "irm https://raw.githubusercontent.com/vikrant-project/claw-code/main/install.ps1 | iex"

Write-Host "=============================================="
Write-Host "  Installing Claw Code CLI Agent"
Write-Host "  The fastest, most powerful AI CLI tool"
Write-Host "=============================================="
Write-Host ""

# Check if Rust is installed
$rustInstalled = Get-Command cargo -ErrorAction SilentlyContinue
if (-not $rustInstalled) {
    Write-Host "⚠️  Rust not found. Installing Rust..."
    Invoke-WebRequest -Uri "https://win.rustup.rs/x86_64" -OutFile "rustup-init.exe"
    .\rustup-init.exe -y
    Remove-Item rustup-init.exe
    $env:Path += ";$env:USERPROFILE\.cargo\bin"
    Write-Host "✓ Rust installed successfully"
}

Write-Host ""
Write-Host "Installing Claw Code..."
Write-Host ""

# Install claw-cli
try {
    cargo install claw-cli
} catch {
    Write-Host "Installing from source..."
    $tempDir = New-TemporaryFile | ForEach-Object { Remove-Item $_; New-Item -ItemType Directory -Path $_ }
    Set-Location $tempDir
    git clone https://github.com/vikrant-project/claw-code.git
    Set-Location claw-code
    cargo build --release
    cargo install --path crates/claw-cli
    Set-Location ..
    Remove-Item -Recurse -Force claw-code
}

Write-Host ""
Write-Host "=============================================="
Write-Host "✓ Claw Code installed successfully!"
Write-Host "=============================================="
Write-Host ""
Write-Host "Quick Start:"
Write-Host "  1. Run 'claw' to start the interactive agent"
Write-Host "  2. First time? Run 'claw setup' to configure"
Write-Host "  3. Get help: claw --help"
Write-Host ""
Write-Host "Documentation: https://github.com/vikrant-project/claw-code"
Write-Host ""
