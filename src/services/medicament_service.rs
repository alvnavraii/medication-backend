use sqlx::SqlitePool;
use crate::models::medicaments::{CreateMedicament, UpdateMedicament, MedicamentWithRelations};
use crate::database::medicament_db;
use chrono::{DateTime, Local, NaiveDateTime, NaiveDate, TimeZone};

pub struct MedicamentService;

impl MedicamentService {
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

    /// Crear nuevo medicamento con validaciones de negocio
    pub async fn create_medicament(
        pool: &SqlitePool,
        medicament: CreateMedicament,
    ) -> Result<i64, Box<dyn std::error::Error>> {
        // Validaciones de negocio primero
        if medicament.nombre.trim().is_empty() {
            return Err("El nombre del medicamento no puede estar vacío".into());
        }
        
        if medicament.dosis.trim().is_empty() {
            return Err("La dosis no puede estar vacía".into());
        }
        
        if !["diario", "por_horas", "alterno", "mensual"].contains(&medicament.frecuencia_tipo.as_str()) {
            return Err("Tipo de frecuencia inválido".into());
        }
        
        // Parsear fecha_inicio
        let _fecha_inicio = Self::parse_fecha_inicio(&medicament.fecha_inicio)?;
        
        // Llamar a la función de base de datos con el medicament original
        medicament_db::create_medicament(pool, medicament).await
    }
    
    /// Obtener todos los medicamentos activos con sus tomas e historial
    pub async fn get_all_medicaments(
        pool: &SqlitePool,
    ) -> Result<Vec<MedicamentWithRelations>, Box<dyn std::error::Error>> {
        medicament_db::get_all_medicaments_with_relations(pool).await
    }
    
    /// Obtener medicamento por ID con validación
    pub async fn get_medicament_by_id(
        pool: &SqlitePool,
        id: i64,
    ) -> Result<Option<MedicamentWithRelations>, Box<dyn std::error::Error>> {
        if id <= 0 {
            return Err("ID inválido".into());
        }
        
        medicament_db::get_medicament_with_relations(pool, id).await
    }
    
    /// Actualizar medicamento con validaciones
    pub async fn update_medicament(
        pool: &SqlitePool,
        id: i64,
        update: UpdateMedicament,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        if id <= 0 {
            return Err("ID inválido".into());
        }
        
        // Validar campos si están presentes
        if let Some(ref nombre) = update.nombre {
            if nombre.trim().is_empty() {
                return Err("El nombre del medicamento no puede estar vacío".into());
            }
        }
        
        if let Some(ref dosis) = update.dosis {
            if dosis.trim().is_empty() {
                return Err("La dosis no puede estar vacía".into());
            }
        }
        
        if let Some(ref frecuencia_tipo) = update.frecuencia_tipo {
            if !["diario", "por_horas", "alterno"].contains(&frecuencia_tipo.as_str()) {
                return Err("Tipo de frecuencia inválido".into());
            }
        }
        
        medicament_db::update_medicament(pool, id, update).await
    }
    
    /// Desactivar medicamento con validación
    pub async fn delete_medicament(
        pool: &SqlitePool,
        id: i64,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        if id <= 0 {
            return Err("ID inválido".into());
        }
        
        medicament_db::delete_medicament(pool, id).await
    }
}
