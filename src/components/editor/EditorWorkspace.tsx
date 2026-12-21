import { useEffect, useMemo, useState, type FormEvent } from 'react';
import gsapMinified from 'gsap/dist/gsap.min.js?raw';
import {
  Archive,
  ArrowLeft,
  ChevronRight,
  Download,
  FileCode2,
  Files,
  FolderOpen,
  History,
  Layers,
  Monitor,
  Palette,
  Play,
  Save,
  ShieldCheck,
  Smartphone,
  Store,
  TriangleAlert,
} from 'lucide-react';

import { exportShopifyTheme, inspectShopifyTheme } from '../../lib/shopify-ipc';
import {
  getStorefrontPreviewState,
  startStorefrontPreview,
  stopStorefrontPreview,
} from '../../lib/shopify-preview-ipc';
import { parseCommandError, pickExportDirectory } from '../../lib/tauri';
import { exportTiendanubeTheme, inspectTiendanubeTheme } from '../../lib/tiendanube-ipc';
import { loadThemeModel, updateDesignToken, updateThemeSection } from '../../lib/theme-model-ipc';
import {
  applyThemeModelToSource,
} from '../../lib/theme-writeback-ipc';
import {
  createThemeVersion,
  exportThemeZip,
  listThemeAssets,
  listThemeVersions,
  restoreThemeVersion,
  validateThemeForPublish,
} from '../../lib/theme-tools-ipc';
import { PLATFORM_LABELS, type ProjectDto } from '../../types/project';
import { AgentTerminalPanel } from './AgentTerminalPanel';
import type { ThemeModelDto, ThemeSectionDto } from '../../types/theme-model';
import type { StorefrontPreviewStateDto } from '../../types/shopify-preview';
import type { ApplyThemeModelResultDto } from '../../types/theme-writeback';
import type {
  PublishReadinessDto,
  ThemeAssetDto,
  ThemeVersionSummaryDto,
} from '../../types/theme-tools';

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
  modelSection?: ThemeSectionDto;
}

interface InspectionView {
  valid: boolean;
  themeName: string | null;
  themeAuthor: string | null;
  themeVersion: string | null;
  mode: string | null;
  layouts: string[];
  templates: { id: string; kind: string; sections?: string[] }[];
  sections: SectionItem[];
  snippetsCount: number;
  assetsCount: number;
  warnings: string[];
}

interface ExportView {
  outputPath: string;
  filesCopied: number;
  sectionsUpdated: number;
  tokensCssPath: string | null;
  warnings: string[];
}

interface InspectableSection {
  id: string;
  name: string;
  path: string;
  schemaValid: boolean;
  settingsCount: number;
  blocksCount: number;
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

const fallbackTokens: Record<string, string> = {
  Primario: '#15803d',
  Superficie: '#ffffff',
  Texto: '#0f172a',
  Acento: '#f59e0b',
  Radio: '16px',
};

function escapeHtml(value: string): string {
  return value
    .replaceAll('&', '&amp;')
    .replaceAll('<', '&lt;')
    .replaceAll('>', '&gt;')
    .replaceAll('"', '&quot;')
    .replaceAll("'", '&#39;');
}

const GSAP_BROWSER_SOURCE = gsapMinified.replace(/<\/script/gi, '<\\/script');

function buildGsapMotionScript(enabled: boolean): string {
  if (!enabled) return '';
  return `<script>${GSAP_BROWSER_SOURCE}</script>
<script>
(function () {
  document.documentElement.setAttribute('data-motion', 'gsap');
  if (window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches) return;
  if (typeof window.gsap === 'undefined') return;
  var gsap = window.gsap;
  var headerTargets = document.querySelectorAll('.announcement, .navbar, .nav, header');
  if (headerTargets.length) {
    gsap.from(headerTargets, { y: -14, autoAlpha: 0, duration: 0.4, ease: 'power2.out', stagger: 0.05, clearProps: 'all' });
  }
  var contentTargets = document.querySelectorAll('.hero > *, .block, .section, .card, .benefit, footer');
  if (contentTargets.length) {
    gsap.from(contentTargets, { y: 18, autoAlpha: 0, duration: 0.5, ease: 'power2.out', stagger: 0.06, delay: 0.1, clearProps: 'all' });
  }
})();
</script>`;
}

function buildPreviewHtml(project: ProjectDto, selectedSectionId: string, motionEnabled = true): string {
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
  .announcement { background: ${accent}; color: white; text-align: center; padding: 8px 12px; font-size: 12px; }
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
      <p>Vista previa aislada del shell del editor.</p>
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
  ${buildGsapMotionScript(motionEnabled)}
</body>
</html>`;
}

interface PreviewSectionDraft {
  enabled: boolean;
  heading: string;
  subheading: string;
  buttonLabel: string;
  backgroundColor: string;
  textColor: string;
}

interface PreviewOverrides {
  sectionId?: string | null;
  section?: PreviewSectionDraft;
  tokens?: Record<string, string>;
  sectionKeys?: string[];
  motionEnabled?: boolean;
}

function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

function buildModelPreviewHtml(
  project: ProjectDto,
  model: ThemeModelDto,
  selectedSectionId: string,
  overrides?: PreviewOverrides
): string {
  const values: Record<string, string> = { ...fallbackTokens };
  for (const token of model.tokens) {
    values[token.name] = overrides?.tokens?.[token.id] ?? token.value;
  }
  const primary = values.Primario || '#15803d';
  const surface = values.Superficie || '#ffffff';
  const text = values.Texto || '#0f172a';
  const accent = values.Acento || '#f59e0b';
  const radius = values.Radio || '16px';
  const baseSections = overrides?.sectionKeys?.length
    ? overrides.sectionKeys
        .map((key) => model.sections.find((section) => section.sectionKey === key))
        .filter((section): section is ThemeSectionDto => Boolean(section))
    : model.sections;
  const effectiveSections = baseSections.map((section) => {
    if (overrides?.sectionId === section.id && overrides.section) {
      return {
        ...section,
        enabled: overrides.section.enabled,
        settings: {
          heading: overrides.section.heading || null,
          subheading: overrides.section.subheading || null,
          buttonLabel: overrides.section.buttonLabel || null,
          backgroundColor: overrides.section.backgroundColor || null,
          textColor: overrides.section.textColor || null,
        },
      };
    }
    return section;
  });
  const visible = effectiveSections.filter((section) => section.enabled);
  const sectionsHtml = visible.length === 0
    ? '<div class="empty">Todas las secciones están ocultas.</div>'
    : visible.map((section) => {
        const settings = section.settings;
        const bg = settings.backgroundColor || surface;
        const fg = settings.textColor || text;
        const outline = section.id === selectedSectionId ? `outline:3px solid ${primary};outline-offset:-3px;` : '';
        const button = settings.buttonLabel
          ? `<span class="cta">${escapeHtml(settings.buttonLabel)}</span>`
          : '';
        return `<section class="block" data-section="${escapeHtml(section.sectionKey)}" style="background:${escapeHtml(bg)};color:${escapeHtml(fg)};${outline}">
          <div class="eyebrow">${escapeHtml(section.sectionKey)}</div>
          <h2>${escapeHtml(settings.heading || section.name)}</h2>
          ${settings.subheading ? `<p>${escapeHtml(settings.subheading)}</p>` : ''}
          ${button}
        </section>`;
      }).join('');
  return `<!doctype html>
<html lang="es">
<head>
<meta charset="utf-8" />
<style>
  * { box-sizing: border-box; }
  body { margin: 0; font-family: Inter, system-ui, sans-serif; background: #f1f5f9; color: ${escapeHtml(text)}; }
  .navbar { display: flex; align-items: center; justify-content: space-between; padding: 14px 22px; background: ${escapeHtml(surface)}; border-bottom: 1px solid #e2e8f0; }
  .brand { font-weight: 800; letter-spacing: -0.03em; }
  .badge { color: ${escapeHtml(primary)}; font-size: 11px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.08em; }
  .block { padding: 26px 22px; border-bottom: 1px solid #e2e8f0; }
  .eyebrow { color: ${escapeHtml(accent)}; font-size: 10px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.08em; }
  h2 { margin: 6px 0; font-size: 24px; letter-spacing: -0.03em; }
  p { margin: 0 0 12px; color: inherit; opacity: 0.75; font-size: 13px; }
  .cta { display: inline-block; background: ${escapeHtml(primary)}; color: white; border-radius: ${escapeHtml(radius)}; padding: 9px 16px; font-size: 12px; font-weight: 700; }
  .empty { padding: 48px 24px; text-align: center; color: #64748b; font-size: 13px; }
</style>
</head>
<body>
  <header class="navbar"><span class="brand">Tu Tienda</span><span class="badge">${PLATFORM_LABELS[project.platform]} · Modelo local</span></header>
  ${sectionsHtml}
  ${buildGsapMotionScript(overrides?.motionEnabled ?? true)}
</body>
</html>`;
}

function sectionsFromInspection(sections: InspectableSection[]): SectionItem[] {
  return sections.map((section) => ({
    id: section.id,
    label: section.name,
    description: `${section.path}${section.schemaValid ? '' : ' · schema inválido'}`,
    blocks: [],
    schemaValid: section.schemaValid,
    settingsCount: section.settingsCount,
    blocksCount: section.blocksCount,
  }));
}

function sectionsFromModel(model: ThemeModelDto): SectionItem[] {
  return model.sections.map((section) => ({
    id: section.id,
    label: section.name,
    description: `${section.sectionKey} · ${section.enabled ? 'Visible' : 'Oculta'}`,
    blocks: [],
    modelSection: section,
  }));
}

interface SectionDraft {
  name: string;
  heading: string;
  subheading: string;
  buttonLabel: string;
  backgroundColor: string;
  textColor: string;
  enabled: boolean;
}

function draftFromSection(section: ThemeSectionDto): SectionDraft {
  return {
    name: section.name,
    heading: section.settings.heading ?? '',
    subheading: section.settings.subheading ?? '',
    buttonLabel: section.settings.buttonLabel ?? '',
    backgroundColor: section.settings.backgroundColor ?? '#ffffff',
    textColor: section.settings.textColor ?? '#0f172a',
    enabled: section.enabled,
  };
}

export function EditorWorkspace({ project, onBack, onOpenFolder }: EditorWorkspaceProps) {
  const [selectedId, setSelectedId] = useState('hero');
  const [activeTemplateKey, setActiveTemplateKey] = useState('index');
  const [previewTab, setPreviewTab] = useState<'store' | 'model'>(
    project.platform === 'shopify' ? 'store' : 'model'
  );
  const [previewState, setPreviewState] = useState<StorefrontPreviewStateDto | null>(null);
  const [previewLoading, setPreviewLoading] = useState(project.platform === 'shopify');
  const [previewError, setPreviewError] = useState<string | null>(null);
  const [previewBusy, setPreviewBusy] = useState(false);
  const [storeDraft, setStoreDraft] = useState('');
  const [themeIdDraft, setThemeIdDraft] = useState('');
  const [portDraft, setPortDraft] = useState('9292');
  const [previewFrameKey, setPreviewFrameKey] = useState(0);
  const [device, setDevice] = useState<'desktop' | 'mobile'>('desktop');
  const [motionEnabled, setMotionEnabled] = useState(true);
  const [inspection, setInspection] = useState<InspectionView | null>(null);
  const [inspecting, setInspecting] = useState(true);
  const [inspectionError, setInspectionError] = useState<string | null>(null);
  const [model, setModel] = useState<ThemeModelDto | null>(null);
  const [modelLoading, setModelLoading] = useState(true);
  const [modelError, setModelError] = useState<string | null>(null);
  const [sectionDraft, setSectionDraft] = useState<SectionDraft | null>(null);
  const [tokenDrafts, setTokenDrafts] = useState<Record<string, string>>({});
  const [savingSection, setSavingSection] = useState(false);
  const [savingTokens, setSavingTokens] = useState(false);
  const [actionNotice, setActionNotice] = useState<string | null>(null);
  const [exporting, setExporting] = useState(false);
  const [exportResult, setExportResult] = useState<ExportView | null>(null);
  const [assets, setAssets] = useState<ThemeAssetDto[]>([]);
  const [versions, setVersions] = useState<ThemeVersionSummaryDto[]>([]);
  const [versionLabel, setVersionLabel] = useState('');
  const [savingVersion, setSavingVersion] = useState(false);
  const [restoringVersionId, setRestoringVersionId] = useState<string | null>(null);
  const [publishReadiness, setPublishReadiness] = useState<PublishReadinessDto | null>(null);
  const [validatingPublish, setValidatingPublish] = useState(false);
  const [exportingZip, setExportingZip] = useState(false);
  const [applying, setApplying] = useState(false);
  const [applyResult, setApplyResult] = useState<ApplyThemeModelResultDto | null>(null);

  useEffect(() => {
    let cancelled = false;
    setInspecting(true);
    setInspectionError(null);
    const loader = project.platform === 'shopify'
      ? inspectShopifyTheme(project.id).then((result) => ({
          valid: result.valid,
          themeName: result.themeName,
          themeAuthor: result.themeAuthor,
          themeVersion: result.themeVersion,
          mode: null,
          layouts: result.layouts,
          templates: result.templates,
          sections: sectionsFromInspection(result.sections),
          snippetsCount: result.snippetsCount,
          assetsCount: result.assetsCount,
          warnings: result.warnings,
        }))
      : inspectTiendanubeTheme(project.id).then((result) => ({
          valid: result.valid,
          themeName: result.themeName,
          themeAuthor: null,
          themeVersion: null,
          mode: result.mode,
          layouts: result.layouts,
          templates: result.templates,
          sections: sectionsFromInspection(result.sections),
          snippetsCount: result.snippetsCount,
          assetsCount: result.assetsCount,
          warnings: result.warnings,
        }));
    loader
      .then((result) => {
        if (!cancelled) setInspection(result);
      })
      .catch((error) => {
        if (!cancelled) {
          setInspection(null);
          setInspectionError(parseCommandError(error).message);
        }
      })
      .finally(() => {
        if (!cancelled) setInspecting(false);
      });
    return () => {
      cancelled = true;
    };
  }, [project.id, project.platform]);

  useEffect(() => {
    let cancelled = false;
    setModelLoading(true);
    setModelError(null);
    loadThemeModel(project.id)
      .then((result) => {
        if (cancelled) return;
        setModel(result);
        setTokenDrafts(Object.fromEntries(result.tokens.map((token) => [token.id, token.value])));
      })
      .catch((error) => {
        if (cancelled) return;
        setModel(null);
        setModelError(parseCommandError(error).message);
      })
      .finally(() => {
        if (!cancelled) setModelLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [project.id]);

  useEffect(() => {
    let cancelled = false;
    Promise.all([listThemeAssets(project.id), listThemeVersions(project.id)])
      .then(([assetList, versionList]) => {
        if (cancelled) return;
        setAssets(assetList);
        setVersions(versionList);
      })
      .catch(() => {
        if (!cancelled) {
          setAssets([]);
          setVersions([]);
        }
      });
    return () => {
      cancelled = true;
    };
  }, [project.id]);

  useEffect(() => {
    if (project.platform !== 'shopify') {
      setPreviewState(null);
      setPreviewLoading(false);
      setPreviewError(null);
      setPreviewTab('model');
      return;
    }
    let cancelled = false;
    setPreviewLoading(true);
    setPreviewError(null);
    setPreviewTab('store');
    getStorefrontPreviewState(project.id)
      .then((state) => {
        if (cancelled) return;
        setPreviewState(state);
        setStoreDraft(state.store ?? '');
        setThemeIdDraft(state.themeId ?? '');
        setPortDraft(String(state.port));
        if (!state.running && state.message && !state.message.includes('detenida')) {
          setPreviewError(state.message);
        }
      })
      .catch((error) => {
        if (!cancelled) setPreviewError(parseCommandError(error).message);
      })
      .finally(() => {
        if (!cancelled) setPreviewLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [project.id, project.platform]);

  useEffect(() => {
    if (project.platform !== 'shopify' || !previewState?.running) return;
    let cancelled = false;
    const tick = async () => {
      try {
        const next = await getStorefrontPreviewState(project.id);
        if (cancelled) return;
        setPreviewState(next);
        if (!next.running && next.message && !next.message.includes('detenida')) {
          setPreviewError(next.message);
        }
      } catch {
        // Un fallo pasajero de sondeo se reintenta en el siguiente intervalo.
      }
    };
    const interval = setInterval(() => void tick(), previewState.ready ? 5000 : 1500);
    return () => {
      cancelled = true;
      clearInterval(interval);
    };
  }, [project.id, project.platform, previewState?.running, previewState?.ready]);

  const modelSections = model ? sectionsFromModel(model) : [];
  const inspectionSections = inspection ? inspection.sections : [];
  const allSections = modelSections.length > 0
    ? modelSections
    : inspectionSections.length > 0
      ? inspectionSections
      : SECTIONS;
  const templateOptions = (inspection?.templates ?? []).filter(
    (template) => (template.sections?.length ?? 0) > 0
  );
  const activeTemplate = templateOptions.find((template) => template.id === activeTemplateKey)
    ?? templateOptions.find((template) => template.id === 'index')
    ?? templateOptions[0]
    ?? null;
  const templateSections = useMemo(() => {
    if (!activeTemplate?.sections?.length) return [];
    const seen = new Set<string>();
    return activeTemplate.sections
      .map((key) => allSections.find(
        (section) => (section.modelSection?.sectionKey ?? section.id) === key
      ))
      .filter((section): section is SectionItem => {
        if (!section || seen.has(section.id)) return false;
        seen.add(section.id);
        return true;
      });
  }, [activeTemplate, allSections]);
  const sections = templateSections.length > 0 ? templateSections : allSections;
  const selected = sections.find((section) => section.id === selectedId) ?? sections[0];
  const selectedModel = selected.modelSection;

  useEffect(() => {
    if (!inspection) return;
    setActiveTemplateKey((current) => {
      const options = inspection.templates.filter((template) => (template.sections?.length ?? 0) > 0);
      if (options.some((template) => template.id === current)) return current;
      return options.find((template) => template.id === 'index')?.id ?? options[0]?.id ?? '';
    });
  }, [inspection]);

  useEffect(() => {
    if (selectedModel) {
      setSectionDraft(draftFromSection(selectedModel));
    } else {
      setSectionDraft(null);
    }
    // El borrador se reinicia al cambiar de sección o cuando llega una versión guardada.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [selected?.id, selectedModel?.name, selectedModel?.enabled, selectedModel?.settings.heading,
    selectedModel?.settings.subheading, selectedModel?.settings.buttonLabel,
    selectedModel?.settings.backgroundColor, selectedModel?.settings.textColor]);

  const previewHtml = useMemo(() => {
    if (model && model.sections.length > 0) {
      return buildModelPreviewHtml(project, model, selected.id, {
        sectionId: selectedModel?.id ?? null,
        section: sectionDraft
          ? {
              enabled: sectionDraft.enabled,
              heading: sectionDraft.heading,
              subheading: sectionDraft.subheading,
              buttonLabel: sectionDraft.buttonLabel,
              backgroundColor: sectionDraft.backgroundColor,
              textColor: sectionDraft.textColor,
            }
          : undefined,
        tokens: tokenDrafts,
        sectionKeys: activeTemplate?.sections,
        motionEnabled,
      });
    }
    return buildPreviewHtml(project, selected.id, motionEnabled);
  }, [project, model, selected.id, selectedModel?.id, sectionDraft, tokenDrafts, activeTemplate, motionEnabled]);

  const warnings = inspection?.warnings ?? [];

  async function applyCurrentModelToTheme(): Promise<ApplyThemeModelResultDto> {
    const result = await applyThemeModelToSource({
      projectId: project.id,
      templateId: activeTemplate?.id ?? null,
    });
    setApplyResult(result);
    setPreviewFrameKey((key) => key + 1);
    return result;
  }

  async function handleApplyToTheme() {
    setApplying(true);
    setModelError(null);
    setActionNotice(null);
    try {
      await applyCurrentModelToTheme();
      setActionNotice('Cambios aplicados al tema.');
    } catch (error) {
      setModelError(parseCommandError(error).message);
    } finally {
      setApplying(false);
    }
  }

  async function handleSaveSection(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!selectedModel || !sectionDraft) return;
    setSavingSection(true);
    setModelError(null);
    setActionNotice(null);
    try {
      const updated = await updateThemeSection({
        id: selectedModel.id,
        name: sectionDraft.name,
        enabled: sectionDraft.enabled,
        settings: {
          heading: sectionDraft.heading || null,
          subheading: sectionDraft.subheading || null,
          buttonLabel: sectionDraft.buttonLabel || null,
          backgroundColor: sectionDraft.backgroundColor || null,
          textColor: sectionDraft.textColor || null,
        },
      });
      setModel((current) =>
        current
          ? {
              ...current,
              sections: current.sections.map((section) =>
                section.id === updated.id ? updated : section
              ),
            }
          : current
      );
      try {
        await applyCurrentModelToTheme();
      } catch (applyError) {
        setModelError(parseCommandError(applyError).message);
      }
      setActionNotice('Sección guardada.');
    } catch (error) {
      setModelError(parseCommandError(error).message);
    } finally {
      setSavingSection(false);
    }
  }

  async function handleSaveTokens(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!model) return;
    setSavingTokens(true);
    setModelError(null);
    setActionNotice(null);
    try {
      const changed = model.tokens.filter(
        (token) => (tokenDrafts[token.id] ?? token.value) !== token.value
      );
      const updated = await Promise.all(
        changed.map((token) =>
          updateDesignToken({ id: token.id, value: tokenDrafts[token.id] ?? token.value })
        )
      );
      const byId = new Map(updated.map((token) => [token.id, token]));
      setModel((current) =>
        current
          ? { ...current, tokens: current.tokens.map((token) => byId.get(token.id) ?? token) }
          : current
      );
      try {
        await applyCurrentModelToTheme();
      } catch (applyError) {
        setModelError(parseCommandError(applyError).message);
      }
      setActionNotice('Tokens guardados.');
    } catch (error) {
      setModelError(parseCommandError(error).message);
    } finally {
      setSavingTokens(false);
    }
  }

  async function handleStartStorefrontPreview(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setPreviewBusy(true);
    setPreviewError(null);
    try {
      const parsedPort = Number.parseInt(portDraft, 10);
      const next = await startStorefrontPreview({
        projectId: project.id,
        store: storeDraft.trim(),
        themeId: themeIdDraft.trim() || null,
        port: Number.isFinite(parsedPort) ? parsedPort : null,
      });
      setPreviewState(next);
      setPreviewTab('store');
      setPreviewFrameKey((key) => key + 1);
    } catch (error) {
      setPreviewError(parseCommandError(error).message);
    } finally {
      setPreviewBusy(false);
    }
  }

  async function handleStopStorefrontPreview() {
    setPreviewBusy(true);
    setPreviewError(null);
    try {
      const next = await stopStorefrontPreview(project.id);
      setPreviewState(next);
    } catch (error) {
      setPreviewError(parseCommandError(error).message);
    } finally {
      setPreviewBusy(false);
    }
  }

  async function handleExportTheme() {
    setModelError(null);
    setActionNotice(null);
    setExportResult(null);
    try {
      const destination = await pickExportDirectory();
      if (!destination) return;
      setExporting(true);
      const result = project.platform === 'shopify'
        ? await exportShopifyTheme(project.id, destination)
        : await exportTiendanubeTheme(project.id, destination);
      setExportResult({
        outputPath: result.outputPath,
        filesCopied: result.filesCopied,
        sectionsUpdated: result.sectionsUpdated,
        tokensCssPath: result.tokensCssPath,
        warnings: result.warnings,
      });
      setActionNotice(`Tema exportado en ${result.outputPath}`);
    } catch (error) {
      setModelError(parseCommandError(error).message);
    } finally {
      setExporting(false);
    }
  }

  async function handleExportZip() {
    setModelError(null);
    setActionNotice(null);
    setExportResult(null);
    try {
      const destination = await pickExportDirectory();
      if (!destination) return;
      setExportingZip(true);
      const result = await exportThemeZip(project.id, destination);
      setExportResult({
        outputPath: result.outputPath,
        filesCopied: result.filesAdded,
        sectionsUpdated: result.sectionsUpdated,
        tokensCssPath: null,
        warnings: result.warnings,
      });
      setActionNotice(`ZIP exportado en ${result.outputPath}`);
    } catch (error) {
      setModelError(parseCommandError(error).message);
    } finally {
      setExportingZip(false);
    }
  }

  async function handleCreateVersion(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!versionLabel.trim()) {
      setModelError('El nombre de la versión es obligatorio.');
      return;
    }
    setSavingVersion(true);
    setModelError(null);
    setActionNotice(null);
    try {
      const created = await createThemeVersion(project.id, versionLabel.trim());
      setVersions((current) => [created, ...current]);
      setVersionLabel('');
      setActionNotice('Versión guardada.');
    } catch (error) {
      setModelError(parseCommandError(error).message);
    } finally {
      setSavingVersion(false);
    }
  }

  async function handleRestoreVersion(versionId: string) {
    setRestoringVersionId(versionId);
    setModelError(null);
    setActionNotice(null);
    try {
      const restored = await restoreThemeVersion(versionId);
      setModel(restored);
      setTokenDrafts(Object.fromEntries(restored.tokens.map((token) => [token.id, token.value])));
      setPublishReadiness(null);
      setActionNotice('Versión restaurada.');
    } catch (error) {
      setModelError(parseCommandError(error).message);
    } finally {
      setRestoringVersionId(null);
    }
  }

  async function handleValidatePublish() {
    setValidatingPublish(true);
    setModelError(null);
    try {
      const readiness = await validateThemeForPublish(project.id);
      setPublishReadiness(readiness);
    } catch (error) {
      setModelError(parseCommandError(error).message);
    } finally {
      setValidatingPublish(false);
    }
  }

  return (
    <div className="flex h-full min-h-0 flex-col">
      <header className="flex flex-wrap items-center justify-between gap-3 border-b border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900 px-5 py-3">
        <div className="flex min-w-0 items-center gap-3">
          <button
            type="button"
            onClick={onBack}
            className="inline-flex items-center gap-1.5 rounded-lg border border-slate-300 dark:border-slate-700 px-3 py-1.5 text-xs font-medium text-slate-700 dark:text-slate-300 hover:bg-slate-50 dark:hover:bg-slate-800"
          >
            <ArrowLeft className="h-3.5 w-3.5" />
            Proyectos
          </button>
          <div className="min-w-0">
            <div className="flex items-center gap-2">
              <h2 className="truncate text-sm font-semibold text-slate-900 dark:text-slate-100">{project.name}</h2>
              <span className="rounded-full bg-emerald-50 dark:bg-emerald-950/40 px-2 py-0.5 text-[11px] font-semibold text-emerald-700 dark:text-emerald-300">
                {PLATFORM_LABELS[project.platform]}
              </span>
              {inspection?.themeVersion && (
                <span className="rounded-full bg-slate-100 dark:bg-slate-800 px-2 py-0.5 text-[11px] text-slate-600 dark:text-slate-400">
                  v{inspection.themeVersion}
                </span>
              )}
            </div>
            <p className="truncate font-mono text-xs text-slate-500 dark:text-slate-400">{project.themePath}</p>
          </div>
        </div>
        <div className="flex items-center gap-2">
          <div className="inline-flex rounded-lg border border-slate-200 dark:border-slate-800 bg-slate-50 dark:bg-slate-950 p-1">
            <button
              type="button"
              aria-label="Vista escritorio"
              aria-pressed={device === 'desktop'}
              onClick={() => setDevice('desktop')}
              className={`rounded-md p-1.5 ${device === 'desktop' ? 'bg-white dark:bg-slate-900 text-slate-900 dark:text-slate-100 shadow-xs' : 'text-slate-500 dark:text-slate-400'}`}
            >
              <Monitor className="h-4 w-4" />
            </button>
            <button
              type="button"
              aria-label="Vista móvil"
              aria-pressed={device === 'mobile'}
              onClick={() => setDevice('mobile')}
              className={`rounded-md p-1.5 ${device === 'mobile' ? 'bg-white dark:bg-slate-900 text-slate-900 dark:text-slate-100 shadow-xs' : 'text-slate-500 dark:text-slate-400'}`}
            >
              <Smartphone className="h-4 w-4" />
            </button>
          </div>
          <button
            type="button"
            disabled={applying || modelLoading}
            onClick={() => void handleApplyToTheme()}
            className="inline-flex items-center gap-1.5 rounded-lg border border-emerald-300 dark:border-emerald-700 bg-emerald-50 dark:bg-emerald-950/40 px-3 py-1.5 text-xs font-medium text-emerald-800 dark:text-emerald-200 hover:bg-emerald-100 dark:hover:bg-emerald-950/60 disabled:opacity-50"
          >
            <Save className="h-3.5 w-3.5" />
            {applying ? 'Aplicando...' : 'Aplicar al tema'}
          </button>
          <button
            type="button"
            disabled={exporting || modelLoading}
            onClick={() => void handleExportTheme()}
            className="inline-flex items-center gap-1.5 rounded-lg bg-blue-600 px-3 py-1.5 text-xs font-medium text-white hover:bg-blue-700 dark:hover:bg-blue-600 disabled:opacity-50"
          >
            <Download className="h-3.5 w-3.5" />
            {exporting ? 'Exportando...' : 'Exportar tema'}
          </button>
          <button
            type="button"
            disabled={exportingZip || modelLoading}
            onClick={() => void handleExportZip()}
            className="inline-flex items-center gap-1.5 rounded-lg border border-slate-300 dark:border-slate-700 px-3 py-1.5 text-xs font-medium text-slate-700 dark:text-slate-300 hover:bg-slate-50 dark:hover:bg-slate-800 disabled:opacity-50"
          >
            <Archive className="h-3.5 w-3.5" />
            {exportingZip ? 'Comprimiendo...' : 'Exportar ZIP'}
          </button>
          <button
            type="button"
            onClick={() => void onOpenFolder(project.id)}
            className="inline-flex items-center gap-1.5 rounded-lg border border-slate-300 dark:border-slate-700 px-3 py-1.5 text-xs font-medium text-slate-700 dark:text-slate-300 hover:bg-slate-50 dark:hover:bg-slate-800"
          >
            <FolderOpen className="h-3.5 w-3.5" />
            Abrir carpeta
          </button>
        </div>
      </header>

      <div className="flex min-h-0 flex-1 flex-col overflow-hidden">
      <div className="grid min-h-0 flex-1 grid-cols-[250px_minmax(0,1fr)_320px] overflow-hidden">
        <aside className="min-h-0 overflow-y-auto border-r border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900 p-4" aria-label="Estructura del tema">
          <div className="mb-3 flex items-center gap-2 text-xs font-semibold uppercase tracking-wide text-slate-500 dark:text-slate-400">
            <Layers className="h-4 w-4" />
            Estructura
          </div>
          {templateOptions.length > 0 && (
            <label className="mb-3 block text-xs font-medium text-slate-600 dark:text-slate-400">
              Template / página
              <select
                aria-label="Template / página"
                value={activeTemplate?.id ?? ''}
                onChange={(event) => {
                  setActiveTemplateKey(event.target.value);
                  setSelectedId('');
                  setActionNotice(null);
                }}
                className="mt-1 w-full rounded-lg border border-slate-300 dark:border-slate-700 bg-white dark:bg-slate-900 px-2 py-1.5 text-xs text-slate-900 dark:text-slate-100"
              >
                {templateOptions.map((template) => (
                  <option key={template.id} value={template.id}>
                    {template.id} ({template.sections?.length ?? 0})
                  </option>
                ))}
              </select>
            </label>
          )}
          {inspecting || modelLoading ? (
            <p role="status" className="rounded-lg bg-slate-50 dark:bg-slate-950 p-3 text-xs text-slate-500 dark:text-slate-400">
              Leyendo tema {PLATFORM_LABELS[project.platform]}...
            </p>
          ) : (
            <div className="space-y-1.5">
              {sections.map((section) => {
                const active = section.id === selected.id;
                return (
                  <button
                    key={section.id}
                    type="button"
                    onClick={() => {
                      setSelectedId(section.id);
                      setActionNotice(null);
                    }}
                    className={`w-full rounded-lg border px-3 py-2.5 text-left transition ${
                      active
                        ? 'border-blue-200 dark:border-blue-900 bg-blue-50 dark:bg-blue-950/40 text-blue-900 dark:text-blue-100'
                        : 'border-transparent text-slate-700 dark:text-slate-300 hover:bg-slate-50 dark:hover:bg-slate-800'
                    }`}
                  >
                    <span className="flex items-center justify-between gap-2 text-sm font-medium">
                      {section.label}
                      <ChevronRight className="h-3.5 w-3.5 shrink-0" />
                    </span>
                    <span className="mt-0.5 block text-[11px] text-slate-500 dark:text-slate-400">{section.description}</span>
                    {section.schemaValid === false && (
                      <span className="mt-1 inline-flex rounded bg-amber-50 dark:bg-amber-950/40 px-1.5 py-0.5 text-[10px] font-medium text-amber-800 dark:text-amber-200">
                        Schema inválido
                      </span>
                    )}
                  </button>
                );
              })}
            </div>
          )}
        </aside>

        <section className="flex min-h-0 flex-col bg-slate-100 dark:bg-slate-800">
          <div className="flex flex-wrap items-center justify-between gap-2 border-b border-slate-200 dark:border-slate-800 bg-slate-50 dark:bg-slate-950 px-4 py-2 text-xs text-slate-500 dark:text-slate-400">
            <div className="flex items-center gap-2">
              <span className="flex items-center gap-1.5 font-medium">
                <Store className="h-3.5 w-3.5" />
                Vista previa del tema
              </span>
              {project.platform === 'shopify' && (
                <div className="inline-flex rounded-md border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900 p-0.5">
                  <button
                    type="button"
                    aria-pressed={previewTab === 'store'}
                    onClick={() => setPreviewTab('store')}
                    className={`rounded px-2 py-1 text-[11px] font-medium ${
                      previewTab === 'store' ? 'bg-slate-900 dark:bg-slate-700 text-white' : 'text-slate-600 dark:text-slate-400 hover:bg-slate-50 dark:hover:bg-slate-800'
                    }`}
                  >
                    Tienda real
                  </button>
                  <button
                    type="button"
                    aria-pressed={previewTab === 'model'}
                    onClick={() => setPreviewTab('model')}
                    className={`rounded px-2 py-1 text-[11px] font-medium ${
                      previewTab === 'model' ? 'bg-slate-900 dark:bg-slate-700 text-white' : 'text-slate-600 dark:text-slate-400 hover:bg-slate-50 dark:hover:bg-slate-800'
                    }`}
                  >
                    Modelo
                  </button>
                </div>
              )}
            </div>
            <div className="flex flex-wrap items-center gap-2">
              {!(previewTab === 'store' && project.platform === 'shopify') && (
                <>
                  <label className="inline-flex items-center gap-1.5 text-[11px] text-slate-500 dark:text-slate-400">
                    <input
                      type="checkbox"
                      checked={motionEnabled}
                      onChange={(event) => setMotionEnabled(event.target.checked)}
                      aria-label="Activar animaciones GSAP"
                    />
                    GSAP
                  </label>
                  <button
                    type="button"
                    onClick={() => setPreviewFrameKey((key) => key + 1)}
                    aria-label="Reproducir animación GSAP"
                    className="inline-flex items-center gap-1 rounded border border-slate-300 dark:border-slate-700 bg-white dark:bg-slate-900 px-2 py-1 text-[11px] font-medium text-slate-600 dark:text-slate-300 hover:bg-slate-50 dark:hover:bg-slate-800"
                  >
                    <Play className="h-3 w-3" />
                    Reproducir
                  </button>
                </>
              )}
              <span>
                {previewTab === 'store' && project.platform === 'shopify'
                  ? previewState?.ready
                    ? 'Shopify CLI · en vivo'
                    : previewState?.running
                      ? 'Iniciando...'
                      : 'Sin conectar'
                  : `${device === 'desktop' ? 'Escritorio' : 'Móvil'} · sandbox${
                      model && model.sections.length > 0
                        ? activeTemplate
                          ? ` · ${templateSections.length} secciones en ${activeTemplate.id}`
                          : ` · ${model.sections.length} secciones`
                        : ''
                    }${motionEnabled ? ' · GSAP' : ''}`}
              </span>
            </div>
          </div>
          {inspection && !inspection.valid && previewTab === 'model' && (
            <div role="alert" className="flex items-start gap-2 border-b border-amber-200 dark:border-amber-900 bg-amber-50 dark:bg-amber-950/40 px-4 py-2.5 text-xs text-amber-900 dark:text-amber-100">
              <TriangleAlert className="mt-0.5 h-4 w-4 shrink-0" />
              <span>La carpeta no parece un tema Shopify válido. Se muestra la vista de ejemplo.</span>
            </div>
          )}
          {previewTab === 'store' && project.platform === 'shopify' ? (
            <div className="flex min-h-0 flex-1 flex-col overflow-auto p-4">
              {previewError && (
                <p role="alert" className="mb-3 rounded-lg border border-red-200 dark:border-red-900 bg-red-50 dark:bg-red-950/40 p-3 text-xs text-red-700 dark:text-red-300">
                  {previewError}
                </p>
              )}
              {previewState?.running && previewState.ready && previewState.url ? (
                <div className="flex min-h-0 flex-1 flex-col">
                  <div className="mb-2 flex flex-wrap items-center justify-between gap-2 rounded-lg border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900 px-3 py-2 text-xs text-slate-600 dark:text-slate-400">
                    <span className="truncate font-mono">{previewState.url}</span>
                    <div className="flex shrink-0 gap-2">
                      <button
                        type="button"
                        onClick={() => setPreviewFrameKey((key) => key + 1)}
                        className="rounded border border-slate-300 dark:border-slate-700 px-2 py-1 text-xs font-medium text-slate-700 dark:text-slate-300 hover:bg-slate-50 dark:hover:bg-slate-800"
                      >
                        Recargar
                      </button>
                      <button
                        type="button"
                        disabled={previewBusy}
                        onClick={() => void handleStopStorefrontPreview()}
                        className="rounded border border-red-200 dark:border-red-900 px-2 py-1 text-xs font-medium text-red-700 dark:text-red-300 hover:bg-red-50 dark:hover:bg-red-950/40 disabled:opacity-50"
                      >
                        Detener preview
                      </button>
                    </div>
                  </div>
                  <iframe
                    key={previewFrameKey}
                    title="Tienda Shopify real"
                    src={previewState.url}
                    sandbox="allow-scripts allow-forms allow-same-origin allow-popups allow-modals"
                    className={`mx-auto h-full min-h-[640px] rounded-xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900 shadow-sm transition-all ${
                      device === 'mobile' ? 'w-[390px] max-w-full' : 'w-full'
                    }`}
                  />
                </div>
              ) : previewState?.running ? (
                <div className="flex flex-1 flex-col items-center justify-center gap-3 rounded-xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900 p-8 text-center text-sm text-slate-600 dark:text-slate-400">
                  <p role="status" className="font-medium text-slate-900 dark:text-slate-100">Iniciando Shopify theme dev...</p>
                  <p className="max-w-md text-xs text-slate-500 dark:text-slate-400">
                    Subiendo el tema a un tema de desarrollo y esperando el servidor local en el puerto {previewState.port}.
                    Esto puede tardar unos segundos.
                  </p>
                  <button
                    type="button"
                    disabled={previewBusy}
                    onClick={() => void handleStopStorefrontPreview()}
                    className="rounded-lg border border-red-200 dark:border-red-900 px-3 py-1.5 text-xs font-medium text-red-700 dark:text-red-300 hover:bg-red-50 dark:hover:bg-red-950/40 disabled:opacity-50"
                  >
                    Detener
                  </button>
                </div>
              ) : (
                <form
                  onSubmit={handleStartStorefrontPreview}
                  className="mx-auto w-full max-w-lg space-y-4 rounded-xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900 p-6 text-sm shadow-sm"
                >
                  <div>
                    <h3 className="font-semibold text-slate-900 dark:text-slate-100">Conectar tienda Shopify real</h3>
                    <p className="mt-1 text-xs leading-relaxed text-slate-500 dark:text-slate-400">
                      Usa Shopify CLI (<code>shopify theme dev</code>) para renderizar el tema real dentro de la app.
                      Se trabaja sobre un tema de desarrollo; tu tema live no se modifica.
                    </p>
                  </div>
                  <label className="block text-xs font-medium text-slate-700 dark:text-slate-300">
                    Tienda Shopify
                    <input
                      aria-label="Tienda Shopify"
                      value={storeDraft}
                      onChange={(event) => setStoreDraft(event.target.value)}
                      placeholder="ahkimpech.myshopify.com"
                      className="mt-1 w-full rounded-lg border border-slate-300 dark:border-slate-700 px-3 py-2 text-sm font-normal text-slate-900 dark:text-slate-100"
                    />
                  </label>
                  <div className="grid grid-cols-2 gap-3">
                    <label className="block text-xs font-medium text-slate-700 dark:text-slate-300">
                      Theme ID (opcional)
                      <input
                        aria-label="Theme ID"
                        value={themeIdDraft}
                        onChange={(event) => setThemeIdDraft(event.target.value)}
                        placeholder="Vacío = tema de desarrollo"
                        className="mt-1 w-full rounded-lg border border-slate-300 dark:border-slate-700 px-3 py-2 text-sm font-normal text-slate-900 dark:text-slate-100"
                      />
                    </label>
                    <label className="block text-xs font-medium text-slate-700 dark:text-slate-300">
                      Puerto local
                      <input
                        aria-label="Puerto local"
                        value={portDraft}
                        inputMode="numeric"
                        onChange={(event) => setPortDraft(event.target.value)}
                        className="mt-1 w-full rounded-lg border border-slate-300 dark:border-slate-700 px-3 py-2 text-sm font-normal text-slate-900 dark:text-slate-100"
                      />
                    </label>
                  </div>
                  <button
                    type="submit"
                    disabled={previewBusy || previewLoading}
                    className="w-full rounded-lg bg-blue-600 px-4 py-2 text-sm font-medium text-white hover:bg-blue-700 dark:hover:bg-blue-600 disabled:opacity-50"
                  >
                    {previewBusy ? 'Iniciando...' : previewLoading ? 'Cargando...' : 'Iniciar tienda real'}
                  </button>
                </form>
              )}
            </div>
          ) : (
            <div className="flex min-h-0 flex-1 justify-center overflow-auto p-6">
              <iframe
                key={`model-preview-${previewFrameKey}`}
                title="Vista previa del tema"
                sandbox="allow-scripts"
                srcDoc={previewHtml}
                className={`h-full min-h-[560px] rounded-xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900 shadow-sm transition-all ${
                  device === 'mobile' ? 'w-[390px] max-w-full' : 'w-full'
                }`}
              />
            </div>
          )}
        </section>

        <aside className="min-h-0 overflow-y-auto border-l border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900 p-4" aria-label="Propiedades">
          <div className="mb-3 flex items-center gap-2 text-xs font-semibold uppercase tracking-wide text-slate-500 dark:text-slate-400">
            <Palette className="h-4 w-4" />
            Propiedades
          </div>
          <div className="space-y-4 text-sm">
            {inspectionError && (
              <p role="alert" className="rounded-lg border border-red-200 dark:border-red-900 bg-red-50 dark:bg-red-950/40 p-3 text-xs text-red-700 dark:text-red-300">
                {inspectionError}
              </p>
            )}
            {modelError && (
              <p role="alert" className="rounded-lg border border-red-200 dark:border-red-900 bg-red-50 dark:bg-red-950/40 p-3 text-xs text-red-700 dark:text-red-300">
                {modelError}
              </p>
            )}

            <div className="rounded-xl border border-slate-200 dark:border-slate-800 bg-slate-50 dark:bg-slate-950 p-3">
              <p className="text-xs font-medium text-slate-500 dark:text-slate-400">Sección seleccionada</p>
              <h3 className="mt-1 font-semibold text-slate-900 dark:text-slate-100">{selected.label}</h3>
              <p className="mt-1 break-all text-xs text-slate-600 dark:text-slate-400">{selected.description}</p>
              {typeof selected.settingsCount === 'number' && (
                <div className="mt-2 flex flex-wrap gap-1.5 text-[11px]">
                  <span className="rounded bg-white dark:bg-slate-900 px-2 py-0.5 ring-1 ring-slate-200 dark:ring-slate-700">
                    {selected.settingsCount} ajustes
                  </span>
                  <span className="rounded bg-white dark:bg-slate-900 px-2 py-0.5 ring-1 ring-slate-200 dark:ring-slate-700">
                    {selected.blocksCount ?? 0} bloques
                  </span>
                </div>
              )}
            </div>

            {selectedModel && sectionDraft ? (
              <form onSubmit={handleSaveSection} className="space-y-3 rounded-xl border border-slate-200 dark:border-slate-800 p-3">
                <label className="block text-xs font-medium text-slate-700 dark:text-slate-300">
                  Nombre de la sección
                  <input
                    aria-label="Nombre de la sección"
                    value={sectionDraft.name}
                    onChange={(event) => setSectionDraft({ ...sectionDraft, name: event.target.value })}
                    className="mt-1 w-full rounded-lg border border-slate-300 dark:border-slate-700 px-3 py-2 text-sm font-normal text-slate-900 dark:text-slate-100"
                  />
                </label>
                <label className="flex items-center gap-2 text-xs font-medium text-slate-700 dark:text-slate-300">
                  <input
                    type="checkbox"
                    checked={sectionDraft.enabled}
                    onChange={(event) => setSectionDraft({ ...sectionDraft, enabled: event.target.checked })}
                  />
                  Sección visible
                </label>
                <label className="block text-xs font-medium text-slate-700 dark:text-slate-300">
                  Título
                  <input
                    aria-label="Título de la sección"
                    value={sectionDraft.heading}
                    onChange={(event) => setSectionDraft({ ...sectionDraft, heading: event.target.value })}
                    className="mt-1 w-full rounded-lg border border-slate-300 dark:border-slate-700 px-3 py-2 text-sm font-normal text-slate-900 dark:text-slate-100"
                  />
                </label>
                <label className="block text-xs font-medium text-slate-700 dark:text-slate-300">
                  Subtítulo
                  <textarea
                    aria-label="Subtítulo de la sección"
                    rows={2}
                    value={sectionDraft.subheading}
                    onChange={(event) => setSectionDraft({ ...sectionDraft, subheading: event.target.value })}
                    className="mt-1 w-full rounded-lg border border-slate-300 dark:border-slate-700 px-3 py-2 text-sm font-normal text-slate-900 dark:text-slate-100"
                  />
                </label>
                <label className="block text-xs font-medium text-slate-700 dark:text-slate-300">
                  Texto del botón
                  <input
                    aria-label="Texto del botón"
                    value={sectionDraft.buttonLabel}
                    onChange={(event) => setSectionDraft({ ...sectionDraft, buttonLabel: event.target.value })}
                    className="mt-1 w-full rounded-lg border border-slate-300 dark:border-slate-700 px-3 py-2 text-sm font-normal text-slate-900 dark:text-slate-100"
                  />
                </label>
                <div className="grid grid-cols-2 gap-2">
                  <label className="block text-xs font-medium text-slate-700 dark:text-slate-300">
                    Fondo
                    <input
                      aria-label="Color de fondo"
                      value={sectionDraft.backgroundColor}
                      onChange={(event) => setSectionDraft({ ...sectionDraft, backgroundColor: event.target.value })}
                      className="mt-1 w-full rounded-lg border border-slate-300 dark:border-slate-700 px-2 py-1.5 font-mono text-xs text-slate-900 dark:text-slate-100"
                    />
                  </label>
                  <label className="block text-xs font-medium text-slate-700 dark:text-slate-300">
                    Texto
                    <input
                      aria-label="Color de texto"
                      value={sectionDraft.textColor}
                      onChange={(event) => setSectionDraft({ ...sectionDraft, textColor: event.target.value })}
                      className="mt-1 w-full rounded-lg border border-slate-300 dark:border-slate-700 px-2 py-1.5 font-mono text-xs text-slate-900 dark:text-slate-100"
                    />
                  </label>
                </div>
                <p className="text-[11px] leading-relaxed text-slate-500 dark:text-slate-400">
                  Los campos vacíos no sobrescriben el tema. Al guardar, los cambios se aplican a la plantilla activa.
                </p>
                <button
                  type="submit"
                  disabled={savingSection}
                  className="inline-flex w-full items-center justify-center gap-1.5 rounded-lg bg-blue-600 px-3 py-2 text-xs font-semibold text-white hover:bg-blue-700 dark:hover:bg-blue-600 disabled:opacity-50"
                >
                  <Save className="h-3.5 w-3.5" />
                  {savingSection ? 'Guardando...' : 'Guardar sección'}
                </button>
              </form>
            ) : selected.blocks.length > 0 ? (
              <div>
                <p className="mb-2 text-xs font-semibold uppercase tracking-wide text-slate-500 dark:text-slate-400">Bloques</p>
                <ul className="space-y-1.5">
                  {selected.blocks.map((block, index) => (
                    <li key={`${block}-${index}`} className="rounded-lg border border-slate-200 dark:border-slate-800 px-3 py-2 text-xs text-slate-700 dark:text-slate-300">
                      {block}
                    </li>
                  ))}
                </ul>
              </div>
            ) : null}

            {actionNotice && (
              <p role="status" className="rounded-lg border border-emerald-200 dark:border-emerald-900 bg-emerald-50 dark:bg-emerald-950/40 p-2.5 text-xs font-medium text-emerald-700 dark:text-emerald-300">
                {actionNotice}
              </p>
            )}

            {exportResult && (
              <div className="rounded-xl border border-emerald-200 dark:border-emerald-900 bg-emerald-50 dark:bg-emerald-950/40 p-3 text-xs text-emerald-900 dark:text-emerald-100">
                <p className="font-semibold">Tema exportado</p>
                <p className="mt-1 font-mono break-all">{exportResult.outputPath}</p>
                <p className="mt-1">
                  {exportResult.filesCopied} archivos · {exportResult.sectionsUpdated} secciones actualizadas
                </p>
                {exportResult.tokensCssPath && (
                  <p className="mt-1 font-mono break-all">Tokens: {exportResult.tokensCssPath}</p>
                )}
                {exportResult.warnings.length > 0 && (
                  <ul className="mt-1 list-inside list-disc text-amber-900 dark:text-amber-100">
                    {exportResult.warnings.map((warning, index) => (
                      <li key={`${warning}-${index}`}>{warning}</li>
                    ))}
                  </ul>
                )}
              </div>
            )}

            {model && model.tokens.length > 0 && (
              <form onSubmit={handleSaveTokens} className="space-y-2 rounded-xl border border-slate-200 dark:border-slate-800 p-3">
                <p className="text-xs font-semibold uppercase tracking-wide text-slate-500 dark:text-slate-400">Tokens de diseño</p>
                {model.tokens.map((token) => (
                  <label key={token.id} className="flex items-center gap-2 text-xs text-slate-700 dark:text-slate-300">
                    <span className="w-20 shrink-0 font-medium">{token.name}</span>
                    <input
                      aria-label={`Valor de ${token.name}`}
                      value={tokenDrafts[token.id] ?? token.value}
                      onChange={(event) =>
                        setTokenDrafts((prev) => ({ ...prev, [token.id]: event.target.value }))
                      }
                      className="min-w-0 flex-1 rounded-lg border border-slate-300 dark:border-slate-700 px-2 py-1.5 font-mono text-xs text-slate-900 dark:text-slate-100"
                    />
                  </label>
                ))}
                <button
                  type="submit"
                  disabled={savingTokens}
                  className="w-full rounded-lg border border-slate-300 dark:border-slate-700 px-3 py-1.5 text-xs font-medium text-slate-700 dark:text-slate-300 hover:bg-slate-50 dark:hover:bg-slate-800 disabled:opacity-50"
                >
                  {savingTokens ? 'Guardando tokens...' : 'Guardar tokens'}
                </button>
              </form>
            )}

            <div className="space-y-2 rounded-xl border border-slate-200 dark:border-slate-800 p-3">
              <div className="flex items-center gap-1.5 text-xs font-semibold uppercase tracking-wide text-slate-500 dark:text-slate-400">
                <ShieldCheck className="h-3.5 w-3.5" />
                Publicación
              </div>
              <button
                type="button"
                disabled={validatingPublish}
                onClick={() => void handleValidatePublish()}
                className="w-full rounded-lg border border-slate-300 dark:border-slate-700 px-3 py-1.5 text-xs font-medium text-slate-700 dark:text-slate-300 hover:bg-slate-50 dark:hover:bg-slate-800 disabled:opacity-50"
              >
                {validatingPublish ? 'Validando...' : 'Validar publicación'}
              </button>
              {publishReadiness && (
                <div role="status" className="space-y-1 rounded-lg bg-slate-50 dark:bg-slate-950 p-2 text-xs">
                  <p className={publishReadiness.ready ? 'font-semibold text-emerald-700 dark:text-emerald-300' : 'font-semibold text-amber-800 dark:text-amber-200'}>
                    {publishReadiness.ready ? 'Listo para publicar' : 'Requiere ajustes'}
                  </p>
                  <ul className="space-y-1">
                    {publishReadiness.checks.map((item) => (
                      <li key={item.id} className={item.passed ? 'text-slate-700 dark:text-slate-300' : 'text-red-700 dark:text-red-300'}>
                        {item.passed ? '✓' : '✗'} {item.label}
                        {item.detail ? <span className="block text-[11px] text-slate-500 dark:text-slate-400">{item.detail}</span> : null}
                      </li>
                    ))}
                  </ul>
                </div>
              )}
            </div>

            <div className="space-y-2 rounded-xl border border-slate-200 dark:border-slate-800 p-3">
              <div className="flex items-center gap-1.5 text-xs font-semibold uppercase tracking-wide text-slate-500 dark:text-slate-400">
                <History className="h-3.5 w-3.5" />
                Versiones
              </div>
              <form onSubmit={handleCreateVersion} className="flex gap-2">
                <input
                  aria-label="Nombre de la versión"
                  value={versionLabel}
                  onChange={(event) => setVersionLabel(event.target.value)}
                  placeholder="Ej. Antes de cambiar hero"
                  className="min-w-0 flex-1 rounded-lg border border-slate-300 dark:border-slate-700 px-2 py-1.5 text-xs text-slate-900 dark:text-slate-100"
                />
                <button
                  type="submit"
                  disabled={savingVersion}
                  className="shrink-0 rounded-lg bg-slate-900 dark:bg-slate-700 px-2.5 py-1.5 text-xs font-medium text-white hover:bg-slate-800 dark:hover:bg-slate-600 disabled:opacity-50"
                >
                  {savingVersion ? 'Guardando...' : 'Guardar versión'}
                </button>
              </form>
              {versions.length === 0 ? (
                <p className="text-xs text-slate-500 dark:text-slate-400">Sin versiones guardadas.</p>
              ) : (
                <ul className="space-y-1.5">
                  {versions.map((version) => (
                    <li key={version.id} className="rounded-lg border border-slate-200 dark:border-slate-800 p-2 text-xs">
                      <div className="flex items-start justify-between gap-2">
                        <div className="min-w-0">
                          <p className="truncate font-medium text-slate-900 dark:text-slate-100">{version.label}</p>
                          <p className="text-[11px] text-slate-500 dark:text-slate-400">
                            {new Date(version.createdAt).toLocaleString('es-MX')} · {version.sectionsCount} secciones · {version.tokensCount} tokens
                          </p>
                        </div>
                        <button
                          type="button"
                          aria-label={`Restaurar ${version.label}`}
                          disabled={restoringVersionId === version.id}
                          onClick={() => void handleRestoreVersion(version.id)}
                          className="shrink-0 rounded border border-slate-300 dark:border-slate-700 px-2 py-1 font-medium text-slate-700 dark:text-slate-300 hover:bg-slate-50 dark:hover:bg-slate-800 disabled:opacity-50"
                        >
                          {restoringVersionId === version.id ? '...' : 'Restaurar'}
                        </button>
                      </div>
                    </li>
                  ))}
                </ul>
              )}
            </div>

            <div className="space-y-2 rounded-xl border border-slate-200 dark:border-slate-800 p-3">
              <div className="flex items-center gap-1.5 text-xs font-semibold uppercase tracking-wide text-slate-500 dark:text-slate-400">
                <Files className="h-3.5 w-3.5" />
                Assets ({assets.length})
              </div>
              {assets.length === 0 ? (
                <p className="text-xs text-slate-500 dark:text-slate-400">Sin assets locales detectados.</p>
              ) : (
                <ul className="max-h-40 space-y-1 overflow-y-auto text-xs">
                  {assets.map((asset) => (
                    <li key={asset.path} title={asset.path} className="flex items-center justify-between gap-2 rounded bg-slate-50 dark:bg-slate-950 px-2 py-1">
                      <span className="truncate font-mono text-[11px] text-slate-700 dark:text-slate-300">{asset.name}</span>
                      <span className="shrink-0 text-[10px] text-slate-500 dark:text-slate-400">{asset.kind} · {formatBytes(asset.sizeBytes)}</span>
                    </li>
                  ))}
                </ul>
              )}
            </div>

            {applyResult && (
              <div role="status" className="rounded-xl border border-sky-200 dark:border-sky-900 bg-sky-50 dark:bg-sky-950/40 p-3 text-xs text-sky-900 dark:text-sky-100">
                <p className="font-semibold">Cambios aplicados al tema</p>
                {applyResult.templatePath && (
                  <p className="mt-1 break-all font-mono">{applyResult.templatePath}</p>
                )}
                <p className="mt-1">
                  {applyResult.sectionsUpdated} secciones · {applyResult.templateInstancesUpdated} instancias · {applyResult.settingsUpdated} ajustes
                </p>
                {applyResult.filesChanged.length > 0 && (
                  <ul className="mt-2 max-h-32 space-y-0.5 overflow-y-auto font-mono text-[10px]">
                    {applyResult.filesChanged.map((file) => <li key={file}>{file}</li>)}
                  </ul>
                )}
              </div>
            )}

            {inspection && (
              <div className="rounded-xl border border-slate-200 dark:border-slate-800 p-3">
                <div className="mb-2 flex items-center gap-1.5 text-xs font-semibold uppercase tracking-wide text-slate-500 dark:text-slate-400">
                  <FileCode2 className="h-3.5 w-3.5" />
                  Tema {PLATFORM_LABELS[project.platform]}
                </div>
                <p className="text-sm font-semibold text-slate-900 dark:text-slate-100">
                  {inspection.themeName ?? project.name}
                </p>
                <p className="text-xs text-slate-600 dark:text-slate-400">
                  {inspection.themeAuthor ?? (inspection.mode ? `Modo ${inspection.mode}` : 'Autor no especificado')}
                </p>
                <dl className="mt-3 grid grid-cols-2 gap-2 text-xs">
                  <div className="rounded-lg bg-slate-50 dark:bg-slate-950 p-2">
                    <dt className="text-slate-500 dark:text-slate-400">Layouts</dt>
                    <dd className="font-semibold text-slate-900 dark:text-slate-100">{inspection.layouts.length}</dd>
                  </div>
                  <div className="rounded-lg bg-slate-50 dark:bg-slate-950 p-2">
                    <dt className="text-slate-500 dark:text-slate-400">Templates</dt>
                    <dd className="font-semibold text-slate-900 dark:text-slate-100">{inspection.templates.length}</dd>
                  </div>
                  <div className="rounded-lg bg-slate-50 dark:bg-slate-950 p-2">
                    <dt className="text-slate-500 dark:text-slate-400">Snippets</dt>
                    <dd className="font-semibold text-slate-900 dark:text-slate-100">{inspection.snippetsCount}</dd>
                  </div>
                  <div className="rounded-lg bg-slate-50 dark:bg-slate-950 p-2">
                    <dt className="text-slate-500 dark:text-slate-400">Assets</dt>
                    <dd className="font-semibold text-slate-900 dark:text-slate-100">{inspection.assetsCount}</dd>
                  </div>
                </dl>
                {inspection.templates.length > 0 && (
                  <p className="mt-3 text-[11px] text-slate-500 dark:text-slate-400">
                    Templates: {inspection.templates.map((template) => `${template.id}.${template.kind}`).join(', ')}
                  </p>
                )}
              </div>
            )}

            {warnings.length > 0 && (
              <div className="rounded-xl border border-amber-200 dark:border-amber-900 bg-amber-50 dark:bg-amber-950/40 p-3 text-xs text-amber-900 dark:text-amber-100">
                <p className="mb-1 font-semibold">Advertencias del tema</p>
                <ul className="list-inside list-disc space-y-1">
                  {warnings.map((warning, index) => (
                    <li key={`${warning}-${index}`}>{warning}</li>
                  ))}
                </ul>
              </div>
            )}
          </div>
        </aside>
      </div>
      <AgentTerminalPanel
        project={project}
        templateId={activeTemplate?.id ?? null}
        templateSectionKeys={activeTemplate?.sections ?? []}
        sectionId={selectedModel?.id ?? null}
        sectionKey={selectedModel?.sectionKey ?? selected.id}
        sectionLabel={selected.label}
        device={device}
        viewMode={previewTab === 'store' ? 'Tienda real' : 'Modelo'}
      />
      </div>
    </div>
  );
}
