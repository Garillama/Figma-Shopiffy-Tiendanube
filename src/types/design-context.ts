export interface DesignContextTokenDto {
  name: string;
  value: string;
  source: string;
}

export interface DesignContextDto {
  projectId: string;
  projectName: string;
  platform: string;
  colors: DesignContextTokenDto[];
  typography: DesignContextTokenDto[];
  borders: DesignContextTokenDto[];
  spacing: DesignContextTokenDto[];
  shadows: DesignContextTokenDto[];
  other: DesignContextTokenDto[];
  notes: string | null;
  source: string;
  updatedAt?: string | null;
}

export interface UpdateDesignContextInput {
  projectId: string;
  notes: string | null;
}
