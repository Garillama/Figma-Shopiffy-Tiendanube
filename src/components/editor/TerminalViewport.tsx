import { useCallback, useEffect, useRef } from 'react';
import { FitAddon } from '@xterm/addon-fit';
import { Terminal } from '@xterm/xterm';
import '@xterm/xterm/css/xterm.css';

import {
  resizeAgentTerminal,
  writeAgentTerminal,
} from '../../lib/agent-terminal-ipc';

interface TerminalViewportProps {
  sessionId: string;
  active: boolean;
  registerWriter: (sessionId: string, writer: ((data: string) => void) | null) => void;
}

export function TerminalViewport({
  sessionId,
  active,
  registerWriter,
}: TerminalViewportProps) {
  const containerRef = useRef<HTMLDivElement | null>(null);
  const terminalRef = useRef<Terminal | null>(null);
  const fitRef = useRef<FitAddon | null>(null);

  const fitIfVisible = useCallback(() => {
    const terminal = terminalRef.current;
    const fit = fitRef.current;
    const container = containerRef.current;
    if (!terminal || !fit || !container) return;
    if (container.clientWidth <= 0 || container.clientHeight <= 0) return;
    try {
      fit.fit();
      if (active) terminal.focus();
    } catch {
      // El contenedor puede estar oculto o redimensionándose.
    }
  }, [active]);

  useEffect(() => {
    const container = containerRef.current;
    if (!container) return;
    const terminal = new Terminal({
      convertEol: true,
      cursorBlink: true,
      fontSize: 12,
      fontFamily: 'ui-monospace, SFMono-Regular, Menlo, Consolas, monospace',
      scrollback: 5000,
      theme: {
        background: '#0b1220',
        foreground: '#e2e8f0',
        cursor: '#60a5fa',
        cursorAccent: '#0b1220',
        selectionBackground: '#334155',
        black: '#0b1220',
        red: '#f87171',
        green: '#4ade80',
        yellow: '#facc15',
        blue: '#60a5fa',
        magenta: '#c084fc',
        cyan: '#22d3ee',
        white: '#e2e8f0',
        brightBlack: '#64748b',
        brightRed: '#fca5a5',
        brightGreen: '#86efac',
        brightYellow: '#fde047',
        brightBlue: '#93c5fd',
        brightMagenta: '#d8b4fe',
        brightCyan: '#67e8f9',
        brightWhite: '#f8fafc',
      },
    });
    const fitAddon = new FitAddon();
    terminal.loadAddon(fitAddon);
    terminal.open(container);
    terminalRef.current = terminal;
    fitRef.current = fitAddon;
    registerWriter(sessionId, (data) => terminal.write(data));

    const dataDisposable = terminal.onData((data) => {
      void writeAgentTerminal(sessionId, data).catch(() => undefined);
    });
    const resizeDisposable = terminal.onResize(({ cols, rows }) => {
      void resizeAgentTerminal(sessionId, cols, rows).catch(() => undefined);
    });

    const observer =
      typeof ResizeObserver !== 'undefined'
        ? new ResizeObserver(() => fitIfVisible())
        : null;
    observer?.observe(container);
    fitIfVisible();

    return () => {
      registerWriter(sessionId, null);
      observer?.disconnect();
      dataDisposable.dispose();
      resizeDisposable.dispose();
      terminal.dispose();
      terminalRef.current = null;
      fitRef.current = null;
    };
    // registerWriter es estable; solo recreamos la terminal si cambia la sesión.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [sessionId]);

  useEffect(() => {
    if (active) {
      requestAnimationFrame(() => fitIfVisible());
    }
  }, [active, fitIfVisible]);

  return (
    <div
      ref={containerRef}
      data-agent-terminal={sessionId}
      className="h-full w-full px-2 py-1.5"
      aria-label="Terminal del agente"
    />
  );
}
