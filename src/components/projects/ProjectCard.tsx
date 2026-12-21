import { FolderOpen, LayoutTemplate, Pencil, PenTool, SquareTerminal, Store, Trash2 } from 'lucide-react';

import { PLATFORM_LABELS, type ProjectDto } from '../../types/project';

interface ProjectCardProps {
  project: ProjectDto;
  onOpenEditor: (project: ProjectDto) => void;
  onOpenDesign: (project: ProjectDto) => void;
  onOpenAgents: (project: ProjectDto) => void;
  onOpenFolder: (project: ProjectDto) => void;
  onEdit: (project: ProjectDto) => void;
  onDelete: (project: ProjectDto) => void;
}

export function ProjectCard({
  project,
  onOpenEditor,
  onOpenDesign,
  onOpenAgents,
  onOpenFolder,
  onEdit,
  onDelete,
}: ProjectCardProps) {
  const isShopify = project.platform === 'shopify';

  return (
    <article className="flex flex-col justify-between gap-4 rounded-xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900 p-5 shadow-xs transition hover:border-slate-300 dark:hover:border-slate-600">
      <div>
        <div className="flex items-start justify-between gap-3">
          <div className="flex min-w-0 items-center gap-2.5">
            <span
              className={`inline-flex h-9 w-9 shrink-0 items-center justify-center rounded-xl ${
                isShopify ? 'bg-emerald-50 dark:bg-emerald-950/40 text-emerald-700 dark:text-emerald-300' : 'bg-blue-50 dark:bg-blue-950/40 text-blue-700 dark:text-blue-300'
              }`}
            >
              <Store className="h-4 w-4" />
            </span>
            <div className="min-w-0">
              <h3 className="truncate text-base font-semibold text-slate-900 dark:text-slate-100">{project.name}</h3>
              <span
                className={`mt-0.5 inline-flex rounded-full px-2 py-0.5 text-[11px] font-semibold ${
                  isShopify
                    ? 'bg-emerald-50 dark:bg-emerald-950/40 text-emerald-700 dark:text-emerald-300 ring-1 ring-emerald-200 dark:ring-emerald-800 ring-inset'
                    : 'bg-blue-50 dark:bg-blue-950/40 text-blue-700 dark:text-blue-300 ring-1 ring-blue-200 dark:ring-blue-900 ring-inset'
                }`}
              >
                {PLATFORM_LABELS[project.platform]}
              </span>
            </div>
          </div>
        </div>

        {project.description && (
          <p className="mt-3 line-clamp-2 text-sm text-slate-600 dark:text-slate-400">{project.description}</p>
        )}

        <div className="mt-3 break-all rounded-lg bg-slate-50 dark:bg-slate-950 px-3 py-2 font-mono text-xs text-slate-700 dark:text-slate-300">
          {project.themePath}
        </div>
      </div>

      <div className="flex flex-wrap items-center justify-between gap-2 border-t border-slate-100 dark:border-slate-800 pt-3">
        <div className="flex items-center gap-1.5">
          <button
            type="button"
            onClick={() => onOpenEditor(project)}
            className="inline-flex items-center gap-1.5 rounded-lg bg-slate-900 dark:bg-slate-700 px-3 py-1.5 text-xs font-medium text-white hover:bg-slate-800 dark:hover:bg-slate-600"
          >
            <LayoutTemplate className="h-3.5 w-3.5" />
            Abrir editor
          </button>
          <button
            type="button"
            onClick={() => onOpenDesign(project)}
            className="inline-flex items-center gap-1.5 rounded-lg border border-slate-300 dark:border-slate-700 px-3 py-1.5 text-xs font-medium text-slate-700 dark:text-slate-300 hover:bg-slate-50 dark:hover:bg-slate-800"
          >
            <PenTool className="h-3.5 w-3.5" />
            Diseñar
          </button>
          <button
            type="button"
            onClick={() => onOpenAgents(project)}
            className="inline-flex items-center gap-1.5 rounded-lg border border-slate-300 dark:border-slate-700 px-3 py-1.5 text-xs font-medium text-slate-700 dark:text-slate-300 hover:bg-slate-50 dark:hover:bg-slate-800"
          >
            <SquareTerminal className="h-3.5 w-3.5" />
            Terminal IA
          </button>
        </div>
        <div className="flex items-center gap-1">
          <button
            type="button"
            onClick={() => onOpenFolder(project)}
            title="Abrir carpeta"
            className="inline-flex items-center gap-1 rounded-lg px-2.5 py-1.5 text-xs font-medium text-slate-600 dark:text-slate-400 hover:bg-slate-100 dark:hover:bg-slate-800"
          >
            <FolderOpen className="h-3.5 w-3.5" />
            Carpeta
          </button>
          <button
            type="button"
            onClick={() => onEdit(project)}
            title="Editar proyecto"
            className="inline-flex items-center gap-1 rounded-lg px-2.5 py-1.5 text-xs font-medium text-slate-600 dark:text-slate-400 hover:bg-slate-100 dark:hover:bg-slate-800"
          >
            <Pencil className="h-3.5 w-3.5" />
            Editar
          </button>
          <button
            type="button"
            onClick={() => onDelete(project)}
            title="Eliminar proyecto"
            className="inline-flex items-center gap-1 rounded-lg px-2.5 py-1.5 text-xs font-medium text-red-600 dark:text-red-400 hover:bg-red-50 dark:hover:bg-red-950/40"
          >
            <Trash2 className="h-3.5 w-3.5" />
            Eliminar
          </button>
        </div>
      </div>
    </article>
  );
}
