use crate::{
    analyzer::{self, AnalysisResult},
    blueprint, planner, search, simulator,
    vector_store::{Page, Site},
    AppState,
};
use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{Html, Json},
};
use serde::{Deserialize, Serialize};

// Request Structs
#[derive(Deserialize)]
pub struct AnalyzeRequest {
    pub url: String,
    #[serde(default)]
    pub site_name: Option<String>,
    #[serde(default)]
    pub logo_url: Option<String>,
}

#[derive(Deserialize)]
pub struct PlanRequest {
    pub page_id: i64,
}

#[derive(Deserialize)]
pub struct SearchQuery {
    pub query: String,
    pub site_id: Option<i64>,
}

#[derive(Serialize)]
pub struct HealthResponse {
    pub status: String,
    pub ollama_ready: bool,
    pub generation_ready: bool,
}

// Helper
fn check_auth(headers: HeaderMap) -> Result<(), (StatusCode, String)> {
    let api_key = std::env::var("ADMIN_KEY").unwrap_or_else(|_| "aeo_demo_key".to_string());

    match headers.get("x-api-key") {
        Some(key) if key == api_key.as_str() => Ok(()),
        _ => Err((
            StatusCode::UNAUTHORIZED,
            "Invalid or missing API key".to_string(),
        )),
    }
}

// Handlers

pub async fn serve_ui() -> Html<&'static str> {
    Html(include_str!("../static/index.html"))
}

pub async fn health_check() -> Json<HealthResponse> {
    let ollama_ready = crate::embedder::check_ollama().await.is_ok();
    let generation_ready = crate::llm::check_generation_model().await.unwrap_or(false);

    Json(HealthResponse {
        status: "ok".to_string(),
        ollama_ready,
        generation_ready,
    })
}

pub async fn analyze_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<AnalyzeRequest>,
) -> Result<Json<AnalysisResult>, (StatusCode, String)> {
    check_auth(headers)?;

    // Validate URL
    if !req.url.starts_with("http://") && !req.url.starts_with("https://") {
        return Err((
            StatusCode::BAD_REQUEST,
            "URL must start with http:// or https://".to_string(),
        ));
    }

    // Run analysis
    match analyzer::analyze_website(&req.url, req.site_name, req.logo_url, &state.vector_store)
        .await
    {
        Ok(result) => Ok(Json(result)),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Analysis failed: {}", e),
        )),
    }
}

pub async fn plan_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<PlanRequest>,
) -> Result<Json<planner::RevampPlan>, (StatusCode, String)> {
    check_auth(headers)?;
    match planner::generate_revamp_plan(req.page_id, &state.vector_store).await {
        Ok(plan) => Ok(Json(plan)),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Plan generation failed: {}", e),
        )),
    }
}

pub async fn blueprint_handler(
    headers: HeaderMap,
    Json(req): Json<blueprint::BlueprintRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    check_auth(headers)?;
    let blueprint = blueprint::generate_blueprint_structure(req);
    Ok(Json(blueprint))
}

#[derive(Deserialize)]
pub struct CompareRequest {
    pub site_a_id: i64,
    pub site_b_id: i64,
}

pub async fn compare_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<CompareRequest>,
) -> Result<Json<analyzer::ComparisonResult>, (StatusCode, String)> {
    check_auth(headers)?;
    match analyzer::compare_sites(req.site_a_id, req.site_b_id, &state.vector_store) {
        Ok(result) => Ok(Json(result)),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Comparison failed: {}", e),
        )),
    }
}

pub async fn simulate_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<simulator::SimulationRequest>,
) -> Result<Json<simulator::SimulationResponse>, (StatusCode, String)> {
    check_auth(headers)?;
    match simulator::simulate_ai_response(req, &state.vector_store).await {
        Ok(res) => Ok(Json(res)),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Simulation failed: {}", e),
        )),
    }
}

pub async fn search_handler(
    State(state): State<AppState>,
    Query(params): Query<SearchQuery>,
) -> Result<Json<Vec<search::SearchResult>>, (StatusCode, String)> {
    if params.query.trim().is_empty() {
        return Err((StatusCode::BAD_REQUEST, "Query cannot be empty".to_string()));
    }

    // If site_id is not provided, try to find the latest site
    let site_id = match params.site_id {
        Some(id) => id,
        None => {
            // Find latest site
            match state.vector_store.get_sites() {
                Ok(sites) => {
                    if let Some(site) = sites.first() {
                        site.id
                    } else {
                        return Ok(Json(Vec::new())); // No sites yet
                    }
                }
                Err(_) => return Ok(Json(Vec::new())),
            }
        }
    };

    match search::semantic_search(&params.query, site_id, &state.vector_store, 5).await {
        Ok(results) => Ok(Json(results)),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Search failed: {}", e),
        )),
    }
}

pub async fn list_sites_handler(
    State(state): State<AppState>,
) -> Result<Json<Vec<Site>>, (StatusCode, String)> {
    match state.vector_store.get_sites() {
        Ok(sites) => Ok(Json(sites)),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Failed to fetch sites: {}", e),
        )),
    }
}

pub async fn get_site_handler(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<Site>, (StatusCode, String)> {
    match state.vector_store.get_site(id) {
        Ok(Some(site)) => Ok(Json(site)),
        Ok(None) => Err((StatusCode::NOT_FOUND, "Site not found".to_string())),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Failed to fetch site: {}", e),
        )),
    }
}

pub async fn delete_site_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<StatusCode, (StatusCode, String)> {
    check_auth(headers)?;
    match state.vector_store.delete_site(id) {
        Ok(_) => Ok(StatusCode::NO_CONTENT),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Failed to delete site: {}", e),
        )),
    }
}

pub async fn get_site_pages_handler(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<Vec<Page>>, (StatusCode, String)> {
    match state.vector_store.get_site_pages(id) {
        Ok(pages) => Ok(Json(pages)),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Failed to fetch pages: {}", e),
        )),
    }
}

pub async fn get_page_analysis_handler(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    match state.vector_store.get_latest_analysis(id) {
        Ok(Some(record)) => {
            if record.details.is_empty() {
                return Err((
                    StatusCode::NOT_FOUND,
                    "Analysis details not found (old record)".to_string(),
                ));
            }
            let details: serde_json::Value =
                serde_json::from_str(&record.details).map_err(|e| {
                    (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        format!("Failed to parse analysis details: {}", e),
                    )
                })?;
            Ok(Json(details))
        }
        Ok(None) => Err((StatusCode::NOT_FOUND, "Analysis not found".to_string())),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Failed to fetch analysis: {}", e),
        )),
    }
}

pub async fn vectors_handler(State(state): State<AppState>) -> Json<Vec<serde_json::Value>> {
    let sample = state.vector_store.get_sample_vectors(10);
    Json(sample)
}
