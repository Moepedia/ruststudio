#!/bin/bash
# RustStudio 100% — Linux VM Quick Setup
# Run this on fresh Ubuntu/Debian

set -e

echo "🔥 RustStudio 100% Setup — Linux"
echo "================================="
echo ""

# 1. Install dependencies
echo "📦 Installing dependencies..."
sudo apt update
sudo apt install -y \
    build-essential \
    pkg-config \
    libssl-dev \
    curl \
    git \
    cmake \
    libx11-dev \
    libxcursor-dev \
    libxrandr-dev \
    libxi-dev \
    libasound2-dev \
    libpulse-dev \
    mesa-common-dev \
    libgl1-mesa-dev

# 2. Install Rust
echo ""
echo "🦀 Installing Rust..."
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source "$HOME/.cargo/env"

# 3. Verify
echo ""
echo "✅ Verification:"
rustc --version
cargo --version
gcc --version

# 4. Clone/mount project
echo ""
echo "📂 Mount D:/RustStudio or git clone to ~/RustStudio"
echo "   For Windows mount: sudo mkdir -p /mnt/d && sudo mount -t drvfs D: /mnt/d"

# 5. Build
echo ""
echo "🏗️  Building RustStudio (10-15 min)..."
cd ~/RustStudio || cd /mnt/d/RustStudio || { echo "Project not found"; exit 1; }
cargo build --release --all

echo ""
echo "✅ BUILD COMPLETE!"
echo ""
echo "Binaries:"
ls -lh target/release/ruststudio target/release/rbx-editor 2>/dev/null
echo ""
echo "🚀 Run: ./target/release/ruststudio"
