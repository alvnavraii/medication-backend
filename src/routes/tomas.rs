use axum::{
    routing::{get, post, put, delete},
    Router,
};
use sqlx::SqlitePool;
use crate::handlers::toma_handlers;

pub fn routes() -> Router<SqlitePool> {

    println!("{}", "=".repeat(50));
    println!("📋 Endpoints de tomas:");
    println!("{}", "=".repeat(50));
    println!("  POST   /tomas");
    println!("  GET    /tomas");
    println!("  GET    /tomas/:id");
    println!("  PUT    /tomas/:id");
    println!("  DELETE /tomas/:id");
    println!("{}", "=".repeat(50));

    Router::new()
        .route("/tomas", post(toma_handlers::create_toma))
        .route("/tomas", get(toma_handlers::get_all_tomas))
        .route("/tomas/:id", get(toma_handlers::get_toma_by_id))
        .route("/tomas/:id", put(toma_handlers::update_toma))
        .route("/tomas/:id", delete(toma_handlers::delete_toma) )

}