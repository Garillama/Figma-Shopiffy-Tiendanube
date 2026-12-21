import type { DesignDocument } from './design';

export interface DesignAgentDto {
  id: string;
  name: string;
  available: boolean;
  model: string | null;
  description: string;
}

export interface DesignAgentStageDto {
  role: string;
  agent: string;
  output: string | null;
  error: string | null;
}

export interface DesignAgentRunDto {
  id: string;
  projectId: string;
  brief: string;
  coordinator: string;
  specialists: string[];
  status: string;
  resultMarkdown: string | null;
  document: DesignDocument | null;
  stages: DesignAgentStageDto[];
  error: string | null;
  createdAt: string;
  updatedAt: string;
}

export interface RunDesignOrchestrationInput {
  projectId: string;
  brief: string;
  coordinator: string;
  specialists: string[];
  parallelSpecialists?: boolean;
}
