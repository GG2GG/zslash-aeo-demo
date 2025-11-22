# AEO V3 API Documentation

## Authentication
Write operations (`POST`, `DELETE`) require an API key.
Header: `x-api-key: <YOUR_ADMIN_KEY>`
Default Demo Key: `aeo_demo_key`

## Endpoints

### Analysis
- **POST /analyze**
  - Analyzes a URL and stores the results.
  - Body: `{ "url": "https://example.com", "site_name": "Optional Name" }`
  - Returns: Full analysis result (Score, Insights, Blueprint, etc.)

### Site Management
- **GET /sites**
  - Lists all analyzed sites.
- **GET /site/:id**
  - Gets details for a specific site.
- **DELETE /site/:id**
  - Deletes a site and all its data.
- **GET /site/:id/pages**
  - Lists all pages analyzed for a site.
- **GET /page/:id/analysis**
  - Gets the latest full analysis JSON for a specific page.

### Tools
- **POST /simulate**
  - Simulates an AI agent's response to a user query about the brand.
  - Body: `{ "site_id": 1, "query": "Is this brand sustainable?" }`
  - Returns: `{ "likely_answer": "...", "confidence": 0.85, "supporting_chunks": [...] }`

- **POST /blueprint**
  - Generates a content blueprint based on brand parameters.
  - Body: `{ "brand_name": "...", "industry": "...", "product_type": "...", "tone": "premium", "target_audience": "..." }`
  - Returns: JSON structure for Homepage, Product Page, Blog.

- **POST /plan**
  - Generates a detailed revamp plan using Llama 3 (V2 Feature).
  - Body: `{ "page_id": 1 }`
  - Returns: Markdown plan.

### Search
- **GET /search?query=...&site_id=...**
  - Performs semantic search on the specified site (or latest if omitted).
