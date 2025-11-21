# 🤖 AEO Demo - Agent Experience Optimization

A **lightweight, local, state-of-the-art** demo system that shows how websites can be optimized for AI agents and LLMs using vector embeddings.

Built with **Rust** + **Ollama** + **Zero external dependencies**.

---

## 🎯 What This Demo Shows

1. **Website → Vector Embeddings** - How a website is converted into semantic vectors
2. **AI Understanding** - How an AI agent "sees" and understands your site
3. **AEO Score (0-100)** - How well your site is optimized for AI agents
4. **Semantic Search** - Vector-based search vs. keyword search

---

## ⚡ Quick Start (2 Minutes)

### Prerequisites

1. **Rust** - Install from https://rustup.rs
2. **Ollama** - Install from https://ollama.ai

### Setup

```bash
# 1. Install Ollama model
ollama pull nomic-embed-text

# 2. Build and run
cd zslash-aeo-demo
cargo run --release

# 3. Open browser
open http://localhost:3000
```

**That's it!** The demo is ready.

---

## 📊 How to Demo (60 Second Pitch)

### Step 1: Open the UI
- Navigate to `http://localhost:3000`
- You'll see a beautiful gradient interface

### Step 2: Analyze a Website
```
Enter URL: https://example.com
Click: "Analyze for AI"
Wait: 30-60 seconds
```

### Step 3: Show Results

The demo displays:

**A) AEO Score Card**
- Large score number (0-100)
- Pages analyzed
- Content chunks created
- Vector embeddings generated

**B) Content Structure**
- Number of titles
- Number of headings (H1-H3)
- Number of paragraphs
- Number of lists

**C) Topic Map**
- Top 5 detected topics from the content
- Extracted using word frequency analysis

**D) AI Improvement Suggestions**
- Actionable recommendations like:
  - "Add more structured headings"
  - "Include bullet lists"
  - "Add FAQ section"

**E) Semantic Search**
- Type: "What is this site about?"
- Shows top 5 matching chunks with similarity scores
- Demonstrates vector search in action

---

## 🏗️ Architecture

```
User enters URL
    ↓
Rust Backend (Axum)
    ↓
1. Crawler → Fetches HTML
2. Chunker → Breaks into semantic pieces
3. Embedder → Calls Ollama (nomic-embed-text)
4. Vector Store → Saves in-memory (HashMap)
5. Scorer → Calculates AEO score
6. Search → Cosine similarity search
    ↓
Returns JSON → Beautiful UI displays results
```

---

## 🔌 API Endpoints

### GET /health
Check system and Ollama status

```json
{
  "status": "ok",
  "ollama_ready": true
}
```

### POST /analyze
Analyze a website

**Request:**
```json
{
  "url": "https://example.com"
}
```

**Response:**
```json
{
  "aeo_score": 75,
  "url": "https://example.com",
  "pages_analyzed": 1,
  "total_chunks": 42,
  "total_vectors": 42,
  "topics": ["Example", "Domain", "Illustrative", "Content", "Information"],
  "suggestions": [
    "Add more structured headings (H1, H2, H3) for better AI navigation",
    "Add an FAQ section to address common agent queries"
  ],
  "structure_breakdown": {
    "titles": 1,
    "headings": 3,
    "paragraphs": 25,
    "lists": 13
  }
}
```

### GET /search?query=your+question
Semantic search across vectors

**Response:**
```json
[
  {
    "chunk": "Example Domain. This domain is for use in illustrative examples...",
    "url": "https://example.com",
    "similarity": 0.87,
    "chunk_type": "Paragraph"
  }
]
```

### GET /vectors
Get sample vectors (first 10 for demo)

**Response:**
```json
[
  {
    "id": "vec_1",
    "url": "https://example.com",
    "chunk": "Example Domain",
    "chunk_type": "Title",
    "vector_preview": [0.241, -0.988, 0.122, ...]
  }
]
```

---

## 📁 Project Structure

```
zslash-aeo-demo/
├── Cargo.toml              # Dependencies
├── src/
│   ├── main.rs            # Axum server + routes
│   ├── crawler.rs         # HTML fetching & parsing
│   ├── chunker.rs         # Content chunking
│   ├── embedder.rs        # Ollama integration
│   ├── vector_store.rs    # In-memory vector database
│   ├── scorer.rs          # AEO score calculation
│   ├── search.rs          # Semantic search
│   └── analyzer.rs        # Orchestration
├── static/
│   └── index.html         # Beautiful UI
└── README.md              # This file
```

---

## 🧮 AEO Scoring Algorithm

The score (0-100) is calculated from three components:

### 1. Structure Score (40 points)
- Has title: +10
- Has 3+ headings: +15 (1+ headings: +7)
- Has lists: +15

### 2. Content Coverage (30 points)
- 5000+ chars: 30 pts
- 2000+ chars: 20 pts
- 1000+ chars: 15 pts
- <1000 chars: 10 pts

### 3. Chunk Quality (30 points)
- Optimal chunk size (50-300 chars): +15
- Number of vectors (20+: 15 pts, 10+: 10 pts)

**Total: Structure + Coverage + Quality = AEO Score**

---

## 🎨 UI Features

- **Gradient Design** - Modern purple gradient
- **Real-time Updates** - Shows analysis progress
- **Responsive Layout** - Works on all screen sizes
- **Loading States** - Visual feedback during analysis
- **Clean Typography** - San Francisco / Segoe UI
- **Color-coded Results** - Easy to scan metrics
- **Interactive Search** - Live semantic search

---

## 🔧 Technical Details

### Stack
- **Backend:** Rust (Axum framework)
- **Async Runtime:** Tokio
- **HTTP Client:** Reqwest
- **HTML Parser:** Scraper
- **Embeddings:** Ollama (nomic-embed-text)
- **Vector Store:** In-memory HashMap
- **Frontend:** Vanilla HTML/CSS/JS

### Why This Stack?

✅ **No Cloud APIs** - 100% local  
✅ **No Databases** - Pure in-memory  
✅ **Fast** - Rust + zero-copy  
✅ **Simple** - One command to run  
✅ **Free** - No API costs  

---

## 🚀 Demo Script for Investors

### Opening (15 seconds)
> "This is an AEO demo - Agent Experience Optimization. Just like SEO optimizes for Google, AEO optimizes for AI agents."

### Live Demo (30 seconds)
1. Type URL: `https://news.ycombinator.com`
2. Click "Analyze for AI"
3. While loading: "We're crawling the site, chunking content, and generating embeddings using Ollama"
4. Show results: "Score of 68/100. Here are the topics detected, and specific suggestions to improve."

### Search Demo (15 seconds)
5. Type: "What is this site about?"
6. Show results: "Semantic search using vector similarity - much better than keywords"

### Closing
> "This runs 100% locally, no cloud, no costs. Built in Rust with Ollama. Perfect foundation for production AEO systems."

---

## 💡 What Makes This Special?

1. **Production-Ready Scoring** - Real algorithm, not random numbers
2. **Actionable Insights** - Specific suggestions, not generic advice
3. **Live Semantic Search** - Actual vector search working
4. **Beautiful UI** - Looks premium, not a prototype
5. **Fully Local** - Zero dependencies on external services
6. **One Command** - `cargo run` and you're done

---

## 🎯 Suggested Demo Sites

**Good AEO Scores:**
- https://stripe.com/docs
- https://tailwindcss.com
- https://github.com

**Medium Scores:**
- https://news.ycombinator.com
- https://example.com

**Low Scores:**
- Single-page sites
- Image-heavy sites
- Sites without structure

---

## 🔮 Future Enhancements

Want to extend this demo?

- [ ] Multi-page crawling
- [ ] Persistent storage (SQLite)
- [ ] More embedding models
- [ ] Comparison mode (before/after)
- [ ] Export reports
- [ ] API analytics
- [ ] Custom scoring weights
- [ ] Real-time monitoring

---

## 📝 License

MIT

---

## 🤝 Support

Need help?
1. Check Ollama is running: `ollama list`
2. Check server logs in terminal
3. Check browser console (F12)

---

**Built with ❤️ for the AI-first future**
