import { Checkbox } from "hamasakis-ui/checkbox";
import type { MissingVoices } from "../api/voice";

export interface VoiceSelection {
  dictation: boolean;
  speech: boolean;
}

interface VoiceChoiceProps {
  missing: MissingVoices;
  value: VoiceSelection;
  onChange: (value: VoiceSelection) => void;
}

/** Offered on the first launch, so nobody waits for the models mid-conversation. */
export function VoiceChoice({ missing, value, onChange }: VoiceChoiceProps) {
  return (
    <>
      <label className="choice">
        <Checkbox
          checked={value.dictation}
          disabled={missing.dictation === null}
          onCheckedChange={(checked) => onChange({ ...value, dictation: checked === true })}
        />
        <span>
          <strong>Ditar mensagens</strong>
          <small>{missing.dictation === null ? "Já baixado." : `Whisper, ${missing.dictation} MB.`}</small>
        </span>
      </label>
      <label className="choice">
        <Checkbox
          checked={value.speech}
          disabled={missing.speech === null}
          onCheckedChange={(checked) => onChange({ ...value, speech: checked === true })}
        />
        <span>
          <strong>Ouvir as respostas</strong>
          <small>
            {missing.speech === null
              ? "Já baixado."
              : `Piper com quatro vozes, para cada guaxinim ter a sua, ${missing.speech} MB.`}
          </small>
        </span>
      </label>
    </>
  );
}
