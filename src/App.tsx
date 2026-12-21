import { useCallback, useEffect, useState } from 'react';

import { DesignCanvasWorkspace } from './components/design/DesignCanvasWorkspace';
import { AgentTerminalWorkspace } from './components/editor/AgentTerminalWorkspace';
import { EditorWorkspace } from './components/editor/EditorWorkspace';
import { AppShell, type ActiveSection } from './components/layout/AppShell';
import { ProjectList } from './components/projects/ProjectList';
import {
  createProject,
  deleteProject,
  listProjects,
  openProjectFolder,
  parseCommandError,
  updateProject,
} from './lib/tauri';
import type { Platform, ProjectDto } from './types/project';

export function App() {
  const [section, setSection] = useState<ActiveSection>('projects');
  const [projects, setProjects] = useState<ProjectDto[]>([]);
  const [selectedProject, setSelectedProject] = useState<ProjectDto | null>(null);
  const [loading, setLoading] = useState(true);
  const [errorBanner, setErrorBanner] = useState<string | null>(null);
  const [platformFilter, setPlatformFilter] = useState<Platform | ''>('');
  const [searchQuery, setSearchQuery] = useState('');
  const [agentsMounted, setAgentsMounted] = useState(false);
  const [theme, setTheme] = useState<'light' | 'dark'>(() => {
    try {
      const stored = window.localStorage.getItem('theme-studio-theme');
      if (stored === 'light' || stored === 'dark') return stored;
    } catch {
      // localStorage puede no estar disponible en algunos contextos.
    }
    return 'dark';
  });

  useEffect(() => {
    document.documentElement.classList.toggle('dark', theme === 'dark');
    try {
      window.localStorage.setItem('theme-studio-theme', theme);
    } catch {
      // ignora almacenamiento no disponible
    }
  }, [theme]);

  const loadProjects = useCallback(async (platform: Platform | '', query: string) => {
    setLoading(true);
    try {
      const items = await listProjects({
        platform: platform || undefined,
        query: query.trim() || undefined,
      });
      setProjects(items);
    } catch (err) {
      setErrorBanner(parseCommandError(err).message);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void loadProjects(platformFilter, searchQuery);
  }, [loadProjects, platformFilter, searchQuery]);

  useEffect(() => {
    if (section === 'agents' && selectedProject) {
      setAgentsMounted(true);
    }
  }, [section, selectedProject]);

  async function handleCreateProject(input: {
    name: string;
    description: string;
    platform: Platform;
    themePath: string;
  }) {
    setErrorBanner(null);
    await createProject(input);
    await loadProjects(platformFilter, searchQuery);
  }

  async function handleUpdateProject(
    id: string,
    input: { name: string; description: string; platform: Platform; themePath: string }
  ) {
    setErrorBanner(null);
    const updated = await updateProject({ id, ...input });
    if (selectedProject?.id === id) setSelectedProject(updated);
    await loadProjects(platformFilter, searchQuery);
  }

  async function handleDeleteProject(id: string) {
    setErrorBanner(null);
    try {
      await deleteProject(id);
      if (selectedProject?.id === id) setSelectedProject(null);
      await loadProjects(platformFilter, searchQuery);
    } catch (err) {
      setErrorBanner(parseCommandError(err).message);
    }
  }

  async function handleOpenFolder(id: string) {
    setErrorBanner(null);
    try {
      await openProjectFolder(id);
    } catch (err) {
      setErrorBanner(parseCommandError(err).message);
    }
  }

  function handleOpenEditor(project: ProjectDto) {
    setSelectedProject(project);
    setSection('editor');
  }

  function handleOpenDesign(project: ProjectDto) {
    setSelectedProject(project);
    setSection('design');
  }

  function handleOpenAgents(project: ProjectDto) {
    setSelectedProject(project);
    setAgentsMounted(true);
    setSection('agents');
  }

  return (
    <AppShell
      activeSection={section}
      onSelectSection={setSection}
      projectCount={projects.length}
      hasSelectedProject={Boolean(selectedProject)}
      theme={theme}
      onToggleTheme={() => setTheme((current) => (current === 'dark' ? 'light' : 'dark'))}
    >
      {section === 'design' && selectedProject ? (
        <DesignCanvasWorkspace
          project={selectedProject}
          onBack={() => setSection('projects')}
        />
      ) : section === 'editor' && selectedProject ? (
        <EditorWorkspace
          project={selectedProject}
          onBack={() => setSection('projects')}
          onOpenFolder={handleOpenFolder}
        />
      ) : section === 'agents' && selectedProject ? null : (
        <ProjectList
          projects={projects}
          loading={loading}
          errorBanner={errorBanner}
          platformFilter={platformFilter}
          searchQuery={searchQuery}
          onDismissError={() => setErrorBanner(null)}
          onPlatformFilterChange={setPlatformFilter}
          onSearchQueryChange={setSearchQuery}
          onCreateProject={handleCreateProject}
          onUpdateProject={handleUpdateProject}
          onDeleteProject={handleDeleteProject}
          onOpenFolder={handleOpenFolder}
          onOpenEditor={handleOpenEditor}
          onOpenDesign={handleOpenDesign}
          onOpenAgents={handleOpenAgents}
        />
      )}
      {selectedProject && (agentsMounted || section === 'agents') && (
        <div
          className={
            section === 'agents' ? 'flex min-h-0 flex-1 flex-col overflow-hidden' : 'hidden'
          }
        >
          <AgentTerminalWorkspace
            key={selectedProject.id}
            project={selectedProject}
            visible={section === 'agents'}
            onBack={() => setSection('projects')}
          />
        </div>
      )}
    </AppShell>
  );
}

export default App;
