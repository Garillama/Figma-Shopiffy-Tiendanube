export interface StorefrontPreviewStateDto {
  projectId: string;
  store: string | null;
  themeId: string | null;
  port: number;
  running: boolean;
  ready: boolean;
  url: string | null;
  message: string | null;
}

export interface StartStorefrontPreviewInput {
  projectId: string;
  store: string;
  themeId?: string | null;
  port?: number | null;
}
