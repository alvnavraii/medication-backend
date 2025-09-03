use sqlx::{SqlitePool, Row};
use tokio_cron_scheduler::{JobScheduler, Job};
use chrono;
use crate::models::historicos::HistorialToma;

/// Mueve todas las tomas de la tabla principal a la tabla de históricos
pub async fn move_tomas_to_history(pool: &SqlitePool) -> Result<u64, Box<dyn std::error::Error>> {
    
    // Obtener columnas de ambas tablas
    let tomas_columns = sqlx::query("PRAGMA table_info(tomas)")
        .fetch_all(pool)
        .await?;
    
    let historial_columns = sqlx::query("PRAGMA table_info(historial_tomas)")
        .fetch_all(pool)
        .await?;
    
    // Extraer nombres de columnas de tomas
    let mut tomas_col_names = Vec::new();
    for row in tomas_columns {
        let column_name: String = row.get("name");
        tomas_col_names.push(column_name);
    }
    
    // Extraer nombres de columnas de historial_tomas
    let mut historial_col_names = Vec::new();
    for row in historial_columns {
        let column_name: String = row.get("name");
        historial_col_names.push(column_name);
    }
    
    // Encontrar columnas comunes (excluyendo moved_at y campos auto-generados)
    let mut common_columns = Vec::new();
    for col in &tomas_col_names {
        if historial_col_names.contains(col) && col != "moved_at" {
            common_columns.push(col.clone());
        }
    }
    
    if common_columns.is_empty() {
        return Err("No hay columnas compatibles entre las tablas".into());
    }
    
    let columns_str = common_columns.join(", ");
    
    // Mover datos de tomas a historial_tomas
    let insert_sql = format!(
        "INSERT INTO historial_tomas ({}) SELECT {} FROM tomas",
        columns_str, columns_str
    );
    
    let result = sqlx::query(&insert_sql)
        .execute(pool)
        .await?;
    
    let rows_moved = result.rows_affected();
    
    // Limpiar tabla original
    sqlx::query("DELETE FROM tomas")
        .execute(pool)
        .await?;
    
    Ok(rows_moved)
}



/// Configura el scheduler para ejecutar el traspaso cada domingo a las 23:59:59
pub async fn setup_scheduler(pool: SqlitePool) -> Result<(), Box<dyn std::error::Error>> {
    let sched = JobScheduler::new().await?;
    
    // Cron expression: "59 59 23 * * SUN" = cada domingo a las 23:59:59
    // Formato: sec min hour day_of_month month day_of_week
    let job = Job::new_async("59 59 23 * * SUN", move |_uuid, _l| {
        let pool_clone = pool.clone();
        Box::pin(async move {
            println!("🕐 Ejecutando traspaso programado - {}", chrono::Utc::now().format("%Y-%m-%d %H:%M:%S"));
            
            match move_tomas_to_history(&pool_clone).await {
                Ok(rows_moved) => {
                    println!("✅ Traspaso completado: {} registros movidos a histórico", rows_moved);
                }
                Err(e) => {
                    eprintln!("❌ Error en traspaso programado: {}", e);
                }
            }
        })
    })?;
    
    sched.add(job).await?;
    sched.start().await?;
    
    println!("📅 Scheduler configurado: traspaso cada domingo a las 23:59:59");
    
    // Mantener el scheduler corriendo
    loop {
        tokio::time::sleep(tokio::time::Duration::from_secs(60)).await;
    }
}

/// Obtener todos los históricos
pub async fn get_all_historicos(pool: &SqlitePool) -> Result<Vec<HistorialToma>, Box<dyn std::error::Error>> {
    let rows = sqlx::query("SELECT * FROM historial_tomas ORDER BY moved_at DESC, fecha_hora_programada DESC")
        .fetch_all(pool)
        .await?;
    
    let mut historicos = Vec::new();
    for row in rows {
        historicos.push(HistorialToma {
            id: Some(row.get("id")),
            medicamento_id: row.get("medicamento_id"),
            fecha_hora_programada: row.get("fecha_hora_programada"),
            fecha_hora_real: row.get("fecha_hora_real"),
            estado: row.get("estado"),
            activo: row.get("activo"),
            moved_at: row.get("moved_at"),
        });
    }
    
    Ok(historicos)
}

/// Obtener histórico por ID
pub async fn get_historico_by_id(pool: &SqlitePool, id: i64) -> Result<Option<HistorialToma>, Box<dyn std::error::Error>> {
    let row = sqlx::query("SELECT * FROM historial_tomas WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await?;
    
    match row {
        Some(row) => Ok(Some(HistorialToma {
            id: Some(row.get("id")),
            medicamento_id: row.get("medicamento_id"),
            fecha_hora_programada: row.get("fecha_hora_programada"),
            fecha_hora_real: row.get("fecha_hora_real"),
            estado: row.get("estado"),
            activo: row.get("activo"),
            moved_at: row.get("moved_at"),
        })),
        None => Ok(None),
    }
}

/// Obtener históricos de un medicamento específico
pub async fn get_historicos_by_medicamento(pool: &SqlitePool, medicamento_id: i64) -> Result<Vec<HistorialToma>, Box<dyn std::error::Error>> {
    let rows = sqlx::query("SELECT * FROM historial_tomas WHERE medicamento_id = ? ORDER BY fecha_hora_programada DESC")
        .bind(medicamento_id)
        .fetch_all(pool)
        .await?;
    
    let mut historicos = Vec::new();
    for row in rows {
        historicos.push(HistorialToma {
            id: Some(row.get("id")),
            medicamento_id: row.get("medicamento_id"),
            fecha_hora_programada: row.get("fecha_hora_programada"),
            fecha_hora_real: row.get("fecha_hora_real"),
            estado: row.get("estado"),
            activo: row.get("activo"),
            moved_at: row.get("moved_at"),
        });
    }
    
    Ok(historicos)
}