use crate::chunker::{Chunk, ChunkType};
use crate::llm;
use crate::scorer;
use crate::vector_store::VectorStore;
use anyhow::Result;
use serde::Serialize;
use std::sync::Arc;

#[derive(Serialize)]
pub struct RevampPlan {
    pub page_id: i64,
    pub domain: String,
    pub plan_markdown: String,
}

pub async fn generate_revamp_plan(page_id: i64, store: &Arc<VectorStore>) -> Result<RevampPlan> {
    // 1. Fetch page vectors
    let vectors = store.get_page_vectors(page_id)?;
    if vectors.is_empty() {
        anyhow::bail!("No content found for page ID {}", page_id);
    }

    let domain = vectors[0]
        .url
        .split('/')
        .nth(2)
        .unwrap_or("unknown")
        .to_string();

    // 2. Fetch latest analysis for score context
    let analysis = store.get_latest_analysis(page_id)?;
    let (score, breakdown_str) = match analysis {
        Some(a) => (a.score, a.breakdown),
        None => (0, "{}".to_string()),
    };

    // 3. Re-calculate gaps (since we have vectors, we can reconstruct chunks)
    // We need to map VectorEntry back to Chunk to use scorer::identify_content_gaps
    // This is an approximation since we don't store the full original Chunk struct in DB
    let chunks: Vec<Chunk> = vectors
        .iter()
        .map(|v| Chunk {
            content: v.chunk.clone(),
            source_url: v.url.clone(),
            chunk_type: match v.chunk_type.as_str() {
                "Title" => ChunkType::Title,
                "Heading" => ChunkType::Heading,
                "List" => ChunkType::List,
                _ => ChunkType::Paragraph,
            },
        })
        .collect();

    let gaps = scorer::identify_content_gaps(&chunks);
    let gaps_str = if gaps.is_empty() {
        "None detected".to_string()
    } else {
        gaps.join(", ")
    };

    // 4. Aggregate content for context (limit to ~2500 chars)
    let mut context = String::new();
    for v in vectors.iter().take(20) {
        context.push_str(&format!("- [{}] {}\n", v.chunk_type, v.chunk));
    }

    // 5. Construct Comprehensive Prompt
    let prompt = format!(
        "You are an expert AEO (Agent Experience Optimization) Strategist. 
        Your goal is to help the brand '{}' optimize their website so AI agents (ChatGPT, Claude, Perplexity) can understand and recommend them.

        ### Current Analysis Status
        - **AEO Score**: {}/100
        - **Scoring Breakdown**: {}
        - **Critical Content Gaps**: {}
        
        ### Website Content Snippets (Context)
        {}
        
        ### Task
        Generate a comprehensive, actionable 'AEO Revamp Plan' in Markdown format.
        
        ### Plan Structure
        1. **Executive Summary**: Briefly explain the current state. Is the site invisible to AI?
        2. **Gap Analysis**: Explain WHY missing the topics ({}) hurts their visibility. Give specific examples of questions AI cannot answer right now.
        3. **Structural Optimization**: Based on the content snippets, how should they restructure their HTML/Content? (e.g., more H2s, better lists).
        4. **Content Strategy**: Propose 3 specific new pages or sections to build immediately.
        5. **Technical Fixes**: Quick wins for their engineering team.
        
        Keep the tone professional, authoritative, and encouraging.",
        domain, score, breakdown_str, gaps_str, context, gaps_str
    );

    // 6. Call LLM
    let plan_markdown = llm::generate_text(&prompt).await?;

    Ok(RevampPlan {
        page_id,
        domain,
        plan_markdown,
    })
}
