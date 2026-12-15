import { useAgents } from "../features/agents/api/agents";
import { useCeo } from "../features/agents/api/ceo";
import { MeetingRoom } from "../features/meetings/components/meeting-room";
import type { Project } from "../features/projects/api/projects";

interface MeetingPageProps {
  project: Project;
  onOpenDocument: (path: string) => void;
}

/** The meeting room of a project, where the owner plans with the CEO and the directors. */
export function MeetingPage({ project, onOpenDocument }: MeetingPageProps) {
  const team = useAgents(project.teamId);
  const ceo = useCeo();
  const people = [...(ceo.data ? [ceo.data] : []), ...(team.data ?? [])].map(({ id, name, outfit }) => ({ id, name, outfit }));
  return <MeetingRoom key={project.id} projectId={project.id} people={people} onOpenDocument={onOpenDocument} />;
}
