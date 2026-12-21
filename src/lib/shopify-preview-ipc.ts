import { invoke } from '@tauri-apps/api/core';

import type {
  StartStorefrontPreviewInput,
  StorefrontPreviewStateDto,
} from '../types/shopify-preview';

export function getStorefrontPreviewState(projectId: string): Promise<StorefrontPreviewStateDto> {
  return invoke<StorefrontPreviewStateDto>('get_storefront_preview_state', { projectId });
}

export function startStorefrontPreview(
  input: StartStorefrontPreviewInput
): Promise<StorefrontPreviewStateDto> {
  return invoke<StorefrontPreviewStateDto>('start_storefront_preview', { input });
}

export function stopStorefrontPreview(projectId: string): Promise<StorefrontPreviewStateDto> {
  return invoke<StorefrontPreviewStateDto>('stop_storefront_preview', { projectId });
}
