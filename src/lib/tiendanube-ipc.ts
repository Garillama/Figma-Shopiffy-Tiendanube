import { invoke } from '@tauri-apps/api/core';

import type {
  TiendanubeThemeExportDto,
  TiendanubeThemeInspectionDto,
} from '../types/tiendanube';

export function inspectTiendanubeTheme(projectId: string): Promise<TiendanubeThemeInspectionDto> {
  return invoke<TiendanubeThemeInspectionDto>('inspect_tiendanube_theme', { projectId });
}

export function exportTiendanubeTheme(
  projectId: string,
  destinationPath: string
): Promise<TiendanubeThemeExportDto> {
  return invoke<TiendanubeThemeExportDto>('export_tiendanube_theme', { projectId, destinationPath });
}
