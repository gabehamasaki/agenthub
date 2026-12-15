import { useAgents } from "../features/agents/api/agents";
import { useCeo } from "../features/agents/api/ceo";
import { Board } from "../features/board/components/board";
import type { Project } from "../features/projects/api/projects";

interface BoardPageProps {
  project: Project;
}

/** The board of a project, where its team and the CEO can take cards. */
export function BoardPage({ project }: BoardPageProps) {
  const team = useAgents(project.teamId);
  const ceo = useCeo();
  const people = [...(ceo.data ? [ceo.data] : []), ...(team.data ?? [])].map(({ id, name, outfit }) => ({ id, name, outfit }));
  return <Board key={project.id} projectId={project.id} people={people} />;
}
