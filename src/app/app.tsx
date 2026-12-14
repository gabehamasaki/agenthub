import { useCallback, useState } from "react";
import { useCeo } from "../features/agents/api/ceo";
import { useLiveAgents } from "../features/agents/api/live-agents";
import { CeoCreation } from "../features/agents/components/ceo-creation";
import type { LiveAgent } from "../features/agents/types/live-agent";
import { useConversationEvents } from "../features/conversation/api/conversation";
import { DocumentReader } from "../features/documents/components/document-reader";
import { PlanMeters } from "../features/plans/components/plan-meters";
import { type Project, useProjects } from "../features/projects/api/projects";
import { NewProjectDialog } from "../features/projects/components/new-project-dialog";
import { ProjectForm } from "../features/projects/components/project-form";
import { ProjectHeading } from "../features/projects/components/project-heading";
import { type ProjectActivity, ProjectRail } from "../features/projects/components/project-rail";
import { resolvePath } from "../utils/links";
import { type TeamPage, TeamView } from "./team-view";
import { ThemeToggle } from "./theme-toggle";

type Page = TeamPage | "documents";

const PAGES: { id: Page; label: string }[] = [
  { id: "room", label: "Sala" },
  { id: "orgChart", label: "Organograma" },
  { id: "documents", label: "Documentos" },
];

function projectActivity(liveAgents: LiveAgent[]): Map<string, ProjectActivity> {
  const working = liveAgents.filter(({ activity }) => activity.type !== "idle");
  const asking = working.filter(({ permissions }) => permissions.length > 0);
  return new Map([
    ...working.map(({ projectId }) => [projectId, "working"] as const),
    ...asking.map(({ projectId }) => [projectId, "asking"] as const),
  ]);
}

export function App() {
  useConversationEvents();
  const liveAgents = useLiveAgents();
  const projects = useProjects();
  const ceo = useCeo();
  const [chosenId, setChosenId] = useState<string | null>(null);
  const [page, setPage] = useState<Page>("room");
  const [panel, setPanel] = useState<string | null>(null);
  const [documentPath, setDocumentPath] = useState<string | null>(null);
  const [isAdding, setIsAdding] = useState(false);
  const project = projects.data?.find(({ id }) => id === chosenId) ?? projects.data?.[0];
  const error = projects.error ?? ceo.error ?? liveAgents.error;

  const projectPath = project?.path ?? "";
  const openDocument = useCallback(
    (path: string, folder = "") => {
      setDocumentPath(resolvePath(path, folder, projectPath));
      setPage("documents");
    },
    [projectPath],
  );

  function choose(projectId: string) {
    if (projectId === project?.id) return;
    setChosenId(projectId);
    setPanel(null);
    setDocumentPath(null);
  }

  function open(created: Project) {
    setIsAdding(false);
    choose(created.id);
  }

  if (ceo.isPending) return null;
  if (ceo.data === null) {
    return (
      <div className="office founding">
        <header className="top-bar">
          <p className="brand">AgentHub</p>
          <PlanMeters />
          <ThemeToggle />
        </header>
        <CeoCreation />
      </div>
    );
  }

  return (
    <div className="office">
      <ProjectRail
        projects={projects.data ?? []}
        selectedId={project?.id ?? null}
        activity={projectActivity(liveAgents.data ?? [])}
        onSelect={choose}
        onAdd={() => setIsAdding(true)}
      />
      <header className="top-bar">
        {project && <ProjectHeading project={project} />}
        {project && (
          <nav className="pages" aria-label="Páginas">
            {PAGES.map(({ id, label }) => (
              <button
                key={id}
                type="button"
                aria-current={id === page ? "page" : undefined}
                onClick={() => setPage(id)}
              >
                {label}
              </button>
            ))}
          </nav>
        )}
        <PlanMeters />
        <ThemeToggle />
      </header>
      <div className="workspace">
        {error && <p className="error app-error">{error.message}</p>}
        {project && page === "documents" && (
          <DocumentReader
            key={project.id}
            projectId={project.id}
            path={documentPath}
            onOpen={setDocumentPath}
            onFollow={openDocument}
          />
        )}
        {project && page !== "documents" && (
          <TeamView
            key={project.id}
            project={project}
            page={page}
            liveAgents={liveAgents.data ?? []}
            panel={panel}
            onPanelChange={setPanel}
            onOpenDocument={openDocument}
          />
        )}
        {projects.data?.length === 0 && (
          <main className="stage-scroll">
            <section className="window welcome">
              <h1 className="window-title">Abra sua primeira sala</h1>
              <p>Cada projeto é uma pasta sua e vira uma sala, onde {ceo.data?.name ?? "o CEO"} já espera.</p>
              <ProjectForm onCreated={open} />
            </section>
          </main>
        )}
      </div>
      {isAdding && <NewProjectDialog onCreated={open} onClose={() => setIsAdding(false)} />}
    </div>
  );
}
