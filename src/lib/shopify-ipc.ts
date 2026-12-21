import { invoke } from '@tauri-apps/api/core';

import type { ShopifyThemeInspectionDto } from '../types/shopify';

export function inspectShopifyTheme(projectId: string): Promise<ShopifyThemeInspectionDto> {
  return invoke<ShopifyThemeInspectionDto>('inspect_shopify_theme', { projectId });
}
