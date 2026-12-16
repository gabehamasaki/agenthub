import { Button } from "hamasakis-ui/button";
import { Field, Form, Input } from "hamasakis-ui/form";
import { Notice } from "hamasakis-ui/notice";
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
    <Form
      onSubmit={(event) => {
        event.preventDefault();
        finishLogin.mutate(code);
      }}
    >
      {error && <Notice variant="error">{error.message}</Notice>}
      {/* A refused code ends the login, so only a new link can continue. */}
      {link && !finishLogin.error ? (
        <>
          <Field label="Link de login" hint="Ele já deve ter aberto no navegador. Se não abriu, copie daqui.">
            <Input readOnly value={link} onFocus={(event) => event.target.select()} />
          </Field>
          <Field label="Código" hint="Entre na sua conta e cole o código, ou o endereço da página final.">
            <Input value={code} onChange={(event) => setCode(event.target.value)} />
          </Field>
          <Button
            type="submit"
            variant="primary"
            className="self-start"
            disabled={code.trim() === "" || finishLogin.isPending}
          >
            {finishLogin.isPending ? "Confirmando…" : "Confirmar código"}
          </Button>
        </>
      ) : (
        <Button type="button" className="self-start" disabled={startLogin.isPending} onClick={start}>
          {startLogin.isPending ? "Abrindo…" : "Entrar"}
        </Button>
      )}
    </Form>
  );
}
