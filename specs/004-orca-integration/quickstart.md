# Quickstart & Validation Guide: `004-orca-integration`

## 1. Checkpoints automatizados

```bash
cd /home/alanrichard/orca/Mondey-Codefy
cargo check --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml
pnpm typecheck
pnpm test --run
pnpm build
```

**Esperado**:
- Rust: migración `user_version = 4` y tabla `task_orca_links`; resolución de binario rechazando `/usr/bin/orca`; runner JSON con script falso; mapeo de los 6 estados; servicio `register/create worktree/launch agent/refresh links` con `OrcaCli::with_binary`; cascada de borrado; `TaskDto.orcaLink` poblado por LEFT JOIN.
- Frontend: `TaskChip` muestra insignia Orca cuando hay `orcaLink`; `TaskDetailDrawer` muestra sección Orca y llama handlers; `CalendarWorkspace` conecta handlers y refresca estado; tests `orca-integration.test.tsx` y suites previas en verde.

## 2. Validación manual con CLI Orca falso o real

Para no depender de la app Orca real, usar `ORCA_CLI_COMMAND` apuntando a un script ejecutable que responda JSON a:
- `repo list --json`
- `repo add --path <path> --kind git|folder --json`
- `worktree create --name <name> --no-parent --repo path:<path> --json`
- `reference add <url> --worktree <selector> --json`
- `agent launch --agent <id> --worktree <selector> --prompt <texto> --json`
- `worktree ps --json`

Escenarios:
1. Abrir app (`pnpm tauri dev`) → abrir tarea → pulsar **Registrar en Orca** y confirmar `registered`/`repoId` en UI.
2. Pulsar **Crear worktree** y confirmar que la tarea muestra insignia Orca y que se persistió `worktreePath`/`branch`.
3. Elegir agente y pulsar **Trabajar en Orca**; confirmar que el prompt incluye título/ticket/notas de la tarea (sin secretos) y que `agentStatus` pasa a `En ejecución`.
4. Cambiar el JSON de `worktree ps --json` del script falso a estados `waiting`/`done`/`failed` y pulsar **Actualizar estado** (o esperar 15 s); la insignia del calendario debe reflejar el nuevo estado.
5. Configurar `ORCA_CLI_COMMAND=/usr/bin/orca` y confirmar error `ORCA_CLI_NOT_FOUND` sin ejecutar `/usr/bin/orca`.

## 3. Criterios de cierre

- Todos los gates en verde y `pnpm build` correcto.
- `specs/004-orca-integration/tasks.md` con T001–T013 marcadas `[X]`.
- `capabilities/default.json` sin cambios y sin uso de `/usr/bin/orca` en código/pruebas.
