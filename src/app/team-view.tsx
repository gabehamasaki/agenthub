import { useState } from "react";
import { Whiteboard } from "../components/whiteboard";
import { useAgents } from "../features/agents/api/agents";
import { useCeo } from "../features/agents/api/ceo";
import { useContextUsage } from "../features/agents/api/context-usage";
import type { LiveAgent } from "../features/agents/types/live-agent";
import { AgentForm } from "../features/agents/components/agent-form";
import { OrgChart } from "../features/agents/components/org-chart";
import { TeamDock } from "../features/agents/components/team-dock";
import { useWorkItems } from "../features/board/api/work-items";
import { DelegationFlow } from "../features/board/components/delegation-flow";
import { useConnectedProviders } from "../features/plans/api/plans";
import type { Project } from "../features/projects/api/projects";
import { AgentPanel } from "./agent-panel";
import { BuildingView } from "./building-view";
import { Hiring } from "./hiring";

const NEW_AGENT = "new";

export type TeamPage = "room" | "orgChart";

interface TeamViewProps {
  project: Project;
  page: TeamPage;
  /** From every project: an agent works on one at a time. */
  liveAgents: LiveAgent[];
  projects: Project[];
  /** Someone of another team was chosen in the building. */
  onVisit: (projectId: string, agentId: string | null) => void;
  /** The agent on screen, or the form for a new one. */
  panel: string | null;
  onPanelChange: (panel: string | null) => void;
  onOpenDocument: (path: string) => void;
}

export function TeamView({
  project,
  page,
  liveAgents,
  projects,
  panel,
  onPanelChange: setPanel,
  onVisit,
  onOpenDocument,
}: TeamViewProps) {
  const [chartView, setChartView] = useState<"people" | "flow">("people");
  const providers = useConnectedProviders();
  const agents = useAgents(project.teamId);
  const ceo = useCeo();
  const contextUsage = useContextUsage();
  const workItems = useWorkItems(project.id);
  const everyone = ceo.data && agents.data ? [ceo.data, ...agents.data] : [];
  const selected = everyone.find((agent) => agent.id === panel);
  const live = liveAgents.filter(({ projectId }) => projectId === project.id);
  const context = contextUsage.data?.filter(({ projectId }) => projectId === project.id) ?? [];
  const awayIn = new Map(
    liveAgents
      .filter(({ projectId }) => projectId !== project.id)
      .map(({ agentId, projectId }) => {
        const room = projects.find(({ id }) => id === projectId);
        return [agentId, room?.name ?? "ao lado"];
      }),
  );
  const error = ceo.error ?? agents.error ?? contextUsage.error;

  // Whoever has no manager in the team answers to the CEO.
  const chart = everyone.map((agent) =>
    agent.teamId ? { ...agent, reportsTo: agent.reportsTo ?? ceo.data?.id ?? null } : agent,
  );

  const { data: boss } = ceo;
  const hiring = boss && agents.data && (
    <Hiring
      key={project.id}
      project={project}
      ceo={boss}
      team={agents.data}
      isCeoWorking={live.some(({ agentId, activity }) => agentId === boss.id && activity.type !== "idle")}
      isOffered={agents.data.length === 0 && panel === null}
      onAsked={() => setPanel(boss.id)}
    />
  );

  function toggle(agentId: string) {
    setPanel(panel === agentId ? null : agentId);
  }

  return (
    <>
      <main className="stage">
        {error && <p className="error app-error">{error.message}</p>}
        {page === "orgChart" && (
          <Whiteboard label="Zoom do organograma">
            <div className="chart-tabs" role="tablist" aria-label="Visão do organograma">
              <button type="button" role="tab" aria-selected={chartView === "people"} onClick={() => setChartView("people")}>
                Equipe
              </button>
              <button type="button" role="tab" aria-selected={chartView === "flow"} onClick={() => setChartView("flow")}>
                Fluxo de trabalho
              </button>
            </div>
            {chartView === "people" && (
              <OrgChart
                agents={chart}
                liveAgents={live}
                awayIn={awayIn}
                contextUsage={context}
                selectedId={panel}
                onSelect={setPanel}
              />
            )}
            {chartView === "flow" && <DelegationFlow items={workItems.data ?? []} agents={chart} />}
            {hiring}
          </Whiteboard>
        )}
        {page === "room" && <div className="stage-notice">{hiring}</div>}
        {page === "room" && boss && (
          <BuildingView
            project={project}
            projects={projects}
            ceo={boss}
            liveAgents={liveAgents}
            selectedId={panel}
            onSelect={setPanel}
            onVisit={onVisit}
          />
        )}
        {everyone.length > 0 && (
          <TeamDock
            agents={everyone}
            liveAgents={live}
            awayIn={awayIn}
            selectedId={panel}
            onSelect={toggle}
            onHire={() => toggle(NEW_AGENT)}
          />
        )}
      </main>
      {panel === NEW_AGENT && (
        <section className="window agent-panel" aria-label="Contratar guaxinim">
          <header className="window-title panel-title">
            <h2>Contratar guaxinim</h2>
            <button type="button" className="close" aria-label="Fechar painel" onClick={() => setPanel(null)}>
              ×
            </button>
          </header>
          <div className="panel-form">
            <AgentForm
              key={project.teamId}
              teamId={project.teamId}
              team={agents.data ?? []}
              providers={providers}
              onSaved={(agent) => setPanel(agent.id)}
            />
          </div>
        </section>
      )}
      {selected && (
        <AgentPanel
          key={`${project.id}-${selected.id}`}
          projectId={project.id}
          agent={selected}
          team={agents.data ?? []}
          live={live.find(({ agentId }) => agentId === selected.id)}
          usage={context.find(({ agentId }) => agentId === selected.id)}
          onOpenDocument={onOpenDocument}
          onClose={() => setPanel(null)}
        />
      )}
    </>
  );
}
