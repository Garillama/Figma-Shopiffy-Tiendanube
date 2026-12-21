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
  onApplyDocument: (document: DesignDocument) => void;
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
        setSpecialists(available.filter((agent) => agent.id !== nextCoordinator).map((agent) => agent.id));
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
      });
      setSelectedRun(result);
      setRuns((current) => [result, ...current.filter((item) => item.id !== result.id)]);
    } catch (cause) {
      setError(parseCommandError(cause).message);
    } finally {
      setRunning(false);
    }
  }

  function applyDocument() {
    if (!selectedRun?.document) return;
    onApplyDocument(selectedRun.document);
    setAppliedNotice('Propuesta aplicada al lienzo. Guarda el diseño para conservarla.');
  }

  return (
    <div className="fixed inset-0 z-50 flex justify-end bg-slate-900/30">
      <aside
        role="dialog"
        aria-modal="true"
        aria-label="Orquestación de diseño IA"
        className="flex h-full w-full max-w-3xl flex-col overflow-hidden bg-white shadow-2xl"
      >
        <header className="flex items-start justify-between gap-3 border-b border-slate-200 px-5 py-4">
          <div>
            <h2 className="flex items-center gap-2 text-base font-semibold text-slate-900">
              <Sparkles className="h-4 w-4 text-blue-600" />
              Orquestación de diseño IA
            </h2>
            <p className="mt-0.5 text-xs text-slate-500">
              Planner → especialistas en paralelo → síntesis. Todos reciben el contexto del proyecto, del lienzo y la guía de diseño.
            </p>
          </div>
          <button
            type="button"
            onClick={onClose}
            aria-label="Cerrar agentes"
            className="rounded-lg p-1.5 text-slate-500 hover:bg-slate-100"
          >
            <X className="h-5 w-5" />
          </button>
        </header>

        <div className="min-h-0 flex-1 overflow-y-auto p-5">
          {error && (
            <p role="alert" className="mb-4 rounded-lg border border-red-200 bg-red-50 p-3 text-xs text-red-700">
              {error}
            </p>
          )}

          {loading ? (
            <p role="status" className="text-sm text-slate-500">Detectando agentes disponibles...</p>
          ) : (
            <div className="space-y-5">
              <section className="rounded-xl border border-slate-200 p-4">
                <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
                  <h3 className="text-sm font-semibold text-slate-900">Equipo de diseño</h3>
                  <span className="text-[11px] text-slate-500">
                    Contexto actual: {currentDocument?.frames.length ?? 0} frames · {currentDocument?.nodes.length ?? 0} capas
                  </span>
                </div>
                <div className="grid gap-2 sm:grid-cols-2">
                  {agents.map((agent) => (
                    <div
                      key={agent.id}
                      className={`rounded-lg border p-3 text-xs ${
                        agent.available ? 'border-slate-200 bg-white' : 'border-slate-200 bg-slate-50 opacity-60'
                      }`}
                    >
                      <div className="flex items-center justify-between gap-2">
                        <span className="font-semibold text-slate-900">{agent.name}</span>
                        <span
                          className={`rounded-full px-2 py-0.5 text-[10px] font-medium ${
                            agent.available ? 'bg-emerald-50 text-emerald-700' : 'bg-slate-200 text-slate-600'
                          }`}
                        >
                          {agent.available ? 'Disponible' : 'No instalado'}
                        </span>
                      </div>
                      <p className="mt-1 text-slate-500">{agent.description}</p>
                      {agent.model && <p className="mt-1 font-mono text-[10px] text-slate-500">{agent.model}</p>}
                    </div>
                  ))}
                </div>
                <div className="mt-4 grid gap-3 sm:grid-cols-2">
                  <label className="block text-xs font-medium text-slate-700">
                    Agente coordinador (Planner)
                    <select
                      aria-label="Agente coordinador"
                      value={coordinator}
                      onChange={(event) => changeCoordinator(event.target.value)}
                      className="mt-1 w-full rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm font-normal text-slate-900"
                    >
                      {agents.map((agent) => (
                        <option key={agent.id} value={agent.id} disabled={!agent.available}>
                          {agent.name}{agent.available ? '' : ' (no instalado)'}
                        </option>
                      ))}
                    </select>
                  </label>
                  <div className="text-xs font-medium text-slate-700">
                    Especialistas
                    <div className="mt-2 flex flex-wrap gap-3">
                      {agents.map((agent) => (
                        <label key={agent.id} className="flex items-center gap-1.5 font-normal text-slate-700">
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

              <form onSubmit={handleRun} className="space-y-3 rounded-xl border border-slate-200 p-4">
                <label className="block text-sm font-semibold text-slate-900">
                  Brief de diseño
                  <textarea
                    aria-label="Brief de diseño"
                    rows={4}
                    value={brief}
                    onChange={(event) => setBrief(event.target.value)}
                    placeholder="Ej. Rediseña la home para una marca premium de ortodoncia: hero con propuesta de valor, catálogo, confianza, CTA de agendar. Desktop y móvil."
                    className="mt-2 w-full rounded-lg border border-slate-300 px-3 py-2 text-sm font-normal text-slate-900"
                  />
                </label>
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <p className="text-[11px] text-slate-500">
                    El coordinador planifica y sintetiza; hasta 3 especialistas trabajan en paralelo.
                  </p>
                  <button
                    type="submit"
                    disabled={running}
                    className="inline-flex items-center gap-2 rounded-lg bg-blue-600 px-4 py-2 text-sm font-medium text-white hover:bg-blue-700 disabled:opacity-50"
                  >
                    <Sparkles className="h-4 w-4" />
                    {running ? 'Orquestando diseño...' : 'Orquestar diseño'}
                  </button>
                </div>
              </form>

              {selectedRun && (
                <section className="space-y-3 rounded-xl border border-slate-200 p-4">
                  <div className="flex flex-wrap items-center justify-between gap-2">
                    <div>
                      <h3 className="text-sm font-semibold text-slate-900">Resultado de la orquestación</h3>
                      <p className="text-[11px] text-slate-500">
                        {new Date(selectedRun.createdAt).toLocaleString('es-MX')} · Coordinador: {agentLabel(agents, selectedRun.coordinator)}
                      </p>
                    </div>
                    <span
                      className={`rounded-full px-2 py-0.5 text-[11px] font-semibold ${
                        selectedRun.status === 'succeeded'
                          ? 'bg-emerald-50 text-emerald-700'
                          : selectedRun.status === 'partial'
                            ? 'bg-amber-50 text-amber-800'
                            : 'bg-red-50 text-red-700'
                      }`}
                    >
                      {selectedRun.status === 'succeeded' ? 'Completado' : selectedRun.status === 'partial' ? 'Parcial' : 'Falló'}
                    </span>
                  </div>

                  <p className="rounded-lg bg-slate-50 p-3 text-xs text-slate-700">
                    <strong>Brief:</strong> {selectedRun.brief}
                  </p>

                  <div className="space-y-2">
                    {selectedRun.stages.map((stage, index) => (
                      <details key={`${stage.role}-${index}`} className="rounded-lg border border-slate-200 p-2.5 text-xs">
                        <summary className="cursor-pointer font-medium text-slate-800">
                          {stage.role} · {agentLabel(agents, stage.agent)}
                          {stage.error && <span className="ml-2 text-red-600">Error</span>}
                        </summary>
                        <pre className="mt-2 max-h-72 overflow-auto whitespace-pre-wrap text-[11px] leading-relaxed text-slate-700">
                          {stage.output ?? stage.error ?? '(sin salida)'}
                        </pre>
                      </details>
                    ))}
                  </div>

                  {selectedRun.resultMarkdown && (
                    <div>
                      <h4 className="mb-1 text-xs font-semibold uppercase tracking-wide text-slate-500">Propuesta final</h4>
                      <pre className="max-h-96 overflow-auto rounded-lg border border-slate-200 bg-slate-50 p-3 whitespace-pre-wrap text-xs leading-relaxed text-slate-800">
                        {selectedRun.resultMarkdown}
                      </pre>
                    </div>
                  )}

                  {selectedRun.error && (
                    <p role="alert" className="rounded-lg border border-red-200 bg-red-50 p-3 text-xs text-red-700">
                      {selectedRun.error}
                    </p>
                  )}

                  {selectedRun.document && (
                    <div className="flex flex-wrap items-center gap-2">
                      <button
                        type="button"
                        onClick={applyDocument}
                        className="rounded-lg bg-emerald-600 px-3 py-2 text-xs font-medium text-white hover:bg-emerald-700"
                      >
                        Aplicar propuesta al lienzo
                      </button>
                      <span className="text-[11px] text-slate-500">
                        {selectedRun.document.frames.length} frames · {selectedRun.document.nodes.length} capas
                      </span>
                    </div>
                  )}
                  {appliedNotice && (
                    <p role="status" className="rounded-lg border border-emerald-200 bg-emerald-50 p-2 text-xs text-emerald-700">
                      {appliedNotice}
                    </p>
                  )}
                </section>
              )}

              {runs.length > 0 && (
                <section className="rounded-xl border border-slate-200 p-4">
                  <h3 className="mb-2 text-sm font-semibold text-slate-900">Historial</h3>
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
                              ? 'border-blue-200 bg-blue-50 text-blue-900'
                              : 'border-slate-200 text-slate-700 hover:bg-slate-50'
                          }`}
                        >
                          <span className="block truncate font-medium">{run.brief}</span>
                          <span className="text-[10px] text-slate-500">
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
