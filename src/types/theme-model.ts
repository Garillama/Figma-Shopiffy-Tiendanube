export interface ThemePageDto {
  id: string;
  projectId: string;
  name: string;
  templateKey: string;
  kind: string;
  orderIndex: number;
}

export interface ThemeSectionSettings {
  heading: string | null;
  subheading: string | null;
  buttonLabel: string | null;
  backgroundColor: string | null;
  textColor: string | null;
}

export interface ThemeSectionDto {
  id: string;
  projectId: string;
  sectionKey: string;
  name: string;
  kind: string;
  enabled: boolean;
  orderIndex: number;
  settings: ThemeSectionSettings;
}

export interface DesignTokenDto {
  id: string;
  projectId: string;
  name: string;
  value: string;
  category: string;
  orderIndex: number;
}

export interface ThemeModelDto {
  projectId: string;
  pages: ThemePageDto[];
  sections: ThemeSectionDto[];
  tokens: DesignTokenDto[];
}

export interface UpdateThemeSectionInput {
  id: string;
  name: string;
  enabled: boolean;
  settings: ThemeSectionSettings;
}

export interface UpdateDesignTokenInput {
  id: string;
  value: string;
}
