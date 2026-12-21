import { useEffect, useMemo, useState } from 'react';
import {
  ArrowLeft,
  ChevronRight,
  FileCode2,
  FolderOpen,
  Layers,
  Monitor,
  Palette,
  Smartphone,
  Store,
  TriangleAlert,
} from 'lucide-react';

import { inspectShopifyTheme } from '../../lib/shopify-ipc';
import { parseCommandError } from '../../lib/tauri';
import { PLATFORM_LABELS, type ProjectDto } from '../../types/project';
import type { ShopifyThemeInspectionDto } from '../../types/shopify';

interface EditorWorkspaceProps {
  project: ProjectDto;
  onBack: () => void;
  onOpenFolder: (id: string) => Promise<void>;
}

interface SectionItem {
  id: string;
  label: string;
  description: string;
  blocks: string[];
  schemaValid?: boolean;
  settingsCount?: number;
  blocksCount?: number;
}

const SECTIONS: SectionItem[] = [
  {
    id: 'announcement',
    label: 'Barra de anuncio',
    description: 'Mensaje promocional superior',
    blocks: ['Texto', 'Enlace'],
  },
  {
    id: 'hero',
    label: 'Hero principal',
    description: 'Título, subtítulo y botón',
    blocks: ['Título', 'Texto', 'Botón', 'Imagen'],
  },
  {
    id: 'featured',
    label: 'Productos destacados',
    description: 'Grid de 4 productos',
    blocks: ['Encabezado', 'Producto', 'Producto', 'Producto', 'Producto'],
  },
  {
    id: 'benefits',
    label: 'Beneficios',
    description: 'Envío, pagos y garantía',
    blocks: ['Envío', 'Pago seguro', 'Devoluciones'],
  },
  {
    id: 'footer',
    label: 'Footer',
    description: 'Enlaces y redes sociales',
    blocks: ['Menú', 'Redes', 'Copyright'],
  },
];

function buildPreviewHtml(project: ProjectDto, selectedSectionId: string): string {
  const accent = project.platform === 'shopify' ? '#15803d' : '#2563eb';
  const outline = (id: string) =>
    id === selectedSectionId ? `outline:3px solid ${accent};outline-offset:-3px;` : '';
  return `<!doctype html>
<html lang="es">
<head>
<meta charset="utf-8" />
<style>
  * { box-sizing: border-box; }
  body { margin: 0; font-family: Inter, system-ui, sans-serif; background: #f8fafc; color: #0f172a; }
  .announcement { background: ${accent}; color: white; text-align: center; padding: 8px 12px; font-size: 12px; ${outline('announcement')} }
  .nav { display: flex; align-items: center; justify-content: space-between; padding: 14px 24px; background: white; border-bottom: 1px solid #e2e8f0; }
  .brand { font-weight: 800; letter-spacing: -0.03em; }
  .nav-links { display: flex; gap: 16px; font-size: 12px; color: #475569; }
  .hero { display: grid; grid-template-columns: 1.1fr 0.9fr; gap: 24px; align-items: center; padding: 36px 24px; background: white; ${outline('hero')} }
  .eyebrow { color: ${accent}; font-size: 11px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.08em; }
  h1 { font-size: 32px; line-height: 1.05; margin: 8px 0; letter-spacing: -0.04em; }
  .hero p { color: #475569; font-size: 13px; line-height: 1.5; }
  .cta { display: inline-block; margin-top: 10px; background: ${accent}; color: white; border-radius: 999px; padding: 9px 18px; font-size: 12px; font-weight: 700; }
  .hero-art { height: 170px; border-radius: 18px; background: linear-gradient(135deg, ${accent}22, ${accent}66); display: flex; align-items: center; justify-content: center; color: ${accent}; font-weight: 700; }
  .section { padding: 28px 24px; }
  .section h2 { font-size: 18px; margin: 0 0 14px; }
  .grid { display: grid; grid-template-columns: repeat(4, 1fr); gap: 12px; ${outline('featured')} }
  .card { background: white; border: 1px solid #e2e8f0; border-radius: 12px; padding: 10px; }
  .thumb { height: 80px; border-radius: 8px; background: #e2e8f0; margin-bottom: 8px; }
  .card strong { display: block; font-size: 12px; }
  .card span { color: #64748b; font-size: 11px; }
  .benefits { display: grid; grid-template-columns: repeat(3, 1fr); gap: 12px; ${outline('benefits')} }
  .benefit { background: white; border: 1px solid #e2e8f0; border-radius: 12px; padding: 14px; font-size: 12px; font-weight: 600; }
  footer { padding: 22px 24px; background: #0f172a; color: #cbd5e1; font-size: 11px; display: flex; justify-content: space-between; ${outline('footer')} }
</style>
</head>
<body>
  <div class="announcement">Envío gratis en compras mayores a $999 · Mock de vista previa</div>
  <header class="nav">
    <div class="brand">Tu Tienda</div>
    <div class="nav-links"><span>Tienda</span><span>Colecciones</span><span>Contacto</span></div>
  </header>
  <section class="hero">
    <div>
      <div class="eyebrow">${PLATFORM_LABELS[project.platform]} · Tema local</div>
      <h1>Diseña tu tienda sección por sección</h1>
      <p>Vista previa aislada del shell del editor. Las secciones y propiedades se conectarán al modelo del tema en las siguientes fases.</p>
      <span class="cta">Comprar ahora</span>
    </div>
    <div class="hero-art">Vista previa del tema</div>
  </section>
  <section class="section">
    <h2>Productos destacados</h2>
    <div class="grid">
      ${[1, 2, 3, 4].map((n) => `<div class="card"><div class="thumb"></div><strong>Producto ${n}</strong><span>$499.00 MXN</span></div>`).join('')}
    </div>
  </section>
  <section class="section">
    <h2>Beneficios</h2>
    <div class="benefits">
      <div class="benefit">Envío rápido</div>
      <div class="benefit">Pago seguro</div>
      <div class="benefit">Devoluciones fáciles</div>
    </div>
  </section>
  <footer><span>© Tu Tienda</span><span>Privacidad · Términos</span></footer>
</body>
</html>`;
}

function sectionsFromInspection(inspection: ShopifyThemeInspectionDto): SectionItem[] {
  return inspection.sections.map((section) => ({
    id: section.id,
    label: section.name,
    description: `${section.path}${section.schemaValid ? '' : ' · schema inválido'}`,
    blocks: [],
    schemaValid: section.schemaValid,
    settingsCount: section.settingsCount,
    blocksCount: section.blocksCount,
  }));
}

export function EditorWorkspace({ project, onBack, onOpenFolder }: EditorWorkspaceProps) {
  const [selectedId, setSelectedId] = useState('hero');
  const [device, setDevice] = useState<'desktop' | 'mobile'>('desktop');
  const [inspection, setInspection] = useState<ShopifyThemeInspectionDto | null>(null);
  const [inspecting, setInspecting] = useState(project.platform === 'shopify');
  const [inspectionError, setInspectionError] = useState<string | null>(null);

  useEffect(() => {
    if (project.platform !== 'shopify') {
      setInspection(null);
      setInspecting(false);
      setInspectionError(null);
      setSelectedId('hero');
      return;
    }
    let cancelled = false;
    setInspecting(true);
    setInspectionError(null);
    inspectShopifyTheme(project.id)
      .then((result) => {
        if (cancelled) return;
        setInspection(result);
        if (result.sections.length > 0) {
          setSelectedId((current) =>
            result.sections.some((section) => section.id === current)
              ? current
              : result.sections[0].id
          );
        }
      })
      .catch((error) => {
        if (cancelled) return;
        setInspection(null);
        setInspectionError(parseCommandError(error).message);
      })
      .finally(() => {
        if (!cancelled) setInspecting(false);
      });
    return () => {
      cancelled = true;
    };
  }, [project.id, project.platform]);

  const realSections = inspection ? sectionsFromInspection(inspection) : [];
  const sections = realSections.length > 0 ? realSections : SECTIONS;
  const selected = sections.find((section) => section.id === selectedId) ?? sections[0];
  const previewHtml = useMemo(
    () => buildPreviewHtml(project, selected.id),
    [project, selected.id]
  );
  const warnings = inspection?.warnings ?? [];

  return (
    <div className="flex h-full min-h-0 flex-col">
      <header className="flex flex-wrap items-center justify-between gap-3 border-b border-slate-200 bg-white px-5 py-3">
        <div className="flex min-w-0 items-center gap-3">
          <button
            type="button"
            onClick={onBack}
            className="inline-flex items-center gap-1.5 rounded-lg border border-slate-300 px-3 py-1.5 text-xs font-medium text-slate-700 hover:bg-slate-50"
          >
            <ArrowLeft className="h-3.5 w-3.5" />
            Proyectos
          </button>
          <div className="min-w-0">
            <div className="flex items-center gap-2">
              <h2 className="truncate text-sm font-semibold text-slate-900">{project.name}</h2>
              <span className="rounded-full bg-emerald-50 px-2 py-0.5 text-[11px] font-semibold text-emerald-700">
                {PLATFORM_LABELS[project.platform]}
              </span>
              {inspection?.themeVersion && (
                <span className="rounded-full bg-slate-100 px-2 py-0.5 text-[11px] text-slate-600">
                  v{inspection.themeVersion}
                </span>
              )}
            </div>
            <p className="truncate font-mono text-xs text-slate-500">{project.themePath}</p>
          </div>
        </div>
        <div className="flex items-center gap-2">
          <div className="inline-flex rounded-lg border border-slate-200 bg-slate-50 p-1">
            <button
              type="button"
              aria-label="Vista escritorio"
              aria-pressed={device === 'desktop'}
              onClick={() => setDevice('desktop')}
              className={`rounded-md p-1.5 ${device === 'desktop' ? 'bg-white text-slate-900 shadow-xs' : 'text-slate-500'}`}
            >
              <Monitor className="h-4 w-4" />
            </button>
            <button
              type="button"
              aria-label="Vista móvil"
              aria-pressed={device === 'mobile'}
              onClick={() => setDevice('mobile')}
              className={`rounded-md p-1.5 ${device === 'mobile' ? 'bg-white text-slate-900 shadow-xs' : 'text-slate-500'}`}
            >
              <Smartphone className="h-4 w-4" />
            </button>
          </div>
          <button
            type="button"
            onClick={() => void onOpenFolder(project.id)}
            className="inline-flex items-center gap-1.5 rounded-lg border border-slate-300 px-3 py-1.5 text-xs font-medium text-slate-700 hover:bg-slate-50"
          >
            <FolderOpen className="h-3.5 w-3.5" />
            Abrir carpeta
          </button>
        </div>
      </header>

      <div className="grid min-h-0 flex-1 grid-cols-[250px_minmax(0,1fr)_310px] overflow-hidden">
        <aside className="min-h-0 overflow-y-auto border-r border-slate-200 bg-white p-4" aria-label="Estructura del tema">
          <div className="mb-3 flex items-center gap-2 text-xs font-semibold uppercase tracking-wide text-slate-500">
            <Layers className="h-4 w-4" />
            Estructura
          </div>
          {inspecting ? (
            <p role="status" className="rounded-lg bg-slate-50 p-3 text-xs text-slate-500">
              Leyendo tema Shopify...
            </p>
          ) : (
            <div className="space-y-1.5">
              {sections.map((section) => {
                const active = section.id === selected.id;
                return (
                  <button
                    key={section.id}
                    type="button"
                    onClick={() => setSelectedId(section.id)}
                    className={`w-full rounded-lg border px-3 py-2.5 text-left transition ${
                      active
                        ? 'border-blue-200 bg-blue-50 text-blue-900'
                        : 'border-transparent text-slate-700 hover:bg-slate-50'
                    }`}
                  >
                    <span className="flex items-center justify-between gap-2 text-sm font-medium">
                      {section.label}
                      <ChevronRight className="h-3.5 w-3.5 shrink-0" />
                    </span>
                    <span className="mt-0.5 block text-[11px] text-slate-500">{section.description}</span>
                    {section.schemaValid === false && (
                      <span className="mt-1 inline-flex rounded bg-amber-50 px-1.5 py-0.5 text-[10px] font-medium text-amber-800">
                        Schema inválido
                      </span>
                    )}
                  </button>
                );
              })}
            </div>
          )}
        </aside>

        <section className="flex min-h-0 flex-col bg-slate-100">
          <div className="flex items-center justify-between border-b border-slate-200 bg-slate-50 px-4 py-2 text-xs text-slate-500">
            <span className="flex items-center gap-1.5 font-medium">
              <Store className="h-3.5 w-3.5" />
              Vista previa del tema
            </span>
            <span>{device === 'desktop' ? 'Escritorio' : 'Móvil'} · sandbox</span>
          </div>
          {inspection && !inspection.valid && (
            <div role="alert" className="flex items-start gap-2 border-b border-amber-200 bg-amber-50 px-4 py-2.5 text-xs text-amber-900">
              <TriangleAlert className="mt-0.5 h-4 w-4 shrink-0" />
              <span>La carpeta no parece un tema Shopify válido. Se muestra la vista de ejemplo.</span>
            </div>
          )}
          <div className="flex min-h-0 flex-1 justify-center overflow-auto p-6">
            <iframe
              title="Vista previa del tema"
              sandbox=""
              srcDoc={previewHtml}
              className={`h-full min-h-[560px] rounded-xl border border-slate-200 bg-white shadow-sm transition-all ${
                device === 'mobile' ? 'w-[390px] max-w-full' : 'w-full'
              }`}
            />
          </div>
        </section>

        <aside className="min-h-0 overflow-y-auto border-l border-slate-200 bg-white p-4" aria-label="Propiedades">
          <div className="mb-3 flex items-center gap-2 text-xs font-semibold uppercase tracking-wide text-slate-500">
            <Palette className="h-4 w-4" />
            Propiedades
          </div>
          <div className="space-y-4 text-sm">
            {inspectionError && (
              <p role="alert" className="rounded-lg border border-red-200 bg-red-50 p-3 text-xs text-red-700">
                {inspectionError}
              </p>
            )}

            <div className="rounded-xl border border-slate-200 bg-slate-50 p-3">
              <p className="text-xs font-medium text-slate-500">Sección seleccionada</p>
              <h3 className="mt-1 font-semibold text-slate-900">{selected.label}</h3>
              <p className="mt-1 break-all text-xs text-slate-600">{selected.description}</p>
              {typeof selected.settingsCount === 'number' && (
                <div className="mt-2 flex flex-wrap gap-1.5 text-[11px]">
                  <span className="rounded bg-white px-2 py-0.5 ring-1 ring-slate-200">
                    {selected.settingsCount} ajustes
                  </span>
                  <span className="rounded bg-white px-2 py-0.5 ring-1 ring-slate-200">
                    {selected.blocksCount ?? 0} bloques
                  </span>
                </div>
              )}
            </div>

            {selected.blocks.length > 0 && (
              <div>
                <p className="mb-2 text-xs font-semibold uppercase tracking-wide text-slate-500">Bloques</p>
                <ul className="space-y-1.5">
                  {selected.blocks.map((block, index) => (
                    <li key={`${block}-${index}`} className="rounded-lg border border-slate-200 px-3 py-2 text-xs text-slate-700">
                      {block}
                    </li>
                  ))}
                </ul>
              </div>
            )}

            {inspection && (
              <div className="rounded-xl border border-slate-200 p-3">
                <div className="mb-2 flex items-center gap-1.5 text-xs font-semibold uppercase tracking-wide text-slate-500">
                  <FileCode2 className="h-3.5 w-3.5" />
                  Tema Shopify
                </div>
                <p className="text-sm font-semibold text-slate-900">
                  {inspection.themeName ?? project.name}
                </p>
                <p className="text-xs text-slate-600">
                  {inspection.themeAuthor ?? 'Autor no especificado'}
                </p>
                <dl className="mt-3 grid grid-cols-2 gap-2 text-xs">
                  <div className="rounded-lg bg-slate-50 p-2">
                    <dt className="text-slate-500">Layouts</dt>
                    <dd className="font-semibold text-slate-900">{inspection.layouts.length}</dd>
                  </div>
                  <div className="rounded-lg bg-slate-50 p-2">
                    <dt className="text-slate-500">Templates</dt>
                    <dd className="font-semibold text-slate-900">{inspection.templates.length}</dd>
                  </div>
                  <div className="rounded-lg bg-slate-50 p-2">
                    <dt className="text-slate-500">Snippets</dt>
                    <dd className="font-semibold text-slate-900">{inspection.snippetsCount}</dd>
                  </div>
                  <div className="rounded-lg bg-slate-50 p-2">
                    <dt className="text-slate-500">Assets</dt>
                    <dd className="font-semibold text-slate-900">{inspection.assetsCount}</dd>
                  </div>
                </dl>
                {inspection.templates.length > 0 && (
                  <p className="mt-3 text-[11px] text-slate-500">
                    Templates: {inspection.templates.map((template) => `${template.id}.${template.kind}`).join(', ')}
                  </p>
                )}
              </div>
            )}

            {warnings.length > 0 && (
              <div className="rounded-xl border border-amber-200 bg-amber-50 p-3 text-xs text-amber-900">
                <p className="mb-1 font-semibold">Advertencias del tema</p>
                <ul className="list-inside list-disc space-y-1">
                  {warnings.map((warning, index) => (
                    <li key={`${warning}-${index}`}>{warning}</li>
                  ))}
                </ul>
              </div>
            )}

            <div>
              <p className="mb-2 text-xs font-semibold uppercase tracking-wide text-slate-500">Tokens de diseño</p>
              <div className="flex flex-wrap gap-2">
                {['#0f172a', '#2563eb', '#16a34a', '#f59e0b', '#e2e8f0'].map((color) => (
                  <span
                    key={color}
                    title={color}
                    className="h-7 w-7 rounded-full border border-slate-200"
                    style={{ backgroundColor: color }}
                  />
                ))}
              </div>
            </div>

            <p className="rounded-lg border border-dashed border-slate-300 p-3 text-xs leading-relaxed text-slate-500">
              La vista previa es una maqueta local del shell; el renderizado del Liquid real y la edición de propiedades llegarán en las siguientes fases.
            </p>
          </div>
        </aside>
      </div>
    </div>
  );
}
