use anyhow::Result;
use serde::{Deserialize, Serialize};

const OLLAMA_GENERATE_URL: &str = "http://localhost:11434/api/generate";
// Default to a lightweight instruction model, but can be swapped
const GENERATION_MODEL: &str = "llama3";

#[derive(Serialize)]
struct GenerateRequest {
    model: String,
    prompt: String,
    stream: bool,
}

#[derive(Deserialize)]
struct GenerateResponse {
    response: String,
}

pub async fn generate_text(prompt: &str) -> Result<String> {
    let client = reqwest::Client::new();

    let request = GenerateRequest {
        model: GENERATION_MODEL.to_string(),
        prompt: prompt.to_string(),
        stream: false,
    };

    tracing::info!(
        "🤖 Calling Ollama ({}) with prompt length: {}",
        GENERATION_MODEL,
        prompt.len()
    );

    let response = client
        .post(OLLAMA_GENERATE_URL)
        .json(&request)
        .send()
        .await?;

    if !response.status().is_success() {
        anyhow::bail!("Ollama generation failed: {}", response.status());
    }

    let gen_response: GenerateResponse = response.json().await?;
    Ok(gen_response.response)
}

pub async fn check_generation_model() -> Result<bool> {
    let client = reqwest::Client::new();
    let response = client.get("http://localhost:11434/api/tags").send().await?;

    if !response.status().is_success() {
        return Ok(false);
    }

    let text = response.text().await?;
    Ok(text.contains(GENERATION_MODEL))
}
