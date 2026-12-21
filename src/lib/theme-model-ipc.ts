import { invoke } from '@tauri-apps/api/core';

import type {
  DesignTokenDto,
  ThemeModelDto,
  ThemeSectionDto,
  UpdateDesignTokenInput,
  UpdateThemeSectionInput,
} from '../types/theme-model';

export function loadThemeModel(projectId: string): Promise<ThemeModelDto> {
  return invoke<ThemeModelDto>('load_theme_model', { projectId });
}

export function updateThemeSection(input: UpdateThemeSectionInput): Promise<ThemeSectionDto> {
  return invoke<ThemeSectionDto>('update_theme_section', { input });
}

export function updateDesignToken(input: UpdateDesignTokenInput): Promise<DesignTokenDto> {
  return invoke<DesignTokenDto>('update_design_token', { input });
}
