use axum::{
    response::Html,
    routing::get,
    Router,
    http::StatusCode,
    Json,
};
use std::net::SocketAddr;
use sqlx::SqlitePool;
use tokio::fs;
use serde_json::{json, Value};

use crate::routes;

/// Handler para servir la página de bienvenida
async fn serve_index() -> Result<Html<String>, StatusCode> {
    match fs::read_to_string("static/index.html").await {
        Ok(content) => Ok(Html(content)),
        Err(_) => Err(StatusCode::NOT_FOUND),
    }
}

/// Handler para el endpoint de health check
async fn health_check() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "service": "medication-backend",
        "timestamp": chrono::Local::now().format("%d/%m/%Y %H:%M:%S").to_string(),
        "version": "1.0.0"
    }))
}

/// Configura y ejecuta el servidor HTTP
pub async fn start_server(pool: SqlitePool) -> Result<(), Box<dyn std::error::Error>> {
    println!("🌐 Servidor HTTP iniciado en http://localhost:4528");
    let app = Router::new()
        .route("/", get(serve_index))
        .route("/health", get(health_check))
        .merge(routes::medicaqments::routes())
        .merge(routes::tomas::routes())
        .merge(routes::historicos::routes())
        .with_state(pool);

    let addr = SocketAddr::from(([0, 0, 0, 0], 4528));
  
  
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    
    Ok(())
}
