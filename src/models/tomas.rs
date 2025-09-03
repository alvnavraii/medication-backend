use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Toma {
    pub id: Option<i64>,
    pub medicamento_id: i64,
    pub fecha_hora_programada: String,
    pub fecha_hora_real: Option<String>,
    pub estado: String,
    pub activo: bool,
}

#[derive(Debug, Deserialize)]
pub struct CreateToma {
    pub medicamento_id: i64,
    pub fecha_hora_programada: String,
    pub estado: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateToma {
    pub medicamento_id: Option<i64>,
    pub fecha_hora_programada: Option<String>,
    pub fecha_hora_real: Option<String>,
    pub estado: Option<String>,
    pub activo: Option<bool>,
}
