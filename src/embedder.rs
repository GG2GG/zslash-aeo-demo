use anyhow::Result;
use serde::{Deserialize, Serialize};

const OLLAMA_URL: &str = "http://localhost:11434/api/embeddings";
const MODEL: &str = "nomic-embed-text";

#[derive(Serialize)]
struct EmbedRequest {
    model: String,
    prompt: String,
}

#[derive(Deserialize)]
struct EmbedResponse {
    embedding: Vec<f32>,
}

/// Normalize a vector to unit length (L2 norm = 1)
/// This is CRITICAL for accurate cosine similarity using dot product
pub fn normalize(v: &mut [f32]) {
    let magnitude: f32 = v.iter().map(|x| x * x).sum::<f32>().sqrt();
    
    if magnitude > 0.0 {
        for x in v.iter_mut() {
            *x /= magnitude;
        }
    }
}

/// Generate and normalize embedding vector
/// Returns a UNIT VECTOR for optimal similarity calculations
pub async fn generate_embedding(text: &str) -> Result<Vec<f32>> {
    let client = reqwest::Client::new();
    
    let request = EmbedRequest {
        model: MODEL.to_string(),
        prompt: text.to_string(),
    };
    
    let response = client
        .post(OLLAMA_URL)
        .json(&request)
        .send()
        .await?;
    
    if !response.status().is_success() {
        anyhow::bail!("Ollama request failed: {}", response.status());
    }
    
    let mut embed_response: EmbedResponse = response.json().await?;
    
    // CRITICAL: Normalize the vector before returning
    normalize(&mut embed_response.embedding);
    
    Ok(embed_response.embedding)
}

pub async fn check_ollama() -> Result<()> {
    let client = reqwest::Client::new();
    let response = client
        .get("http://localhost:11434/api/tags")
        .send()
        .await?;
    
    if response.status().is_success() {
        Ok(())
    } else {
        anyhow::bail!("Ollama is not running")
    }
}
