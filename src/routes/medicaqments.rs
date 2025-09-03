use axum::{
    routing::{get, post, put, delete},
    Router,
};
use sqlx::SqlitePool;
use crate::handlers::medicament_handlers;

pub fn routes() -> Router<SqlitePool> {

    println!("{}", "=".repeat(50));
    println!("📋 Endpoints de medicamentos:");
    println!("{}", "=".repeat(50));
    println!("  POST   /medicamentos");
    println!("  GET    /medicamentos");
    println!("  GET    /medicamentos/:id");
    println!("  PUT    /medicamentos/:id");
    println!("  DELETE /medicamentos/:id");
    println!("{}", "=".repeat(50));

    Router::new()
        .route("/medicamentos", post(medicament_handlers::create_medicament))
        .route("/medicamentos", get(medicament_handlers::get_all_medicaments))
        .route("/medicamentos/:id", get(medicament_handlers::get_medicament_by_id))
        .route("/medicamentos/:id", put(medicament_handlers::update_medicament))
        .route("/medicamentos/:id", delete(medicament_handlers::delete_medicament))

    
}

