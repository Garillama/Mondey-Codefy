# Phase 0 Research: Calendario Interactivo de Tareas Vinculadas a Proyectos

**Feature**: `002-calendar-task-manager`
**Date**: 2026-12-21

## 1. Motor de Calendario y Drag & Drop en React 19 + Tailwind CSS v4

- **Decision**: Construir una cuadrícula de calendario modular propia en React 19 + Tailwind CSS v4 compuesta por vistas desacopladas (`MonthView.tsx`, `TimeGridView.tsx` para Semana/Día, `AgendaView.tsx` y `UnscheduledTray.tsx`), apoyada en un módulo puro de aritmética de fechas locales (`src/lib/calendar-dates.ts`) y API estándar HTML5 Drag & Drop (`dataTransfer` con MIME `application/x-mondey-task-id`).
- **Rationale**:
  1. **Aislamiento para orquestación multi-agente (1 agente por archivo)**: Separar `calendar-dates.ts`, `TaskChip.tsx`, `MonthView.tsx`, `TimeGridView.tsx`, `AgendaView.tsx` y `UnscheduledTray.tsx` permite que DeepSeek y ChatGPT trabajen en paralelo sin tocar el mismo archivo ni instalar paquetes adicionales en `package.json`.
  2. **Cero fricción en pruebas `jsdom` (Vitest)**: Librerías imperativas como FullCalendar dependen de `ResizeObserver` y geometría real de layout (`getBoundingClientRect`), fallando o requiriendo hacks frágiles en `jsdom`. Con HTML5 Drag & Drop nativo (`onDragStart` / `onDragOver` / `onDrop`), Vitest prueba de forma determinista arrastrar desde "Sin programar" hacia un día, mover entre fechas y desprogramar.
  3. **Rendimiento y peso**: Renderizar 500 tareas locales tarda `< 10 ms` en React 19 (`SC-003 < 500 ms`) sin sumar ~180 KB gzipped de dependencias externas ni hojas CSS conflictivas con Tailwind v4.
- **Alternatives considered**:
  - `@fullcalendar/react` (`daygrid`, `timegrid`, `list`, `interaction`): Rechazado por introducir 5 dependencias nuevas, mutación DOM externa para `Draggable` en la bandeja lateral y fragilidad en Vitest `jsdom`.
  - `react-big-calendar`: Rechazado por requerir adaptadores de fechas legacy (`moment`/`date-fns`) y soporte limitado en React 19 strict types para bandejas externas sin fecha.

## 2. Manejo de Fechas Locales Sin Desfases de Zona Horaria

- **Decision**: Almacenar fechas de día completo como cadenas `YYYY-MM-DD` en zona horaria local (nunca `new Date("YYYY-MM-DD")` interpretado en UTC) y horas opcionales como `HH:MM` en formato 24 horas (`00:00` a `23:59`). El módulo `src/lib/calendar-dates.ts` construirá objetos de calendario local mediante `new Date(year, monthIndex, day)` y validará el mismo formato `YYYY-MM-DD` y `HH:MM` en el backend Rust (`chrono::NaiveDate` y `chrono::NaiveTime`).
- **Rationale**: Evita el clásico error donde `2026-12-23T00:00:00Z` en México (`UTC-6`) retrocede visualmente al `2026-12-22`, cumpliendo el supuesto explícito de `spec.md` y manteniendo compatibilidad directa con el campo `fecha de entrega` de Teable en la Fase 3.
- **Alternatives considered**:
  - Guardar timestamps UTC completos para tareas de día completo: Rechazado porque desplaza tareas al día anterior/siguiente al cambiar huso horario o formatear en frontend.

## 3. Esquema SQLite Migración `002` y Unión con `projects`

- **Decision**: Añadir la migración `src-tauri/src/db/migrations/002_create_tasks.sql` aplicada cuando `PRAGMA user_version < 2`, fijando `PRAGMA user_version = 2`. Definir `project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE` y resolver en `list_tasks` / `get_task` un `INNER JOIN projects p ON p.id = t.project_id` que devuelva en `TaskDto` los metadatos visuales y de carpeta del proyecto (`projectName`, `projectColor`, `projectStatus`, `projectFolderPath`, `projectFolderHealth`).
- **Rationale**: Evita consultas `N+1` desde React, permite filtrar en SQLite `p.status = 'active'` por defecto (ocultando tareas de proyectos archivados según el caso borde de `spec.md`) y garantiza integridad referencial automática al eliminar un proyecto tras mostrar el conteo devuelto por `count_project_tasks`.
- **Alternatives considered**:
  - Duplicar color y ruta de carpeta dentro de `tasks`: Rechazado porque quedaría desincronizado cuando el usuario edite el color o relocalice la carpeta del proyecto en la vista de Proyectos.

## 4. Preparación No Intrusiva para Fase 3 (MCP Sync) y Fase 4 (Orca)

- **Decision**: Incluir desde la migración `002` las columnas anulables `external_source TEXT` y `external_id TEXT` con índice único parcial (`WHERE external_source IS NOT NULL AND external_id IS NOT NULL`), y diseñar `TaskDetailDrawer.tsx` con una sección dedicada **"Espacio de trabajo local"** que muestre la carpeta heredada del proyecto y el botón **"Abrir carpeta"** (punto exacto de extensión donde Fase 4 añadirá `"Trabajar en Orca"`).
- **Rationale**: Evita reescribir la tabla `tasks` o rediseñar el drawer en las fases 3 y 4, sin adelantar lógica fuera del alcance de Fase 2.
- **Alternatives considered**:
  - Omitir `external_source`/`external_id` y recrear toda la tabla en Fase 3: Rechazado porque SQLite requiere recreación completa de tabla para añadir restricciones compuestas limpias.
