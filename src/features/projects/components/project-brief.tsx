import { useState } from "react";
import { type Project, useDescribeProject } from "../api/projects";

/** What the project is, for the whole team. The CEO fills it in and the user corrects it. */
export function ProjectBrief({ project }: { project: Project }) {
  // Starts over when the CEO describes the project again.
  return <BriefForm key={JSON.stringify([project.id, project.brief])} project={project} />;
}

function BriefForm({ project }: { project: Project }) {
  const describeProject = useDescribeProject(project.id);
  const saved = {
    kind: project.brief?.kind ?? "",
    scope: project.brief?.scope ?? "",
    tags: project.brief?.tags.join(", ") ?? "",
  };
  const [brief, setBrief] = useState(saved);
  const hasChanges = (["kind", "scope", "tags"] as const).some((key) => brief[key] !== saved[key]);

  return (
    <form
      className="form"
      onSubmit={(event) => {
        event.preventDefault();
        describeProject.mutate({ ...brief, tags: brief.tags.split(",") });
      }}
    >
      <label>
        Tipo do projeto
        <input
          value={brief.kind}
          onChange={(event) => setBrief({ ...brief, kind: event.target.value })}
          placeholder="Jogo de plataforma"
        />
      </label>
      <label>
        Escopo
        <textarea
          rows={3}
          value={brief.scope}
          onChange={(event) => setBrief({ ...brief, scope: event.target.value })}
          placeholder="Para quem é, o que faz e o que fica de fora."
        />
      </label>
      <label>
        Tags
        <input
          value={brief.tags}
          onChange={(event) => setBrief({ ...brief, tags: event.target.value })}
          placeholder="pixel art, godot"
        />
      </label>
      {describeProject.error && (
        <p className="error" role="alert">
          {describeProject.error.message}
        </p>
      )}
      {hasChanges && (
        <div className="actions">
          <button type="submit" className="button primary" disabled={describeProject.isPending}>
            Salvar descrição
          </button>
          <button type="button" className="button" onClick={() => setBrief(saved)}>
            Desfazer
          </button>
        </div>
      )}
    </form>
  );
}
