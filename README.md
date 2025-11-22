# AEO V3 Platform

The Agent Experience Optimization (AEO) Platform V3.
Transform your website into an AI-ready asset.

## Prerequisites
1. **Rust**: Install via `rustup`.
2. **Ollama**: Install and run locally.
   - Pull models:
     ```bash
     ollama pull nomic-embed-text
     ollama pull llama3
     ```

## Running Locally
1. **Start Ollama**: Ensure `ollama serve` is running.
2. **Run the Server**:
   ```bash
   cargo run
   ```
3. **Access Dashboard**: Open `http://localhost:3000` in your browser.

## Docker Setup
1. **Build and Run**:
   ```bash
   ./start.sh
   ```

## Key Features
- **Multi-Site Management**: Analyze and track multiple clients.
- **AI Visibility Simulator**: See how AI agents answer questions about your brand.
- **Content Blueprint**: Generate optimized content structures instantly.
- **Business Insights**: Get actionable "AI Persona" and "Brand Intent" analysis.
- **Secure**: Basic API key authentication for write operations.
