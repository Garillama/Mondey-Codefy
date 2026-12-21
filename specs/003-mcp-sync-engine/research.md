# Phase 0 Research: Motor de Sincronización MCP Bidireccional

**Feature**: `003-mcp-sync-engine`
**Date**: 2026-12-21

## 1. Lectura segura de la configuración MCP local

- **Decision**: Leer `MONDEY_MCP_CONFIG_PATH` si existe, y si no `~/.gemini/config/mcp_config.json` (resolviendo `HOME`/`USERPROFILE` en Rust). Parsear `mcpServers` con `serde_json` a una estructura interna `McpServerConfig { name, transport, command, args, env, url, headers }`. Exponer al frontend solo `McpServerSummaryDto` con `serverName`, `transport`, `configured`, `command`/`url` y `envKeys` (nombres de variables), nunca valores.
- **Rationale**: Cumple el Principio V y permite soportar la configuración existente del usuario sin acoplar el núcleo a Teable. El path de configuración inyectable simplifica pruebas deterministas.
- **Alternatives considered**:
  - Guardar credenciales en SQLite o en el repo: rechazado por Principio V NON-NEGOTIABLE.
  - Leer `mcp_config.json` desde el frontend: rechazado por la frontera Tauri v2 y por exposición de secretos.

## 2. Cliente MCP JSON-RPC 2.0 dual (`stdio` y `Streamable HTTP`)

- **Decision**: Definir el trait `McpTransport { fn request(&mut self, method: &str, params: Value) -> Result<Value, AppError>; }` y un `McpClient<T: McpTransport>` que implemente `initialize`, `ping`, `tools/list` y `tools/call` con ids incrementales. `StdioTransport` lanza el comando configurado con `std::process::Command` (args array, sin shell), escribe JSON-RPC por líneas a stdin y lee líneas de stdout hasta encontrar la respuesta con el id (ignorando notificaciones). `HttpTransport` hace POST a la URL configurada con headers JSON y `Accept: application/json, text/event-stream`, parseando respuesta JSON o eventos SSE (`data:`), con timeout.
- **Rationale**: El servidor local `teable-mcp.mjs` habla JSON-RPC por líneas; Teable expone herramientas MCP concretas. La abstracción permite pruebas con un `MockTransport` en memoria y evita pánicos o dependencias del frontend.
- **Alternatives considered**:
  - Invocar `node` desde el frontend o usar `fetch` en React: viola la frontera Tauri v2 y expone secrets.
  - Solo soportar `stdio`: incumple el requisito de Streamable HTTP y la configuración `context7`/futuros servidores HTTP.
- **Dependencia HTTP**: añadir `reqwest` con `default-features = false`, features `blocking`, `json`, `rustls-tls` (las versiones transitivas de Tauri ya están en `Cargo.lock`; si la resolución de features falla por red, usar la versión bloqueada/caché disponible conservando el trait).

## 3. Redacción de secretos en errores y trazas

- **Decision**: Implementar `SecretRedactor` en `mcp/config.rs` que recopila valores de claves sensibles (`*_TOKEN`, `*_KEY`, `*_SECRET`, `*PASSWORD*`, `Authorization`, `Bearer ...`) de todos los servidores configurados, ordena por longitud descendente y sustituye cada aparición por `<REDACTED>` en cualquier mensaje de error, stderr o resumen de corrida. También aplicar una heurística sobre patrones `Bearer <token>` y valores largos tipo token aunque no provengan de la config.
- **Rationale**: Garantiza `SC-001` y el Principio V incluso si el servidor MCP o la API incluyen el token en un mensaje de error.
- **Alternatives considered**: confiar en no imprimir el token; insuficiente ante errores de terceros.

## 4. Modelo de datos v3 y mapeo Teable

- **Decision**: Migración 003 con `project_sync_bindings` (1:1 por proyecto, `provider='teable'`, IDs remotos opcionales) y `sync_runs` (contadores y errores redactados). Mapeo canónico de campos Teable verificados localmente: `Elemento→title`, `Ticket→ticket`, `Notas→notes`, `Estadoo→status`, `Prioridad→priority`, `fecha de entrega→scheduled_date`. Las etiquetas `Critica` (sin acento) y los 7 estados de Teable se convierten a los valores internos de `data-model.md` de 002. El horario local (`start_time`/`end_time`) no se envía a Teable; al jalar se conserva si la fecha no cambia y se limpia si cambia.
- **Rationale**: Evita reescribir `tasks`, reutiliza `external_source`/`external_id` ya presentes y respeta la taxonomía idéntica a Teable definida en la Fase 2.
- **Alternatives considered**: duplicar todos los campos Teable en una tabla espejo; añade complejidad y rompe la fuente local única.

## 5. Estrategia de sincronización y tolerancia a fallos

- **Decision**: `pull`: `teable_get_records` → normalizar registros → upsert por `(external_source='teable', external_id=record.id)` → mapear campos → crear/actualizar `tasks` locales. `push`: listar tareas locales del proyecto → si tiene `external_id` llamar `teable_update_records`, si no `teable_create_records` y persistir el id remoto devuelto. `both`: `push` y después `pull` dentro de la misma corrida. Cada fallo de registro se acumula en `errorCount`/`errors[]` y determina estado `partial` (si hubo algunos éxitos) o `error` (si nada se procesó o falló la conexión); los cambios locales nunca se revierten. Cada corrida se persiste en `sync_runs`.
- **Rationale**: Simple, determinista y auditable; cumple el Principio III al no bloquear la UI y notificar errores remotos conservando lo local.
- **Alternatives considered**: resolución de conflictos con campos por registro/CRDT; fuera de alcance y sin marcas de sincronización por campo.

## 6. UI de Sincronización y pruebas sin secretos reales

- **Decision**: Nueva sección `Sincronización` en `AppShell` y `App.tsx` con `SyncWorkspace.tsx`: lista servidores MCP, botón probar conexión, formulario de vínculo por proyecto activo (selector de proyecto y servidor, IDs opcionales), lista de vínculos con quitar, botones `Jalar remoto`/`Enviar local`/`Sincronizar ambos` y panel de resultado/última corrida. Pruebas Rust con `MockTransport` y fixtures Teable; pruebas UI con `vi.mock` de `sync-ipc` y `tauri`; la validación real contra Teable queda documentada en `quickstart.md` como paso opcional con credenciales locales.
- **Rationale**: Verifica el flujo completo sin requerir tokens/red en CI y mantiene el Principio V.
