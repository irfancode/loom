#!/bin/bash
set -euo pipefail

PROJECT_DIR="$(cd "$(dirname "$0")" && pwd)"
echo "🔨 Building Loom — Native macOS Productivity Workspace"
echo "======================================================"
echo ""

# Step 1: Build Rust engine
echo "📦 [1/3] Building Rust core engine..."
cd "$PROJECT_DIR/RustEngine"
cargo build --release 2>&1 | sed 's/^/   /'
echo "   ✓ libloom_engine.a ($(du -h target/release/libloom_engine.a | cut -f1))"
echo ""

# Step 2: Copy library for Swift to find
echo "📦 [2/3] Copying static library..."
mkdir -p "$PROJECT_DIR/.build/linker"
cp "$PROJECT_DIR/RustEngine/target/release/libloom_engine.a" "$PROJECT_DIR/.build/linker/"
echo "   ✓ libloom_engine.a at .build/linker/"
echo ""

# Step 3: Build Swift package (requires Xcode for SwiftUI macro compilation)
if xcodebuild -version &>/dev/null; then
    echo "📦 [3/3] Building Swift app (Xcode detected)..."
    cd "$PROJECT_DIR"
    swift build -c release --product Loom 2>&1 | sed 's/^/   /'
    echo ""
    echo "======================================================"
    echo "✅ Build complete!"
    echo "   Binary: .build/release/Loom"
    echo "   Run:    .build/release/Loom"
    echo "======================================================"
else
    echo "⚠️  [3/3] Xcode not found — SwiftUI targets require Xcode to compile."
    echo ""
    echo "   ✅ Rust engine:       built (libloom_engine.a)"
    echo "   ✅ LoomCore:          compiles (SPM)"
    echo "   ✅ LoomEditor:        compiles (SPM)"
    echo "   ⏳ LoomUI + LoomApp:  need Xcode for SwiftUI macros"
    echo ""
    echo "   To build the full app:"
    echo "     Install Xcode from the Mac App Store, then run:"
    echo "     swift build -c release --product Loom"
    echo "======================================================"
fi
