use sqlx::{SqlitePool, Row};
use crate::models::medicaments::{Medicament, CreateMedicament, UpdateMedicament, MedicamentWithRelations};
use crate::models::tomas::Toma;
use chrono::TimeZone;

// ==================== OPERACIONES DE MEDICAMENTOS ====================

/// Crear nuevo medicamento
pub async fn create_medicament(pool: &SqlitePool, medicament: CreateMedicament) -> Result<i64, Box<dyn std::error::Error>> {
    let result = sqlx::query(
        "INSERT INTO medicamentos (nombre, dosis, frecuencia_tipo, frecuencia_valor, fecha_inicio, duracion_dias, activo)
         VALUES (?, ?, ?, ?, ?, ?, TRUE)"
    )
    .bind(&medicament.nombre)
    .bind(&medicament.dosis)
    .bind(medicament.frecuencia_tipo.as_str())
    .bind(&medicament.frecuencia_valor)
    .bind(&medicament.fecha_inicio)
    .bind(medicament.duracion_dias)
    .execute(pool)
    .await?;
    
    Ok(result.last_insert_rowid())
}

/// Obtener todos los medicamentos activos
pub async fn get_all_medicaments(pool: &SqlitePool) -> Result<Vec<Medicament>, Box<dyn std::error::Error>> {
    let rows = sqlx::query("SELECT * FROM medicamentos WHERE activo = TRUE ORDER BY nombre")
        .fetch_all(pool)
        .await?;
    
    let mut medicaments = Vec::new();
    for row in rows {
        let frecuencia_str: String = row.get("frecuencia_tipo");
        let frecuencia_tipo = match frecuencia_str.as_str() {
            "diario" => crate::models::medicaments::FrecuenciaTipo::Diario,
            "por_horas" => crate::models::medicaments::FrecuenciaTipo::PorHoras,
            "alterno" => crate::models::medicaments::FrecuenciaTipo::Alterno,
            _ => return Err("Tipo de frecuencia inválido en BD".into()),
        };
        
        let fecha_str: String = row.get("fecha_inicio");
        println!("🔍 DEBUG: fecha_inicio desde BD: '{}'", fecha_str);
        
        // Primero intentar como NaiveDateTime (más común para datos de BD)
        let fecha_inicio = if let Ok(naive_dt) = chrono::NaiveDateTime::parse_from_str(&fecha_str, "%Y-%m-%d %H:%M:%S") {
            println!("✅ Parseado como NaiveDateTime");
            chrono::Local.from_local_datetime(&naive_dt).single().unwrap_or_else(|| {
                chrono::Local.from_utc_datetime(&naive_dt)
            })
        } else if let Ok(date) = chrono::NaiveDate::parse_from_str(&fecha_str, "%Y-%m-%d") {
            println!("✅ Parseado como fecha simple, agregando hora 00:00:00");
            let naive_dt = date.and_hms_opt(0, 0, 0).unwrap();
            chrono::Local.from_local_datetime(&naive_dt).single().unwrap_or_else(|| {
                chrono::Local.from_utc_datetime(&naive_dt)
            })
        } else if let Ok(dt) = chrono::DateTime::parse_from_str(&fecha_str, "%Y-%m-%d %H:%M:%S") {
            println!("✅ Parseado como datetime completo");
            dt.with_timezone(&chrono::Local)
        } else {
            println!("❌ ERROR: No se pudo parsear fecha_inicio: '{}'", fecha_str);
            return Err(format!("No se pudo parsear fecha_inicio: '{}'. Formatos intentados: YYYY-MM-DD HH:MM:SS, YYYY-MM-DD", fecha_str).into());
        };
        
        medicaments.push(Medicament {
            id: Some(row.get("id")),
            nombre: row.get("nombre"),
            dosis: row.get("dosis"),
            frecuencia_tipo,
            frecuencia_valor: row.get("frecuencia_valor"),
            fecha_inicio,
            duracion_dias: row.get("duracion_dias"),
            activo: row.get("activo"),
        });
    }
    
    Ok(medicaments)
}

/// Obtener medicamento por ID
pub async fn get_medicament_by_id(pool: &SqlitePool, id: i64) -> Result<Option<Medicament>, Box<dyn std::error::Error>> {
    let row = sqlx::query("SELECT * FROM medicamentos WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await?;
    
    match row {
        Some(row) => {
            let frecuencia_str: String = row.get("frecuencia_tipo");
            let frecuencia_tipo = match frecuencia_str.as_str() {
                "diario" => crate::models::medicaments::FrecuenciaTipo::Diario,
                "por_horas" => crate::models::medicaments::FrecuenciaTipo::PorHoras,
                "alterno" => crate::models::medicaments::FrecuenciaTipo::Alterno,
                _ => return Err("Tipo de frecuencia inválido en BD".into()),
            };
            
            let fecha_str: String = row.get("fecha_inicio");
            println!("🔍 DEBUG (get_by_id): fecha_inicio desde BD: '{}'", fecha_str);
            
            // Primero intentar como NaiveDateTime (más común para datos de BD)
            let fecha_inicio = if let Ok(naive_dt) = chrono::NaiveDateTime::parse_from_str(&fecha_str, "%Y-%m-%d %H:%M:%S") {
                println!("✅ Parseado como NaiveDateTime");
                chrono::Local.from_local_datetime(&naive_dt).single().unwrap_or_else(|| {
                    chrono::Local.from_utc_datetime(&naive_dt)
                })
            } else if let Ok(date) = chrono::NaiveDate::parse_from_str(&fecha_str, "%Y-%m-%d") {
                println!("✅ Parseado como fecha simple, agregando hora 00:00:00");
                let naive_dt = date.and_hms_opt(0, 0, 0).unwrap();
                chrono::Local.from_local_datetime(&naive_dt).single().unwrap_or_else(|| {
                    chrono::Local.from_utc_datetime(&naive_dt)
                })
            } else {
                println!("❌ ERROR (get_by_id): No se pudo parsear fecha_inicio: '{}'", fecha_str);
                return Err(format!("No se pudo parsear fecha_inicio: '{}'. Formatos intentados: YYYY-MM-DD HH:MM:SS, YYYY-MM-DD", fecha_str).into());
            };
            
            Ok(Some(Medicament {
                id: Some(row.get("id")),
                nombre: row.get("nombre"),
                dosis: row.get("dosis"),
                frecuencia_tipo,
                frecuencia_valor: row.get("frecuencia_valor"),
                fecha_inicio,
                duracion_dias: row.get("duracion_dias"),
                activo: row.get("activo"),
            }))
        },
        None => Ok(None),
    }
}

/// Actualizar medicamento
pub async fn update_medicament(pool: &SqlitePool, id: i64, update: UpdateMedicament) -> Result<bool, Box<dyn std::error::Error>> {
    // Obtener medicamento actual
    let current = get_medicament_by_id(pool, id).await?;
    let current = match current {
        Some(med) => med,
        None => return Ok(false),
    };
    
    // Usar valores actuales si no se proporcionan nuevos
    let nombre = update.nombre.unwrap_or(current.nombre);
    let dosis = update.dosis.unwrap_or(current.dosis);
    let frecuencia_tipo = update.frecuencia_tipo.unwrap_or(current.frecuencia_tipo);
    let frecuencia_valor = update.frecuencia_valor.unwrap_or(current.frecuencia_valor);
    let fecha_inicio = update.fecha_inicio.unwrap_or(current.fecha_inicio.format("%Y-%m-%d %H:%M:%S").to_string());
    let duracion_dias = update.duracion_dias.or(current.duracion_dias);
    let activo = update.activo.unwrap_or(current.activo);
    
    let result = sqlx::query(
        "UPDATE medicamentos SET nombre = ?, dosis = ?, frecuencia_tipo = ?, frecuencia_valor = ?, 
         fecha_inicio = ?, duracion_dias = ?, activo = ? WHERE id = ?"
    )
    .bind(nombre)
    .bind(dosis)
    .bind(frecuencia_tipo.as_str())
    .bind(frecuencia_valor)
    .bind(&fecha_inicio)
    .bind(duracion_dias)
    .bind(activo)
    .bind(id)
    .execute(pool)
    .await?;
    
    Ok(result.rows_affected() > 0)
}

/// Desactivar medicamento (soft delete)
pub async fn delete_medicament(pool: &SqlitePool, id: i64) -> Result<bool, Box<dyn std::error::Error>> {
    let result = sqlx::query("UPDATE medicamentos SET activo = FALSE WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    
    Ok(result.rows_affected() > 0)
}

/// Obtener medicamento con sus relaciones (tomas e historial)
pub async fn get_medicament_with_relations(pool: &SqlitePool, id: i64) -> Result<Option<MedicamentWithRelations>, Box<dyn std::error::Error>> {
    // Obtener medicamento base
    let medicament = get_medicament_by_id(pool, id).await?;
    let medicament = match medicament {
        Some(med) => med,
        None => return Ok(None),
    };
    
    // Obtener tomas activas
    let tomas = get_tomas_by_medicament_id(pool, id, false).await?;
    
    // Obtener historial de tomas
    let historial_tomas = get_tomas_by_medicament_id(pool, id, true).await?;
    
    Ok(Some(MedicamentWithRelations {
        id: medicament.id,
        nombre: medicament.nombre,
        dosis: medicament.dosis,
        frecuencia_tipo: medicament.frecuencia_tipo,
        frecuencia_valor: medicament.frecuencia_valor,
        fecha_inicio: medicament.fecha_inicio,
        duracion_dias: medicament.duracion_dias,
        activo: medicament.activo,
        tomas,
        historial_tomas,
    }))
}

/// Obtener todos los medicamentos con sus relaciones
pub async fn get_all_medicaments_with_relations(pool: &SqlitePool) -> Result<Vec<MedicamentWithRelations>, Box<dyn std::error::Error>> {
    let medicaments = get_all_medicaments(pool).await?;
    let mut result = Vec::new();
    
    for medicament in medicaments {
        if let Some(id) = medicament.id {
            if let Some(med_with_relations) = get_medicament_with_relations(pool, id).await? {
                result.push(med_with_relations);
            }
        }
    }
    
    Ok(result)
}

// ==================== OPERACIONES DE TOMAS ====================

/// Obtener tomas por medicamento (pendientes o historial)
pub async fn get_tomas_by_medicament_id(pool: &SqlitePool, medicament_id: i64, from_history: bool) -> Result<Vec<Toma>, Box<dyn std::error::Error>> {
    let table_name = if from_history { "historial_tomas" } else { "tomas" };
    let query = format!("SELECT * FROM {} WHERE medicamento_id = ? ORDER BY fecha_hora_programada", table_name);
    
    let rows = sqlx::query(&query)
        .bind(medicament_id)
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