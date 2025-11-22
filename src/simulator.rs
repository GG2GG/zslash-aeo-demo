use crate::llm;
use crate::search;
use crate::vector_store::VectorStore;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Deserialize)]
pub struct SimulationRequest {
    pub site_id: i64,
    pub query: String,
}

#[derive(Serialize)]
pub struct SimulationResponse {
    pub likely_answer: String,
    pub confidence: f32,
    pub supporting_chunks: Vec<String>,
}

pub async fn simulate_ai_response(
    req: SimulationRequest,
    store: &Arc<VectorStore>,
) -> Result<SimulationResponse> {
    // 1. Search for relevant content
    let search_results = search::semantic_search(&req.query, req.site_id, store, 5).await?;

    if search_results.is_empty() {
        return Ok(SimulationResponse {
            likely_answer:
                "I don't have enough information about this brand to answer that question."
                    .to_string(),
            confidence: 0.0,
            supporting_chunks: Vec::new(),
        });
    }

    // 2. Construct Context
    let mut context = String::new();
    let mut supporting_chunks = Vec::new();

    for (i, result) in search_results.iter().enumerate() {
        context.push_str(&format!("Source {}: {}\n", i + 1, result.chunk));
        supporting_chunks.push(result.chunk.clone());
    }

    // 3. Generate Answer using LLM
    let prompt = format!(
        "You are an AI assistant (like ChatGPT or Perplexity). 
        A user asked: '{}'
        
        Based ONLY on the following information about the brand, provide a helpful answer.
        If the information is missing, say you don't know.
        
        Information:
        {}
        
        Answer:",
        req.query, context
    );

    let likely_answer = llm::generate_text(&prompt).await?;

    // 4. Calculate Confidence (based on top similarity)
    let confidence = search_results.first().map(|r| r.similarity).unwrap_or(0.0);

    Ok(SimulationResponse {
        likely_answer,
        confidence,
        supporting_chunks,
    })
}
