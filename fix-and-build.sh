#!/bin/bash
# Rust Update and Build Script for Claw Code

echo "==================================="
echo "Updating Rust to latest stable..."
echo "==================================="
echo ""

# Update rustup and Rust toolchain
rustup update stable
rustup default stable

echo ""
echo "Current Rust version:"
rustc --version
cargo --version

echo ""
echo "==================================="
echo "Cleaning previous build..."
echo "==================================="
cargo clean

echo ""
echo "==================================="
echo "Building claw-code..."
echo "==================================="
cargo build --release

if [ $? -eq 0 ]; then
    echo ""
    echo "✅ Build successful!"
    echo ""
    echo "Binary location: ./target/release/claw"
    echo ""
    echo "To install globally, run:"
    echo "  cargo install --path crates/claw-cli"
    echo ""
    echo "Or run directly:"
    echo "  ./target/release/claw"
else
    echo ""
    echo "❌ Build failed. Check the errors above."
    exit 1
fi
