use sqlx::SqlitePool;

mod database;
mod server;
mod models;
mod services;
mod handlers;
mod routes;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let pool = SqlitePool::connect("sqlite:./medicaments.db").await?;
    
    println!("🗄️  Base de datos conectada");
    
    println!("📋 Base de datos lista para usar");
    
    // Ejecutar servidor HTTP y scheduler en paralelo
    println!("🚀 Iniciando servicios...");
    
    tokio::try_join!(
        server::start_server(pool.clone()),
        database::setup_scheduler(pool)
    )?;
    
    Ok(())
}