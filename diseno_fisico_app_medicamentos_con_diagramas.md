# 📱 Diseño físico – Aplicación de Recordatorio de Medicamentos

## 1. Plataforma
- **Multiplataforma**: Android + iOS.  
- **Framework elegido**: Flutter.  
- **Lenguaje**: Dart.  
- **Compilación nativa** con acceso a APIs de notificaciones y almacenamiento.  

---

## 2. Componentes principales
### a) **Interfaz de usuario (UI)**
- Pantalla **Lista de Medicamentos**: muestra todas las medicinas registradas y sus próximas tomas.  
- Pantalla **Detalle de Medicamento**: nombre, dosis, frecuencia, historial.  
- Pantalla **Añadir/Editar Medicamento**: formulario con:
  - Nombre del medicamento.  
  - Dosis (ej. 1 pastilla, 10 ml).  
  - Frecuencia (cada X horas / una vez al día / días alternos).  
  - Hora de inicio.  
  - Duración del tratamiento (opcional).  
- Pantalla **Historial**: registro de tomas confirmadas/omitidas.  

```mermaid
flowchart TD
    A[Inicio App] --> B[Lista de Medicamentos]
    B --> C[Añadir/Editar Medicamento]
    B --> D[Detalle de Medicamento]
    D --> E[Historial de Tomas]
```

---

### b) **Notificaciones locales**
- Sistema de alarmas en el dispositivo.  
- Tipos:
  - **Recurrentes por horas** (ej. cada 6h).  
  - **Diarias a hora fija** (ej. 21:00).  
  - **Alternas** (día sí, día no).  
- Al recibir la notificación → botón **“Tomado / Omitido”**.  

```mermaid
sequenceDiagram
    participant Sistema
    participant Usuario
    Sistema->>Usuario: Notificación (Hora programada)
    Usuario-->>Sistema: Marca "Tomado"
    Sistema-->>Sistema: Actualiza historial
```

---

### c) **Persistencia de datos**
Base de datos local (SQLite o Hive).  
Tablas/colecciones principales:  

```mermaid
erDiagram
    MEDICAMENTOS {
        int id PK
        string nombre
        string dosis
        string frecuencia_tipo
        string frecuencia_valor
        datetime hora_inicio
        int duracion_dias
        boolean activo
    }

    TOMAS {
        int id PK
        int medicamento_id FK
        datetime fecha_hora_programada
        datetime fecha_hora_real
        string estado
    }

    MEDICAMENTOS ||--o{ TOMAS : "genera"
```

---

### d) **Gestión de notificaciones**
- Servicio de **planificación de alarmas** que:
  - Lee la tabla de medicamentos.  
  - Genera las notificaciones en el sistema operativo.  
  - Se actualiza al añadir/editar/borrar un medicamento.  

---

### e) **Opcionales futuros**
- Sincronización en la nube (Firebase/Supabase).  
- Usuarios múltiples (ej. familiar que recibe alertas).  
- Reportes de adherencia al tratamiento.  

---

## 3. Flujos principales
1. **Registrar medicamento** → guarda en BD → programa notificaciones.  
2. **Recibir notificación** → usuario pulsa “Tomado/Omitido” → se guarda en historial.  
3. **Consultar historial** → lista de tomas pasadas y estado.  

---

## 4. Restricciones
- Todo debe funcionar **offline**.  
- Debe consumir muy poca batería → usar APIs nativas de scheduling.  
- Interfaz simple y clara para no despistar.  
