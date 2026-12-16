import { Button } from "hamasakis-ui/button";
import { Form } from "hamasakis-ui/form";
import { Notice } from "hamasakis-ui/notice";
import { Window } from "hamasakis-ui/window";
import { useState } from "react";
import { useSuggestedName } from "../api/agents";
import { useCreateCeo } from "../api/ceo";
import type { AgentInput, Provider } from "../types/agent";
import { NameField } from "./name-field";
import { RunnerPicker } from "./runner-picker";

/** The first screen of the app: the user creates who will run the company. */
/** Starts with the first CLI the user is logged in to. */
export function CeoCreation({ providers }: { providers: Provider[] }) {
  const createCeo = useCreateCeo();
  const suggestedName = useSuggestedName(null, true);
  const [typedName, setTypedName] = useState<string>();
  const [runner, setRunner] = useState<Pick<AgentInput, "provider" | "model">>({
    provider: providers[0],
    model: null,
  });
  const name = typedName ?? suggestedName.data ?? "";

  return (
    <main className="character-creation">
      <div className="podium" data-provider={runner.provider} aria-hidden="true">
        <p className="plate">
          <strong>{name.trim() || "Sem nome"}</strong>
          <span>CEO</span>
        </p>
        <div className="platform" />
        <div className="standing-raccoon" />
      </div>
      <Window title="Crie o CEO da sua empresa" className="w-110 flex-none max-h-[calc(100%-6px)]">
        <Form
          onSubmit={(event) => {
            event.preventDefault();
            createCeo.mutate({ name, ...runner });
          }}
        >
          <p>Ele responde só a você e acompanha todos os projetos.</p>
          <NameField
            teamId={null}
            value={name}
            onChange={(typed) => {
              createCeo.reset();
              setTypedName(typed);
            }}
          />
          <RunnerPicker value={runner} providers={providers} onChange={setRunner} />
          {createCeo.error && <Notice variant="error">{createCeo.error.message}</Notice>}
          <Button type="submit" variant="primary" disabled={createCeo.isPending}>
            Criar CEO
          </Button>
        </Form>
      </Window>
    </main>
  );
}
