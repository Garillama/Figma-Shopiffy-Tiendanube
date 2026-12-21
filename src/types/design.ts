export type DesignFrameKind = 'desktop' | 'mobile' | 'custom';
export type DesignNodeKind = 'rect' | 'text' | 'button' | 'image' | 'container';

export interface DesignFrame {
  id: string;
  name: string;
  kind: DesignFrameKind;
  x: number;
  y: number;
  width: number;
  height: number;
  background: string;
}

export interface DesignNode {
  id: string;
  frameId: string;
  kind: DesignNodeKind;
  name: string;
  x: number;
  y: number;
  width: number;
  height: number;
  content?: string | null;
  background?: string | null;
  color?: string | null;
  fontSize?: number | null;
  fontWeight?: string | null;
  textAlign?: 'left' | 'center' | 'right' | null;
  radius?: number | null;
  borderColor?: string | null;
  borderWidth?: number | null;
  opacity?: number | null;
  imageUrl?: string | null;
}

export interface DesignDocument {
  name: string;
  frames: DesignFrame[];
  nodes: DesignNode[];
  updatedAt?: string | null;
}

export interface SaveDesignDocumentInput {
  projectId: string;
  document: DesignDocument;
}
