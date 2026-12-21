export interface ShopifySectionDto {
  id: string;
  name: string;
  path: string;
  schemaValid: boolean;
  settingsCount: number;
  blocksCount: number;
}

export interface ShopifyTemplateDto {
  id: string;
  kind: string;
  path: string;
  sections: string[];
}

export interface ShopifyThemeInspectionDto {
  projectId: string;
  valid: boolean;
  themeRoot: string;
  themeName: string | null;
  themeVersion: string | null;
  themeAuthor: string | null;
  hasSettingsSchema: boolean;
  layouts: string[];
  sections: ShopifySectionDto[];
  templates: ShopifyTemplateDto[];
  snippetsCount: number;
  assetsCount: number;
  warnings: string[];
}

export interface ShopifyThemeExportDto {
  projectId: string;
  outputPath: string;
  filesCopied: number;
  sectionsUpdated: number;
  tokensCssPath: string | null;
  manifestPath: string | null;
  valid: boolean;
  warnings: string[];
}
