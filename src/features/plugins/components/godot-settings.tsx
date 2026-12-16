import { Button } from "hamasakis-ui/button";
import { Field, Form, Input } from "hamasakis-ui/form";
import { Notice } from "hamasakis-ui/notice";
import { type FormEvent, useState } from "react";
import { useGodotStatus, useSetGodotExecutable } from "../api/plugins";

interface GodotSettingsProps {
  projectId: string;
}

/** Where the Godot of the project is, checked by running it. */
export function GodotSettings({ projectId }: GodotSettingsProps) {
  const status = useGodotStatus(projectId, true);
  const save = useSetGodotExecutable(projectId);
  const [path, setPath] = useState<string | null>(null);
  const shown = path ?? status.data?.executablePath ?? "";

  function submit(event: FormEvent) {
    event.preventDefault();
    save.mutate(shown, { onSuccess: () => setPath(null) });
  }

  return (
    <Form className="godot-settings w-[min(100%,32.5rem)]" onSubmit={submit}>
      <Field label="Executável do Godot">
        <Input
          value={shown}
          placeholder="C:\Godot\Godot_v4.3_console.exe"
          onChange={(event) => setPath(event.target.value)}
        />
      </Field>
      <Button type="submit" className="self-start" disabled={save.isPending}>
        {save.isPending ? "Testando…" : "Salvar"}
      </Button>
      {save.error && <Notice variant="error">{save.error.message}</Notice>}
      {status.data?.version && <p className="text-soft">Godot {status.data.version}</p>}
      {status.data?.problem && (
        <Notice variant="error">O caminho salvo parou de funcionar: {status.data.problem}</Notice>
      )}
    </Form>
  );
}
