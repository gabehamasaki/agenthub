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
          <button
            type="button"
            className="button"
            disabled={install.isPending || limits.isFetching}
            onClick={() => install.mutate()}
          >
            {install.isPending ? "Instalando…" : "Instalar"}
          </button>
        )}
        {limits.error && !isLoggedOut && !isMissing && (
          <button
            type="button"
            className="button"
            disabled={limits.isFetching}
            onClick={() => void limits.refetch()}
          >
            {limits.isFetching ? "Verificando…" : "Verificar de novo"}
          </button>
        )}
      </header>
      {isMissing && !install.error && (
        <small role="status">
          {install.isPending
            ? "Baixando e instalando. Leva alguns minutos, e o login vem em seguida."
            : "Não está instalado. O app instala para você, sem precisar de administrador."}
        </small>
      )}
      {install.error && (
        <p className="error" role="alert">
          {install.error.message}
        </p>
      )}
      {limits.error && !isMissing && !isLoggedOut && <p className="error">{limits.error.message}</p>}
      {isLoggedOut && <PlanLogin provider={provider} />}
    </section>
  );
}
