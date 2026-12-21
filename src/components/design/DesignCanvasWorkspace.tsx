import { useEffect, useMemo, useRef, useState, type CSSProperties, type PointerEvent as ReactPointerEvent } from 'react';
import {
  ArrowLeft, Copy, Frame, Image as ImageIcon, Layers, Minus, MousePointer2, Palette, Plus, Redo2,
  Save, Sparkles, Square, Trash2, Type, Undo2,
} from 'lucide-react';

import { loadDesignDocument, saveDesignDocument } from '../../lib/design-ipc';
import { DesignAgentsPanel } from './DesignAgentsPanel';
import { DesignContextPanel } from './DesignContextPanel';
import { parseCommandError } from '../../lib/tauri';
import type { ProjectDto } from '../../types/project';
import type { DesignDocument, DesignFrame, DesignNode, DesignNodeKind } from '../../types/design';

interface DesignCanvasWorkspaceProps { project: ProjectDto; onBack: () => void; }

type DragState =
  | { type: 'node'; id: string; startX: number; startY: number; origX: number; origY: number; zoom: number; snapshot: DesignDocument }
  | { type: 'resize'; id: string; startX: number; startY: number; origWidth: number; origHeight: number; zoom: number; snapshot: DesignDocument }
  | { type: 'frame'; id: string; startX: number; startY: number; origX: number; origY: number; zoom: number; snapshot: DesignDocument }
  | { type: 'pan'; startX: number; startY: number; origPanX: number; origPanY: number };

const NODE_DEFAULTS: Record<DesignNodeKind, Omit<DesignNode, 'id' | 'frameId' | 'x' | 'y'>> = {
  rect: { kind: 'rect', name: 'Rectángulo', width: 220, height: 130, background: '#e2e8f0', radius: 8 },
  text: { kind: 'text', name: 'Texto', width: 280, height: 48, content: 'Texto de ejemplo', color: '#0f172a', fontSize: 24, fontWeight: '600', textAlign: 'left' },
  button: { kind: 'button', name: 'Botón', width: 180, height: 48, content: 'Comprar ahora', background: '#2563eb', color: '#ffffff', fontSize: 14, fontWeight: '600', textAlign: 'center', radius: 10 },
  image: { kind: 'image', name: 'Imagen', width: 260, height: 170, background: '#cbd5e1', radius: 8, imageUrl: '' },
  container: { kind: 'container', name: 'Contenedor', width: 320, height: 200, background: '#f8fafc', borderColor: '#cbd5e1', borderWidth: 1, radius: 12 },
};
const FRAME_DEFAULTS = { desktop: { width: 1440, height: 900, label: 'Escritorio' }, mobile: { width: 390, height: 844, label: 'Móvil' } } as const;

function makeId(prefix: string): string {
  return `${prefix}-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 8)}`;
}
function clampZoom(value: number): number { return Math.min(2, Math.max(0.25, Number(value.toFixed(2)))); }
function nodeTextStyle(node: DesignNode): CSSProperties {
  const isButton = node.kind === 'button';
  const align = node.textAlign ?? (isButton ? 'center' : 'left');
  return {
    display: 'flex', alignItems: isButton ? 'center' : 'flex-start',
    justifyContent: align === 'center' ? 'center' : align === 'right' ? 'flex-end' : 'flex-start',
    color: node.color ?? '#0f172a', fontSize: `${node.fontSize ?? 16}px`, fontWeight: node.fontWeight ?? '400',
    textAlign: align, padding: isButton ? '0 12px' : '4px 6px', overflow: 'hidden', wordBreak: 'break-word',
  };
}
function nodeBoxStyle(node: DesignNode): CSSProperties {
  return {
    position: 'absolute', left: node.x, top: node.y, width: node.width, height: node.height,
    background: node.background ?? 'transparent', borderRadius: node.radius ?? 0,
    border: node.borderWidth ? `${node.borderWidth}px solid ${node.borderColor ?? '#cbd5e1'}` : undefined,
    opacity: node.opacity ?? 1, boxSizing: 'border-box', cursor: 'move',
  };
}

export function DesignCanvasWorkspace({ project, onBack }: DesignCanvasWorkspaceProps) {
  const [doc, setDoc] = useState<DesignDocument | null>(null);
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [selectedFrameId, setSelectedFrameId] = useState<string | null>(null);
  const [selectedNodeId, setSelectedNodeId] = useState<string | null>(null);
  const [zoom, setZoom] = useState(0.6);
  const [pan, setPan] = useState({ x: 40, y: 60 });
  const [past, setPast] = useState<DesignDocument[]>([]);
  const [future, setFuture] = useState<DesignDocument[]>([]);
  const [agentsOpen, setAgentsOpen] = useState(false);
  const [contextOpen, setContextOpen] = useState(false);
  const dragRef = useRef<DragState | null>(null);

  useEffect(() => {
    let cancelled = false;
    setLoading(true); setError(null); setNotice(null);
    loadDesignDocument(project.id).then((result) => {
      if (cancelled) return;
      setDoc(result); setPast([]); setFuture([]);
      setSelectedFrameId(result.frames[0]?.id ?? null); setSelectedNodeId(null);
    }).catch((cause) => { if (!cancelled) setError(parseCommandError(cause).message); })
      .finally(() => { if (!cancelled) setLoading(false); });
    return () => { cancelled = true; };
  }, [project.id]);

  const frames = doc?.frames ?? [];
  const selectedFrame = frames.find((frame) => frame.id === selectedFrameId) ?? frames[0] ?? null;
  const frameNodes = useMemo(() => (doc ? doc.nodes.filter((node) => node.frameId === selectedFrame?.id) : []), [doc, selectedFrame?.id]);
  const selectedNode = doc?.nodes.find((node) => node.id === selectedNodeId) ?? null;

  function commitDocument(next: DesignDocument) {
    if (!doc) return;
    setPast((items) => [...items.slice(-49), doc]); setFuture([]); setDoc(next); setNotice(null);
  }
  function updateDocument(updater: (current: DesignDocument) => DesignDocument) {
    setDoc((current) => (current ? updater(current) : current)); setNotice(null);
  }
  function handleUndo() {
    if (!doc || past.length === 0) return;
    const previous = past[past.length - 1]; setPast(past.slice(0, -1)); setFuture([doc, ...future]); setDoc(previous);
  }
  function handleRedo() {
    if (!doc || future.length === 0) return;
    const next = future[0]; setFuture(future.slice(1)); setPast([...past, doc]); setDoc(next);
  }

  function addFrame(kind: 'desktop' | 'mobile') {
    if (!doc) return;
    const defaults = FRAME_DEFAULTS[kind];
    const maxX = frames.reduce((max, frame) => Math.max(max, frame.x + frame.width), 0);
    const count = frames.filter((frame) => frame.kind === kind).length;
    const frame: DesignFrame = {
      id: makeId('frame'), name: `Página ${frames.length + 1} — ${defaults.label}${count > 0 ? ` ${count + 1}` : ''}`,
      kind, x: frames.length === 0 ? 80 : maxX + 120, y: 80, width: defaults.width, height: defaults.height, background: '#ffffff',
    };
    commitDocument({ ...doc, frames: [...doc.frames, frame] }); setSelectedFrameId(frame.id); setSelectedNodeId(null);
  }
  function addNode(kind: DesignNodeKind) {
    if (!doc || !selectedFrame) return;
    const offset = (frameNodes.length % 6) * 24;
    const node: DesignNode = { ...NODE_DEFAULTS[kind], id: makeId('node'), frameId: selectedFrame.id, x: 48 + offset, y: 48 + offset };
    commitDocument({ ...doc, nodes: [...doc.nodes, node] }); setSelectedNodeId(node.id);
  }
  function duplicateSelectedFrame() {
    if (!doc || !selectedFrame) return;
    const newFrameId = makeId('frame');
    const frameCopy: DesignFrame = { ...selectedFrame, id: newFrameId, name: `${selectedFrame.name} copia`, x: selectedFrame.x + selectedFrame.width + 120 };
    const nodeCopies = frameNodes.map((node) => ({ ...node, id: makeId('node'), frameId: newFrameId }));
    commitDocument({ ...doc, frames: [...doc.frames, frameCopy], nodes: [...doc.nodes, ...nodeCopies] });
    setSelectedFrameId(newFrameId); setSelectedNodeId(null);
  }
  function deleteSelectedFrame() {
    if (!doc || !selectedFrame) return;
    if (doc.frames.length <= 1) { setError('El diseño debe conservar al menos un frame.'); return; }
    const remaining = doc.frames.filter((frame) => frame.id !== selectedFrame.id);
    commitDocument({ ...doc, frames: remaining, nodes: doc.nodes.filter((node) => node.frameId !== selectedFrame.id) });
    setSelectedFrameId(remaining[0]?.id ?? null); setSelectedNodeId(null);
  }
  function deleteSelectedNode() {
    if (!doc || !selectedNode) return;
    commitDocument({ ...doc, nodes: doc.nodes.filter((node) => node.id !== selectedNode.id) }); setSelectedNodeId(null);
  }
  function updateSelectedNode(patch: Partial<DesignNode>) {
    if (!selectedNode) return;
    updateDocument((current) => ({ ...current, nodes: current.nodes.map((node) => node.id === selectedNode.id ? { ...node, ...patch } : node) }));
  }
  function updateSelectedFrame(patch: Partial<DesignFrame>) {
    if (!selectedFrame) return;
    updateDocument((current) => ({ ...current, frames: current.frames.map((frame) => frame.id === selectedFrame.id ? { ...frame, ...patch } : frame) }));
  }

  function beginNodeDrag(event: ReactPointerEvent<HTMLDivElement>, node: DesignNode) {
    if (!doc) return;
    event.stopPropagation(); setSelectedFrameId(node.frameId); setSelectedNodeId(node.id);
    dragRef.current = { type: 'node', id: node.id, startX: event.clientX, startY: event.clientY, origX: node.x, origY: node.y, zoom, snapshot: doc };
    event.currentTarget.setPointerCapture?.(event.pointerId);
  }
  function moveNodeDrag(event: ReactPointerEvent<HTMLDivElement>) {
    const drag = dragRef.current; if (!drag || drag.type !== 'node') return;
    const dx = (event.clientX - drag.startX) / drag.zoom, dy = (event.clientY - drag.startY) / drag.zoom;
    updateDocument((current) => ({ ...current, nodes: current.nodes.map((node) => node.id === drag.id ? { ...node, x: Math.max(0, Math.round(drag.origX + dx)), y: Math.max(0, Math.round(drag.origY + dy)) } : node) }));
  }
  function beginResize(event: ReactPointerEvent<HTMLDivElement>, node: DesignNode) {
    if (!doc) return;
    event.stopPropagation(); setSelectedNodeId(node.id);
    dragRef.current = { type: 'resize', id: node.id, startX: event.clientX, startY: event.clientY, origWidth: node.width, origHeight: node.height, zoom, snapshot: doc };
    event.currentTarget.setPointerCapture?.(event.pointerId);
  }
  function moveResize(event: ReactPointerEvent<HTMLDivElement>) {
    const drag = dragRef.current; if (!drag || drag.type !== 'resize') return;
    const dx = (event.clientX - drag.startX) / drag.zoom, dy = (event.clientY - drag.startY) / drag.zoom;
    updateDocument((current) => ({ ...current, nodes: current.nodes.map((node) => node.id === drag.id ? { ...node, width: Math.max(16, Math.round(drag.origWidth + dx)), height: Math.max(16, Math.round(drag.origHeight + dy)) } : node) }));
  }
  function finishDrag() {
    const drag = dragRef.current; if (!drag) return;
    if ('snapshot' in drag) { setPast((items) => [...items.slice(-49), drag.snapshot]); setFuture([]); }
    dragRef.current = null;
  }
  function beginFrameDrag(event: ReactPointerEvent<HTMLDivElement>, frame: DesignFrame) {
    if (!doc || event.target !== event.currentTarget) return;
    event.stopPropagation(); setSelectedFrameId(frame.id); setSelectedNodeId(null);
    dragRef.current = { type: 'frame', id: frame.id, startX: event.clientX, startY: event.clientY, origX: frame.x, origY: frame.y, zoom, snapshot: doc };
    event.currentTarget.setPointerCapture?.(event.pointerId);
  }
  function moveFrameDrag(event: ReactPointerEvent<HTMLDivElement>) {
    const drag = dragRef.current; if (!drag || drag.type !== 'frame') return;
    const dx = (event.clientX - drag.startX) / drag.zoom, dy = (event.clientY - drag.startY) / drag.zoom;
    updateDocument((current) => ({ ...current, frames: current.frames.map((frame) => frame.id === drag.id ? { ...frame, x: Math.round(drag.origX + dx), y: Math.round(drag.origY + dy) } : frame) }));
  }
  function beginPan(event: ReactPointerEvent<HTMLDivElement>) {
    if (event.target !== event.currentTarget) return;
    setSelectedNodeId(null);
    dragRef.current = { type: 'pan', startX: event.clientX, startY: event.clientY, origPanX: pan.x, origPanY: pan.y };
    event.currentTarget.setPointerCapture?.(event.pointerId);
  }
  function movePan(event: ReactPointerEvent<HTMLDivElement>) {
    const drag = dragRef.current; if (!drag || drag.type !== 'pan') return;
    setPan({ x: drag.origPanX + (event.clientX - drag.startX), y: drag.origPanY + (event.clientY - drag.startY) });
  }

  async function applyAgentDocument(nextDocument: DesignDocument) {
    if (!doc) return;
    setPast((items) => [...items.slice(-49), doc]);
    setFuture([]);
    setDoc(nextDocument);
    setSelectedFrameId(nextDocument.frames[0]?.id ?? null);
    setSelectedNodeId(null);
    setNotice('Propuesta aplicada al lienzo. Guardando...');
    try {
      const saved = await saveDesignDocument({ projectId: project.id, document: nextDocument });
      setDoc(saved);
      setNotice('Propuesta aplicada y guardada en el lienzo.');
    } catch (cause) {
      const message = parseCommandError(cause).message;
      setError(message);
      throw new Error(message);
    }
  }

  async function handleSave() {
    if (!doc) return;
    setSaving(true); setError(null);
    try {
      const saved = await saveDesignDocument({ projectId: project.id, document: doc });
      setDoc(saved); setNotice('Diseño guardado.');
    } catch (cause) { setError(parseCommandError(cause).message); } finally { setSaving(false); }
  }

  if (loading) return <div className="flex h-full items-center justify-center text-sm text-slate-500 dark:text-slate-400">Cargando lienzo de diseño...</div>;
  if (!doc) return (
    <div className="flex h-full flex-col items-center justify-center gap-3 p-6 text-sm text-slate-600 dark:text-slate-400">
      <p role="alert">{error ?? 'No se pudo cargar el diseño.'}</p>
      <button type="button" onClick={onBack} className="rounded-lg border border-slate-300 dark:border-slate-700 px-3 py-1.5 text-xs font-medium">Volver a proyectos</button>
    </div>
  );

  return (
    <div className="flex h-full min-h-0 flex-col">
      <header className="flex flex-wrap items-center justify-between gap-3 border-b border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900 px-4 py-2.5">
        <div className="flex min-w-0 items-center gap-3">
          <button type="button" onClick={onBack} className="inline-flex items-center gap-1.5 rounded-lg border border-slate-300 dark:border-slate-700 px-3 py-1.5 text-xs font-medium text-slate-700 dark:text-slate-300 hover:bg-slate-50 dark:hover:bg-slate-800">
            <ArrowLeft className="h-3.5 w-3.5" /> Proyectos
          </button>
          <div className="min-w-0">
            <div className="flex items-center gap-2">
              <h2 className="text-sm font-semibold text-slate-900 dark:text-slate-100">Diseño · {project.name}</h2>
              <span className="rounded-full bg-slate-100 dark:bg-slate-800 px-2 py-0.5 text-[11px] font-medium text-slate-600 dark:text-slate-400">
                {project.platform === 'shopify' ? 'Shopify' : 'Tiendanube'}
              </span>
            </div>
            <input aria-label="Nombre del diseño" value={doc.name} onChange={(event) => updateDocument((current) => ({ ...current, name: event.target.value }))}
              className="mt-0.5 w-64 rounded border border-transparent px-1 py-0.5 text-xs text-slate-600 dark:text-slate-400 hover:border-slate-200 dark:hover:border-slate-700 focus:border-blue-500 focus:outline-none" />
          </div>
        </div>
        <div className="flex flex-wrap items-center gap-2">
          <button type="button" aria-label="Deshacer" disabled={past.length === 0} onClick={handleUndo} className="rounded-lg border border-slate-300 dark:border-slate-700 p-1.5 text-slate-700 dark:text-slate-300 hover:bg-slate-50 dark:hover:bg-slate-800 disabled:opacity-40"><Undo2 className="h-4 w-4" /></button>
          <button type="button" aria-label="Rehacer" disabled={future.length === 0} onClick={handleRedo} className="rounded-lg border border-slate-300 dark:border-slate-700 p-1.5 text-slate-700 dark:text-slate-300 hover:bg-slate-50 dark:hover:bg-slate-800 disabled:opacity-40"><Redo2 className="h-4 w-4" /></button>
          <div className="inline-flex items-center gap-1 rounded-lg border border-slate-300 dark:border-slate-700 bg-white dark:bg-slate-900 px-1 py-1 text-xs">
            <button type="button" aria-label="Reducir zoom" onClick={() => setZoom((value) => clampZoom(value - 0.1))} className="rounded p-1 hover:bg-slate-100 dark:hover:bg-slate-800"><Minus className="h-3.5 w-3.5" /></button>
            <span className="w-10 text-center tabular-nums text-slate-600 dark:text-slate-400">{Math.round(zoom * 100)}%</span>
            <button type="button" aria-label="Aumentar zoom" onClick={() => setZoom((value) => clampZoom(value + 0.1))} className="rounded p-1 hover:bg-slate-100 dark:hover:bg-slate-800"><Plus className="h-3.5 w-3.5" /></button>
            <button type="button" onClick={() => { setZoom(0.6); setPan({ x: 40, y: 60 }); }} className="ml-1 rounded px-1.5 py-1 text-[11px] font-medium text-slate-600 dark:text-slate-400 hover:bg-slate-100 dark:hover:bg-slate-800">Centrar</button>
          </div>
          <button type="button" onClick={() => setContextOpen(true)} className="inline-flex items-center gap-1.5 rounded-lg border border-slate-300 dark:border-slate-700 px-3 py-1.5 text-xs font-medium text-slate-700 dark:text-slate-300 hover:bg-slate-50 dark:hover:bg-slate-800">
            <Palette className="h-3.5 w-3.5" /> Contexto del proyecto
          </button>
          <button type="button" onClick={() => setAgentsOpen(true)} className="inline-flex items-center gap-1.5 rounded-lg border border-violet-300 dark:border-violet-800 bg-violet-50 dark:bg-violet-950/40 px-3 py-1.5 text-xs font-medium text-violet-800 dark:text-violet-200 hover:bg-violet-100 dark:hover:bg-violet-950/60">
            <Sparkles className="h-3.5 w-3.5" /> Agentes IA
          </button>
          <button type="button" disabled={saving} onClick={() => void handleSave()} className="inline-flex items-center gap-1.5 rounded-lg bg-blue-600 px-3 py-1.5 text-xs font-medium text-white hover:bg-blue-700 dark:hover:bg-blue-600 disabled:opacity-50">
            <Save className="h-3.5 w-3.5" /> {saving ? 'Guardando...' : 'Guardar diseño'}
          </button>
        </div>
      </header>

      {error && <p role="alert" className="border-b border-red-200 dark:border-red-900 bg-red-50 dark:bg-red-950/40 px-4 py-2 text-xs text-red-700 dark:text-red-300">{error}</p>}
      {notice && <p role="status" className="border-b border-emerald-200 dark:border-emerald-900 bg-emerald-50 dark:bg-emerald-950/40 px-4 py-2 text-xs text-emerald-700 dark:text-emerald-300">{notice}</p>}

      <div className="flex min-h-0 flex-1">
        <aside className="flex w-64 shrink-0 flex-col overflow-y-auto border-r border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900">
          <section className="border-b border-slate-200 dark:border-slate-800 p-3">
            <h3 className="mb-2 flex items-center gap-1.5 text-xs font-semibold uppercase tracking-wide text-slate-500 dark:text-slate-400"><Frame className="h-3.5 w-3.5" /> Páginas</h3>
            <div className="mb-2 grid grid-cols-2 gap-1.5">
              <button type="button" onClick={() => addFrame('desktop')} className="rounded-lg border border-slate-300 dark:border-slate-700 px-2 py-1.5 text-[11px] font-medium text-slate-700 dark:text-slate-300 hover:bg-slate-50 dark:hover:bg-slate-800">+ Desktop</button>
              <button type="button" onClick={() => addFrame('mobile')} className="rounded-lg border border-slate-300 dark:border-slate-700 px-2 py-1.5 text-[11px] font-medium text-slate-700 dark:text-slate-300 hover:bg-slate-50 dark:hover:bg-slate-800">+ Mobile</button>
            </div>
            <div className="space-y-1">
              {frames.map((frame) => (
                <button key={frame.id} type="button" onClick={() => { setSelectedFrameId(frame.id); setSelectedNodeId(null); }}
                  className={`w-full rounded-lg px-2.5 py-2 text-left text-xs ${selectedFrame?.id === frame.id ? 'bg-blue-50 dark:bg-blue-950/40 font-semibold text-blue-800 dark:text-blue-200' : 'text-slate-700 dark:text-slate-300 hover:bg-slate-50 dark:hover:bg-slate-800'}`}>
                  <span className="block truncate">{frame.name}</span>
                  <span className="text-[10px] font-normal text-slate-500 dark:text-slate-400">{frame.width} × {frame.height}</span>
                </button>
              ))}
            </div>
          </section>
          <section className="flex-1 p-3">
            <h3 className="mb-2 flex items-center gap-1.5 text-xs font-semibold uppercase tracking-wide text-slate-500 dark:text-slate-400"><Layers className="h-3.5 w-3.5" /> Capas</h3>
            {frameNodes.length === 0 ? <p className="text-xs text-slate-500 dark:text-slate-400">Sin capas en este frame.</p> : (
              <div className="space-y-1">
                {frameNodes.map((node) => (
                  <div key={node.id} className={`flex items-center justify-between gap-1 rounded-lg px-2 py-1.5 text-xs ${selectedNode?.id === node.id ? 'bg-blue-50 dark:bg-blue-950/40 font-semibold text-blue-800 dark:text-blue-200' : 'text-slate-700 dark:text-slate-300 hover:bg-slate-50 dark:hover:bg-slate-800'}`}>
                    <button type="button" onClick={() => setSelectedNodeId(node.id)} className="min-w-0 flex-1 truncate text-left">{node.name}</button>
                    <button type="button" aria-label={`Eliminar ${node.name}`} onClick={() => { if (!doc) return; commitDocument({ ...doc, nodes: doc.nodes.filter((item) => item.id !== node.id) }); if (selectedNodeId === node.id) setSelectedNodeId(null); }} className="rounded p-1 text-slate-400 dark:text-slate-500 hover:bg-red-50 dark:hover:bg-red-950/40 hover:text-red-600 dark:hover:text-red-400"><Trash2 className="h-3 w-3" /></button>
                  </div>
                ))}
              </div>
            )}
          </section>
        </aside>

        <main className="flex min-h-0 min-w-0 flex-1 flex-col bg-slate-100 dark:bg-slate-800">
          <div className="flex flex-wrap items-center gap-2 border-b border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900 px-3 py-2">
            <span className="flex items-center gap-1.5 text-xs font-medium text-slate-500 dark:text-slate-400"><MousePointer2 className="h-3.5 w-3.5" /> Insertar</span>
            {([['container', 'Contenedor', Square], ['text', 'Texto', Type], ['button', 'Botón', Square], ['rect', 'Rectángulo', Square], ['image', 'Imagen', ImageIcon]] as const).map(([kind, label, Icon]) => (
              <button key={kind} type="button" aria-label={`Agregar ${label.toLowerCase()}`} onClick={() => addNode(kind)}
                className="inline-flex items-center gap-1.5 rounded-lg border border-slate-300 dark:border-slate-700 px-2.5 py-1.5 text-xs font-medium text-slate-700 dark:text-slate-300 hover:bg-slate-50 dark:hover:bg-slate-800">
                <Icon className="h-3.5 w-3.5" /> {label}
              </button>
            ))}
          </div>
          <div className="relative min-h-0 flex-1 cursor-grab overflow-hidden bg-slate-100 dark:bg-slate-800 [background-image:radial-gradient(#cbd5e1_1px,transparent_1px)] [background-size:20px_20px] active:cursor-grabbing"
            onPointerDown={beginPan} onPointerMove={movePan} onPointerUp={finishDrag} onPointerCancel={finishDrag}>
            <div className="absolute left-0 top-0" style={{ transform: `translate(${pan.x}px, ${pan.y}px) scale(${zoom})`, transformOrigin: 'top left' }}>
              {frames.map((frame) => (
                <div key={frame.id} data-design-frame={frame.id}
                  className={`absolute shadow-sm ${selectedFrame?.id === frame.id ? 'ring-2 ring-blue-500' : 'ring-1 ring-slate-200 dark:ring-slate-700'}`}
                  style={{ left: frame.x, top: frame.y, width: frame.width, height: frame.height, background: frame.background }}
                  onPointerDown={(event) => beginFrameDrag(event, frame)} onPointerMove={moveFrameDrag} onPointerUp={finishDrag} onPointerCancel={finishDrag}>
                  <span className="pointer-events-none absolute -top-6 left-0 whitespace-nowrap rounded bg-slate-900/80 dark:bg-black/80 px-1.5 py-0.5 text-[11px] text-white">{frame.name} · {frame.width}×{frame.height}</span>
                  {doc.nodes.filter((node) => node.frameId === frame.id).map((node) => (
                    <div key={node.id} data-design-node={node.id} style={nodeBoxStyle(node)} className={selectedNode?.id === node.id ? 'outline outline-2 outline-blue-500' : ''}
                      onPointerDown={(event) => beginNodeDrag(event, node)} onPointerMove={moveNodeDrag} onPointerUp={finishDrag} onPointerCancel={finishDrag}>
                      {node.kind === 'image' ? (node.imageUrl ? <img src={node.imageUrl} alt={node.name} className="h-full w-full rounded-[inherit] object-cover" /> : <div style={nodeTextStyle(node)} className="h-full w-full items-center justify-center">Imagen</div>)
                        : node.kind === 'text' || node.kind === 'button' ? <div style={nodeTextStyle(node)} className="h-full w-full">{node.content || ''}</div>
                        : node.kind === 'container' ? <div style={nodeTextStyle(node)} className="h-full w-full opacity-60">{node.content || ''}</div> : null}
                      {selectedNode?.id === node.id && (
                        <div role="button" aria-label="Redimensionar capa" className="absolute -bottom-1.5 -right-1.5 h-3 w-3 cursor-nwse-resize rounded-sm border border-white bg-blue-600"
                          onPointerDown={(event) => beginResize(event, node)} onPointerMove={moveResize} onPointerUp={finishDrag} onPointerCancel={finishDrag} />
                      )}
                    </div>
                  ))}
                </div>
              ))}
            </div>
          </div>
        </main>

        <aside className="w-80 shrink-0 overflow-y-auto border-l border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900 p-4">
          <h3 className="mb-3 text-xs font-semibold uppercase tracking-wide text-slate-500 dark:text-slate-400">Propiedades</h3>
          {selectedNode ? (
            <div className="space-y-3 text-xs text-slate-700 dark:text-slate-300">
              <p className="rounded-lg bg-slate-50 dark:bg-slate-950 px-2.5 py-2 font-medium text-slate-800 dark:text-slate-200">Capa · {selectedNode.kind}</p>
              <label className="block">Nombre<input aria-label="Nombre de la capa" value={selectedNode.name} onChange={(event) => updateSelectedNode({ name: event.target.value })} className="mt-1 w-full rounded-lg border border-slate-300 dark:border-slate-700 px-2.5 py-1.5 text-xs text-slate-900 dark:text-slate-100" /></label>
              {(selectedNode.kind === 'text' || selectedNode.kind === 'button' || selectedNode.kind === 'container') && (
                <label className="block">Contenido<textarea aria-label="Contenido" rows={2} value={selectedNode.content ?? ''} onChange={(event) => updateSelectedNode({ content: event.target.value })} className="mt-1 w-full rounded-lg border border-slate-300 dark:border-slate-700 px-2.5 py-1.5 text-xs text-slate-900 dark:text-slate-100" /></label>
              )}
              {selectedNode.kind === 'image' && (
                <label className="block">URL de imagen<input aria-label="URL de imagen" value={selectedNode.imageUrl ?? ''} onChange={(event) => updateSelectedNode({ imageUrl: event.target.value })} placeholder="https://..." className="mt-1 w-full rounded-lg border border-slate-300 dark:border-slate-700 px-2.5 py-1.5 text-xs text-slate-900 dark:text-slate-100" /></label>
              )}
              <div className="grid grid-cols-2 gap-2">
                {([['x', 'X', selectedNode.x, (value: number) => updateSelectedNode({ x: value })], ['y', 'Y', selectedNode.y, (value: number) => updateSelectedNode({ y: value })], ['w', 'Ancho', selectedNode.width, (value: number) => updateSelectedNode({ width: Math.max(1, value) })], ['h', 'Alto', selectedNode.height, (value: number) => updateSelectedNode({ height: Math.max(1, value) })]] as const).map(([key, label, value, onChange]) => (
                  <label key={key} className="block">{label}<input type="number" aria-label={label} value={Math.round(value)} onChange={(event) => { const parsed = Number(event.target.value); if (Number.isFinite(parsed)) onChange(parsed); }} className="mt-1 w-full rounded-lg border border-slate-300 dark:border-slate-700 px-2 py-1.5 text-xs text-slate-900 dark:text-slate-100" /></label>
                ))}
              </div>
              <div className="grid grid-cols-2 gap-2">
                <label className="block">Fondo<input aria-label="Fondo" value={selectedNode.background ?? ''} placeholder="#ffffff" onChange={(event) => updateSelectedNode({ background: event.target.value || null })} className="mt-1 w-full rounded-lg border border-slate-300 dark:border-slate-700 px-2 py-1.5 font-mono text-xs text-slate-900 dark:text-slate-100" /></label>
                <label className="block">Color texto<input aria-label="Color de texto" value={selectedNode.color ?? ''} placeholder="#0f172a" onChange={(event) => updateSelectedNode({ color: event.target.value || null })} className="mt-1 w-full rounded-lg border border-slate-300 dark:border-slate-700 px-2 py-1.5 font-mono text-xs text-slate-900 dark:text-slate-100" /></label>
              </div>
              <div className="grid grid-cols-2 gap-2">
                <label className="block">Tamaño letra<input type="number" aria-label="Tamaño de letra" value={selectedNode.fontSize ?? 16} onChange={(event) => updateSelectedNode({ fontSize: Number(event.target.value) || 16 })} className="mt-1 w-full rounded-lg border border-slate-300 dark:border-slate-700 px-2 py-1.5 text-xs text-slate-900 dark:text-slate-100" /></label>
                <label className="block">Peso<select aria-label="Peso de letra" value={selectedNode.fontWeight ?? '400'} onChange={(event) => updateSelectedNode({ fontWeight: event.target.value })} className="mt-1 w-full rounded-lg border border-slate-300 dark:border-slate-700 px-2 py-1.5 text-xs text-slate-900 dark:text-slate-100">{['400', '500', '600', '700', '800'].map((weight) => <option key={weight} value={weight}>{weight}</option>)}</select></label>
              </div>
              <div className="grid grid-cols-2 gap-2">
                <label className="block">Radio<input type="number" aria-label="Radio" value={selectedNode.radius ?? 0} onChange={(event) => updateSelectedNode({ radius: Math.max(0, Number(event.target.value) || 0) })} className="mt-1 w-full rounded-lg border border-slate-300 dark:border-slate-700 px-2 py-1.5 text-xs text-slate-900 dark:text-slate-100" /></label>
                <label className="block">Opacidad<input type="number" step="0.1" min="0" max="1" aria-label="Opacidad" value={selectedNode.opacity ?? 1} onChange={(event) => { const value = Number(event.target.value); updateSelectedNode({ opacity: Number.isFinite(value) ? Math.min(1, Math.max(0, value)) : 1 }); }} className="mt-1 w-full rounded-lg border border-slate-300 dark:border-slate-700 px-2 py-1.5 text-xs text-slate-900 dark:text-slate-100" /></label>
              </div>
              <button type="button" onClick={deleteSelectedNode} className="inline-flex w-full items-center justify-center gap-1.5 rounded-lg border border-red-200 dark:border-red-900 px-3 py-2 text-xs font-medium text-red-700 dark:text-red-300 hover:bg-red-50 dark:hover:bg-red-950/40"><Trash2 className="h-3.5 w-3.5" /> Eliminar capa</button>
            </div>
          ) : selectedFrame ? (
            <div className="space-y-3 text-xs text-slate-700 dark:text-slate-300">
              <p className="rounded-lg bg-slate-50 dark:bg-slate-950 px-2.5 py-2 font-medium text-slate-800 dark:text-slate-200">Frame · {selectedFrame.kind}</p>
              <label className="block">Nombre<input aria-label="Nombre del frame" value={selectedFrame.name} onChange={(event) => updateSelectedFrame({ name: event.target.value })} className="mt-1 w-full rounded-lg border border-slate-300 dark:border-slate-700 px-2.5 py-1.5 text-xs text-slate-900 dark:text-slate-100" /></label>
              <div className="grid grid-cols-2 gap-2">
                <label className="block">Ancho<input type="number" aria-label="Ancho del frame" value={Math.round(selectedFrame.width)} onChange={(event) => updateSelectedFrame({ width: Math.max(1, Number(event.target.value) || 1) })} className="mt-1 w-full rounded-lg border border-slate-300 dark:border-slate-700 px-2 py-1.5 text-xs text-slate-900 dark:text-slate-100" /></label>
                <label className="block">Alto<input type="number" aria-label="Alto del frame" value={Math.round(selectedFrame.height)} onChange={(event) => updateSelectedFrame({ height: Math.max(1, Number(event.target.value) || 1) })} className="mt-1 w-full rounded-lg border border-slate-300 dark:border-slate-700 px-2 py-1.5 text-xs text-slate-900 dark:text-slate-100" /></label>
              </div>
              <label className="block">Fondo del frame<input aria-label="Fondo del frame" value={selectedFrame.background} onChange={(event) => updateSelectedFrame({ background: event.target.value })} className="mt-1 w-full rounded-lg border border-slate-300 dark:border-slate-700 px-2 py-1.5 font-mono text-xs text-slate-900 dark:text-slate-100" /></label>
              <div className="grid grid-cols-2 gap-2">
                <button type="button" onClick={duplicateSelectedFrame} className="inline-flex items-center justify-center gap-1.5 rounded-lg border border-slate-300 dark:border-slate-700 px-2 py-2 text-xs font-medium text-slate-700 dark:text-slate-300 hover:bg-slate-50 dark:hover:bg-slate-800"><Copy className="h-3.5 w-3.5" /> Duplicar</button>
                <button type="button" onClick={deleteSelectedFrame} className="inline-flex items-center justify-center gap-1.5 rounded-lg border border-red-200 dark:border-red-900 px-2 py-2 text-xs font-medium text-red-700 dark:text-red-300 hover:bg-red-50 dark:hover:bg-red-950/40"><Trash2 className="h-3.5 w-3.5" /> Eliminar</button>
              </div>
            </div>
          ) : <p className="text-xs text-slate-500 dark:text-slate-400">Selecciona un frame o una capa.</p>}
        </aside>
      </div>
      {agentsOpen && (
        <DesignAgentsPanel
          project={project}
          currentDocument={doc}
          onApplyDocument={applyAgentDocument}
          onClose={() => setAgentsOpen(false)}
        />
      )}
      {contextOpen && (
        <DesignContextPanel project={project} onClose={() => setContextOpen(false)} />
      )}
    </div>
  );
}
