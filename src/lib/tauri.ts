import { invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';

import type {
  CommandErrorDto,
  CreateProjectInput,
  ListProjectsFilter,
  ProjectDto,
  UpdateProjectInput,
} from '../types/project';

export async function pickThemeDirectory(defaultPath?: string): Promise<string | null> {
  const selected = await open({
    directory: true,
    multiple: false,
    defaultPath,
    title: 'Seleccionar carpeta del tema',
  });
  return typeof selected === 'string' ? selected : null;
}

export async function pickExportDirectory(): Promise<string | null> {
  const selected = await open({
    directory: true,
    multiple: false,
    title: 'Seleccionar carpeta de destino para exportar el tema',
  });
  return typeof selected === 'string' ? selected : null;
}

export function listProjects(filter?: ListProjectsFilter): Promise<ProjectDto[]> {
  return invoke<ProjectDto[]>('list_projects', { filter });
}

export function createProject(input: CreateProjectInput): Promise<ProjectDto> {
  return invoke<ProjectDto>('create_project', { input });
}

export function updateProject(input: UpdateProjectInput): Promise<ProjectDto> {
  return invoke<ProjectDto>('update_project', { input });
}

export function deleteProject(id: string): Promise<void> {
  return invoke<void>('delete_project', { id });
}

export function openProjectFolder(id: string): Promise<void> {
  return invoke<void>('open_project_folder', { id });
}

export function parseCommandError(error: unknown): CommandErrorDto {
  if (typeof error === 'object' && error !== null) {
    const candidate = error as Partial<CommandErrorDto>;
    if (typeof candidate.code === 'string' && typeof candidate.message === 'string') {
      return {
        code: candidate.code,
        message: candidate.message,
        conflictingProjectName: candidate.conflictingProjectName ?? null,
      };
    }
  }
  if (error instanceof Error && error.message.trim().length > 0) {
    return { code: 'STORAGE_ERROR', message: error.message, conflictingProjectName: null };
  }
  if (typeof error === 'string' && error.trim().length > 0) {
    return { code: 'STORAGE_ERROR', message: error, conflictingProjectName: null };
  }
  return {
    code: 'STORAGE_ERROR',
    message: 'Ocurrió un error inesperado al comunicarse con el sistema local.',
    conflictingProjectName: null,
  };
}
