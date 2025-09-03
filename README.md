# 💊 Medication Backend

Backend API para gestión de medicamentos y tomas desarrollado en Rust.

## 🚀 Características

- **API REST completa** para medicamentos, tomas e históricos
- **Base de datos SQLite** con esquema optimizado
- **Scheduler automático** para traspaso de datos a histórico
- **Interfaz web** con documentación de endpoints
- **Arquitectura modular** con separación de responsabilidades

## 📋 Endpoints Disponibles

### 💊 Medicamentos
- `GET /medicamentos` - Listar todos los medicamentos
- `POST /medicamentos` - Crear nuevo medicamento
- `GET /medicamentos/:id` - Obtener medicamento por ID
- `PUT /medicamentos/:id` - Actualizar medicamento
- `DELETE /medicamentos/:id` - Desactivar medicamento

### 📋 Tomas
- `GET /tomas` - Listar todas las tomas
- `POST /tomas` - Crear nueva toma
- `GET /tomas/:id` - Obtener toma por ID
- `PUT /tomas/:id` - Actualizar toma
- `DELETE /tomas/:id` - Desactivar toma

### 📚 Históricos (Solo lectura)
- `GET /historicos` - Listar históricos
- `GET /historicos/:id` - Obtener histórico por ID
- `GET /medicamentos/:id/historicos` - Históricos de un medicamento

## 🛠️ Tecnologías

- **Rust** - Lenguaje de programación
- **Axum** - Framework web
- **SQLite** - Base de datos
- **Tokio** - Runtime asíncrono
- **Serde** - Serialización JSON
- **Chrono** - Manejo de fechas

## 🚀 Instalación y Uso

### Prerrequisitos
- Rust 1.70+
- Cargo

### Ejecutar el servidor
```bash
cargo run
```

El servidor estará disponible en `http://localhost:4528`

### Interfaz Web
Visita `http://localhost:4528` para ver la documentación interactiva de la API.

## 📊 Base de Datos

El sistema utiliza SQLite con las siguientes tablas:
- `medicamentos` - Información de medicamentos
- `tomas` - Registro de tomas programadas/realizadas
- `historial_tomas` - Histórico de tomas (traspaso automático)

### Traspaso Automático
Cada domingo a las 23:59:59 se ejecuta automáticamente el traspaso de tomas a la tabla de históricos.

## 🏗️ Arquitectura

```
src/
├── models/          # Estructuras de datos
├── database/        # Operaciones de BD
├── services/        # Lógica de negocio
├── handlers/        # Controladores HTTP
├── routes/          # Definición de rutas
└── server.rs        # Configuración del servidor
```

## 📝 Licencia

Este proyecto está licenciado bajo la **GNU General Public License v3.0** (GPL v3).

Para más información sobre los términos y condiciones de esta licencia, consulta:
https://www.gnu.org/licenses/gpl-3.0.html

## 👨‍💻 Autor

**Rafa Álvarez** - [alvnavraii@gmail.com](mailto:alvnavraii@gmail.com)

## 🤝 Contribuciones

Las contribuciones son bienvenidas. Por favor:
1. Fork el proyecto
2. Crea una rama para tu feature (`git checkout -b feature/AmazingFeature`)
3. Commit tus cambios (`git commit -m 'Add some AmazingFeature'`)
4. Push a la rama (`git push origin feature/AmazingFeature`)
5. Abre un Pull Request

## 📞 Soporte

Si tienes preguntas o problemas, por favor abre un [issue](https://github.com/alvnavraii/medication-backend/issues) en GitHub.
