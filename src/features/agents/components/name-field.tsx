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
    <label>
      Nome
      <span className="field-row">
        <input value={value} onChange={(event) => onChange(event.target.value)} />
        <button
          type="button"
          className="button"
          disabled={anotherName.isPending}
          onClick={() => anotherName.mutate(value, { onSuccess: onChange })}
        >
          Outro nome
        </button>
      </span>
    </label>
  );
}
