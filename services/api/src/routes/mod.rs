pub mod health;

use axum::{routing::get, Json, Router};
use serde_json::json;

pub fn api_routes() -> Router<crate::state::AppState> {
    Router::new().route("/", get(api_info))
}

async fn api_info() -> Json<serde_json::Value> {
    Json(json!({
        "name": "Miam Africa API",
        "version": "v1",
        "message": "Bienvenue sur Miam Africa"
    }))
}
