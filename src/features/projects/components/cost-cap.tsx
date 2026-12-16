import { Button } from "hamasakis-ui/button";
import { Field, Form, Input } from "hamasakis-ui/form";
import { Notice } from "hamasakis-ui/notice";
import { useState } from "react";
import { type Project, useSetCycleCostCap } from "../api/projects";

/** The most that one cycle may cost, estimated. The cycle stops there and says so. */
export function CostCap({ project }: { project: Project }) {
  const setCap = useSetCycleCostCap(project.id);
  const saved =
    project.cycleCostCapMicros === null
      ? ""
      : String(project.cycleCostCapMicros / 1_000_000);
  const [text, setText] = useState(saved);
  const dollars = Number(text.replace(",", "."));
  const isValid =
    text.trim() === "" || (Number.isFinite(dollars) && dollars > 0);

  return (
    <Form
      onSubmit={(event) => {
        event.preventDefault();
        setCap.mutate(
          text.trim() === "" ? null : Math.round(dollars * 1_000_000),
        );
      }}
    >
      <Field
        label="Limite de custo por ciclo (US$, estimado)"
        hint="O ciclo para ao chegar nesse valor e avisa na conversa. Vazio: sem limite."
      >
        <Input
          inputMode="decimal"
          value={text}
          placeholder="Sem limite"
          onChange={(event) => setText(event.target.value)}
        />
      </Field>
      {setCap.error && <Notice variant="error">{setCap.error.message}</Notice>}
      <Button
        type="submit"
        className="self-start"
        disabled={!isValid || text === saved || setCap.isPending}
      >
        Salvar limite
      </Button>
    </Form>
  );
}
