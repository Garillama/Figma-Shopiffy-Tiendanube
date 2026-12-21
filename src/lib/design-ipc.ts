import { invoke } from '@tauri-apps/api/core';

import type { DesignDocument, SaveDesignDocumentInput } from '../types/design';

export function loadDesignDocument(projectId: string): Promise<DesignDocument> {
  return invoke<DesignDocument>('load_design_document', { projectId });
}

export function saveDesignDocument(input: SaveDesignDocumentInput): Promise<DesignDocument> {
  return invoke<DesignDocument>('save_design_document', { input });
}
