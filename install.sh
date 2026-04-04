#!/usr/bin/env bash
# Claw Code - One-Line Installer
# Usage: curl -fsSL https://raw.githubusercontent.com/vikrant-project/claw-code/main/install.sh | sh

set -e

echo "=============================================="
echo "  Installing Claw Code CLI Agent"
echo "  The fastest, most powerful AI CLI tool"
echo "=============================================="
echo ""

# Detect OS and architecture
OS="$(uname -s)"
ARCH="$(uname -m)"

echo "Detected: $OS $ARCH"

# Check if Rust is installed
if ! command -v cargo &> /dev/null; then
    echo "⚠️  Rust not found. Installing Rust..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source "$HOME/.cargo/env"
    echo "✓ Rust installed successfully"
fi

echo ""
echo "Installing Claw Code..."
echo ""

# Install from crates.io (or build from source if not published)
if cargo install --list | grep -q "claw-cli"; then
    echo "Claw Code is already installed. Updating..."
    cargo install claw-cli --force
else
    # Try to install from crates.io
    if ! cargo install claw-cli 2>/dev/null; then
        echo "Installing from source..."
        # Clone and build from source
        TEMP_DIR=$(mktemp -d)
        cd "$TEMP_DIR"
        git clone https://github.com/vikrant-project/claw-code.git
        cd claw-code
        cargo build --release
        cargo install --path crates/claw-cli
        cd -
        rm -rf "$TEMP_DIR"
    fi
fi

echo ""
echo "=============================================="
echo "✓ Claw Code installed successfully!"
echo "=============================================="
echo ""
echo "Quick Start:"
echo "  1. Run 'claw' to start the interactive agent"
echo "  2. First time? Run 'claw setup' to configure"
echo "  3. Get help: claw --help"
echo ""
echo "Documentation: https://github.com/vikrant-project/claw-code"
echo ""
