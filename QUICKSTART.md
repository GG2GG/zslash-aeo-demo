# ⚡ AEO Demo - Quick Start

## Prerequisites
1. Rust: https://rustup.rs
2. Ollama: https://ollama.ai

## Run (3 commands)

```bash
# 1. Pull the model
ollama pull nomic-embed-text

# 2. Navigate to project
cd /Users/gautham.ganesh/Documents/ZSlash-AEO/zslash-aeo-demo

# 3. Run
cargo run --release
```

Open: **http://localhost:3000**

---

## Demo Flow

1. **Enter URL**: `https://stripe.com/docs`
2. **Click**: "Analyze for AI"
3. **Wait**: 30-60 seconds
4. **View Results**:
   - AEO Score (0-100)
   - Topics detected
   - Improvement suggestions
5. **Try Search**: "What is this about?"

---

## Architecture

```
URL → Crawler → Chunker → Embedder (Ollama) → Vector Store → Scorer → UI
                                    ↓
                              Search Engine
```

---

## API Endpoints

- `GET /health` - Status check
- `POST /analyze` - Analyze website
- `GET /search?query=...` - Semantic search
- `GET /vectors` - View sample vectors

---

## Project Structure

```
zslash-aeo-demo/
├── src/
│   ├── main.rs          # Axum server
│   ├── crawler.rs       # HTML parser
│   ├── chunker.rs       # Content splitter
│   ├── embedder.rs      # Ollama integration
│   ├── vector_store.rs  # In-memory DB
│   ├── scorer.rs        # AEO algorithm
│   ├── search.rs        # Semantic search
│   └── analyzer.rs      # Pipeline
├── static/
│   └── index.html       # UI
└── README.md            # Full docs
```

---

## Scoring (0-100)

- **Structure** (40): Title, headings, lists
- **Coverage** (30): Content depth
- **Quality** (30): Chunk size, vector count

---

## Troubleshooting

**Ollama not ready?**
```bash
ollama serve
```

**Build fails?**
```bash
cargo clean
cargo build --release
```

**Port 3000 in use?**
- Edit `main.rs` line 43 to change port

---

## Documents

- **[README.md](file:///Users/gautham.ganesh/Documents/ZSlash-AEO/zslash-aeo-demo/README.md)** - Full documentation
- **[DEMO.md](file:///Users/gautham.ganesh/Documents/ZSlash-AEO/zslash-aeo-demo/DEMO.md)** - Investor pitch script
- **[walkthrough.md](file:///Users/gautham.ganesh/.gemini/antigravity/brain/c36cd576-2836-46a0-80b4-9103481e8907/walkthrough.md)** - Implementation details

---

**Ready to demo in 2 minutes!**
