#!/bin/bash
# Complete build script with all dependencies

echo "=============================================="
echo "Installing System Dependencies..."
echo "=============================================="
echo ""

# Install required system packages
sudo apt-get update
sudo apt-get install -y pkg-config libssl-dev

echo ""
echo "✅ System dependencies installed!"
echo ""
echo "=============================================="
echo "Building claw-code..."
echo "=============================================="
echo ""

# Clean and build
cargo clean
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
    echo "After installing globally, you can run:"
    echo "  claw setup    # Configure API keys"
    echo "  claw          # Start interactive mode"
    echo ""
else
    echo ""
    echo "❌ Build failed. Check the errors above."
    exit 1
fi
