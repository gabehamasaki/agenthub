import { useAvailableUpdate, useInstallUpdate } from "../api/updates";

/** Offers the new version from the top bar. The app installs it and opens again by itself. */
export function UpdateButton() {
  const update = useAvailableUpdate();
  const install = useInstallUpdate();
  if (!update.data) return null;

  return (
    <div className="update">
      <button
        type="button"
        className="button primary"
        disabled={install.isPending}
        title="Os guaxinins param o que estão fazendo, e o AgentHub abre de novo na versão nova."
        onClick={() => install.mutate()}
      >
        {install.isPending ? `Instalando a ${update.data}…` : `Atualizar para a ${update.data}`}
      </button>
      {install.error && (
        <p className="error" role="alert">
          {install.error.message}
        </p>
      )}
    </div>
  );
}
