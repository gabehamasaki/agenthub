import { Button } from "hamasakis-ui/button";
import { Field, Form, Input, Textarea } from "hamasakis-ui/form";
import { Notice } from "hamasakis-ui/notice";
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
    <Form
      onSubmit={(event) => {
        event.preventDefault();
        describeProject.mutate({ ...brief, tags: brief.tags.split(",") });
      }}
    >
      <Field label="Tipo do projeto">
        <Input
          value={brief.kind}
          onChange={(event) => setBrief({ ...brief, kind: event.target.value })}
          placeholder="Jogo de plataforma"
        />
      </Field>
      <Field label="Escopo">
        <Textarea
          rows={3}
          value={brief.scope}
          onChange={(event) => setBrief({ ...brief, scope: event.target.value })}
          placeholder="Para quem é, o que faz e o que fica de fora."
        />
      </Field>
      <Field label="Tags">
        <Input
          value={brief.tags}
          onChange={(event) => setBrief({ ...brief, tags: event.target.value })}
          placeholder="pixel art, godot"
        />
      </Field>
      {describeProject.error && <Notice variant="error">{describeProject.error.message}</Notice>}
      {hasChanges && (
        <div className="flex gap-2">
          <Button type="submit" variant="primary" disabled={describeProject.isPending}>
            Salvar descrição
          </Button>
          <Button type="button" onClick={() => setBrief(saved)}>
            Desfazer
          </Button>
        </div>
      )}
    </Form>
  );
}
