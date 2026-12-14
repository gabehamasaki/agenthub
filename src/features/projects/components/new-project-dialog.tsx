import { useEffect, useRef } from "react";
import type { Project } from "../api/projects";
import { ProjectForm } from "./project-form";

interface NewProjectDialogProps {
  onCreated: (project: Project) => void;
  onClose: () => void;
}

export function NewProjectDialog({ onCreated, onClose }: NewProjectDialogProps) {
  const dialog = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    if (!dialog.current?.open) dialog.current?.showModal();
  }, []);

  return (
    <dialog ref={dialog} className="window new-project" aria-label="Novo projeto" onClose={onClose}>
      <h2 className="window-title">Novo projeto</h2>
      <ProjectForm onCreated={onCreated} onCancel={onClose} />
    </dialog>
  );
}
