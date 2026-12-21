import { invoke } from '@tauri-apps/api/core';

import type { ThemeModelDto } from '../types/theme-model';
import type {
  PublishReadinessDto,
  ThemeAssetDto,
  ThemeVersionSummaryDto,
  ThemeZipExportDto,
} from '../types/theme-tools';

export function listThemeAssets(projectId: string): Promise<ThemeAssetDto[]> {
  return invoke<ThemeAssetDto[]>('list_theme_assets', { projectId });
}

export function createThemeVersion(
  projectId: string,
  label: string
): Promise<ThemeVersionSummaryDto> {
  return invoke<ThemeVersionSummaryDto>('create_theme_version', { projectId, label });
}

export function listThemeVersions(projectId: string): Promise<ThemeVersionSummaryDto[]> {
  return invoke<ThemeVersionSummaryDto[]>('list_theme_versions', { projectId });
}

export function restoreThemeVersion(versionId: string): Promise<ThemeModelDto> {
  return invoke<ThemeModelDto>('restore_theme_version', { versionId });
}

export function validateThemeForPublish(projectId: string): Promise<PublishReadinessDto> {
  return invoke<PublishReadinessDto>('validate_theme_for_publish', { projectId });
}

export function exportThemeZip(
  projectId: string,
  destinationPath: string
): Promise<ThemeZipExportDto> {
  return invoke<ThemeZipExportDto>('export_theme_zip', { projectId, destinationPath });
}
