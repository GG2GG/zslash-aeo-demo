# AEO Demo - System Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                         USER / BROWSER                          │
│                     http://localhost:3000                       │
└──────────────────────────┬──────────────────────────────────────┘
                           │
                           ▼
┌─────────────────────────────────────────────────────────────────┐
│                      FRONTEND (UI Layer)                        │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐         │
│  │   URL Input  │  │   Results    │  │   Search     │         │
│  │   & Analyze  │  │   Display    │  │   Interface  │         │
│  └──────────────┘  └──────────────┘  └──────────────┘         │
│              static/index.html (Vanilla JS)                     │
└──────────────────────────┬──────────────────────────────────────┘
                           │ HTTP/JSON
                           ▼
┌─────────────────────────────────────────────────────────────────┐
│                    BACKEND (Rust/Axum)                          │
│  ┌────────────────────────────────────────────────────────┐    │
│  │                   API Routes (main.rs)                  │    │
│  │  GET /health  │  POST /analyze  │  GET /search        │    │
│  └────────────────────────────────────────────────────────┘    │
│                           │                                     │
│                           ▼                                     │
│  ┌────────────────────────────────────────────────────────┐    │
│  │               Analyzer (analyzer.rs)                    │    │
│  │           Orchestrates the entire pipeline              │    │
│  └────────────────────────────────────────────────────────┘    │
│                           │                                     │
│         ┌─────────────────┼─────────────────┐                  │
│         ▼                 ▼                 ▼                  │
│  ┌──────────┐      ┌──────────┐     ┌──────────┐             │
│  │ Crawler  │      │ Chunker  │     │ Embedder │             │
│  │  (HTTP)  │  →   │ (Split)  │  →  │ (Ollama) │             │
│  └──────────┘      └──────────┘     └──────────┘             │
│    crawler.rs      chunker.rs        embedder.rs              │
│                                           │                     │
│                                           ▼                     │
│  ┌────────────────────────────────────────────────────────┐    │
│  │           Vector Store (vector_store.rs)               │    │
│  │          HashMap<String, VectorEntry>                  │    │
│  │      In-Memory | Fast | Zero Dependencies             │    │
│  └────────────────────────────────────────────────────────┘    │
│                           │                                     │
│         ┌─────────────────┴─────────────────┐                  │
│         ▼                                   ▼                  │
│  ┌──────────────┐                   ┌──────────────┐          │
│  │   Scorer     │                   │   Search     │          │
│  │  (AEO 0-100) │                   │  (Cosine)    │          │
│  └──────────────┘                   └──────────────┘          │
│    scorer.rs                          search.rs                │
└─────────────────────────────────────────────────────────────────┘
                           │
                           ▼
┌─────────────────────────────────────────────────────────────────┐
│                    Ollama (Local Service)                       │
│              http://localhost:11434/api/embeddings              │
│                   Model: nomic-embed-text                       │
│                   Output: 768-dim vectors                       │
└─────────────────────────────────────────────────────────────────┘

==================================================================
                         DATA FLOW
==================================================================

1. ANALYSIS PIPELINE:
   User enters URL
      ↓
   Crawler fetches HTML
      ↓
   Chunker splits into semantic pieces
      ↓
   Embedder calls Ollama for each chunk
      ↓
   Vector Store saves (chunk + embedding)
      ↓
   Scorer calculates AEO score (0-100)
      ↓
   Returns: {score, topics, suggestions, structure}

2. SEARCH PIPELINE:
   User enters query
      ↓
   Embedder generates query vector
      ↓
   Search calculates cosine similarity with all stored vectors
      ↓
   Returns: Top 5 matches sorted by similarity

==================================================================
                      KEY COMPONENTS
==================================================================

Crawler:    Scraper library | Extracts title, H1-H3, <p>, <li>
Chunker:    Smart splitting | Max 300 chars | Preserves types
Embedder:   Ollama API client | nomic-embed-text | Async
VectorStore: HashMap | O(1) lookup | Thread-safe (RwLock)
Scorer:     Structure(40) + Coverage(30) + Quality(30) = 100
Search:     Cosine similarity | dot(a,b) / (||a|| * ||b||)
Analyzer:   Pipeline orchestrator | Error handling | Logging

==================================================================
                      TECH STACK
==================================================================

Language:     Rust (2021 edition)
Web:          Axum 0.7 + Tokio async runtime
HTTP Client:  Reqwest 0.11
HTML Parser:  Scraper 0.19
Serialization: Serde + serde_json
CORS:         tower-http
Storage:      In-memory HashMap
Frontend:     Vanilla HTML/CSS/JS
Embeddings:   Ollama local service

==================================================================
                    PERFORMANCE
==================================================================

Analysis Time:    30-60 seconds (depends on Ollama)
Memory Usage:     ~50MB (small sites) | ~200MB (large sites)
Vector Dimension: 768 floats = 3KB per vector
Concurrent:       Yes (RwLock for shared state)
Database:         None (purely in-memory)
API Costs:        $0 (100% local)

==================================================================
                   DEPLOYMENT
==================================================================

Development:   cargo run
Production:    cargo build --release
                ./target/release/aeo-demo
Port:          3000
Dependencies:  Rust + Ollama (both free)
Platform:      macOS, Linux, Windows
