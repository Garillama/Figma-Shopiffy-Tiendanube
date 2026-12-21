import { X } from 'lucide-react';

import type { ProjectDto } from '../../types/project';

interface DeleteProjectDialogProps {
  project: ProjectDto | null;
  onClose: () => void;
  onConfirm: (id: string) => Promise<void>;
}

export function DeleteProjectDialog({ project, onClose, onConfirm }: DeleteProjectDialogProps) {
  if (!project) return null;

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-slate-900/40 p-4"
      role="dialog"
      aria-modal="true"
      aria-labelledby="delete-project-title"
    >
      <div className="w-full max-w-md rounded-2xl border border-slate-200 bg-white shadow-xl">
        <div className="flex items-center justify-between border-b border-slate-200 px-6 py-4">
          <h2 id="delete-project-title" className="text-lg font-semibold text-slate-900">
            Eliminar proyecto
          </h2>
          <button
            type="button"
            onClick={onClose}
            aria-label="Cerrar"
            className="rounded-lg p-1.5 text-slate-500 hover:bg-slate-100"
          >
            <X className="h-5 w-5" />
          </button>
        </div>
        <div className="space-y-4 px-6 py-5 text-sm text-slate-700">
          <p>
            ¿Eliminar el proyecto <strong>{project.name}</strong> del editor?
          </p>
          <p className="text-slate-500">
            Solo se borra el registro local del proyecto; tu carpeta y archivos del tema no se tocan.
          </p>
          <div className="flex justify-end gap-2 border-t border-slate-100 pt-4">
            <button
              type="button"
              onClick={onClose}
              className="rounded-lg border border-slate-300 px-4 py-2 font-medium text-slate-700 hover:bg-slate-50"
            >
              Cancelar
            </button>
            <button
              type="button"
              onClick={() => void onConfirm(project.id)}
              className="rounded-lg bg-red-700 px-4 py-2 font-medium text-white hover:bg-red-800"
            >
              Sí, eliminar
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
