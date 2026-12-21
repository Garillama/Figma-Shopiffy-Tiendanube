import type { DesignAgentDto } from './design-agents';

export type AgentTerminalAgentId = 'claude' | 'codex' | 'opencode' | 'antigravity';

export interface StartAgentTerminalInput {
  projectId: string;
  agentId: AgentTerminalAgentId | string;
  templateId?: string | null;
  sectionId?: string | null;
  sectionKey?: string | null;
  sectionLabel?: string | null;
  templateSectionKeys?: string[];
  device?: string | null;
  viewMode?: string | null;
}

export interface AgentTerminalSessionDto {
  sessionId: string;
  agentId: string;
  agentName: string;
  projectId: string;
  contextPath: string;
  workingDirectory: string;
}

export interface AgentTerminalOutputEvent {
  sessionId: string;
  data: string;
}

export interface AgentTerminalExitEvent {
  sessionId: string;
  reason: string;
}

export type AgentTerminalDescriptor = DesignAgentDto;
