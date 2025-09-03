use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
};
use sqlx::SqlitePool;
use crate::models::tomas::{CreateToma, UpdateToma};
use crate::services::toma_service::TomaService;
use crate::models::tomas::Toma;

/// POST /tomas - Crear nueva toma
pub async fn create_toma(
    State(pool): State<SqlitePool>,
    body: String,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    // Log del JSON recibido para debug
    println!("🔍 JSON recibido: {}", body);
    
    // Intentar parsear el JSON
    let payload: CreateToma = match serde_json::from_str(&body) {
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
    match TomaService::create_toma(&pool, payload).await {
        Ok(id) => Ok(Json(serde_json::json!({
            "success": true,
            "id": id,
            "message": "Toma creada exitosamente"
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

 // GET /tomas - Obtener todas las tomas
 pub async fn get_all_tomas(
    State(pool): State<SqlitePool>,
) -> Result<Json<Vec<Toma>>, (StatusCode, Json<serde_json::Value>)> {
    match TomaService::get_all_tomas(&pool).await {
        Ok(tomas) => Ok(Json(tomas)),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "success": false,
                "error": e.to_string()
            }))
        )),
    }
}

// GET /tomas/:id - Obtener toma por ID
pub async fn get_toma_by_id(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
) -> Result<Json<Option<Toma>>, (StatusCode, Json<serde_json::Value>)> {
    match TomaService::get_toma_by_id(&pool, id).await {
        Ok(toma) => Ok(Json(toma)),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "success": false,
                "error": e.to_string()
            }))
        )),
    }
}

// PUT /tomas/:id - Actualizar toma
pub async fn update_toma(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
    body: String,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    // Log del JSON recibido para debug
    println!("🔍 JSON recibido: {}", body);
    
    // Intentar parsear el JSON
    let payload: UpdateToma = match serde_json::from_str(&body) {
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
    match TomaService::update_toma(&pool, id, payload).await {
        Ok(_) => Ok(Json(serde_json::json!({
            "success": true,
            "message": "Toma actualizada exitosamente"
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

// DELETE /tomas/:id - Desactivar toma
pub async fn delete_toma(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    match TomaService::delete_toma(&pool, id).await {
        Ok(_) => Ok(Json(serde_json::json!({
            "success": true,
            "message": "Toma desactivada exitosamente"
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
