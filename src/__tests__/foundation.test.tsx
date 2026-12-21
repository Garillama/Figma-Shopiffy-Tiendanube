import { render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';

import App from '../App';
import * as shopify from '../lib/shopify-ipc';
import * as tauri from '../lib/tauri';
import * as themeModelIpc from '../lib/theme-model-ipc';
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

vi.mock('../lib/theme-model-ipc', () => ({
  loadThemeModel: vi.fn(),
  updateThemeSection: vi.fn(),
  updateDesignToken: vi.fn(),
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
    { id: 'index', kind: 'json', path: 'templates/index.json' },
    { id: 'product', kind: 'liquid', path: 'templates/product.liquid' },
  ],
  snippetsCount: 1,
  assetsCount: 2,
  warnings: [],
};

beforeEach(() => {
  vi.resetAllMocks();
  vi.mocked(tauri.listProjects).mockResolvedValue([project]);
  vi.mocked(tauri.createProject).mockResolvedValue(project);
  vi.mocked(tauri.updateProject).mockResolvedValue(project);
  vi.mocked(tauri.deleteProject).mockResolvedValue(undefined);
  vi.mocked(tauri.openProjectFolder).mockResolvedValue(undefined);
  vi.mocked(tauri.pickThemeDirectory).mockResolvedValue('/temas/dawn');
  vi.mocked(tauri.pickExportDirectory).mockResolvedValue('/exports');
  vi.mocked(shopify.inspectShopifyTheme).mockResolvedValue(inspection);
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
    expect(screen.getByTitle('Vista previa del tema')).toBeInTheDocument();
    expect((await screen.findAllByText('Hero principal')).length).toBeGreaterThan(0);
    expect(shopify.inspectShopifyTheme).toHaveBeenCalledWith('p1');
    expect(themeModelIpc.loadThemeModel).toHaveBeenCalledWith('p1');
    expect(screen.getByText('Tema Shopify')).toBeVisible();
    expect(screen.getByText(/index.json, product.liquid/)).toBeVisible();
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

    expect(await screen.findByRole('alert')).toHaveTextContent('no parece un tema Shopify válido');
    expect(screen.getByText('Advertencias del tema')).toBeVisible();
    expect(screen.getByText('No se encontró layout/theme.liquid; no parece un tema Shopify válido.')).toBeVisible();
    expect(screen.getAllByText('Hero principal').length).toBeGreaterThan(0);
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
