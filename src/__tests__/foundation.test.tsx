import { render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';

import App from '../App';
import * as shopify from '../lib/shopify-ipc';
import * as tauri from '../lib/tauri';
import type { ProjectDto } from '../types/project';
import type { ShopifyThemeInspectionDto } from '../types/shopify';

vi.mock('../lib/tauri', async () => ({
  ...await vi.importActual<typeof import('../lib/tauri')>('../lib/tauri'),
  listProjects: vi.fn(),
  createProject: vi.fn(),
  updateProject: vi.fn(),
  deleteProject: vi.fn(),
  openProjectFolder: vi.fn(),
  pickThemeDirectory: vi.fn(),
}));

vi.mock('../lib/shopify-ipc', () => ({
  inspectShopifyTheme: vi.fn(),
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
  vi.mocked(shopify.inspectShopifyTheme).mockResolvedValue(inspection);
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
    expect(screen.getByText('Tema Shopify')).toBeVisible();
    expect(screen.getByText('3 ajustes')).toBeVisible();
    expect(screen.getByText(/index.json, product.liquid/)).toBeVisible();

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
