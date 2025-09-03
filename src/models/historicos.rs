use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct HistorialToma {
    pub id: Option<i64>,
    pub medicamento_id: i64,
    pub fecha_hora_programada: String,
    pub fecha_hora_real: Option<String>,
    pub estado: String,
    pub activo: bool,
    pub moved_at: Option<String>, // Fecha cuando se movió al histórico
}
