use sqlx::{SqlitePool, Row};
use crate::models::tomas::{Toma, CreateToma, UpdateToma};

// ==================== OPERACIONES DE TOMAS ====================

/// Crear nueva toma
pub async fn create_toma(pool: &SqlitePool, toma: CreateToma) -> Result<i64, Box<dyn std::error::Error>> {
    let result = sqlx::query(
        "INSERT INTO tomas (medicamento_id, fecha_hora_programada, estado, activo)
         VALUES (?, ?, ?, TRUE)"
    )
    .bind(toma.medicamento_id)
    .bind(&toma.fecha_hora_programada)
    .bind(&toma.estado)
    .execute(pool)
    .await?;
    
    Ok(result.last_insert_rowid())
}

/// Obtener todas las tomas
pub async fn get_all_tomas(pool: &SqlitePool) -> Result<Vec<Toma>, Box<dyn std::error::Error>> {
    let rows = sqlx::query("SELECT * FROM tomas ORDER BY fecha_hora_programada")
        .fetch_all(pool)
        .await?;
    
    let mut tomas = Vec::new();
    for row in rows {
        tomas.push(Toma {
            id: Some(row.get("id")),
            medicamento_id: row.get("medicamento_id"),
            fecha_hora_programada: row.get("fecha_hora_programada"),
            fecha_hora_real: row.get("fecha_hora_real"),
            estado: row.get("estado"),
            activo: row.get("activo"),
        });
    }
    
    Ok(tomas)
}

/// Obtener toma por ID
pub async fn get_toma_by_id(pool: &SqlitePool, id: i64) -> Result<Option<Toma>, Box<dyn std::error::Error>> {
    let row = sqlx::query("SELECT * FROM tomas WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await?;
    
    match row {
        Some(row) => Ok(Some(Toma {
            id: Some(row.get("id")),
            medicamento_id: row.get("medicamento_id"),
            fecha_hora_programada: row.get("fecha_hora_programada"),
            fecha_hora_real: row.get("fecha_hora_real"),
            estado: row.get("estado"),
            activo: row.get("activo"),
        })),
        None => Ok(None),
    }
}

// Actualizar toma
pub async fn update_toma(pool: &SqlitePool, id: i64, toma: UpdateToma) -> Result<bool, Box<dyn std::error::Error>> {
   let current = get_toma_by_id(pool, id).await?;
   let current = match current {
       Some(toma) => toma,
       None => return Ok(false),
   };
   
   // Usar valores actuales si no se proporcionan nuevos
   let medicamento_id = toma.medicamento_id.unwrap_or(current.medicamento_id);
   let fecha_hora_programada = toma.fecha_hora_programada.unwrap_or(current.fecha_hora_programada);
   let fecha_hora_real = toma.fecha_hora_real.or(current.fecha_hora_real);
   let estado = toma.estado.unwrap_or(current.estado);
   let activo = toma.activo.unwrap_or(current.activo);
   
   let result = sqlx::query(
       "UPDATE tomas SET medicamento_id = ?, fecha_hora_programada = ?, fecha_hora_real = ?, estado = ?, activo = ? WHERE id = ?"
   )
   .bind(medicamento_id)
   .bind(&fecha_hora_programada)
   .bind(&fecha_hora_real)
   .bind(&estado)
   .bind(activo)
   .bind(id)
   .execute(pool)
   .await?;
   
   Ok(result.rows_affected() > 0)
}

/// Desactivar toma (soft delete)
pub async fn delete_toma(pool: &SqlitePool, id: i64) -> Result<bool, Box<dyn std::error::Error>> {
    let result = sqlx::query("UPDATE tomas SET activo = FALSE WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    
    Ok(result.rows_affected() > 0)
}
    