#!/bin/bash
# Complete Rust Installation and Build Script

echo "=============================================="
echo "Installing Rust via rustup..."
echo "=============================================="
echo ""

# Check if rustup exists
if command -v rustup &> /dev/null; then
    echo "✅ rustup found, updating..."
    rustup update stable
    rustup default stable
else
    echo "📦 Installing rustup (Rust installer)..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    
    # Source the cargo environment
    source "$HOME/.cargo/env"
    
    echo ""
    echo "✅ rustup installed successfully!"
fi

echo ""
echo "Current Rust version:"
rustc --version
cargo --version

echo ""
echo "=============================================="
echo "Cleaning previous build..."
echo "=============================================="
cargo clean

echo ""
echo "=============================================="
echo "Building claw-code (this may take a few minutes)..."
echo "=============================================="
cargo build --release

if [ $? -eq 0 ]; then
    echo ""
    echo "=============================================="
    echo "✅ BUILD SUCCESSFUL!"
    echo "=============================================="
    echo ""
    echo "Binary location: ./target/release/claw"
    echo ""
    echo "To test it:"
    echo "  ./target/release/claw --help"
    echo ""
    echo "To install globally:"
    echo "  cargo install --path crates/claw-cli"
    echo ""
    echo "After installing globally, run:"
    echo "  claw setup"
    echo ""
else
    echo ""
    echo "❌ Build failed. Check the errors above."
    exit 1
fi
