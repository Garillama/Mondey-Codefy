import { useCallback, useEffect, useState } from 'react';

import { CalendarWorkspace } from './components/calendar/CalendarWorkspace';
import { AppShell, type ActiveSection } from './components/layout/AppShell';
import { ProjectList, type StatusFilter } from './components/projects/ProjectList';
import { SyncWorkspace } from './components/sync/SyncWorkspace';
import {
  createProject,
  deleteProject,
  listProjects,
  openProjectFolder,
  parseCommandError,
  relocateProjectFolder,
  revalidateProjects,
  setProjectStatus,
  updateProject,
} from './lib/tauri';
import type { ProjectDto } from './types/project';

export function App() {
  const [section, setSection] = useState<ActiveSection>('calendar');
  const [projects, setProjects] = useState<ProjectDto[]>([]);
  const [activeProjects, setActiveProjects] = useState<ProjectDto[]>([]);
  const [unscheduledCount, setUnscheduledCount] = useState(0);
  const [allActiveCount, setAllActiveCount] = useState(0);
  const [degradedCount, setDegradedCount] = useState(0);
  const [statusFilter, setStatusFilter] = useState<StatusFilter>('active');
  const [searchQuery, setSearchQuery] = useState('');
  const [loading, setLoading] = useState(true);
  const [revalidating, setRevalidating] = useState(false);
  const [errorBanner, setErrorBanner] = useState<string | null>(null);

  const refreshCounts = useCallback(async () => {
    try {
      const actives = await listProjects({ status: 'active' });
      setActiveProjects(actives);
      setAllActiveCount(actives.length);
      setDegradedCount(
        actives.filter((p) => p.folderHealth !== 'available').length
      );
    } catch {
      // Mantiene contadores previos si falla una consulta secundaria.
    }
  }, []);

  const loadProjects = useCallback(
    async (status: StatusFilter, query: string) => {
      setLoading(true);
      try {
        const items = await listProjects({
          status,
          query: query.trim() || undefined,
        });
        setProjects(items);
        await refreshCounts();
      } catch (err) {
        setErrorBanner(parseCommandError(err).message);
      } finally {
        setLoading(false);
      }
    },
    [refreshCounts]
  );

  useEffect(() => {
    void loadProjects(statusFilter, searchQuery);
  }, [loadProjects, statusFilter, searchQuery]);

  async function handleRevalidate() {
    setRevalidating(true);
    setErrorBanner(null);
    try {
      await revalidateProjects();
      await loadProjects(statusFilter, searchQuery);
    } catch (err) {
      setErrorBanner(parseCommandError(err).message);
    } finally {
      setRevalidating(false);
    }
  }

  async function handleCreate(input: {
    name: string;
    description: string;
    color: string;
    folderPath: string;
  }) {
    await createProject({
      name: input.name,
      description: input.description || null,
      color: input.color,
      folderPath: input.folderPath,
    });
    await loadProjects(statusFilter, searchQuery);
  }

  async function handleUpdate(
    id: string,
    input: {
      name: string;
      description: string;
      color: string;
      folderPath: string;
    }
  ) {
    await updateProject({
      id,
      name: input.name,
      description: input.description || null,
      color: input.color,
      folderPath: input.folderPath,
    });
    await loadProjects(statusFilter, searchQuery);
  }

  async function handleRelocate(id: string, newPath: string) {
    setErrorBanner(null);
    try {
      await relocateProjectFolder(id, newPath);
      await loadProjects(statusFilter, searchQuery);
    } catch (err) {
      setErrorBanner(parseCommandError(err).message);
    }
  }

  async function handleToggleArchive(project: ProjectDto) {
    setErrorBanner(null);
    try {
      const nextStatus = project.status === 'active' ? 'archived' : 'active';
      await setProjectStatus(project.id, nextStatus);
      await loadProjects(statusFilter, searchQuery);
    } catch (err) {
      setErrorBanner(parseCommandError(err).message);
    }
  }

  async function handleDelete(id: string) {
    setErrorBanner(null);
    try {
      await deleteProject(id);
      await loadProjects(statusFilter, searchQuery);
    } catch (err) {
      setErrorBanner(parseCommandError(err).message);
    }
  }

  async function handleOpenFolder(id: string) {
    setErrorBanner(null);
    try {
      await openProjectFolder(id);
    } catch (err) {
      setErrorBanner(parseCommandError(err).message);
      await loadProjects(statusFilter, searchQuery);
    }
  }

  return (
    <AppShell
      activeSection={section}
      onSelectSection={setSection}
      activeProjectsCount={allActiveCount}
      degradedProjectsCount={degradedCount}
      unscheduledTasksCount={unscheduledCount}
    >
      {section === 'projects' ? (
        <ProjectList
          projects={projects}
          loading={loading}
          revalidating={revalidating}
          statusFilter={statusFilter}
          searchQuery={searchQuery}
          errorBanner={errorBanner}
          onDismissError={() => setErrorBanner(null)}
          onStatusFilterChange={setStatusFilter}
          onSearchQueryChange={setSearchQuery}
          onRevalidate={() => void handleRevalidate()}
          onCreateProject={handleCreate}
          onUpdateProject={handleUpdate}
          onRelocateProject={handleRelocate}
          onToggleArchive={handleToggleArchive}
          onDeleteProject={handleDelete}
          onOpenFolder={handleOpenFolder}
        />
      ) : section === 'sync' ? (
        <SyncWorkspace
          activeProjects={activeProjects}
          onOpenProjects={() => setSection('projects')}
        />
      ) : (
        <CalendarWorkspace
          activeProjects={activeProjects}
          onOpenProjects={() => setSection('projects')}
          onUnscheduledCountChange={setUnscheduledCount}
        />
      )}
    </AppShell>
  );
}

export default App;
