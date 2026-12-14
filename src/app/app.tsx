import { useState } from "react";
import { useProjects } from "../features/projects/api/projects";
import { PlansPanel } from "../features/plans/components/plans-panel";
import { ProjectList } from "../features/projects/components/project-list";
import { TeamView } from "./team-view";

export function App() {
  const projects = useProjects();
  const [chosenId, setChosenId] = useState<string | null>(null);
  const projectId = chosenId ?? projects.data?.[0]?.id ?? null;

  return (
    <div className="office">
      <aside className="sidebar">
        <ProjectList selectedId={projectId} onSelect={setChosenId} />
        <PlansPanel />
      </aside>
      {projectId && <TeamView key={projectId} projectId={projectId} />}
    </div>
  );
}
