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
    <form className="godot-settings" onSubmit={submit}>
      <label>
        Executável do Godot
        <input
          value={shown}
          placeholder="C:\Godot\Godot_v4.3_console.exe"
          onChange={(event) => setPath(event.target.value)}
        />
      </label>
      <button type="submit" className="button" disabled={save.isPending}>
        {save.isPending ? "Testando…" : "Salvar"}
      </button>
      {save.error && <p className="error">{save.error.message}</p>}
      {status.data?.version && <p className="hint">Godot {status.data.version}</p>}
      {status.data?.problem && <p className="error">O caminho salvo parou de funcionar: {status.data.problem}</p>}
    </form>
  );
}
