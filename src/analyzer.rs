use anyhow::Result;
use serde::{Deserialize, Serialize};

use crate::chunker;
use crate::crawler;
use crate::embedder;
use crate::scorer;
use crate::vector_store::VectorStore;

const MIN_VECTORS: usize = 8;
const MIN_CONTENT_LENGTH: usize = 500;

#[derive(Serialize, Deserialize)]
pub struct AnalysisResult {
    pub aeo_score: u32,
    pub url: String,
    pub domain: String,
    pub site_id: i64,
    pub page_id: i64,
    pub pages_analyzed: u32,
    pub total_chunks: usize,
    pub total_vectors: usize,
    pub topics: Vec<String>,
    pub suggestions: Vec<String>,
    pub structure_breakdown: StructureBreakdown,
    pub scoring_breakdown: scorer::ScoringBreakdown,
    pub content_gaps: Vec<String>,
    pub blueprint: serde_json::Value,
    pub business_insights: scorer::BusinessInsights,
    pub low_confidence: bool,
    // V4 Strategic Metrics
    pub ai_risk_level: String,
    pub ai_confidence: f32,
    pub confusion_index: f32,
    pub visibility_stability: String,
}

#[derive(Serialize, Deserialize)]
pub struct StructureBreakdown {
    pub titles: usize,
    pub headings: usize,
    pub paragraphs: usize,
    pub lists: usize,
}

pub async fn analyze_website(
    url: &str,
    site_name: Option<String>,
    logo_url: Option<String>,
    store: &VectorStore,
) -> Result<AnalysisResult> {
    let domain = url.split('/').nth(2).unwrap_or(url);

    // Get or create site
    let site = store.get_or_create_site(domain, site_name, logo_url)?;
    let site_id = site.id;

    // Get or create page
    let page = store.get_or_create_page(site_id, url)?;
    let page_id = page.id;

    // Clear previous vectors for this page (re-analysis)
    store.clear_page_vectors(page_id)?;

    // Step 2: Crawl the website
    tracing::info!("📡 Crawling: {}", url);
    let page_content = crawler::crawl_website(url).await?;

    // Step 3: Chunk the content
    tracing::info!("✂️  Chunking content...");
    let chunks = chunker::chunk_content(&page_content);
    let total_chunks = chunks.len();

    // Check content quality BEFORE embedding
    let total_content_length: usize = chunks.iter().map(|c| c.content.len()).sum();
    let low_confidence = chunks.len() < MIN_VECTORS || total_content_length < MIN_CONTENT_LENGTH;

    if low_confidence {
        tracing::warn!(
            "⚠️  Low confidence: insufficient content (vectors: {}, chars: {})",
            chunks.len(),
            total_content_length
        );
    }

    // Step 4: Generate embeddings and store vectors
    tracing::info!("🧮 Generating embeddings...");
    let mut all_vectors = Vec::new();
    let mut vector_count = 0;

    for chunk in &chunks {
        let embedding = embedder::generate_embedding(&chunk.content).await?;
        all_vectors.push(embedding.clone());
        let chunk_type = format!("{:?}", chunk.chunk_type);

        store.add_vector(
            page_id,
            &chunk.source_url,
            &chunk.content,
            &chunk_type,
            &embedding,
        )?;
        vector_count += 1;
    }

    // Step 5: Calculate AEO score
    tracing::info!("📊 Calculating AEO score...");
    let (aeo_score, topics, suggestions, scoring_breakdown) =
        scorer::calculate_aeo_score(&chunks, vector_count, &all_vectors);

    // Step 6: Generate Insights (Gaps & Blueprint)
    let content_gaps = scorer::identify_content_gaps(&chunks);
    let blueprint = scorer::generate_blueprint(&domain);

    // Generate Business Insights
    let business_insights =
        scorer::generate_business_insights(&chunks, &topics, &scoring_breakdown, &content_gaps);

    // Step 7: Analyze structure
    let structure = analyze_structure(&chunks);

    // V4: Calculate Risk Metrics
    let risk_metrics = scorer::calculate_risk_metrics(aeo_score, &scoring_breakdown);

    tracing::info!("✅ Analysis complete! Score: {}/100", aeo_score);
    if low_confidence {
        tracing::warn!("⚠️  Note: Low confidence analysis due to limited content");
    }

    let result = AnalysisResult {
        aeo_score,
        url: url.to_string(),
        domain: domain.to_string(),
        site_id,
        page_id,
        pages_analyzed: 1,
        total_chunks,
        total_vectors: vector_count,
        topics,
        suggestions,
        structure_breakdown: structure,
        scoring_breakdown,
        content_gaps,
        blueprint,
        business_insights,
        low_confidence,
        ai_risk_level: risk_metrics.risk_level,
        ai_confidence: risk_metrics.confidence,
        confusion_index: risk_metrics.confusion_index,
        visibility_stability: risk_metrics.stability,
    };

    // Save analysis to DB (including full details)
    let breakdown_json = serde_json::to_string(&result.scoring_breakdown)?;
    let details_json = serde_json::to_string(&result)?;
    store.save_analysis(page_id, aeo_score, &breakdown_json, &details_json)?;

    // Update page stats
    store.update_page_stats(page_id, aeo_score, low_confidence)?;

    Ok(result)
}

fn analyze_structure(chunks: &[chunker::Chunk]) -> StructureBreakdown {
    let titles = chunks
        .iter()
        .filter(|c| matches!(c.chunk_type, chunker::ChunkType::Title))
        .count();
    let headings = chunks
        .iter()
        .filter(|c| matches!(c.chunk_type, chunker::ChunkType::Heading))
        .count();
    let paragraphs = chunks
        .iter()
        .filter(|c| matches!(c.chunk_type, chunker::ChunkType::Paragraph))
        .count();
    let lists = chunks
        .iter()
        .filter(|c| matches!(c.chunk_type, chunker::ChunkType::List))
        .count();

    StructureBreakdown {
        titles,
        headings,
        paragraphs,
        lists,
    }
}

#[derive(Serialize)]
pub struct ComparisonResult {
    pub site_a: AnalysisResult,
    pub site_b: AnalysisResult,
    pub comparison: ComparisonInsights,
}

#[derive(Serialize)]
pub struct ComparisonInsights {
    pub likely_ai_winner: String,
    pub confidence_gap: f32,
    pub key_differences: Vec<String>,
}

pub fn compare_sites(site_a_id: i64, site_b_id: i64, store: &VectorStore) -> Result<ComparisonResult> {
    // Helper to get latest analysis
    let get_latest = |site_id: i64| -> Result<AnalysisResult> {
        let pages = store.get_site_pages(site_id)?;
        if pages.is_empty() {
            return Err(anyhow::anyhow!("No pages found for site {}", site_id));
        }
        let page = &pages[0]; // Latest page
        let record = store.get_latest_analysis(page.id)?.ok_or_else(|| anyhow::anyhow!("No analysis for page {}", page.id))?;
        let result: AnalysisResult = serde_json::from_str(&record.details)?;
        Ok(result)
    };

    let result_a = get_latest(site_a_id)?;
    let result_b = get_latest(site_b_id)?;

    // Logic
    let score_diff = result_a.aeo_score as i32 - result_b.aeo_score as i32;
    let coherence_diff = result_a.scoring_breakdown.coherence_score as i32 - result_b.scoring_breakdown.coherence_score as i32;

    let likely_ai_winner = if score_diff > 5 {
        "site_a".to_string()
    } else if score_diff < -5 {
        "site_b".to_string()
    } else {
        "tie".to_string()
    };

    let confidence_gap = (result_a.ai_confidence - result_b.ai_confidence).abs();

    let mut key_differences = Vec::new();
    if score_diff.abs() > 10 {
        let winner = if score_diff > 0 { "Site A" } else { "Site B" };
        key_differences.push(format!("{} dominates in overall AI Visibility.", winner));
    }
    if coherence_diff.abs() > 5 {
        let winner = if coherence_diff > 0 { "Site A" } else { "Site B" };
        key_differences.push(format!("{} has much stronger semantic focus (Coherence).", winner));
    }
    if result_a.topics.len() > result_b.topics.len() + 2 {
        key_differences.push("Site A covers a broader range of topics.".to_string());
    } else if result_b.topics.len() > result_a.topics.len() + 2 {
        key_differences.push("Site B covers a broader range of topics.".to_string());
    }

    Ok(ComparisonResult {
        site_a: result_a,
        site_b: result_b,
        comparison: ComparisonInsights {
            likely_ai_winner,
            confidence_gap,
            key_differences,
        }
    })
}
