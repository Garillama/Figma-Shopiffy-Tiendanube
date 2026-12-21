import { useEffect, useState, type FormEvent, type JSX } from 'react';
import { Sparkles, X } from 'lucide-react';

import {
  listDesignAgentRuns,
  listDesignAgents,
  runDesignOrchestration,
} from '../../lib/design-agents-ipc';
import { parseCommandError } from '../../lib/tauri';
import type { DesignAgentDto, DesignAgentRunDto } from '../../types/design-agents';
import type { DesignDocument } from '../../types/design';
import type { ProjectDto } from '../../types/project';

interface DesignAgentsPanelProps {
  project: ProjectDto;
  currentDocument: DesignDocument | null;
  onApplyDocument: (document: DesignDocument) => void | Promise<void>;
  onClose: () => void;
}

function agentLabel(agents: DesignAgentDto[], id: string): string {
  return agents.find((agent) => agent.id === id)?.name ?? id;
}

export function DesignAgentsPanel({
  project,
  currentDocument,
  onApplyDocument,
  onClose,
}: DesignAgentsPanelProps): JSX.Element {
  const [agents, setAgents] = useState<DesignAgentDto[]>([]);
  const [runs, setRuns] = useState<DesignAgentRunDto[]>([]);
  const [selectedRun, setSelectedRun] = useState<DesignAgentRunDto | null>(null);
  const [brief, setBrief] = useState('');
  const [coordinator, setCoordinator] = useState('claude');
  const [specialists, setSpecialists] = useState<string[]>([]);
  const [parallelSpecialists, setParallelSpecialists] = useState(false);
  const [loading, setLoading] = useState(true);
  const [running, setRunning] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [appliedNotice, setAppliedNotice] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    setLoading(true);
    Promise.all([listDesignAgents(), listDesignAgentRuns(project.id)])
      .then(([agentList, runList]) => {
        if (cancelled) return;
        setAgents(agentList);
        setRuns(runList);
        setSelectedRun(runList[0] ?? null);
        const available = agentList.filter((agent) => agent.available);
        const nextCoordinator = available.find((agent) => agent.id === 'claude')?.id
          ?? available[0]?.id
          ?? agentList[0]?.id
          ?? 'claude';
        setCoordinator(nextCoordinator);
        // Por defecto solo Planner + síntesis: más rápido y con menos RAM.
        // Los especialistas quedan disponibles para activarlos manualmente.
        setSpecialists([]);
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

  function changeCoordinator(next: string) {
    setCoordinator(next);
    setSpecialists((current) => current.filter((id) => id !== next));
  }

  function toggleSpecialist(id: string) {
    setSpecialists((current) =>
      current.includes(id) ? current.filter((item) => item !== id) : [...current, id]
    );
  }

  async function handleRun(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!brief.trim()) {
      setError('Escribe un brief para el equipo de diseño.');
      return;
    }
    setRunning(true);
    setError(null);
    setAppliedNotice(null);
    try {
      const result = await runDesignOrchestration({
        projectId: project.id,
        brief: brief.trim(),
        coordinator,
        specialists,
        parallelSpecialists,
      });
      setSelectedRun(result);
      setRuns((current) => [result, ...current.filter((item) => item.id !== result.id)]);
      if (result.document) {
        await onApplyDocument(result.document);
        setAppliedNotice('Propuesta aplicada al lienzo y guardada. Cierra este panel o pulsa “Ver lienzo” para revisarla.');
      } else {
        setError('El equipo no devolvió un documento aplicable al lienzo. Revisa la propuesta o vuelve a intentarlo.');
      }
    } catch (cause) {
      setError(parseCommandError(cause).message);
    } finally {
      setRunning(false);
    }
  }

  async function applyDocument() {
    if (!selectedRun?.document) return;
    setError(null);
    try {
      await onApplyDocument(selectedRun.document);
      setAppliedNotice('Propuesta aplicada y guardada en el lienzo.');
    } catch (cause) {
      setError(parseCommandError(cause).message);
    }
  }

  return (
    <div className="fixed inset-0 z-50 flex justify-end bg-slate-900/30 dark:bg-black/60">
      <aside
        role="dialog"
        aria-modal="true"
        aria-label="Orquestación de diseño IA"
        className="flex h-full w-full max-w-3xl flex-col overflow-hidden bg-white dark:bg-slate-900 shadow-2xl"
      >
        <header className="flex items-start justify-between gap-3 border-b border-slate-200 dark:border-slate-800 px-5 py-4">
          <div>
            <h2 className="flex items-center gap-2 text-base font-semibold text-slate-900 dark:text-slate-100">
              <Sparkles className="h-4 w-4 text-blue-600 dark:text-blue-400" />
              Orquestación de diseño IA
            </h2>
            <p className="mt-0.5 text-xs text-slate-500 dark:text-slate-400">
              Agentes como procesos locales independientes dentro de Theme Studio (no dentro de Orca). Planner → especialistas → síntesis, con el contexto exclusivo del proyecto y del lienzo.
            </p>
          </div>
          <button
            type="button"
            onClick={onClose}
            aria-label="Cerrar agentes"
            className="rounded-lg p-1.5 text-slate-500 dark:text-slate-400 hover:bg-slate-100 dark:hover:bg-slate-800"
          >
            <X className="h-5 w-5" />
          </button>
        </header>

        <div className="min-h-0 flex-1 overflow-y-auto p-5">
          {error && (
            <p role="alert" className="mb-4 rounded-lg border border-red-200 dark:border-red-900 bg-red-50 dark:bg-red-950/40 p-3 text-xs text-red-700 dark:text-red-300">
              {error}
            </p>
          )}

          {loading ? (
            <p role="status" className="text-sm text-slate-500 dark:text-slate-400">Detectando agentes disponibles...</p>
          ) : (
            <div className="space-y-5">
              <section className="rounded-xl border border-slate-200 dark:border-slate-800 p-4">
                <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
                  <h3 className="text-sm font-semibold text-slate-900 dark:text-slate-100">Equipo de diseño</h3>
                  <span className="text-[11px] text-slate-500 dark:text-slate-400">
                    Contexto actual: {currentDocument?.frames.length ?? 0} frames · {currentDocument?.nodes.length ?? 0} capas
                  </span>
                </div>
                <div className="grid gap-2 sm:grid-cols-2">
                  {agents.map((agent) => (
                    <div
                      key={agent.id}
                      className={`rounded-lg border p-3 text-xs ${
                        agent.available ? 'border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900' : 'border-slate-200 dark:border-slate-800 bg-slate-50 dark:bg-slate-950 opacity-60'
                      }`}
                    >
                      <div className="flex items-center justify-between gap-2">
                        <span className="font-semibold text-slate-900 dark:text-slate-100">{agent.name}</span>
                        <span
                          className={`rounded-full px-2 py-0.5 text-[10px] font-medium ${
                            agent.available ? 'bg-emerald-50 dark:bg-emerald-950/40 text-emerald-700 dark:text-emerald-300' : 'bg-slate-200 dark:bg-slate-700 text-slate-600 dark:text-slate-400'
                          }`}
                        >
                          {agent.available ? 'Disponible' : 'No instalado'}
                        </span>
                      </div>
                      <p className="mt-1 text-slate-500 dark:text-slate-400">{agent.description}</p>
                      {agent.model && <p className="mt-1 font-mono text-[10px] text-slate-500 dark:text-slate-400">{agent.model}</p>}
                    </div>
                  ))}
                </div>
                <div className="mt-4 grid gap-3 sm:grid-cols-2">
                  <label className="block text-xs font-medium text-slate-700 dark:text-slate-300">
                    Agente coordinador (Planner)
                    <select
                      aria-label="Agente coordinador"
                      value={coordinator}
                      onChange={(event) => changeCoordinator(event.target.value)}
                      className="mt-1 w-full rounded-lg border border-slate-300 dark:border-slate-700 bg-white dark:bg-slate-900 px-3 py-2 text-sm font-normal text-slate-900 dark:text-slate-100"
                    >
                      {agents.map((agent) => (
                        <option key={agent.id} value={agent.id} disabled={!agent.available}>
                          {agent.name}{agent.available ? '' : ' (no instalado)'}
                        </option>
                      ))}
                    </select>
                  </label>
                  <div className="text-xs font-medium text-slate-700 dark:text-slate-300">
                    Especialistas
                    <div className="mt-2 flex flex-wrap gap-3">
                      {agents.map((agent) => (
                        <label key={agent.id} className="flex items-center gap-1.5 font-normal text-slate-700 dark:text-slate-300">
                          <input
                            type="checkbox"
                            checked={specialists.includes(agent.id)}
                            disabled={!agent.available || agent.id === coordinator}
                            onChange={() => toggleSpecialist(agent.id)}
                          />
                          {agent.name}
                        </label>
                      ))}
                    </div>
                  </div>
                </div>
              </section>

              <form onSubmit={handleRun} className="space-y-3 rounded-xl border border-slate-200 dark:border-slate-800 p-4">
                <label className="block text-sm font-semibold text-slate-900 dark:text-slate-100">
                  Brief de diseño
                  <textarea
                    aria-label="Brief de diseño"
                    rows={4}
                    value={brief}
                    onChange={(event) => setBrief(event.target.value)}
                    placeholder="Ej. Rediseña la home para una marca premium de ortodoncia: hero con propuesta de valor, catálogo, confianza, CTA de agendar. Desktop y móvil."
                    className="mt-2 w-full rounded-lg border border-slate-300 dark:border-slate-700 px-3 py-2 text-sm font-normal text-slate-900 dark:text-slate-100"
                  />
                </label>
                <label className="flex items-center gap-2 text-xs font-normal text-slate-600 dark:text-slate-300">
                  <input
                    type="checkbox"
                    checked={parallelSpecialists}
                    onChange={(event) => setParallelSpecialists(event.target.checked)}
                  />
                  Ejecutar especialistas en paralelo (usa más RAM)
                </label>
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <p className="text-[11px] text-slate-500 dark:text-slate-400">
                    La propuesta se aplicará y guardará automáticamente en el lienzo al terminar. Activa especialistas solo si quieres más profundidad (cada uno añade tiempo y memoria).
                  </p>
                  <button
                    type="submit"
                    disabled={running}
                    className="inline-flex items-center gap-2 rounded-lg bg-blue-600 px-4 py-2 text-sm font-medium text-white hover:bg-blue-700 dark:hover:bg-blue-600 disabled:opacity-50"
                  >
                    <Sparkles className="h-4 w-4" />
                    {running ? 'Orquestando diseño...' : 'Orquestar diseño'}
                  </button>
                </div>
              </form>

              {selectedRun && (
                <section className="space-y-3 rounded-xl border border-slate-200 dark:border-slate-800 p-4">
                  <div className="flex flex-wrap items-center justify-between gap-2">
                    <div>
                      <h3 className="text-sm font-semibold text-slate-900 dark:text-slate-100">Resultado de la orquestación</h3>
                      <p className="text-[11px] text-slate-500 dark:text-slate-400">
                        {new Date(selectedRun.createdAt).toLocaleString('es-MX')} · Coordinador: {agentLabel(agents, selectedRun.coordinator)}
                      </p>
                    </div>
                    <span
                      className={`rounded-full px-2 py-0.5 text-[11px] font-semibold ${
                        selectedRun.status === 'succeeded'
                          ? 'bg-emerald-50 dark:bg-emerald-950/40 text-emerald-700 dark:text-emerald-300'
                          : selectedRun.status === 'partial'
                            ? 'bg-amber-50 dark:bg-amber-950/40 text-amber-800 dark:text-amber-200'
                            : 'bg-red-50 dark:bg-red-950/40 text-red-700 dark:text-red-300'
                      }`}
                    >
                      {selectedRun.status === 'succeeded' ? 'Completado' : selectedRun.status === 'partial' ? 'Parcial' : 'Falló'}
                    </span>
                  </div>

                  <p className="rounded-lg bg-slate-50 dark:bg-slate-950 p-3 text-xs text-slate-700 dark:text-slate-300">
                    <strong>Brief:</strong> {selectedRun.brief}
                  </p>

                  <div className="space-y-2">
                    {selectedRun.stages.map((stage, index) => (
                      <details key={`${stage.role}-${index}`} className="rounded-lg border border-slate-200 dark:border-slate-800 p-2.5 text-xs">
                        <summary className="cursor-pointer font-medium text-slate-800 dark:text-slate-200">
                          {stage.role} · {agentLabel(agents, stage.agent)}
                          {stage.error && <span className="ml-2 text-red-600 dark:text-red-400">Error</span>}
                        </summary>
                        <pre className="mt-2 max-h-72 overflow-auto whitespace-pre-wrap text-[11px] leading-relaxed text-slate-700 dark:text-slate-300">
                          {stage.output ?? stage.error ?? '(sin salida)'}
                        </pre>
                      </details>
                    ))}
                  </div>

                  {selectedRun.resultMarkdown && (
                    <div>
                      <h4 className="mb-1 text-xs font-semibold uppercase tracking-wide text-slate-500 dark:text-slate-400">Propuesta final</h4>
                      <pre className="max-h-96 overflow-auto rounded-lg border border-slate-200 dark:border-slate-800 bg-slate-50 dark:bg-slate-950 p-3 whitespace-pre-wrap text-xs leading-relaxed text-slate-800 dark:text-slate-200">
                        {selectedRun.resultMarkdown}
                      </pre>
                    </div>
                  )}

                  {selectedRun.error && (
                    <p role="alert" className="rounded-lg border border-red-200 dark:border-red-900 bg-red-50 dark:bg-red-950/40 p-3 text-xs text-red-700 dark:text-red-300">
                      {selectedRun.error}
                    </p>
                  )}

                  {selectedRun.document && (
                    <div className="flex flex-wrap items-center gap-2">
                      <button
                        type="button"
                        onClick={() => void applyDocument()}
                        className="rounded-lg bg-emerald-600 px-3 py-2 text-xs font-medium text-white hover:bg-emerald-700"
                      >
                        Aplicar propuesta al lienzo
                      </button>
                      <span className="text-[11px] text-slate-500 dark:text-slate-400">
                        {selectedRun.document.frames.length} frames · {selectedRun.document.nodes.length} capas
                      </span>
                    </div>
                  )}
                  {appliedNotice && (
                    <div role="status" className="flex flex-wrap items-center justify-between gap-2 rounded-lg border border-emerald-200 dark:border-emerald-900 bg-emerald-50 dark:bg-emerald-950/40 p-2 text-xs text-emerald-700 dark:text-emerald-300">
                      <span>{appliedNotice}</span>
                      <button
                        type="button"
                        onClick={onClose}
                        className="rounded-lg border border-emerald-300 dark:border-emerald-800 px-2.5 py-1 text-[11px] font-medium hover:bg-emerald-100 dark:hover:bg-emerald-950/60"
                      >
                        Ver lienzo
                      </button>
                    </div>
                  )}
                </section>
              )}

              {runs.length > 0 && (
                <section className="rounded-xl border border-slate-200 dark:border-slate-800 p-4">
                  <h3 className="mb-2 text-sm font-semibold text-slate-900 dark:text-slate-100">Historial</h3>
                  <ul className="space-y-1.5">
                    {runs.map((run) => (
                      <li key={run.id}>
                        <button
                          type="button"
                          onClick={() => {
                            setSelectedRun(run);
                            setAppliedNotice(null);
                          }}
                          className={`w-full rounded-lg border px-3 py-2 text-left text-xs ${
                            selectedRun?.id === run.id
                              ? 'border-blue-200 dark:border-blue-900 bg-blue-50 dark:bg-blue-950/40 text-blue-900 dark:text-blue-100'
                              : 'border-slate-200 dark:border-slate-800 text-slate-700 dark:text-slate-300 hover:bg-slate-50 dark:hover:bg-slate-800'
                          }`}
                        >
                          <span className="block truncate font-medium">{run.brief}</span>
                          <span className="text-[10px] text-slate-500 dark:text-slate-400">
                            {new Date(run.createdAt).toLocaleString('es-MX')} · {run.status}
                          </span>
                        </button>
                      </li>
                    ))}
                  </ul>
                </section>
              )}
            </div>
          )}
        </div>
      </aside>
    </div>
  );
}
