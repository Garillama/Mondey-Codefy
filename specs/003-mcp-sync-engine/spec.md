# Feature Specification: Motor de Sincronización MCP Bidireccional

**Feature Branch**: `003-mcp-sync-engine`

**Created**: 2026-12-21

**Status**: Draft

**Input**: User description: "Conectar Mondey-Codefy con proveedores de tareas vía Model Context Protocol (MCP), comenzando con Teable, manteniendo SQLite local como fuente inmediata y sincronizando cambios de forma bidireccional y trazable sin exponer credenciales."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Descubrir y probar servidores MCP locales sin exponer secretos (Priority: P1)

Como usuario que ya tiene servidores MCP configurados localmente (por ejemplo el servidor `teable` en `~/.gemini/config/mcp_config.json`), quiero que Mondey-Codefy detecte esas conexiones, muestre su estado y permita probar el handshake MCP y el catálogo de herramientas, sin que ninguna clave o token llegue jamás a la interfaz, a los logs ni a los mensajes de error.

**Why this priority**: Sin un cliente MCP seguro en el backend Rust no es posible conectar ninguna fuente externa de tareas y se arriesgaría el Principio V (seguridad de credenciales).

**Independent Test**: Con una configuración MCP local que incluye un servidor `stdio` (Teable) y uno `http`, abrir la sección Sincronización, ver los servidores listados con su transporte y llaves de entorno redactadas (solo nombres), y pulsar "Probar conexión" para ver el resultado del `initialize` + `tools/list` de un servidor simulado.

**Acceptance Scenarios**:

1. **Given** que existe `~/.gemini/config/mcp_config.json` con un servidor `teable` de tipo `stdio`, **When** la aplicación consulta los servidores MCP, **Then** devuelve su nombre, transporte y nombres de variables de entorno, pero **nunca** los valores de `TEABLE_API_KEY` ni de otros secretos.
2. **Given** un servidor MCP accesible, **When** el usuario pulsa "Probar conexión", **Then** el backend realiza `initialize` y `tools/list` por JSON-RPC 2.0 y reporta `conectado`, versión de protocolo, nombre del servidor y número de herramientas.
3. **Given** un servidor MCP que falla o devuelve un error con el token incluido en el texto, **When** se reporta el error, **Then** cualquier valor secreto conocido de la configuración se redacta antes de devolver el mensaje por IPC o guardarlo.

---

### User Story 2 - Vincular un proyecto local a una tabla Teable (Priority: P2)

Como usuario que organiza tareas por proyecto, quiero asociar cada proyecto local a una fuente MCP/Teable (servidor, base, tabla y vista opcionales) y guardar ese vínculo en SQLite, para que la sincronización sepa de dónde jalar y hacia dónde enviar las tareas.

**Why this priority**: El vínculo proyecto↔tabla es el puente de dominio que da contexto y trazabilidad a cada tarea; sin él la sincronización no puede ejecutarse por proyecto.

**Independent Test**: En la sección Sincronización, seleccionar un proyecto activo, elegir el servidor `teable`, guardar un vínculo con IDs opcionales, recargar la vista y comprobar que el vínculo persiste; eliminarlo y comprobar que desaparece.

**Acceptance Scenarios**:

1. **Given** un proyecto activo existente y un servidor MCP llamado `teable`, **When** el usuario guarda un vínculo con `baseId`, `tableId` y `viewId` opcionales, **Then** el vínculo queda persistido en `project_sync_bindings` y asociado al proyecto.
2. **Given** un vínculo existente, **When** el usuario lo edita o lo elimina, **Then** los cambios se reflejan de inmediato y el borrado se hace en cascada si el proyecto se elimina.
3. **Given** un proyecto inexistente o un proveedor no soportado, **When** se intenta guardar el vínculo, **Then** el backend devuelve un error de validación en español sin tocar la base.

---

### User Story 3 - Sincronizar tareas localmente con trazabilidad y tolerancia a fallos (Priority: P3)

Como usuario del calendario, quiero ejecutar sincronizaciones manuales en dirección `pull`, `push` o `both` entre mi proyecto local y Teable, conservando siempre mis cambios locales, reportando cuántas tareas se crearon/actualizaron/omitieron y registrando una corrida de sincronización auditable.

**Why this priority**: Entrega el valor principal del motor local-first: reflejar el tablero remoto sin perder ediciones locales y sin bloquear la interfaz ante errores de red o datos incompletos.

**Independent Test**: Con un servidor MCP simulado que devuelve registros Teable, ejecutar `pull` y verificar que las tareas se crean/actualizan en SQLite con `external_source = 'teable'` y `external_id`; luego ejecutar `push` con una tarea local y verificar que el cliente MCP llama `teable_create_records` / `teable_update_records` y la corrida queda en `sync_runs`. Forzar un error remoto en una tarea y comprobar que se conserva el cambio local y la corrida queda `partial` o `error` con el mensaje redactado.

**Acceptance Scenarios**:

1. **Given** un vínculo de proyecto con el servidor `teable` y registros remotos con campos `Elemento`, `Ticket`, `Estadoo`, `Prioridad`, `fecha de entrega`, `Notas`, **When** se ejecuta `pull`, **Then** el backend mapea etiquetas Teable a los 7 estados y 4 prioridades internas, crea o actualiza tareas locales vinculadas por `external_source`/`external_id` y devuelve el conteo exacto.
2. **Given** tareas locales de un proyecto vinculado, **When** se ejecuta `push`, **Then** las tareas sin referencia remota se crean en Teable y las que ya tienen `external_id` se actualizan mediante los MCP tools, guardando el `external_id` devuelto y registrando `createdRemote`/`updatedRemote`.
3. **Given** una sincronización `both`, **When** se ejecuta, **Then** se envían primero los cambios locales y después se jalan los remotos, conservando el cambio local si falla una operación remota y devolviendo un resumen con `status`, contadores y errores redactados.
4. **Given** un registro remoto con fecha vacía o formato inválido, o con campos faltantes, **When** se procesa, **Then** los campos opcionales se normalizan a `null`, los inválidos se reportan/saltan sin abortar el resto y nunca se corrompe una tarea existente.
5. **Given** una corrida de sincronización terminada, **When** el usuario consulta el historial, **Then** se muestra la última corrida por proyecto con dirección, estado y contadores, sin secretos.

### Edge Cases

- `~/.gemini/config/mcp_config.json` no existe, está malformado o no tiene `mcpServers`: la UI muestra estado vacío/error controlado; no debe caerse ni exponer rutas de entorno sensibles.
- Un servidor `stdio` apunta a un comando inexistente o a un script que no responde: timeout controlado y error `MCP_CONNECTION_ERROR` redactado.
- Un servidor HTTP devuelve `application/json` o `text/event-stream` (SSE con líneas `data:`): ambos formatos deben poder interpretarse.
- Un servidor MCP devuelve `isError: true` en `tools/call`: se propaga como fallo de la operación individual, no como pánico.
- Registros remotos duplicados con el mismo `id`: se actualiza el mismo registro local, no se duplica.
- Tareas locales con horario (`start_time`/`end_time`) que Teable no modela: no se envían esos campos remotos y al jalar se conserva el horario local si la fecha programada no cambió; si la fecha cambia o se limpia, se limpian las horas.
- Cambios locales hechos sin conexión: `push` los envía al reconectar; si falla el remoto, la tarea local permanece intacta y el error queda en el resumen de la corrida.
- Credenciales en texto de error, stderr del proceso, URL o argumentos: deben redactarse antes de salir del backend.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: El backend Rust DEBE leer la configuración MCP local desde `MONDEY_MCP_CONFIG_PATH` (si está definido) o `~/.gemini/config/mcp_config.json`, soportando servidores `command/args/env` (`stdio`) y `url/headers` (`Streamable HTTP`).
- **FR-002**: El backend NUNCA DEBE enviar valores de `env`/`headers`/tokens al frontend, logs ni errores; solo podrá exponer nombres de llaves y metadatos no secretos (nombre, transporte, comando/URL, si está configurado).
- **FR-003**: El backend DEBE implementar un cliente MCP JSON-RPC 2.0 sobre `stdio` (proceso hijo, mensajes JSON por líneas) y `Streamable HTTP` (POST JSON, soporte JSON y SSE, timeout), con `initialize`, `ping`, `tools/list` y `tools/call`.
- **FR-004**: El backend DEBE redactar secretos conocidos de la configuración (valores de variables sensibles, tokens `Bearer`, etc.) en cualquier mensaje de error o resumen persistido.
- **FR-005**: El sistema DEBE listar los servidores MCP disponibles, permitir probar su conexión y exponer el nombre/descripcion de sus herramientas.
- **FR-006**: El sistema DEBE permitir crear, actualizar, listar y eliminar vínculos `project_sync_bindings` por proyecto (proveedor `teable`, servidor MCP, IDs opcionales de base/tabla/vista), validando proyecto existente y proveedor soportado.
- **FR-007**: El sistema DEBE ofrecer el mapeo canónico Teable↔Mondey: `Elemento↔title`, `Ticket↔ticket`, `Notas↔notes`, `Estadoo↔status`, `Prioridad↔priority`, `fecha de entrega↔scheduled_date`, con las etiquetas exactas de `data-model.md`.
- **FR-008**: La sincronización `pull` DEBE leer registros remotos vía `teable_get_records`, hacer upsert por `(external_source='teable', external_id)`, crear/actualizar tareas locales, normalizar fechas `YYYY-MM-DD`/ISO, y devolver contadores exactos (`pulled`, `createdLocal`, `updatedLocal`, `skipped`).
- **FR-009**: La sincronización `push` DEBE recorrer las tareas locales del proyecto, actualizar remotas con `external_id` mediante `teable_update_records` y crear remotas nuevas con `teable_create_records`, persistiendo el `external_id` devuelto y reportando `createdRemote`/`updatedRemote`/`pushed`.
- **FR-010**: La dirección `both` DEBE ejecutar `push` y luego `pull` en una sola corrida trazable; cualquier fallo remoto individual NO debe revertir ni borrar el cambio local, y la corrida debe reflejar `partial`/`error` con detalle redactado.
- **FR-011**: Cada corrida DEBE persistirse en `sync_runs` con id, proyecto, proveedor, dirección, estado (`success`/`partial`/`error`), contadores, `errorCount`, resumen de errores redactado y marcas `startedAt`/`finishedAt`.
- **FR-012**: El frontend DEBE ofrecer una sección **Sincronización** que liste servidores MCP y sus estados, permita probar conexión, gestionar vínculos por proyecto y disparar `pull`/`push`/`both`, mostrando resúmenes, errores e historial sin secretos.

### Key Entities

- **McpServerConfig**: configuración local de un servidor MCP (nombre, transporte, comando/args/env o URL/headers); los valores sensibles nunca salen del backend.
- **ProjectSyncBinding**: vínculo 1:1 opcional entre un proyecto local y una tabla remota (`project_id` PK, `provider`, `server_name`, `remote_base_id`, `remote_table_id`, `remote_view_id`).
- **SyncRun**: registro auditable de una sincronización (`id`, `project_id`, `provider`, `direction`, `status`, contadores, errores redactados, timestamps).
- **Task** (existente): se enriquece con `external_source`/`external_id` para trazabilidad MCP y conserva el calendario local como fuente inmediata.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: El 100% de los listados/errores/resúmenes de sincronización devueltos al frontend omiten los valores de `TEABLE_API_KEY`, `ATLASSIAN_API_TOKEN` y cualquier header/env secreto inoculado en pruebas (0 fugas detectadas).
- **SC-002**: La consulta de servidores MCP configurados responde en menos de 1 segundo en pruebas locales con archivo de configuración; la prueba de conexión MCP simulada responde en menos de 2 segundos.
- **SC-003**: Una sincronización `pull`/`push`/`both` sobre 50 tareas simuladas termina en menos de 2 segundos y devuelve contadores que suman exactamente los registros procesados.
- **SC-004**: Tras un fallo remoto forzado en una tarea, el 100% de los cambios locales permanecen intactos y la corrida reporta el error redactado con estado `partial` o `error`.
- **SC-005**: Un usuario puede descubrir servidores, vincular un proyecto y ejecutar una sincronización desde la sección Sincronización en 3 acciones o menos desde la apertura de la app.

## Assumptions

- La configuración MCP local del usuario permanece fuera del repositorio y sigue el formato de `~/.gemini/config/mcp_config.json` (`mcpServers`).
- El proveedor inicial es Teable a través de las herramientas ya definidas en `~/.gemini/config/mcp/teable-mcp.mjs` (`teable_list_tables`, `teable_list_fields`, `teable_list_views`, `teable_get_records`, `teable_get_record`, `teable_create_records`, `teable_update_records`).
- La tabla Teable de seguimiento usa los campos `Elemento`, `Ticket`, `Estadoo`, `Prioridad`, `fecha de entrega` y `Notas` (verificados como metadatos locales), con catálogos idénticos a los estados/prioridades internos.
- La sincronización es manual/bajo demanda en esta fase (sin demonio en segundo plano ni bloqueo del arranque); el calendario local sigue siendo la fuente inmediata de lectura.
- Las pruebas automatizadas usan transportes/tool servers simulados y no requieren credenciales reales ni acceso a internet; la validación contra Teable real es opcional si el usuario tiene credenciales disponibles fuera del repo.
