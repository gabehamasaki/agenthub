import { Button } from "hamasakis-ui/button";
import { Field, Input } from "hamasakis-ui/form";
import { useAnotherName } from "../api/agents";

interface NameFieldProps {
  /** `null` for the CEO. */
  teamId: string | null;
  value: string;
  onChange: (name: string) => void;
}

/** The name, with a button that suggests another one. */
export function NameField({ teamId, value, onChange }: NameFieldProps) {
  const anotherName = useAnotherName(teamId);
  return (
    <Field label="Nome">
      <span className="flex gap-2">
        <Input value={value} onChange={(event) => onChange(event.target.value)} />
        <Button
          type="button"
          className="shrink-0"
          disabled={anotherName.isPending}
          onClick={() => anotherName.mutate(value, { onSuccess: onChange })}
        >
          Outro nome
        </Button>
      </span>
    </Field>
  );
}
