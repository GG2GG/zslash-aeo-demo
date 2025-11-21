#!/bin/bash

echo "🚀 Setting up AEO Demo..."
echo ""

# Check if Rust is installed
if ! command -v cargo &> /dev/null; then
    echo "❌ Rust is not installed"
    echo "Please install Rust from: https://rustup.rs"
    exit 1
fi

echo "✅ Rust is installed"

# Check if Ollama is installed
if ! command -v ollama &> /dev/null; then
    echo "❌ Ollama is not installed"
    echo "Please install Ollama from: https://ollama.ai"
    exit 1
fi

echo "✅ Ollama is installed"

# Pull the embedding model
echo ""
echo "📥 Pulling Ollama embedding model..."
ollama pull nomic-embed-text

if [ $? -ne 0 ]; then
    echo "❌ Failed to pull Ollama model"
    exit 1
fi

echo "✅ Ollama model ready"

# Build the project
echo ""
echo "🔨 Building Rust project..."
cargo build --release

if [ $? -ne 0 ]; then
    echo "❌ Build failed"
    exit 1
fi

echo "✅ Build successful"

echo ""
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "🎉 Setup complete!"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""
echo "To run the demo:"
echo "  cargo run --release"
echo ""
echo "Then open: http://localhost:3000"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
