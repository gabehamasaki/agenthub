import type { PlanStep } from "../types/conversation";

const LABELS = { pending: "a fazer", inProgress: "em andamento", completed: "feito" };

export function PlanSteps({ steps }: { steps: PlanStep[] }) {
  const done = steps.filter(({ status }) => status === "completed").length;

  return (
    <section className="plan" aria-label="Passos do agente">
      <header>
        <strong>Passos</strong>
        <small>
          {done} de {steps.length}
        </small>
      </header>
      <ol>
        {steps.map(({ text, status }, index) => (
          <li key={index} data-status={status}>
            <span className="plan-mark" role="img" aria-label={LABELS[status]} />
            {text}
          </li>
        ))}
      </ol>
    </section>
  );
}
