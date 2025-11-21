# 🎯 2-Minute Investor Demo Script

## Pre-Demo Setup (30 seconds before)

```bash
# Terminal 1: Start Ollama (if not running)
ollama serve

# Terminal 2: Start the AEO demo
cd zslash-aeo-demo
cargo run --release
```

Wait for: `🚀 AEO Demo Server running on http://localhost:3000`

---

## Demo Flow (2 minutes)

### 1. Introduction (15 seconds)

**Say this while opening browser:**

> "This is a live demo of Agent Experience Optimization - or AEO. Just like SEO optimizes for search engines, AEO optimizes websites for AI agents and LLMs."

**Action:** Navigate to `http://localhost:3000`

---

### 2. The Problem (10 seconds)

**Say:**

> "Most websites today are unreadable by AI agents. They don't know what's important, what topics you cover, or how content is structured."

---

### 3. Live Analysis (60 seconds)

**Action:** Type URL: `https://stripe.com/docs` (or `https://news.ycombinator.com`)

**Say while typing:**

> "Let's analyze a real website. I'll use Stripe's documentation."

**Action:** Click "Analyze for AI"

**Say while loading (30-60 seconds):**

> "In real-time, we're:
> - Crawling the page
> - Breaking content into semantic chunks  
> - Generating vector embeddings using Ollama - 100% local, no cloud
> - Calculating an AEO score based on structure, coverage, and quality"

**When results appear:**

> "And here we go. Score of [X] out of 100."

**Point to each section:**

1. **Score card**: "Overall optimization score"
2. **Structure breakdown**: "Shows titles, headings, paragraphs, lists"
3. **Topics detected**: "AI-extracted topics from the content"
4. **Suggestions**: "Actionable improvements - like 'add FAQ section' or 'improve heading structure'"

---

### 4. Semantic Search Demo (25 seconds)

**Action:** In search box, type: `What payment methods are supported?` (or `What is this site about?`)

**Say:**

> "Now the magic - semantic search using vectors."

**Action:** Click Search

**Say:**

> "Instead of keyword matching, we're using cosine similarity on embeddings. See the similarity scores - 87%, 82%, etc. This is how AI agents actually understand content."

---

### 5. Technical Highlight (10 seconds)

**Say:**

> "Built in Rust for speed, using Ollama for embeddings. Zero cloud dependencies, zero API costs. Runs entirely on localhost."

---

### 6. The Close (10 seconds)

**Say:**

> "This is the foundation for production AEO systems. We can score any website, provide specific optimizations, and help companies prepare for the AI-first future."

**Optional:** Open another browser tab to `http://localhost:3000/health` and show:
```json
{"status":"ok","ollama_ready":true}
```

---

## Backup Sites to Demo

**High scores (70-85):**
- https://stripe.com/docs
- https://tailwindcss.com
- https://docs.github.com

**Medium scores (50-70):**
- https://news.ycombinator.com
- https://reddit.com
- https://example.com

**Lower scores (30-50):**
- Personal blogs
- Image-heavy marketing sites

---

## Common Questions & Answers

**Q: How long does analysis take?**
> A: 30-60 seconds for most pages. Depends on content volume and Ollama speed.

**Q: Can it analyze multiple pages?**
> A: This demo does single-page. Production version crawls entire sites.

**Q: What if Ollama isn't running?**
> A: The /health endpoint shows `ollama_ready: false`. Just run `ollama serve` in another terminal.

**Q: Can you change the scoring algorithm?**
> A: Absolutely. It's all in `scorer.rs` - we can weight different factors based on industry needs.

**Q: What about privacy?**
> A: 100% local. No data leaves your machine. No external APIs.

---

## Emergency Fallback

**If Ollama is slow or not responding:**

1. Check `/health` endpoint: `curl http://localhost:3000/health`
2. Restart Ollama: `pkill ollama && ollama serve`
3. Use pre-analyzed results (show README examples)
4. Focus on the architecture diagram and technical stack

---

## Post-Demo Technical Deep Dive

If they want to see the code:

```bash
# Show project structure
tree -L 2

# Show scoring algorithm
cat src/scorer.rs | grep -A 20 "calculate_aeo_score"

# Show vector search
cat src/search.rs | grep -A 15 "cosine_similarity"
```

---

**Remember:** 
- Be confident
- Let the demo breathe (don't rush the loading)
- Point at the screen, not talk in abstract
- End with impact: "This prepares companies for AI agents, not just humans"
