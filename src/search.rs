use anyhow::Result;
use serde::Serialize;
use std::sync::Arc;
use tokio::sync::RwLock;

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
    store: &Arc<RwLock<VectorStore>>,
    top_k: usize,
) -> Result<Vec<SearchResult>> {
    // Generate normalized query embedding
    let query_embedding = embedder::generate_embedding(query).await?;
    
    // Get all vectors
    let store_read = store.read().await;
    let all_vectors = store_read.all();
    
    // Calculate similarities using dot product (vectors are already normalized)
    let mut results: Vec<(f32, &VectorEntry)> = all_vectors
        .iter()
        .map(|entry| {
            let similarity = dot_product(&query_embedding, &entry.embedding);
            (similarity, *entry)
        })
        .filter(|(sim, _)| *sim >= SIMILARITY_THRESHOLD)  // Filter by threshold
        .collect();
    
    // Sort by similarity (descending)
    results.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    
    // Take top k
    let top_results: Vec<SearchResult> = results
        .into_iter()
        .take(top_k)
        .map(|(sim, entry)| SearchResult {
            chunk: entry.chunk.clone(),
            url: entry.url.clone(),
            similarity: sim,
            chunk_type: entry.chunk_type.clone(),
        })
        .collect();
    
    Ok(top_results)
}

/// Dot product for normalized vectors
/// This equals cosine similarity when vectors have unit length
fn dot_product(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b.iter()).map(|(x, y)| x * y).sum()
}

