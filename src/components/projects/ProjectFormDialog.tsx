import { useEffect, useState, type FormEvent } from 'react';
import { FolderSearch, X } from 'lucide-react';

import { parseCommandError, pickThemeDirectory } from '../../lib/tauri';
import { PLATFORM_LABELS, type Platform, type ProjectDto } from '../../types/project';

interface ProjectFormDialogProps {
  open: boolean;
  editingProject: ProjectDto | null;
  onClose: () => void;
  onSubmit: (values: {
    name: string;
    description: string;
    platform: Platform;
    themePath: string;
  }) => Promise<void>;
}

const fieldClass =
  'mt-1.5 w-full rounded-lg border border-slate-300 dark:border-slate-700 bg-white dark:bg-slate-900 px-3 py-2 text-sm text-slate-900 dark:text-slate-100 focus:border-blue-500 focus:ring-2 focus:ring-blue-500/20 focus:outline-none';

export function ProjectFormDialog({
  open,
  editingProject,
  onClose,
  onSubmit,
}: ProjectFormDialogProps) {
  const [name, setName] = useState('');
  const [description, setDescription] = useState('');
  const [platform, setPlatform] = useState<Platform>('shopify');
  const [themePath, setThemePath] = useState('');
  const [submitting, setSubmitting] = useState(false);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);

  useEffect(() => {
    if (!open) return;
    if (editingProject) {
      setName(editingProject.name);
      setDescription(editingProject.description ?? '');
      setPlatform(editingProject.platform);
      setThemePath(editingProject.themePath);
    } else {
      setName('');
      setDescription('');
      setPlatform('shopify');
      setThemePath('');
    }
    setErrorMsg(null);
  }, [open, editingProject]);

  async function handlePickFolder() {
    try {
      const chosen = await pickThemeDirectory(themePath || undefined);
      if (chosen) setThemePath(chosen);
    } catch (err) {
      setErrorMsg(parseCommandError(err).message);
    }
  }

  async function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!name.trim()) {
      setErrorMsg('El nombre del proyecto es obligatorio.');
      return;
    }
    if (!themePath.trim()) {
      setErrorMsg('Debes seleccionar la carpeta local del tema.');
      return;
    }
    setSubmitting(true);
    setErrorMsg(null);
    try {
      await onSubmit({
        name: name.trim(),
        description: description.trim(),
        platform,
        themePath: themePath.trim(),
      });
      onClose();
    } catch (err) {
      setErrorMsg(parseCommandError(err).message);
    } finally {
      setSubmitting(false);
    }
  }

  if (!open) return null;

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-slate-900/40 dark:bg-black/60 p-4"
      role="dialog"
      aria-modal="true"
      aria-labelledby="project-form-title"
    >
      <div className="w-full max-w-lg rounded-2xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900 shadow-xl">
        <div className="flex items-center justify-between border-b border-slate-200 dark:border-slate-800 px-6 py-4">
          <h2 id="project-form-title" className="text-lg font-semibold text-slate-900 dark:text-slate-100">
            {editingProject ? 'Editar proyecto' : 'Nuevo proyecto'}
          </h2>
          <button
            type="button"
            onClick={onClose}
            aria-label="Cerrar"
            className="rounded-lg p-1.5 text-slate-500 dark:text-slate-400 hover:bg-slate-100 dark:hover:bg-slate-800"
          >
            <X className="h-5 w-5" />
          </button>
        </div>

        <form onSubmit={handleSubmit} className="space-y-4 px-6 py-5">
          {errorMsg && (
            <div role="alert" className="rounded-lg border border-red-200 dark:border-red-900 bg-red-50 dark:bg-red-950/40 px-3.5 py-2.5 text-sm text-red-700 dark:text-red-300">
              {errorMsg}
            </div>
          )}

          <div>
            <label htmlFor="project-name" className="block text-sm font-medium text-slate-700 dark:text-slate-300">
              Nombre del proyecto <span className="text-red-500">*</span>
            </label>
            <input
              id="project-name"
              type="text"
              maxLength={100}
              value={name}
              onChange={(event) => setName(event.target.value)}
              placeholder="Ej. Dawn local"
              className={fieldClass}
            />
          </div>

          <div>
            <label htmlFor="project-platform" className="block text-sm font-medium text-slate-700 dark:text-slate-300">
              Plataforma
            </label>
            <select
              id="project-platform"
              value={platform}
              onChange={(event) => setPlatform(event.target.value as Platform)}
              className={fieldClass}
            >
              {(['shopify', 'tiendanube'] as const).map((value) => (
                <option key={value} value={value}>
                  {PLATFORM_LABELS[value]}
                  {value === 'tiendanube' ? ' (adaptador en fase posterior)' : ''}
                </option>
              ))}
            </select>
          </div>

          <div>
            <label htmlFor="project-description" className="block text-sm font-medium text-slate-700 dark:text-slate-300">
              Descripción
            </label>
            <textarea
              id="project-description"
              rows={2}
              maxLength={500}
              value={description}
              onChange={(event) => setDescription(event.target.value)}
              placeholder="Tema base, tienda de pruebas..."
              className={fieldClass}
            />
          </div>

          <div>
            <span className="block text-sm font-medium text-slate-700 dark:text-slate-300">
              Carpeta local del tema <span className="text-red-500">*</span>
            </span>
            <div className="mt-1.5 flex items-center gap-2">
              <div className="min-w-0 flex-1 truncate rounded-lg border border-slate-300 dark:border-slate-700 bg-slate-50 dark:bg-slate-950 px-3 py-2 font-mono text-xs text-slate-700 dark:text-slate-300">
                {themePath || 'Ninguna carpeta seleccionada'}
              </div>
              <button
                type="button"
                onClick={handlePickFolder}
                className="inline-flex shrink-0 items-center gap-1.5 rounded-lg border border-slate-300 dark:border-slate-700 bg-white dark:bg-slate-900 px-3 py-2 text-sm font-medium text-slate-700 dark:text-slate-300 hover:bg-slate-50 dark:hover:bg-slate-800"
              >
                <FolderSearch className="h-4 w-4" />
                Seleccionar carpeta
              </button>
            </div>
          </div>

          <div className="flex justify-end gap-2 border-t border-slate-100 dark:border-slate-800 pt-4">
            <button
              type="button"
              onClick={onClose}
              disabled={submitting}
              className="rounded-lg border border-slate-300 dark:border-slate-700 px-4 py-2 text-sm font-medium text-slate-700 dark:text-slate-300 hover:bg-slate-50 dark:hover:bg-slate-800"
            >
              Cancelar
            </button>
            <button
              type="submit"
              disabled={submitting}
              className="rounded-lg bg-blue-600 px-4 py-2 text-sm font-medium text-white hover:bg-blue-700 dark:hover:bg-blue-600 disabled:opacity-50"
            >
              {submitting ? 'Guardando...' : editingProject ? 'Guardar cambios' : 'Crear proyecto'}
            </button>
          </div>
        </form>
      </div>
    </div>
  );
}
