import { useState } from 'react';
import { FolderPlus, Plus, Search } from 'lucide-react';

import { PLATFORM_LABELS, type Platform, type ProjectDto } from '../../types/project';
import { DeleteProjectDialog } from './DeleteProjectDialog';
import { ProjectCard } from './ProjectCard';
import { ProjectFormDialog } from './ProjectFormDialog';

interface ProjectListProps {
  projects: ProjectDto[];
  loading: boolean;
  errorBanner: string | null;
  platformFilter: Platform | '';
  searchQuery: string;
  onDismissError: () => void;
  onPlatformFilterChange: (next: Platform | '') => void;
  onSearchQueryChange: (next: string) => void;
  onCreateProject: (input: {
    name: string;
    description: string;
    platform: Platform;
    themePath: string;
  }) => Promise<void>;
  onUpdateProject: (id: string, input: {
    name: string;
    description: string;
    platform: Platform;
    themePath: string;
  }) => Promise<void>;
  onDeleteProject: (id: string) => Promise<void>;
  onOpenFolder: (id: string) => Promise<void>;
  onOpenEditor: (project: ProjectDto) => void;
  onOpenDesign: (project: ProjectDto) => void;
  onOpenAgents: (project: ProjectDto) => void;
}

export function ProjectList({
  projects,
  loading,
  errorBanner,
  platformFilter,
  searchQuery,
  onDismissError,
  onPlatformFilterChange,
  onSearchQueryChange,
  onCreateProject,
  onUpdateProject,
  onDeleteProject,
  onOpenFolder,
  onOpenEditor,
  onOpenDesign,
  onOpenAgents,
}: ProjectListProps) {
  const [formOpen, setFormOpen] = useState(false);
  const [editingProject, setEditingProject] = useState<ProjectDto | null>(null);
  const [deletingProject, setDeletingProject] = useState<ProjectDto | null>(null);

  function openCreate() {
    setEditingProject(null);
    setFormOpen(true);
  }

  function openEdit(project: ProjectDto) {
    setEditingProject(project);
    setFormOpen(true);
  }

  return (
    <div className="mx-auto w-full max-w-6xl px-6 py-6">
      <header className="flex flex-wrap items-center justify-between gap-4">
        <div>
          <h2 className="text-2xl font-bold tracking-tight text-slate-900 dark:text-slate-100">Proyectos</h2>
          <p className="mt-1 text-sm text-slate-600 dark:text-slate-400">
            Organiza tus temas locales de Shopify y prepáralos para editarlos visualmente.
          </p>
        </div>
        <button
          type="button"
          onClick={openCreate}
          className="inline-flex items-center gap-1.5 rounded-lg bg-blue-600 px-4 py-2 text-sm font-medium text-white hover:bg-blue-700 dark:hover:bg-blue-600"
        >
          <Plus className="h-4 w-4" />
          Nuevo proyecto
        </button>
      </header>

      {errorBanner && (
        <div role="alert" className="mt-4 flex items-center justify-between gap-3 rounded-xl border border-red-200 dark:border-red-900 bg-red-50 dark:bg-red-950/40 px-4 py-3 text-sm text-red-800 dark:text-red-200">
          <span>{errorBanner}</span>
          <button type="button" onClick={onDismissError} className="rounded px-2 py-1 text-xs font-medium hover:bg-red-100 dark:hover:bg-red-950/60">
            Cerrar
          </button>
        </div>
      )}

      <div className="mt-6 flex flex-wrap items-center justify-between gap-3">
        <div className="inline-flex rounded-lg border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900 p-1">
          {([
            ['', 'Todos'],
            ['shopify', PLATFORM_LABELS.shopify],
            ['tiendanube', PLATFORM_LABELS.tiendanube],
          ] as const).map(([value, label]) => (
            <button
              key={label}
              type="button"
              onClick={() => onPlatformFilterChange(value)}
              className={`rounded-md px-3 py-1.5 text-xs font-medium transition ${
                platformFilter === value
                  ? 'bg-slate-900 dark:bg-slate-700 text-white'
                  : 'text-slate-600 dark:text-slate-400 hover:text-slate-900 dark:hover:text-slate-100'
              }`}
            >
              {label}
            </button>
          ))}
        </div>

        <div className="relative w-full max-w-xs">
          <Search className="pointer-events-none absolute top-1/2 left-3 h-4 w-4 -translate-y-1/2 text-slate-400 dark:text-slate-500" />
          <input
            type="search"
            value={searchQuery}
            onChange={(event) => onSearchQueryChange(event.target.value)}
            placeholder="Buscar por nombre o ruta..."
            className="w-full rounded-lg border border-slate-300 dark:border-slate-700 bg-white dark:bg-slate-900 py-2 pr-3 pl-9 text-sm text-slate-900 dark:text-slate-100 focus:border-blue-500 focus:ring-2 focus:ring-blue-500/20 focus:outline-none"
          />
        </div>
      </div>

      {loading ? (
        <div className="mt-10 text-center text-sm text-slate-500 dark:text-slate-400">Cargando proyectos locales...</div>
      ) : projects.length === 0 ? (
        <div className="mt-10 flex flex-col items-center justify-center rounded-2xl border border-dashed border-slate-300 dark:border-slate-700 bg-white dark:bg-slate-900 px-6 py-14 text-center">
          <div className="mb-3 flex h-12 w-12 items-center justify-center rounded-xl bg-blue-50 dark:bg-blue-950/40 text-blue-600 dark:text-blue-400">
            <FolderPlus className="h-6 w-6" />
          </div>
          <h3 className="text-base font-semibold text-slate-900 dark:text-slate-100">Aún no hay proyectos de tema</h3>
          <p className="mt-1 max-w-md text-sm text-slate-500 dark:text-slate-400">
            Crea tu primer proyecto de Shopify seleccionando la carpeta local de tu tema.
          </p>
          <button
            type="button"
            onClick={openCreate}
            className="mt-5 inline-flex items-center gap-1.5 rounded-lg bg-blue-600 px-4 py-2 text-sm font-medium text-white hover:bg-blue-700 dark:hover:bg-blue-600"
          >
            <Plus className="h-4 w-4" />
            Crear primer proyecto
          </button>
        </div>
      ) : (
        <div className="mt-6 grid grid-cols-1 gap-4 lg:grid-cols-2">
          {projects.map((project) => (
            <ProjectCard
              key={project.id}
              project={project}
              onOpenEditor={onOpenEditor}
              onOpenDesign={onOpenDesign}
              onOpenAgents={onOpenAgents}
              onOpenFolder={(item) => void onOpenFolder(item.id)}
              onEdit={openEdit}
              onDelete={setDeletingProject}
            />
          ))}
        </div>
      )}

      <ProjectFormDialog
        open={formOpen}
        editingProject={editingProject}
        onClose={() => setFormOpen(false)}
        onSubmit={async (values) => {
          if (editingProject) {
            await onUpdateProject(editingProject.id, values);
          } else {
            await onCreateProject(values);
          }
        }}
      />
      <DeleteProjectDialog
        project={deletingProject}
        onClose={() => setDeletingProject(null)}
        onConfirm={async (id) => {
          await onDeleteProject(id);
          setDeletingProject(null);
        }}
      />
    </div>
  );
}
