use serde::{Deserialize, Serialize, Serializer};
use chrono::{DateTime, Local};
use crate::models::tomas::Toma;

fn serialize_datetime_human<S>(dt: &DateTime<Local>, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    let formatted = dt.format("%d/%m/%Y %H:%M:%S").to_string();
    serializer.serialize_str(&formatted)
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum FrecuenciaTipo {
    #[serde(rename = "diario")]
    Diario,
    #[serde(rename = "por_horas")]
    PorHoras,
    #[serde(rename = "alterno")]
    Alterno,
}

impl FrecuenciaTipo {
    pub fn as_str(&self) -> &str {
        match self {
            FrecuenciaTipo::Diario => "diario",
            FrecuenciaTipo::PorHoras => "por_horas",
            FrecuenciaTipo::Alterno => "alterno",
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Medicament {
    pub id: Option<i64>,
    pub nombre: String,
    pub dosis: String,
    pub frecuencia_tipo: FrecuenciaTipo,
    pub frecuencia_valor: String,
    #[serde(serialize_with = "serialize_datetime_human")]
    pub fecha_inicio: DateTime<Local>, 
    pub duracion_dias: Option<i32>,
    pub activo: bool,
}

/// Medicamento con sus relaciones anidadas (tomas e historial)
#[derive(Debug, Serialize, Clone)]
pub struct MedicamentWithRelations {
    pub id: Option<i64>,
    pub nombre: String,
    pub dosis: String,
    pub frecuencia_tipo: FrecuenciaTipo,
    pub frecuencia_valor: String,
    #[serde(serialize_with = "serialize_datetime_human")]
    pub fecha_inicio: DateTime<Local>,
    pub duracion_dias: Option<i32>,
    pub activo: bool,
    pub tomas: Vec<Toma>,
    pub historial_tomas: Vec<Toma>,
}

#[derive(Debug, Deserialize)]
pub struct CreateMedicament {
    pub nombre: String,
    pub dosis: String,
    pub frecuencia_tipo: FrecuenciaTipo,
    pub frecuencia_valor: String,
    pub fecha_inicio: String,
    pub duracion_dias: Option<i32>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateMedicament {
    pub nombre: Option<String>,
    pub dosis: Option<String>,
    pub frecuencia_tipo: Option<FrecuenciaTipo>,
    pub frecuencia_valor: Option<String>,
    pub fecha_inicio: Option<String>,
    pub duracion_dias: Option<i32>,
    pub activo: Option<bool>,
}
