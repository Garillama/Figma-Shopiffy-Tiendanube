import { FolderOpen, LayoutTemplate, Pencil, PenTool, Store, Trash2 } from 'lucide-react';

import { PLATFORM_LABELS, type ProjectDto } from '../../types/project';

interface ProjectCardProps {
  project: ProjectDto;
  onOpenEditor: (project: ProjectDto) => void;
  onOpenDesign: (project: ProjectDto) => void;
  onOpenFolder: (project: ProjectDto) => void;
  onEdit: (project: ProjectDto) => void;
  onDelete: (project: ProjectDto) => void;
}

export function ProjectCard({
  project,
  onOpenEditor,
  onOpenDesign,
  onOpenFolder,
  onEdit,
  onDelete,
}: ProjectCardProps) {
  const isShopify = project.platform === 'shopify';

  return (
    <article className="flex flex-col justify-between gap-4 rounded-xl border border-slate-200 bg-white p-5 shadow-xs transition hover:border-slate-300">
      <div>
        <div className="flex items-start justify-between gap-3">
          <div className="flex min-w-0 items-center gap-2.5">
            <span
              className={`inline-flex h-9 w-9 shrink-0 items-center justify-center rounded-xl ${
                isShopify ? 'bg-emerald-50 text-emerald-700' : 'bg-blue-50 text-blue-700'
              }`}
            >
              <Store className="h-4 w-4" />
            </span>
            <div className="min-w-0">
              <h3 className="truncate text-base font-semibold text-slate-900">{project.name}</h3>
              <span
                className={`mt-0.5 inline-flex rounded-full px-2 py-0.5 text-[11px] font-semibold ${
                  isShopify
                    ? 'bg-emerald-50 text-emerald-700 ring-1 ring-emerald-200 ring-inset'
                    : 'bg-blue-50 text-blue-700 ring-1 ring-blue-200 ring-inset'
                }`}
              >
                {PLATFORM_LABELS[project.platform]}
              </span>
            </div>
          </div>
        </div>

        {project.description && (
          <p className="mt-3 line-clamp-2 text-sm text-slate-600">{project.description}</p>
        )}

        <div className="mt-3 break-all rounded-lg bg-slate-50 px-3 py-2 font-mono text-xs text-slate-700">
          {project.themePath}
        </div>
      </div>

      <div className="flex flex-wrap items-center justify-between gap-2 border-t border-slate-100 pt-3">
        <div className="flex items-center gap-1.5">
          <button
            type="button"
            onClick={() => onOpenEditor(project)}
            className="inline-flex items-center gap-1.5 rounded-lg bg-slate-900 px-3 py-1.5 text-xs font-medium text-white hover:bg-slate-800"
          >
            <LayoutTemplate className="h-3.5 w-3.5" />
            Abrir editor
          </button>
          <button
            type="button"
            onClick={() => onOpenDesign(project)}
            className="inline-flex items-center gap-1.5 rounded-lg border border-slate-300 px-3 py-1.5 text-xs font-medium text-slate-700 hover:bg-slate-50"
          >
            <PenTool className="h-3.5 w-3.5" />
            Diseñar
          </button>
        </div>
        <div className="flex items-center gap-1">
          <button
            type="button"
            onClick={() => onOpenFolder(project)}
            title="Abrir carpeta"
            className="inline-flex items-center gap-1 rounded-lg px-2.5 py-1.5 text-xs font-medium text-slate-600 hover:bg-slate-100"
          >
            <FolderOpen className="h-3.5 w-3.5" />
            Carpeta
          </button>
          <button
            type="button"
            onClick={() => onEdit(project)}
            title="Editar proyecto"
            className="inline-flex items-center gap-1 rounded-lg px-2.5 py-1.5 text-xs font-medium text-slate-600 hover:bg-slate-100"
          >
            <Pencil className="h-3.5 w-3.5" />
            Editar
          </button>
          <button
            type="button"
            onClick={() => onDelete(project)}
            title="Eliminar proyecto"
            className="inline-flex items-center gap-1 rounded-lg px-2.5 py-1.5 text-xs font-medium text-red-600 hover:bg-red-50"
          >
            <Trash2 className="h-3.5 w-3.5" />
            Eliminar
          </button>
        </div>
      </div>
    </article>
  );
}
