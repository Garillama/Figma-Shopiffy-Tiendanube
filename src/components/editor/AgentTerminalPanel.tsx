import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import {
  ChevronDown,
  ChevronUp,
  Circle,
  Plus,
  SquareTerminal,
  Terminal,
  X,
} from 'lucide-react';

import {
  closeAgentTerminal,
  startAgentTerminal,
} from '../../lib/agent-terminal-ipc';
import { listDesignAgents } from '../../lib/design-agents-ipc';
import { listenTauriEvent } from '../../lib/tauri-events';
import { parseCommandError } from '../../lib/tauri';
import type {
  AgentTerminalExitEvent,
  AgentTerminalOutputEvent,
  AgentTerminalSessionDto,
} from '../../types/agent-terminal';
import type { DesignAgentDto } from '../../types/design-agents';
import type { ProjectDto } from '../../types/project';
import { TerminalViewport } from './TerminalViewport';

interface AgentTerminalPanelProps {
  project: ProjectDto;
  templateId: string | null;
  templateSectionKeys: string[];
  sectionId: string | null;
  sectionKey: string | null;
  sectionLabel: string | null;
  device: string;
  viewMode: string;
}

const AGENT_ORDER = ['claude', 'codex', 'antigravity', 'opencode'];

function sortAgents(agents: DesignAgentDto[]): DesignAgentDto[] {
  return [...agents].sort((a, b) => {
    const ai = AGENT_ORDER.indexOf(a.id);
    const bi = AGENT_ORDER.indexOf(b.id);
    return (ai === -1 ? 99 : ai) - (bi === -1 ? 99 : bi);
  });
}

export function AgentTerminalPanel({
  project,
  templateId,
  templateSectionKeys,
  sectionId,
  sectionKey,
  sectionLabel,
  device,
  viewMode,
}: AgentTerminalPanelProps) {
  const [open, setOpen] = useState(true);
  const [agents, setAgents] = useState<DesignAgentDto[]>([]);
  const [activeAgentId, setActiveAgentId] = useState('claude');
  const [sessions, setSessions] = useState<Record<string, AgentTerminalSessionDto>>({});
  const [exitedReasons, setExitedReasons] = useState<Record<string, string>>({});
  const [startingAgentId, setStartingAgentId] = useState<string | null>(null);
  const [loadingAgents, setLoadingAgents] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const sessionsRef = useRef(sessions);
  sessionsRef.current = sessions;
  const writersRef = useRef(new Map<string, (data: string) => void>());
  const pendingOutputRef = useRef(new Map<string, string>());

  useEffect(() => {
    let cancelled = false;
    setLoadingAgents(true);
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
        if (!cancelled) setError(parseCommandError(cause).message);
      })
      .finally(() => {
        if (!cancelled) setLoadingAgents(false);
      });
    return () => {
      cancelled = true;
    };
  }, []);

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

  const contextSummary = useMemo(() => {
    const parts = [
      `Plantilla: ${templateId ?? 'sin especificar'}`,
      `Sección: ${sectionLabel ?? sectionKey ?? 'ninguna'}`,
      `Vista: ${viewMode}`,
      `Dispositivo: ${device}`,
    ];
    return parts.join(' · ');
  }, [templateId, sectionLabel, sectionKey, viewMode, device]);

  async function startSession(agentId: string) {
    setStartingAgentId(agentId);
    setError(null);
    try {
      const previous = sessionsRef.current[agentId];
      if (previous) {
        await closeAgentTerminal(previous.sessionId).catch(() => undefined);
      }
      const session = await startAgentTerminal({
        projectId: project.id,
        agentId,
        templateId,
        sectionId,
        sectionKey,
        sectionLabel,
        templateSectionKeys,
        device,
        viewMode,
      });
      setSessions((current) => ({ ...current, [agentId]: session }));
      setExitedReasons((current) => {
        const next = { ...current };
        if (previous) delete next[previous.sessionId];
        return next;
      });
    } catch (cause) {
      setError(parseCommandError(cause).message);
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
  }

  return (
    <section
      aria-label="Terminal IA del proyecto"
      className="flex shrink-0 flex-col border-t border-slate-200 bg-white dark:border-slate-800 dark:bg-slate-900"
    >
      <header className="flex flex-wrap items-center justify-between gap-2 border-b border-slate-200 dark:border-slate-800 px-4 py-2">
        <div className="flex min-w-0 flex-wrap items-center gap-2 text-xs text-slate-600 dark:text-slate-300">
          <span className="inline-flex items-center gap-1.5 font-semibold text-slate-900 dark:text-slate-100">
            <SquareTerminal className="h-3.5 w-3.5 text-blue-600 dark:text-blue-400" />
            IA del proyecto · Terminal con contexto
          </span>
          <span className="rounded-full bg-slate-100 px-2 py-0.5 font-mono text-[10px] text-slate-600 dark:bg-slate-800 dark:text-slate-300">
            {templateId ?? 'template'}
          </span>
          <span className="max-w-[280px] truncate rounded-full bg-slate-100 px-2 py-0.5 text-[10px] text-slate-600 dark:bg-slate-800 dark:text-slate-300">
            {sectionLabel ?? sectionKey ?? 'Sin sección'}
          </span>
          <span className="hidden truncate text-[10px] text-slate-500 dark:text-slate-400 lg:inline">
            {contextSummary}
          </span>
        </div>
        <button
          type="button"
          onClick={() => setOpen((value) => !value)}
          aria-expanded={open}
          className="inline-flex items-center gap-1 rounded-lg border border-slate-300 px-2 py-1 text-[11px] font-medium text-slate-600 hover:bg-slate-50 dark:border-slate-700 dark:text-slate-300 dark:hover:bg-slate-800"
        >
          {open ? <ChevronDown className="h-3.5 w-3.5" /> : <ChevronUp className="h-3.5 w-3.5" />}
          {open ? 'Ocultar terminal' : 'Mostrar terminal'}
        </button>
      </header>

      <div className={open ? 'flex h-[300px] flex-col bg-[#0b1220]' : 'hidden'}>
          <div className="flex flex-wrap items-center justify-between gap-2 border-b border-slate-800 px-3 py-1.5">
            <div role="tablist" aria-label="Agentes de terminal" className="flex flex-wrap gap-1">
              {agents.map((agent) => {
                const selected = agent.id === activeAgent?.id;
                const session = sessions[agent.id];
                const exited = session ? Boolean(exitedReasons[session.sessionId]) : false;
                return (
                  <button
                    key={agent.id}
                    type="button"
                    role="tab"
                    aria-selected={selected}
                    onClick={() => setActiveAgentId(agent.id)}
                    className={`inline-flex items-center gap-1.5 rounded-md px-2.5 py-1 text-[11px] font-medium transition ${
                      selected
                        ? 'bg-slate-700 text-white'
                        : 'text-slate-400 hover:bg-slate-800 hover:text-slate-200'
                    }`}
                  >
                    <Circle
                      className={`h-2 w-2 ${
                        !agent.available
                          ? 'fill-slate-600 text-slate-600'
                          : session && !exited
                            ? 'fill-emerald-400 text-emerald-400'
                            : 'fill-sky-400 text-sky-400'
                      }`}
                    />
                    {agent.name}
                    {!agent.available && (
                      <span className="text-[10px] font-normal text-slate-500">no instalado</span>
                    )}
                    {session && !exited && (
                      <span className="text-[10px] font-normal text-emerald-300">activa</span>
                    )}
                    {session && exited && (
                      <span className="text-[10px] font-normal text-amber-300">finalizó</span>
                    )}
                  </button>
                );
              })}
            </div>
            {activeAgent && (
              <div className="flex flex-wrap items-center gap-1.5">
                {!activeSession && (
                  <button
                    type="button"
                    disabled={!activeAgent.available || startingAgentId === activeAgent.id || loadingAgents}
                    onClick={() => void startSession(activeAgent.id)}
                    className="inline-flex items-center gap-1.5 rounded-lg bg-blue-600 px-2.5 py-1 text-[11px] font-medium text-white hover:bg-blue-700 disabled:opacity-50"
                  >
                    <Terminal className="h-3.5 w-3.5" />
                    {startingAgentId === activeAgent.id
                      ? 'Abriendo terminal...'
                      : `Abrir terminal con ${activeAgent.name}`}
                  </button>
                )}
                {activeSession && (
                  <>
                    <button
                      type="button"
                      disabled={!activeAgent.available || startingAgentId === activeAgent.id}
                      onClick={() => void startSession(activeAgent.id)}
                      title="Cerrar esta terminal y abrir una sesión nueva con el contexto actual"
                      className="inline-flex items-center gap-1 rounded-lg border border-slate-600 px-2 py-1 text-[11px] font-medium text-slate-200 hover:bg-slate-800 disabled:opacity-50"
                    >
                      <Plus className="h-3.5 w-3.5" />
                      {activeExited ? 'Reabrir terminal' : 'Nueva sesión'}
                    </button>
                    <button
                      type="button"
                      onClick={() => void closeSession(activeAgent.id)}
                      className="inline-flex items-center gap-1 rounded-lg border border-slate-700 px-2 py-1 text-[11px] font-medium text-slate-300 hover:bg-slate-800"
                    >
                      <X className="h-3.5 w-3.5" />
                      Cerrar
                    </button>
                  </>
                )}
              </div>
            )}
          </div>

          {error && (
            <p role="alert" className="border-b border-red-900 bg-red-950/50 px-3 py-2 text-xs text-red-200">
              {error}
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
                  className={`min-h-0 flex-1 ${selected ? 'block' : 'hidden'}`}
                  role="tabpanel"
                  aria-label={`Terminal de ${agent.name}`}
                >
                  <TerminalViewport
                    sessionId={session.sessionId}
                    active={selected}
                    registerWriter={registerWriter}
                  />
                </div>
              );
            })}
            {activeAgent && !activeSession && (
              <div className="flex h-full flex-col items-center justify-center gap-2 px-6 text-center text-xs text-slate-400">
                <p className="max-w-2xl">
                  Abre una terminal independiente para <strong className="text-slate-200">{activeAgent.name}</strong>.
                  Se ejecutará en <code className="rounded bg-slate-800 px-1 py-0.5 text-slate-200">{project.themePath}</code>
                  {' '}y recibirá un archivo de contexto con la página activa, la sección seleccionada, los tokens del proyecto, el contexto visual, el lienzo de diseño y las reglas de movimiento con GSAP.
                </p>
                <p className="text-[11px] text-slate-500">
                  Cada agente tiene su propia sesión PTY: puedes abrir Claude, Codex, Antigravity y OpenCode Go por separado y cambiar entre ellos sin cerrar los demás.
                </p>
              </div>
            )}
            {activeSession && (
              <p
                title={activeSession.contextPath}
                className="border-t border-slate-800 px-3 py-1 font-mono text-[10px] text-slate-500"
              >
                cwd: {project.themePath} · contexto: {activeSession.contextPath}
              </p>
            )}
          </div>
      </div>
    </section>
  );
}
