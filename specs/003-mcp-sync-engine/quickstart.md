# Quickstart & Validation Guide: `003-mcp-sync-engine`

## 1. Checkpoints automatizados

```bash
cd /home/alanrichard/orca/Mondey-Codefy
cargo check --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml
pnpm typecheck
pnpm test --run
pnpm build
```

**Esperado**: `cargo test` cubre lectura de `mcp_config.json` (con `MONDEY_MCP_CONFIG_PATH` temporal), redacción de secretos, cliente MCP con transporte simulado (incluyendo error JSON-RPC), mapeo Teable↔Mondey, CRUD de `project_sync_bindings`/`sync_runs`, `pull`/`push`/`both`, fallo remoto parcial conservando local y migración `user_version = 3`. `vitest` cubre la sección Sincronización con mocks de `sync-ipc` y `tauri`.

## 2. Validación manual de seguridad (Principio V)

1. Verifica que en el repo no exista ningún valor de token/API key (`git grep -i "teable_acc"` y búsqueda equivalente de `ATATT` deben devolver vacío).
2. En la sección **Sincronización**, inspecciona las tarjetas de servidor: deben mostrar `teable`, transporte `stdio` y nombres de variables (`TEABLE_BASE_URL`, `TEABLE_DEFAULT_BASE_ID`, etc.), **nunca** valores de `TEABLE_API_KEY`.
3. Fuerza un error simulado que incluya un token en el mensaje (tests) y comprueba que la UI/resumen muestra `<REDACTED>`.

## 3. Validación funcional con servidores simulados (sin credenciales)

Las pruebas automatizadas usan transportes MCP simulados; no requieren internet. Para probar manualmente con la configuración real local (opcional):

1. Tener `~/.gemini/config/mcp_config.json` con el servidor `teable` y `TEABLE_API_KEY` válida fuera del repo.
2. Abrir la app (`pnpm tauri dev`), ir a **Sincronización**:
   - Pulsar **Probar conexión** en `teable` y confirmar `Conectado` + número de herramientas.
   - Crear un vínculo para un proyecto activo (dejar IDs vacíos para usar default del servidor o escribir base/tabla/vista).
   - Pulsar **Jalar remoto** (`pull`) y verificar que las tareas aparecen en el calendario con color de proyecto y `externalSource = teable`.
   - Editar una tarea local (título/fecha/estado) y pulsar **Enviar local** (`push`); la tarea se actualiza/crea en Teable y el resumen muestra contadores.
   - Simular sin red o con servidor caído y pulsar **Sincronizar ambos**; las tareas locales deben permanecer y el panel debe mostrar el error redactado.
4. Revisar `sync_runs`/historial en la UI y confirmar `status`, contadores y que no hay secretos.

## 4. Criterios de cierre

- Todos los gates en verde.
- `specs/003-mcp-sync-engine/tasks.md` con T001–T013 marcadas `[X]`.
- Sin tokens/API keys en `git diff`, UI o mensajes.
