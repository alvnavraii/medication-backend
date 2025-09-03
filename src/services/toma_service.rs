use sqlx::SqlitePool;
use crate::models::tomas::{CreateToma, UpdateToma};
use crate::database::toma_db;
use chrono::{DateTime, Local, NaiveDateTime, NaiveDate, TimeZone};
use crate::models::tomas::Toma;

pub struct TomaService;

impl TomaService {
    /// Parsear string de fecha a DateTime<Local>
    fn parse_fecha_inicio(fecha_str: &str) -> Result<DateTime<Local>, Box<dyn std::error::Error>> {
        // Si es solo una fecha (YYYY-MM-DD), agregar hora por defecto
        if let Ok(naive_date) = NaiveDate::parse_from_str(fecha_str, "%Y-%m-%d") {
            let naive_dt = naive_date.and_hms_opt(0, 0, 0).unwrap();
            return Ok(Local.from_local_datetime(&naive_dt).single().unwrap_or_else(|| {
                Local.from_utc_datetime(&naive_dt)
            }));
        }
        
        // Intentar diferentes formatos de datetime
        let formats = [
            "%Y-%m-%d %H:%M:%S",
            "%Y-%m-%dT%H:%M:%S",
            "%Y-%m-%dT%H:%M:%SZ",
            "%Y-%m-%d %H:%M",
        ];
        
        for format in &formats {
            if let Ok(naive_dt) = NaiveDateTime::parse_from_str(fecha_str, format) {
                return Ok(Local.from_local_datetime(&naive_dt).single().unwrap_or_else(|| {
                    Local.from_utc_datetime(&naive_dt)
                }));
            }
        }
        
        Err(format!("No se pudo parsear la fecha: '{}'. Formatos soportados: YYYY-MM-DD, YYYY-MM-DD HH:MM:SS", fecha_str).into())
    }
    
    /// Crear nueva toma con validaciones de negocio
    pub async fn create_toma(
        pool: &SqlitePool,
        toma: CreateToma,
    ) -> Result<i64, Box<dyn std::error::Error>> {
        // Validaciones de negocio primero
        if toma.fecha_hora_programada.trim().is_empty() {
            return Err("La fecha programada no puede estar vacía".into());
        }
        
        if toma.medicamento_id <= 0 {
            return Err("El ID del medicamento debe ser mayor a 0".into());
        }
        
        if !["pendiente", "completada"].contains(&toma.estado.as_str()) {
            return Err("Estado inválido. Debe ser 'pendiente' o 'completada'".into());
        }
        
        // Parsear fecha_hora_programada
        let _fecha_programada = Self::parse_fecha_inicio(&toma.fecha_hora_programada)?;
        
        // Llamar a la función de base de datos con el toma original
        toma_db::create_toma(pool, toma).await
    }

    // Obtener todas las tomas
    pub async fn get_all_tomas(
        pool: &SqlitePool,
    ) -> Result<Vec<Toma>, Box<dyn std::error::Error>> {
        toma_db::get_all_tomas(pool).await
    }

    // Obtener toma por ID
    pub async fn get_toma_by_id(
        pool: &SqlitePool,
        id: i64,
    ) -> Result<Option<Toma>, Box<dyn std::error::Error>> {
        if id <= 0 {
            return Err("ID inválido".into());
        }
        
        toma_db::get_toma_by_id(pool, id).await
    }

    // Actualizar toma
    pub async fn update_toma(
        pool: &SqlitePool,
        id: i64,
        update: UpdateToma,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        if id <= 0 {
            return Err("ID inválido".into());
        }
        
        // Validar campos si están presentes
        if let Some(ref fecha_hora_programada) = update.fecha_hora_programada {
            if fecha_hora_programada.trim().is_empty() {
                return Err("La fecha programada no puede estar vacía".into());
            }
        }
        
        if let Some(ref estado) = update.estado {
            if !["pendiente", "completada"].contains(&estado.as_str()) {
                return Err("Estado inválido. Debe ser 'pendiente' o 'completada'".into());
            }
        }
        
        toma_db::update_toma(pool, id, update).await
    }

    // Desactivar toma
    pub async fn delete_toma(
        pool: &SqlitePool,
        id: i64,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        if id <= 0 {
            return Err("ID inválido".into());
        }
        
        toma_db::delete_toma(pool, id).await
    }
}
    
    






