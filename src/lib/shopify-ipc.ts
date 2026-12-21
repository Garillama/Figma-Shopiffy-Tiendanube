import { invoke } from '@tauri-apps/api/core';

import type { ShopifyThemeExportDto, ShopifyThemeInspectionDto } from '../types/shopify';

export function inspectShopifyTheme(projectId: string): Promise<ShopifyThemeInspectionDto> {
  return invoke<ShopifyThemeInspectionDto>('inspect_shopify_theme', { projectId });
}

export function exportShopifyTheme(
  projectId: string,
  destinationPath: string
): Promise<ShopifyThemeExportDto> {
  return invoke<ShopifyThemeExportDto>('export_shopify_theme', { projectId, destinationPath });
}
