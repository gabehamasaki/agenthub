import { Field } from "hamasakis-ui/form";
import { Select } from "hamasakis-ui/select";
import { type TeamChoice, useTeams } from "../api/teams";

const NEW_TEAM = "new";

interface TeamSelectProps {
  label: string;
  value: TeamChoice;
  disabled?: boolean;
  onChange: (choice: TeamChoice) => void;
}

export function TeamSelect({ label, value, disabled, onChange }: TeamSelectProps) {
  const teams = useTeams();

  return (
    <Field label={label}>
      <Select
        value={value.type === "new" ? NEW_TEAM : value.id}
        disabled={disabled}
        onValueChange={(id) =>
          onChange(id === NEW_TEAM ? { type: "new", name: "" } : { type: "existing", id })
        }
        options={[
          ...(teams.data ?? []).map((team) => ({ value: team.id, label: team.name })),
          { value: NEW_TEAM, label: "Novo time" },
        ]}
      />
      {teams.error && <small className="text-danger-text">{teams.error.message}</small>}
    </Field>
  );
}
