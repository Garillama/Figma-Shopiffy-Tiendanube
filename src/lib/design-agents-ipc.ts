import { invoke } from '@tauri-apps/api/core';

import type {
  DesignAgentDto,
  DesignAgentRunDto,
  RunDesignOrchestrationInput,
} from '../types/design-agents';

export function listDesignAgents(): Promise<DesignAgentDto[]> {
  return invoke<DesignAgentDto[]>('list_design_agents');
}

export function runDesignOrchestration(
  input: RunDesignOrchestrationInput
): Promise<DesignAgentRunDto> {
  return invoke<DesignAgentRunDto>('run_design_orchestration', { input });
}

export function listDesignAgentRuns(projectId: string): Promise<DesignAgentRunDto[]> {
  return invoke<DesignAgentRunDto[]>('list_design_agent_runs', { projectId });
}
