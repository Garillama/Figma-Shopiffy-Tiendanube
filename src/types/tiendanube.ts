export interface TiendanubeSectionDto {
  id: string;
  name: string;
  path: string;
  schemaValid: boolean;
  settingsCount: number;
  blocksCount: number;
}

export interface TiendanubeTemplateDto {
  id: string;
  kind: string;
  path: string;
}

export interface TiendanubeThemeInspectionDto {
  projectId: string;
  valid: boolean;
  mode: 'sectionable' | 'classic' | string;
  themeRoot: string;
  themeName: string | null;
  hasSettingsSchema: boolean;
  layouts: string[];
  sections: TiendanubeSectionDto[];
  templates: TiendanubeTemplateDto[];
  blocksCount: number;
  snippetsCount: number;
  assetsCount: number;
  configFiles: string[];
  warnings: string[];
}

export interface TiendanubeThemeExportDto {
  projectId: string;
  outputPath: string;
  filesCopied: number;
  sectionsUpdated: number;
  tokensCssPath: string | null;
  manifestPath: string | null;
  valid: boolean;
  mode: string;
  warnings: string[];
}
