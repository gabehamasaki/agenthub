import { useState } from "react";
import { useProjects } from "../api/projects";
import { ProjectForm } from "./project-form";

interface ProjectListProps {
  selectedId: string | null;
  onSelect: (projectId: string) => void;
}

export function ProjectList({ selectedId, onSelect }: ProjectListProps) {
  const projects = useProjects();
  const [isCreating, setIsCreating] = useState(false);
  const isEmpty = projects.data?.length === 0;

  return (
    <section className="window project-list">
      <h2 className="window-title">Projetos</h2>
      {projects.error && <p className="error">{projects.error.message}</p>}
      {isEmpty && <p className="hint">Cada projeto é uma pasta sua e vira uma sala para a equipe.</p>}
      <ul>
        {projects.data?.map((project) => (
          <li key={project.id}>
            <button
              type="button"
              className="project-item"
              aria-current={project.id === selectedId}
              title={project.path}
              onClick={() => onSelect(project.id)}
            >
              <strong>{project.name}</strong>
              <span className="path">{project.path}</span>
            </button>
          </li>
        ))}
      </ul>
      {isCreating || isEmpty ? (
        <ProjectForm
          onCancel={isEmpty ? undefined : () => setIsCreating(false)}
          onCreated={(project) => {
            setIsCreating(false);
            onSelect(project.id);
          }}
        />
      ) : (
        <button type="button" className="button" onClick={() => setIsCreating(true)}>
          Novo projeto
        </button>
      )}
    </section>
  );
}
