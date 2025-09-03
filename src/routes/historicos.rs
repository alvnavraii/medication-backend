use axum::{
    routing::get,
    Router,
};
use sqlx::SqlitePool;
use crate::handlers::historico_handlers;

pub fn routes() -> Router<SqlitePool> {
    println!("{}", "=".repeat(50));
    println!("📋 Endpoints de históricos:");
    println!("{}", "=".repeat(50));
    println!("  GET    /historicos");
    println!("  GET    /historicos/:id");
    println!("  GET    /medicamentos/:id/historicos");
    println!("{}", "=".repeat(50));

    Router::new()
        .route("/historicos", get(historico_handlers::get_all_historicos))
        .route("/historicos/:id", get(historico_handlers::get_historico_by_id))
        .route("/medicamentos/:medicamento_id/historicos", get(historico_handlers::get_historicos_by_medicamento))
}
