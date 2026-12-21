import { invoke } from '@tauri-apps/api/core';

import type {
  ApplyThemeModelInput,
  ApplyThemeModelResultDto,
} from '../types/theme-writeback';

export function applyThemeModelToSource(
  input: ApplyThemeModelInput
): Promise<ApplyThemeModelResultDto> {
  return invoke<ApplyThemeModelResultDto>('apply_theme_model_to_source', { input });
}
