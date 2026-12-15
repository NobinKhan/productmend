//! `GET /api/v1/health` — liveness plus a Turso DB ping.

use axum::{extract::State, Json};
use serde_json::json;

use crate::routes::SharedState;

pub async fn health(State(state): State<SharedState>) -> Json<serde_json::Value> {
    let db_ok = state.db.query("SELECT 1", vec![]).await.is_ok();
    Json(json!({
        "status": "ok",
        "db": if db_ok { "ok" } else { "degraded" },
    }))
}
