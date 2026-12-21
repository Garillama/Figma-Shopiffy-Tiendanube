export interface ApplyThemeModelInput {
  projectId: string;
  templateId?: string | null;
}

export interface ApplyThemeModelResultDto {
  projectId: string;
  templatePath: string | null;
  sectionsUpdated: number;
  templateInstancesUpdated: number;
  settingsUpdated: number;
  tokensCssWritten: boolean;
  manifestWritten: boolean;
  filesChanged: string[];
}
