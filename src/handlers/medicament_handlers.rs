use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
    Json as JsonExtractor,
};
use sqlx::SqlitePool;
use crate::models::medicaments::{CreateMedicament, UpdateMedicament};
use crate::services::medicament_service::MedicamentService;

/// POST /medicamentos - Crear nuevo medicamento
pub async fn create_medicament(
    State(pool): State<SqlitePool>,
    body: String,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    // Log del JSON recibido para debug
    println!("🔍 JSON recibido: {}", body);
    
    // Intentar parsear el JSON
    let payload: CreateMedicament = match serde_json::from_str(&body) {
        Ok(p) => p,
        Err(e) => {
            println!("❌ Error parseando JSON: {}", e);
            return Err((
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "success": false,
                    "error": format!("Error parseando JSON: {}", e)
                }))
            ));
        }
    };
    match MedicamentService::create_medicament(&pool, payload).await {
        Ok(id) => Ok(Json(serde_json::json!({
            "success": true,
            "id": id,
            "message": "Medicamento creado exitosamente"
        }))),
        Err(e) => Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "success": false,
                "error": e.to_string()
            }))
        )),
    }
}

/// GET /medicamentos - Obtener todos los medicamentos activos
pub async fn get_all_medicaments(
    State(pool): State<SqlitePool>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    match MedicamentService::get_all_medicaments(&pool).await {
        Ok(medicaments) => Ok(Json(serde_json::json!({
            "success": true,
            "data": medicaments,
            "count": medicaments.len()
        }))),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "success": false,
                "error": e.to_string()
            }))
        )),
    }
}

/// GET /medicamentos/{id} - Obtener medicamento por ID
pub async fn get_medicament_by_id(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    match MedicamentService::get_medicament_by_id(&pool, id).await {
        Ok(Some(medicament)) => Ok(Json(serde_json::to_value(medicament).unwrap())),
        Ok(None) => Err((
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({
                "success": false,
                "error": "Medicamento no encontrado"
            }))
        )),
        Err(e) => Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "success": false,
                "error": e.to_string()
            }))
        )),
    }
}

/// PUT /medicamentos/{id} - Actualizar medicamento
pub async fn update_medicament(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
    JsonExtractor(payload): JsonExtractor<UpdateMedicament>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    match MedicamentService::update_medicament(&pool, id, payload).await {
        Ok(true) => Ok(Json(serde_json::json!({
            "success": true,
            "message": "Medicamento actualizado exitosamente"
        }))),
        Ok(false) => Err((
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({
                "success": false,
                "error": "Medicamento no encontrado"
            }))
        )),
        Err(e) => Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "success": false,
                "error": e.to_string()
            }))
        )),
    }
}

/// DELETE /medicamentos/{id} - Desactivar medicamento
pub async fn delete_medicament(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    match MedicamentService::delete_medicament(&pool, id).await {
        Ok(true) => Ok(Json(serde_json::json!({
            "success": true,
            "message": "Medicamento desactivado exitosamente"
        }))),
        Ok(false) => Err((
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({
                "success": false,
                "error": "Medicamento no encontrado"
            }))
        )),
        Err(e) => Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "success": false,
                "error": e.to_string()
            }))
        )),
    }
}
