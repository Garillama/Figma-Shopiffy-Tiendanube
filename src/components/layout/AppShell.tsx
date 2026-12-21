import type { ReactNode } from 'react';
import { FolderKanban, LayoutTemplate, Moon, PanelsTopLeft, PenTool, SquareTerminal, Sun } from 'lucide-react';

export type ActiveSection = 'projects' | 'editor' | 'design' | 'agents';

interface AppShellProps {
  activeSection: ActiveSection;
  onSelectSection: (section: ActiveSection) => void;
  projectCount: number;
  hasSelectedProject: boolean;
  theme: 'light' | 'dark';
  onToggleTheme: () => void;
  children: ReactNode;
}

export function AppShell({
  activeSection,
  onSelectSection,
  projectCount,
  hasSelectedProject,
  theme,
  onToggleTheme,
  children,
}: AppShellProps) {
  return (
    <div className="flex h-full min-h-screen bg-slate-50 dark:bg-slate-950 text-slate-900 dark:text-slate-100">
      <aside className="flex w-60 shrink-0 flex-col border-r border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900">
        <div className="border-b border-slate-200 dark:border-slate-800 px-5 py-4">
          <div className="flex items-center gap-2.5">
            <div className="flex h-9 w-9 items-center justify-center rounded-xl bg-slate-900 dark:bg-slate-700 text-white">
              <PanelsTopLeft className="h-5 w-5" />
            </div>
            <div>
              <h1 className="text-sm font-semibold tracking-tight text-slate-900 dark:text-slate-100">Theme Studio</h1>
              <p className="text-xs text-slate-500 dark:text-slate-400">Shopify · Tiendanube</p>
            </div>
          </div>
        </div>

        <nav className="flex-1 space-y-1 p-3" aria-label="Navegación principal">
          <button
            type="button"
            onClick={() => onSelectSection('projects')}
            className={`flex w-full items-center justify-between rounded-lg px-3 py-2 text-sm font-medium transition ${
              activeSection === 'projects'
                ? 'bg-blue-50 dark:bg-blue-950/40 text-blue-700 dark:text-blue-300'
                : 'text-slate-600 dark:text-slate-400 hover:bg-slate-100 dark:hover:bg-slate-800 hover:text-slate-900 dark:hover:text-slate-100'
            }`}
          >
            <span className="flex items-center gap-2.5">
              <FolderKanban className="h-4 w-4" />
              Proyectos
            </span>
            <span className="rounded-full bg-slate-100 dark:bg-slate-800 px-2 py-0.5 text-xs font-semibold text-slate-700 dark:text-slate-300">
              {projectCount}
            </span>
          </button>

          <button
            type="button"
            disabled={!hasSelectedProject}
            onClick={() => onSelectSection('design')}
            className={`flex w-full items-center gap-2.5 rounded-lg px-3 py-2 text-sm font-medium transition disabled:cursor-not-allowed disabled:opacity-45 ${
              activeSection === 'design'
                ? 'bg-blue-50 dark:bg-blue-950/40 text-blue-700 dark:text-blue-300'
                : 'text-slate-600 dark:text-slate-400 hover:bg-slate-100 dark:hover:bg-slate-800 hover:text-slate-900 dark:hover:text-slate-100'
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
                ? 'bg-blue-50 dark:bg-blue-950/40 text-blue-700 dark:text-blue-300'
                : 'text-slate-600 dark:text-slate-400 hover:bg-slate-100 dark:hover:bg-slate-800 hover:text-slate-900 dark:hover:text-slate-100'
            }`}
          >
            <LayoutTemplate className="h-4 w-4" />
            Editor visual
          </button>

          <button
            type="button"
            disabled={!hasSelectedProject}
            onClick={() => onSelectSection('agents')}
            className={`flex w-full items-center gap-2.5 rounded-lg px-3 py-2 text-sm font-medium transition disabled:cursor-not-allowed disabled:opacity-45 ${
              activeSection === 'agents'
                ? 'bg-blue-50 dark:bg-blue-950/40 text-blue-700 dark:text-blue-300'
                : 'text-slate-600 dark:text-slate-400 hover:bg-slate-100 dark:hover:bg-slate-800 hover:text-slate-900 dark:hover:text-slate-100'
            }`}
          >
            <SquareTerminal className="h-4 w-4" />
            IA / Terminales
          </button>
        </nav>

        <div className="border-t border-slate-200 p-3 dark:border-slate-800">
          <button
            type="button"
            onClick={onToggleTheme}
            aria-label={theme === 'dark' ? 'Cambiar a modo claro' : 'Cambiar a modo oscuro'}
            className="mb-3 flex w-full items-center justify-between rounded-lg border border-slate-200 px-3 py-2 text-xs font-medium text-slate-700 hover:bg-slate-50 dark:border-slate-700 dark:text-slate-200 dark:hover:bg-slate-800"
          >
            <span className="flex items-center gap-2">
              {theme === 'dark' ? <Sun className="h-3.5 w-3.5" /> : <Moon className="h-3.5 w-3.5" />}
              {theme === 'dark' ? 'Modo oscuro' : 'Modo claro'}
            </span>
            <span className="text-[10px] text-slate-400">
              {theme === 'dark' ? 'Cambiar a claro' : 'Cambiar a oscuro'}
            </span>
          </button>
          <p className="px-1 text-xs leading-relaxed text-slate-500 dark:text-slate-400">
            Editor local-first. Los temas se editan en tu equipo y se exportan cuando lo decidas.
          </p>
        </div>
      </aside>

      <main className="flex min-h-0 min-w-0 flex-1 flex-col">{children}</main>
    </div>
  );
}
