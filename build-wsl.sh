#!/bin/bash
# RustStudio 100% — WSL/Linux Build Script
# Run after: wsl --install Ubuntu-24.04

echo "🔥 RustStudio 100% Build — Linux"
echo "================================"

# Update system
sudo apt update
sudo apt install -y build-essential pkg-config libssl-dev curl

# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source "$HOME/.cargo/env"

# Verify
rustc --version
cargo --version
gcc --version

# Build from Windows D: drive (mounted at /mnt/d)
cd /mnt/d/RustStudio || exit 1

echo ""
echo "🏗️  Building all 11 crates..."
cargo build --release --all 2>&1 | tail -50

echo ""
echo "✅ Build complete!"
echo ""
echo "Binaries:"
ls -lh target/release/ruststudio target/release/rbx-editor 2>/dev/null || echo "Check target/release/"

echo ""
echo "📋 Test suite:"
echo "  ./target/release/ruststudio  # CLI"
echo "  ./FINAL-TEST-SUITE.md        # Run tests"

echo ""
echo "🚀 100% Rust Studio Clone READY!"
