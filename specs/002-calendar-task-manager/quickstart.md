# Quickstart & Validation Guide: `002-calendar-task-manager`

Guía de verificación de los checkpoints de orquestación y pruebas de extremo a extremo para la Fase 2 (`Calendario Interactivo de Tareas`).

## 1. Checkpoints Automatizados del Coordinador (Gemini Carbon)

Al cerrar cada bloque de handoffs en `tasks.md`, todos estos comandos deben finalizar con código `0`:

```bash
cd /home/alanrichard/orca/Mondey-Codefy

# Backend Rust: compilación sin warnings y pruebas de migración 002 + servicio de tareas
cargo check --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml

# Frontend TypeScript + React: tipado estricto, pruebas unitarias de fechas e integración de calendario
pnpm typecheck
pnpm test --run
pnpm build
```

## 2. Ejecución de la Ventana Nativa

```bash
cd /home/alanrichard/orca/Mondey-Codefy
pnpm tauri dev
```

## 3. Escenarios de Validación Funcional

1. **US1 — Calendario como vista inicial y creación por proyecto (`SC-001`):**
   - Abrir la app y confirmar que arranca en **Calendario** centrado en el mes actual.
   - Cambiar entre **Mes**, **Semana**, **Día** y **Agenda** y navegar con `Anterior` / `Hoy` / `Siguiente`.
   - Hacer clic en un día (ej. `2026-12-23`), crear `"Configuración y validación de GA4, GTM y GSC"` asociada al proyecto `"Ah Kim Pech"` con prioridad `Alta` y estado `En proceso`, y verificar que aparece con el color del proyecto.
2. **US2 — Bandeja "Sin programar" y *Drag & Drop* (`SC-002`):**
   - Crear una tarea sin fecha y confirmar que aparece en la bandeja lateral **"Sin programar"**.
   - Arrastrarla desde la bandeja hacia una casilla del calendario, moverla luego a otro día y finalmente arrastrarla de vuelta a **"Sin programar"**; reiniciar la app para confirmar persistencia en SQLite.
3. **US3 — Drawer de detalle y acceso a carpeta del proyecto (`SC-004`):**
   - Hacer clic en una tarea → cambiar su estado a `Hecho` → verificar estilo completado → pulsar **"Abrir carpeta"** en la sección de proyecto/carpeta del drawer y confirmar que abre el directorio local vinculado.
4. **US4 y Caso Borde FR-012 — Filtros, vencidas y conteo al eliminar proyecto:**
   - Crear una tarea con fecha pasada en estado `En proceso` y verificar la etiqueta **Vencida**; activar **"Ocultar completadas"** y filtrar por proyecto.
   - Ir a **Proyectos** → pulsar **Eliminar** sobre un proyecto con tareas → verificar que el diálogo informa exactamente cuántas tareas asociadas se eliminarán del registro local.
