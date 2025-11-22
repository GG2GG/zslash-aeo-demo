mod analyzer;
mod blueprint;
mod chunker;
mod crawler;
mod embedder;
mod handlers;
mod llm;
mod planner;
mod scorer;
mod search;
mod simulator;
mod vector_store;

use axum::{
    routing::{delete, get, post},
    Router,
};
use std::sync::Arc;
use tower_http::cors::{Any, CorsLayer};

use crate::handlers::*;
use crate::vector_store::VectorStore;

#[derive(Clone)]
pub struct AppState {
    pub vector_store: Arc<VectorStore>,
}

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    // Initialize vector store
    let vector_store = Arc::new(VectorStore::new());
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
        .route("/plan", post(plan_handler))
        .route("/blueprint", post(blueprint_handler))
        .route("/compare", post(compare_handler))
        .route("/simulate", post(simulate_handler))
        .route("/search", get(search_handler))
        .route("/sites", get(list_sites_handler))
        .route("/site/:id", get(get_site_handler))
        .route("/site/:id", delete(delete_site_handler))
        .route("/site/:id/pages", get(get_site_pages_handler))
        .route("/page/:id/analysis", get(get_page_analysis_handler))
        .route("/vectors", get(vectors_handler))
        .layer(cors)
        .with_state(state);

    // Start server
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    tracing::info!("🚀 AEO V3 Platform running on http://localhost:3000");
    tracing::info!("📊 Make sure Ollama is running: ollama run nomic-embed-text");
    tracing::info!("🧠 For Revamp Plans: ollama run llama3");

    axum::serve(listener, app).await.unwrap();
}
