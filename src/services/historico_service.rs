use sqlx::SqlitePool;
use crate::models::historicos::HistorialToma;
use crate::database::historial_db;

pub struct HistoricoService;

impl HistoricoService {
    /// Obtener todos los históricos
    pub async fn get_all_historicos(
        pool: &SqlitePool,
    ) -> Result<Vec<HistorialToma>, Box<dyn std::error::Error>> {
        historial_db::get_all_historicos(pool).await
    }
    
    /// Obtener histórico por ID con validación
    pub async fn get_historico_by_id(
        pool: &SqlitePool,
        id: i64,
    ) -> Result<Option<HistorialToma>, Box<dyn std::error::Error>> {
        if id <= 0 {
            return Err("ID inválido".into());
        }
        
        historial_db::get_historico_by_id(pool, id).await
    }
    
    /// Obtener históricos de un medicamento específico
    pub async fn get_historicos_by_medicamento(
        pool: &SqlitePool,
        medicamento_id: i64,
    ) -> Result<Vec<HistorialToma>, Box<dyn std::error::Error>> {
        if medicamento_id <= 0 {
            return Err("ID de medicamento inválido".into());
        }
        
        historial_db::get_historicos_by_medicamento(pool, medicamento_id).await
    }
}
