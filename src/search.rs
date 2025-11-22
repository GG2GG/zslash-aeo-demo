use anyhow::Result;
use serde::Serialize;
use std::sync::Arc;

use crate::embedder;
use crate::vector_store::{VectorEntry, VectorStore};

const SIMILARITY_THRESHOLD: f32 = 0.4;

#[derive(Serialize)]
pub struct SearchResult {
    pub chunk: String,
    pub url: String,
    pub similarity: f32,
    pub chunk_type: String,
}

pub async fn semantic_search(
    query: &str,
    site_id: i64,
    store: &Arc<VectorStore>,
    limit: usize,
) -> Result<Vec<SearchResult>> {
    // 1. Generate embedding for the query
    let query_embedding = embedder::generate_embedding(query).await?;

    // 2. Fetch all vectors for the site
    let vectors = store.get_site_vectors(site_id)?;

    if vectors.is_empty() {
        return Ok(Vec::new());
    }

    // 3. Calculate cosine similarity
    let mut results: Vec<(f32, VectorEntry)> = vectors
        .into_iter()
        .map(|entry| {
            let similarity = dot_product(&query_embedding, &entry.embedding);
            (similarity, entry)
        })
        .filter(|(sim, _)| *sim >= SIMILARITY_THRESHOLD)
        .collect();

    // 4. Sort by similarity (descending)
    results.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));

    // 5. Filter and limit
    let top_results: Vec<SearchResult> = results
        .into_iter()
        .take(limit)
        .map(|(sim, entry)| SearchResult {
            chunk: entry.chunk,
            url: entry.url,
            similarity: sim,
            chunk_type: entry.chunk_type,
        })
        .collect();

    Ok(top_results)
}

/// Dot product for normalized vectors
/// This equals cosine similarity when vectors have unit length
fn dot_product(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b.iter()).map(|(x, y)| x * y).sum()
}
