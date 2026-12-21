import { useEffect, useState, type JSX } from 'react';
import { Palette, RefreshCw, Save, X } from 'lucide-react';

import {
  getProjectDesignContext,
  refreshProjectDesignContext,
  updateProjectDesignContextNotes,
} from '../../lib/design-context-ipc';
import { parseCommandError } from '../../lib/tauri';
import type { DesignContextDto, DesignContextTokenDto } from '../../types/design-context';
import type { ProjectDto } from '../../types/project';

interface DesignContextPanelProps {
  project: ProjectDto;
  onClose: () => void;
}

function TokenGroup({ title, tokens }: { title: string; tokens: DesignContextTokenDto[] }): JSX.Element {
  return (
    <section className="space-y-2">
      <h3 className="text-xs font-semibold uppercase tracking-wide text-slate-500 dark:text-slate-400">{title}</h3>
      {tokens.length === 0 ? (
        <p className="text-xs text-slate-500 dark:text-slate-400">Sin tokens detectados.</p>
      ) : (
        <ul className="grid gap-1.5 sm:grid-cols-2">
          {tokens.map((token) => (
            <li key={`${title}-${token.name}-${token.value}`} className="flex items-center gap-2 rounded-lg border border-slate-200 bg-white px-2.5 py-2 text-xs dark:border-slate-800 dark:bg-slate-900">
              {title === 'Colores globales' && token.value.startsWith('#') && (
                <span className="h-5 w-5 shrink-0 rounded border border-slate-200 dark:border-slate-700" style={{ backgroundColor: token.value }} />
              )}
              <span className="min-w-0 flex-1">
                <span className="block truncate font-medium text-slate-800 dark:text-slate-100">{token.name}</span>
                <span className="block truncate font-mono text-[10px] text-slate-500 dark:text-slate-400">{token.value}</span>
              </span>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}

export function DesignContextPanel({ project, onClose }: DesignContextPanelProps): JSX.Element {
  const [context, setContext] = useState<DesignContextDto | null>(null);
  const [notes, setNotes] = useState('');
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);
  const [refreshing, setRefreshing] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    setLoading(true);
    setError(null);
    getProjectDesignContext(project.id)
      .then((result) => {
        if (cancelled) return;
        setContext(result);
        setNotes(result.notes ?? '');
      })
      .catch((cause) => {
        if (!cancelled) setError(parseCommandError(cause).message);
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [project.id]);

  async function handleSaveNotes() {
    setSaving(true);
    setError(null);
    setNotice(null);
    try {
      const updated = await updateProjectDesignContextNotes({
        projectId: project.id,
        notes: notes.trim() || null,
      });
      setContext(updated);
      setNotes(updated.notes ?? '');
      setNotice('Notas del proyecto guardadas.');
    } catch (cause) {
      setError(parseCommandError(cause).message);
    } finally {
      setSaving(false);
    }
  }

  async function handleRefresh() {
    setRefreshing(true);
    setError(null);
    setNotice(null);
    try {
      const updated = await refreshProjectDesignContext(project.id);
      setContext(updated);
      setNotes(updated.notes ?? '');
      setNotice('Contexto actualizado desde el tema.');
    } catch (cause) {
      setError(parseCommandError(cause).message);
    } finally {
      setRefreshing(false);
    }
  }

  return (
    <div className="fixed inset-0 z-50 flex justify-end bg-slate-900/30 dark:bg-black/60">
      <aside
        role="dialog"
        aria-modal="true"
        aria-label="Contexto de diseño del proyecto"
        className="flex h-full w-full max-w-2xl flex-col overflow-hidden bg-white shadow-2xl dark:bg-slate-950"
      >
        <header className="flex items-start justify-between gap-3 border-b border-slate-200 px-5 py-4 dark:border-slate-800">
          <div>
            <h2 className="flex items-center gap-2 text-base font-semibold text-slate-900 dark:text-slate-100">
              <Palette className="h-4 w-4 text-blue-600 dark:text-blue-400" />
              Contexto de diseño · {project.name}
            </h2>
            <p className="mt-0.5 text-xs text-slate-500 dark:text-slate-400">
              Exclusivo de este proyecto. Se extrae de su tema y lo reciben los agentes IA al diseñar.
            </p>
          </div>
          <button
            type="button"
            onClick={onClose}
            aria-label="Cerrar contexto"
            className="rounded-lg p-1.5 text-slate-500 hover:bg-slate-100 dark:text-slate-400 dark:hover:bg-slate-800"
          >
            <X className="h-5 w-5" />
          </button>
        </header>

        <div className="min-h-0 flex-1 space-y-5 overflow-y-auto p-5 text-xs">
          {error && (
            <p role="alert" className="rounded-lg border border-red-200 bg-red-50 p-3 text-red-700 dark:border-red-900 dark:bg-red-950/40 dark:text-red-300">
              {error}
            </p>
          )}
          {notice && (
            <p role="status" className="rounded-lg border border-emerald-200 bg-emerald-50 p-3 text-emerald-700 dark:border-emerald-900 dark:bg-emerald-950/40 dark:text-emerald-300">
              {notice}
            </p>
          )}

          {loading ? (
            <p role="status" className="text-sm text-slate-500 dark:text-slate-400">Cargando contexto del proyecto...</p>
          ) : context ? (
            <>
              <div className="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-slate-200 bg-slate-50 px-3 py-2.5 dark:border-slate-800 dark:bg-slate-900">
                <div>
                  <p className="font-medium text-slate-800 dark:text-slate-100">{context.source}</p>
                  {context.updatedAt && (
                    <p className="text-[11px] text-slate-500 dark:text-slate-400">
                      Actualizado: {new Date(context.updatedAt).toLocaleString('es-MX')}
                    </p>
                  )}
                </div>
                <button
                  type="button"
                  disabled={refreshing}
                  onClick={() => void handleRefresh()}
                  className="inline-flex items-center gap-1.5 rounded-lg border border-slate-300 px-3 py-1.5 font-medium text-slate-700 hover:bg-slate-100 disabled:opacity-50 dark:border-slate-700 dark:text-slate-200 dark:hover:bg-slate-800"
                >
                  <RefreshCw className={`h-3.5 w-3.5 ${refreshing ? 'animate-spin' : ''}`} />
                  {refreshing ? 'Extrayendo...' : 'Re-extraer del tema'}
                </button>
              </div>

              <TokenGroup title="Colores globales" tokens={context.colors} />
              <TokenGroup title="Tipografía" tokens={context.typography} />
              <TokenGroup title="Bordes y radios" tokens={context.borders} />
              <TokenGroup title="Espaciados" tokens={context.spacing} />
              <TokenGroup title="Sombras" tokens={context.shadows} />
              <TokenGroup title="Otros (layout/componentes)" tokens={context.other} />

              <section className="space-y-2 rounded-xl border border-slate-200 p-4 dark:border-slate-800">
                <label className="block text-xs font-semibold text-slate-800 dark:text-slate-100">
                  Notas de diseño de este proyecto
                  <textarea
                    aria-label="Notas de diseño del proyecto"
                    rows={4}
                    value={notes}
                    onChange={(event) => setNotes(event.target.value)}
                    placeholder="Ej. Mantener mucho aire, usar fotografía cálida, evitar gradientes, botones con radio 8px..."
                    className="mt-2 w-full rounded-lg border border-slate-300 bg-white px-3 py-2 text-xs font-normal text-slate-900 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-100"
                  />
                </label>
                <button
                  type="button"
                  disabled={saving}
                  onClick={() => void handleSaveNotes()}
                  className="inline-flex items-center gap-1.5 rounded-lg bg-blue-600 px-3 py-2 font-medium text-white hover:bg-blue-700 disabled:opacity-50"
                >
                  <Save className="h-3.5 w-3.5" />
                  {saving ? 'Guardando...' : 'Guardar notas del proyecto'}
                </button>
              </section>
            </>
          ) : null}
        </div>
      </aside>
    </div>
  );
}
