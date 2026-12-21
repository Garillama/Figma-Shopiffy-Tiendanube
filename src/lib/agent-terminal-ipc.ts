import { invoke } from '@tauri-apps/api/core';

import type {
  AgentTerminalSessionDto,
  StartAgentTerminalInput,
} from '../types/agent-terminal';

export function startAgentTerminal(
  input: StartAgentTerminalInput
): Promise<AgentTerminalSessionDto> {
  return invoke<AgentTerminalSessionDto>('start_agent_terminal', { input });
}

export function writeAgentTerminal(sessionId: string, data: string): Promise<void> {
  return invoke<void>('write_agent_terminal', { sessionId, data });
}

export function resizeAgentTerminal(
  sessionId: string,
  cols: number,
  rows: number
): Promise<void> {
  return invoke<void>('resize_agent_terminal', { sessionId, cols, rows });
}

export function closeAgentTerminal(sessionId: string): Promise<void> {
  return invoke<void>('close_agent_terminal', { sessionId });
}
