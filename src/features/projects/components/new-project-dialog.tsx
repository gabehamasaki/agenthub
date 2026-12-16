import { Dialog } from "hamasakis-ui/dialog";
import type { Project } from "../api/projects";
import { ProjectForm } from "./project-form";

interface NewProjectDialogProps {
  onCreated: (project: Project) => void;
  onClose: () => void;
}

export function NewProjectDialog({ onCreated, onClose }: NewProjectDialogProps) {
  return (
    <Dialog open onClose={onClose} title="Novo projeto">
      <ProjectForm onCreated={onCreated} onCancel={onClose} />
    </Dialog>
  );
}
