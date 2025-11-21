mod analyzer;
mod chunker;
mod crawler;
mod embedder;
mod scorer;
mod search;
mod vector_store;

use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::{Html, Json},
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;
use tower_http::cors::{Any, CorsLayer};

use crate::analyzer::AnalysisResult;
use crate::vector_store::VectorStore;

#[derive(Clone)]
struct AppState {
    vector_store: Arc<RwLock<VectorStore>>,
}

#[derive(Deserialize)]
struct AnalyzeRequest {
    url: String,
}

#[derive(Deserialize)]
struct SearchQuery {
    query: String,
}

#[derive(Serialize)]
struct HealthResponse {
    status: String,
    ollama_ready: bool,
}

#[tokio::main]
async fn main() {
    // Initialize vector store
    let vector_store = Arc::new(RwLock::new(VectorStore::new()));
    let state = AppState { vector_store };

    // CORS layer
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // Build router
    let app = Router::new()
        .route("/", get(serve_ui))
        .route("/health", get(health_check))
        .route("/analyze", post(analyze_handler))
        .route("/search", get(search_handler))
        .route("/vectors", get(vectors_handler))
        .layer(cors)
        .with_state(state);

    // Start server
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .unwrap();
    
    println!("🚀 AEO Demo Server running on http://localhost:3000");
    println!("📊 Make sure Ollama is running: ollama run nomic-embed-text");
    
    axum::serve(listener, app).await.unwrap();
}

async fn serve_ui() -> Html<&'static str> {
    Html(include_str!("../static/index.html"))
}

async fn health_check() -> Json<HealthResponse> {
    let ollama_ready = embedder::check_ollama().await.is_ok();
    Json(HealthResponse {
        status: "ok".to_string(),
        ollama_ready,
    })
}

async fn analyze_handler(
    State(state): State<AppState>,
    Json(req): Json<AnalyzeRequest>,
) -> Result<Json<AnalysisResult>, (StatusCode, String)> {
    // Validate URL
    if !req.url.starts_with("http://") && !req.url.starts_with("https://") {
        return Err((
            StatusCode::BAD_REQUEST,
            "URL must start with http:// or https://".to_string(),
        ));
    }

    // Run analysis
    match analyzer::analyze_website(&req.url, &state.vector_store).await {
        Ok(result) => Ok(Json(result)),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Analysis failed: {}", e),
        )),
    }
}

async fn search_handler(
    State(state): State<AppState>,
    Query(params): Query<SearchQuery>,
) -> Result<Json<Vec<search::SearchResult>>, (StatusCode, String)> {
    if params.query.trim().is_empty() {
        return Err((StatusCode::BAD_REQUEST, "Query cannot be empty".to_string()));
    }

    match search::semantic_search(&params.query, &state.vector_store, 5).await {
        Ok(results) => Ok(Json(results)),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Search failed: {}", e),
        )),
    }
}

async fn vectors_handler(
    State(state): State<AppState>,
) -> Json<Vec<serde_json::Value>> {
    let store = state.vector_store.read().await;
    let sample = store.get_sample_vectors(10);
    Json(sample)
}
