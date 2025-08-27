#!/bin/bash
# 
# Cross-compilation build script for Ubuntu binaries
# This script attempts multiple methods to create Linux-compatible binaries
#

set -e

echo "=== SSH Tunnel Server - Linux Build Script ==="

# Method 1: Try building with specific linker flags
echo "Attempting to build with custom linker..."
if command -v x86_64-linux-gnu-gcc >/dev/null 2>&1; then
    echo "Found x86_64-linux-gnu-gcc, trying to build..."
    CC=x86_64-linux-gnu-gcc \
    RUSTFLAGS="-C linker=x86_64-linux-gnu-gcc" \
    cargo build --release --target x86_64-unknown-linux-gnu
    
    if [ $? -eq 0 ]; then
        echo "✓ Successfully built with gnu toolchain"
        mkdir -p ubuntu-binaries
        cp target/x86_64-unknown-linux-gnu/release/tunnel-server ubuntu-binaries/
        cp target/x86_64-unknown-linux-gnu/release/tunnel-client ubuntu-binaries/
        echo "Binaries available in ubuntu-binaries/"
        exit 0
    fi
fi

# Method 2: Try static musl build with CC override
echo "Attempting static musl build..."
if command -v musl-gcc >/dev/null 2>&1; then
    echo "Found musl-gcc, trying to build..."
    CC=musl-gcc \
    RUSTFLAGS="-C target-feature=+crt-static -C linker=musl-gcc" \
    cargo build --release --target x86_64-unknown-linux-musl
    
    if [ $? -eq 0 ]; then
        echo "✓ Successfully built with musl toolchain"
        mkdir -p ubuntu-binaries
        cp target/x86_64-unknown-linux-musl/release/tunnel-server ubuntu-binaries/
        cp target/x86_64-unknown-linux-musl/release/tunnel-client ubuntu-binaries/
        echo "Binaries available in ubuntu-binaries/"
        exit 0
    fi
fi

# Method 3: Provide instructions for building on Ubuntu
echo "❌ Cross-compilation failed on this system"
echo ""
echo "To build Ubuntu-compatible binaries, please run the following on an Ubuntu system:"
echo ""
echo "1. Install Rust:"
echo "   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
echo "   source ~/.cargo/env"
echo ""
echo "2. Install build dependencies:"
echo "   sudo apt-get update"
echo "   sudo apt-get install -y build-essential pkg-config libssl-dev"
echo ""
echo "3. Build the project:"
echo "   cargo build --release"
echo ""
echo "4. The binaries will be in target/release/:"
echo "   - tunnel-server"
echo "   - tunnel-client"
echo ""
echo "Alternatively, you can use GitHub Actions to automatically build the binaries."
echo "Push this code to GitHub and check the Actions tab for the built artifacts."

exit 1