import { useState } from "react";
import { useLiveAgents } from "../features/agents/api/live-agents";
import type { LiveAgent } from "../features/agents/types/live-agent";
import { useConversationEvents } from "../features/conversation/api/conversation";
import { useProjects } from "../features/projects/api/projects";
import { PlansPanel } from "../features/plans/components/plans-panel";
import { ProjectList } from "../features/projects/components/project-list";
import { TeamView } from "./team-view";

/** Someone working or waiting for an answer in a project that is not on screen. */
function describeProjects(liveAgents: LiveAgent[]): Map<string, string> {
  const working = liveAgents.filter(({ activity }) => activity.type !== "idle");
  const asking = working.filter(({ permissions }) => permissions.length > 0);
  return new Map([
    ...working.map(({ projectId }) => [projectId, "Trabalhando"] as const),
    ...asking.map(({ projectId }) => [projectId, "Precisa da sua permissão"] as const),
  ]);
}

export function App() {
  useConversationEvents();
  const liveAgents = useLiveAgents();
  const projects = useProjects();
  const [chosenId, setChosenId] = useState<string | null>(null);
  const project = projects.data?.find(({ id }) => id === chosenId) ?? projects.data?.[0];

  return (
    <div className="office">
      <aside className="sidebar">
        {liveAgents.error && <p className="error">{liveAgents.error.message}</p>}
        <ProjectList
          selectedId={project?.id ?? null}
          activity={describeProjects(liveAgents.data ?? [])}
          onSelect={setChosenId}
        />
        <PlansPanel />
      </aside>
      {project && <TeamView key={project.id} project={project} liveAgents={liveAgents.data ?? []} />}
    </div>
  );
}
