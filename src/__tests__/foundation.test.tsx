import { render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';

import App from '../App';
import * as agentTerminalIpc from '../lib/agent-terminal-ipc';
import * as designAgentsIpc from '../lib/design-agents-ipc';
import * as designContextIpc from '../lib/design-context-ipc';
import * as designIpc from '../lib/design-ipc';
import * as shopify from '../lib/shopify-ipc';
import * as shopifyPreview from '../lib/shopify-preview-ipc';
import * as tauri from '../lib/tauri';
import * as themeModelIpc from '../lib/theme-model-ipc';
import * as themeTools from '../lib/theme-tools-ipc';
import * as themeWriteback from '../lib/theme-writeback-ipc';
import * as tiendanube from '../lib/tiendanube-ipc';
import type { ProjectDto } from '../types/project';
import type { ShopifyThemeInspectionDto } from '../types/shopify';
import type { ThemeModelDto } from '../types/theme-model';

vi.mock('../lib/tauri', async () => ({
  ...await vi.importActual<typeof import('../lib/tauri')>('../lib/tauri'),
  listProjects: vi.fn(),
  createProject: vi.fn(),
  updateProject: vi.fn(),
  deleteProject: vi.fn(),
  openProjectFolder: vi.fn(),
  pickThemeDirectory: vi.fn(),
  pickExportDirectory: vi.fn(),
}));

vi.mock('../lib/shopify-ipc', () => ({
  inspectShopifyTheme: vi.fn(),
  exportShopifyTheme: vi.fn(),
}));

vi.mock('../lib/design-ipc', () => ({
  loadDesignDocument: vi.fn(),
  saveDesignDocument: vi.fn(),
}));

vi.mock('../lib/design-agents-ipc', () => ({
  listDesignAgents: vi.fn(),
  runDesignOrchestration: vi.fn(),
  listDesignAgentRuns: vi.fn(),
}));

vi.mock('../lib/agent-terminal-ipc', () => ({
  startAgentTerminal: vi.fn(),
  writeAgentTerminal: vi.fn(),
  resizeAgentTerminal: vi.fn(),
  closeAgentTerminal: vi.fn(),
}));

vi.mock('@xterm/xterm', () => ({
  Terminal: class {
    loadAddon() {}
    open() {}
    write() {}
    focus() {}
    dispose() {}
    onData() {
      return { dispose() {} };
    }
    onResize() {
      return { dispose() {} };
    }
  },
}));

vi.mock('@xterm/addon-fit', () => ({
  FitAddon: class {
    fit() {}
  },
}));

vi.mock('../lib/design-context-ipc', () => ({
  getProjectDesignContext: vi.fn(),
  refreshProjectDesignContext: vi.fn(),
  updateProjectDesignContextNotes: vi.fn(),
}));

vi.mock('../lib/shopify-preview-ipc', () => ({
  getStorefrontPreviewState: vi.fn(),
  startStorefrontPreview: vi.fn(),
  stopStorefrontPreview: vi.fn(),
}));

vi.mock('../lib/theme-model-ipc', () => ({
  loadThemeModel: vi.fn(),
  updateThemeSection: vi.fn(),
  updateDesignToken: vi.fn(),
}));

vi.mock('../lib/tiendanube-ipc', () => ({
  inspectTiendanubeTheme: vi.fn(),
  exportTiendanubeTheme: vi.fn(),
}));

vi.mock('../lib/theme-tools-ipc', () => ({
  listThemeAssets: vi.fn(),
  createThemeVersion: vi.fn(),
  listThemeVersions: vi.fn(),
  restoreThemeVersion: vi.fn(),
  validateThemeForPublish: vi.fn(),
  exportThemeZip: vi.fn(),
}));

vi.mock('../lib/theme-writeback-ipc', () => ({
  applyThemeModelToSource: vi.fn(),
}));

const project: ProjectDto = {
  id: 'p1',
  name: 'Dawn local',
  description: 'Tema base de prueba',
  platform: 'shopify',
  themePath: '/temas/dawn',
  createdAt: '2026-12-21T00:00:00Z',
  updatedAt: '2026-12-21T00:00:00Z',
};

const themeModel: ThemeModelDto = {
  projectId: 'p1',
  pages: [
    { id: 'page-1', projectId: 'p1', name: 'index', templateKey: 'index', kind: 'json', orderIndex: 0 },
    { id: 'page-2', projectId: 'p1', name: 'product', templateKey: 'product', kind: 'liquid', orderIndex: 1 },
  ],
  sections: [
    {
      id: 'sec-hero',
      projectId: 'p1',
      sectionKey: 'hero',
      name: 'Hero principal',
      kind: 'shopify',
      enabled: true,
      orderIndex: 0,
      settings: {
        heading: 'Hero principal',
        subheading: 'Bienvenido a la tienda',
        buttonLabel: 'Comprar ahora',
        backgroundColor: '#ffffff',
        textColor: '#0f172a',
      },
    },
    {
      id: 'sec-featured',
      projectId: 'p1',
      sectionKey: 'featured',
      name: 'Productos destacados',
      kind: 'shopify',
      enabled: true,
      orderIndex: 1,
      settings: {
        heading: 'Productos destacados',
        subheading: 'Lo más vendido',
        buttonLabel: 'Ver todos',
        backgroundColor: '#f8fafc',
        textColor: '#0f172a',
      },
    },
  ],
  tokens: [
    { id: 'tok-1', projectId: 'p1', name: 'Primario', value: '#15803d', category: 'color', orderIndex: 0 },
    { id: 'tok-2', projectId: 'p1', name: 'Texto', value: '#0f172a', category: 'color', orderIndex: 1 },
  ],
};

const projectTn: ProjectDto = {
  id: 'tn1',
  name: 'Ipanema local',
  description: 'Tema Tiendanube de prueba',
  platform: 'tiendanube',
  themePath: '/temas/ipanema',
  createdAt: '2026-12-21T00:00:00Z',
  updatedAt: '2026-12-21T00:00:00Z',
};

const tnInspection = {
  projectId: 'tn1',
  valid: true,
  mode: 'sectionable',
  themeRoot: '/temas/ipanema',
  themeName: 'Ipanema Local',
  hasSettingsSchema: true,
  layouts: ['layouts/layout.tpl'],
  sections: [
    {
      id: 'hero',
      name: 'Hero TN',
      path: 'sections/hero.tpl',
      schemaValid: true,
      settingsCount: 2,
      blocksCount: 1,
    },
  ],
  templates: [{ id: 'pages/home', kind: 'json', path: 'templates/pages/home.json', sections: ['hero'] }],
  blocksCount: 1,
  snippetsCount: 1,
  assetsCount: 1,
  configFiles: ['config/settings_schema.json'],
  warnings: [],
};

const tnModel: ThemeModelDto = {
  projectId: 'tn1',
  pages: [
    { id: 'tn-page-1', projectId: 'tn1', name: 'pages/home', templateKey: 'pages/home', kind: 'json', orderIndex: 0 },
  ],
  sections: [
    {
      id: 'tn-sec-hero',
      projectId: 'tn1',
      sectionKey: 'hero',
      name: 'Hero TN',
      kind: 'tiendanube',
      enabled: true,
      orderIndex: 0,
      settings: {
        heading: 'Hero TN',
        subheading: 'sections/hero.tpl',
        buttonLabel: 'Comprar ahora',
        backgroundColor: '#ffffff',
        textColor: '#0f172a',
      },
    },
  ],
  tokens: [
    { id: 'tn-tok-1', projectId: 'tn1', name: 'Primario', value: '#2563eb', category: 'color', orderIndex: 0 },
  ],
};

const designDoc = {
  name: 'Home rediseño',
  frames: [
    { id: 'frame-desktop', name: 'Inicio — Escritorio', kind: 'desktop' as const, x: 80, y: 80, width: 1440, height: 900, background: '#ffffff' },
    { id: 'frame-mobile', name: 'Inicio — Móvil', kind: 'mobile' as const, x: 1640, y: 80, width: 390, height: 844, background: '#f8fafc' },
  ],
  nodes: [],
};

const inspection: ShopifyThemeInspectionDto = {
  projectId: 'p1',
  valid: true,
  themeRoot: '/temas/dawn',
  themeName: 'Dawn Local',
  themeVersion: '1.0.0',
  themeAuthor: 'Codefy',
  hasSettingsSchema: true,
  layouts: ['layout/theme.liquid'],
  sections: [
    {
      id: 'hero',
      name: 'Hero principal',
      path: 'sections/hero.liquid',
      schemaValid: true,
      settingsCount: 3,
      blocksCount: 1,
    },
    {
      id: 'featured',
      name: 'Productos destacados',
      path: 'sections/featured.liquid',
      schemaValid: true,
      settingsCount: 2,
      blocksCount: 4,
    },
  ],
  templates: [
    { id: 'index', kind: 'json', path: 'templates/index.json', sections: ['hero', 'featured'] },
    { id: 'product', kind: 'json', path: 'templates/product.json', sections: ['hero'] },
  ],
  snippetsCount: 1,
  assetsCount: 2,
  warnings: [],
};

beforeEach(() => {
  vi.resetAllMocks();
  try {
    window.localStorage.clear();
  } catch {
    // jsdom puede no exponer localStorage
  }
  document.documentElement.classList.remove('dark');
  vi.mocked(tauri.listProjects).mockResolvedValue([project]);
  vi.mocked(tauri.createProject).mockResolvedValue(project);
  vi.mocked(tauri.updateProject).mockResolvedValue(project);
  vi.mocked(tauri.deleteProject).mockResolvedValue(undefined);
  vi.mocked(tauri.openProjectFolder).mockResolvedValue(undefined);
  vi.mocked(tauri.pickThemeDirectory).mockResolvedValue('/temas/dawn');
  vi.mocked(tauri.pickExportDirectory).mockResolvedValue('/exports');
  vi.mocked(shopify.inspectShopifyTheme).mockResolvedValue(inspection);
  vi.mocked(tiendanube.inspectTiendanubeTheme).mockResolvedValue(tnInspection);
  vi.mocked(tiendanube.exportTiendanubeTheme).mockResolvedValue({
    projectId: 'tn1',
    outputPath: '/exports/ipanema-local-export',
    filesCopied: 7,
    sectionsUpdated: 1,
    tokensCssPath: '/exports/ipanema-local-export/static/css/theme-studio-tokens.css',
    manifestPath: '/exports/ipanema-local-export/config/theme_studio.json',
    valid: true,
    mode: 'sectionable',
    warnings: [],
  });
  vi.mocked(shopify.exportShopifyTheme).mockResolvedValue({
    projectId: 'p1',
    outputPath: '/exports/dawn-local-export',
    filesCopied: 12,
    sectionsUpdated: 2,
    tokensCssPath: '/exports/dawn-local-export/assets/theme-studio-tokens.css',
    manifestPath: '/exports/dawn-local-export/config/theme_studio.json',
    valid: true,
    warnings: [],
  });
  vi.mocked(themeModelIpc.loadThemeModel).mockResolvedValue(themeModel);
  vi.mocked(themeModelIpc.updateThemeSection).mockImplementation(async (input) => {
    const existing = themeModel.sections.find((section) => section.id === input.id);
    if (!existing) throw new Error('missing');
    return { ...existing, name: input.name, enabled: input.enabled, settings: input.settings };
  });
  vi.mocked(themeModelIpc.updateDesignToken).mockImplementation(async (input) => {
    const existing = themeModel.tokens.find((token) => token.id === input.id);
    if (!existing) throw new Error('missing');
    return { ...existing, value: input.value };
  });
  vi.mocked(themeTools.listThemeAssets).mockResolvedValue([
    { path: 'assets/app.js', name: 'app.js', kind: 'js', sizeBytes: 2048 },
    { path: 'assets/logo.png', name: 'logo.png', kind: 'image', sizeBytes: 4096 },
  ]);
  vi.mocked(themeTools.listThemeVersions).mockResolvedValue([
    {
      id: 'ver-base',
      projectId: 'p1',
      label: 'Base',
      createdAt: '2026-12-21T00:00:00Z',
      pagesCount: 2,
      sectionsCount: 2,
      tokensCount: 2,
    },
  ]);
  vi.mocked(themeTools.createThemeVersion).mockResolvedValue({
    id: 'ver-new',
    projectId: 'p1',
    label: 'Antes de cambios',
    createdAt: '2026-12-21T01:00:00Z',
    pagesCount: 2,
    sectionsCount: 2,
    tokensCount: 2,
  });
  vi.mocked(themeTools.restoreThemeVersion).mockResolvedValue(themeModel);
  vi.mocked(themeTools.validateThemeForPublish).mockResolvedValue({
    projectId: 'p1',
    ready: true,
    checks: [
      { id: 'theme_structure', label: 'Estructura del tema válida', passed: true, detail: null },
      { id: 'design_tokens', label: 'Tokens de diseño definidos', passed: true, detail: '2 tokens.' },
    ],
  });
  vi.mocked(themeTools.exportThemeZip).mockResolvedValue({
    projectId: 'p1',
    outputPath: '/exports/dawn-local-export.zip',
    filesAdded: 12,
    sectionsUpdated: 2,
    valid: true,
    warnings: [],
  });
  vi.mocked(shopifyPreview.getStorefrontPreviewState).mockResolvedValue({
    projectId: 'p1',
    store: 'ahkimpech.myshopify.com',
    themeId: '191507464428',
    port: 9292,
    running: false,
    ready: false,
    url: null,
    message: null,
  });
  vi.mocked(shopifyPreview.startStorefrontPreview).mockResolvedValue({
    projectId: 'p1',
    store: 'ahkimpech.myshopify.com',
    themeId: '191507464428',
    port: 9292,
    running: true,
    ready: true,
    url: 'http://127.0.0.1:9292',
    message: null,
  });
  vi.mocked(shopifyPreview.stopStorefrontPreview).mockResolvedValue({
    projectId: 'p1',
    store: 'ahkimpech.myshopify.com',
    themeId: '191507464428',
    port: 9292,
    running: false,
    ready: false,
    url: null,
    message: 'Vista previa detenida.',
  });
  vi.mocked(themeWriteback.applyThemeModelToSource).mockResolvedValue({
    projectId: 'p1',
    templatePath: 'templates/index.json',
    sectionsUpdated: 1,
    templateInstancesUpdated: 1,
    settingsUpdated: 3,
    tokensCssWritten: true,
    manifestWritten: true,
    filesChanged: ['sections/hero.liquid', 'templates/index.json', 'assets/theme-studio-tokens.css'],
  });
  vi.mocked(designIpc.loadDesignDocument).mockResolvedValue(designDoc);
  vi.mocked(designIpc.saveDesignDocument).mockImplementation(async (input) => ({
    ...input.document,
    updatedAt: '2026-12-21T02:00:00Z',
  }));
  vi.mocked(designAgentsIpc.listDesignAgents).mockResolvedValue([
    { id: 'claude', name: 'Claude', available: true, model: null, description: 'Planner' },
    { id: 'codex', name: 'ChatGPT (Codex)', available: true, model: null, description: 'Páginas' },
    { id: 'opencode', name: 'OpenCode Go', available: true, model: 'opencode-go/deepseek-v4.1-flash', description: 'Sistema' },
    { id: 'antigravity', name: 'Antigravity', available: true, model: null, description: 'Crítica' },
  ]);
  vi.mocked(designAgentsIpc.listDesignAgentRuns).mockResolvedValue([]);
  vi.mocked(agentTerminalIpc.startAgentTerminal).mockImplementation(async (input) => ({
    sessionId: `term-${input.agentId}`,
    agentId: input.agentId,
    agentName: input.agentId === 'codex' ? 'ChatGPT (Codex)' : input.agentId === 'opencode' ? 'OpenCode Go' : input.agentId === 'antigravity' ? 'Antigravity' : 'Claude',
    projectId: input.projectId,
    contextPath: `/data/agent-context/${input.projectId}/term-${input.agentId}.md`,
    workingDirectory: input.projectId === 'p1' ? '/temas/dawn' : '/temas/tiendanube',
  }));
  vi.mocked(agentTerminalIpc.writeAgentTerminal).mockResolvedValue(undefined);
  vi.mocked(agentTerminalIpc.resizeAgentTerminal).mockResolvedValue(undefined);
  vi.mocked(agentTerminalIpc.closeAgentTerminal).mockResolvedValue(undefined);
  vi.mocked(designAgentsIpc.runDesignOrchestration).mockResolvedValue({
    id: 'run-1',
    projectId: 'p1',
    brief: 'Rediseñar home premium',
    coordinator: 'claude',
    specialists: ['codex', 'opencode', 'antigravity'],
    status: 'succeeded',
    resultMarkdown: '# Propuesta final de agentes\n\nHero editorial.',
    document: {
      name: 'Home agentes',
      frames: [
        { id: 'agent-d', name: 'Agente — Escritorio', kind: 'desktop', x: 80, y: 80, width: 1440, height: 900, background: '#ffffff' },
        { id: 'agent-m', name: 'Agente — Móvil', kind: 'mobile', x: 1640, y: 80, width: 390, height: 844, background: '#f8fafc' },
      ],
      nodes: [
        { id: 'an1', frameId: 'agent-d', kind: 'text', name: 'Título agente', x: 100, y: 100, width: 500, height: 80, content: 'Propuesta del agente', color: '#0f172a', fontSize: 48, fontWeight: '700', textAlign: 'left', opacity: 1 },
      ],
      updatedAt: null,
    },
    stages: [
      { role: 'Plan y dirección creativa', agent: 'claude', output: 'Plan de prueba', error: null },
      { role: 'Diseñador/a de páginas y UX', agent: 'codex', output: 'Páginas de prueba', error: null },
      { role: 'Síntesis y documento aplicable', agent: 'claude', output: 'Propuesta final de agentes', error: null },
    ],
    error: null,
    createdAt: '2026-12-21T03:00:00Z',
    updatedAt: '2026-12-21T03:00:00Z',
  });
  const designContext = {
    projectId: 'p1',
    projectName: 'Dawn local',
    platform: 'shopify',
    colors: [
      { name: 'color_primary', value: '#c8102e', source: 'config/settings_data.json' },
      { name: 'background_color', value: '#ffffff', source: 'config/settings_data.json' },
    ],
    typography: [{ name: 'font_headings', value: 'Poppins', source: 'config/settings_data.json' }],
    borders: [{ name: 'button_radius', value: '12', source: 'config/settings_data.json' }],
    spacing: [{ name: 'section_spacing', value: '32', source: 'config/settings_data.json' }],
    shadows: [],
    other: [],
    notes: null,
    source: 'Tema Shopify · extraído automáticamente',
    updatedAt: '2026-12-21T02:00:00Z',
  };
  vi.mocked(designContextIpc.getProjectDesignContext).mockResolvedValue(designContext);
  vi.mocked(designContextIpc.refreshProjectDesignContext).mockResolvedValue({
    ...designContext,
    colors: [{ name: 'color_primary', value: '#abcdef', source: 'config/settings_data.json' }],
    notes: 'Notas guardadas',
  });
  vi.mocked(designContextIpc.updateProjectDesignContextNotes).mockImplementation(async (input) => ({
    ...designContext,
    notes: input.notes,
  }));
});

describe('Fundación del editor', () => {
  it('lista proyectos y abre el shell visual del editor', async () => {
    const user = userEvent.setup();
    render(<App />);

    expect(await screen.findByText('Dawn local')).toBeVisible();
    expect(screen.getAllByText('Shopify').length).toBeGreaterThan(0);
    expect(screen.getByText('/temas/dawn')).toBeVisible();

    await user.click(screen.getByRole('button', { name: 'Abrir editor' }));
    expect(screen.getByText('Estructura')).toBeVisible();
    await user.click(screen.getByRole('button', { name: 'Modelo' }));
    expect(screen.getByTitle('Vista previa del tema')).toBeInTheDocument();
    expect((await screen.findAllByText('Hero principal')).length).toBeGreaterThan(0);
    expect(shopify.inspectShopifyTheme).toHaveBeenCalledWith('p1');
    expect(themeModelIpc.loadThemeModel).toHaveBeenCalledWith('p1');
    expect(screen.getByText('Tema Shopify')).toBeVisible();
    expect(screen.getByText(/index.json, product.json/)).toBeVisible();
    expect(screen.getByLabelText('Template / página')).toHaveValue('index');
    expect(screen.getByText(/2 secciones en index/)).toBeVisible();
    expect(await screen.findByRole('button', { name: 'Guardar sección' })).toBeVisible();

    await user.click(screen.getByRole('button', { name: /Productos destacados/ }));
    expect(screen.getByRole('heading', { name: 'Productos destacados' })).toBeVisible();
    expect(screen.getByText('Tokens de diseño')).toBeVisible();

    await user.click(screen.getByRole('button', { name: 'Proyectos' }));
    expect(screen.getByRole('heading', { name: 'Proyectos' })).toBeVisible();
  });

  it('crea un proyecto Shopify seleccionando carpeta local', async () => {
    vi.mocked(tauri.listProjects)
      .mockResolvedValueOnce([])
      .mockResolvedValue([project]);
    const user = userEvent.setup();
    render(<App />);

    await user.click(await screen.findByRole('button', { name: 'Crear primer proyecto' }));
    const dialog = within(screen.getByRole('dialog'));
    await user.click(dialog.getByRole('button', { name: 'Crear proyecto' }));
    expect(dialog.getByRole('alert')).toHaveTextContent('El nombre del proyecto es obligatorio');

    await user.type(dialog.getByLabelText(/Nombre del proyecto/), 'Dawn local');
    await user.click(dialog.getByRole('button', { name: 'Seleccionar carpeta' }));
    await waitFor(() => expect(dialog.getByText('/temas/dawn')).toBeVisible());

    await user.click(dialog.getByRole('button', { name: 'Crear proyecto' }));
    await waitFor(() => expect(tauri.createProject).toHaveBeenCalledWith({
      name: 'Dawn local',
      description: '',
      platform: 'shopify',
      themePath: '/temas/dawn',
    }));
    expect(await screen.findByText('Tema base de prueba')).toBeVisible();
  });

  it('edita y guarda una sección y los tokens del modelo de tema', async () => {
    const user = userEvent.setup();
    render(<App />);
    await screen.findByText('Dawn local');
    await user.click(screen.getByRole('button', { name: 'Abrir editor' }));
    await screen.findByRole('button', { name: 'Guardar sección' });

    await user.click(screen.getByRole('button', { name: /Productos destacados/ }));
    const nameInput = screen.getByLabelText('Nombre de la sección');
    await user.clear(nameInput);
    await user.type(nameInput, 'Carrusel de productos');
    const titleInput = screen.getByLabelText('Título de la sección');
    await user.clear(titleInput);
    await user.type(titleInput, 'Nuevos lanzamientos');
    await user.click(screen.getByLabelText('Sección visible'));
    await user.click(screen.getByRole('button', { name: 'Guardar sección' }));

    await waitFor(() => expect(themeModelIpc.updateThemeSection).toHaveBeenCalledWith({
      id: 'sec-featured',
      name: 'Carrusel de productos',
      enabled: false,
      settings: {
        heading: 'Nuevos lanzamientos',
        subheading: 'Lo más vendido',
        buttonLabel: 'Ver todos',
        backgroundColor: '#f8fafc',
        textColor: '#0f172a',
      },
    }));
    expect(await screen.findByText('Sección guardada.')).toBeVisible();
    expect(themeWriteback.applyThemeModelToSource).toHaveBeenCalledWith({
      projectId: 'p1',
      templateId: 'index',
    });

    const tokenInput = screen.getByLabelText('Valor de Primario');
    await user.clear(tokenInput);
    await user.type(tokenInput, '#111111');
    await user.click(screen.getByRole('button', { name: 'Guardar tokens' }));
    await waitFor(() => expect(themeModelIpc.updateDesignToken).toHaveBeenCalledWith({
      id: 'tok-1',
      value: '#111111',
    }));
    expect(await screen.findByText('Tokens guardados.')).toBeVisible();
  });

  it('exporta el tema Shopify al destino seleccionado', async () => {
    const user = userEvent.setup();
    render(<App />);
    await screen.findByText('Dawn local');
    await user.click(screen.getByRole('button', { name: 'Abrir editor' }));
    await screen.findByRole('button', { name: 'Guardar sección' });

    await user.click(screen.getByRole('button', { name: 'Exportar tema' }));
    await waitFor(() => expect(shopify.exportShopifyTheme).toHaveBeenCalledWith('p1', '/exports'));
    expect(await screen.findByText('Tema exportado')).toBeVisible();
    expect(screen.getByText('/exports/dawn-local-export')).toBeVisible();
    expect(screen.getByText('12 archivos · 2 secciones actualizadas')).toBeVisible();
  });

  it('abre, edita y exporta un proyecto Tiendanube', async () => {
    vi.mocked(tauri.listProjects).mockResolvedValue([projectTn]);
    vi.mocked(themeModelIpc.loadThemeModel).mockResolvedValue(tnModel);
    const user = userEvent.setup();
    render(<App />);
    expect(await screen.findByText('Ipanema local')).toBeVisible();
    await user.click(screen.getByRole('button', { name: 'Abrir editor' }));

    expect((await screen.findAllByText('Hero TN')).length).toBeGreaterThan(0);
    expect(tiendanube.inspectTiendanubeTheme).toHaveBeenCalledWith('tn1');
    expect(screen.getByText('Tema Tiendanube')).toBeVisible();
    expect(screen.getByText('Modo sectionable')).toBeVisible();
    expect(await screen.findByRole('button', { name: 'Guardar sección' })).toBeVisible();

    await user.click(screen.getByRole('button', { name: 'Exportar tema' }));
    await waitFor(() => expect(tiendanube.exportTiendanubeTheme).toHaveBeenCalledWith('tn1', '/exports'));
    expect(await screen.findByText('/exports/ipanema-local-export')).toBeVisible();
  });

  it('gestiona versiones, valida publicación y exporta ZIP', async () => {
    const user = userEvent.setup();
    render(<App />);
    await screen.findByText('Dawn local');
    await user.click(screen.getByRole('button', { name: 'Abrir editor' }));
    await screen.findByRole('button', { name: 'Guardar sección' });

    expect(await screen.findByText('app.js')).toBeVisible();
    expect(screen.getByText('Base')).toBeVisible();
    expect(themeTools.listThemeAssets).toHaveBeenCalledWith('p1');

    await user.type(screen.getByLabelText('Nombre de la versión'), 'Antes de cambios');
    await user.click(screen.getByRole('button', { name: 'Guardar versión' }));
    await waitFor(() => expect(themeTools.createThemeVersion).toHaveBeenCalledWith('p1', 'Antes de cambios'));
    expect(await screen.findByText('Versión guardada.')).toBeVisible();
    expect(screen.getByText('Antes de cambios')).toBeVisible();

    await user.click(screen.getByRole('button', { name: 'Restaurar Base' }));
    await waitFor(() => expect(themeTools.restoreThemeVersion).toHaveBeenCalledWith('ver-base'));
    expect(await screen.findByText('Versión restaurada.')).toBeVisible();

    await user.click(screen.getByRole('button', { name: 'Validar publicación' }));
    await waitFor(() => expect(themeTools.validateThemeForPublish).toHaveBeenCalledWith('p1'));
    expect(await screen.findByText('Listo para publicar')).toBeVisible();
    expect(screen.getByText(/Estructura del tema válida/)).toBeVisible();

    await user.click(screen.getByRole('button', { name: 'Exportar ZIP' }));
    await waitFor(() => expect(themeTools.exportThemeZip).toHaveBeenCalledWith('p1', '/exports'));
    expect(await screen.findByText('/exports/dawn-local-export.zip')).toBeVisible();
  });

  it('inicia la vista previa real de Shopify con theme dev', async () => {
    const user = userEvent.setup();
    render(<App />);
    await screen.findByText('Dawn local');
    await user.click(screen.getByRole('button', { name: 'Abrir editor' }));

    const storeInput = await screen.findByLabelText('Tienda Shopify');
    await waitFor(() => expect(storeInput).toHaveValue('ahkimpech.myshopify.com'));
    expect(screen.getByLabelText('Theme ID')).toHaveValue('191507464428');
    await user.click(screen.getByRole('button', { name: 'Iniciar tienda real' }));
    await waitFor(() => expect(shopifyPreview.startStorefrontPreview).toHaveBeenCalledWith({
      projectId: 'p1',
      store: 'ahkimpech.myshopify.com',
      themeId: '191507464428',
      port: 9292,
    }));
    const frame = await screen.findByTitle('Tienda Shopify real');
    expect(frame).toHaveAttribute('src', 'http://127.0.0.1:9292');
    expect(screen.getByText('Shopify CLI · en vivo')).toBeVisible();
  });

  it('aplica el modelo al tema actual desde el botón Aplicar al tema', async () => {
    const user = userEvent.setup();
    render(<App />);
    await screen.findByText('Dawn local');
    await user.click(screen.getByRole('button', { name: 'Abrir editor' }));
    await screen.findByRole('button', { name: 'Guardar sección' });

    await user.click(screen.getByRole('button', { name: 'Aplicar al tema' }));
    await waitFor(() => expect(themeWriteback.applyThemeModelToSource).toHaveBeenCalledWith({
      projectId: 'p1',
      templateId: 'index',
    }));
    expect(await screen.findByText('Cambios aplicados al tema')).toBeVisible();
    expect(screen.getAllByText('templates/index.json').length).toBeGreaterThan(0);
    expect(screen.getByText(/1 secciones · 1 instancias · 3 ajustes/)).toBeVisible();
    expect(screen.getByText('Cambios aplicados al tema.')).toBeVisible();
  });

  it('abre el lienzo de diseño, agrega capas y guarda el documento', async () => {
    const user = userEvent.setup();
    render(<App />);
    await screen.findByText('Dawn local');
    await user.click(screen.getByRole('button', { name: 'Diseñar' }));

    expect(await screen.findByRole('heading', { name: 'Diseño · Dawn local' })).toBeVisible();
    expect(designIpc.loadDesignDocument).toHaveBeenCalledWith('p1');
    expect(screen.getByText('Inicio — Escritorio')).toBeVisible();
    expect(screen.getByText('Inicio — Móvil')).toBeVisible();

    await user.click(screen.getByRole('button', { name: 'Agregar texto' }));
    const content = await screen.findByLabelText('Contenido');
    await user.clear(content);
    await user.type(content, 'Nuevo título');
    expect(screen.getAllByText('Nuevo título').length).toBeGreaterThan(0);

    await user.click(screen.getByRole('button', { name: '+ Desktop' }));
    expect((await screen.findAllByText(/Página 3 — Escritorio/)).length).toBeGreaterThan(0);

    await user.click(screen.getByRole('button', { name: 'Guardar diseño' }));
    await waitFor(() => expect(designIpc.saveDesignDocument).toHaveBeenCalled());
    const payload = vi.mocked(designIpc.saveDesignDocument).mock.calls[0][0];
    expect(payload.projectId).toBe('p1');
    expect(payload.document.nodes).toHaveLength(1);
    expect(payload.document.nodes[0].content).toBe('Nuevo título');
    expect(payload.document.frames).toHaveLength(3);
    expect(await screen.findByText('Diseño guardado.')).toBeVisible();
  });

  it('orquesta agentes de diseño y aplica la propuesta al lienzo', async () => {
    const user = userEvent.setup();
    render(<App />);
    await screen.findByText('Dawn local');
    await user.click(screen.getByRole('button', { name: 'Diseñar' }));
    await screen.findByRole('heading', { name: 'Diseño · Dawn local' });

    await user.click(screen.getByRole('button', { name: 'Agentes IA' }));
    const dialog = await screen.findByRole('dialog', { name: 'Orquestación de diseño IA' });
    expect(await screen.findByLabelText('Brief de diseño')).toBeVisible();
    expect(designAgentsIpc.listDesignAgents).toHaveBeenCalled();
    expect(dialog).toBeVisible();

    await user.type(screen.getByLabelText('Brief de diseño'), 'Rediseñar home premium');
    await user.click(screen.getByRole('button', { name: 'Orquestar diseño' }));
    await waitFor(() => expect(designAgentsIpc.runDesignOrchestration).toHaveBeenCalledWith({
      projectId: 'p1',
      brief: 'Rediseñar home premium',
      coordinator: 'claude',
      specialists: [],
      parallelSpecialists: false,
    }));
    expect(await screen.findByText('Propuesta final')).toBeVisible();
    expect(screen.getByText(/# Propuesta final de agentes/)).toBeVisible();

    // La propuesta se aplica y guarda automáticamente al terminar la orquestación.
    await waitFor(() => expect(designIpc.saveDesignDocument).toHaveBeenCalled());
    expect((await screen.findAllByText(/Agente — Escritorio/)).length).toBeGreaterThan(0);
    expect(screen.getAllByText('Propuesta del agente').length).toBeGreaterThan(0);
    expect(screen.getAllByText(/Propuesta aplicada al lienzo/).length).toBeGreaterThan(0);
    expect(screen.getByRole('button', { name: 'Aplicar propuesta al lienzo' })).toBeVisible();

    await user.click(screen.getByRole('button', { name: 'Ver lienzo' }));
    expect(screen.queryByRole('dialog', { name: 'Orquestación de diseño IA' })).not.toBeInTheDocument();
    expect(screen.getAllByText(/Agente — Escritorio/).length).toBeGreaterThan(0);
  });

  it('muestra el contexto de diseño exclusivo del proyecto y guarda notas', async () => {
    const user = userEvent.setup();
    render(<App />);
    await screen.findByText('Dawn local');
    await user.click(screen.getByRole('button', { name: 'Diseñar' }));
    await screen.findByRole('heading', { name: 'Diseño · Dawn local' });

    await user.click(screen.getByRole('button', { name: 'Contexto del proyecto' }));
    expect(await screen.findByRole('dialog', { name: 'Contexto de diseño del proyecto' })).toBeVisible();
    expect(designContextIpc.getProjectDesignContext).toHaveBeenCalledWith('p1');
    expect(await screen.findByText('Colores globales')).toBeVisible();
    expect(screen.getByText('#c8102e')).toBeVisible();
    expect(screen.getByText('Poppins')).toBeVisible();
    expect(screen.getByText('Tema Shopify · extraído automáticamente')).toBeVisible();

    const notes = screen.getByLabelText('Notas de diseño del proyecto');
    await user.type(notes, 'Usar fotografía cálida');
    await user.click(screen.getByRole('button', { name: 'Guardar notas del proyecto' }));
    await waitFor(() => expect(designContextIpc.updateProjectDesignContextNotes).toHaveBeenCalledWith({
      projectId: 'p1',
      notes: 'Usar fotografía cálida',
    }));
    expect(await screen.findByText('Notas del proyecto guardadas.')).toBeVisible();

    await user.click(screen.getByRole('button', { name: 'Re-extraer del tema' }));
    await waitFor(() => expect(designContextIpc.refreshProjectDesignContext).toHaveBeenCalledWith('p1'));
    expect(await screen.findByText('#abcdef')).toBeVisible();
    expect(screen.getByText('Contexto actualizado desde el tema.')).toBeVisible();
  });

  it('abre el espacio separado de terminales IA con contexto de la página y sesiones por agente', async () => {
    const user = userEvent.setup();
    render(<App />);
    await screen.findByText('Dawn local');
    await user.click(screen.getByRole('button', { name: 'Abrir editor' }));
    expect(screen.queryByRole('region', { name: 'Terminal IA del proyecto' })).not.toBeInTheDocument();

    await user.click(screen.getByRole('button', { name: 'IA / Terminales' }));
    const terminalArea = await screen.findByRole('region', { name: 'Terminales de agentes' });
    expect(screen.getByText('IA · Terminales')).toBeVisible();
    expect(screen.getByText('Contexto de la página')).toBeVisible();

    await waitFor(() => expect(screen.getByLabelText('Template para la IA')).toHaveValue('index'));
    expect(screen.getByLabelText('Sección para la IA')).toHaveValue('hero');
    expect(await screen.findByText('Abrir terminal con Claude')).toBeVisible();

    await user.click(screen.getByRole('button', { name: 'Abrir terminal con Claude' }));
    await waitFor(() => expect(agentTerminalIpc.startAgentTerminal).toHaveBeenCalledWith({
      projectId: 'p1',
      agentId: 'claude',
      templateId: 'index',
      sectionId: 'sec-hero',
      sectionKey: 'hero',
      sectionLabel: 'Hero principal',
      templateSectionKeys: ['hero', 'featured'],
      device: 'desktop',
      viewMode: 'Página activa',
    }));
    expect(await within(terminalArea).findByRole('tab', { name: 'Sesión de Claude' })).toBeVisible();
    expect(within(terminalArea).getByRole('tabpanel', { name: 'Terminal de Claude' })).toBeVisible();
    expect(screen.getByText(/contexto: \/data\/agent-context\/p1\/term-claude\.md/)).toBeVisible();

    await user.click(screen.getByRole('button', { name: 'Seleccionar ChatGPT (Codex)' }));
    await user.click(await screen.findByRole('button', { name: 'Abrir terminal con ChatGPT (Codex)' }));
    expect(await within(terminalArea).findByRole('tabpanel', { name: 'Terminal de ChatGPT (Codex)' })).toBeVisible();
    expect(agentTerminalIpc.startAgentTerminal).toHaveBeenCalledTimes(2);
    expect(agentTerminalIpc.startAgentTerminal).toHaveBeenLastCalledWith(expect.objectContaining({
      projectId: 'p1',
      agentId: 'codex',
    }));

    // Cada agente conserva su propia sesión PTY al cambiar de pestaña.
    await user.click(within(terminalArea).getByRole('tab', { name: 'Sesión de Claude' }));
    expect(within(terminalArea).getByRole('tabpanel', { name: 'Terminal de Claude' })).toBeVisible();
    expect(within(terminalArea).getByRole('tabpanel', { name: 'Terminal de ChatGPT (Codex)', hidden: true })).toBeInTheDocument();

    // Salir del espacio de IA y volver conserva las sesiones PTY y sus pestañas.
    await user.click(screen.getByRole('button', { name: 'Proyectos' }));
    await screen.findByRole('heading', { name: 'Proyectos' });
    expect(agentTerminalIpc.closeAgentTerminal).not.toHaveBeenCalled();
    await user.click(screen.getByRole('button', { name: 'Terminal IA' }));
    const reopenedArea = await screen.findByRole('region', { name: 'Terminales de agentes' });
    expect(within(reopenedArea).getByRole('tab', { name: 'Sesión de Claude' })).toBeVisible();
    expect(within(reopenedArea).getByRole('tab', { name: 'Sesión de ChatGPT (Codex)' })).toBeVisible();
    expect(within(reopenedArea).getByRole('tabpanel', { name: 'Terminal de Claude' })).toBeVisible();
    expect(agentTerminalIpc.startAgentTerminal).toHaveBeenCalledTimes(2);
    expect(agentTerminalIpc.closeAgentTerminal).not.toHaveBeenCalled();
  });

  it('muestra advertencias y vista de ejemplo cuando el tema Shopify no es válido', async () => {
    vi.mocked(shopify.inspectShopifyTheme).mockResolvedValueOnce({
      ...inspection,
      valid: false,
      themeName: null,
      sections: [],
      templates: [],
      warnings: ['No se encontró layout/theme.liquid; no parece un tema Shopify válido.'],
    });
    const user = userEvent.setup();
    render(<App />);
    await screen.findByText('Dawn local');
    await user.click(screen.getByRole('button', { name: 'Abrir editor' }));
    await user.click(screen.getByRole('button', { name: 'Modelo' }));

    expect(await screen.findByRole('alert')).toHaveTextContent('no parece un tema Shopify válido');
    expect(screen.getByText('Advertencias del tema')).toBeVisible();
    expect(screen.getByText('No se encontró layout/theme.liquid; no parece un tema Shopify válido.')).toBeVisible();
    expect(screen.getAllByText('Hero principal').length).toBeGreaterThan(0);
  });

  it('permite cambiar entre tema oscuro y claro', async () => {
    const user = userEvent.setup();
    render(<App />);
    await screen.findByText('Dawn local');
    expect(document.documentElement).toHaveClass('dark');
    const toggle = screen.getByRole('button', { name: 'Cambiar a modo claro' });
    expect(toggle).toHaveTextContent('Modo oscuro');

    await user.click(toggle);
    expect(document.documentElement).not.toHaveClass('dark');
    expect(screen.getByRole('button', { name: 'Cambiar a modo oscuro' })).toHaveTextContent('Modo claro');

    await user.click(screen.getByRole('button', { name: 'Cambiar a modo oscuro' }));
    expect(document.documentElement).toHaveClass('dark');
  });

  it('confirma y elimina un proyecto local sin tocar archivos', async () => {
    const user = userEvent.setup();
    render(<App />);
    await screen.findByText('Dawn local');

    await user.click(screen.getByRole('button', { name: 'Eliminar' }));
    const dialog = within(screen.getByRole('dialog'));
    expect(dialog.getByText(/no se tocan/)).toBeVisible();
    await user.click(dialog.getByRole('button', { name: 'Sí, eliminar' }));
    await waitFor(() => expect(tauri.deleteProject).toHaveBeenCalledWith('p1'));
  });
});
