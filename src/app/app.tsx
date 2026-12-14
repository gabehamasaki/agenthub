import { useState } from "react";
import { useProjects } from "../features/projects/api/projects";
import { ProjectList } from "../features/projects/components/project-list";
import { TeamView } from "./team-view";

export function App() {
  const projects = useProjects();
  const [chosenId, setChosenId] = useState<string | null>(null);
  const projectId = chosenId ?? projects.data?.[0]?.id ?? null;

  return (
    <div className="office">
      <ProjectList selectedId={projectId} onSelect={setChosenId} />
      {projectId && <TeamView key={projectId} projectId={projectId} />}
    </div>
  );
}
