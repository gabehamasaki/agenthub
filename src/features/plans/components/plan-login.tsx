import { useState } from "react";
import { useFinishLogin, useStartLogin } from "../api/plans";
import type { PlanProvider } from "../types/plan";

export function PlanLogin({ provider }: { provider: PlanProvider }) {
  const startLogin = useStartLogin(provider);
  const finishLogin = useFinishLogin(provider);
  const [code, setCode] = useState("");
  const link = startLogin.data;
  const error = startLogin.error ?? finishLogin.error;

  function start() {
    finishLogin.reset();
    setCode("");
    startLogin.mutate();
  }

  return (
    <form
      className="form"
      onSubmit={(event) => {
        event.preventDefault();
        finishLogin.mutate(code);
      }}
    >
      {error && (
        <p className="error" role="alert">
          {error.message}
        </p>
      )}
      {/* A refused code ends the login, so only a new link can continue. */}
      {link && !finishLogin.error ? (
        <>
          <label>
            Link de login
            <input readOnly value={link} onFocus={(event) => event.target.select()} />
            <small>Ele já deve ter aberto no navegador. Se não abriu, copie daqui.</small>
          </label>
          <label>
            Código
            <input value={code} onChange={(event) => setCode(event.target.value)} />
            <small>Entre na sua conta e cole o código, ou o endereço da página final.</small>
          </label>
          <button
            type="submit"
            className="button primary"
            disabled={code.trim() === "" || finishLogin.isPending}
          >
            {finishLogin.isPending ? "Confirmando…" : "Confirmar código"}
          </button>
        </>
      ) : (
        <button type="button" className="button" disabled={startLogin.isPending} onClick={start}>
          {startLogin.isPending ? "Abrindo…" : "Entrar"}
        </button>
      )}
    </form>
  );
}
