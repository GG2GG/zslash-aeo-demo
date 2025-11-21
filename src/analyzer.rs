use anyhow::Result;
use serde::Serialize;
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::chunker;
use crate::crawler;
use crate::embedder;
use crate::scorer;
use crate::vector_store::VectorStore;

const MIN_VECTORS: usize = 8;
const MIN_CONTENT_LENGTH: usize = 500;

#[derive(Serialize)]
pub struct AnalysisResult {
    pub aeo_score: u32,
    pub url: String,
    pub pages_analyzed: u32,
    pub total_chunks: usize,
    pub total_vectors: usize,
    pub topics: Vec<String>,
    pub suggestions: Vec<String>,
    pub structure_breakdown: StructureBreakdown,
    pub scoring_breakdown: scorer::ScoringBreakdown,
    pub low_confidence: bool,
}

#[derive(Serialize)]
pub struct StructureBreakdown {
    pub titles: usize,
    pub headings: usize,
    pub paragraphs: usize,
    pub lists: usize,
}

pub async fn analyze_website(
    url: &str,
    store: &Arc<RwLock<VectorStore>>,
) -> Result<AnalysisResult> {
    // Clear previous analysis
    store.write().await.clear();
    
    // Step 1: Crawl the website
    println!("📡 Crawling: {}", url);
    let page_content = crawler::crawl_website(url).await?;
    
    // Step 2: Chunk the content
    println!("✂️  Chunking content...");
    let chunks = chunker::chunk_content(&page_content);
    let total_chunks = chunks.len();
    
    // Check content quality BEFORE embedding
    let total_content_length: usize = chunks.iter().map(|c| c.content.len()).sum();
    let low_confidence = chunks.len() < MIN_VECTORS || total_content_length < MIN_CONTENT_LENGTH;
    
    if low_confidence {
        println!("⚠️  Low confidence: insufficient content (vectors: {}, chars: {})", 
                 chunks.len(), total_content_length);
    }
    
    // Step 3: Generate embeddings and store vectors
    println!("🧮 Generating embeddings...");
    let mut store_write = store.write().await;
    let mut all_vectors = Vec::new();
    
    for chunk in &chunks {
        let embedding = embedder::generate_embedding(&chunk.content).await?;
        all_vectors.push(embedding.clone());
        let chunk_type = format!("{:?}", chunk.chunk_type);
        store_write.add(
            chunk.source_url.clone(),
            chunk.content.clone(),
            chunk_type,
            embedding,
        );
    }
    
    let total_vectors = store_write.count();
    drop(store_write);
    
    // Step 4: Calculate AEO score with coherence
    println!("📊 Calculating AEO score...");
    let (aeo_score, topics, suggestions, scoring_breakdown) = 
        scorer::calculate_aeo_score(&chunks, total_vectors, &all_vectors);
    
    // Step 5: Analyze structure
    let structure = analyze_structure(&chunks);
    
    println!("✅ Analysis complete! Score: {}/100", aeo_score);
    if low_confidence {
        println!("⚠️  Note: Low confidence analysis due to limited content");
    }
    
    Ok(AnalysisResult {
        aeo_score,
        url: url.to_string(),
        pages_analyzed: 1,
        total_chunks,
        total_vectors,
        topics,
        suggestions,
        structure_breakdown: structure,
        scoring_breakdown,
        low_confidence,
    })
}

fn analyze_structure(chunks: &[chunker::Chunk]) -> StructureBreakdown {
    let titles = chunks.iter().filter(|c| matches!(c.chunk_type, chunker::ChunkType::Title)).count();
    let headings = chunks.iter().filter(|c| matches!(c.chunk_type, chunker::ChunkType::Heading)).count();
    let paragraphs = chunks.iter().filter(|c| matches!(c.chunk_type, chunker::ChunkType::Paragraph)).count();
    let lists = chunks.iter().filter(|c| matches!(c.chunk_type, chunker::ChunkType::List)).count();
    
    StructureBreakdown {
        titles,
        headings,
        paragraphs,
        lists,
    }
}

