import { invoke } from '@tauri-apps/api/core';

import type { DesignContextDto, UpdateDesignContextInput } from '../types/design-context';

export function getProjectDesignContext(projectId: string): Promise<DesignContextDto> {
  return invoke<DesignContextDto>('get_project_design_context', { projectId });
}

export function refreshProjectDesignContext(projectId: string): Promise<DesignContextDto> {
  return invoke<DesignContextDto>('refresh_project_design_context', { projectId });
}

export function updateProjectDesignContextNotes(
  input: UpdateDesignContextInput
): Promise<DesignContextDto> {
  return invoke<DesignContextDto>('update_project_design_context_notes', { input });
}
