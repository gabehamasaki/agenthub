import { Button } from "hamasakis-ui/button";
import { Notice } from "hamasakis-ui/notice";
import { Window } from "hamasakis-ui/window";
import { useState } from "react";
import { usePlanAccess } from "../features/plans/api/plans";
import { PlanConnection } from "../features/plans/components/plan-connection";
import { useInstallVoices, useMissingVoices } from "../features/voice/api/voice";
import { VoiceChoice } from "../features/voice/components/voice-choice";

/** The first launch: without a connected plan nobody can work, and the voices are optional. */
export function OfficeSetup({ onDone }: { onDone: () => void }) {
  const access = usePlanAccess();
  const missing = useMissingVoices();
  const installVoices = useInstallVoices();
  const [choice, setChoice] = useState({ dictation: true, speech: true });
  const hasPlan = access.claude || access.antigravity;
  const sizes = missing.data ?? { dictation: null, speech: null };
  const total = (choice.dictation ? (sizes.dictation ?? 0) : 0) + (choice.speech ? (sizes.speech ?? 0) : 0);

  return (
    <main className="character-creation">
      <form
        id="office-setup"
        onSubmit={(event) => {
          event.preventDefault();
          if (total > 0) installVoices.mutate(choice);
          onDone();
        }}
      />
      {/* The login has its own form, and forms cannot be nested. */}
      <Window title="Preparar o escritório" className="office-setup">
        <p>
          Os guaxinins trabalham com o seu plano. Conecte o que você usa: um já basta, e dá para conectar o
          outro depois, em Planos.
        </p>
        <PlanConnection provider="claude" name="Claude Code" />
        <PlanConnection provider="antigravity" name="Antigravity" />
        <p>
          Para não parar o trabalho, eles rodam comandos e mudam ou apagam arquivos sem perguntar a você. Dá
          para desligar em cada projeto, em "Permitir tudo neste projeto".
        </p>
        <p>
          Eles também podem ouvir você e falar com você. Tudo roda nesta máquina, e o download continua
          enquanto você cria o CEO.
        </p>
        {missing.error && <Notice variant="error">{missing.error.message}</Notice>}
        {missing.data && <VoiceChoice missing={missing.data} value={choice} onChange={setChoice} />}
        <Button type="submit" form="office-setup" variant="primary" disabled={!hasPlan || missing.isPending}>
          {total > 0 ? `Baixar ${total} MB e continuar` : "Continuar"}
        </Button>
        <small className="text-soft">
          {hasPlan
            ? "Sem as vozes agora, dá para baixar depois, nos botões Ditar e Ouvir."
            : "Conecte pelo menos um plano para continuar."}
        </small>
      </Window>
    </main>
  );
}
