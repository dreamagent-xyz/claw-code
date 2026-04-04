# 🔧 Quick Fix: Rust Version Issue

If you're getting an error about `edition2024` feature when running `cargo build --release`, it means your Rust version is too old.

## The Error
```
error: failed to download replaced source registry `crates-io`
feature `edition2024` is required
The package requires the Cargo feature called `edition2024`, but that feature is not stabilized in this version of Cargo (1.75.0).
```

## Quick Fix (Recommended)

Run the automated fix script:

```bash
cd ~/claw-code  # or wherever you cloned the repo
chmod +x fix-and-build.sh
./fix-and-build.sh
```

This script will:
1. Update Rust to the latest stable version
2. Clean previous build artifacts
3. Build the project
4. Show you where the binary is located

## Manual Fix

If you prefer to do it manually:

### Step 1: Update Rust
```bash
rustup update stable
rustup default stable
```

### Step 2: Verify Version
```bash
rustc --version  # Should show 1.83.0 or newer
cargo --version
```

### Step 3: Clean and Build
```bash
cargo clean
cargo build --release
```

## If rustup is not installed

If you get "rustup: command not found", install Rust first:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

Then follow the steps above.

## After Successful Build

The binary will be at: `./target/release/claw`

### Option 1: Install globally
```bash
cargo install --path crates/claw-cli
```

Then run from anywhere:
```bash
claw
```

### Option 2: Run directly
```bash
./target/release/claw
```

### Option 3: Add to PATH
```bash
export PATH="$PWD/target/release:$PATH"
claw
```

## Still Having Issues?

1. **Check your Rust version:**
   ```bash
   rustc --version
   ```
   Should be **1.83.0 or newer**

2. **Clean everything and rebuild:**
   ```bash
   rm -rf target
   cargo clean
   cargo build --release
   ```

3. **If you're on an older OS:** You might need to install from a newer Rust toolchain:
   ```bash
   rustup toolchain install stable
   rustup default stable
   ```

## Minimum Requirements

- **Rust:** 1.83.0 or newer
- **Cargo:** 1.83.0 or newer
- **OS:** Ubuntu 20.04+, Debian 11+, macOS 10.15+, Windows 10+

## Need Help?

Open an issue at: https://github.com/vikrant-project/claw-code/issues
