import { Button } from "hamasakis-ui/button";
import { Notice } from "hamasakis-ui/notice";
import { useAvailableUpdate, useInstallUpdate } from "../api/updates";

/** Offers the new version from the top bar. The app installs it and opens again by itself. */
export function UpdateButton() {
  const update = useAvailableUpdate();
  const install = useInstallUpdate();
  if (!update.data) return null;

  return (
    <div className="update">
      <Button
        variant="primary"
        disabled={install.isPending}
        title="Os guaxinins param o que estão fazendo, e o AgentHub abre de novo na versão nova."
        onClick={() => install.mutate()}
      >
        {install.isPending ? `Instalando a ${update.data}…` : `Atualizar para a ${update.data}`}
      </Button>
      {install.error && (
        <Notice variant="error">{install.error.message}</Notice>
      )}
    </div>
  );
}
