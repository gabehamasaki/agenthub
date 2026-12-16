import { Button } from "hamasakis-ui/button";
import { Notice } from "hamasakis-ui/notice";
import { ProviderIcon } from "../../../components/provider-icon";
import { hasErrorCode } from "../../../lib/tauri";
import { useInstallCli, usePlanLimits } from "../api/plans";
import type { PlanProvider } from "../types/plan";
import { PlanLogin } from "./plan-login";

/** Whether the user can work with this CLI and, when not, what is missing. */
export function PlanConnection({ provider, name }: { provider: PlanProvider; name: string }) {
  const limits = usePlanLimits(provider);
  const install = useInstallCli(provider);
  const isMissing = hasErrorCode(limits.error, "programNotFound");
  const isLoggedOut = hasErrorCode(limits.error, "loginRequired");

  return (
    <section className="plan-connection" data-provider={provider} aria-label={name}>
      <header>
        <h2>
          <ProviderIcon provider={provider} label={name} />
        </h2>
        {limits.isPending && <span role="status">Verificando…</span>}
        {limits.data && <span className="connected">Conectado</span>}
        {isLoggedOut && <span>Falta entrar</span>}
        {isMissing && (
          <Button type="button" disabled={install.isPending || limits.isFetching} onClick={() => install.mutate()}>
            {install.isPending ? "Instalando…" : "Instalar"}
          </Button>
        )}
        {limits.error && !isLoggedOut && !isMissing && (
          <Button type="button" disabled={limits.isFetching} onClick={() => void limits.refetch()}>
            {limits.isFetching ? "Verificando…" : "Verificar de novo"}
          </Button>
        )}
      </header>
      {isMissing && !install.error && (
        <small role="status">
          {install.isPending
            ? "Baixando e instalando. Leva alguns minutos, e o login vem em seguida."
            : "Não está instalado. O app instala para você, sem precisar de administrador."}
        </small>
      )}
      {install.error && <Notice variant="error">{install.error.message}</Notice>}
      {limits.error && !isMissing && !isLoggedOut && <Notice variant="error">{limits.error.message}</Notice>}
      {isLoggedOut && <PlanLogin provider={provider} />}
    </section>
  );
}
