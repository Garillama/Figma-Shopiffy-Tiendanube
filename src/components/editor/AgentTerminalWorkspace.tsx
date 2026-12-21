import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import {
  ArrowLeft,
  Bot,
  Circle,
  Layers,
  Plus,
  RefreshCw,
  SquareTerminal,
  Terminal,
  X,
} from 'lucide-react';

import {
  closeAgentTerminal,
  startAgentTerminal,
} from '../../lib/agent-terminal-ipc';
import { listDesignAgents } from '../../lib/design-agents-ipc';
import { loadDesignDocument } from '../../lib/design-ipc';
import { inspectShopifyTheme } from '../../lib/shopify-ipc';
import { inspectTiendanubeTheme } from '../../lib/tiendanube-ipc';
import { loadThemeModel } from '../../lib/theme-model-ipc';
import { listenTauriEvent } from '../../lib/tauri-events';
import { parseCommandError } from '../../lib/tauri';
import type {
  AgentTerminalExitEvent,
  AgentTerminalOutputEvent,
  AgentTerminalSessionDto,
} from '../../types/agent-terminal';
import type { DesignAgentDto } from '../../types/design-agents';
import type { DesignDocument } from '../../types/design';
import { PLATFORM_LABELS, type ProjectDto } from '../../types/project';
import type { ThemeModelDto } from '../../types/theme-model';
import { TerminalViewport } from './TerminalViewport';

interface AgentTerminalWorkspaceProps {
  project: ProjectDto;
  onBack: () => void;
  visible?: boolean;
}

interface TemplateOption {
  id: string;
  kind: string;
  sectionKeys: string[];
}

interface SectionOption {
  id: string | null;
  key: string;
  label: string;
  enabled: boolean;
}

const AGENT_ORDER = ['claude', 'codex', 'antigravity', 'opencode'];

function sortAgents(agents: DesignAgentDto[]): DesignAgentDto[] {
  return [...agents].sort((a, b) => {
    const ai = AGENT_ORDER.indexOf(a.id);
    const bi = AGENT_ORDER.indexOf(b.id);
    return (ai === -1 ? 99 : ai) - (bi === -1 ? 99 : bi);
  });
}

export function AgentTerminalWorkspace({
  project,
  onBack,
  visible = true,
}: AgentTerminalWorkspaceProps) {
  const [agents, setAgents] = useState<DesignAgentDto[]>([]);
  const [activeAgentId, setActiveAgentId] = useState('claude');
  const [loadingAgents, setLoadingAgents] = useState(true);
  const [agentsError, setAgentsError] = useState<string | null>(null);

  const [model, setModel] = useState<ThemeModelDto | null>(null);
  const [templates, setTemplates] = useState<TemplateOption[]>([]);
  const [inspectionSections, setInspectionSections] = useState<{ id: string; name: string }[]>([]);
  const [designDoc, setDesignDoc] = useState<DesignDocument | null>(null);
  const [activeTemplateKey, setActiveTemplateKey] = useState('');
  const [selectedSectionKey, setSelectedSectionKey] = useState('');
  const [loadingContext, setLoadingContext] = useState(true);
  const [contextError, setContextError] = useState<string | null>(null);
  const [contextReloadKey, setContextReloadKey] = useState(0);

  const [sessions, setSessions] = useState<Record<string, AgentTerminalSessionDto>>({});
  const [exitedReasons, setExitedReasons] = useState<Record<string, string>>({});
  const [startingAgentId, setStartingAgentId] = useState<string | null>(null);
  const [terminalError, setTerminalError] = useState<string | null>(null);

  const sessionsRef = useRef(sessions);
  sessionsRef.current = sessions;
  const writersRef = useRef(new Map<string, (data: string) => void>());
  const pendingOutputRef = useRef(new Map<string, string>());

  useEffect(() => {
    let cancelled = false;
    setLoadingAgents(true);
    setAgentsError(null);
    listDesignAgents()
      .then((list) => {
        if (cancelled) return;
        const sorted = sortAgents(list);
        setAgents(sorted);
        const preferred =
          sorted.find((agent) => agent.id === 'claude' && agent.available)
          ?? sorted.find((agent) => agent.available)
          ?? sorted[0];
        if (preferred) setActiveAgentId(preferred.id);
      })
      .catch((cause) => {
        if (!cancelled) setAgentsError(parseCommandError(cause).message);
      })
      .finally(() => {
        if (!cancelled) setLoadingAgents(false);
      });
    return () => {
      cancelled = true;
    };
  }, []);

  useEffect(() => {
    let cancelled = false;
    setLoadingContext(true);
    setContextError(null);
    const inspectionPromise: Promise<{
      templates: { id: string; kind: string; sections?: string[] }[];
      sections: { id: string; name: string }[];
    }> = project.platform === 'shopify'
      ? inspectShopifyTheme(project.id).then((result) => ({
          templates: result.templates,
          sections: result.sections,
        }))
      : inspectTiendanubeTheme(project.id).then((result) => ({
          templates: result.templates as { id: string; kind: string; sections?: string[] }[],
          sections: result.sections,
        }));
    Promise.all([
      loadThemeModel(project.id),
      inspectionPromise,
      loadDesignDocument(project.id).catch(() => null),
    ])
      .then(([themeModel, inspection, document]) => {
        if (cancelled) return;
        setModel(themeModel);
        setDesignDoc(document);
        const nextTemplates = (inspection.templates ?? [])
          .filter((template) => (template.sections?.length ?? 0) > 0)
          .map((template) => ({
            id: template.id,
            kind: template.kind,
            sectionKeys: template.sections ?? [],
          }));
        setTemplates(nextTemplates);
        setInspectionSections(
          (inspection.sections ?? []).map((section) => ({
            id: section.id,
            name: section.name,
          }))
        );
        setActiveTemplateKey((current) => {
          if (nextTemplates.some((template) => template.id === current)) return current;
          return nextTemplates.find((template) => template.id === 'index')?.id
            ?? nextTemplates[0]?.id
            ?? themeModel.pages[0]?.templateKey
            ?? '';
        });
      })
      .catch((cause) => {
        if (!cancelled) {
          setContextError(parseCommandError(cause).message);
        }
      })
      .finally(() => {
        if (!cancelled) setLoadingContext(false);
      });
    return () => {
      cancelled = true;
    };
  }, [project.id, project.platform, contextReloadKey]);

  const activeTemplate = templates.find((template) => template.id === activeTemplateKey) ?? null;

  const sectionOptions = useMemo<SectionOption[]>(() => {
    const modelSections = model?.sections ?? [];
    const keys = activeTemplate?.sectionKeys ?? [];
    const fromTemplate = keys.map((key) => {
      const match = modelSections.find((section) => section.sectionKey === key);
      return match
        ? {
            id: match.id,
            key: match.sectionKey,
            label: match.name,
            enabled: match.enabled,
          }
        : { id: null, key, label: key, enabled: true };
    });
    if (fromTemplate.length > 0) return fromTemplate;
    if (modelSections.length > 0) {
      return modelSections.map((section) => ({
        id: section.id,
        key: section.sectionKey,
        label: section.name,
        enabled: section.enabled,
      }));
    }
    return inspectionSections.map((section) => ({
      id: section.id,
      key: section.id,
      label: section.name,
      enabled: true,
    }));
  }, [activeTemplate, model, inspectionSections]);

  useEffect(() => {
    if (sectionOptions.length === 0) return;
    if (!sectionOptions.some((section) => section.key === selectedSectionKey)) {
      setSelectedSectionKey(sectionOptions[0].key);
    }
  }, [sectionOptions, selectedSectionKey]);

  const selectedSection = sectionOptions.find((section) => section.key === selectedSectionKey)
    ?? sectionOptions[0]
    ?? null;

  const registerWriter = useCallback(
    (sessionId: string, writer: ((data: string) => void) | null) => {
      if (!writer) {
        writersRef.current.delete(sessionId);
        return;
      }
      writersRef.current.set(sessionId, writer);
      const pending = pendingOutputRef.current.get(sessionId);
      if (pending) {
        writer(pending);
        pendingOutputRef.current.delete(sessionId);
      }
    },
    []
  );

  useEffect(() => {
    let disposed = false;
    let unlistenOutput: (() => void) | undefined;
    let unlistenExit: (() => void) | undefined;

    void listenTauriEvent<AgentTerminalOutputEvent>('agent-terminal-output', (event) => {
      const { sessionId, data } = event.payload;
      const writer = writersRef.current.get(sessionId);
      if (writer) {
        writer(data);
      } else {
        pendingOutputRef.current.set(
          sessionId,
          `${pendingOutputRef.current.get(sessionId) ?? ''}${data}`
        );
      }
    }).then((unlisten) => {
      if (disposed) unlisten();
      else unlistenOutput = unlisten;
    });

    void listenTauriEvent<AgentTerminalExitEvent>('agent-terminal-exit', (event) => {
      const { sessionId, reason } = event.payload;
      const writer = writersRef.current.get(sessionId);
      const message = `\r\n\x1b[33m[${reason}]\x1b[0m\r\n`;
      if (writer) writer(message);
      else {
        pendingOutputRef.current.set(
          sessionId,
          `${pendingOutputRef.current.get(sessionId) ?? ''}${message}`
        );
      }
      setExitedReasons((current) => ({ ...current, [sessionId]: reason }));
    }).then((unlisten) => {
      if (disposed) unlisten();
      else unlistenExit = unlisten;
    });

    return () => {
      disposed = true;
      unlistenOutput?.();
      unlistenExit?.();
    };
  }, []);

  useEffect(() => {
    return () => {
      for (const session of Object.values(sessionsRef.current)) {
        void closeAgentTerminal(session.sessionId).catch(() => undefined);
      }
    };
  }, [project.id]);

  const activeAgent = agents.find((agent) => agent.id === activeAgentId) ?? agents[0] ?? null;
  const activeSession = activeAgent ? sessions[activeAgent.id] ?? null : null;
  const activeExited = activeSession ? exitedReasons[activeSession.sessionId] ?? null : null;
  const openedSessions = agents
    .map((agent) => ({ agent, session: sessions[agent.id] }))
    .filter((item): item is { agent: DesignAgentDto; session: AgentTerminalSessionDto } => Boolean(item.session));

  async function startSession(agentId: string) {
    setStartingAgentId(agentId);
    setTerminalError(null);
    try {
      const previous = sessionsRef.current[agentId];
      if (previous) {
        await closeAgentTerminal(previous.sessionId).catch(() => undefined);
      }
      const session = await startAgentTerminal({
        projectId: project.id,
        agentId,
        templateId: activeTemplateKey || null,
        sectionId: selectedSection?.id ?? null,
        sectionKey: selectedSection?.key ?? null,
        sectionLabel: selectedSection?.label ?? null,
        templateSectionKeys: activeTemplate?.sectionKeys ?? [],
        device: 'desktop',
        viewMode: 'Página activa',
      });
      setSessions((current) => ({ ...current, [agentId]: session }));
      setExitedReasons((current) => {
        const next = { ...current };
        if (previous) delete next[previous.sessionId];
        return next;
      });
    } catch (cause) {
      setTerminalError(parseCommandError(cause).message);
    } finally {
      setStartingAgentId(null);
    }
  }

  async function closeSession(agentId: string) {
    const session = sessionsRef.current[agentId];
    if (!session) return;
    try {
      await closeAgentTerminal(session.sessionId);
    } catch {
      // La terminal pudo haberse cerrado antes; igual limpiamos la sesión local.
    }
    pendingOutputRef.current.delete(session.sessionId);
    setSessions((current) => {
      const next = { ...current };
      delete next[agentId];
      return next;
    });
    setExitedReasons((current) => {
      const next = { ...current };
      delete next[session.sessionId];
      return next;
    });
    if (activeAgentId === agentId) {
      const nextAgent = agents.find((agent) => sessions[agent.id] && agent.id !== agentId)
        ?? agents.find((agent) => agent.available && agent.id !== agentId)
        ?? agents[0];
      if (nextAgent) setActiveAgentId(nextAgent.id);
    }
  }

  return (
    <div className="flex h-full min-h-0 flex-col bg-slate-50 dark:bg-slate-950">
      <header className="flex flex-wrap items-center justify-between gap-3 border-b border-slate-200 bg-white px-5 py-3 dark:border-slate-800 dark:bg-slate-900">
        <div className="flex min-w-0 items-center gap-3">
          <button
            type="button"
            onClick={onBack}
            className="inline-flex items-center gap-1.5 rounded-lg border border-slate-300 px-3 py-1.5 text-xs font-medium text-slate-700 hover:bg-slate-50 dark:border-slate-700 dark:text-slate-300 dark:hover:bg-slate-800"
          >
            <ArrowLeft className="h-3.5 w-3.5" />
            Proyectos
          </button>
          <div className="min-w-0">
            <div className="flex flex-wrap items-center gap-2">
              <h2 className="truncate text-sm font-semibold text-slate-900 dark:text-slate-100">
                {project.name}
              </h2>
              <span className="rounded-full bg-emerald-50 px-2 py-0.5 text-[11px] font-semibold text-emerald-700 dark:bg-emerald-950/40 dark:text-emerald-300">
                {PLATFORM_LABELS[project.platform]}
              </span>
              <span className="rounded-full bg-violet-50 px-2 py-0.5 text-[11px] font-semibold text-violet-700 dark:bg-violet-950/40 dark:text-violet-300">
                IA · Terminales
              </span>
            </div>
            <p className="truncate font-mono text-xs text-slate-500 dark:text-slate-400">
              {project.themePath}
            </p>
          </div>
        </div>
        <div className="flex flex-wrap items-center gap-2 text-[11px] text-slate-500 dark:text-slate-400">
          <span className="rounded-full border border-slate-200 px-2.5 py-1 dark:border-slate-700">
            Plantilla: {activeTemplateKey || '—'}
          </span>
          <span className="rounded-full border border-slate-200 px-2.5 py-1 dark:border-slate-700">
            Sección: {selectedSection?.label ?? '—'}
          </span>
        </div>
      </header>

      <div className="flex min-h-0 flex-1 overflow-hidden">
        <aside
          aria-label="Sesiones y contexto de IA"
          className="flex min-h-0 w-80 shrink-0 flex-col border-r border-slate-200 bg-white dark:border-slate-800 dark:bg-slate-900"
        >
          <div className="min-h-0 flex-1 space-y-5 overflow-y-auto p-4">
            <section>
              <div className="mb-2 flex items-center justify-between gap-2">
                <h3 className="flex items-center gap-1.5 text-xs font-semibold uppercase tracking-wide text-slate-500 dark:text-slate-400">
                  <Bot className="h-3.5 w-3.5" />
                  Sesiones IA
                </h3>
                <span className="text-[10px] text-slate-400">independientes</span>
              </div>
              {agentsError && (
                <p role="alert" className="mb-2 rounded-lg border border-red-200 bg-red-50 p-2 text-xs text-red-700 dark:border-red-900 dark:bg-red-950/40 dark:text-red-300">
                  {agentsError}
                </p>
              )}
              {loadingAgents ? (
                <p role="status" className="rounded-lg bg-slate-50 p-3 text-xs text-slate-500 dark:bg-slate-950 dark:text-slate-400">
                  Detectando agentes instalados...
                </p>
              ) : (
                <div className="space-y-2">
                  {agents.map((agent) => {
                    const selected = agent.id === activeAgent?.id;
                    const session = sessions[agent.id];
                    const exited = session ? Boolean(exitedReasons[session.sessionId]) : false;
                    return (
                      <div
                        key={agent.id}
                        className={`rounded-xl border p-3 text-xs transition ${
                          selected
                            ? 'border-blue-300 bg-blue-50/70 dark:border-blue-800 dark:bg-blue-950/30'
                            : 'border-slate-200 bg-white hover:border-slate-300 dark:border-slate-800 dark:bg-slate-900 dark:hover:border-slate-700'
                        }`}
                      >
                        <button
                          type="button"
                          aria-label={`Seleccionar ${agent.name}`}
                          onClick={() => setActiveAgentId(agent.id)}
                          className="w-full text-left"
                        >
                          <span className="flex items-center justify-between gap-2">
                            <span className="flex items-center gap-1.5 font-semibold text-slate-900 dark:text-slate-100">
                              <Circle
                                className={`h-2 w-2 ${
                                  !agent.available
                                    ? 'fill-slate-400 text-slate-400'
                                    : session && !exited
                                      ? 'fill-emerald-500 text-emerald-500'
                                      : 'fill-sky-500 text-sky-500'
                                }`}
                              />
                              {agent.name}
                            </span>
                            <span
                              className={`rounded-full px-1.5 py-0.5 text-[10px] font-medium ${
                                !agent.available
                                  ? 'bg-slate-100 text-slate-500 dark:bg-slate-800 dark:text-slate-400'
                                  : session && !exited
                                    ? 'bg-emerald-50 text-emerald-700 dark:bg-emerald-950/40 dark:text-emerald-300'
                                    : session && exited
                                      ? 'bg-amber-50 text-amber-800 dark:bg-amber-950/40 dark:text-amber-200'
                                      : 'bg-sky-50 text-sky-700 dark:bg-sky-950/40 dark:text-sky-300'
                              }`}
                            >
                              {!agent.available
                                ? 'No instalado'
                                : session && !exited
                                  ? 'Activa'
                                  : session && exited
                                    ? 'Finalizó'
                                    : 'Disponible'}
                            </span>
                          </span>
                          <span className="mt-1 block text-[11px] text-slate-500 dark:text-slate-400">
                            {agent.description}
                          </span>
                          {session && (
                            <span className="mt-1 block truncate font-mono text-[10px] text-slate-400">
                              {session.contextPath}
                            </span>
                          )}
                        </button>
                      </div>
                    );
                  })}
                </div>
              )}
            </section>

            <section aria-label="Contexto de la página">
              <div className="mb-2 flex items-center justify-between gap-2">
                <h3 className="flex items-center gap-1.5 text-xs font-semibold uppercase tracking-wide text-slate-500 dark:text-slate-400">
                  <Layers className="h-3.5 w-3.5" />
                  Contexto de la página
                </h3>
                <button
                  type="button"
                  onClick={() => setContextReloadKey((key) => key + 1)}
                  aria-label="Recargar contexto de la página"
                  className="inline-flex items-center gap-1 rounded-md border border-slate-300 px-1.5 py-1 text-[10px] font-medium text-slate-600 hover:bg-slate-50 dark:border-slate-700 dark:text-slate-300 dark:hover:bg-slate-800"
                >
                  <RefreshCw className={`h-3 w-3 ${loadingContext ? 'animate-spin' : ''}`} />
                  Recargar
                </button>
              </div>
              <div className="space-y-3 rounded-xl border border-slate-200 p-3 text-xs dark:border-slate-800">
                <label className="block font-medium text-slate-700 dark:text-slate-300">
                  Template / página
                  <select
                    aria-label="Template para la IA"
                    value={activeTemplateKey}
                    onChange={(event) => {
                      setActiveTemplateKey(event.target.value);
                      setSelectedSectionKey('');
                    }}
                    disabled={loadingContext}
                    className="mt-1 w-full rounded-lg border border-slate-300 bg-white px-2 py-1.5 text-xs font-normal text-slate-900 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-100"
                  >
                    {(templates.length > 0
                      ? templates
                      : (model?.pages ?? []).map((page) => ({
                          id: page.templateKey,
                          kind: page.kind,
                          sectionKeys: [],
                        }))
                    ).map((template) => (
                      <option key={template.id} value={template.id}>
                        {template.id}
                        {template.sectionKeys.length > 0 ? ` (${template.sectionKeys.length})` : ''}
                      </option>
                    ))}
                  </select>
                </label>
                <label className="block font-medium text-slate-700 dark:text-slate-300">
                  Sección
                  <select
                    aria-label="Sección para la IA"
                    value={selectedSection?.key ?? ''}
                    onChange={(event) => setSelectedSectionKey(event.target.value)}
                    disabled={loadingContext || sectionOptions.length === 0}
                    className="mt-1 w-full rounded-lg border border-slate-300 bg-white px-2 py-1.5 text-xs font-normal text-slate-900 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-100"
                  >
                    {sectionOptions.map((section) => (
                      <option key={section.key} value={section.key}>
                        {section.label} ({section.key}){section.enabled ? '' : ' · oculta'}
                      </option>
                    ))}
                  </select>
                </label>
                {contextError && (
                  <p role="alert" className="rounded-lg border border-amber-200 bg-amber-50 p-2 text-[11px] text-amber-900 dark:border-amber-900 dark:bg-amber-950/40 dark:text-amber-200">
                    {contextError}
                  </p>
                )}
                <dl className="grid grid-cols-2 gap-2 text-[11px]">
                  <div className="rounded-lg bg-slate-50 p-2 dark:bg-slate-950">
                    <dt className="text-slate-500 dark:text-slate-400">Tokens</dt>
                    <dd className="font-semibold text-slate-900 dark:text-slate-100">
                      {model?.tokens.length ?? 0}
                    </dd>
                  </div>
                  <div className="rounded-lg bg-slate-50 p-2 dark:bg-slate-950">
                    <dt className="text-slate-500 dark:text-slate-400">Lienzo</dt>
                    <dd className="font-semibold text-slate-900 dark:text-slate-100">
                      {designDoc ? `${designDoc.frames.length} frames · ${designDoc.nodes.length} capas` : '—'}
                    </dd>
                  </div>
                </dl>
                <p className="text-[11px] leading-relaxed text-slate-500 dark:text-slate-400">
                  El archivo de contexto de cada sesión incluye la plantilla y sección seleccionadas,
                  el modelo del tema, tokens, contexto visual exclusivo del proyecto, capas del lienzo,
                  reglas de GSAP para movimiento y reglas de trabajo.
                </p>
              </div>
            </section>
          </div>
          <div className="border-t border-slate-200 p-3 text-[11px] leading-relaxed text-slate-500 dark:border-slate-800 dark:text-slate-400">
            Cada pestaña es un proceso PTY independiente con su propio archivo de contexto.
            Puedes abrir Claude, Codex, Antigravity y OpenCode Go por separado y alternar entre ellos sin cerrar los demás.
          </div>
        </aside>

        <section
          className="flex min-h-0 flex-1 flex-col bg-[#0b1220]"
          aria-label="Terminales de agentes"
        >
          <div className="flex flex-wrap items-center justify-between gap-2 border-b border-slate-800 bg-slate-950/70 px-3 py-2">
            <div role="tablist" aria-label="Sesiones abiertas" className="flex flex-wrap items-center gap-1">
              {openedSessions.map(({ agent, session }) => {
                const selected = agent.id === activeAgent?.id;
                const exited = Boolean(exitedReasons[session.sessionId]);
                return (
                  <div
                    key={agent.id}
                    className={`flex items-center gap-0.5 rounded-md ${
                      selected ? 'bg-slate-700 text-white' : 'text-slate-400 hover:bg-slate-800'
                    }`}
                  >
                    <button
                      type="button"
                      role="tab"
                      aria-selected={selected}
                      aria-label={`Sesión de ${agent.name}`}
                      onClick={() => setActiveAgentId(agent.id)}
                      className="inline-flex items-center gap-1.5 px-2.5 py-1 text-[11px] font-medium"
                    >
                      <Circle
                        className={`h-2 w-2 ${
                          exited ? 'fill-amber-400 text-amber-400' : 'fill-emerald-400 text-emerald-400'
                        }`}
                      />
                      {agent.name}
                      <span className="text-[10px] font-normal opacity-70">
                        {exited ? 'finalizó' : 'activa'}
                      </span>
                    </button>
                    <button
                      type="button"
                      aria-label={`Cerrar terminal de ${agent.name}`}
                      onClick={() => void closeSession(agent.id)}
                      className="rounded p-1 hover:bg-slate-600/60"
                    >
                      <X className="h-3 w-3" />
                    </button>
                  </div>
                );
              })}
              {openedSessions.length === 0 && (
                <span className="px-1 text-[11px] text-slate-500">Sin sesiones abiertas</span>
              )}
            </div>
            {activeAgent && activeSession && (
              <div className="flex items-center gap-1.5">
                <button
                  type="button"
                  disabled={!activeAgent.available || startingAgentId === activeAgent.id}
                  onClick={() => void startSession(activeAgent.id)}
                  aria-label={activeExited ? `Reabrir terminal con ${activeAgent.name}` : `Nueva sesión con ${activeAgent.name}`}
                  className="inline-flex items-center gap-1 rounded-md border border-slate-600 px-2 py-1 text-[11px] font-medium text-slate-200 hover:bg-slate-800 disabled:opacity-50"
                >
                  <Plus className="h-3.5 w-3.5" />
                  {activeExited ? 'Reabrir' : 'Nueva sesión'}
                </button>
              </div>
            )}
          </div>

          {terminalError && (
            <p role="alert" className="border-b border-red-900 bg-red-950/50 px-3 py-2 text-xs text-red-200">
              {terminalError}
            </p>
          )}

          <div className="flex min-h-0 flex-1 flex-col">
            {agents.map((agent) => {
              const session = sessions[agent.id];
              if (!session) return null;
              const selected = agent.id === activeAgent?.id;
              return (
                <div
                  key={agent.id}
                  role="tabpanel"
                  aria-label={`Terminal de ${agent.name}`}
                  className={`min-h-0 flex-1 ${selected ? 'block' : 'hidden'}`}
                >
                  <TerminalViewport
                    sessionId={session.sessionId}
                    active={selected && visible}
                    registerWriter={registerWriter}
                  />
                </div>
              );
            })}

            {activeAgent && !activeSession && (
              <div className="flex flex-1 flex-col items-center justify-center gap-4 p-8 text-center">
                <div className="rounded-2xl border border-slate-800 bg-slate-900/70 p-5">
                  <SquareTerminal className="h-8 w-8 text-blue-400" />
                </div>
                <div>
                  <h3 className="text-sm font-semibold text-slate-100">
                    {activeAgent.name} · terminal independiente
                  </h3>
                  <p className="mx-auto mt-1 max-w-xl text-xs leading-relaxed text-slate-400">
                    Se abrirá en <code className="rounded bg-slate-800 px-1 py-0.5 text-slate-200">{project.themePath}</code>
                    {' '}con un archivo de contexto generado para esta página: plantilla, sección, tokens,
                    contexto visual del proyecto, lienzo de diseño y reglas de GSAP.
                  </p>
                </div>
                <button
                  type="button"
                  disabled={!activeAgent.available || startingAgentId === activeAgent.id || loadingAgents}
                  onClick={() => void startSession(activeAgent.id)}
                  className="inline-flex items-center gap-2 rounded-lg bg-blue-600 px-3.5 py-2 text-xs font-medium text-white hover:bg-blue-700 disabled:opacity-50"
                >
                  <Terminal className="h-3.5 w-3.5" />
                  {startingAgentId === activeAgent.id
                    ? 'Abriendo terminal...'
                    : !activeAgent.available
                      ? `${activeAgent.name} no está instalado`
                      : `Abrir terminal con ${activeAgent.name}`}
                </button>
                <div className="grid max-w-xl grid-cols-1 gap-1.5 text-left text-[11px] text-slate-400 sm:grid-cols-2">
                  <span className="rounded-lg border border-slate-800 bg-slate-900/50 px-2.5 py-1.5">Sesión PTY propia y aislada</span>
                  <span className="rounded-lg border border-slate-800 bg-slate-900/50 px-2.5 py-1.5">Contexto de página por sesión</span>
                  <span className="rounded-lg border border-slate-800 bg-slate-900/50 px-2.5 py-1.5">Carpeta real del tema</span>
                  <span className="rounded-lg border border-slate-800 bg-slate-900/50 px-2.5 py-1.5">GSAP como librería de motion</span>
                </div>
              </div>
            )}

            {activeSession && (
              <div className="flex items-center justify-between gap-3 border-t border-slate-800 px-3 py-1 font-mono text-[10px] text-slate-500">
                <span className="truncate">cwd: {project.themePath}</span>
                <span className="truncate" title={activeSession.contextPath}>
                  contexto: {activeSession.contextPath}
                </span>
              </div>
            )}
          </div>
        </section>
      </div>
    </div>
  );
}
