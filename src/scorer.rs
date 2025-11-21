use crate::chunker::ChunkType;
use std::collections::HashMap;

// Hardcoded stopwords for topic extraction
const STOPWORDS: &[&str] = &[
    "the", "be", "to", "of", "and", "a", "in", "that", "have", "i",
    "it", "for", "not", "on", "with", "he", "as", "you", "do", "at",
    "this", "but", "his", "by", "from", "they", "we", "say", "her", "she",
    "or", "an", "will", "my", "one", "all", "would", "there", "their", "what",
    "so", "up", "out", "if", "about", "who", "get", "which", "go", "me",
    "when", "make", "can", "like", "time", "no", "just", "him", "know", "take",
    "people", "into", "year", "your", "good", "some", "could", "them", "see", "other",
    "than", "then", "now", "look", "only", "come", "its", "over", "think", "also",
    "back", "after", "use", "two", "how", "our", "work", "first", "well", "way",
    "even", "new", "want", "because", "any", "these", "give", "day", "most", "us",
    "is", "was", "are", "been", "has", "had", "were", "said", "did", "having",
];

#[derive(Debug, Clone, serde::Serialize)]
pub struct ScoringBreakdown {
    pub structure_score: u32,
    pub coverage_score: u32,
    pub coherence_score: u32,
    pub agent_friendliness_score: u32,
}

pub fn calculate_aeo_score(
    chunks: &[crate::chunker::Chunk],
    _total_vectors: usize,
    vectors: &[Vec<f32>],
) -> (u32, Vec<String>, Vec<String>, ScoringBreakdown) {
    // A) STRUCTURE (30 points)
    let structure_score = calculate_structure_score(chunks);
    
    // B) COVERAGE (25 points)
    let coverage_score = calculate_coverage_score(chunks);
    
    // C) COHERENCE (25 points) - semantic focus
    let coherence_score = calculate_coherence_score(vectors);
    
    // D) AGENT FRIENDLINESS (20 points)
    let agent_score = calculate_agent_friendliness(chunks);
    
    let total_score = structure_score + coverage_score + coherence_score + agent_score;
    
    let breakdown = ScoringBreakdown {
        structure_score,
        coverage_score,
        coherence_score,
        agent_friendliness_score: agent_score,
    };
    
    // Extract topics using bigrams
    let topics = extract_bigram_topics(chunks);
    
    // Generate suggestions
    let suggestions = generate_suggestions(chunks, &breakdown);
    
    (total_score, topics, suggestions, breakdown)
}

/// A) STRUCTURE SCORE (30 points)
fn calculate_structure_score(chunks: &[crate::chunker::Chunk]) -> u32 {
    let mut score = 0;
    
    let has_title = chunks.iter().any(|c| matches!(c.chunk_type, ChunkType::Title));
    let heading_count = chunks.iter().filter(|c| matches!(c.chunk_type, ChunkType::Heading)).count();
    let list_count = chunks.iter().filter(|c| matches!(c.chunk_type, ChunkType::List)).count();
    
    let total_chunks = chunks.len().max(1) as f32;
    let heading_ratio = heading_count as f32 / total_chunks;
    let list_ratio = list_count as f32 / total_chunks;
    
    // +10 if has title
    if has_title {
        score += 10;
    }
    
    // +10 if headings >= 15% of chunks
    if heading_ratio >= 0.15 {
        score += 10;
    }
    
    // +10 if lists >= 10% of chunks
    if list_ratio >= 0.10 {
        score += 10;
    }
    
    score.min(30)
}

/// B) COVERAGE SCORE (25 points)
fn calculate_coverage_score(chunks: &[crate::chunker::Chunk]) -> u32 {
    let total_chars: usize = chunks.iter().map(|c| c.content.len()).sum();
    
    if total_chars > 8000 {
        25
    } else if total_chars > 3000 {
        20
    } else if total_chars > 1000 {
        15
    } else {
        5
    }
}

/// C) COHERENCE SCORE (25 points) - measures semantic focus
/// Computes centroid of all vectors and average similarity to centroid
fn calculate_coherence_score(vectors: &[Vec<f32>]) -> u32 {
    if vectors.is_empty() {
        return 0;
    }
    
    if vectors.len() == 1 {
        return 15; // Single topic, reasonable coherence
    }
    
    // Compute centroid
    let dim = vectors[0].len();
    let mut centroid = vec![0.0f32; dim];
    
    for vector in vectors {
        for (i, val) in vector.iter().enumerate() {
            centroid[i] += val;
        }
    }
    
    // Average and normalize
    for val in centroid.iter_mut() {
        *val /= vectors.len() as f32;
    }
    crate::embedder::normalize(&mut centroid);
    
    // Calculate average similarity to centroid (dot product since normalized)
    let mut total_similarity = 0.0;
    for vector in vectors {
        let similarity = dot_product(vector, &centroid);
        total_similarity += similarity;
    }
    
    let avg_similarity = total_similarity / vectors.len() as f32;
    
    // Score based on average similarity
    if avg_similarity > 0.6 {
        25
    } else if avg_similarity > 0.4 {
        15
    } else {
        5
    }
}

/// D) AGENT FRIENDLINESS SCORE (20 points)
fn calculate_agent_friendliness(chunks: &[crate::chunker::Chunk]) -> u32 {
    let mut score = 0;
    
    // +10 if >= 3 chunks contain '?'
    let question_count = chunks.iter().filter(|c| c.content.contains('?')).count();
    if question_count >= 3 {
        score += 10;
    }
    
    // +5 if >= 3 list chunks
    let list_count = chunks.iter().filter(|c| matches!(c.chunk_type, ChunkType::List)).count();
    if list_count >= 3 {
        score += 5;
    }
    
    // +5 if contains summary markers
    let has_summary = chunks.iter().any(|c| {
        let lower = c.content.to_lowercase();
        lower.contains("in summary")
            || lower.contains("in short")
            || lower.contains("tl;dr")
            || lower.contains("to summarize")
    });
    
    if has_summary {
        score += 5;
    }
    
    score.min(20)
}

/// Extract bigram topics (two-word phrases)
fn extract_bigram_topics(chunks: &[crate::chunker::Chunk]) -> Vec<String> {
    let mut bigram_freq: HashMap<String, usize> = HashMap::new();
    
    for chunk in chunks {
        let lowercase_content = chunk.content.to_lowercase();
        let words: Vec<String> = lowercase_content
            .split_whitespace()
            .map(|w| w.trim_matches(|c: char| !c.is_alphabetic()))
            .filter(|w| w.len() >= 4 && !STOPWORDS.contains(&w.as_ref()))
            .map(|w| w.to_string())
            .collect();
        
        // Generate bigrams
        for i in 0..words.len().saturating_sub(1) {
            let bigram = format!("{} {}", words[i], words[i + 1]);
            *bigram_freq.entry(bigram).or_insert(0) += 1;
        }
    }
    
    // Sort and take top 5
    let mut sorted_bigrams: Vec<_> = bigram_freq.into_iter().collect();
    sorted_bigrams.sort_by(|a, b| b.1.cmp(&a.1));
    
    sorted_bigrams
        .into_iter()
        .take(5)
        .map(|(bigram, _)| capitalize_bigram(&bigram))
        .collect()
}

fn generate_suggestions(
    chunks: &[crate::chunker::Chunk],
    breakdown: &ScoringBreakdown,
) -> Vec<String> {
    let mut suggestions = Vec::new();
    
    if breakdown.structure_score < 20 {
        suggestions.push("Add more structured headings (H1, H2, H3) to improve navigation for AI agents".to_string());
    }
    
    let list_count = chunks.iter().filter(|c| matches!(c.chunk_type, ChunkType::List)).count();
    if list_count < 3 {
        suggestions.push("Include bullet lists or numbered lists to improve scannability".to_string());
    }
    
    if breakdown.coverage_score < 15 {
        suggestions.push("Expand content depth - aim for at least 3000 characters for comprehensive coverage".to_string());
    }
    
    if breakdown.coherence_score < 15 {
        suggestions.push("Content lacks topic focus - consider narrowing the scope or organizing into clear sections".to_string());
    }
    
    if breakdown.agent_friendliness_score < 10 {
        suggestions.push("Add FAQ section or Q&A format content to address common agent queries".to_string());
    }
    
    let question_count = chunks.iter().filter(|c| c.content.contains('?')).count();
    if question_count < 3 {
        suggestions.push("Include more question-answer pairs for better agent understanding".to_string());
    }
    
    if suggestions.is_empty() {
        suggestions.push("Excellent AEO optimization! Consider adding comparison tables or use case examples.".to_string());
    }
    
    suggestions.truncate(5);  // Max 5 suggestions
    suggestions
}

fn dot_product(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b.iter()).map(|(x, y)| x * y).sum()
}

fn capitalize_bigram(s: &str) -> String {
    s.split_whitespace()
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => first.to_uppercase().chain(chars).collect(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}
