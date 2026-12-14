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
    <label>
      {label}
      <select
        value={value.type === "new" ? NEW_TEAM : value.id}
        disabled={disabled}
        onChange={({ target }) =>
          onChange(
            target.value === NEW_TEAM
              ? { type: "new", name: "" }
              : { type: "existing", id: target.value },
          )
        }
      >
        {teams.data?.map((team) => (
          <option key={team.id} value={team.id}>
            {team.name}
          </option>
        ))}
        <option value={NEW_TEAM}>Novo time</option>
      </select>
      {teams.error && <small className="error">{teams.error.message}</small>}
    </label>
  );
}
