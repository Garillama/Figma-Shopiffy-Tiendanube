import type { ReactNode } from 'react';
import { FolderKanban, LayoutTemplate, PanelsTopLeft, PenTool } from 'lucide-react';

export type ActiveSection = 'projects' | 'editor' | 'design';

interface AppShellProps {
  activeSection: ActiveSection;
  onSelectSection: (section: ActiveSection) => void;
  projectCount: number;
  hasSelectedProject: boolean;
  children: ReactNode;
}

export function AppShell({
  activeSection,
  onSelectSection,
  projectCount,
  hasSelectedProject,
  children,
}: AppShellProps) {
  return (
    <div className="flex h-full min-h-screen bg-slate-50 text-slate-900">
      <aside className="flex w-60 shrink-0 flex-col border-r border-slate-200 bg-white">
        <div className="border-b border-slate-200 px-5 py-4">
          <div className="flex items-center gap-2.5">
            <div className="flex h-9 w-9 items-center justify-center rounded-xl bg-slate-900 text-white">
              <PanelsTopLeft className="h-5 w-5" />
            </div>
            <div>
              <h1 className="text-sm font-semibold tracking-tight text-slate-900">Theme Studio</h1>
              <p className="text-xs text-slate-500">Shopify · Tiendanube</p>
            </div>
          </div>
        </div>

        <nav className="flex-1 space-y-1 p-3" aria-label="Navegación principal">
          <button
            type="button"
            onClick={() => onSelectSection('projects')}
            className={`flex w-full items-center justify-between rounded-lg px-3 py-2 text-sm font-medium transition ${
              activeSection === 'projects'
                ? 'bg-blue-50 text-blue-700'
                : 'text-slate-600 hover:bg-slate-100 hover:text-slate-900'
            }`}
          >
            <span className="flex items-center gap-2.5">
              <FolderKanban className="h-4 w-4" />
              Proyectos
            </span>
            <span className="rounded-full bg-slate-100 px-2 py-0.5 text-xs font-semibold text-slate-700">
              {projectCount}
            </span>
          </button>

          <button
            type="button"
            disabled={!hasSelectedProject}
            onClick={() => onSelectSection('design')}
            className={`flex w-full items-center gap-2.5 rounded-lg px-3 py-2 text-sm font-medium transition disabled:cursor-not-allowed disabled:opacity-45 ${
              activeSection === 'design'
                ? 'bg-blue-50 text-blue-700'
                : 'text-slate-600 hover:bg-slate-100 hover:text-slate-900'
            }`}
          >
            <PenTool className="h-4 w-4" />
            Diseño
          </button>

          <button
            type="button"
            disabled={!hasSelectedProject}
            onClick={() => onSelectSection('editor')}
            className={`flex w-full items-center gap-2.5 rounded-lg px-3 py-2 text-sm font-medium transition disabled:cursor-not-allowed disabled:opacity-45 ${
              activeSection === 'editor'
                ? 'bg-blue-50 text-blue-700'
                : 'text-slate-600 hover:bg-slate-100 hover:text-slate-900'
            }`}
          >
            <LayoutTemplate className="h-4 w-4" />
            Editor visual
          </button>
        </nav>

        <div className="border-t border-slate-200 p-4 text-xs leading-relaxed text-slate-500">
          Editor local-first. Los temas se editan en tu equipo y se exportan cuando lo decidas.
        </div>
      </aside>

      <main className="flex min-h-0 min-w-0 flex-1 flex-col">{children}</main>
    </div>
  );
}
