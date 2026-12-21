import { useEffect, useState, type FormEvent, type JSX } from 'react';

import {
  checkMcpServer,
  deleteProjectBinding,
  listMcpServers,
  listProjectBindings,
  listSyncRuns,
  saveProjectBinding,
  syncProjectTasks,
} from '../../lib/sync-ipc';
import { parseCommandError } from '../../lib/tauri';
import type { ProjectDto } from '../../types/project';
import type {
  McpServerCheckDto,
  McpServerSummaryDto,
  ProjectSyncBindingDto,
  SyncDirection,
  SyncRunSummaryDto,
} from '../../types/sync';

export interface SyncWorkspaceProps {
  activeProjects: ProjectDto[];
  onOpenProjects: () => void;
}

const card = 'rounded-xl border border-slate-200 bg-white p-4';
const field = 'mt-1 block w-full rounded-lg border border-slate-300 bg-white px-3 py-2 disabled:bg-slate-100';
const button = 'rounded-lg border border-slate-300 px-3 py-2 font-medium hover:bg-slate-50 disabled:opacity-50';
const primary = 'rounded-lg bg-blue-600 px-3 py-2 font-medium text-white hover:bg-blue-700 disabled:opacity-50';
const statusLabels = { success: 'Exitosa', partial: 'Parcial', error: 'Error' };
const directions = { pull: 'Jalar', push: 'Enviar', both: 'Ambos' };
const actions = [
  ['pull', 'Jalar remoto'],
  ['push', 'Enviar local'],
  ['both', 'Sincronizar ambos'],
] as const;
const remoteFields = [
  ['base', 'Base ID', 'remoteBaseId'],
  ['table', 'Tabla ID', 'remoteTableId'],
  ['view', 'Vista ID', 'remoteViewId'],
] as const;

function RunDetails({ run }: { run: SyncRunSummaryDto }) {
  const counts = {
    Leídas: run.pulled,
    'Creadas en local': run.createdLocal,
    'Actualizadas en local': run.updatedLocal,
    'Creadas en remoto': run.createdRemote,
    'Actualizadas en remoto': run.updatedRemote,
    Omitidas: run.skipped,
    Errores: run.errorCount,
  };

  return (
    <div className="mt-4 space-y-3 rounded-lg bg-slate-50 p-3" aria-live="polite">
      <h4 className="font-semibold">Última sincronización</h4>
      <p>{statusLabels[run.status]} · {directions[run.direction]} · {run.startedAt}</p>
      <dl className="grid grid-cols-2 gap-3 sm:grid-cols-4">
        {Object.entries(counts).map(([label, count]) => (
          <div key={label}>
            <dt className="text-xs text-slate-600">{label}</dt>
            <dd className="font-semibold tabular-nums">{count}</dd>
          </div>
        ))}
      </dl>
      {run.errors.length > 0 && (
        <ul role="alert" className="list-inside list-disc text-red-700">
          {run.errors.map((message, index) => <li key={index}>{message}</li>)}
        </ul>
      )}
    </div>
  );
}

function ServerCheck({ result }: { result: McpServerCheckDto }) {
  if (!result.connected) {
    return <p role="alert" className="text-red-700"><strong>Sin conexión</strong> {result.message}</p>;
  }
  return (
    <div role="status" className="space-y-1">
      <strong className="text-emerald-700">Conectado</strong>
      <p>{result.serverInfoName} · Protocolo {result.protocolVersion ?? 'desconocido'}</p>
      <p>Herramientas ({result.toolCount}): {result.tools.map(tool => tool.name).join(', ')}</p>
    </div>
  );
}

export function SyncWorkspace(props: SyncWorkspaceProps): JSX.Element {
  const { activeProjects, onOpenProjects } = props;
  const [servers, setServers] = useState<McpServerSummaryDto[]>([]);
  const [bindings, setBindings] = useState<ProjectSyncBindingDto[]>([]);
  const [runs, setRuns] = useState<SyncRunSummaryDto[]>([]);
  const [loading, setLoading] = useState(true);
  const [errorBanner, setErrorBanner] = useState<string | null>(null);
  const [checks, setChecks] = useState<Record<string, McpServerCheckDto>>({});
  const [checking, setChecking] = useState<string[]>([]);
  const [selectedId, setSelectedId] = useState('');
  const [saving, setSaving] = useState(false);
  const [busy, setBusy] = useState<Record<string, 'sync' | 'delete' | undefined>>({});

  useEffect(() => {
    let cancelled = false;
    Promise.all([listMcpServers(), listProjectBindings(), listSyncRuns()])
      .then(([serverList, bindingList, runList]) => {
        if (cancelled) return;
        setServers(serverList);
        setBindings(bindingList);
        setRuns(runList);
      })
      .catch(error => {
        if (!cancelled) setErrorBanner(parseCommandError(error).message);
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });
    return () => { cancelled = true; };
  }, []);

  const projectId = activeProjects.find(project => project.id === selectedId)?.id
    ?? activeProjects.find(project => !bindings.some(binding => binding.projectId === project.id))?.id
    ?? activeProjects[0]?.id;
  const existing = bindings.find(binding => binding.projectId === projectId);
  const defaultServer = servers.find(server => selectedId && server.serverName === existing?.serverName)
    ?? servers.find(server => server.serverName === 'teable')
    ?? servers[0];

  async function reloadBindingsAndRuns() {
    const [bindingList, runList] = await Promise.all([listProjectBindings(), listSyncRuns()]);
    setBindings(bindingList);
    setRuns(runList);
  }

  async function check(serverName: string) {
    setChecking(names => [...names, serverName]);
    setErrorBanner(null);
    try {
      const result = await checkMcpServer(serverName);
      setChecks(previous => ({ ...previous, [serverName]: result }));
    } catch (error) {
      setChecks(previous => {
        const next = { ...previous };
        delete next[serverName];
        return next;
      });
      setErrorBanner(parseCommandError(error).message);
    } finally {
      setChecking(names => names.filter(name => name !== serverName));
    }
  }

  async function save(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const form = event.currentTarget;
    const data = new FormData(form);
    const serverName = String(data.get('server') ?? '');
    if (!projectId || !serverName) return;
    setSaving(true);
    setErrorBanner(null);
    try {
      await saveProjectBinding({
        projectId,
        provider: 'teable',
        serverName,
        remoteBaseId: String(data.get('base') ?? '').trim() || null,
        remoteTableId: String(data.get('table') ?? '').trim() || null,
        remoteViewId: String(data.get('view') ?? '').trim() || null,
      });
      await reloadBindingsAndRuns();
      form.reset();
      setSelectedId('');
    } catch (error) {
      setErrorBanner(parseCommandError(error).message);
    } finally {
      setSaving(false);
    }
  }

  async function runAction(id: string, action: SyncDirection | 'delete') {
    setBusy(previous => ({ ...previous, [id]: action === 'delete' ? 'delete' : 'sync' }));
    setErrorBanner(null);
    try {
      if (action === 'delete') {
        await deleteProjectBinding(id);
        await reloadBindingsAndRuns();
      } else {
        const summary = await syncProjectTasks({ projectId: id, direction: action });
        setRuns(previous => [summary, ...previous.filter(run => run.id !== summary.id)]);
      }
    } catch (error) {
      setErrorBanner(parseCommandError(error).message);
    } finally {
      setBusy(previous => ({ ...previous, [id]: undefined }));
    }
  }

  if (loading) return <p role="status" className="p-6 text-slate-500">Cargando sincronización...</p>;

  return (
    <section className="h-full space-y-6 overflow-auto p-6 text-sm text-slate-800 [overflow-wrap:anywhere]">
      <header>
        <h2 className="text-2xl font-semibold text-slate-900">Sincronización</h2>
        <p className="mt-1 text-slate-600">Trabaja en local y sincroniza tus tareas con Teable mediante MCP cuando lo decidas.</p>
      </header>
      {errorBanner && (
        <p role="alert" className="rounded-lg border border-red-200 bg-red-50 p-3 text-red-700">{errorBanner}</p>
      )}

      <section className="space-y-3">
        <h3 className="text-lg font-semibold">Servidores MCP</h3>
        {servers.length === 0 && <p>No hay servidores MCP configurados en ~/.gemini/config/mcp_config.json.</p>}
        <div className="grid gap-3 lg:grid-cols-2">
          {servers.map(server => {
            const name = server.serverName;
            const pending = checking.includes(name);
            return (
              <article key={name} className={card + ' space-y-3'}>
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <h4 className="font-semibold">{name}</h4>
                  <span className="text-xs text-slate-600">
                    {server.transport === 'http' ? 'HTTP' : 'stdio'} · {server.configured ? 'Configurado' : 'Sin configurar'}
                  </span>
                </div>
                {server.command && <code>{server.command}</code>}
                {server.url && <p>{server.url.split(/[?#]/)[0]}</p>}
                {server.envKeys.length > 0 && (
                  <div className="flex flex-wrap items-center gap-2 text-xs">
                    Variables de entorno (solo nombres, nunca valores)
                    {server.envKeys.map(key => <code key={key} className="rounded bg-slate-100 px-2 py-1">{key}</code>)}
                  </div>
                )}
                <button className={button} disabled={pending} onClick={() => check(name)}>
                  {pending ? 'Probando...' : 'Probar conexión'}
                </button>
                {!pending && Object.hasOwn(checks, name) && <ServerCheck result={checks[name]} />}
              </article>
            );
          })}
        </div>
      </section>

      <section className="space-y-3">
        <h3 className="text-lg font-semibold">Vínculo entre proyecto y Teable</h3>
        {activeProjects.length === 0 ? (
          <div className={card + ' space-y-3'}>
            <p>Crea o activa un proyecto para vincularlo a Teable.</p>
            <button className={primary} onClick={onOpenProjects}>Ir a Proyectos</button>
          </div>
        ) : (
          <form key={projectId + selectedId + (existing?.updatedAt ?? '')} className={card} onSubmit={save}>
            <fieldset disabled={saving} className="grid gap-4 sm:grid-cols-3">
              <label htmlFor="sync-project">Proyecto
                <select id="sync-project" className={field} value={projectId} onChange={event => setSelectedId(event.target.value)}>
                  {activeProjects.map(project => <option key={project.id} value={project.id}>{project.name}</option>)}
                </select>
              </label>
              <label htmlFor="sync-provider">Proveedor
                <select id="sync-provider" className={field} disabled><option value="teable">Teable</option></select>
              </label>
              <label htmlFor="sync-server">Servidor MCP
                <select id="sync-server" name="server" className={field} disabled={!defaultServer} defaultValue={defaultServer?.serverName}>
                  {servers.map(server => <option key={server.serverName}>{server.serverName}</option>)}
                </select>
              </label>
              {remoteFields.map(([name, label, key]) => (
                <label key={name} htmlFor={'sync-' + name}>{label}
                  <input
                    id={'sync-' + name}
                    name={name}
                    className={field}
                    placeholder={name === 'table' ? 'Vacío = todas las tablas' : 'Opcional'}
                    defaultValue={selectedId ? existing?.[key] ?? '' : ''}
                  />
                </label>
              ))}
            </fieldset>
            {existing && (
              <p className="mt-3 text-slate-600">
                Guardar reemplaza el vínculo actual. Los campos vacíos usarán los valores predeterminados del servidor.
              </p>
            )}
            <p className="mt-3 text-slate-600">
              Si dejas Tabla ID vacío se sincronizarán todas las tablas de la base. Vista ID solo aplica cuando indicas una tabla específica.
            </p>
            {!defaultServer && <p className="mt-3 text-amber-800">Configura un servidor MCP para guardar el vínculo.</p>}
            <button type="submit" className={primary + ' mt-4'} disabled={saving || !defaultServer || !!busy[projectId]}>
              {saving ? 'Guardando...' : 'Guardar vínculo'}
            </button>
          </form>
        )}

        {bindings.length === 0 && <p>Aún no hay proyectos vinculados a una fuente MCP.</p>}
        {bindings.map(binding => {
          const id = binding.projectId;
          const disabled = !!busy[id] || (saving && projectId === id);
          const latest = runs.find(run => run.projectId === id);
          const ids = remoteFields.filter(([, , key]) => binding[key])
            .map(([, label, key]) => label + ': ' + binding[key]);
          return (
            <article key={id} className={card}>
              <div className="flex flex-wrap items-center justify-between gap-2">
                <h4 className="font-semibold">{binding.projectName}</h4>
                <button disabled={disabled} className="text-red-700 hover:underline disabled:opacity-50" onClick={() => runAction(id, 'delete')}>
                  {busy[id] === 'delete' ? 'Quitando...' : 'Quitar vínculo'}
                </button>
              </div>
              <p className="mt-1 text-slate-600">{binding.provider} · {binding.serverName}</p>
              <p>{ids.join(' · ') || 'Predeterminados del servidor'}</p>
              <div className="mt-4 flex flex-wrap items-center gap-2">
                {actions.map(([direction, label]) => (
                  <button key={direction} className={direction === 'both' ? primary : button} disabled={disabled} onClick={() => runAction(id, direction)}>
                    {label}
                  </button>
                ))}
                {busy[id] === 'sync' && <span role="status">Sincronizando...</span>}
              </div>
              {latest && <RunDetails run={latest} />}
            </article>
          );
        })}
      </section>

      <section className="space-y-3">
        <h3 className="text-lg font-semibold">Historial</h3>
        {runs.length === 0 ? <p>Sin corridas de sincronización todavía.</p> : (
          <ol className={card + ' divide-y divide-slate-200'}>
            {runs.slice(0, 8).map(run => (
              <li key={run.id} data-sync-run-status={run.status} className="py-2">
                <p className="font-medium">
                  {bindings.find(binding => binding.projectId === run.projectId)?.projectName
                    ?? activeProjects.find(project => project.id === run.projectId)?.name ?? run.projectId}
                  {' · '}{statusLabels[run.status]} · {directions[run.direction]} · <time>{run.startedAt}</time>
                </p>
                <p className="text-slate-600">
                  Leídas: {run.pulled} · Enviadas: {run.pushed} · Omitidas: {run.skipped} · Errores: {run.errorCount}
                </p>
              </li>
            ))}
          </ol>
        )}
      </section>
    </section>
  );
}
