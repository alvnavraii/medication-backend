-- Script para resetear y crear las tablas correctamente
-- Ejecutar con: sqlite3 medicaments.db < reset_database.sql

-- Configurar zona horaria a Europa/Madrid (París/Madrid)
PRAGMA timezone = 'Europe/Madrid';

-- Eliminar tablas existentes
DROP TABLE IF EXISTS historial_tomas;
DROP TABLE IF EXISTS tomas;
DROP TABLE IF EXISTS medicamentos;

-- Crear tabla MEDICAMENTOS con fecha_inicio corregida
CREATE TABLE medicamentos (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    nombre TEXT NOT NULL,
    dosis TEXT NOT NULL,
    frecuencia_tipo TEXT NOT NULL CHECK (frecuencia_tipo IN ('diario', 'por_horas', 'alterno')),
    frecuencia_valor TEXT NOT NULL,
    fecha_inicio DATETIME NOT NULL,  -- Cambiado de hora_inicio a fecha_inicio
    duracion_dias INTEGER,
    activo BOOLEAN NOT NULL DEFAULT TRUE
);

-- Crear tabla TOMAS
CREATE TABLE tomas (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    medicamento_id INTEGER NOT NULL,
    fecha_hora_programada DATETIME NOT NULL,
    fecha_hora_real DATETIME,
    estado TEXT NOT NULL CHECK (estado IN ('pendiente', 'completada', 'omitida')),
    activo BOOLEAN NOT NULL DEFAULT TRUE,
    FOREIGN KEY (medicamento_id) REFERENCES medicamentos(id)
);

-- Crear tabla HISTORIAL_TOMAS (misma estructura que tomas + moved_at)
CREATE TABLE historial_tomas (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    medicamento_id INTEGER NOT NULL,
    fecha_hora_programada DATETIME NOT NULL,
    fecha_hora_real DATETIME,
    estado TEXT NOT NULL CHECK (estado IN ('pendiente', 'completada', 'omitida')),
    activo BOOLEAN NOT NULL DEFAULT TRUE,
    moved_at DATETIME DEFAULT (datetime('now', 'localtime')),
    FOREIGN KEY (medicamento_id) REFERENCES medicamentos(id)
);

-- Crear índices para mejorar rendimiento
CREATE INDEX idx_medicamentos_activo ON medicamentos(activo);
CREATE INDEX idx_tomas_medicamento_id ON tomas(medicamento_id);
CREATE INDEX idx_tomas_fecha_programada ON tomas(fecha_hora_programada);
CREATE INDEX idx_historial_medicamento_id ON historial_tomas(medicamento_id);
CREATE INDEX idx_historial_moved_at ON historial_tomas(moved_at);

-- Insertar datos de ejemplo (opcional) - usando fechas actuales
INSERT INTO medicamentos (nombre, dosis, frecuencia_tipo, frecuencia_valor, fecha_inicio, duracion_dias) VALUES
('Ibuprofeno', '400mg', 'por_horas', '8', datetime('now', 'localtime', 'start of day', '+8 hours'), 7),
('Vitamina D', '1000 UI', 'diario', '1', datetime('now', 'localtime', 'start of day', '+9 hours'), NULL),
('Antibiótico', '500mg', 'por_horas', '12', datetime('now', 'localtime', 'start of day', '+7 hours'), 10);

PRAGMA foreign_keys = ON;
