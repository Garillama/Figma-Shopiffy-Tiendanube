export interface ThemeAssetDto {
  path: string;
  name: string;
  kind: 'css' | 'js' | 'image' | 'font' | 'other' | string;
  sizeBytes: number;
}

export interface ThemeVersionSummaryDto {
  id: string;
  projectId: string;
  label: string;
  createdAt: string;
  pagesCount: number;
  sectionsCount: number;
  tokensCount: number;
}

export interface PublishCheckDto {
  id: string;
  label: string;
  passed: boolean;
  detail: string | null;
}

export interface PublishReadinessDto {
  projectId: string;
  ready: boolean;
  checks: PublishCheckDto[];
}

export interface ThemeZipExportDto {
  projectId: string;
  outputPath: string;
  filesAdded: number;
  sectionsUpdated: number;
  valid: boolean;
  warnings: string[];
}
