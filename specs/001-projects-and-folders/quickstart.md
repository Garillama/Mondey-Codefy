# Quickstart & Validation Guide: `001-projects-and-folders`

Esta guía describe cómo compilar, ejecutar y verificar de extremo a extremo la Fase 1 (`Gestión de Proyectos y Vínculo con Carpetas Locales`) una vez completada la implementación.

## 1. Prerrequisitos del Entorno (Linux)

- Rust estable (`rustc` / `cargo` >= 1.85)
- Node.js >= 22 y `pnpm` >= 9
- Librerías del sistema para Tauri v2 en Linux (`webkit2gtk-4.1`, `gtk+-3.0`, `libsoup-3.0`)

Verificación rápida de herramientas:
```bash
rustc --version && cargo --version && pnpm --version
pkg-config --modversion webkit2gtk-4.1 gtk+-3.0
```

## 2. Instalación y Ejecución en Desarrollo

Desde `/home/alanrichard/orca/Mondey-Codefy`:
```bash
pnpm install
pnpm tauri dev
```

## 3. Verificación Automatizada (Quality Gates de Constitución VI)

Todos estos comandos deben terminar con código `0` antes de dar por cerrada la Fase 1:
```bash
# Backend Rust: compilación estricta y suite de pruebas (SQLite, inspector Git/worktrees, unicidad y salud)
cargo check --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml

# Frontend React + TypeScript: verificación estricta de tipos y pruebas de UI
pnpm typecheck
pnpm test --run
```

## 4. Escenarios de Validación Manual de Aceptación

1. **US1 — Crear proyecto Git y carpeta estándar (`SC-001`, `SC-003`):**
   - Abrir la app → clic en **Nuevo proyecto** → ingresar `"Ah Kim Pech"`, elegir color y seleccionar `/home/alanrichard/Documentos/CODEFY/Shopify/akp-store`.
   - Confirmar que antes y después de guardar se clasifica como **Repositorio Git** mostrando su rama activa (`main`) y estado **Disponible**.
   - Intentar crear otro proyecto activo con la misma carpeta y confirmar el bloqueo en español indicando que ya pertenece a `"Ah Kim Pech"` (ver contrato `DUPLICATE_ACTIVE_FOLDER` en [tauri-ipc.md](./contracts/tauri-ipc.md)).
2. **US2 — Búsqueda, edición, archivado y persistencia (`SC-002`):**
   - Filtrar por texto en el buscador, archivar un proyecto y cambiar el filtro a **Archivados** para restaurarlo.
   - Cerrar completamente la ventana y volver a ejecutar `pnpm tauri dev` (incluso sin red): los proyectos deben aparecer en `< 1 s`.
3. **US3 — Salud de carpeta movida y apertura en explorador (`SC-004`):**
   - Crear una carpeta temporal `/tmp/mondey-demo`, vincularla a un proyecto de prueba y pulsar **Abrir carpeta** para confirmar que abre el explorador de archivos.
   - Renombrar `/tmp/mondey-demo` a `/tmp/mondey-demo-movida` desde terminal, pulsar **Revalidar carpetas** en la app, verificar el aviso **Carpeta no encontrada**, pulsar **Relocalizar carpeta** hacia `/tmp/mondey-demo-movida` y confirmar que vuelve a **Disponible**.
   - Eliminar el proyecto de prueba en la app y comprobar en terminal que `/tmp/mondey-demo-movida` sigue intacta en disco.
