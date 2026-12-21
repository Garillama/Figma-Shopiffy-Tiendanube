export type Platform = 'shopify' | 'tiendanube';

export interface ProjectDto {
  id: string;
  name: string;
  description: string | null;
  platform: Platform;
  themePath: string;
  createdAt: string;
  updatedAt: string;
}

export interface ListProjectsFilter {
  platform?: Platform;
  query?: string;
}

export interface CreateProjectInput {
  name: string;
  description?: string | null;
  platform: Platform;
  themePath: string;
}

export interface UpdateProjectInput extends CreateProjectInput {
  id: string;
}

export interface CommandErrorDto {
  code: string;
  message: string;
  conflictingProjectName?: string | null;
}

export const PLATFORM_LABELS: Record<Platform, string> = {
  shopify: 'Shopify',
  tiendanube: 'Tiendanube',
};
