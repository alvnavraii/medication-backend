use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
};
use sqlx::SqlitePool;
use crate::models::historicos::HistorialToma;
use crate::services::historico_service::HistoricoService;

/// GET /historicos - Obtener todos los históricos
pub async fn get_all_historicos(
    State(pool): State<SqlitePool>,
) -> Result<Json<Vec<HistorialToma>>, (StatusCode, Json<serde_json::Value>)> {
    match HistoricoService::get_all_historicos(&pool).await {
        Ok(historicos) => Ok(Json(historicos)),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "success": false,
                "error": e.to_string()
            }))
        )),
    }
}

/// GET /historicos/:id - Obtener histórico por ID
pub async fn get_historico_by_id(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
) -> Result<Json<Option<HistorialToma>>, (StatusCode, Json<serde_json::Value>)> {
    match HistoricoService::get_historico_by_id(&pool, id).await {
        Ok(historico) => Ok(Json(historico)),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "success": false,
                "error": e.to_string()
            }))
        )),
    }
}

/// GET /medicamentos/:id/historicos - Obtener históricos de un medicamento
pub async fn get_historicos_by_medicamento(
    State(pool): State<SqlitePool>,
    Path(medicamento_id): Path<i64>,
) -> Result<Json<Vec<HistorialToma>>, (StatusCode, Json<serde_json::Value>)> {
    match HistoricoService::get_historicos_by_medicamento(&pool, medicamento_id).await {
        Ok(historicos) => Ok(Json(historicos)),
        Err(e) => Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "success": false,
                "error": e.to_string()
            }))
        )),
    }
}
