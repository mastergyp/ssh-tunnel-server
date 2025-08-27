# Build script to create Ubuntu-compatible binaries
# This script will be run on Ubuntu or in a Linux container

# Install dependencies (run this on Ubuntu)
# sudo apt-get update && sudo apt-get install -y build-essential pkg-config libssl-dev

# Install Rust (if not already installed)
# curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
# source ~/.cargo/env

# Build the binaries
cargo build --release

# The binaries will be in target/release/
# - tunnel-server
# - tunnel-client

echo "Linux binaries should be in target/release/"
echo "Copy these files to your Ubuntu server:"
echo "- target/release/tunnel-server"
echo "- target/release/tunnel-client"